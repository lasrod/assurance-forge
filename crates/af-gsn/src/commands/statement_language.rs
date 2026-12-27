//! A statement's language changed, and one of its texts removed (#1307,
//! option A of the interaction designer's, decided by the maintainer on 15
//! December 2026): Element Properties' language menu on each field and row
//! of a node's description, and an agent's `setStatementLanguage` and
//! `removeStatementText`. Each is one SACM edit of the node's first
//! description and one undo step (W94 of the mapping record): its values
//! re-tagged, or one deleted, every other kept as it is, in its place. A
//! description left with no value is deleted, as a node with no statement
//! has none. Nothing is translated: a text keeps its words, and only the
//! language it is said to be in changes.

use af_terms::text::{Retagged, WhenHeld};
use sacm::edit::{self, BatchError};
use sacm::model::{Document, SacmElement};

use super::{AddError, Refusal, TextSet, statement_written};
use crate::view::{NodeKind, View};

/// The first description of the node `id` as the view draws it, whose text
/// is its statement (T3), checked as `set_text` checks a statement's.
fn statement_of<'a>(
    document: &'a Document,
    view: &View,
    id: &str,
) -> Result<Option<SacmElement<'a>>, AddError> {
    let refused = AddError::Refused;
    // A node, or a confidence Claim an ACP shows (R17).
    let node = view
        .nodes
        .iter()
        .chain(&view.descriptions)
        .find(|node| node.id == id)
        .ok_or(refused(Refusal::NotANode))?;
    // A choice's one text is its label, with the bound it says (W84).
    if node.kind == NodeKind::Choice {
        return Err(refused(Refusal::AtChoice));
    }
    // An away element's texts are the cited element's (W62).
    if node.away.is_some() {
        return Err(refused(Refusal::AwayRepeats));
    }
    let element = document.get(id).ok_or(refused(Refusal::NotANode))?;
    Ok(element.descriptions().next())
}

/// Applies `operation`: what it changed, or [`TextSet::Unchanged`].
fn applied(document: &mut Document, operation: edit::Operation) -> Result<TextSet, AddError> {
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// #1307: says that the text of the node `id`'s statement in `from` (a
/// language tag; empty for one with none, [`af_terms::text::held_index`])
/// is in `to`, one of the case's two languages, which the caller checks
/// (LG7, AF-EDIT-127). Where `to` holds a text already, `when_held` says
/// whether it is refused, swapped or replaced ([`WhenHeld`]).
/// [`TextSet::Unchanged`] when the text is in `to` already.
///
/// # Errors
///
/// [`Refusal::NotANode`], [`Refusal::AtChoice`] and
/// [`Refusal::AwayRepeats`] as `set_text` refuses a statement;
/// [`Refusal::TextNotHeld`] when no text of the statement is in `from`;
/// [`Refusal::LanguageHeld`] when `to` holds one and `when_held` refuses;
/// [`Refusal::TextIsExpression`] for a term's text (L8). The document is
/// then unchanged.
pub fn set_statement_language(
    document: &mut Document,
    view: &View,
    id: &str,
    from: &str,
    to: &str,
    when_held: WhenHeld,
) -> Result<TextSet, AddError> {
    let refused = AddError::Refused;
    let description = statement_of(document, view, id)?.ok_or(refused(Refusal::TextNotHeld))?;
    let before = description
        .content()
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    let (values, dropped) = match af_terms::text::retagged(document, &before, from, to, when_held) {
        Retagged::Values(values) => (values, None),
        Retagged::Replaced(values, dropped) => (values, Some(dropped)),
        Retagged::Unchanged => return Ok(TextSet::Unchanged),
        Retagged::NotHeld => return Err(refused(Refusal::TextNotHeld)),
        Retagged::TargetHeld => return Err(refused(Refusal::LanguageHeld)),
        Retagged::Expression => return Err(refused(Refusal::TextIsExpression)),
    };
    let element = document.get(id).ok_or(refused(Refusal::NotANode))?;
    let operation = statement_written(element, description, &before, values, dropped)?;
    // A value or the description named by metadata or by a part is refused, not dropped (#802).
    super::named::unfreed(document, [&operation]).map_err(refused)?;
    applied(document, operation)
}

/// #1307: deletes the text of the node `id`'s statement in `from` (a
/// language tag; empty for one with none), the others kept. The last one
/// removed leaves the node with no description.
///
/// # Errors
///
/// As [`set_statement_language`]: [`Refusal::TextNotHeld`] when no text of
/// the statement is in `from`; [`Refusal::DescriptionsFollow`] when it is
/// the last while further descriptions follow, the next of which would
/// become the statement (#1364). The document is then unchanged.
pub fn remove_statement_text(
    document: &mut Document,
    view: &View,
    id: &str,
    from: &str,
) -> Result<TextSet, AddError> {
    let refused = AddError::Refused;
    let description = statement_of(document, view, id)?.ok_or(refused(Refusal::TextNotHeld))?;
    let before = description
        .content()
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    let (values, dropped) =
        af_terms::text::removed(document, &before, from).ok_or(refused(Refusal::TextNotHeld))?;
    let element = document.get(id).ok_or(refused(Refusal::NotANode))?;
    let operation = statement_written(element, description, &before, values, Some(dropped))?;
    // A value or the description named by metadata or by a part is refused, not dropped (#802).
    super::named::unfreed(document, [&operation]).map_err(refused)?;
    applied(document, operation)
}
