//! An away element's own text cleared (#742; W95 in
//! `docs/standards/sacm-gsn-mapping.md`): AF-GSN-015's repair, and an
//! agent's `clearAwayText`.
//!
//! An away element repeats the element it cites (GSN v3 Table 1:4-1): the
//! view draws the cited element's identifier, name and statement (R19,
//! R25), and the editor writes none of its own (W60, W66). A file may give
//! it some; R12 keeps them, undrawn, and AF-GSN-015 warns when they differ
//! (MX4). [`clear_away_text`] removes them, so that the element is as the
//! editor writes one: its `assuranceForge.gsn.identifier` tags and its
//! descriptions deleted and its name emptied, one `sacm::edit::batch`, one
//! undo step. Nothing drawn changes: the diagram showed the cited element's
//! texts before and shows them after.
//!
//! Made again from its record, as an agent's proposal is, the session has
//! no linked file read, so an away element citing into one (R21) is drawn
//! neutral there: [`clear_away_text_recorded`] takes such a citation too,
//! as `add_away_recorded` cites into a file without it (SF4). Whether it
//! is an away element is asked where the files are read, as the proposal
//! is made.

use sacm::edit::{self, BatchError, DeleteElement, Operation, SetName};
use sacm::model::{Document, LangString, ReferenceEnd};

use super::{AddError, GSN_IDENTIFIER_KEY, Refusal, TextSet};
use crate::view::View;

/// The operations that clear the away element `id`'s own text, in the
/// order they are made: `DeleteElement` of each of its descriptions (T3
/// reads the first; any other is its own text too), `DeleteElement` of
/// each of its tagged values keyed `assuranceForge.gsn.identifier` (T1
/// reads the first), and `SetName` to an empty name with no language, as
/// W60 and W66 write one: SACM 2.3 §8.6 gives every `ModelElement` one
/// `name` (`[1]`), so the name is emptied, not removed; a name with no
/// content and no language is left as it is. Empty when it holds none of
/// these: there is nothing to clear. Everything else of it
/// is kept: its `isCitation` and `citedElement`, its declaration, its
/// uninstantiated mark, its other tagged values (a role, a multiplicity),
/// its notes and constraints, its `gid` and its `xmi:id`.
///
/// # Errors
///
/// [`Refusal::NotANode`] when `id` is no away element the view draws;
/// [`Refusal::NamedByMetadata`] or [`Refusal::Entangled`] when XMI
/// metadata, or a reference to a part, names a description or tag that
/// would go (#799, #802), as every delete is refused.
pub fn away_text_clearing(
    document: &Document,
    view: &View,
    id: &str,
) -> Result<Vec<Operation>, Refusal> {
    clearing(document, view, id, false)
}

/// [`away_text_clearing`], where `recorded` also takes a node the view
/// draws whose element is a citation by `href` into another file (R21),
/// which a view with no linked file read draws neutral.
fn clearing(
    document: &Document,
    view: &View,
    id: &str,
    recorded: bool,
) -> Result<Vec<Operation>, Refusal> {
    let element = document.get(id).ok_or(Refusal::NotANode)?;
    let into_a_file =
        || element.is_citation() && !element.hrefs(ReferenceEnd::CitedElement).is_empty();
    if !view
        .nodes
        .iter()
        .any(|node| node.id == id && (node.away.is_some() || (recorded && into_a_file())))
    {
        return Err(Refusal::NotANode);
    }
    let mut operations: Vec<Operation> = element
        .descriptions()
        .map(|description| DeleteElement::new(description.id().clone()).into())
        .collect();
    operations.extend(
        element
            .tagged_values()
            .filter(|tag| {
                tag.key()
                    .and_then(|key| key.values().first())
                    .and_then(LangString::content)
                    == Some(GSN_IDENTIFIER_KEY)
            })
            .map(|tag| DeleteElement::new(tag.id().clone()).into()),
    );
    // A name with no content and no language is none: `content=""` as
    // another tool writes it is left as it is.
    if element.name().is_some_and(|name| {
        name.lang().is_some() || name.content().is_some_and(|content| !content.is_empty())
    }) {
        operations.push(SetName::new(element.id().clone(), LangString::default()).into());
    }
    super::named::unfreed(document, &operations)?;
    Ok(operations)
}

/// Clears the away element `id`'s own identifier, name and statement, as
/// [`away_text_clearing`] lists the operations: one batch, one undo step.
/// [`TextSet::Unchanged`] when it gives none.
///
/// # Errors
///
/// What [`away_text_clearing`] refuses, as [`AddError::Refused`];
/// [`AddError::Edit`] when libSACM refuses an operation, which is a fault in
/// these rules. The document is then unchanged.
pub fn clear_away_text(
    document: &mut Document,
    view: &View,
    id: &str,
) -> Result<TextSet, AddError> {
    cleared(document, view, id, false)
}

/// [`clear_away_text`] made again from its record (a proposal accepted, a
/// redo), with `view` read with no linked file: an element citing by
/// `href` into another file (R21) is taken as the away element it is where
/// that file is read.
///
/// # Errors
///
/// As [`clear_away_text`].
pub fn clear_away_text_recorded(
    document: &mut Document,
    view: &View,
    id: &str,
) -> Result<TextSet, AddError> {
    cleared(document, view, id, true)
}

fn cleared(
    document: &mut Document,
    view: &View,
    id: &str,
    recorded: bool,
) -> Result<TextSet, AddError> {
    let operations = clearing(document, view, id, recorded).map_err(AddError::Refused)?;
    if operations.is_empty() {
        return Ok(TextSet::Unchanged);
    }
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for operation in operations {
            tx.apply(operation)?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}
