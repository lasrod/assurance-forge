//! Find in a case (#1918; decisions FN1 to FN16 of `docs/roadmap/find.md`):
//! which elements match what was typed, in which order, and why.
//!
//! The texts are read at each search and there is no index (FN15): the largest
//! sample holds about 23,000 characters. What is kept is a copy of them folded
//! ([`Texts`]), made again when the case changes.
//!
//! What a search looks through and what it leaves out are both part of its
//! answer ([`SEARCHED`], [`NOT_SEARCHED`]), so that nothing found is never
//! taken for nothing there (FN13).

mod excerpt;
mod fold;
mod query;
mod texts;

use std::cmp::Reverse;
use std::ops::Range;

use af_gsn::view::NodeKind;

pub use excerpt::{Excerpt, Piece};
pub use texts::Texts;

use query::{Fit, Query, Term};
use texts::{Entry, Text};

/// The most characters a search may have: a paragraph pasted by mistake is
/// refused rather than looked for word by word in every text.
pub const LONGEST: usize = 1_000;

/// Which text of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    Identifier,
    Name,
    Statement,
    /// A description after the first, which the diagram does not draw.
    Description,
}

/// What a search looks through, of each element drawn.
pub const SEARCHED: [Field; 4] = [
    Field::Identifier,
    Field::Name,
    Field::Statement,
    Field::Description,
];

/// What a case has, or leads to, that no search looks through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotSearched {
    /// What the files the case links to hold.
    LinkedContents,
    /// What the evidence cites: its names, locations, versions and dates.
    Evidence,
    Glossary,
    /// The names and descriptions of modules.
    Modules,
    /// The descriptions of lines, and assurance claim points.
    Relationships,
    /// Findings and proposals.
    Review,
    Problems,
    PatternPackages,
    /// What the file holds and the diagram does not draw.
    NotDrawn,
}

pub const NOT_SEARCHED: [NotSearched; 9] = [
    NotSearched::LinkedContents,
    NotSearched::Evidence,
    NotSearched::Glossary,
    NotSearched::Modules,
    NotSearched::Relationships,
    NotSearched::Review,
    NotSearched::Problems,
    NotSearched::PatternPackages,
    NotSearched::NotDrawn,
];

/// Why the results of a group are in it, the most certain first (FN3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupKind {
    /// The element whose identifier was typed.
    Identifier,
    /// Every word typed, in one text or in several of the element.
    AllWords,
    /// At least one of the words typed, and not all (FN5).
    SomeWords,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The groups that hold something, in their order.
    pub groups: Vec<Group>,
    /// The words typed that no element has.
    pub nowhere: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub kind: GroupKind,
    /// How many there are, however many `hits` gives.
    pub count: usize,
    pub hits: Vec<Hit>,
}

/// An element found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// The SACM id.
    pub id: String,
    pub kind: NodeKind,
    /// As it is shown, `[Module]G1` where two modules have one.
    pub identifier: String,
    pub name: Option<String>,
    pub name_language: Option<String>,
    /// The module that holds it: its SACM id and its identifier.
    pub module: Option<(String, String)>,
    /// What it stands under: each element it supports, is in the context of
    /// or challenges, by SACM id and identifier, in the file's order.
    pub parents: Vec<(String, String)>,
    /// The text that shows best why it was found: the one with the most of
    /// the words. `None` when it has no text but its identifier.
    pub excerpt: Option<Excerpt>,
    /// The words typed that it does not have, as typed.
    pub lacks: Vec<String>,
}

/// Nothing was looked for: more than [`LONGEST`] characters were typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooLong;

/// Finds `typed` in `texts`, at most `limit` hits a group. Of two texts that
/// show a match as well, the one in `reads`, the language on screen, is shown.
pub fn find(texts: &Texts, typed: &str, reads: &str, limit: usize) -> Result<Found, TooLong> {
    if typed.chars().nth(LONGEST).is_some() {
        return Err(TooLong);
    }
    let query = Query::new(typed);
    let matches: Vec<Match<'_>> = texts
        .entries
        .iter()
        .map(|entry| Match::new(entry, &query, reads))
        .collect();
    let mut held = vec![0_u64; query.terms.len()];
    for found in &matches {
        for (count, place) in held.iter_mut().zip(&found.best) {
            *count += u64::from(place.is_some());
        }
    }

    let (mut exact, mut all, mut some) = (Vec::new(), Vec::new(), Vec::new());
    for found in matches {
        if found.entry.is_named(&query) {
            exact.push(found);
        } else if !found.best.is_empty() && found.best.iter().all(Option::is_some) {
            all.push(found);
        } else if found.best.iter().any(Option::is_some) {
            some.push(found);
        }
    }
    // Each sort keeps the file's order among equals. An away element repeats
    // the identifier of the one it cites, which comes first.
    exact.sort_by_key(|found| found.entry.is_away);
    all.sort_by_key(|found| Reverse(found.score()));
    some.sort_by_key(|found| Reverse((found.rarity(&query, &held), found.score())));

    // What was typed is an identifier, not words: `[Braking]G1`.
    let is_words = exact.is_empty();
    let nowhere = query
        .terms
        .iter()
        .zip(&held)
        .filter(|(_, count)| is_words && **count == 0)
        .map(|(term, _)| term.typed.clone())
        .collect();
    let groups = [
        (GroupKind::Identifier, exact),
        (GroupKind::AllWords, all),
        (GroupKind::SomeWords, some),
    ]
    .into_iter()
    .filter(|(_, found)| !found.is_empty())
    .map(|(kind, found)| Group {
        kind,
        count: found.len(),
        hits: found
            .iter()
            .take(limit)
            .map(|found| found.hit(&query, kind))
            .collect(),
    })
    .collect();
    Ok(Found { groups, nowhere })
}

/// What one element has of what was typed.
struct Match<'t> {
    entry: &'t Entry,
    /// For each word, how well its best text has it: the field's weight by
    /// the fit's.
    best: Vec<Option<u32>>,
    /// The text to show, and where it has each word.
    shown: Option<(&'t Text, Vec<Vec<Range<usize>>>)>,
    /// One text has all the words.
    together: bool,
    /// One text has them next to one another, in the order typed.
    in_a_row: bool,
}

impl<'t> Match<'t> {
    fn new(entry: &'t Entry, query: &Query, reads: &str) -> Self {
        let mut found = Self {
            entry,
            best: vec![None; query.terms.len()],
            shown: None,
            together: false,
            in_a_row: false,
        };
        let mut shown_by = None;
        for text in &entry.texts {
            let mut places = Vec::with_capacity(query.terms.len());
            let mut score = 0;
            for (term, best) in query.terms.iter().zip(&mut found.best) {
                let mut fits = None;
                let mut at = Vec::new();
                for (place, fit) in term.places(&text.folded.text) {
                    fits = fits.max(Some(fit));
                    at.push(place);
                }
                let worth = fits.map(|fit| weight(text.field) * quality(fit));
                *best = (*best).max(worth);
                score += worth.unwrap_or_default();
                places.push(at);
            }
            let has = places.iter().filter(|at| !at.is_empty()).count();
            if has == 0 {
                continue;
            }
            if has == places.len() && has > 1 {
                found.together = true;
                found.in_a_row |= is_in_a_row(&places);
            }
            let is_read = text.is_in(reads);
            // An identifier is on the row already.
            let by = Some((text.field != Field::Identifier, has, is_read, score));
            if by > shown_by {
                shown_by = by;
                found.shown = Some((text, places));
            }
        }
        found
    }

    fn score(&self) -> u32 {
        let words: u32 = self.best.iter().flatten().sum();
        words + 20 * u32::from(self.together) + 40 * u32::from(self.in_a_row)
    }

    /// The rarer the words it has, the greater (FN5): each counts for one over
    /// how many elements have it, and one that only joins others for nothing.
    fn rarity(&self, query: &Query, held: &[u64]) -> u64 {
        self.best
            .iter()
            .zip(&query.terms)
            .zip(held)
            .filter(|((best, term), _)| best.is_some() && !term.is_joining())
            .map(|(_, count)| 1_000_000 / count.max(&1))
            .sum()
    }

    fn hit(&self, query: &Query, group: GroupKind) -> Hit {
        let entry = self.entry;
        let lacks =
            |(term, best): (&Term, &Option<u32>)| best.is_none().then(|| term.typed.clone());
        // With only its identifier found, the statement says what it is.
        let shown = self
            .shown
            .as_ref()
            .filter(|(text, _)| text.field != Field::Identifier);
        Hit {
            id: entry.id.clone(),
            kind: entry.kind,
            identifier: entry.identifier.clone(),
            name: entry.name.clone(),
            name_language: entry.name_language.clone(),
            module: entry.module.clone(),
            parents: entry.parents.clone(),
            excerpt: match shown {
                Some((text, places)) => Some(Excerpt::new(text, places.concat())),
                None => entry
                    .first_text()
                    .map(|text| Excerpt::new(text, Vec::new())),
            },
            lacks: if group == GroupKind::SomeWords {
                query
                    .terms
                    .iter()
                    .zip(&self.best)
                    .filter_map(lacks)
                    .collect()
            } else {
                Vec::new()
            },
        }
    }
}

fn weight(field: Field) -> u32 {
    match field {
        Field::Identifier => 10,
        Field::Name => 6,
        Field::Statement => 5,
        Field::Description => 3,
    }
}

fn quality(fit: Fit) -> u32 {
    match fit {
        Fit::Whole => 10,
        Fit::Start => 8,
        Fit::Inside => 5,
    }
}

/// Whether a place of each word follows one of the word before, with at most
/// a space between.
fn is_in_a_row(places: &[Vec<Range<usize>>]) -> bool {
    let Some((first, rest)) = places.split_first() else {
        return false;
    };
    first.iter().any(|place| {
        let mut end = place.end;
        rest.iter().all(|next| {
            let at = next.partition_point(|place| place.start < end);
            match next.get(at) {
                Some(place) if place.start <= end + 1 => {
                    end = place.end;
                    true
                }
                _ => false,
            }
        })
    })
}
