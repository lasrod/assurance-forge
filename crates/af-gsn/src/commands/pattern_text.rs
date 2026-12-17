//! A pattern's description set (W77, W78 in
//! `docs/standards/sacm-gsn-mapping.md`): the inverse of R33.
//!
//! GSN v3 §1:3.4.1: "there should always be a supporting pattern description
//! that defines the underlying intent and constraints on its use". The
//! pattern templates plan's TP4 keeps it in SACM 2.3 as R33 reads it: the
//! name the root package's `name`, the intent its `description`, every other
//! topic a tagged value `assuranceForge.pattern.<topic>` of that package, and
//! an element's own participant text a tagged value
//! `assuranceForge.pattern.participant` of the element. Each change is one
//! `sacm::edit::batch` and one undo step, made in Pattern Properties, in
//! Element Properties, and by `propose` (TP18).
//!
//! An emptied topic leaves nothing behind but the intent, whose
//! `description` keeps an empty value as a statement's does (W17); the
//! same text changes nothing.
//!
//! The description is a pattern's: in a case, which is not a pattern file
//! (R24), every one of these is refused with AF-EDIT-090 and nothing
//! changes (TP19).

use sacm::edit::{self, BatchError, CreateTaggedValue, DeleteElement, Operation, SetContent};
use sacm::model::{Document, LangString, MultiLangString, SacmElement};

use super::{AddError, Refusal, TextSet};
use crate::pattern::{Carrier, PATTERN_PARTICIPANT_KEY, PatternTopic, is_pattern, root_text};
use crate::view::View;

/// Why the description of the pattern `document` cannot be set (W77, W78):
/// [`Refusal::DescriptionPatternOnly`] in a case, `None` in a pattern file.
pub fn description_refusal(document: &Document) -> Option<Refusal> {
    (!is_pattern(document)).then_some(Refusal::DescriptionPatternOnly)
}

/// W77: sets the topic `topic` of the pattern's description to `text`, a
/// text in `language` for a topic held in several languages. It then reads
/// back as `text` by R33, but for an emptied topic, which reads back as
/// none or, held in several languages, as another language's text when the
/// file has one.
///
/// # Errors
///
/// [`AddError::Refused`] with [`Refusal::DescriptionPatternOnly`] in a case,
/// and [`Refusal::TextIsExpression`] where the text is a terminology
/// expression's value; [`Refusal::NamedByMetadata`] where a tag an emptied
/// topic would delete is named by XMI metadata. [`AddError::Edit`] for a
/// text a file cannot hold.
pub fn set_pattern_text(
    document: &mut Document,
    topic: PatternTopic,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    if let Some(refusal) = description_refusal(document) {
        return Err(AddError::Refused(refusal));
    }
    let operations = topic_operations(document, topic, text, language)?;
    apply(document, operations)
}

/// W78: sets the participant text of the node `id` to `text` in
/// `language`, as a statement is set (W17). Called by `set_text` with
/// `TextField::Participant`, once `id` is known to be a node of the view.
pub(super) fn set_participant(
    document: &mut Document,
    view: &View,
    id: &str,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    // A node the diagram draws: an ACP's description (R17) is the ACP's
    // text, not an element of the pattern's structure.
    if !view.nodes.iter().any(|node| node.id == id) {
        return Err(AddError::Refused(Refusal::NotANode));
    }
    if let Some(refusal) = description_refusal(document) {
        return Err(AddError::Refused(refusal));
    }
    let element = document
        .get(id)
        .ok_or(AddError::Refused(Refusal::NotANode))?;
    let operations =
        translated_operations(document, element, PATTERN_PARTICIPANT_KEY, text, language)
            .map_err(AddError::Refused)?;
    apply(document, operations)
}

/// The operations, applied as one batch; `Unchanged` when there are none or
/// they changed nothing.
fn apply(document: &mut Document, operations: Vec<Operation>) -> Result<TextSet, AddError> {
    if operations.is_empty() {
        return Ok(TextSet::Unchanged);
    }
    // An emptied topic deletes its tag, which XMI metadata may name (#799).
    super::named::unfreed(document, &operations).map_err(AddError::Refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for operation in operations {
            tx.apply(operation)?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    if mutation.created_ids().is_empty()
        && mutation.changed_ids().is_empty()
        && mutation.deleted_ids().is_empty()
    {
        return Ok(TextSet::Unchanged);
    }
    Ok(TextSet::Changed(mutation))
}

/// W77's operations for `topic`, on the root that holds it.
fn topic_operations(
    document: &Document,
    topic: PatternTopic,
    text: &str,
    language: &str,
) -> Result<Vec<Operation>, AddError> {
    let carrier = topic.carrier();
    let root = holder(document, topic, language).ok_or(AddError::Refused(Refusal::NoPackage))?;
    let operation = match carrier {
        // W16 as LG6 changes it: one text, in the language chosen, without
        // the space around it as R33 reads it.
        Carrier::Name => super::name_operation(root, text.trim(), Some(language))?,
        // W17: the description's value in the language shown.
        Carrier::Description => {
            super::statement_operation(document, root, text, language, super::Emptied::KeptEmpty)?
        }
        Carrier::Text(key) => return text_operations(root, key, text).map_err(AddError::Refused),
        Carrier::Translated(key) => {
            return translated_operations(document, root, key, text, language)
                .map_err(AddError::Refused);
        }
    };
    Ok(operation.into_iter().collect())
}

/// The root package `topic` is set on: the one R33 reads it from, the
/// first whose text for it reads as something, so what is set is what is
/// shown; else the first that holds its carrier, even empty, so no second
/// is made; else the first root. The name is the first root's.
fn holder<'d>(
    document: &'d Document,
    topic: PatternTopic,
    language: &str,
) -> Option<SacmElement<'d>> {
    let carrier = topic.carrier();
    if matches!(carrier, Carrier::Name) {
        return document.roots().next();
    }
    let holds = |root: &SacmElement<'_>| match carrier {
        Carrier::Name => true,
        Carrier::Description => root.descriptions().next().is_some(),
        Carrier::Text(key) | Carrier::Translated(key) => crate::view::tagged(*root, key).is_some(),
    };
    document
        .roots()
        .find(|root| root_text(document, *root, topic, language).is_some())
        .or_else(|| document.roots().find(holds))
        .or_else(|| document.roots().next())
}

/// W77 for an identifier or a version, one text as TP3 writes it: without
/// the space around it, in the tag's first value, the others kept; made
/// when there is no tag. An empty text deletes every tag of `element` with
/// `key`: W64 writes none for a blank one.
fn text_operations(
    element: SacmElement<'_>,
    key: &str,
    text: &str,
) -> Result<Vec<Operation>, Refusal> {
    let text = text.trim();
    let tags: Vec<SacmElement<'_>> = element
        .tagged_values()
        .filter(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(LangString::content)
                == Some(key)
        })
        .collect();
    if text.is_empty() {
        return Ok(tags
            .iter()
            .map(|tag| DeleteElement::new(tag.id().clone()).into())
            .collect());
    }
    let Some(tag) = tags.first() else {
        return Ok(vec![
            CreateTaggedValue::new(
                element.id().clone(),
                LangString::new(key),
                LangString::new(text),
            )
            .into(),
        ]);
    };
    let mut values = tag
        .content()
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    match values.first_mut() {
        Some(first) if first.is_expression_lang_string() => return Err(Refusal::TextIsExpression),
        Some(first) if first.content() == Some(text) => return Ok(Vec::new()),
        Some(first) => first.set_content(Some(text.to_owned())),
        None => values.push(LangString::new(text)),
    }
    Ok(vec![
        SetContent::new(
            tag.id().clone(),
            values.into_iter().collect::<MultiLangString>(),
        )
        .into(),
    ])
}

/// W77 for a topic held in several languages, and W78: the tag's value in
/// `language` set as W17 sets a statement's (LG1), or added beside the
/// others, which are kept; a tag made, its value tagged `language`, when
/// there is none. A tag
/// whose every value is then empty is deleted: an emptied topic leaves
/// nothing behind.
fn translated_operations(
    document: &Document,
    element: SacmElement<'_>,
    key: &str,
    text: &str,
    language: &str,
) -> Result<Vec<Operation>, Refusal> {
    let tag = crate::view::tagged(element, key);
    let values = tag
        .and_then(|tag| tag.content())
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    let values = match af_terms::text::written(document, &values, text, language) {
        af_terms::text::Written::Values(values) => values,
        af_terms::text::Written::Unchanged => return Ok(Vec::new()),
        af_terms::text::Written::Expression => return Err(Refusal::TextIsExpression),
    };
    let Some(tag) = tag else {
        return Ok(vec![
            CreateTaggedValue::new(
                element.id().clone(),
                LangString::new(key),
                values.into_iter().collect::<MultiLangString>(),
            )
            .into(),
        ]);
    };
    let empty = values
        .iter()
        .all(|value| af_terms::text::value_text(document, value).is_none());
    if empty {
        return Ok(vec![DeleteElement::new(tag.id().clone()).into()]);
    }
    Ok(vec![
        SetContent::new(
            tag.id().clone(),
            values.into_iter().collect::<MultiLangString>(),
        )
        .into(),
    ])
}
