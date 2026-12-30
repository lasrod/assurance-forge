//! The filters of a search (FN10): what may be a result, and how many results
//! each value of each list would give.

use std::collections::{HashMap, HashSet};

use af_gsn::view::{Node, NodeKind};
use af_terms::text;

use crate::items::Kind;
use crate::texts::{Entry, Texts};

/// A state of an element that GSN draws a mark for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    Undeveloped,
    SupportedByContract,
    Uninstantiated,
    Defeated,
}

impl State {
    pub const ALL: [Self; 4] = [
        Self::Undeveloped,
        Self::SupportedByContract,
        Self::Uninstantiated,
        Self::Defeated,
    ];

    pub(crate) fn of(node: &Node) -> Vec<Self> {
        let has = |state: &Self| match state {
            Self::Undeveloped => node.undeveloped,
            Self::SupportedByContract => node.supported_by_contract,
            Self::Uninstantiated => node.uninstantiated,
            Self::Defeated => node.defeated,
        };
        Self::ALL.into_iter().filter(has).collect()
    }
}

/// What a result must be: of each list with something chosen, one of what is
/// chosen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filters {
    pub kinds: Vec<Kind>,
    pub states: Vec<State>,
    /// Modules, by SACM id: held in one, or in one within it.
    pub modules: Vec<String>,
    /// Languages, by a tag: it has a text in one, and the words are in texts of
    /// one, or in one that is in no language, such as an identifier.
    pub languages: Vec<String>,
    /// Elements, by SACM id: it, or an element it is about, stands below one, to the end of the argument,
    /// whichever modules that leads through.
    pub under: Vec<String>,
}

impl Filters {
    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty()
            && self.states.is_empty()
            && self.modules.is_empty()
            && self.languages.is_empty()
            && self.under.is_empty()
    }
}

/// The values each list offers, each with how many results it would give alone
/// in its list, with the words and the other lists as they are.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lists {
    /// Those the case has.
    pub kinds: Vec<(Kind, usize)>,
    pub states: Vec<(State, usize)>,
    /// Every module of the case, each after the one that holds it.
    pub modules: Vec<ModuleOffered>,
    /// By their first tag. One alone is no choice, and is given all the same.
    pub languages: Vec<(String, usize)>,
    /// The element asked for, then those chosen that the case still has.
    pub under: Vec<UnderOffered>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleOffered {
    pub id: String,
    pub identifier: String,
    /// The module that holds it, by its id.
    pub holder: Option<String>,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnderOffered {
    pub id: String,
    pub identifier: String,
    pub count: usize,
}

/// The lists but the languages.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum List {
    Kind,
    State,
    Module,
    Under,
}

/// The filters read against the texts, and the counts as they are made.
pub(crate) struct Sieve<'t, 'f> {
    texts: &'t Texts,
    filters: &'f Filters,
    /// The languages chosen, by their place.
    languages: Vec<bool>,
    under: Vec<Under>,
    kinds: HashMap<Kind, usize>,
    states: HashMap<State, usize>,
    modules: HashMap<&'t str, usize>,
    holders: HashMap<&'t str, Option<&'t str>>,
    speaks: Vec<usize>,
    /// The kinds and the states of all the elements, results or not.
    has_kinds: Vec<Kind>,
    has_states: HashSet<State>,
}

struct Under {
    place: usize,
    is_chosen: bool,
    below: Vec<bool>,
    count: usize,
}

impl Under {
    /// Whether the entry at `place` stands below it, or is about what does.
    fn holds(&self, place: usize, entry: &Entry) -> bool {
        let is_below = |place: &usize| self.below.get(*place) == Some(&true);
        is_below(&place) || entry.on.iter().any(is_below)
    }
}

impl<'t, 'f> Sieve<'t, 'f> {
    /// `near` is an element to count the results under, chosen or not.
    pub(crate) fn new(texts: &'t Texts, filters: &'f Filters, near: Option<&str>) -> Self {
        let languages = texts.languages.iter();
        let is_chosen = |place: &String| {
            let chosen = filters.languages.iter();
            chosen
                .into_iter()
                .any(|tag| text::is_same_language(tag, place))
        };
        let holders: HashMap<&str, Option<&str>> = texts
            .modules
            .iter()
            .map(|module| (module.id.as_str(), module.holder.as_deref()))
            .collect();
        let mut wanted: Vec<&str> = near.into_iter().collect();
        for id in &filters.under {
            if !wanted.contains(&id.as_str()) {
                wanted.push(id);
            }
        }
        let place_of = |id: &str| {
            let elements = texts.entries.iter().take(texts.elements);
            elements.into_iter().position(|entry| entry.id == id)
        };
        let inside = |module: &str| {
            let is_inside = |id: &str| holds(&holders, id).any(|holder| holder == module);
            let ids = texts.modules.iter().map(|module| module.id.as_str());
            let within = ids.filter(|id| is_inside(id)).map(str::to_owned);
            within.collect()
        };
        let under = wanted
            .into_iter()
            .filter_map(|id| {
                let place = place_of(id)?;
                Some(Under {
                    place,
                    is_chosen: filters.under.iter().any(|chosen| chosen == id),
                    below: texts.below.under(place, inside),
                    count: 0,
                })
            })
            .collect();
        let mut has_kinds = Vec::new();
        for entry in &texts.entries {
            if !has_kinds.contains(&entry.kind) {
                has_kinds.push(entry.kind);
            }
        }
        Self {
            languages: languages.map(is_chosen).collect(),
            under,
            kinds: HashMap::new(),
            states: HashMap::new(),
            modules: HashMap::new(),
            holders,
            speaks: vec![0; texts.languages.len()],
            has_kinds,
            has_states: texts
                .entries
                .iter()
                .flat_map(|entry| entry.states.iter().copied())
                .collect(),
            texts,
            filters,
        }
    }

    pub(crate) fn has_languages(&self) -> bool {
        !self.filters.languages.is_empty()
    }

    /// Whether a text in the language at `spoken` is looked in.
    pub(crate) fn reads(&self, spoken: Option<usize>) -> bool {
        self.filters.languages.is_empty()
            || spoken.is_none_or(|place| self.languages.get(place) == Some(&true))
    }

    /// Which of the lists the element at `place` does not pass, the languages
    /// aside, which its texts decide.
    pub(crate) fn fails(&self, place: usize, entry: &Entry) -> Fails {
        let filters = self.filters;
        let passes = [
            (
                List::Kind,
                filters.kinds.is_empty() || filters.kinds.contains(&entry.kind),
            ),
            (
                List::State,
                filters.states.is_empty()
                    || entry
                        .states
                        .iter()
                        .any(|state| filters.states.contains(state)),
            ),
            (
                List::Module,
                filters.modules.is_empty()
                    || self
                        .modules_of(entry)
                        .any(|id| filters.modules.iter().any(|chosen| chosen == id)),
            ),
            (
                List::Under,
                filters.under.is_empty()
                    || self
                        .under
                        .iter()
                        .any(|under| under.is_chosen && under.holds(place, entry)),
            ),
        ];
        let mut failed = passes.into_iter().filter(|(_, passes)| !passes);
        match (failed.next(), failed.next()) {
            (None, _) => Fails::None,
            (Some((list, _)), None) => Fails::One(list),
            _ => Fails::Several,
        }
    }

    /// Counts a result, the element at `place`, in each list it counts in:
    /// those it passes all the others of.
    pub(crate) fn count(&mut self, place: usize, entry: &'t Entry, fails: Fails) {
        let counts = |list| matches!(fails, Fails::None) || fails == Fails::One(list);
        if counts(List::Kind) {
            *self.kinds.entry(entry.kind).or_default() += 1;
        }
        if counts(List::State) {
            for &state in &entry.states {
                *self.states.entry(state).or_default() += 1;
            }
        }
        if counts(List::Module) {
            let held = entry.module.as_ref().map(|module| module.id.as_str());
            for id in held.into_iter().flat_map(|id| holds(&self.holders, id)) {
                *self.modules.entry(id).or_default() += 1;
            }
        }
        if counts(List::Under) {
            for under in &mut self.under {
                under.count += usize::from(under.holds(place, entry));
            }
        }
    }

    /// Counts a result in the language at `spoken`, were that alone chosen.
    pub(crate) fn count_language(&mut self, spoken: usize) {
        if let Some(count) = self.speaks.get_mut(spoken) {
            *count += 1;
        }
    }

    fn modules_of(&self, entry: &'t Entry) -> impl Iterator<Item = &str> {
        let held = entry.module.as_ref().map(|module| module.id.as_str());
        held.into_iter().flat_map(|id| holds(&self.holders, id))
    }

    /// What was chosen and the case has no more.
    pub(crate) fn gone(&self) -> Vec<String> {
        let is_there = |id: &str| {
            let mut entries = self.under.iter();
            entries.any(|under| {
                self.texts
                    .entries
                    .get(under.place)
                    .is_some_and(|it| it.id == id)
            })
        };
        let modules = self.filters.modules.iter();
        let modules = modules.filter(|id| !self.holders.contains_key(id.as_str()));
        let under = self.filters.under.iter().filter(|id| !is_there(id));
        modules.chain(under).cloned().collect()
    }

    pub(crate) fn lists(self) -> Lists {
        let of = |id: &str| self.modules.get(id).copied().unwrap_or_default();
        Lists {
            kinds: ELEMENTS
                .into_iter()
                .map(Kind::Element)
                .chain(OTHERS)
                .filter(|kind| self.has_kinds.contains(kind))
                .map(|kind| (kind, self.kinds.get(&kind).copied().unwrap_or_default()))
                .collect(),
            states: State::ALL
                .into_iter()
                .filter(|state| self.has_states.contains(state))
                .map(|state| (state, self.states.get(&state).copied().unwrap_or_default()))
                .collect(),
            modules: self
                .texts
                .modules
                .iter()
                .map(|module| ModuleOffered {
                    id: module.id.clone(),
                    identifier: module.identifier.clone(),
                    holder: module.holder.clone(),
                    count: of(&module.id),
                })
                .collect(),
            languages: self
                .texts
                .languages
                .iter()
                .cloned()
                .zip(self.speaks)
                .collect(),
            under: self
                .under
                .into_iter()
                .filter_map(|under| {
                    let entry = self.texts.entries.get(under.place)?;
                    Some(UnderOffered {
                        id: entry.id.clone(),
                        identifier: entry.identifier.clone(),
                        count: under.count,
                    })
                })
                .collect(),
        }
    }
}

/// The lists an element does not pass, the languages aside.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fails {
    None,
    One(List),
    Several,
}

/// The kinds in the order they are offered. The architecture view alone makes
/// the last two.
const ELEMENTS: [NodeKind; 12] = [
    NodeKind::Goal,
    NodeKind::Strategy,
    NodeKind::Solution,
    NodeKind::Context,
    NodeKind::Assumption,
    NodeKind::Justification,
    NodeKind::ModuleReference,
    NodeKind::ContractReference,
    NodeKind::Choice,
    NodeKind::Neutral,
    NodeKind::Module,
    NodeKind::Contract,
];

/// What is no element, in the order offered.
const OTHERS: [Kind; 8] = [
    Kind::Term,
    Kind::Module,
    Kind::Line,
    Kind::ClaimPoint,
    Kind::Pattern,
    Kind::Finding,
    Kind::Proposal,
    Kind::Problem,
];

/// The module `id` and those that hold it, nearest first.
fn holds<'a>(
    holders: &HashMap<&'a str, Option<&'a str>>,
    id: &'a str,
) -> impl Iterator<Item = &'a str> {
    std::iter::successors(Some(id), |id| holders.get(id).copied().flatten())
}
