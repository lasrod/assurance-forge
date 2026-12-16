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

/// The statement of `element`, its descriptions' values, by the language
/// each is read as; an empty value is none.
pub fn statement(element: SacmElement<'_>) -> BTreeMap<String, String> {
    let mut texts = BTreeMap::new();
    for description in element.descriptions() {
        if let Some(content) = description.content() {
            for value in content.values() {
                if let Some(text) = value.content().filter(|text| !text.is_empty()) {
                    texts
                        .entry(language_of(value))
                        .or_insert_with(|| text.to_owned());
                }
            }
        }
    }
    texts
}

/// [`name`] and [`statement`] of the element `id` of `document`.
pub fn of(document: &Document, id: &str) -> (Option<(String, String)>, BTreeMap<String, String>) {
    match document.get(id) {
        Some(element) => (name(element), statement(element)),
        None => (None, BTreeMap::new()),
    }
}

/// The location of the `Resource` `id`, by language.
pub fn location(document: &Document, id: &str) -> BTreeMap<String, String> {
    let mut texts = BTreeMap::new();
    if let Some(location) = document.get(id).and_then(|element| element.location()) {
        for value in location.values() {
            if let Some(text) = value.content().filter(|text| !text.is_empty()) {
                texts
                    .entry(language_of(value))
                    .or_insert_with(|| text.to_owned());
            }
        }
    }
    texts
}
