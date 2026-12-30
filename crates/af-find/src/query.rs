//! What was typed, as what is looked for (FN4), and where a text holds it.

use std::ops::Range;

use memchr::memmem::Finder;

use crate::fold::{fold, is_japanese};

/// Every word typed, and each `"phrase"`, in the order typed, once each.
#[derive(Clone, Debug, Default)]
pub(crate) struct Query {
    pub(crate) terms: Vec<Term>,
    /// All of it as one, to compare with an identifier: folded, and folded
    /// without the punctuation around it.
    pub(crate) wholes: Vec<String>,
}

/// One word or phrase.
#[derive(Clone, Debug)]
pub(crate) struct Term {
    /// As typed, for what is said of it.
    pub(crate) typed: String,
    folded: String,
    finder: Finder<'static>,
    /// It has letters and digits, as a reference has, and is no longer than
    /// [`LONGEST_REFERENCE`]: a text may separate its parts otherwise (FN7).
    is_reference: bool,
}

/// The most bytes of a word whose separators may differ from the text's. Any
/// longer is a passage, found as it is written: each place it could start at
/// is read along, so its length bounds what a search costs.
const LONGEST_REFERENCE: usize = 64;

/// The words a question is put with.
const JOINING: [&str; 40] = [
    "a", "about", "an", "and", "are", "as", "at", "be", "by", "can", "did", "do", "does", "for",
    "from", "has", "have", "how", "i", "in", "is", "it", "of", "on", "or", "our", "that", "the",
    "there", "this", "to", "was", "we", "were", "what", "when", "where", "which", "who", "with",
];

/// How well a word of a text is the word looked for. The better, the greater.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Fit {
    Inside,
    Start,
    Whole,
}

impl Query {
    pub(crate) fn new(typed: &str) -> Self {
        let folded = fold(typed);
        let mut wholes = vec![folded.trim().trim_matches('"').trim().to_owned()];
        let bare = trimmed(&wholes[0]).to_owned();
        if bare != wholes[0] {
            wholes.push(bare);
        }
        wholes.retain(|whole| !whole.is_empty());
        let mut query = Self {
            terms: Vec::new(),
            wholes,
        };
        // A quotation mark not closed yet is one still being typed.
        for (index, part) in typed.split(is_quote).enumerate() {
            if index % 2 == 1 {
                query.add(part.trim(), false);
            } else {
                part.split_whitespace()
                    .for_each(|word| query.add(word, true));
            }
        }
        query
    }

    fn add(&mut self, typed: &str, is_word: bool) {
        let folded = fold(typed);
        let folded = folded.trim();
        // "G23?" asks for G23. A word of punctuation alone is kept.
        let kept = if is_word { trimmed(folded) } else { folded };
        if !kept.is_empty() && self.terms.iter().all(|term| term.folded != kept) {
            self.terms.push(Term::new(typed, kept));
        }
    }
}

fn is_quote(c: char) -> bool {
    matches!(c, '"' | '\u{201C}' | '\u{201D}' | '\u{FF02}')
}

/// `word` without the punctuation of a sentence around it, unless that is all.
fn trimmed(word: &str) -> &str {
    let bare = word.trim_matches(|c| ",.;:!?()[]'。、・「」『』".contains(c));
    if bare.is_empty() { word } else { bare }
}

impl Term {
    fn new(typed: &str, folded: &str) -> Self {
        let has = |is: fn(char) -> bool| folded.chars().any(is);
        Self {
            typed: typed.to_owned(),
            finder: Finder::new(folded).into_owned(),
            is_reference: has(char::is_alphabetic)
                && has(|c| c.is_ascii_digit())
                && folded.len() <= LONGEST_REFERENCE,
            folded: folded.to_owned(),
        }
    }

    /// Whether it is a word a question is put with (`how does the …`). It is
    /// looked for as any other, and only counts for nothing in the order of
    /// what has some of the words. `no`, `not` and their like are not among
    /// them: they change a claim.
    pub(crate) fn is_joining(&self) -> bool {
        JOINING.contains(&self.folded.as_str())
    }

    /// The places of `text`, folded, that hold it, in order, none over another.
    pub(crate) fn places<'t>(
        &'t self,
        text: &'t str,
    ) -> impl Iterator<Item = (Range<usize>, Fit)> + 't {
        let mut from = 0;
        std::iter::from_fn(move || {
            loop {
                let (start, end) = self.next(text, from)?;
                match end.and_then(|end| Some((end, self.fit(text, &(start..end))?))) {
                    Some((end, fit)) => {
                        from = end;
                        return Some((start..end, fit));
                    }
                    None => from = self.after(text, start),
                }
            }
        })
    }

    /// Where it could start in `text` from `from` on, and where it then ends,
    /// or `None` when the text goes on otherwise.
    fn next(&self, text: &str, from: usize) -> Option<(usize, Option<usize>)> {
        if self.is_reference {
            let first = self.folded.chars().next()?;
            let start = from + text.get(from..)?.find(first)?;
            return Some((
                start,
                along(&self.folded, &text[start..], false).map(|end| start + end),
            ));
        }
        let start = from + self.finder.find(text.as_bytes().get(from..)?)?;
        Some((start, Some(start + self.folded.len())))
    }

    /// Where to look on after a place at `start` that was none: past the whole
    /// of a number, in which no other place can start.
    fn after(&self, text: &str, start: usize) -> usize {
        let rest = &text[start..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        start + digits.max(rest.chars().next().map_or(1, char::len_utf8))
    }

    /// How well the word at `place` is it, by what stands at either edge, or
    /// `None` where it is only like it.
    fn fit(&self, text: &str, place: &Range<usize>) -> Option<Fit> {
        let before = text[..place.start].chars().next_back();
        let after = text[place.end..].chars().next();
        let first = self.folded.chars().next()?;
        let last = self.folded.chars().next_back()?;
        let is_digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        // G23 is not G230, and 14 is not in 114.
        if (last.is_ascii_digit() && is_digit(after))
            || (first.is_ascii_digit() && is_digit(before))
        {
            return None;
        }
        // No spaces say where a Japanese word starts or ends.
        let goes_on = |other: Option<char>, edge: char| in_word(edge) && other.is_some_and(in_word);
        if !goes_on(before, first) {
            return Some(if goes_on(after, last) {
                Fit::Start
            } else {
                Fit::Whole
            });
        }
        // G4 is not in SG4, and one or two letters are inside most words.
        let is_letter = first.is_alphabetic();
        let is_other = is_letter && self.is_reference && !is_digit(before);
        let is_short = is_letter && self.folded.chars().count() < 3;
        (!is_other && !is_short).then_some(Fit::Inside)
    }
}

/// Whether `typed` and `identifier`, both folded, are one identifier.
pub(crate) fn is_same_identifier(typed: &str, identifier: &str) -> bool {
    typed == identifier || along(typed, identifier, true) == Some(identifier.len())
}

/// Where `term` ends in `text`, which it starts, when a separator may stand,
/// be missing or be another where a letter meets a digit, and a dash between
/// two letters: TR-114, TR114; HW-FMEA-012, HWFMEA012. Between two digits
/// nothing may: TR-1-14 is not TR-114. `any_space`: a space may be missing or
/// stand beside a single letter too, which in a sentence makes `a 5` A5.
fn along(term: &str, text: &str, any_space: bool) -> Option<usize> {
    let mut term = term.char_indices().peekable();
    let whole = text;
    let mut text = text.char_indices().peekable();
    // The characters matched last: a run of letters, or one digit.
    let mut before = None;
    let mut letters = 0;
    let mut end = 0;
    while let Some(&(_, wanted)) = term.peek() {
        let &(at, found) = text.peek()?;
        if wanted == found {
            letters = if wanted.is_alphabetic() {
                letters + 1
            } else {
                0
            };
            before = Some(wanted);
            end = at + found.len_utf8();
            term.next();
            text.next();
            continue;
        }
        let before = before?;
        let next = |at: usize, c: char| whole[at + c.len_utf8()..].chars().next();
        // What is on the far side of the separator, in either.
        let skips = |separator: char, next: char, letters: usize| match separator {
            '-' | '_' => meet(before, next) || (before.is_alphabetic() && next.is_alphabetic()),
            '.' => meet(before, next),
            ' ' => {
                let is_spaced = |c: char| any_space || is_japanese(c);
                meet(before, next) && (letters > 1 || is_spaced(before) || is_spaced(next))
            }
            _ => false,
        };
        let mut ahead = term.clone();
        ahead.next();
        let wanted_next = ahead.peek().map(|&(_, c)| c);
        let letters_from = |at: usize| {
            let rest = whole[at..].chars().take(2);
            rest.filter(|c| c.is_alphabetic()).count()
        };
        let in_text = next(at, found).is_some_and(|next| {
            skips(
                found,
                next,
                letters.max(letters_from(at + found.len_utf8())),
            )
        });
        let in_term = wanted_next.is_some_and(|next| skips(wanted, next, 2));
        if !in_text && !in_term {
            return None;
        }
        if in_text {
            text.next();
        }
        if in_term {
            term.next();
        }
    }
    Some(end)
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() && !is_japanese(c)
}

/// Whether one is a letter and the other a digit.
fn meet(a: char, b: char) -> bool {
    (a.is_alphabetic() && b.is_ascii_digit()) || (a.is_ascii_digit() && b.is_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fits(typed: &str, text: &str) -> Vec<Fit> {
        let query = Query::new(typed);
        assert_eq!(query.terms.len(), 1, "one word: {typed}");
        query.terms[0]
            .places(&fold(text))
            .map(|(_, fit)| fit)
            .collect()
    }

    fn typed(query: &str) -> Vec<String> {
        Query::new(query)
            .terms
            .into_iter()
            .map(|term| term.folded)
            .collect()
    }

    #[test]
    fn words_and_phrases_are_told_apart() {
        assert_eq!(typed("sensor  failure"), ["sensor", "failure"]);
        assert_eq!(
            typed("a \"sensor failure\" b"),
            ["a", "sensor failure", "b"]
        );
        assert_eq!(
            typed("“sensor failure"),
            ["sensor failure"],
            "still being typed"
        );
        assert_eq!(typed("センサー\u{3000}故障"), ["せんさー", "故障"]);
        assert_eq!(typed("not not no"), ["not", "no"], "no word is left out");
        assert_eq!(typed("G23?"), ["g23"]);
        assert_eq!(typed("a - b"), ["a", "-", "b"]);
        assert!(typed("  \"\" ").is_empty());
    }

    #[test]
    fn a_reference_is_found_with_or_without_its_separators() {
        for query in [
            "TR-114",
            "TR114",
            "tr_114",
            "\u{FF34}\u{FF32}\u{FF0D}\u{FF11}\u{FF11}\u{FF14}",
            "\"TR 114\"",
        ] {
            for text in ["TR-114", "TR114", "see TR 114, issue 3", "TR\u{2011}114"] {
                assert_eq!(fits(query, text), [Fit::Whole], "{query} in {text}");
            }
            assert!(fits(query, "TR-115").is_empty(), "{query}");
            assert!(fits(query, "TR-1-14").is_empty(), "{query}");
            assert!(fits(query, "TR-1140").is_empty(), "{query}");
            assert!(fits(query, "STR-114").is_empty(), "{query}");
        }
        assert!(fits("a5", "a 5 m drop").is_empty());
        assert!(fits("14", "1.4").is_empty());
        assert_eq!(fits("5ms", "in 5 ms"), [Fit::Whole]);
    }

    #[test]
    fn what_is_copied_from_a_text_is_found_in_it() {
        for phrase in [
            "within 5 s",
            "40 m",
            "a 5",
            "5.0 m/s²",
            "10\u{207B}\u{2075} per h",
            "SG-3 (a)",
            "第 3 版",
        ] {
            assert_eq!(
                fits(&format!("\"{phrase}\""), phrase),
                [Fit::Whole],
                "{phrase}"
            );
        }
    }

    #[test]
    fn a_number_is_never_a_likeness() {
        for (typed, text) in [
            ("G23", "G230"),
            ("G23", "SG23"),
            ("G-4", "SG-4"),
            ("1.4", "1.45"),
            ("2024", "20245"),
            ("試験1", "試験12"),
            ("3章", "13章"),
            ("105", "10\u{2075}"),
            ("TR-1.14", "TR-114"),
        ] {
            assert!(fits(typed, text).is_empty(), "{typed} in {text}");
        }
        assert_eq!(fits("10^5", "10\u{2075}"), [Fit::Whole]);
        assert_eq!(fits("m/s2", "5.0 m/s²"), [Fit::Whole]);
    }

    #[test]
    fn the_parts_of_a_reference_are_separated_as_one_likes() {
        for (typed, text) in [
            ("HWFMEA012", "HW-FMEA-012"),
            ("HW-FMEA-012", "HWFMEA012"),
            ("HWFMEA-012", "HW_FMEA 012"),
            ("hara-brk01", "HARA-BRK-01"),
            ("TR-114の結果", "TR114の結果"),
            ("第3版", "第 3 版"),
            ("第 3 版", "第3版"),
        ] {
            let typed = if typed.contains(' ') {
                format!("\"{typed}\"")
            } else {
                typed.to_owned()
            };
            assert_eq!(fits(&typed, text), [Fit::Whole], "{typed} in {text}");
        }
    }

    #[test]
    fn an_identifier_is_the_same_however_it_is_spaced() {
        for (typed, identifier) in [("g1", "g 1"), ("g 1", "g1"), ("g-1", "g1"), ("g1.", "g1.")] {
            assert!(
                is_same_identifier(typed, identifier),
                "{typed} and {identifier}"
            );
        }
        for (typed, identifier) in [("g1", "g11"), ("g11", "g1"), ("g1", "sg1"), ("1-1", "11")] {
            assert!(
                !is_same_identifier(typed, identifier),
                "{typed} and {identifier}"
            );
        }
    }

    #[test]
    fn punctuation_around_a_word_is_not_part_of_it() {
        for word in ["[sensor]", "'sensor'", "「sensor」", "(sensor),"] {
            assert_eq!(typed(word), ["sensor"], "{word}");
        }
    }

    #[test]
    fn a_word_fits_best_whole_then_at_its_start_then_inside() {
        assert_eq!(
            fits("sensor", "sensor sensors biosensor"),
            [Fit::Whole, Fit::Start, Fit::Inside]
        );
        assert_eq!(fits("ai", "maintain the AI"), [Fit::Whole]);
        assert!(fits("14", "TR-114").is_empty());
        assert_eq!(fits("114", "TR114"), [Fit::Inside]);
        assert_eq!(fits("FMEA", "FMEAの結果"), [Fit::Whole]);
        assert_eq!(fits("故障", "単一故障の検出"), [Fit::Whole]);
    }

    #[test]
    fn a_place_after_one_that_fails_is_still_found() {
        assert_eq!(fits("tr1", "tr-tr1"), [Fit::Whole]);
        assert_eq!(fits("aab", "aaab"), [Fit::Inside]);
        assert_eq!(fits("\"a b\"", "aa b, a b"), [Fit::Inside, Fit::Whole]);
    }
}
