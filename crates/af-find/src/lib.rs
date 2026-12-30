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
use std::collections::HashMap;

use af_gsn::view::NodeKind;

pub use excerpt::{Excerpt, Piece};
pub use texts::Texts;

use query::{Fit, Query, Term};
use texts::{Entry, Text};

/// The most characters a search may have: a paragraph pasted by mistake is
/// refused rather than looked for word by word in every text.
pub const LONGEST: usize = 300;

/// The most elements a hit names that it stands under.
const PARENTS: usize = 3;

/// Which text of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    Identifier,
    Name,
    Statement,
    /// A description after the first, which the diagram does not draw.
    Description,
    /// What it cites: the name, version, date, owner and status of a document,
    /// as one text, or a description of it.
    Cited,
    /// Where what it cites is.
    Location,
}

/// What a search looks through, of each element drawn.
pub const SEARCHED: [Field; 6] = [
    Field::Identifier,
    Field::Name,
    Field::Statement,
    Field::Description,
    Field::Cited,
    Field::Location,
];

/// What a case has, or leads to, that no search looks through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotSearched {
    /// What the files the case links to hold.
    LinkedContents,
    /// The documents and locations the file holds and no element cites.
    Uncited,
    Glossary,
    /// The names and descriptions of modules.
    Modules,
    /// The descriptions of lines, and assurance claim points.
    Relationships,
    /// Findings and proposals.
    Review,
    Problems,
    PatternPackages,
    /// The elements the file holds and the diagram does not draw.
    NotDrawn,
}

pub const NOT_SEARCHED: [NotSearched; 9] = [
    NotSearched::LinkedContents,
    NotSearched::Uncited,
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
    /// What cites the document typed: every word is in what it cites, and one
    /// is a reference (TR-114), or they are the document's whole name. A text
    /// that only mentions the document is in the groups after.
    Cites,
    /// Every word typed, in one text or in several of the element.
    AllWords,
    /// At least one of the words typed, and not all (FN5).
    SomeWords,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
    /// or challenges, by SACM id and identifier, in the file's order. The
    /// first few, and how many more there are.
    pub parents: Vec<(String, String)>,
    pub more_parents: usize,
    /// The text that shows best why it was found: the one with the rarest of
    /// the words. `None` when it has no text but its identifier.
    pub excerpt: Option<Excerpt>,
    /// The words typed that it does not have, as typed.
    pub lacks: Vec<String>,
}

/// Nothing was looked for: more than [`LONGEST`] characters were typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooLong;

/// Whether `typed` is more than [`LONGEST`] characters.
pub fn is_too_long(typed: &str) -> bool {
    typed.chars().nth(LONGEST).is_some()
}

/// Finds `typed` in `texts`, at most `limit` hits a group. Of two texts that
/// show a match as well, the one in `reads`, the language on screen, is shown.
pub fn find(texts: &Texts, typed: &str, reads: &str, limit: usize) -> Result<Found, TooLong> {
    if is_too_long(typed) {
        return Err(TooLong);
    }
    let query = Query::new(typed);
    let read: Vec<Read> = texts
        .sets
        .iter()
        .map(|set| Read::new(set, &query))
        .collect();
    let matches: Vec<Match<'_>> = texts
        .entries
        .iter()
        .map(|entry| Match::new(entry, &read, &query))
        .collect();
    let mut held = vec![0_u64; query.terms.len()];
    for found in &matches {
        for (count, place) in held.iter_mut().zip(&found.read.best) {
            *count += u64::from(place.is_some());
        }
    }

    let (mut exact, mut cites) = (Vec::new(), Vec::new());
    let (mut all, mut some) = (Vec::new(), Vec::new());
    for found in matches {
        if found.entry.is_named(&query) {
            exact.push(found);
        } else if found.cites {
            cites.push(found);
        } else if !found.read.best.is_empty() && found.read.best.iter().all(Option::is_some) {
            all.push(found);
        } else if found.read.best.iter().any(Option::is_some) {
            some.push(found);
        }
    }
    // Each sort keeps the file's order among equals. An away element repeats
    // the identifier of the one it cites, which comes first.
    exact.sort_by_key(|found| found.entry.is_away);
    cites.sort_by_key(|found| found.entry.is_away);
    all.sort_by_cached_key(|found| Reverse(found.score()));
    let worths = worths(&query, &held);
    some.sort_by_cached_key(|found| Reverse((found.rarity(&worths), found.score_of(&query))));

    let mut excerpts = Excerpts {
        texts,
        query: &query,
        worths: &worths,
        reads,
        made: HashMap::new(),
    };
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
        (GroupKind::Cites, cites),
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
            .map(|found| found.hit(&mut excerpts, kind))
            .collect(),
    })
    .collect();
    Ok(Found { groups, nowhere })
}

/// What some texts have of what was typed.
#[derive(Clone, Debug)]
struct Read {
    /// For each word, how well its best text has it: the field's weight by
    /// the fit's.
    best: Vec<Option<u32>>,
    /// One text has all the words.
    together: bool,
    /// One text has them next to one another, in the order typed.
    in_a_row: bool,
    /// One text is of a document whose whole name was typed.
    is_whole_name: bool,
}

impl Read {
    fn new(texts: &[Text], query: &Query) -> Self {
        let mut read = Self {
            best: vec![None; query.terms.len()],
            together: false,
            in_a_row: false,
            is_whole_name: false,
        };
        for text in texts {
            read.is_whole_name |= text.is_named(query);
            let mut has = 0;
            for (term, best) in query.terms.iter().zip(&mut read.best) {
                if let Some(fit) = term.best(&text.folded.text) {
                    has += 1;
                    *best = (*best).max(Some(weight(text.field) * quality(fit)));
                }
            }
            if has > 1 && has == query.terms.len() {
                read.together = true;
                read.in_a_row = read.in_a_row || is_in_a_row(&query.terms, &text.folded.text);
            }
        }
        read
    }

    fn add(&mut self, other: &Self) {
        for (best, other) in self.best.iter_mut().zip(&other.best) {
            *best = (*best).max(*other);
        }
        self.together |= other.together;
        self.in_a_row |= other.in_a_row;
        self.is_whole_name |= other.is_whole_name;
    }
}

/// An element, and what it has of what was typed.
struct Match<'t> {
    entry: &'t Entry,
    read: Read,
    /// It cites the document typed ([`GroupKind::Cites`]).
    cites: bool,
}

impl<'t> Match<'t> {
    fn new(entry: &'t Entry, sets: &[Read], query: &Query) -> Self {
        let all = |places: &[usize]| {
            let mut read = Read::new(&[], query);
            let of = places.iter().filter_map(|&set| sets.get(set));
            of.for_each(|set| read.add(set));
            read
        };
        let mut read = all(&entry.sets);
        let cited = all(&entry.cited);
        let cites = cited.is_whole_name
            || (query.terms.iter().any(Term::is_reference)
                && cited.best.iter().all(Option::is_some));
        read.add(&cited);
        Self { entry, read, cites }
    }

    fn score(&self) -> u32 {
        let words: u32 = self.read.best.iter().flatten().sum();
        words + 20 * u32::from(self.read.together) + 40 * u32::from(self.read.in_a_row)
    }

    /// The same without the words that only join others (FN5).
    fn score_of(&self, query: &Query) -> u32 {
        let best = self.read.best.iter().zip(&query.terms);
        best.filter(|(_, term)| !term.is_joining())
            .filter_map(|(best, _)| *best)
            .sum()
    }

    /// The rarer the words it has, all of them together, the greater (FN5).
    fn rarity(&self, worths: &[u64]) -> u64 {
        let has = self.read.best.iter().zip(worths);
        has.filter(|(best, _)| best.is_some())
            .map(|(_, worth)| worth)
            .sum()
    }

    fn hit(&self, excerpts: &mut Excerpts<'_>, group: GroupKind) -> Hit {
        let entry = self.entry;
        let lacks =
            |(term, best): (&Term, &Option<u32>)| best.is_none().then(|| term.typed.clone());
        Hit {
            id: entry.id.clone(),
            kind: entry.kind,
            identifier: entry.identifier.clone(),
            name: entry.name.clone(),
            name_language: entry.name_language.clone(),
            module: entry
                .module
                .as_ref()
                .map(|module| (module.id.clone(), module.identifier.clone())),
            parents: entry
                .parents
                .iter()
                .take(PARENTS)
                .filter_map(|&place| excerpts.texts.entries.get(place))
                .map(|above| (above.id.clone(), above.identifier.clone()))
                .collect(),
            more_parents: entry.parents.len().saturating_sub(PARENTS),
            excerpt: excerpts.of(entry, group == GroupKind::Cites),
            lacks: if group == GroupKind::SomeWords {
                let terms = excerpts.query.terms.iter();
                terms.zip(&self.read.best).filter_map(lacks).collect()
            } else {
                Vec::new()
            },
        }
    }
}

/// The parts of the texts to show, made as they are needed: elements that show
/// one set of texts show one excerpt of it.
struct Excerpts<'a> {
    texts: &'a Texts,
    query: &'a Query,
    worths: &'a [u64],
    reads: &'a str,
    made: HashMap<usize, Option<(Shows, Excerpt)>>,
}

/// How well a text shows why it was found, the most important first: the rarity
/// of the words it has, how many, whether it is in the language on screen, and
/// how well it has them.
type Shows = (u64, usize, bool, u32);

impl Excerpts<'_> {
    /// Of `entry`, the text that shows best why it was found. An identifier is
    /// on the row already, so with only that found, what says what it is.
    /// Of one found by what it cites, what it cites is shown.
    fn of(&mut self, entry: &Entry, only_cited: bool) -> Option<Excerpt> {
        let mut best: Option<(Shows, usize)> = None;
        let own: &[usize] = if only_cited { &[] } else { &entry.sets };
        for &set in own.iter().chain(&entry.cited) {
            if !self.made.contains_key(&set) {
                let made = self.make(set);
                self.made.insert(set, made);
            }
            if let Some(Some((shows, _))) = self.made.get(&set)
                && best.is_none_or(|(most, _)| *shows > most)
            {
                best = Some((*shows, set));
            }
        }
        if let Some((_, set)) = best {
            let made = self.made.get(&set)?.as_ref()?;
            return Some(made.1.clone());
        }
        let text = entry.first_text(self.texts, self.reads)?;
        Some(Excerpt::new(text, &[], 0))
    }

    /// The text of a set that shows best what was found, around the rarest of
    /// its words.
    fn make(&self, set: usize) -> Option<(Shows, Excerpt)> {
        let mut best: Option<(Shows, &Text, &Term)> = None;
        for text in self.texts.sets.get(set)? {
            if text.field == Field::Identifier {
                continue;
            }
            let (mut rarity, mut has, mut score) = (0, 0, 0);
            let mut rarest = None;
            for (term, &worth) in self.query.terms.iter().zip(self.worths) {
                let Some(fit) = term.best(&text.folded.text) else {
                    continue;
                };
                rarity += worth;
                has += 1;
                score += weight(text.field) * quality(fit);
                if rarest.is_none_or(|(most, _)| worth > most) {
                    rarest = Some((worth, term));
                }
            }
            let shows = (rarity, has, text.is_in(self.reads), score);
            if let Some((_, term)) = rarest
                && best.is_none_or(|(most, ..)| shows > most)
            {
                best = Some((shows, text, term));
            }
        }
        let (shows, text, term) = best?;
        let (centre, _) = term.places(&text.folded.text).next()?;
        Some((shows, Excerpt::new(text, &self.query.terms, centre.start)))
    }
}

/// What each word counts for: the more, the fewer elements have it, and one that
/// only joins others nothing.
fn worths(query: &Query, held: &[u64]) -> Vec<u64> {
    let worth = |(term, count): (&Term, &u64)| match term.is_joining() {
        true => 0,
        false => 1_000_000_000_000 / count.max(&1),
    };
    query.terms.iter().zip(held).map(worth).collect()
}

fn weight(field: Field) -> u32 {
    match field {
        Field::Identifier => 10,
        Field::Name => 6,
        Field::Statement => 5,
        Field::Description | Field::Cited => 3,
        Field::Location => 2,
    }
}

fn quality(fit: Fit) -> u32 {
    match fit {
        Fit::Whole => 10,
        Fit::Start => 8,
        Fit::Inside => 5,
    }
}

/// Whether the words follow one another somewhere in `text`, with at most a
/// space between.
fn is_in_a_row(terms: &[Term], text: &str) -> bool {
    let Some((first, rest)) = terms.split_first() else {
        return false;
    };
    first.every_place(text).any(|(place, _)| {
        let mut end = place.end;
        rest.iter().all(|term| {
            let spaced = || text[end..].starts_with(' ').then_some(end + 1);
            let next = term.at(text, end).or_else(|| term.at(text, spaced()?));
            end = next.unwrap_or(end);
            next.is_some()
        })
    })
}
