//! The part of a text that shows why it was found.

use std::ops::Range;

use crate::Field;
use crate::fold::is_japanese;
use crate::query::Term;
use crate::texts::Text;

/// How wide what stands before the word shown is, and how wide the excerpt is
/// at the most, give or take a word: a Japanese character is two wide.
const BEFORE: usize = 40;
const LENGTH: usize = 160;

/// A text, or the part of it around what was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Excerpt {
    pub field: Field,
    /// The text's `lang`, or `None` when it has none.
    pub language: Option<String>,
    /// Text was left out before it, and after it.
    pub starts_late: bool,
    pub ends_early: bool,
    /// The text in order, what was found apart from the rest.
    pub pieces: Vec<Piece>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub text: String,
    pub found: bool,
    /// What it is of a document cited, where its words do not say so.
    pub part: Option<Part>,
}

/// A part of what is said of a document cited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Version,
    Date,
}

impl Excerpt {
    /// Of `text`, around `centre`, a place in its folded copy, with what is
    /// found of `terms` in the part shown.
    pub(crate) fn new(text: &Text, terms: &[Term], centre: usize) -> Self {
        let whole = text.original.as_str();
        let centre = text.folded.original(&(centre..centre + 1));
        // "Context C1 is marked defeated", of a line to C1, names the wrong thing.
        let start = match text.is_name {
            true => 0,
            false => back(whole, centre.start.min(whole.len()), BEFORE),
        };
        let end = on(whole, start, LENGTH).max(centre.end.min(whole.len()));
        let mut places: Vec<_> = terms
            .iter()
            .flat_map(|term| {
                term.all_places(&text.folded.text)
                    .map(|place| text.folded.original(&place))
                    .filter(|place| place.end > start && place.start < end)
            })
            .collect();
        places.sort_by_key(|place: &Range<usize>| (place.start, place.end));
        let mut pieces = Vec::new();
        let mut at = start;
        for place in places {
            // One word found inside another's place, or past the end.
            let from = place.start.max(at);
            let to = place.end.min(end);
            if from >= to {
                continue;
            }
            push(&mut pieces, text, at..from, false);
            push(&mut pieces, text, from..to, true);
            at = to;
        }
        push(&mut pieces, text, at..end, false);
        Self {
            field: text.field,
            language: text.language.clone(),
            starts_late: start > 0,
            ends_early: end < whole.len(),
            pieces,
        }
    }
}

/// Puts `range` of `text` at the end, cut where a part of it starts or ends.
fn push(pieces: &mut Vec<Piece>, text: &Text, range: Range<usize>, found: bool) {
    let mut at = range.start;
    while at < range.end {
        let next = text.parts.iter().find(|(_, place)| at < place.end);
        let (part, end) = match next {
            Some((part, place)) if place.start <= at => (Some(*part), place.end),
            Some((_, place)) => (None, place.start),
            None => (None, range.end),
        };
        let end = end.min(range.end);
        let words = &text.original[at..end];
        match pieces.last_mut() {
            Some(last) if last.found == found && last.part == part => last.text.push_str(words),
            _ => pieces.push(Piece {
                text: words.to_owned(),
                found,
                part,
            }),
        }
        at = end;
    }
}

fn width(c: char) -> usize {
    if is_japanese(c) { 2 } else { 1 }
}

/// Where an excerpt starts that shows `at`: about `wide` before it, after a
/// space where there is one.
fn back(text: &str, at: usize, wide: usize) -> usize {
    let mut left = wide;
    let start = text[..at].char_indices().rev().find_map(|(index, c)| {
        let after = index + c.len_utf8();
        match left.checked_sub(width(c)) {
            Some(rest) => {
                left = rest;
                None
            }
            None => Some(after),
        }
    });
    let Some(start) = start else {
        return 0;
    };
    let space = text[start..at].find(char::is_whitespace);
    space.map_or(start, |space| {
        let space = start + space;
        space + text[space..].chars().next().map_or(0, char::len_utf8)
    })
}

/// Where one ends that starts at `start`: about `wide` on, before a space where
/// there is one near.
fn on(text: &str, start: usize, wide: usize) -> usize {
    let mut left = wide;
    let end =
        text[start..]
            .char_indices()
            .find_map(|(index, c)| match left.checked_sub(width(c)) {
                Some(rest) => {
                    left = rest;
                    None
                }
                None => Some(start + index),
            });
    let Some(end) = end else {
        return text.len();
    };
    let near = back(text, end, 20);
    let space = text[near..end].rfind(char::is_whitespace);
    space.map_or(end, |space| near + space)
}
