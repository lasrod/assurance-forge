//! A node's further descriptions (#1364, decided by the maintainer on 17
//! December 2026: a gap, to show and edit): the descriptions after the
//! first, whose text is the node's statement (T3). SACM 2.3's model gives
//! an element `description: Description[0..*]` (§8.6, read in the mapping
//! record's T2/T3 note). The diagram draws the first alone; Element
//! Properties shows the others under it, each in its languages as the
//! statement is (LG1 to LG7), and these commands add, edit and remove one,
//! each one SACM edit and one undo step (W97 to W99 of the mapping record).
//!
//! A further description is named by its place among the element's
//! descriptions in the file's order: 1 is the second, the first further
//! one. The first, at 0, is the statement, set by `set_text` (W17) and
//! never by these (AF-EDIT-136).

use sacm::edit::{self, BatchError, CreateDescription, DeleteElement};
use sacm::model::{Document, LangString, SacmElement};

use super::{AddError, Refusal, TextSet, description_written};
use crate::view::{NodeKind, View};

/// The values of each description of the element `id` after the first, in
/// the file's order, each value with its `lang`: what Element Properties
/// shows, a group of fields per description (LG2). Empty where it has none
/// after the first, or no element is `id`.
pub fn further_descriptions(document: &Document, id: &str) -> Vec<Vec<LangString>> {
    document
        .get(id)
        .map(|element| {
            element
                .descriptions()
                .skip(1)
                .map(|description| {
                    description
                        .content()
                        .map(|content| content.values().to_vec())
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The SACM id of each description of the element `id` after the first,
/// in the file's order, as [`further_descriptions`] gives their values:
/// what names a description whatever its place, so a field of one is never
/// another's when an edit or an undo moves them (review of #1376). An id is
/// the file's `xmi:id`, or the one libSACM generates for a description
/// with none, which the document keeps and writes, and an undo restores.
pub fn further_description_ids(document: &Document, id: &str) -> Vec<String> {
    document
        .get(id)
        .map(|element| {
            element
                .descriptions()
                .skip(1)
                .map(|description| description.id().as_str().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// Why the further descriptions of the node `id` cannot be added, edited
/// or removed, or `None` when they can: what `set_text` refuses a
/// statement for. [`Refusal::NotANode`] for no node of the view (nor a
/// confidence Claim an ACP shows, R17); [`Refusal::AtChoice`] for a
/// choice, whose one text is its label (W84); [`Refusal::AwayRepeats`] for
/// an away element, whose texts are the cited element's (W62).
pub fn descriptions_refusal(document: &Document, view: &View, id: &str) -> Option<Refusal> {
    element_of(document, view, id).err()
}

/// The element of the node `id`, checked as [`descriptions_refusal`] says.
fn element_of<'a>(
    document: &'a Document,
    view: &View,
    id: &str,
) -> Result<SacmElement<'a>, Refusal> {
    let node = view
        .nodes
        .iter()
        .chain(&view.descriptions)
        .find(|node| node.id == id)
        .ok_or(Refusal::NotANode)?;
    if node.kind == NodeKind::Choice {
        return Err(Refusal::AtChoice);
    }
    if node.away.is_some() {
        return Err(Refusal::AwayRepeats);
    }
    document.get(id).ok_or(Refusal::NotANode)
}

/// The description at `index` of `element`, a further one: 1 or after,
/// and one the element holds.
fn further_at(element: SacmElement<'_>, index: usize) -> Result<SacmElement<'_>, Refusal> {
    if index == 0 {
        return Err(Refusal::NoFurtherDescription);
    }
    element
        .descriptions()
        .nth(index)
        .ok_or(Refusal::NoFurtherDescription)
}

/// Applies `operation`, refusing it where it would delete or drop what
/// metadata or a part names (#802): what it changed.
fn applied(document: &mut Document, operation: edit::Operation) -> Result<TextSet, AddError> {
    super::named::unfreed(document, [&operation]).map_err(AddError::Refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// W97: adds a description after the node `id`'s others holding `text` in
/// `language`, one of the case's two languages, which the caller checks
/// (LG7, AF-EDIT-127). `CreateDescription` with one value tagged
/// `language`, as W17 makes a first one. An empty `text` makes nothing
/// (W12: SACM holds no empty value meant as none): [`TextSet::Unchanged`].
///
/// # Errors
///
/// What [`descriptions_refusal`] says; [`Refusal::NoStatement`] when the
/// node has no description, whose first would be its statement, set by
/// `set_text` (W17). The document is then unchanged.
pub fn add_description(
    document: &mut Document,
    view: &View,
    id: &str,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    let element = element_of(document, view, id).map_err(AddError::Refused)?;
    if element.descriptions().next().is_none() {
        return Err(AddError::Refused(Refusal::NoStatement));
    }
    if text.is_empty() {
        return Ok(TextSet::Unchanged);
    }
    let operation = CreateDescription::new(
        element.id().clone(),
        LangString::new(text).with_lang(language),
    )
    .into();
    applied(document, operation)
}

/// W98: sets the text in `language` of the node `id`'s description at
/// `index` (1 for the second) to `text`, as W17 writes the first's: the
/// value in that language written, or a new one added beside the others,
/// every other value kept as it is (LG1). An empty `text` removes the
/// value in the language, and the description where it was the last.
/// [`TextSet::Unchanged`] when the text is that already.
///
/// # Errors
///
/// What [`descriptions_refusal`] says; [`Refusal::NoFurtherDescription`]
/// for an `index` of 0 or past the last; [`Refusal::TextIsExpression`] for
/// a term's text (L8); [`Refusal::NamedByMetadata`] or
/// [`Refusal::Entangled`] where a value or the description dropped is
/// named (#802). The document is then unchanged.
pub fn set_description_text(
    document: &mut Document,
    view: &View,
    id: &str,
    index: usize,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    let element = element_of(document, view, id).map_err(AddError::Refused)?;
    let description = further_at(element, index).map_err(AddError::Refused)?;
    let before = description
        .content()
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    let values = match af_terms::text::written(document, &before, text, language) {
        af_terms::text::Written::Values(values) => values,
        af_terms::text::Written::Unchanged => return Ok(TextSet::Unchanged),
        af_terms::text::Written::Expression => {
            return Err(AddError::Refused(Refusal::TextIsExpression));
        }
    };
    let operation = description_written(description, &before, values, None);
    applied(document, operation)
}

/// W99: removes the node `id`'s description at `index` (1 for the
/// second), with every language it holds: `DeleteElement` of it. The
/// others keep their order.
///
/// # Errors
///
/// What [`descriptions_refusal`] says; [`Refusal::NoFurtherDescription`]
/// for an `index` of 0 or past the last; [`Refusal::NamedByMetadata`] or
/// [`Refusal::Entangled`] where metadata or a part names it (#802). The
/// document is then unchanged.
pub fn remove_description(
    document: &mut Document,
    view: &View,
    id: &str,
    index: usize,
) -> Result<TextSet, AddError> {
    let element = element_of(document, view, id).map_err(AddError::Refused)?;
    let description = further_at(element, index).map_err(AddError::Refused)?;
    let operation = DeleteElement::new(description.id().clone()).into();
    applied(document, operation)
}
