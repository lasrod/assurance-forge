//! What was typed, as what is looked for (FN4), and where a text holds it.

use std::ops::Range;

use crate::fold::{fold, is_japanese};

/// Every word typed, and each `"phrase"`, in the order typed, once each.
#[derive(Clone, Debug, Default)]
pub(crate) struct Query {
    pub(crate) terms: Vec<Term>,
    /// All of it, folded, and as one term, to compare with an identifier.
    pub(crate) folded: String,
    pub(crate) whole: Option<Term>,
}

/// One word or phrase.
#[derive(Clone, Debug)]
pub(crate) struct Term {
    /// As typed, for what is said of it.
    pub(crate) typed: String,
    folded: String,
    /// `folded` cut where a letter meets a digit. Between two parts a text may
    /// have a separator or none: TR-114, TR114 (FN7).
    parts: Vec<String>,
    japanese: bool,
}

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
        let folded = trimmed(fold(typed).trim()).to_owned();
        let mut query = Self {
            terms: Vec::new(),
            whole: Term::phrase(&folded),
            folded,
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
    let bare = word.trim_matches(|c| {
        matches!(
            c,
            ',' | '.' | ';' | ':' | '!' | '?' | '(' | ')' | '。' | '、'
        )
    });
    if bare.is_empty() { word } else { bare }
}

impl Term {
    /// All of `folded` as one phrase, or `None` when there is nothing of it.
    pub(crate) fn phrase(folded: &str) -> Option<Self> {
        (!folded.is_empty()).then(|| Self::new(folded, folded))
    }

    fn new(typed: &str, folded: &str) -> Self {
        let japanese = folded.chars().any(is_japanese);
        Self {
            typed: typed.to_owned(),
            parts: if japanese {
                vec![folded.to_owned()]
            } else {
                parts(folded)
            },
            folded: folded.to_owned(),
            japanese,
        }
    }

    /// Whether it is a word a question is put with (`how does the …`). It is
    /// looked for as any other, and only counts for nothing in the order of
    /// what has some of the words. `no`, `not` and their like are not among
    /// them: they change a claim.
    pub(crate) fn is_joining(&self) -> bool {
        JOINING.contains(&self.folded.as_str())
    }

    /// Whether it is all of `text`, a folded identifier.
    pub(crate) fn is_all_of(&self, text: &str) -> bool {
        self.places(text).any(|(place, _)| place == (0..text.len()))
    }

    /// The places of `text`, folded, that hold it, in order, none over another.
    pub(crate) fn places<'t>(
        &'t self,
        text: &'t str,
    ) -> impl Iterator<Item = (Range<usize>, Fit)> + 't {
        let mut from = 0;
        std::iter::from_fn(move || {
            loop {
                let start = from + text.get(from..)?.find(self.parts[0].as_str())?;
                let Some(end) = self.end(text, start) else {
                    from = after(text, start);
                    continue;
                };
                let Some(fit) = self.fit(text, &(start..end)) else {
                    from = after(text, start);
                    continue;
                };
                from = end;
                return Some((start..end, fit));
            }
        })
    }

    /// Where it ends in `text` when it starts at `start`, or `None` when the
    /// parts after the first do not follow.
    fn end(&self, text: &str, start: usize) -> Option<usize> {
        let mut end = start + self.parts[0].len();
        for pair in self.parts.windows(2) {
            let rest = &text[end..];
            let skipped =
                usize::from(!rest.starts_with(&pair[1]) && separates(rest, &pair[0], &pair[1]));
            if !rest[skipped..].starts_with(&pair[1]) {
                return None;
            }
            end += skipped + pair[1].len();
        }
        Some(end)
    }

    fn fit(&self, text: &str, place: &Range<usize>) -> Option<Fit> {
        // No spaces say where a Japanese word starts.
        if self.japanese {
            return Some(Fit::Whole);
        }
        let before = text[..place.start].chars().next_back();
        let after = text[place.end..].chars().next();
        let first = self.folded.chars().next()?;
        let last = self.folded.chars().next_back()?;
        let goes_on = |a: Option<char>, b: char| in_word(b) && a.is_some_and(in_word);
        if !goes_on(before, first) {
            return Some(if goes_on(after, last) {
                Fit::Start
            } else {
                Fit::Whole
            });
        }
        // 14 is not in 114, and one or two letters are inside most words.
        let same_number = first.is_ascii_digit() && before.is_some_and(|c| c.is_ascii_digit());
        let is_short = self.folded.chars().count() < 3 && !first.is_ascii_digit();
        (!same_number && !is_short).then_some(Fit::Inside)
    }
}

/// Where the character at `at` ends.
fn after(text: &str, at: usize) -> usize {
    at + text[at..].chars().next().map_or(1, char::len_utf8)
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() && !is_japanese(c)
}

/// Whether `rest` starts with a separator that `before` and `next` may have
/// between them. A space only by a word of two letters: `a 5` is not A5.
fn separates(rest: &str, before: &str, next: &str) -> bool {
    match rest.as_bytes().first() {
        Some(b'-' | b'_' | b'.') => true,
        Some(b' ') => {
            let letters = |part: &str| part.chars().filter(|c| c.is_alphabetic()).count();
            letters(before).max(letters(next)) >= 2
        }
        _ => false,
    }
}

/// `folded` cut where a letter meets a digit, the separator there left out.
fn parts(folded: &str) -> Vec<String> {
    let chars: Vec<char> = folded.chars().collect();
    let mut parts = vec![String::new()];
    let mut index = 0;
    while index < chars.len() {
        let c = chars[index];
        let before = index.checked_sub(1).map(|at| chars[at]);
        let next = chars.get(index + 1).copied();
        let is_separator = matches!(c, '-' | '_' | '.' | ' ');
        if is_separator && before.zip(next).is_some_and(|(a, b)| meet(a, b)) {
            parts.push(String::new());
            index += 1;
            if let (Some(part), Some(next)) = (parts.last_mut(), next) {
                part.push(next);
            }
        } else {
            if before.is_some_and(|before| meet(before, c)) {
                parts.push(String::new());
            }
            if let Some(part) = parts.last_mut() {
                part.push(c);
            }
        }
        index += 1;
    }
    parts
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
        assert_eq!(typed("センサー　故障"), ["せんさー", "故障"]);
        assert_eq!(typed("not not no"), ["not", "no"], "no word is left out");
        assert_eq!(typed("G23?"), ["g23"]);
        assert_eq!(typed("a - b"), ["a", "-", "b"]);
        assert!(typed("  \"\" ").is_empty());
    }

    #[test]
    fn a_reference_is_found_with_or_without_its_separators() {
        for query in ["TR-114", "TR114", "tr_114", "ＴＲ－１１４", "\"TR 114\""] {
            for text in ["TR-114", "TR114", "see TR 114, issue 3", "TR\u{2011}114"] {
                assert_eq!(fits(query, text), [Fit::Whole], "{query} in {text}");
            }
            assert!(fits(query, "TR-115").is_empty(), "{query}");
            assert!(fits(query, "TR-1-14").is_empty(), "{query}");
            assert_eq!(fits(query, "TR-1140"), [Fit::Start], "{query}");
        }
        assert!(fits("a5", "a 5 m drop").is_empty());
        assert!(fits("14", "1.4").is_empty());
        assert_eq!(fits("5ms", "in 5 ms"), [Fit::Whole]);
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
        assert_eq!(fits("tr1", "trtr1"), [Fit::Inside]);
        assert_eq!(fits("aab", "aaab"), [Fit::Inside]);
        assert_eq!(fits("\"a b\"", "aa b, a b"), [Fit::Inside, Fit::Whole]);
    }
}
