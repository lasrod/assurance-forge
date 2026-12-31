//! The terms of a guideline's marker, matched as SCCG's `marker_matching`
//! says (0.18.0): every term, in every language, on all text. No language is
//! detected, so mixed text needs no case of its own.

use unicode_normalization::UnicodeNormalization as _;

use crate::catalogue::Catalogue;

/// How a localized term matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    /// Anywhere.
    Substring,
    /// After a digit, or `第` and Japanese numerals.
    AfterNumber,
    /// Before a digit or a letter alone, with no Han character before it.
    BeforeNumber,
}

/// The rules of `marker_matching`, by the names a marker gives them.
const RULES: [(&str, Rule); 3] = [
    ("substring", Rule::Substring),
    ("after_number", Rule::AfterNumber),
    ("before_number", Rule::BeforeNumber),
];

/// The terms of one kind of marker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Terms {
    /// The English ones, in lower case: whole words or phrases.
    english: Vec<String>,
    localized: Vec<(Rule, String)>,
}

impl Terms {
    /// The terms of `guideline`'s markers of `kind`.
    pub(crate) fn of(catalogue: &Catalogue, guideline: &str, kind: &str) -> Self {
        let mut terms = Self::default();
        let markers = catalogue.guideline(guideline).into_iter();
        for marker in markers.flat_map(|found| &found.tool.markers) {
            if marker.kind != kind {
                continue;
            }
            let english = marker.terms.iter().filter(|term| !term.is_empty());
            terms
                .english
                .extend(english.map(|term| term.to_lowercase()));
            for group in &marker.localized_terms {
                let Some((_, rule)) = RULES.iter().find(|(name, _)| *name == group.matching) else {
                    continue;
                };
                let words = group.terms.iter().filter(|term| !term.is_empty());
                terms
                    .localized
                    .extend(words.map(|term| (*rule, term.clone())));
            }
        }
        terms
    }

    /// These English ones alone.
    #[cfg(test)]
    pub(crate) fn words(words: &[&str]) -> Self {
        Self {
            english: words.iter().map(|word| (*word).to_owned()).collect(),
            localized: Vec::new(),
        }
    }

    /// Whether `text` holds one of them, in any language.
    pub(crate) fn are_in(&self, text: &str) -> bool {
        self.words_are_in(&text.to_lowercase()) || self.localized_are_in(text)
    }

    /// Whether `text`, in lower case, holds one of the English ones.
    pub(crate) fn words_are_in(&self, text: &str) -> bool {
        self.english.iter().any(|term| contains_word(text, term))
    }

    /// Whether `part`, a whole part of an address, is one of them, in any
    /// language. A term that needs a number beside it is no whole part.
    pub(crate) fn has_whole(&self, part: &str) -> bool {
        let lower = part.to_lowercase();
        if self.english.contains(&lower) {
            return true;
        }
        if part.is_ascii() {
            return false;
        }
        let part: String = part.nfkc().collect();
        (self.localized.iter()).any(|(rule, term)| *rule == Rule::Substring && *term == part)
    }

    /// Whether `text`, in its own case, holds one of the localized ones.
    pub(crate) fn localized_are_in(&self, text: &str) -> bool {
        // Most text has no character of them: it is not made again.
        if self.localized.is_empty() || text.is_ascii() {
            return false;
        }
        let text: String = text.nfkc().collect();
        self.localized.iter().any(|(rule, term)| {
            text.match_indices(term.as_str()).any(|(at, _)| {
                let (before, after) = (&text[..at], &text[at + term.len()..]);
                match rule {
                    Rule::Substring => true,
                    Rule::AfterNumber => ends_in_number(before),
                    Rule::BeforeNumber => {
                        !before.chars().next_back().is_some_and(is_han) && starts_as_number(after)
                    }
                }
            })
        })
    }
}

/// A digit, or `第` and one or more numerals, with spaces after it or not.
fn ends_in_number(before: &str) -> bool {
    let before = before.trim_end();
    if before.ends_with(|c: char| c.is_ascii_digit()) {
        return true;
    }
    let numerals = |c: char| "一二三四五六七八九十百".contains(c);
    let rest = before.trim_end_matches(numerals);
    rest.len() < before.len() && rest.ends_with('第')
}

/// A digit, or one letter A to Z with no letter after it, with spaces before
/// it or not.
fn starts_as_number(after: &str) -> bool {
    let mut chars = after.trim_start().chars();
    match chars.next() {
        Some(c) if c.is_ascii_digit() => true,
        Some(c) if c.is_ascii_uppercase() => !chars.next().is_some_and(|c| c.is_ascii_alphabetic()),
        _ => false,
    }
}

/// A Han character, by the ranges `marker_matching` gives.
fn is_han(c: char) -> bool {
    matches!(u32::from(c),
        0x3005..=0x3007 | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3FFFF)
}

/// Hiragana and katakana, by the ranges `marker_matching` gives.
fn is_kana(c: char) -> bool {
    matches!(u32::from(c),
        0x3040..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F | 0x1AFF0..=0x1B16F)
}

/// Whether `c` beside an English term makes it part of a longer word: a
/// letter, a digit or an underscore. Japanese is written without spaces, so
/// its characters do not.
fn in_word(c: char) -> bool {
    c == '_' || (c.is_alphanumeric() && !is_han(c) && !is_kana(c))
}

/// Whether `text` holds `term` as a word or words, not inside a longer one.
fn contains_word(text: &str, term: &str) -> bool {
    text.match_indices(term).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(in_word)
            && !text[at + term.len()..].chars().next().is_some_and(in_word)
    })
}

#[cfg(test)]
mod tests {
    use super::{RULES, Rule, Terms, contains_word};
    use crate::catalogue::built_in;

    fn localized(rule: Rule, term: &str) -> Terms {
        Terms {
            english: Vec::new(),
            localized: vec![(rule, term.to_owned())],
        }
    }

    #[test]
    fn an_english_term_is_a_whole_word_beside_japanese_too() {
        for (text, found) in [
            ("最新のwiki", true),
            ("wikiの図", true),
            (
                "\u{FF76}\u{FF80}\u{FF76}\u{FF85}wiki\u{FF76}\u{FF80}\u{FF76}\u{FF85}",
                true,
            ),
            ("a wiki page", true),
            ("wikis", false),
            ("my_wiki", false),
            ("wiki2", false),
            ("éwiki", false),
            ("my wikis and a wiki.", true),
        ] {
            assert_eq!(contains_word(text, "wiki"), found, "{text}");
        }
    }

    #[test]
    fn a_term_after_a_number_follows_a_digit_or_a_numbered_word() {
        let terms = localized(Rule::AfterNumber, "節");
        for (text, found) in [
            ("第4節", true),
            ("\u{FF14} 節", true),
            ("第四十二節", true),
            ("四節", false),
            ("第節", false),
            ("季節", false),
        ] {
            assert_eq!(terms.are_in(text), found, "{text}");
        }
    }

    #[test]
    fn a_term_before_a_number_starts_a_reference() {
        let terms = localized(Rule::BeforeNumber, "表");
        for (text, found) in [
            ("表3", true),
            ("wikiの表 \u{FF13}", true),
            ("表A", true),
            ("表\u{FF21}-1", true),
            ("表AB", false),
            ("表a", false),
            ("代表3名", false),
            ("表に3つ", false),
        ] {
            assert_eq!(terms.are_in(text), found, "{text}");
        }
    }

    /// A rule this does not know would leave its terms out without a word.
    #[test]
    fn every_rule_a_marker_names_is_known() {
        let catalogue = built_in().unwrap_or_else(|error| panic!("{error:?}"));
        let groups = (catalogue.guidelines.iter())
            .flat_map(|guideline| &guideline.tool.markers)
            .flat_map(|marker| &marker.localized_terms);
        let mut seen = 0;
        for group in groups {
            seen += 1;
            assert!(
                RULES.iter().any(|(name, _)| *name == group.matching),
                "{}",
                group.matching
            );
        }
        assert!(seen > 0);
    }
}
