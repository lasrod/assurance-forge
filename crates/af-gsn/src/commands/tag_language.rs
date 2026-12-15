//! The texts of a case that have no language, tagged with the one the
//! person chooses (#1195; W92 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! Most files carry no `lang` on their texts, so each of their names and
//! statements reads as in no known language (LG8 of
//! `docs/roadmap/languages.md`, "mark unknown, tag later"). The person, who
//! knows what language the case is written in, says so once: each text
//! with no language that reads as something is given `lang`, one SACM edit
//! per text, all in one batch and one undo step.
//!
//! The texts are those the application shows and writes in a language
//! (LG7): every element's `name`; each value of every `description` (a
//! statement, a line's or an ACP's description, a term's definition, a
//! pattern's intent); each value of a `Resource`'s `location` (an
//! evidence location); the solid ball's label (the implementation
//! constraint R18 draws); a pattern's topics held in several languages and
//! an element's participant text (R33). Never an identifier, a version, a
//! term's text or source, a tagged value's key or any other tagged value,
//! a note, or an `ExpressionLangString`, whose text is its term's, in no
//! language (L8). A text already tagged is never changed (LG1), nor one
//! inside a pattern's copy in a case, which is the pattern's (TP14).
//!
//! A value is left with no language where tagging it would give its text
//! two values in one language (SACM 2.3 §8.5: "their +lang must be
//! unique"): its text holds a value in the language chosen already, by its
//! primary subtag as LG1 counts it, or holds more than one value with no
//! language, which cannot all be in it.

use sacm::edit::{self, BatchError, Operation, SetContent, SetLocation, SetName};
use sacm::model::{Document, LangString, MultiLangString, SacmElement};

use af_terms::text::{is_same_language, is_well_formed_tag, own_languages, value_text};

use super::{AddError, Refusal, TextSet};
use crate::pattern::{PATTERN_PARTICIPANT_KEY, PatternTopic};

/// How many of a case's texts have no language, and what tagging them with
/// a language would do ([`untagged`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Untagged {
    /// The texts with no language that read as something, whatever the
    /// language asked.
    pub texts: usize,
    /// Of those, the ones the language asked would tag: none when none is.
    pub tagged: usize,
    /// Of those, the ones it would leave with no language, as their text
    /// holds a value in it already or several with none.
    pub left: usize,
    /// Of `texts`, the names of packages: the case's and its modules',
    /// which the editor itself names with no language (W34, W51), so that
    /// a case made in it is not said to need tagging for them (#1307).
    pub package_names: usize,
}

/// What [`plan`] found: the counts, and the operations that tag.
struct Plan {
    counts: Untagged,
    operations: Vec<Operation>,
}

/// How many texts of `document` have no language, and, with `language`,
/// how many tagging them with it would tag and leave. `language` is not
/// checked here: [`tag_untagged`] refuses one that is no language tag.
pub fn untagged(document: &Document, language: Option<&str>) -> Untagged {
    plan(document, language).counts
}

/// Whether tagging with `language` would give `document` a third language
/// (decided on 14 December 2026, #1219): its own texts, those inside a
/// pattern's copy left out (TP14, #1222), hold a language other than
/// English already, and `language` is neither English nor one it holds, by
/// primary subtag. Its texts would be read only (LG2). In a document that
/// holds several, which one is the second depends on the interface language
/// (LG4), which only the caller knows: it refuses the others
/// (`af_terms::text::EditLanguages::is_third`).
fn third(document: &Document, language: &str) -> bool {
    if is_same_language(language, "en") {
        return false;
    }
    let held = own_languages(document);
    let foreign: Vec<&String> = held
        .iter()
        .filter(|lang| !is_same_language(lang, "en"))
        .collect();
    !foreign.is_empty() && !foreign.iter().any(|lang| is_same_language(lang, language))
}

/// Tags each text of `document` that has no language with `language`
/// (W92): its value given `lang`, nothing else of it changed, every text
/// in one batch. [`TextSet::Unchanged`] when none is tagged.
///
/// # Errors
///
/// [`Refusal::LanguageTagMalformed`] (AF-EDIT-128) when `language` is not
/// a well-formed BCP 47 language tag; [`Refusal::LanguageThird`]
/// (AF-EDIT-129) when it would be the case's third language; an edit
/// libSACM refuses.
pub fn tag_untagged(document: &mut Document, language: &str) -> Result<TextSet, AddError> {
    if !is_well_formed_tag(language) {
        return Err(AddError::Refused(Refusal::LanguageTagMalformed));
    }
    if third(document, language) {
        return Err(AddError::Refused(Refusal::LanguageThird));
    }
    let operations = plan(document, Some(language)).operations;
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

/// A value with no language: no `lang`, or an empty one, which says none.
fn unknown(value: &LangString) -> bool {
    value.lang().is_none_or(str::is_empty)
}

/// A value that is a text of its own: it reads as something, and is not
/// an `ExpressionLangString`, whose text is its term's (L8).
fn readable(document: &Document, value: &LangString) -> bool {
    !value.is_expression_lang_string() && value_text(document, value).is_some()
}

/// The keys of the tagged values whose content is a text in a language:
/// a pattern's topics held in several languages, and a participant text
/// (R33).
fn translated_key(key: &str) -> bool {
    key == PATTERN_PARTICIPANT_KEY
        || PatternTopic::ALL.iter().any(|topic| {
            matches!(topic.carrier(), crate::pattern::Carrier::Translated(held) if held == key)
        })
}

/// The values of one text with those that have no language tagged with
/// `language`, or `None` when none is; each counted in `counts`.
fn tagged_values(
    document: &Document,
    values: &[LangString],
    language: Option<&str>,
    counts: &mut Untagged,
) -> Option<MultiLangString> {
    let unknown: Vec<usize> = values
        .iter()
        .enumerate()
        .filter(|(_, value)| unknown(value) && readable(document, value))
        .map(|(index, _)| index)
        .collect();
    counts.texts += unknown.len();
    let language = language?;
    if unknown.is_empty() {
        return None;
    }
    let held = values.iter().any(|value| {
        value
            .lang()
            .is_some_and(|lang| !lang.is_empty() && is_same_language(lang, language))
    });
    if held || unknown.len() > 1 {
        counts.left += unknown.len();
        return None;
    }
    counts.tagged += 1;
    let mut values = values.to_vec();
    for index in unknown {
        values[index].set_lang(Some(language.to_owned()));
    }
    Some(values.into_iter().collect())
}

/// The utility elements of `element` whose content is a text in a
/// language: its descriptions, its ball's label and its translated tags.
pub(super) fn holders<'d>(element: SacmElement<'d>) -> Vec<SacmElement<'d>> {
    let mut holders: Vec<SacmElement<'d>> = element.descriptions().collect();
    holders.extend(super::multiplicity::current_label(element));
    holders.extend(element.tagged_values().filter(|tag| {
        tag.key()
            .and_then(|key| key.values().first())
            .and_then(LangString::content)
            .is_some_and(translated_key)
    }));
    holders
}

fn plan(document: &Document, language: Option<&str>) -> Plan {
    let mut counts = Untagged::default();
    let mut operations: Vec<Operation> = Vec::new();
    for element in document.elements() {
        // A pattern's copy in a case is the pattern's (TP14).
        if af_terms::scope::pattern_package_of(document, element).is_some() {
            continue;
        }
        let id = element.id().clone();
        if let Some(name) = element.name()
            && unknown(name)
            && readable(document, name)
        {
            counts.texts += 1;
            if element.kind().is_package() {
                counts.package_names += 1;
            }
            if let Some(language) = language {
                counts.tagged += 1;
                let mut name = name.clone();
                name.set_lang(Some(language.to_owned()));
                operations.push(SetName::new(id.clone(), name).into());
            }
        }
        for holder in holders(element) {
            if let Some(content) = holder.content()
                && let Some(values) =
                    tagged_values(document, content.values(), language, &mut counts)
            {
                operations.push(SetContent::new(holder.id().clone(), values).into());
            }
        }
        if let Some(location) = element.location()
            && let Some(values) = tagged_values(document, location.values(), language, &mut counts)
        {
            operations.push(SetLocation::new(id, values).into());
        }
    }
    Plan { counts, operations }
}
