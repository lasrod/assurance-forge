//! Find in a case (#1918; decisions FN1 to FN16 of `docs/architecture/find.md`):
//! which elements match what was typed, in which order, and why.
//!
//! The texts are read at each search and there is no index (FN15): the largest
//! sample holds about 23,000 characters. What is kept is a copy of them folded
//! ([`Texts`]), made again when the case changes.
//!
//! What a search looks through and what it leaves out are both part of its
//! answer ([`Texts::looked`], [`NOT_SEARCHED`]), so that nothing found is never
//! taken for nothing there (FN13).

mod below;
mod excerpt;
mod filter;
mod fold;
mod items;
mod links;
mod query;
mod texts;
mod words;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub use excerpt::{Excerpt, Part, Piece};
pub use filter::{Filters, Lists, ModuleOffered, State, UnderOffered};
pub use items::{Item, Kind, Point};
pub use links::{Connection, Connections, Relation, To, connections};
pub use query::How;
pub use texts::{Looked, Texts};

use filter::{Fails, Sieve};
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

/// What a case has, or leads to, that no search looks through. Problems are
/// looked through once they are handed in, in words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotSearched {
    /// What the files the case links to hold.
    LinkedContents,
    /// The documents and locations the file holds and no element cites.
    Uncited,
    /// What a review marked and assessed, beside its findings and proposals.
    Assessments,
    Problems,
    /// The elements the file holds and the diagram does not draw.
    NotDrawn,
    /// The name and the description of the case itself.
    TheCase,
}

pub const NOT_SEARCHED: [NotSearched; 5] = [
    NotSearched::LinkedContents,
    NotSearched::Uncited,
    NotSearched::Assessments,
    NotSearched::NotDrawn,
    NotSearched::TheCase,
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
    /// None of the words, but one spelled nearly as a word no text has (FN8).
    Similar,
    /// What a pattern the case holds has, however it matches: it is no part of
    /// the case's argument.
    Patterns,
    /// What the filters allow, with no word typed.
    Filtered,
}

/// How a search is made.
#[derive(Clone, Copy, Debug)]
pub struct Search<'a> {
    /// The language on screen: of two texts that show a match as well, the one
    /// in it is shown.
    pub reads: &'a str,
    /// The most hits a group gives.
    pub limit: usize,
    pub filters: &'a Filters,
    /// An element to count the results under, though no filter names it: the
    /// one selected.
    pub near: Option<&'a str>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The groups that hold something, in their order.
    pub groups: Vec<Group>,
    /// The words typed that no element has, whatever the filters allow.
    pub nowhere: Vec<String>,
    /// How many each group would hold without the filters: none with no word
    /// typed.
    pub unfiltered: Vec<(GroupKind, usize)>,
    /// What each filter may be set to, and what it would give.
    pub lists: Lists,
    /// The modules and elements a filter names that the case has no more, by
    /// SACM id. Such a filter allows nothing.
    pub gone: Vec<String>,
    /// All that a diagram draws of what was found, whatever the limit.
    pub drawn: Drawn,
}

/// What a diagram draws of what was found, by SACM id: elements, modules,
/// relationships, and the claims that describe an assurance claim point.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    /// With all that was looked for.
    pub whole: BTreeSet<String>,
    /// With some of the words alone, or with one only spelled nearly so.
    pub part: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub kind: GroupKind,
    /// How many there are, however many `hits` gives.
    pub count: usize,
    pub hits: Vec<Hit>,
}

/// Something found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// What it is opened by: a SACM id, or the id of a finding or a proposal.
    pub id: String,
    pub kind: Kind,
    /// Of an [`Item`] handed in, its place among those.
    pub item: Option<usize>,
    /// The elements it is about, by SACM id and identifier: of a line, its
    /// ends.
    pub on: Vec<(String, String)>,
    /// The pattern package that holds it, or that it is: its SACM id and its
    /// name.
    pub pattern: Option<(String, String)>,
    /// The glossary a term is in, by its name.
    pub within: Option<String>,
    /// Of an assurance claim point, where it is.
    pub point: Option<Point>,
    /// Of an element or a line, what the case has it as.
    pub states: Vec<State>,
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
    /// The words typed that it does not have, as typed. In
    /// [`GroupKind::Similar`], those it has nothing like either.
    pub lacks: Vec<String>,
    /// What it has in place of words typed.
    pub through: Vec<Through>,
    /// Of an element, in which ways it is connected and to how many
    /// ([`connections`]).
    pub connected: Vec<(Relation, usize)>,
}

/// What stands for a word typed, or for several of the glossary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Through {
    pub how: How,
    pub typed: String,
    pub found: String,
}

/// Nothing was looked for: more than [`LONGEST`] characters were typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooLong;

/// Whether `typed` is more than [`LONGEST`] characters.
pub fn is_too_long(typed: &str) -> bool {
    typed.chars().nth(LONGEST).is_some()
}

/// Whether `typed` has a word to look for: quotation marks alone have none.
pub fn has_words(typed: &str) -> bool {
    !Query::new(typed).terms.is_empty()
}

/// Finds `typed` in `texts`. With no word typed, it finds all that the filters
/// allow, or nothing with none.
pub fn find(texts: &Texts, typed: &str, search: Search<'_>) -> Result<Found, TooLong> {
    if is_too_long(typed) {
        return Err(TooLong);
    }
    let query = Query::new(typed).with_others(texts);
    let mut sieve = Sieve::new(texts, search.filters, search.near);
    let sets: Vec<Set> = texts
        .sets
        .iter()
        .map(|set| Set::new(set, &query, &sieve))
        .collect();
    let is_blank = query.terms.is_empty();
    let mut held = vec![0_u64; query.terms.len()];
    let mut unfiltered = [0_usize; WITH_WORDS.len()];
    let mut groups = [const { Vec::new() }; WITH_WORDS.len()];
    let mut filtered = Vec::new();
    let mut is_exact = false;
    for (place, entry) in texts.entries.iter().enumerate() {
        let is_named = !is_blank && entry.is_named(&query);
        let whole = Match::new((place, entry), &sets, &query, false);
        for (count, found) in held.iter_mut().zip(&whole.read.best) {
            *count += u64::from(found.is_some());
        }
        if let Some(group) = whole.group(is_named) {
            count_in(&mut unfiltered, group);
            is_exact |= is_named;
        }
        let fails = sieve.fails(place, entry);
        if fails == Fails::Several {
            continue;
        }
        let spoken = Spoken::new(entry, &sets);
        if fails == Fails::None {
            for (&language, &has_word) in &spoken.has {
                if is_blank || is_named || has_word || spoken.has_word {
                    sieve.count_language(language);
                }
            }
        }
        if !search.filters.languages.is_empty()
            && !spoken.has.keys().any(|&it| sieve.reads(Some(it)))
        {
            continue;
        }
        let found = match search.filters.languages.is_empty() {
            true => whole,
            false => Match::new((place, entry), &sets, &query, true),
        };
        let group = found.group(is_named);
        if !is_blank && group.is_none() {
            continue;
        }
        sieve.count(place, entry, fails);
        if fails != Fails::None {
            continue;
        }
        match group.and_then(|group| WITH_WORDS.iter().position(|&kind| kind == group)) {
            Some(at) => groups[at].push(found),
            None if !search.filters.is_empty() => filtered.push((place, found)),
            None => {}
        }
    }
    // Each sort keeps the file's order among equals. An away element repeats
    // the identifier of the one it cites, which comes first.
    let [exact, cites, all, some, similar, patterns] = &mut groups;
    exact.sort_by_key(|found| found.entry.is_away);
    cites.sort_by_key(|found| found.entry.is_away);
    all.sort_by_cached_key(|found| Reverse((found.typed(&query), found.score())));
    let worths = worths(&query, &held);
    some.sort_by_cached_key(|found| {
        let (alike, typed) = (found.alike(), found.typed(&query));
        Reverse((found.rarity(&worths), alike, typed, found.score_of(&query)))
    });
    similar.sort_by_cached_key(|found| Reverse(found.alike()));
    patterns.sort_by_cached_key(|found| {
        let is_named = found.entry.is_named(&query);
        Reverse((is_named, found.rarity(&worths), found.score()))
    });
    let order = match filtered.is_empty() {
        true => Vec::new(),
        false => texts.below.order(),
    };
    // What is no element comes after them.
    filtered.sort_by_key(|(place, _)| order.get(*place).copied().unwrap_or(usize::MAX));
    let filtered: Vec<Match<'_>> = filtered.into_iter().map(|(_, found)| found).collect();

    // What was typed is an identifier, not words: `[Braking]G1`.
    let is_words = !is_exact;
    let nowhere = query
        .terms
        .iter()
        .zip(&held)
        .filter(|(_, count)| is_words && **count == 0)
        .map(|(term, _)| term.typed.clone())
        .collect();
    let mut excerpts = Excerpts {
        texts,
        query: &query,
        worths: &worths,
        reads: search.reads,
        sieve: &sieve,
        made: HashMap::new(),
    };
    let groups: Vec<_> = WITH_WORDS
        .into_iter()
        .zip(groups)
        .chain([(GroupKind::Filtered, filtered)])
        .filter(|(_, found)| !found.is_empty())
        .collect();
    let mut drawn = Drawn::default();
    for (kind, found) in &groups {
        for found in found {
            let Some(id) = found.entry.drawn_as() else {
                continue;
            };
            match found.is_whole(*kind, &query) {
                true => drawn.whole.insert(id.to_owned()),
                false => drawn.part.insert(id.to_owned()),
            };
        }
    }
    // A line may be found by several of its assurance claim points.
    drawn.part.retain(|id| !drawn.whole.contains(id));
    let groups = groups
        .into_iter()
        .map(|(kind, found)| Group {
            kind,
            count: found.len(),
            hits: found
                .iter()
                .take(search.limit)
                .map(|found| found.hit(&mut excerpts, kind))
                .collect(),
        })
        .collect();
    let unfiltered = WITH_WORDS.into_iter().zip(unfiltered);
    Ok(Found {
        groups,
        nowhere,
        unfiltered: unfiltered.filter(|(_, count)| *count > 0).collect(),
        gone: sieve.gone(),
        lists: sieve.lists(),
        drawn,
    })
}

/// The groups of a search with words, in their order.
const WITH_WORDS: [GroupKind; 6] = [
    GroupKind::Identifier,
    GroupKind::Cites,
    GroupKind::AllWords,
    GroupKind::SomeWords,
    GroupKind::Similar,
    GroupKind::Patterns,
];

fn count_in(counts: &mut [usize; WITH_WORDS.len()], group: GroupKind) {
    for (count, kind) in counts.iter_mut().zip(WITH_WORDS) {
        *count += usize::from(kind == group);
    }
}

/// A set of texts read: all of them, and those in the languages chosen.
struct Set {
    whole: Read,
    /// `None` when no language is chosen: `whole` is it.
    allowed: Option<Read>,
    /// Each language a text of it is in, and whether one in it has a word
    /// typed: none of a case in one language alone.
    has: BTreeMap<usize, bool>,
    /// A text of it in no language has a word typed.
    has_word: bool,
}

impl Set {
    fn new(texts: &[Text], query: &Query, sieve: &Sieve<'_, '_>) -> Self {
        let mut set = Self {
            whole: Read::new(query),
            allowed: sieve.has_languages().then(|| Read::new(query)),
            has: BTreeMap::new(),
            has_word: false,
        };
        for text in texts {
            let read = Read::of(text, query);
            let has_word = read.best.iter().chain(&read.alike).any(Option::is_some);
            match text.spoken {
                Some(spoken) => *set.has.entry(spoken).or_default() |= has_word,
                None => set.has_word |= has_word,
            }
            if let Some(allowed) = &mut set.allowed
                && sieve.reads(text.spoken)
            {
                allowed.add(&read);
            }
            set.whole.add(&read);
        }
        set
    }
}

/// The languages an element's texts are in, as [`Set`] has them.
#[derive(Default)]
struct Spoken {
    has: BTreeMap<usize, bool>,
    has_word: bool,
}

impl Spoken {
    fn new(entry: &Entry, sets: &[Set]) -> Self {
        let mut spoken = Self::default();
        let places = entry.sets.iter().chain(&entry.cited);
        for set in places.filter_map(|&set| sets.get(set)) {
            for (&language, &has_word) in &set.has {
                *spoken.has.entry(language).or_default() |= has_word;
            }
            spoken.has_word |= set.has_word;
        }
        spoken
    }
}

/// How well a text has a word: the greater, the better.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Has {
    /// The word itself, and not what counts as it.
    is_typed: bool,
    /// The fewer the mistakes, the greater.
    near: Reverse<usize>,
    /// The field's weight by the fit's.
    score: u32,
    /// Of what counts as it, its place in [`Term::others`].
    other: usize,
}

impl Has {
    fn new(term: &Term, text: &Text, is_alike: bool) -> Option<Self> {
        let folded = &text.folded.text;
        let own = || {
            Some(Self {
                is_typed: true,
                near: Reverse(0),
                score: weight(text.field) * quality(term.best(folded)?),
                other: 0,
            })
        };
        let others = term.others.iter().enumerate();
        let mut others = others
            .filter(|(_, other)| (other.how == How::Similar) == is_alike)
            .filter(|(_, other)| other.places(folded).next().is_some())
            .map(|(place, other)| Self {
                is_typed: false,
                near: Reverse(other.mistakes),
                score: weight(text.field) * OTHERWISE,
                other: place,
            });
        match is_alike {
            true => others.max(),
            false => own().or_else(|| others.next()),
        }
    }
}

/// What some texts have of what was typed.
#[derive(Clone, Debug)]
struct Read {
    /// For each word, how well its best text has it, or what counts as it.
    best: Vec<Option<Has>>,
    /// For each, how well one has what is spelled nearly so.
    alike: Vec<Option<Has>>,
    /// One text has all the words.
    together: bool,
    /// One text has them next to one another, in the order typed.
    in_a_row: bool,
    /// One text is of a document whose whole name was typed.
    is_whole_name: bool,
}

impl Read {
    /// Of no text.
    fn new(query: &Query) -> Self {
        Self {
            best: vec![None; query.terms.len()],
            alike: vec![None; query.terms.len()],
            together: false,
            in_a_row: false,
            is_whole_name: false,
        }
    }

    fn of(text: &Text, query: &Query) -> Self {
        let folded = &text.folded.text;
        let of = |is_alike| {
            let terms = query.terms.iter();
            terms
                .map(|term| Has::new(term, text, is_alike))
                .collect::<Vec<_>>()
        };
        let best = of(false);
        let together = best.len() > 1 && best.iter().all(Option::is_some);
        Self {
            in_a_row: together && is_in_a_row(&query.terms, folded),
            is_whole_name: text.is_named(query),
            together,
            alike: of(true),
            best,
        }
    }

    fn add(&mut self, other: &Self) {
        for (best, other) in self.best.iter_mut().zip(&other.best) {
            *best = (*best).max(*other);
        }
        for (alike, other) in self.alike.iter_mut().zip(&other.alike) {
            *alike = (*alike).max(*other);
        }
        self.together |= other.together;
        self.in_a_row |= other.in_a_row;
        self.is_whole_name |= other.is_whole_name;
    }
}

/// An element, and what it has of what was typed.
struct Match<'t> {
    entry: &'t Entry,
    /// Its place in [`Texts::entries`].
    place: usize,
    read: Read,
    /// It cites the document typed ([`GroupKind::Cites`]).
    cites: bool,
}

impl<'t> Match<'t> {
    /// Of all its texts, or of those in the languages chosen alone.
    fn new(
        (place, entry): (usize, &'t Entry),
        sets: &[Set],
        query: &Query,
        only_allowed: bool,
    ) -> Self {
        let all = |places: &[usize]| {
            let mut read = Read::new(query);
            for set in places.iter().filter_map(|&set| sets.get(set)) {
                let allowed = set.allowed.as_ref().filter(|_| only_allowed);
                read.add(allowed.unwrap_or(&set.whole));
            }
            read
        };
        let mut read = all(&entry.sets);
        let cited = all(&entry.cited);
        let cites = cited.is_whole_name
            || (query.terms.iter().any(Term::is_reference)
                && cited.best.iter().all(Option::is_some));
        read.add(&cited);
        Self {
            entry,
            place,
            read,
            cites,
        }
    }

    /// The group it is in, or `None` when it has no word typed.
    fn group(&self, is_named: bool) -> Option<GroupKind> {
        let best = &self.read.best;
        let is_alike = self.read.alike.iter().any(Option::is_some);
        if self.entry.pattern.is_some() {
            let has_any = is_named || is_alike || best.iter().any(Option::is_some);
            has_any.then_some(GroupKind::Patterns)
        } else if is_named {
            Some(GroupKind::Identifier)
        } else if self.cites {
            Some(GroupKind::Cites)
        } else if !best.is_empty() && best.iter().all(Option::is_some) {
            Some(GroupKind::AllWords)
        } else if best.iter().any(Option::is_some) {
            Some(GroupKind::SomeWords)
        } else if is_alike {
            Some(GroupKind::Similar)
        } else {
            None
        }
    }

    /// Whether it has all that was looked for, in the group `kind`.
    fn is_whole(&self, kind: GroupKind, query: &Query) -> bool {
        match kind {
            GroupKind::Identifier
            | GroupKind::Cites
            | GroupKind::AllWords
            | GroupKind::Filtered => true,
            GroupKind::SomeWords | GroupKind::Similar => false,
            GroupKind::Patterns => {
                self.entry.is_named(query) || self.read.best.iter().all(Option::is_some)
            }
        }
    }

    fn score(&self) -> u32 {
        let words: u32 = self.read.best.iter().flatten().map(|has| has.score).sum();
        words + 20 * u32::from(self.read.together) + 40 * u32::from(self.read.in_a_row)
    }

    /// The same without the words that only join others (FN5).
    fn score_of(&self, query: &Query) -> u32 {
        let best = self.read.best.iter().zip(&query.terms);
        best.filter(|(_, term)| !term.is_joining())
            .filter_map(|(best, _)| Some((*best)?.score))
            .sum()
    }

    /// How many of the words it has as they were typed, those that only join
    /// others left out.
    fn typed(&self, query: &Query) -> usize {
        let best = self.read.best.iter().zip(&query.terms);
        best.filter(|(best, term)| !term.is_joining() && best.is_some_and(|has| has.is_typed))
            .count()
    }

    /// How many words it has something like, then how near, then how well.
    fn alike(&self) -> (usize, Reverse<usize>, u32) {
        let alike = self.read.alike.iter().flatten();
        alike.fold((0, Reverse(0), 0), |(count, Reverse(far), score), has| {
            (count + 1, Reverse(far + has.near.0), score + has.score)
        })
    }

    /// What it has in place of words typed, in the order they were.
    fn through(&self, query: &Query) -> Vec<Through> {
        let mut all: Vec<Through> = Vec::new();
        let read = self.read.best.iter().zip(&self.read.alike);
        for (term, (best, alike)) in query.terms.iter().zip(read) {
            let best = best.filter(|has| !has.is_typed);
            for other in [best, *alike].into_iter().flatten() {
                let Some(other) = term.others.get(other.other) else {
                    continue;
                };
                let through = Through {
                    how: other.how,
                    typed: other.for_typed.as_ref().unwrap_or(&term.typed).clone(),
                    found: other.term.typed.clone(),
                };
                // Several words of one term of the glossary.
                if !all.contains(&through) {
                    all.push(through);
                }
            }
        }
        all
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
        let entries = &excerpts.texts.entries;
        let named = |places: &[usize]| -> Vec<(String, String)> {
            let found = places.iter().filter_map(|&place| entries.get(place));
            found
                .map(|one| (one.id.clone(), one.identifier.clone()))
                .collect()
        };
        let lacks = |(term, has): (&Term, &Option<Has>)| has.is_none().then(|| term.typed.clone());
        Hit {
            id: entry.id.clone(),
            kind: entry.kind,
            item: entry.item,
            on: named(&entry.on),
            pattern: entry.pattern.as_ref().map(|id| {
                let name = excerpts.texts.patterns.get(id).unwrap_or(id);
                (id.clone(), name.clone())
            }),
            within: entry.within.clone(),
            point: entry.point.clone(),
            states: entry.states.clone(),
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
            lacks: {
                let terms = excerpts.query.terms.iter();
                match group {
                    GroupKind::SomeWords | GroupKind::Patterns => {
                        terms.zip(&self.read.best).filter_map(lacks).collect()
                    }
                    GroupKind::Similar => terms.zip(&self.read.alike).filter_map(lacks).collect(),
                    _ => Vec::new(),
                }
            },
            through: self.through(excerpts.query),
            connected: match entry.kind {
                Kind::Element(_) => {
                    let texts = excerpts.texts;
                    texts.links.counts(texts, entry, self.place)
                }
                _ => Vec::new(),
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
    /// A text in a language that is not chosen is not shown.
    sieve: &'a Sieve<'a, 'a>,
    made: HashMap<usize, Option<(Shows, Excerpt)>>,
}

/// How well a text shows why it was found, the most important first: the rarity
/// of the words it has, how many, how many it has something like, whether it is in the language on screen, and
/// how well it has them.
type Shows = (u64, usize, usize, bool, u32);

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
        let text =
            entry.first_text(self.texts, self.reads, |text| self.sieve.reads(text.spoken))?;
        Some(Excerpt::new(text, &[], 0))
    }

    /// The text of a set that shows best what was found, around the rarest of
    /// its words.
    fn make(&self, set: usize) -> Option<(Shows, Excerpt)> {
        let mut best: Option<(Shows, &Text, &Term)> = None;
        for text in self.texts.sets.get(set)?.iter() {
            if text.field == Field::Identifier || !self.sieve.reads(text.spoken) {
                continue;
            }
            let (mut rarity, mut has, mut alike, mut score) = (0, 0, 0, 0);
            let mut rarest = None;
            for (term, &worth) in self.query.terms.iter().zip(self.worths) {
                let found = Has::new(term, text, false);
                let Some(best) = found.or_else(|| Has::new(term, text, true)) else {
                    continue;
                };
                // What is only like a word is shown where no word is.
                let worth = if found.is_some() { worth + 1 } else { 0 };
                rarity += worth;
                has += usize::from(found.is_some());
                alike += usize::from(found.is_none());
                score += best.score;
                if rarest.is_none_or(|(most, _)| worth > most) {
                    rarest = Some((worth, term));
                }
            }
            let shows = (rarity, has, alike, text.is_in(self.reads), score);
            if let Some((_, term)) = rarest
                && best.is_none_or(|(most, ..)| shows > most)
            {
                best = Some((shows, text, term));
            }
        }
        let (shows, text, term) = best?;
        // What the glossary joins stands for all its words: seen before one of them.
        let folded = &text.folded.text;
        let joined = term.others.iter();
        let joined = joined.filter(|other| other.how == How::Glossary);
        let centre = joined
            .filter_map(|other| other.places(folded).next())
            .next()
            .or_else(|| term.all_places(folded).next())?;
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

/// The quality of what counts as a word, less than of any fit of the word.
const OTHERWISE: u32 = 3;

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
