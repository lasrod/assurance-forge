//! What was typed, as what is looked for (FN4), and where a text holds it.

use std::ops::Range;

use memchr::memmem::Finder;

use crate::fold::{fold, is_japanese, join_lines};
use crate::texts::{Joined, Texts};

/// Every word typed, and each `"phrase"`, in the order typed, once each.
#[derive(Clone, Debug, Default)]
pub(crate) struct Query {
    pub(crate) terms: Vec<Term>,
    /// The words in the order typed, each by its place in `terms`, as often as
    /// typed; `None` where a phrase stands between.
    row: Vec<Option<usize>>,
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
    /// It has letters and digits, as a reference has: a text may separate its
    /// parts otherwise (FN7).
    is_reference: bool,
    /// It was typed as a word, and not between quotation marks.
    is_word: bool,
    /// What else counts as it.
    pub(crate) others: Vec<Other>,
}

/// What a text may have in place of a word typed.
#[derive(Clone, Debug)]
pub(crate) struct Other {
    pub(crate) how: How,
    /// Looked for as a word of its own.
    pub(crate) term: Term,
    /// How far from the word typed, of one spelled nearly the same.
    pub(crate) mistakes: usize,
    /// Of the glossary: what was typed of it, in full.
    pub(crate) for_typed: Option<String>,
}

/// How a word found stands for the one typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum How {
    /// Another form of it: "sensor" for "sensors".
    Form,
    /// A term's name for its text, or its text for its name (FN9).
    Glossary,
    /// Spelled nearly the same (FN8).
    Similar,
}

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
        let typed = join_lines(typed);
        let folded = fold(&typed);
        let mut wholes = vec![folded.trim().trim_matches('"').trim().to_owned()];
        let bare = trimmed(&wholes[0]).to_owned();
        // `[Braking]G4?` keeps the brackets of its module.
        let asked = wholes[0].trim_end_matches(is_punctuation).to_owned();
        wholes.extend([asked, bare]);
        wholes.dedup();
        wholes.retain(|whole| !whole.is_empty());
        let mut query = Self {
            terms: Vec::new(),
            row: Vec::new(),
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
        if kept.is_empty() {
            return;
        }
        let known = self.terms.iter().position(|term| term.folded == kept);
        let place = known.unwrap_or_else(|| {
            self.terms.push(Term::new(typed, kept, is_word));
            self.terms.len() - 1
        });
        // A phrase is looked for as it is written.
        self.terms[place].is_word &= is_word;
        self.row.push(is_word.then_some(place));
    }

    /// The same with what the case has in place of the words: other forms of
    /// them, what its glossary says is the same, and, of a word that is nowhere
    /// in it, those spelled nearly so.
    pub(crate) fn with_others(mut self, texts: &Texts) -> Self {
        for term in self.terms.iter_mut().filter(|term| term.has_forms()) {
            let forms = texts.words().into_iter().flat_map(|words| {
                let forms = words.forms(&term.folded);
                forms.map(|form| Other::new(How::Form, words.written(form).unwrap_or(form), 0))
            });
            term.others = forms.collect();
        }
        for joined in texts.joined.iter() {
            self.join(joined);
        }
        for term in self.terms.iter_mut().filter(|term| term.has_likes()) {
            if texts.has(term) {
                continue;
            }
            let likes = texts.words().into_iter().flat_map(|words| {
                let likes = words.alike(&term.folded);
                likes.map(|(like, mistakes)| {
                    Other::new(How::Similar, words.written(like).unwrap_or(like), mistakes)
                })
            });
            let mut likes: Vec<Other> = likes.collect();
            likes.sort_by(|one, other| {
                let key = |other: &Other| (other.mistakes, other.term.folded.clone());
                key(one).cmp(&key(other))
            });
            likes.dedup_by(|one, other| one.term.folded == other.term.folded);
            term.others.extend(likes);
        }
        self
    }

    /// Lets the one side of `joined` count for the other, where its words stand
    /// together in what was typed.
    fn join(&mut self, joined: &Joined) {
        for (typed, other) in [(&joined.name, &joined.text), (&joined.text, &joined.name)] {
            let folded = fold(typed);
            let words: Vec<&str> = folded.split_whitespace().map(trimmed).collect();
            let is_it = |places: &&[Option<usize>]| {
                let mut both = places.iter().zip(&words);
                both.all(|(place, word)| place.is_some_and(|at| self.terms[at].folded == *word))
            };
            let is_only_joining = words.iter().all(|word| JOINING.contains(word));
            if words.is_empty() || is_only_joining {
                continue;
            }
            let Some(places) = self.row.windows(words.len()).find(is_it) else {
                continue;
            };
            let mut places: Vec<usize> = places.iter().copied().flatten().collect();
            places.sort_unstable();
            places.dedup();
            for place in places {
                let mut found = Other::new(How::Glossary, other, 0);
                found.for_typed = Some(typed.clone());
                self.terms[place].others.push(found);
            }
        }
    }
}

impl Other {
    fn new(how: How, written: &str, mistakes: usize) -> Self {
        let folded = fold(written);
        Self {
            how,
            term: Term::new(written, folded.trim(), false),
            mistakes,
            for_typed: None,
        }
    }

    /// The places of `text`, folded, that have it as a word of its own, or as
    /// the plural of one.
    pub(crate) fn places<'t>(&'t self, text: &'t str) -> impl Iterator<Item = Range<usize>> + 't {
        self.term.places(text).filter_map(|(place, fit)| {
            let is_plural = || {
                let after = text[place.end..].strip_prefix('s');
                fit == Fit::Start && after.is_some_and(|after| !after.starts_with(in_word))
            };
            (fit == Fit::Whole || is_plural()).then_some(place)
        })
    }
}

fn is_quote(c: char) -> bool {
    matches!(c, '"' | '\u{201C}' | '\u{201D}' | '\u{FF02}')
}

/// `word` without the punctuation of a sentence around it, unless that is all.
/// `.5` keeps its point.
fn trimmed(word: &str) -> &str {
    let after = word.trim_start_matches(is_punctuation);
    let before = &word[..word.len() - after.len()];
    let bare = match before.ends_with('.') && after.starts_with(char::is_numeric) {
        true => &word[before.len() - 1..],
        false => after,
    };
    let bare = bare.trim_end_matches(is_punctuation);
    if bare.is_empty() { word } else { bare }
}

fn is_punctuation(c: char) -> bool {
    ",.;:!?()[]'。、・「」『』".contains(c)
}

/// Whether a phrase of several words is a reference and no sentence: `TR 114`,
/// `第 3 版`; not `within 5`.
fn is_spaced_reference(typed: &str, folded: &str) -> bool {
    let is_part = |c: char| is_japanese(c) || c.is_numeric() || c == ' ';
    let is_code = |(letters, number): (&str, &str)| {
        letters.chars().all(char::is_alphabetic)
            && number.starts_with(char::is_numeric)
            && !number.contains(' ')
            && !typed.chars().any(char::is_lowercase)
    };
    folded.chars().all(is_part) || folded.split_once(' ').is_some_and(is_code)
}

impl Term {
    fn new(typed: &str, folded: &str, is_word: bool) -> Self {
        let has = |is: fn(char) -> bool| folded.chars().any(is);
        Self {
            typed: typed.to_owned(),
            finder: Finder::new(folded).into_owned(),
            is_reference: has(char::is_alphabetic)
                && has(char::is_numeric)
                && (is_word || !folded.contains(' ') || is_spaced_reference(typed, folded)),
            folded: folded.to_owned(),
            is_word,
            others: Vec::new(),
        }
    }

    /// Whether it is an English word that may have other forms.
    fn has_forms(&self) -> bool {
        self.is_word && !self.is_joining() && self.folded.bytes().all(|c| c.is_ascii_lowercase())
    }

    /// Whether another word may be meant by it: never by a number, an
    /// identifier or a Japanese word.
    fn has_likes(&self) -> bool {
        let is_letter = |c: char| c.is_alphabetic() && in_word(c);
        self.is_word && !self.is_joining() && self.folded.chars().all(is_letter)
    }

    /// The places of what was typed and of all that counts as it.
    pub(crate) fn all_places<'t>(
        &'t self,
        text: &'t str,
    ) -> impl Iterator<Item = Range<usize>> + 't {
        let own = self.places(text).map(|(place, _)| place);
        own.chain(self.others.iter().flat_map(|other| other.places(text)))
    }

    /// Whether it has letters and digits, as the reference of a report has.
    pub(crate) fn is_reference(&self) -> bool {
        self.is_reference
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
        self.scan(text, |place| place.end)
    }

    /// The same with those that lie over another: `very very` twice in `very
    /// very very`.
    pub(crate) fn every_place<'t>(
        &'t self,
        text: &'t str,
    ) -> impl Iterator<Item = (Range<usize>, Fit)> + 't {
        self.scan(text, |place| self.after(text, place.start))
    }

    /// The places, where after each the next is looked for from `on`.
    fn scan<'t>(
        &'t self,
        text: &'t str,
        on: impl Fn(&Range<usize>) -> usize + 't,
    ) -> impl Iterator<Item = (Range<usize>, Fit)> + 't {
        let mut from = 0;
        std::iter::from_fn(move || {
            loop {
                let (start, end) = self.next(text, from)?;
                match end.and_then(|end| Some((end, self.fit(text, &(start..end))?))) {
                    Some((end, fit)) => {
                        from = on(&(start..end));
                        return Some((start..end, fit));
                    }
                    None => from = self.after(text, start),
                }
            }
        })
    }

    /// How well it is in `text`, folded, at the best.
    pub(crate) fn best(&self, text: &str) -> Option<Fit> {
        let mut best = None;
        for (_, fit) in self.every_place(text) {
            best = best.max(Some(fit));
            if fit == Fit::Whole {
                break;
            }
        }
        best
    }

    /// Where it ends in `text` when it starts at `start`.
    pub(crate) fn at(&self, text: &str, start: usize) -> Option<usize> {
        let rest = text.get(start..)?;
        let length = if self.is_reference {
            along(&self.folded, rest, false)?
        } else {
            rest.starts_with(&self.folded)
                .then_some(self.folded.len())?
        };
        let end = start + length;
        self.fit(text, &(start..end)).map(|_| end)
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
        let is_digit = |c: Option<char>| c.is_some_and(char::is_numeric);
        // G23 is not G230, and 14 is not in 114.
        if (last.is_numeric() && is_digit(after)) || (first.is_numeric() && is_digit(before)) {
            return None;
        }
        // Nor is 5 in 0.5, or G3 in G3.1.
        if !self.has_whole_numbers(text, place) || self.is_part_of_a_reference(text, place) {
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

impl Term {
    /// Whether a number it starts or ends with is the whole of one in `text`:
    /// 5 is not in 0.5 or .5, and .5 is in 0.5 and not in 12.5. With a second
    /// point it is no decimal (`6.4.2`, `30.12.2026`), and each part is found.
    fn has_whole_numbers(&self, text: &str, place: &Range<usize>) -> bool {
        let is_whole = |own: usize, at: usize| {
            let (own, found) = (Number::at(&self.folded, own), Number::at(text, at));
            let is_same = own.text == found.text || found.points > 1;
            is_same
                || found.text.strip_suffix(own.text).is_some_and(|whole| {
                    own.text.starts_with('.') && whole.chars().all(|c| c == '0')
                })
        };
        let starts = self.folded.strip_prefix('.').unwrap_or(&self.folded);
        let start = self.folded.len() - starts.len();
        let last = self.folded.char_indices().next_back();
        (!starts.starts_with(char::is_numeric) || is_whole(start, place.start + start))
            && last.is_none_or(|(at, c)| !c.is_numeric() || is_whole(at, place.end - c.len_utf8()))
    }

    /// Whether `text` goes on at `place` to another reference: TR-114 to
    /// TR-114B or TR-114-B, and G23 from S-G23. A longer part after a dash is
    /// left to the reader: ISO 26262-3 is a part of ISO 26262.
    fn is_part_of_a_reference(&self, text: &str, place: &Range<usize>) -> bool {
        if !self.is_reference || self.folded.contains('/') {
            return false;
        }
        let mut last = self.folded.chars().rev();
        let ends_in_a_number = last.next().is_some_and(char::is_numeric);
        let starts_as_a_code = self.folded.starts_with(char::is_alphabetic);
        // TR-114A.
        let ends_in_a_letter = starts_as_a_code && last.next().is_some_and(char::is_numeric);
        // One letter, set apart by a dash.
        let is_letter = |chars: &mut dyn Iterator<Item = char>| {
            chars.next().is_some_and(|c| matches!(c, '-' | '_'))
                && chars
                    .next()
                    .is_some_and(|c| c.is_alphabetic() && in_word(c))
                && !chars.next().is_some_and(in_word)
        };
        let (before, after) = (&text[..place.start], &text[place.end..]);
        let goes_on = after.starts_with(in_word);
        (goes_on && (ends_in_a_number || ends_in_a_letter))
            || (ends_in_a_number && is_letter(&mut after.chars()))
            || (starts_as_a_code && is_letter(&mut before.chars().rev()))
    }
}

/// A number, and how many points it has, counted no further than two.
struct Number<'t> {
    text: &'t str,
    points: usize,
}

impl<'t> Number<'t> {
    /// The number the digit at `at` is of, with a point before its first digit
    /// unless that ends a word (`Fig.5`).
    fn at(text: &'t str, at: usize) -> Self {
        let mut points = 0;
        let mut end = at;
        loop {
            let rest = &text[end..];
            end += rest.len() - rest.trim_start_matches(char::is_numeric).len();
            let more = text[end..].strip_prefix('.');
            if points > 1 || !more.is_some_and(|more| more.starts_with(char::is_numeric)) {
                break;
            }
            points += 1;
            end += 1;
        }
        let mut start = at;
        loop {
            start = text[..start].trim_end_matches(char::is_numeric).len();
            let Some(before) = text[..start].strip_suffix('.') else {
                break;
            };
            let is_word = before.ends_with(|c: char| c.is_alphabetic() || c == '.');
            if points > 1 || is_word {
                break;
            }
            points += 1;
            start -= 1;
            if !before.ends_with(char::is_numeric) {
                break;
            }
        }
        Self {
            text: &text[start..end],
            points,
        }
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
    let is_unit = term.contains('/');
    let mut term = term.char_indices().peekable();
    let whole = text;
    let mut text = text.char_indices().peekable();
    // The characters matched last: a run of letters, or one digit.
    let mut before = None;
    let mut is_exponent = false;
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
            // 1e-5 is not 1e5.
            is_exponent = wanted == 'e' && before.is_some_and(char::is_numeric);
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
            '-' | '_' => {
                !is_exponent
                    && (meet(before, next) || (before.is_alphabetic() && next.is_alphabetic()))
            }
            '.' => meet(before, next),
            // m/s² is typed m/s2.
            '^' => is_unit && before.is_alphabetic() && (next.is_numeric() || next == '-'),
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

pub(crate) fn in_word(c: char) -> bool {
    c.is_alphanumeric() && !is_japanese(c)
}

/// Whether one is a letter and the other a digit.
fn meet(a: char, b: char) -> bool {
    (a.is_alphabetic() && b.is_numeric()) || (a.is_numeric() && b.is_alphabetic())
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
            ("5", "0.5 s"),
            ("S2", "5.0 m/s²"),
            ("1", "1.4 bar"),
            (".5", "5 bar"),
            ("G3", "G3.1"),
            ("TR-114", "TR-114B"),
            ("G23", "G23A"),
            ("\u{664}", "\u{661}\u{664}"),
            ("10^1", "10\u{B9}\u{B2}"),
            ("10^-1", "10\u{207B}\u{B9}\u{B2}"),
            ("105", "10\u{2062}5"),
            ("\"re-sign form 5\"", "resign form 5"),
            ("\"within 5 s\"", "within5s"),
            ("\"within 5\"", "within-5"),
            ("\"a 5\"", "A5"),
            ("1e5", "1e-5"),
            ("1e-5", "1e5"),
            ("1e5", "1e\u{2212}5"),
            ("105/h", "10\u{2075}/h"),
            ("5", "a limit of .5 bar"),
            ("5", "-.5 bar"),
            (".5", "12.5 bar"),
            ("\"1.2 to 3\"", "1.2 to 3.5"),
            ("\"5 to 6\"", "0.5 to 6.7"),
            ("\"TR 114\"", "TR-114B"),
            ("TR-114A", "TR-114AB"),
            ("TR-114", "TR-114-B"),
            ("G23", "S-G23"),
        ] {
            assert!(fits(typed, text).is_empty(), "{typed} in {text}");
        }
        assert_eq!(fits("10^5", "10\u{2075}"), [Fit::Whole]);
        assert_eq!(fits("m/s2", "5.0 m/s²"), [Fit::Whole]);
        assert_eq!(fits("m/s2", "5.0m/s²"), [Fit::Inside]);
        assert_eq!(fits("m/s²", "5.0 m/s2"), [Fit::Whole]);
        for (typed, text) in [
            ("5", "It takes 5. Then it stops"),
            ("5", "Fig.5"),
            ("26262", "ISO 26262-3"),
            ("ISO26262", "ISO 26262-3"),
            ("BRK-01", "HARA-BRK-01"),
            ("TR-114A", "TR-114A, issue 2"),
            ("1e-5", "1e-5 per hour"),
            (".5", "0.5"),
            ("4", "6.4.2"),
            ("6", "6.4.2"),
            ("2", "6.4.2"),
            ("6.4", "6.4.2"),
            ("2026", "30.12.2026"),
            ("10^12", "10\u{B9}\u{B2}"),
            ("10^-12", "10\u{207B}\u{B9}\u{B2}"),
        ] {
            assert_eq!(fits(typed, text), [Fit::Whole], "{typed} in {text}");
        }
        // However long, it is a reference.
        let long = "X".repeat(100);
        assert_eq!(
            fits(&format!("{long}12"), &format!("{long}-12")),
            [Fit::Whole]
        );
        assert!(fits(&format!("{long}12"), &format!("S{long}12")).is_empty());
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
    fn a_line_broken_in_a_japanese_word_breaks_no_search() {
        assert_eq!(typed("単一\n故障"), ["単一故障"]);
        assert_eq!(typed("単一 故障"), ["単一", "故障"]);
        assert_eq!(typed("single\nfailure"), ["single", "failure"]);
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
