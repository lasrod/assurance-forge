//! The glossary's problems (milestone 3, step 4; PL3, PL10 and PL12 of
//! `docs/roadmap/milestone-3-problems.md`): AF-GLOS-001 to 003.
//!
//! They are raised only in a case with a glossary (PL10), and read every
//! language's value of a text, so that the list is the same in any interface
//! language (PL12).

use std::collections::{BTreeSet, HashMap, HashSet};

use sacm::model::{Document, ElementKind as SacmKind};

use crate::{Glossary, Matcher, glossary, text};

/// A rule of the glossary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// AF-GLOS-001: two or more terms have the same text.
    SameText,
    /// AF-GLOS-002: a term has no definition in any language.
    NoDefinition,
    /// AF-GLOS-003: a statement has an acronym the glossary does not define.
    UndefinedAcronym,
}

impl Rule {
    pub const fn code(self) -> &'static str {
        match self {
            Self::SameText => "AF-GLOS-001",
            Self::NoDefinition => "AF-GLOS-002",
            Self::UndefinedAcronym => "AF-GLOS-003",
        }
    }

    /// A warning, else information (PL3): none is an error.
    pub const fn is_warning(self) -> bool {
        matches!(self, Self::SameText)
    }
}

/// One finding: the rule, the SACM ids it is about, and the text it names:
/// the terms' text (AF-GLOS-001), the term's label (AF-GLOS-002), or the
/// acronym (AF-GLOS-003).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    pub elements: Vec<String>,
    pub text: String,
    /// The `lang` of `text`, which the words that quote it give it (WCAG
    /// 3.1.2, #1190): the term's name's, the statement's value an acronym
    /// is in; `Some(None)` for a name or value with none, which is read as
    /// English (#1307); `Some(Some(""))` ([`crate::text::NO_LANGUAGE`]) for
    /// a term's text, in no language (LG7); and `None` for a term's id,
    /// which is no case text.
    pub language: Option<Option<String>>,
}

/// A node whose statement is read for acronyms: its SACM id, its GSN
/// identifier, and, for a term context drawn with its term's definition as
/// its statement (T4), that term's SACM id.
#[derive(Clone, Copy, Debug)]
pub struct Node<'a> {
    pub id: &'a str,
    pub identifier: &'a str,
    pub statement_of: Option<&'a str>,
}

/// The glossary's findings for `document`, whose drawn nodes are `nodes` in
/// order: AF-GLOS-001 for each text two or more terms have, in the order of
/// its first term; AF-GLOS-002 for each term with no definition; AF-GLOS-003
/// for each node, each acronym once. None in a case with no glossary (PL10).
pub fn problems(document: &Document, nodes: &[Node<'_>]) -> Vec<Finding> {
    let glossary = glossary(document, "en");
    // The case's terms, then each pattern package's, each a scope of its
    // own (TP5): two scopes may each have a term written alike.
    let mut scopes: Vec<Option<&str>> = vec![None];
    for pattern in glossary
        .packages
        .iter()
        .filter_map(|package| package.pattern.as_deref())
    {
        if !scopes.contains(&Some(pattern)) {
            scopes.push(Some(pattern));
        }
    }
    let mut found = Vec::new();
    for scope in scopes {
        let terms: Vec<&crate::Term> = glossary
            .packages
            .iter()
            .filter(|package| package.pattern.as_deref() == scope)
            .flat_map(|package| &package.terms)
            .collect();
        // An empty glossary of the case's own defines no acronym (#1804); an
        // interface or a binding of one is none.
        let kept = scope.is_none() && glossary.packages.iter().any(|package| package.addable);
        if terms.is_empty() && !kept {
            continue;
        }
        found.extend(scoped(
            document,
            &glossary,
            &terms,
            scope.is_none().then_some(nodes),
        ));
    }
    found
}

/// The findings of one scope's `terms`: the case's, read with the drawn
/// `nodes` for acronyms, or a pattern package's, whose nodes the case does
/// not draw.
fn scoped(
    document: &Document,
    glossary: &Glossary,
    terms: &[&crate::Term],
    nodes: Option<&[Node<'_>]>,
) -> Vec<Finding> {
    let mut found = same_text(terms);
    found.extend(
        terms
            .iter()
            .filter(|term| !has_definition(document, &term.id))
            .map(|term| Finding {
                rule: Rule::NoDefinition,
                elements: vec![term.id.clone()],
                // A term with no name and an empty text: its id.
                text: Some(term.label())
                    .filter(|label| !label.trim().is_empty())
                    .unwrap_or(&term.id)
                    .to_owned(),
                // Its name's, where its label is its name; its text's, in no
                // language, where it has none; none for its id.
                language: (!term.label().trim().is_empty()).then(|| {
                    match term.name.as_deref().filter(|name| !name.trim().is_empty()) {
                        Some(_) => document
                            .get(&term.id)
                            .and_then(|element| element.name())
                            .and_then(crate::text::marked_language)
                            .map(str::to_owned),
                        None => Some(crate::text::NO_LANGUAGE.to_owned()),
                    }
                }),
            }),
    );
    if let Some(nodes) = nodes {
        found.extend(acronyms(document, glossary, terms, nodes));
    }
    found
}

/// AF-GLOS-001: one finding per text that two or more terms have, naming
/// each of them. A term with an empty text is found nowhere (L3).
fn same_text(terms: &[&crate::Term]) -> Vec<Finding> {
    let mut order: Vec<&str> = Vec::new();
    let mut by_text: HashMap<&str, Vec<String>> = HashMap::new();
    for term in terms.iter().filter(|term| !term.value.is_empty()) {
        let ids = by_text.entry(term.value.as_str()).or_default();
        if ids.is_empty() {
            order.push(&term.value);
        }
        ids.push(term.id.clone());
    }
    order
        .into_iter()
        .filter_map(|value| {
            let ids = by_text.remove(value)?;
            (ids.len() > 1).then(|| Finding {
                rule: Rule::SameText,
                elements: ids,
                text: value.to_owned(),
                // A term's text is in no language (LG7).
                language: Some(Some(crate::text::NO_LANGUAGE.to_owned())),
            })
        })
        .collect()
}

/// Whether the term `id` has a definition in some language: a value of its
/// description that reads as something.
fn has_definition(document: &Document, id: &str) -> bool {
    document
        .get(id)
        .and_then(|term| term.descriptions().next())
        .and_then(|description| description.content())
        .is_some_and(|content| {
            content.values().iter().any(|value| {
                text::value_text(document, value).is_some_and(|text| !text.trim().is_empty())
            })
        })
}

/// AF-GLOS-003: for each node, each acronym its statement has in any of its
/// languages that no term's text is and no occurrence covers, once, in the
/// order first found. The GSN identifier of any node is not an acronym, nor
/// is the number of a document of the case ([`document_numbers`]), nor is one
/// a term too long to be looked for contains, which may cover it.
fn acronyms(
    document: &Document,
    glossary: &Glossary,
    terms: &[&crate::Term],
    nodes: &[Node<'_>],
) -> Vec<Finding> {
    let matcher = Matcher::new(glossary);
    let mut texts: HashSet<&str> = terms.iter().map(|term| term.value.as_str()).collect();
    texts.extend(glossary.not_looked_for().flat_map(|term| {
        acronym_spans(&term.value)
            .into_iter()
            .map(|(start, end)| &term.value[start..end])
    }));
    let identifiers: HashSet<&str> = nodes.iter().map(|node| node.identifier).collect();
    let numbers = document_numbers(document);
    let mut found = Vec::new();
    for node in nodes {
        // The statement drawn: its own, or its term's definition (T4).
        let Some(content) = document
            .get(node.statement_of.unwrap_or(node.id))
            .and_then(|element| element.descriptions().next())
            .and_then(|description| description.content())
        else {
            continue;
        };
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for value in content.values() {
            let Some(statement) = text::value_text(document, value) else {
                continue;
            };
            let occurrences = matcher.find(statement);
            for (start, end) in acronym_spans(statement) {
                let word = &statement[start..end];
                let covered = occurrences
                    .iter()
                    .any(|occurrence| occurrence.start < end && start < occurrence.end);
                if covered
                    || texts.contains(word)
                    || identifiers.contains(word)
                    || numbers.contains(word)
                    || numbers.contains(versioned(statement, start, end))
                {
                    continue;
                }
                if seen.insert(word.to_owned()) {
                    found.push(Finding {
                        rule: Rule::UndefinedAcronym,
                        elements: vec![node.id.to_owned()],
                        text: word.to_owned(),
                        language: Some(crate::text::marked_language(value).map(str::to_owned)),
                    });
                }
            }
        }
    }
    found
}

/// The byte spans of the acronyms of `text`: each run of letters, digits,
/// combining marks, `_` and `-`, Han, hiragana and katakana excepted, with
/// `_` and `-` taken off its ends, that is two or more characters, all ASCII
/// capital letters, digits, `_` and `-`, with at least one letter. So an
/// ASCII acronym is found between kana and kanji, and none in a word with
/// other letters in it ("SÄKERHET"), composed or decomposed.
pub fn acronym_spans(text: &str) -> Vec<(usize, usize)> {
    let in_run = |character: char| {
        (character.is_alphanumeric() && !crate::is_cjk(character))
            || crate::is_combining(character)
            || character == '_'
            || character == '-'
    };
    let mut spans = Vec::new();
    let mut start: Option<usize> = None;
    for (at, character) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        match (start, in_run(character)) {
            (None, true) => start = Some(at),
            (Some(from), false) => {
                start = None;
                let run = &text[from..at];
                let trimmed = run.trim_matches(['_', '-']);
                let offset = from + (run.len() - run.trim_start_matches(['_', '-']).len());
                let acronym = trimmed.len() >= 2
                    && trimmed.chars().any(|c| c.is_ascii_uppercase())
                    && trimmed.chars().all(|c| {
                        c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' || c == '-'
                    });
                if acronym {
                    spans.push((offset, offset + trimmed.len()));
                }
            }
            _ => {}
        }
    }
    spans
}

/// The numbers of the case's documents, as the names of its artifacts and
/// resources, not those of a pattern's copy in it (TP14), give them ("Fault injection test report FIT-07"), each as a
/// statement's run reads it. A word no document is named with, "SHA-256",
/// is an acronym to be defined.
fn document_numbers(document: &Document) -> HashSet<&str> {
    document
        .elements()
        .filter(|element| matches!(element.kind(), SacmKind::Artifact | SacmKind::Resource))
        .filter(|element| crate::scope::pattern_package_of(document, *element).is_none())
        .filter_map(|element| element.name())
        .filter_map(|name| text::value_text(document, name))
        .flat_map(|name| {
            acronym_spans(name)
                .into_iter()
                .filter_map(|(start, end)| document_number(name, start, end))
        })
        .collect()
}

/// The document's number that the run `start..end` of `name` is written as,
/// as "FIT-07", "HARA-BRK-01" and "CL-4.2" are: its last part is two digits
/// or more, or a digit that a version follows, which is then part of the
/// number (#1804). "SIL-2", one digit alone, is a level, whose acronym is to
/// be defined, though a document is named "SIL-2.1".
fn document_number(name: &str, start: usize, end: usize) -> Option<&str> {
    let run = &name[start..end];
    let (_, last) = run.rsplit_once('-')?;
    if last.is_empty() || !last.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let number = versioned(name, start, end);
    match last.len() {
        1 => (number != run).then_some(number),
        _ => Some(run),
    }
}

/// The run `start..end` of `text` with the version that follows it, each
/// part a point and digits: "CL-4.2" of the run "CL-4". The run alone where
/// none does: a point that no digit follows ends a sentence.
fn versioned(text: &str, start: usize, end: usize) -> &str {
    let mut to = end;
    while let Some(rest) = text[to..].strip_prefix('.') {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            break;
        }
        to += 1 + digits;
    }
    &text[start..to]
}

#[cfg(test)]
mod tests {
    use super::acronym_spans;

    fn words(text: &str) -> Vec<&str> {
        acronym_spans(text)
            .into_iter()
            .map(|(start, end)| &text[start..end])
            .collect()
    }

    #[test]
    fn an_acronym_is_a_run_of_capitals_digits_and_joiners_with_a_letter() {
        assert_eq!(
            words("The ASIL-D rating of the ECU, per ISO 26262."),
            ["ASIL-D", "ECU", "ISO"]
        );
        // Lower case in the run, or one character, is no acronym.
        assert!(words("ASIL-based, A, Rx, abc").is_empty());
        // The joiners at the ends are taken off.
        assert_eq!(words("-HARA_ and __FMEA"), ["HARA", "FMEA"]);
        // Digits alone are no acronym; a digit in one is.
        assert_eq!(words("26262 and 2oo3 and 1OO2"), ["1OO2"]);
        // Between kana and kanji; full-width letters not read.
        assert_eq!(
            words("ASIL-Dを満たす\u{ff21}\u{ff33}\u{ff29}\u{ff2c}"),
            ["ASIL-D"]
        );
        // A word with other letters in it is no acronym, nor any part of it.
        assert!(words("SÄKERHETSKRAV, NAÏVE, ÜBERWACHUNG").is_empty());
        // Decomposed: a letter, then its combining mark.
        assert!(words("SA\u{308}KERHETSKRAV, NAI\u{308}VE, U\u{308}BERWACHUNG").is_empty());
    }
}
