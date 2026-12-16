//! A node's texts by language, read from the SACM element itself: the view
//! gives each in one language only.

use std::collections::BTreeMap;

use sacm::model::{Document, LangString, SacmElement};

/// English, which a text with no language is read as (#1307).
pub const ENGLISH: &str = "en";

/// The language a value is read as: its own, or English when it has none
/// (#1307, `af_terms::text::read_as_english`).
pub fn language_of(value: &LangString) -> String {
    match value.lang() {
        Some(lang) if !lang.is_empty() => lang.to_owned(),
        _ => ENGLISH.to_owned(),
    }
}

/// The name of `element`, with the language it is read as; `None` when it
/// has none or an empty one.
pub fn name(element: SacmElement<'_>) -> Option<(String, String)> {
    let name = element.name()?;
    let text = name.content()?;
    (!text.is_empty()).then(|| (language_of(name), text.to_owned()))
}

/// Texts by the language each is read as, every value of a language in
/// the file's order: the plan writes the first, and the comparison reads
/// them all, so a second value in one language is not lost unseen.
pub type Texts = BTreeMap<String, Vec<String>>;

/// How many descriptions `element` holds that hold a text: the view reads
/// the first (T3), and an edit writes one.
pub fn descriptions(element: SacmElement<'_>) -> usize {
    element
        .descriptions()
        .filter(|description| {
            description.content().is_some_and(|content| {
                content
                    .values()
                    .iter()
                    .any(|value| value.content().is_some_and(|text| !text.is_empty()))
            })
        })
        .count()
}

/// The statement of `element`, its first description's values (T3), by the
/// language each is read as; an empty value is none.
pub fn statement(element: SacmElement<'_>) -> Texts {
    let mut texts = Texts::new();
    let first = element.descriptions().find(|description| {
        description.content().is_some_and(|content| {
            content
                .values()
                .iter()
                .any(|value| value.content().is_some_and(|text| !text.is_empty()))
        })
    });
    if let Some(content) = first.and_then(|description| description.content()) {
        for value in content.values() {
            if let Some(text) = value.content().filter(|text| !text.is_empty()) {
                texts
                    .entry(language_of(value))
                    .or_default()
                    .push(text.to_owned());
            }
        }
    }
    texts
}

/// [`name`] and [`statement`] of the element `id` of `document`.
pub fn of(document: &Document, id: &str) -> (Option<(String, String)>, Texts) {
    match document.get(id) {
        Some(element) => (name(element), statement(element)),
        None => (None, Texts::new()),
    }
}

/// The location of the `Resource` `id`, by language.
pub fn location(document: &Document, id: &str) -> Texts {
    let mut texts = Texts::new();
    if let Some(location) = document.get(id).and_then(|element| element.location()) {
        for value in location.values() {
            if let Some(text) = value.content().filter(|text| !text.is_empty()) {
                texts
                    .entry(language_of(value))
                    .or_default()
                    .push(text.to_owned());
            }
        }
    }
    texts
}
