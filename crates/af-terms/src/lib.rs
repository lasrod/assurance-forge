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
//! - [`tokens`]: a pattern's parameters as its texts write them, `{command}`
//!   (pattern templates plan, TP5 and TP6).
//! - [`scope`]: a pattern copied into a case, a scope of its own for its
//!   terms, checks and identifiers (TP5, TP13, TP14).
//!
//! It depends on libSACM alone, and does no I/O.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use sacm::model::{AbstractClass, Document, ElementKind as SacmKind, ReferenceEnd, SacmElement};

pub mod edit;
pub mod problems;
pub mod scope;
pub mod text;
pub mod tokens;

/// The longest term looked for in texts, in characters (L3): each place of a
/// text is compared with the terms, and a longer one, in a text nearly like
/// it, would hold the core for as long as a file made to be slow asks.
pub const TERM_LOOKED_FOR_MAX: usize = 1_000;

impl Term {
    /// Whether it is written longer than is looked for in texts
    /// ([`TERM_LOOKED_FOR_MAX`]): its uses are not found, so whoever says
    /// what a text uses says that it was not looked for.
    pub fn too_long_to_find(&self) -> bool {
        self.value.chars().nth(TERM_LOOKED_FOR_MAX).is_some()
    }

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

impl Glossary {
    /// The case's own terms that no text is searched for
    /// ([`Term::too_long_to_find`]).
    pub fn not_looked_for(&self) -> impl Iterator<Item = &Term> {
        self.packages
            .iter()
            .filter(|package| package.pattern.is_none())
            .flat_map(|package| &package.terms)
            .filter(|term| term.too_long_to_find())
    }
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
    /// The SACM id of the pattern package of a case that holds it (TP5,
    /// TP14; [`scope`]): its terms are the pattern's own, matched only in
    /// the pattern's texts and checked apart. `None` for the case's own.
    pub pattern: Option<String>,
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
    /// A pattern's parameter (pattern templates plan, TP5; R34): an
    /// abstract `Term` (§10.11, "placeholders for concrete terms") whose
    /// text is one token, `{command}` ([`tokens::is_token`]).
    pub parameter: bool,
}

/// The glossary of `document` (L1, L2), its definitions in `language`.
pub fn glossary(document: &Document, language: &str) -> Glossary {
    let packages = document
        .elements()
        .filter(|element| is_package(element.kind()))
        .map(|package| {
            let (terms, categories) = held_by(document, package, language);
            let pattern = scope::pattern_package_of(document, package)
                .map(|pattern| pattern.id().as_str().to_owned());
            Package {
                id: package.id().as_str().to_owned(),
                name: name(document, package),
                // A pattern package's glossary is read only (TP14).
                addable: package.kind() == SacmKind::TerminologyPackage && pattern.is_none(),
                terms,
                categories,
                pattern,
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
                name: name(document, element),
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
        name: name(document, element),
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
                    .and_then(|category| name(document, category))
                    .unwrap_or_else(|| category.as_str().to_owned()),
            })
            .collect(),
        source: element.external_reference().map(str::to_owned),
        parameter: is_parameter(element),
    })
}

/// Whether `element` declares a pattern's parameter (TP5; R34): an abstract
/// `Term` whose `value` is one token, braces and all.
pub fn is_parameter(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::Term
        && element.is_abstract()
        && element.value().is_some_and(tokens::is_token)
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

/// An element's name (T2), its term's text for one that is an
/// `ExpressionLangString` (L8); `None` when it has none or it is empty.
fn name(document: &Document, element: SacmElement<'_>) -> Option<String> {
    element
        .name()
        .and_then(|name| text::value_text(document, name))
        .map(str::to_owned)
}

/// One place a text uses a term: the bytes `start..end` of the text, and the
/// SACM id of the term.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub start: usize,
    pub end: usize,
    pub term: Arc<str>,
}

/// Finds the terms of a glossary in texts (L3), made once per glossary.
#[derive(Clone, Debug)]
pub struct Matcher {
    /// Each term's text and id, the longest first; in document order among
    /// texts of one length.
    terms: Vec<(String, Arc<str>, Rule)>,
    /// The terms' texts in the order of their bytes, each once, by the first
    /// term that has it: a place is looked up among them, and not each term
    /// tried there, as a glossary may hold very many.
    sorted: Vec<Sorted>,
    /// Where in `sorted` the texts that start with a character are: only
    /// those can start at a place (H5 of `docs/roadmap/responsiveness.md`).
    by_first: HashMap<char, Starts>,
}

/// The texts of [`Matcher::sorted`] that start with one character.
#[derive(Clone, Debug)]
struct Starts {
    places: Range<usize>,
    /// Whether one of them is found anywhere ([`Rule::Substring`]).
    anywhere: bool,
}

/// A text of [`Matcher::sorted`].
#[derive(Clone, Copy, Debug)]
struct Sorted {
    /// Its term's place in [`Matcher::terms`].
    term: usize,
    /// The longest other text it starts with, by its place in `sorted`.
    within: Option<usize>,
    /// How many texts it starts with.
    depth: usize,
    /// One it starts with, further on than `within`: with it, the longest
    /// no longer than a length is found in a few steps.
    far: Option<usize>,
    /// The longest it starts with that is used where it stands in this
    /// text, at the start of a word (L3). For whole words alone: a text with
    /// one found anywhere in it is found anywhere too.
    fits: Option<usize>,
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
    /// The matcher of `glossary`'s terms, the case's own: a pattern
    /// package's terms are matched only in its own texts (TP5,
    /// [`Matcher::of_pattern`]). A term with an empty text is never found,
    /// nor one of more than [`TERM_LOOKED_FOR_MAX`] characters.
    pub fn new(glossary: &Glossary) -> Self {
        Self::scoped(glossary, None)
    }

    /// The matcher of the terms of the pattern package `pattern` of a case
    /// (TP5): what its own texts are matched against, and nothing of the
    /// case's.
    pub fn of_pattern(glossary: &Glossary, pattern: &str) -> Self {
        Self::scoped(glossary, Some(pattern))
    }

    /// The matcher of the terms of the packages in `pattern`'s scope: the
    /// case's own for `None`.
    fn scoped(glossary: &Glossary, pattern: Option<&str>) -> Self {
        let mut terms: Vec<(String, Arc<str>, Rule)> = glossary
            .packages
            .iter()
            .filter(|package| package.pattern.as_deref() == pattern)
            .flat_map(|package| &package.terms)
            .filter(|term| !term.value.is_empty() && !term.too_long_to_find())
            .map(|term| {
                let rule = if term.value.chars().any(is_cjk) {
                    Rule::Substring
                } else {
                    Rule::Words
                };
                (term.value.clone(), Arc::from(term.id.as_str()), rule)
            })
            .collect();
        // The longest first, so "safety case" is found before "safety".
        terms.sort_by_key(|(value, _, _)| std::cmp::Reverse(value.chars().count()));
        let mut order: Vec<usize> = (0..terms.len()).collect();
        // Stable: of the terms with one text, the first stays first.
        order.sort_by(|a, b| terms[*a].0.cmp(&terms[*b].0));
        order.dedup_by(|a, b| terms[*a].0 == terms[*b].0);
        let mut sorted: Vec<Sorted> = Vec::with_capacity(order.len());
        let mut by_first: HashMap<char, Starts> = HashMap::new();
        for (at, term) in order.into_iter().enumerate() {
            let value = terms[term].0.as_str();
            // What it starts with is the text before it, or one that starts
            // that one: a text between the two starts with it as well.
            let mut within = at.checked_sub(1);
            while let Some(before) = within
                && !value.starts_with(terms[sorted[before].term].0.as_str())
            {
                within = sorted[before].within;
            }
            let substring = terms[term].2 == Rule::Substring;
            sorted.push(match within {
                None => Sorted {
                    term,
                    within,
                    depth: 0,
                    far: None,
                    fits: None,
                },
                Some(before) => {
                    let near = sorted[before];
                    let next = value[terms[near.term].0.len()..].chars().next();
                    let depth = |at: Option<usize>| at.map_or(0, |at| sorted[at].depth);
                    let further = near.far.and_then(|far| sorted[far].far);
                    // Two jumps of one length become one of both.
                    let even = near.far.is_some()
                        && near.depth - depth(near.far) == depth(near.far) - depth(further);
                    Sorted {
                        term,
                        within,
                        depth: near.depth + 1,
                        far: if even { further } else { within },
                        fits: if !next.is_some_and(is_word) {
                            within
                        } else {
                            near.fits
                        },
                    }
                }
            });
            if let Some(first) = value.chars().next() {
                let starts = by_first.entry(first).or_insert(Starts {
                    places: at..at,
                    anywhere: false,
                });
                starts.places.end = at + 1;
                starts.anywhere |= substring;
            }
        }
        Self {
            terms,
            sorted,
            by_first,
        }
    }

    /// The term used at the place `at` of `text` (L3): the longest whose
    /// text is there, at word boundaries where its rule asks them. No term is
    /// tried but it: a glossary may hold very many that each start the next.
    fn used(&self, text: &str, at: usize) -> Option<&(String, Arc<str>, Rule)> {
        let rest = &text[at..];
        let starts = self.by_first.get(&rest.chars().next()?)?;
        let within_word = text[..at].chars().next_back().is_some_and(is_word);
        if within_word && !starts.anywhere {
            return None;
        }
        // The last text not after `rest` starts with every text that `rest`
        // starts with: each stands between the two.
        let places = starts.places.clone();
        let upto = self.sorted[places.clone()].partition_point(|each| self.text(each) <= rest);
        let last = (places.start + upto).checked_sub(1)?;
        if last < places.start {
            return None;
        }
        // The longest of them that `rest` holds whole.
        let shared = shared(self.text(&self.sorted[last]), rest);
        let holds = |at: &usize| self.text(&self.sorted[*at]).len() <= shared;
        let mut longest = Some(last);
        while let Some(at) = longest.filter(|at| !holds(at)) {
            let each = &self.sorted[at];
            longest = each.far.filter(|far| !holds(far)).or(each.within);
        }
        let longest = longest?;
        let each = &self.sorted[longest];
        let (value, _, rule) = &self.terms[each.term];
        let followed = || rest[value.len()..].chars().next().is_some_and(is_word);
        let used = match rule {
            Rule::Substring => Some(longest),
            // What it starts with is of whole words as well.
            Rule::Words if within_word => None,
            Rule::Words if !followed() => Some(longest),
            // Each shorter one is followed in `rest` as in this one's text.
            Rule::Words => each.fits,
        };
        used.map(|used| &self.terms[self.sorted[used].term])
    }

    fn text(&self, each: &Sorted) -> &str {
        &self.terms[each.term].0
    }

    /// Where `text` uses a term (L3): exactly as written, case-sensitive, the
    /// longest term first at each place, no two overlapping, in text order.
    pub fn find(&self, text: &str) -> Vec<Occurrence> {
        let mut found = Vec::new();
        let mut at = 0;
        while at < text.len() {
            let rest = &text[at..];
            #[cfg(test)]
            let hit = if reference::searching() {
                self.terms.iter().find(|(value, _, rule)| {
                    rest.starts_with(value.as_str())
                        && (*rule == Rule::Substring || at_word_bounds(text, at, at + value.len()))
                })
            } else {
                self.used(text, at)
            };
            #[cfg(not(test))]
            let hit = self.used(text, at);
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

/// The matching as it was before H5's index, kept to check that every
/// text is matched the same (P3 of `docs/roadmap/responsiveness.md`):
/// within [`reference::with`], each place tries every term, as before.
#[cfg(test)]
pub(crate) mod reference {
    use std::cell::Cell;

    thread_local! {
        static SEARCHING: Cell<bool> = const { Cell::new(false) };
    }

    /// Whether each place tries every term, as before the index.
    pub(crate) fn searching() -> bool {
        SEARCHING.with(Cell::get)
    }

    /// `run`, with each place trying every term, as before the index.
    pub(crate) fn with<T>(run: impl FnOnce() -> T) -> T {
        SEARCHING.with(|searching| searching.set(true));
        let answer = run();
        SEARCHING.with(|searching| searching.set(false));
        answer
    }
}

/// How many bytes `a` and `b` start alike with.
fn shared(a: &str, b: &str) -> usize {
    const PART: usize = 64;
    let (a, b) = (a.as_bytes(), b.as_bytes());
    // In parts, which are compared at once.
    let parts = a
        .as_chunks::<PART>()
        .0
        .iter()
        .zip(b.as_chunks::<PART>().0)
        .take_while(|(a, b)| a == b)
        .count()
        * PART;
    parts
        + a[parts..]
            .iter()
            .zip(&b[parts..])
            .take_while(|(a, b)| a == b)
            .count()
}

/// Whether the bytes `start..end` of `text` stand at word boundaries: the
/// characters on either side, if any, are not letters or digits, Han,
/// hiragana and katakana counting as neither (L3).
#[cfg(test)]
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
        '\u{3005}'..='\u{3007}'   // 々, 〆, and the zero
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
                pattern: None,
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
                        parameter: false,
                    })
                    .collect(),
            }],
        })
    }

    fn found<'a>(text: &'a str, matcher: &Matcher) -> Vec<(&'a str, String)> {
        matcher
            .find(text)
            .into_iter()
            .map(|occurrence| {
                (
                    &text[occurrence.start..occurrence.end],
                    occurrence.term.to_string(),
                )
            })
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

    /// Every text of `document`: each name, each value of each description
    /// in every language, and each term's text.
    fn texts(document: &Document) -> Vec<String> {
        let mut found = Vec::new();
        for element in document.elements() {
            if let Some(name) = element.name().and_then(|name| name.content()) {
                found.push(name.to_owned());
            }
            for description in element.descriptions() {
                for value in description.content().into_iter().flat_map(|c| c.values()) {
                    found.extend(value.content().map(str::to_owned));
                }
            }
            found.extend(element.value().map(str::to_owned));
        }
        found
    }

    #[test]
    fn h5_every_text_is_matched_as_before_the_index() {
        // H5: trying only the terms that start with the character at each
        // place finds what trying every term found, in every sample's text
        // with its own glossary and with one of many terms, Latin and
        // Japanese, and in texts made to catch the edges.
        let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
        let mut names: Vec<String> = std::fs::read_dir(&folder)
            .unwrap_or_else(|error| panic!("setup: {folder}: {error}"))
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.ends_with(".sacm.xmi"))
            .collect();
        names.sort();
        assert!(names.len() >= 20, "setup: {names:?}");
        let qualifiers = [
            "primary",
            "rear",
            "low-speed",
            "主",
            "冗長",
            "前輪",
            "ODD",
            "_x",
            "-",
        ];
        let things = [
            "brake unit",
            "brake",
            "センサ",
            "ブレーキ制御装置",
            "",
            " ",
            "é",
            "e\u{301}",
        ];
        let mut many: Vec<(String, String)> = Vec::new();
        for (q, qualifier) in qualifiers.iter().enumerate() {
            for (t, thing) in things.iter().enumerate() {
                many.push((format!("t{q}-{t}"), format!("{qualifier} {thing}")));
                many.push((format!("j{q}-{t}"), format!("{qualifier}{thing}")));
            }
            many.push((format!("q{q}"), (*qualifier).to_owned()));
        }
        many.push(("empty".to_owned(), String::new()));
        // Texts that each start the next, two of them alike.
        for (id, value) in [
            ("n1", "a"),
            ("n2", "a b"),
            ("n3", "a b c"),
            ("n4", "a b"),
            ("n5", "a bc"),
            ("n6", "{a"),
            ("n7", "{a}"),
        ] {
            many.push((id.to_owned(), value.to_owned()));
        }
        let pairs: Vec<(&str, &str)> = many
            .iter()
            .map(|(id, value)| (id.as_str(), value.as_str()))
            .collect();
        let made = matcher(&pairs);
        let mut corpus: Vec<String> = vec![
            "The primary brake unit and the rear brake, at low-speed, in its ODD.".to_owned(),
            "主ブレーキ制御装置と冗長センサ、前輪 brake unitは安全である。".to_owned(),
            "ODDODD _x_x -primary- e\u{301} é rear-brake primarybrake".to_owned(),
            String::new(),
            "a b c, a b, a b d, a bcd, a, ab, a b cd, {a}{a {a}b".to_owned(),
        ];
        for name in &names {
            let bytes = std::fs::read(format!("{folder}/{name}"))
                .unwrap_or_else(|error| panic!("setup: {name}: {error}"));
            let options = sacm::xmi::ReadOptions::default().with_mode(sacm::xmi::Mode::Strict);
            let document = sacm::xmi::read(&bytes, &options)
                .unwrap_or_else(|error| panic!("setup: {name}: {error:?}"))
                .into_document();
            let own = Matcher::new(&glossary(&document, "en"));
            let texts = texts(&document);
            for text in &texts {
                for matcher in [&own, &made] {
                    let indexed = matcher.find(text);
                    let searched = reference::with(|| matcher.find(text));
                    assert_eq!(indexed, searched, "{name}: {text}");
                }
            }
            corpus.extend(texts);
        }
        let mut found = 0;
        for text in &corpus {
            let indexed = made.find(text);
            found += indexed.len();
            assert_eq!(indexed, reference::with(|| made.find(text)), "{text}");
        }
        assert!(found > 100, "setup: {found} uses found");
    }

    /// Every glossary of texts that start one another, in Latin letters and
    /// kana, finds in every text what trying each term finds: the links
    /// between the terms leave out none that is used, and find no other.
    #[test]
    fn h5_terms_that_start_one_another_are_matched_as_each_tried() {
        let mut state = 1_u64;
        let mut pick = |of: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            usize::try_from(state >> 33).unwrap_or_default() % of
        };
        let mut found = 0;
        for round in 0..3000 {
            let letters = [["a", "b", " "], ["a", "あ", " "], ["a", "a", "a "]][round % 3];
            let mut word =
                |most: usize| -> String { (0..=pick(most)).map(|_| letters[pick(3)]).collect() };
            let long = word(40);
            let mut texts: Vec<String> = (0..8).map(|_| word(6)).collect();
            texts.extend((1..=long.len()).filter_map(|end| long.get(..end).map(str::to_owned)));
            let ids: Vec<String> = (0..texts.len()).map(|at| format!("t{at}")).collect();
            let pairs: Vec<(&str, &str)> = ids
                .iter()
                .zip(&texts)
                // Some left out, so that the links pass over lengths.
                .filter(|_| word(1).len() == 1)
                .map(|(id, text)| (id.as_str(), text.as_str()))
                .collect();
            let made = matcher(&pairs);
            for text in [long.clone(), format!("{}{long}", word(5)), word(60)] {
                let indexed = made.find(&text);
                found += indexed.len();
                assert_eq!(
                    indexed,
                    reference::with(|| made.find(&text)),
                    "{pairs:?}: {text}"
                );
            }
        }
        assert!(found > 10_000, "setup: {found} uses found");
    }

    /// The limit counts characters, not bytes, of any script.
    #[test]
    fn l3_a_term_of_1000_characters_is_found_and_a_longer_one_is_not() {
        for letter in ["a", "あ"] {
            for (length, uses) in [(1000, 1), (1001, 0)] {
                let long = letter.repeat(length);
                let made = matcher(&[("long", &long)]);
                assert_eq!(made.find(&long).len(), uses, "{length} {letter}");
            }
            // A shorter one in its place is found as if it were alone.
            let long = format!("{} brake", letter.repeat(1000));
            let made = matcher(&[("long", &long), ("brake", "brake")]);
            let found = made.find(&long);
            assert_eq!(found.len(), 1);
            assert_eq!(&*found[0].term, "brake");
        }
    }

    #[test]
    fn l3_an_empty_term_is_never_found() {
        let terms = matcher(&[("empty", "")]);
        assert_eq!(found("anything", &terms), []);
    }
}
