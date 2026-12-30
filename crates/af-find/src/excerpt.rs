//! The part of a text that shows why it was found.

use std::ops::Range;

use crate::Field;
use crate::texts::Text;

/// How many characters stand before the first word found, and how many the
/// excerpt has at the most, give or take a word.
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
}

impl Excerpt {
    /// Of `text`, where `places` of its folded copy were found.
    pub(crate) fn new(text: &Text, places: Vec<Range<usize>>) -> Self {
        let whole = text.original.as_str();
        let mut places: Vec<_> = places
            .iter()
            .map(|place| text.folded.original(place))
            .collect();
        places.sort_by_key(|place| (place.start, place.end));

        let first = places.first().map_or(0, |place| place.start);
        let start = back(whole, first, BEFORE);
        let end = on(whole, start, LENGTH).max(places.first().map_or(0, |place| place.end));
        let mut pieces = Vec::new();
        let mut at = start;
        for place in places {
            // One word found inside another's place, or past the end.
            let from = place.start.max(at);
            let to = place.end.min(end);
            if from >= to {
                continue;
            }
            push(&mut pieces, &whole[at..from], false);
            push(&mut pieces, &whole[from..to], true);
            at = to;
        }
        push(&mut pieces, &whole[at..end], false);
        Self {
            field: text.field,
            language: text.language.clone(),
            starts_late: start > 0,
            ends_early: end < whole.len(),
            pieces,
        }
    }
}

fn push(pieces: &mut Vec<Piece>, text: &str, found: bool) {
    if text.is_empty() {
        return;
    }
    match pieces.last_mut().filter(|last| last.found == found) {
        Some(last) => last.text.push_str(text),
        None => pieces.push(Piece {
            text: text.to_owned(),
            found,
        }),
    }
}

/// Where an excerpt starts that shows `at`: about `count` characters before
/// it, after a space where there is one.
fn back(text: &str, at: usize, count: usize) -> usize {
    let Some((start, _)) = text[..at].char_indices().rev().nth(count) else {
        return 0;
    };
    let space = text[start..at].find(char::is_whitespace);
    space.map_or(start, |space| {
        let space = start + space;
        space + text[space..].chars().next().map_or(0, char::len_utf8)
    })
}

/// Where one ends that starts at `start`: about `count` characters on, before
/// a space where there is one near.
fn on(text: &str, start: usize, count: usize) -> usize {
    let Some((length, _)) = text[start..].char_indices().nth(count) else {
        return text.len();
    };
    let end = start + length;
    let near = back(text, end, 20);
    let space = text[near..end].rfind(char::is_whitespace);
    space.map_or(end, |space| near + space)
}
