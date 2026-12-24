//! A node's texts by language, read from the SACM element itself: the view
//! gives each in one language only.

use std::collections::BTreeMap;

use sacm::model::{Document, ElementKind, LangString, MultiLangString, SacmElement};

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

/// The language a text is compared in: the primary subtag of its tag, case
/// ignored, and English for none (#1307), as the interface writes a text
/// in a language (`EditLanguages::written_in`, LG7): `en`, `EN`, `en-GB`
/// and no tag are one language, `ja` and `ja-JP` another (T3, RB5).
pub fn language_key(tag: &str) -> String {
    let primary = tag.split('-').next().unwrap_or_default();
    if primary.is_empty() {
        ENGLISH.to_owned()
    } else {
        primary.to_ascii_lowercase()
    }
}

/// `texts` keyed by [`language_key`], every value of one language kept,
/// in the order of its tags then of the file.
pub fn alike(texts: Texts) -> Texts {
    let mut merged = Texts::new();
    for (language, values) in texts {
        merged
            .entry(language_key(&language))
            .or_default()
            .extend(values);
    }
    merged
}

/// A name with its language as [`language_key`] reads it.
pub fn name_alike(name: Option<(String, String)>) -> Option<(String, String)> {
    name.map(|(language, text)| (language_key(&language), text))
}

/// [`of`], each language as [`language_key`] reads it: what the comparison
/// compares.
pub fn of_alike(document: &Document, id: &str) -> (Option<(String, String)>, Texts) {
    let (name, statement) = of(document, id);
    (name_alike(name), alike(statement))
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

/// How many descriptions `element` holds, empty or not: the view reads the
/// first (T3), and an edit writes one.
pub fn descriptions(element: SacmElement<'_>) -> usize {
    element.descriptions().count()
}

/// The statement of `element`, its first description's values (T3), even
/// when that description holds no text, by the language each is read as;
/// an empty value is none, and so is a value naming a term, which
/// [`names_a_term`] reports.
pub fn statement(element: SacmElement<'_>) -> Texts {
    every_description(element)
        .into_iter()
        .next()
        .unwrap_or_default()
}

/// The texts of each description of `element`, in the file's order, as
/// [`statement`] reads the first: a second description is compared, not
/// lost unseen, though the view reads only the first (T3).
pub fn every_description(element: SacmElement<'_>) -> Vec<Texts> {
    element
        .descriptions()
        .map(|description| {
            let mut texts = Texts::new();
            for value in description
                .content()
                .map(|content| content.values())
                .unwrap_or_default()
            {
                if let Some(text) = value.content().filter(|text| !text.is_empty()) {
                    texts
                        .entry(language_of(value))
                        .or_default()
                        .push(text.to_owned());
                }
            }
            texts
        })
        .collect()
}

/// Whether a value of any description of `element` names a term (L8).
pub fn any_description_names_a_term(element: SacmElement<'_>) -> bool {
    element.descriptions().any(|description| {
        description.content().is_some_and(|content| {
            content
                .values()
                .iter()
                .any(|value| value.expression().is_some())
        })
    })
}

/// Whether a text of `element` the view reads names a term (an
/// `ExpressionLangString`, read as the term's value, L8): its name, or a
/// value of its first description. The rebuild does not make terms yet,
/// so such a text is a construct of its own, never compared as empty.
pub fn names_a_term(element: SacmElement<'_>) -> bool {
    element
        .name()
        .is_some_and(|name| name.expression().is_some())
        || description_names_a_term(element)
}

/// Whether a value of the first description of `element` names a term
/// (L8), which [`statement`] leaves out.
pub fn description_names_a_term(element: SacmElement<'_>) -> bool {
    element
        .descriptions()
        .next()
        .and_then(|description| description.content())
        .is_some_and(|content| {
            content
                .values()
                .iter()
                .any(|value| value.expression().is_some())
        })
}

/// Whether the location of the `Resource` `id` has a value naming a term
/// (L8), which [`location`] leaves out.
pub fn location_names_a_term(document: &Document, id: &str) -> bool {
    document
        .get(id)
        .and_then(|element| element.location())
        .is_some_and(|location| {
            location
                .values()
                .iter()
                .any(|value| value.expression().is_some())
        })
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

/// The terminology packages of `document`'s own, not a pattern copy's
/// (TP14), in document order.
pub fn glossaries(document: &Document) -> Vec<SacmElement<'_>> {
    document
        .elements()
        .filter(|element| element.kind() == ElementKind::TerminologyPackage)
        .filter(|element| af_terms::scope::pattern_package_of(document, *element).is_none())
        .collect()
}

/// The terminology package that holds `element`, a term or a category: the
/// glossary the Glossary lists it in.
pub fn glossary_of(element: SacmElement<'_>) -> Option<String> {
    std::iter::successors(element.parent(), |at| at.parent())
        .find(|at| at.kind() == ElementKind::TerminologyPackage)
        .map(|package| package.id().as_str().to_owned())
}

/// Whether `element` is a term to the editor (L1): a `Term` or an
/// `Expression`.
pub fn is_term(element: &SacmElement<'_>) -> bool {
    matches!(element.kind(), ElementKind::Term | ElementKind::Expression)
}

fn by_language(content: Option<&MultiLangString>) -> Texts {
    let mut texts = Texts::new();
    for value in content.map(MultiLangString::values).unwrap_or_default() {
        if let Some(text) = value.content().filter(|text| !text.is_empty()) {
            texts
                .entry(language_of(value))
                .or_default()
                .push(text.to_owned());
        }
    }
    texts
}

fn holds_a_term(content: Option<&MultiLangString>) -> bool {
    content
        .map(MultiLangString::values)
        .unwrap_or_default()
        .iter()
        .any(|value| value.expression().is_some())
}

/// Whether a value of the tagged value `key` of `element` names a term
/// (L8), which [`tag`] leaves out.
pub fn tag_names_a_term(element: SacmElement<'_>, key: &str) -> bool {
    holds_a_term(element.tagged_value(key).and_then(|tag| tag.content()))
}

/// [`tag_names_a_term`] of the participant text of the element `id`.
pub fn participant_names_a_term(document: &Document, id: &str) -> bool {
    document
        .get(id)
        .is_some_and(|element| tag_names_a_term(element, af_gsn::pattern::PATTERN_PARTICIPANT_KEY))
}

/// The content of the tagged value `key` of `element`, by language.
pub fn tag(element: SacmElement<'_>, key: &str) -> Texts {
    by_language(element.tagged_value(key).and_then(|tag| tag.content()))
}

/// The participant text of the element `id` of a pattern (R33), by language.
pub fn participant(document: &Document, id: &str) -> Texts {
    document
        .get(id)
        .map(|element| tag(element, af_gsn::pattern::PATTERN_PARTICIPANT_KEY))
        .unwrap_or_default()
}

/// The label of the ball on the line into the node `id`, by language: its
/// implementation constraint its label tag names (R18).
pub fn multiplicity_label(document: &Document, id: &str) -> Texts {
    by_language(label_content(document, id))
}

/// Whether a value of that label names a term (L8), which
/// [`multiplicity_label`] leaves out.
pub fn multiplicity_label_names_a_term(document: &Document, id: &str) -> bool {
    holds_a_term(label_content(document, id))
}

fn label_content<'d>(document: &'d Document, id: &str) -> Option<&'d MultiLangString> {
    let element = document.get(id)?;
    let named: Vec<String> = tag(element, "assuranceForge.gsn.multiplicity.label")
        .into_values()
        .flatten()
        .collect();
    element
        .implementation_constraints()
        .find(|constraint| named.iter().any(|named| named == constraint.id().as_str()))?
        .content()
}
