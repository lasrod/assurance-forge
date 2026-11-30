//! The case's terminology (milestone 3, step 1; L1 to L4 and L8 of
//! `docs/roadmap/milestone-3-terminology.md`).
//!
//! - [`text`]: how a SACM text reads: the value in the interface language
//!   (T3), and a value that names a term read as the term (L8).
//! - [`glossary`]: every `Term` and `Expression` of every
//!   `TerminologyPackage` of a document, grouped by package (L1, L2).
//! - [`Matcher`]: where a text uses a term, by the matching rules of L3.
//! - [`edit`]: adding, changing and removing terms and categories (W40 to
//!   W43), and what refers to one (L9).
//! - [`problems`]: the glossary's problems, AF-GLOS-001 to 003 (step 4).
//!
//! It depends on libSACM alone, and does no I/O.

use sacm::model::{AbstractClass, Document, ElementKind as SacmKind, ReferenceEnd, SacmElement};

pub mod edit;
pub mod problems;
pub mod text;

impl Term {
    /// What the term is called where a title is shown, as a term context
    /// shows it (T4): its name, or its value when it has none or a name of
    /// spaces only.
    pub fn label(&self) -> &str {
        self.name
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(&self.value)
    }
}

/// The case's glossary: its terminology packages in document order, each
/// with its terms (L1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Glossary {
    pub packages: Vec<Package>,
}

/// A terminology package and the terms and categories it holds, at any
/// depth but within packages of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// The SACM id.
    pub id: String,
    /// Its name (T2); `None` when it has none.
    pub name: Option<String>,
    /// Whether terms and categories are added to it: a `TerminologyPackage`,
    /// not an interface or a binding (W40).
    pub addable: bool,
    pub terms: Vec<Term>,
    pub categories: Vec<Category>,
}

/// A `Category` (§10.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Category {
    /// The SACM id.
    pub id: String,
    /// Its name (T2); `None` when it has none.
    pub name: Option<String>,
    /// How many elements name it as their category.
    pub uses: usize,
}

/// A category a term names: its id, and its name, or its id when it has
/// none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategoryName {
    pub id: String,
    pub name: String,
}

/// Whether a term is a `Term` or an `Expression` (§10.10, §10.11). Both are
/// "terms" to the editor (L1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermKind {
    Term,
    Expression,
}

/// A term as the editor shows it (L2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    /// The SACM id.
    pub id: String,
    pub kind: TermKind,
    /// Its name (T2); `None` when it has none, as the samples' expressions.
    pub name: Option<String>,
    /// Its text: the `value` that is matched (§10.9).
    pub value: String,
    /// Its definition: its `description`, read as T3 reads a statement.
    pub definition: Option<String>,
    /// Its categories (§10.9), in the order it names them.
    pub categories: Vec<CategoryName>,
    /// Its source: a `Term`'s `externalReference` (§10.11).
    pub source: Option<String>,
}

/// The glossary of `document` (L1, L2), its definitions in `language`.
pub fn glossary(document: &Document, language: &str) -> Glossary {
    let packages = document
        .elements()
        .filter(|element| is_package(element.kind()))
        .map(|package| {
            let (terms, categories) = held_by(document, package, language);
            Package {
                id: package.id().as_str().to_owned(),
                name: name(package),
                addable: package.kind() == SacmKind::TerminologyPackage,
                terms,
                categories,
            }
        })
        .collect();
    Glossary { packages }
}

/// The terms and categories a package holds, at any depth but within
/// packages of its own.
fn held_by(
    document: &Document,
    package: SacmElement<'_>,
    language: &str,
) -> (Vec<Term>, Vec<Category>) {
    let mut terms = Vec::new();
    let mut categories = Vec::new();
    let mut stack: Vec<SacmElement<'_>> = package.children().collect();
    stack.reverse();
    while let Some(element) = stack.pop() {
        // A nested package is listed as one of its own.
        if is_package(element.kind()) {
            continue;
        }
        if element.kind() == SacmKind::Category {
            categories.push(Category {
                id: element.id().as_str().to_owned(),
                name: name(element),
                uses: document
                    .referrers(element.id().as_str())
                    .iter()
                    .filter(|referrer| referrer.end() == ReferenceEnd::Category)
                    .count(),
            });
        }
        if let Some(term) = term(document, element, language) {
            terms.push(term);
        }
        if element.kind().is_a(AbstractClass::TerminologyElement) {
            let mut inner: Vec<SacmElement<'_>> = element.children().collect();
            inner.reverse();
            stack.extend(inner);
        }
    }
    (terms, categories)
}

/// `element` as a term (L2), its definition in `language`; `None` when it is
/// no `Term` or `Expression`, or has no `value`. The glossary and a term
/// context (T4) read a term by this one function.
pub fn term(document: &Document, element: SacmElement<'_>, language: &str) -> Option<Term> {
    let kind = match element.kind() {
        SacmKind::Term => TermKind::Term,
        SacmKind::Expression => TermKind::Expression,
        _ => return None,
    };
    Some(Term {
        id: element.id().as_str().to_owned(),
        kind,
        name: name(element),
        value: element.value()?.to_owned(),
        definition: element
            .descriptions()
            .next()
            .and_then(|description| description.content())
            .and_then(|content| text::in_language(document, content.values(), language))
            .map(str::to_owned),
        categories: element
            .references(ReferenceEnd::Category)
            .iter()
            .map(|category| CategoryName {
                id: category.as_str().to_owned(),
                name: document
                    .get(category.as_str())
                    .and_then(name)
                    .unwrap_or_else(|| category.as_str().to_owned()),
            })
            .collect(),
        source: element.external_reference().map(str::to_owned),
    })
}

/// A terminology package: a `TerminologyPackage`, or its interface or
/// binding, which libSACM keeps as kinds of their own (§10.2 to §10.4).
fn is_package(kind: SacmKind) -> bool {
    matches!(
        kind,
        SacmKind::TerminologyPackage
            | SacmKind::TerminologyPackageInterface
            | SacmKind::TerminologyPackageBinding
    )
}

/// An element's name (T2), `None` when it has none or it is empty.
fn name(element: SacmElement<'_>) -> Option<String> {
    element
        .name()
        .and_then(|name| name.content())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// One place a text uses a term: the bytes `start..end` of the text, and the
/// SACM id of the term.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub start: usize,
    pub end: usize,
    pub term: String,
}

/// Finds the terms of a glossary in texts (L3), made once per glossary.
#[derive(Clone, Debug)]
pub struct Matcher {
    /// Each term's text and id, the longest first; in document order among
    /// texts of one length.
    terms: Vec<(String, String, Rule)>,
}

/// How a term's text is found (L3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    /// Only where neither side is a letter or a digit: Latin text.
    Words,
    /// Anywhere: a text with Han, hiragana or katakana in it, which have no
    /// spaces between words.
    Substring,
}

impl Matcher {
    /// The matcher of `glossary`'s terms. A term with an empty text is never
    /// found.
    pub fn new(glossary: &Glossary) -> Self {
        let mut terms: Vec<(String, String, Rule)> = glossary
            .packages
            .iter()
            .flat_map(|package| &package.terms)
            .filter(|term| !term.value.is_empty())
            .map(|term| {
                let rule = if term.value.chars().any(is_cjk) {
                    Rule::Substring
                } else {
                    Rule::Words
                };
                (term.value.clone(), term.id.clone(), rule)
            })
            .collect();
        // The longest first, so "safety case" is found before "safety".
        terms.sort_by_key(|(value, _, _)| std::cmp::Reverse(value.chars().count()));
        Self { terms }
    }

    /// Where `text` uses a term (L3): exactly as written, case-sensitive, the
    /// longest term first at each place, no two overlapping, in text order.
    pub fn find(&self, text: &str) -> Vec<Occurrence> {
        let mut found = Vec::new();
        let mut at = 0;
        while at < text.len() {
            let rest = &text[at..];
            let hit = self.terms.iter().find(|(value, _, rule)| {
                rest.starts_with(value.as_str())
                    && (*rule == Rule::Substring || at_word_bounds(text, at, at + value.len()))
            });
            match hit {
                Some((value, id, _)) => {
                    found.push(Occurrence {
                        start: at,
                        end: at + value.len(),
                        term: id.clone(),
                    });
                    at += value.len();
                }
                None => at += rest.chars().next().map_or(1, char::len_utf8),
            }
        }
        found
    }
}

/// Whether the bytes `start..end` of `text` stand at word boundaries: the
/// characters on either side, if any, are not letters or digits, Han,
/// hiragana and katakana counting as neither (L3).
fn at_word_bounds(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    !before.is_some_and(is_word) && !after.is_some_and(is_word)
}

/// A letter, a digit, `_`, or a combining mark (which is part of the letter
/// before it), that is not Han, hiragana or katakana.
fn is_word(character: char) -> bool {
    (character.is_alphanumeric() || character == '_' || is_combining(character))
        && !is_cjk(character)
}

/// A combining mark: the blocks of combining diacritics, so that "cafe" is
/// not found in a decomposed "café".
pub(crate) fn is_combining(character: char) -> bool {
    matches!(
        character,
        '\u{0300}'..='\u{036F}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE20}'..='\u{FE2F}'
    )
}

/// Han, hiragana or katakana: the scripts Japanese is written in, with no
/// spaces between words.
pub(crate) fn is_cjk(character: char) -> bool {
    matches!(
        character,
        '\u{3005}'..='\u{3007}'   // 々, 〆, 〇
        | '\u{3040}'..='\u{309F}' // hiragana
        | '\u{30A0}'..='\u{30FF}' // katakana, with ー
        | '\u{31F0}'..='\u{31FF}' // katakana phonetic extensions
        | '\u{3400}'..='\u{4DBF}' // Han, extension A
        | '\u{4E00}'..='\u{9FFF}' // Han
        | '\u{F900}'..='\u{FAFF}' // Han compatibility
        | '\u{FF66}'..='\u{FF9F}' // halfwidth katakana
        | '\u{20000}'..='\u{2FA1F}' // Han, extensions B onwards
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matcher(terms: &[(&str, &str)]) -> Matcher {
        Matcher::new(&Glossary {
            packages: vec![Package {
                id: "p".to_owned(),
                name: None,
                addable: true,
                categories: Vec::new(),
                terms: terms
                    .iter()
                    .map(|(id, value)| Term {
                        id: (*id).to_owned(),
                        kind: TermKind::Term,
                        name: None,
                        value: (*value).to_owned(),
                        definition: None,
                        categories: Vec::new(),
                        source: None,
                    })
                    .collect(),
            }],
        })
    }

    fn found<'a>(text: &'a str, matcher: &Matcher) -> Vec<(&'a str, String)> {
        matcher
            .find(text)
            .into_iter()
            .map(|occurrence| (&text[occurrence.start..occurrence.end], occurrence.term))
            .collect()
    }

    #[test]
    fn l3_the_longest_term_first_and_none_overlapping() {
        let terms = matcher(&[("safety", "safety"), ("case", "safety case")]);
        assert_eq!(
            found("A safety case argues safety.", &terms),
            [
                ("safety case", "case".to_owned()),
                ("safety", "safety".to_owned())
            ]
        );
    }

    #[test]
    fn l3_latin_text_only_at_word_boundaries_and_case_sensitive() {
        let terms = matcher(&[("odd", "ODD"), ("hazard", "hazard")]);
        assert_eq!(
            found(
                "In its ODD, not the ODDS; Hazard and hazards, one hazard.",
                &terms
            ),
            [("ODD", "odd".to_owned()), ("hazard", "hazard".to_owned())]
        );
        // Punctuation and the ends of the text are boundaries.
        assert_eq!(found("(ODD)", &terms), [("ODD", "odd".to_owned())]);
        assert_eq!(found("ODD", &terms), [("ODD", "odd".to_owned())]);
        assert_eq!(found("ODD_x", &terms), []);
        // A combining mark is part of the letter before it.
        let cafe = matcher(&[("cafe", "cafe")]);
        assert_eq!(found("cafe\u{301} menu", &cafe), []);
        assert_eq!(found("the cafe menu", &cafe), [("cafe", "cafe".to_owned())]);
    }

    #[test]
    fn l3_a_latin_term_is_found_inside_japanese_text() {
        let terms = matcher(&[("odd", "ODD")]);
        assert_eq!(
            found("ODDにおいて安全", &terms),
            [("ODD", "odd".to_owned())]
        );
        assert_eq!(found("このODDで", &terms), [("ODD", "odd".to_owned())]);
    }

    #[test]
    fn l3_a_japanese_term_is_found_as_a_substring() {
        let terms = matcher(&[("kiken", "危険源"), ("mixed", "ISO 26262準拠")]);
        assert_eq!(
            found("すべての危険源は特定された。", &terms),
            [("危険源", "kiken".to_owned())]
        );
        // A term with Japanese in it is a substring, Latin and all.
        assert_eq!(
            found("XISO 26262準拠Y", &terms),
            [("ISO 26262準拠", "mixed".to_owned())]
        );
    }

    #[test]
    fn l3_an_empty_term_is_never_found() {
        let terms = matcher(&[("empty", "")]);
        assert_eq!(found("anything", &terms), []);
    }
}
