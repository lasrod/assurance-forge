//! The texts of a case that a search looks through, each folded once.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::{Arc, OnceLock};

use af_gsn::architecture;
use af_gsn::view::{self, Node, View};
use af_terms::{text, tokens};
use sacm::model::{Document, ElementKind, ReferenceEnd, SacmElement};

use crate::Field;
use crate::below::Below;
use crate::excerpt::Part;
use crate::filter::State;
use crate::fold::{Folded, fold};
use crate::items::{self, Item, Kind, Point};
use crate::links::Links;
use crate::query::{Query, Term, is_same_identifier};
use crate::words::Words;

/// The texts of every element drawn, in the file's order, then those of all else
/// there is to find. Made from one state of the case and of no use after it
/// changes.
#[derive(Clone, Debug, Default)]
pub struct Texts {
    pub(crate) entries: Vec<Arc<Entry>>,
    /// The texts, those of one element together. Many elements may show one
    /// set, and a search reads each set once.
    pub(crate) sets: Vec<Arc<[Text]>>,
    /// The case's modules, each after the one that holds it.
    pub(crate) modules: Vec<Arc<Module>>,
    /// The languages the texts are in, by their first tag, the first read
    /// first: each text says which by its place here.
    pub(crate) languages: Vec<String>,
    pub(crate) below: Arc<Below>,
    pub(crate) links: Arc<Links>,
    /// How many of the entries are elements the case's diagram draws: the first.
    pub(crate) elements: usize,
    /// What each pattern the case holds is called, by its SACM id.
    pub(crate) patterns: HashMap<String, String>,
    /// How many there are of each kind of thing, an element of whichever kind.
    pub(crate) looked: Vec<(Looked, usize)>,
    /// What the case's glossary says is the same.
    pub(crate) joined: Arc<[Joined]>,
    /// The words of the case's own sets, the first `of_case`, and of those
    /// handed in, each made when first asked for.
    words: Arc<OnceLock<Words>>,
    more_words: OnceLock<Words>,
    of_case: usize,
}

/// A term's name and its text, where they are not the same.
#[derive(Clone, Debug)]
pub(crate) struct Joined {
    pub(crate) name: String,
    pub(crate) text: String,
}

/// The kinds of things a search looks through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Looked {
    Elements,
    Terms,
    Modules,
    /// The lines that have a description or are defeated.
    Lines,
    ClaimPoints,
    /// The patterns, and what they hold.
    Patterns,
    Findings,
    Proposals,
    Problems,
}

/// The module that holds an element: one for all of its elements.
#[derive(Debug)]
pub(crate) struct Module {
    pub(crate) id: String,
    pub(crate) identifier: String,
    /// The module that holds it, by its id.
    pub(crate) holder: Option<String>,
    folded: String,
}

impl Module {
    fn new(id: String, identifier: String, holder: Option<String>) -> Arc<Self> {
        let folded = fold(&identifier).trim().to_owned();
        Arc::new(Self {
            id,
            identifier,
            holder,
            folded,
        })
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) id: String,
    pub(crate) kind: Kind,
    pub(crate) identifier: String,
    pub(crate) name: Option<String>,
    pub(crate) name_language: Option<String>,
    pub(crate) module: Option<Arc<Module>>,
    /// Where in [`Texts::entries`] what it stands under is.
    pub(crate) parents: Vec<usize>,
    pub(crate) is_away: bool,
    pub(crate) states: Vec<State>,
    /// What it alone shows, its identifier first; then the sets it shares with
    /// the element they are of. Each is a place in [`Texts::sets`].
    pub(crate) sets: Vec<usize>,
    /// The sets of what it cites, one for each document or location.
    pub(crate) cited: Vec<usize>,
    /// Its identifier folded, and what else is typed for it alone.
    named: Vec<String>,
    /// Of what is no element, the elements it is about, by their place.
    pub(crate) on: Vec<usize>,
    /// Of an item handed in, its place among those.
    pub(crate) item: Option<usize>,
    /// The pattern package that holds it, or that it is.
    pub(crate) pattern: Option<String>,
    pub(crate) within: Option<String>,
    pub(crate) point: Option<Point>,
}

#[derive(Clone, Debug)]
pub(crate) struct Text {
    pub(crate) field: Field,
    /// Its `lang`, or `None` when it has none.
    pub(crate) language: Option<String>,
    /// Its place in [`Texts::languages`]: one with no `lang` is English
    /// (#1307). `None` for one in no language, such as an identifier.
    pub(crate) spoken: Option<usize>,
    /// What it is told from others by: shown from its start.
    pub(crate) is_name: bool,
    /// Where its version and its date stand, of a document cited, in order.
    pub(crate) parts: Vec<(Part, Range<usize>)>,
    pub(crate) original: String,
    pub(crate) folded: Folded,
    /// Of the one text of a document, what it is made of.
    pub(crate) document: Option<Arc<Cited>>,
}

/// What a case says of a document, apart: its version is no part of its name.
#[derive(Debug)]
pub(crate) struct Cited {
    pub(crate) name: Option<String>,
    pub(crate) version: Option<String>,
    pub(crate) date: Option<String>,
}

impl Entry {
    /// What a diagram draws it as, by SACM id: a point with no description of
    /// its own as its line. `None` for what no diagram draws.
    pub(crate) fn drawn_as(&self) -> Option<&str> {
        match self.kind {
            Kind::Element(_) | Kind::Module | Kind::Line => Some(&self.id),
            Kind::ClaimPoint => self.point.as_ref().map(|point| match point.is_description {
                true => self.id.as_str(),
                false => point.line.as_str(),
            }),
            Kind::Term | Kind::Pattern | Kind::Finding | Kind::Proposal | Kind::Problem => None,
        }
    }

    pub(crate) fn is_defeated(&self) -> bool {
        self.states.contains(&State::Defeated)
    }
}

impl Text {
    fn new(field: Field, original: &str, language: Option<&str>) -> Self {
        Self {
            field,
            language: language.map(str::to_owned),
            spoken: None,
            is_name: false,
            parts: Vec::new(),
            original: original.to_owned(),
            folded: Folded::new(original),
            document: None,
        }
    }

    /// Whether it is of a document whose whole name was typed.
    pub(crate) fn is_named(&self, typed: &Query) -> bool {
        let text = self.folded.text.trim();
        let ends = |rest: &str| rest.is_empty() || rest.starts_with(BETWEEN);
        self.field == Field::Cited
            && typed
                .wholes
                .iter()
                .any(|whole| text.strip_prefix(whole.as_str()).is_some_and(ends))
    }

    /// Whether it is read when the case is read in `language`: one with no
    /// language is read as English (#1307).
    pub(crate) fn is_in(&self, language: &str) -> bool {
        text::is_same_language(self.language.as_deref().unwrap_or("en"), language)
    }
}

impl Texts {
    /// The texts of what `view`, the case's whole view, draws of `document`, and
    /// of what else the case holds. The patterns are read in `language`.
    pub fn new(document: &Document, view: &View, language: &str) -> Self {
        let places: HashMap<&str, usize> = (0..)
            .zip(&view.nodes)
            .map(|(place, node)| (node.id.as_str(), place))
            .collect();
        let mut parents: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut seen = HashSet::new();
        for edge in &view.edges {
            // A challenge points at what it challenges; every other line from
            // what stands above.
            let (above, below) = match edge.kind {
                view::EdgeKind::Challenge => (&edge.to, &edge.from),
                _ => (&edge.from, &edge.to),
            };
            if let Some(&place) = places.get(above.as_str())
                && seen.insert((below.as_str(), place))
            {
                parents.entry(below).or_default().push(place);
            }
        }
        let modules: Vec<Arc<Module>> = architecture::modules(document)
            .into_iter()
            .map(|module| Module::new(module.id, module.identifier, module.holder))
            .collect();
        let mut held_in: HashMap<&str, Option<Arc<Module>>> = modules
            .iter()
            .map(|module| (module.id.as_str(), Some(Arc::clone(module))))
            .collect();
        for id in view.nodes.iter().filter_map(|node| node.module.as_deref()) {
            held_in.entry(id).or_insert_with(|| {
                let identifier = view::module_identifier(document, id)?;
                Some(Module::new(id.to_owned(), identifier, None))
            });
        }
        let mut sets = Sets::default();
        let mut entries: Vec<Entry> = view
            .nodes
            .iter()
            .map(|node| {
                let module = node.module.as_deref();
                Entry {
                    id: node.id.clone(),
                    kind: Kind::Element(node.kind),
                    identifier: node.shown_identifier(),
                    name: node.name.clone(),
                    name_language: node.name_language.clone(),
                    module: module.and_then(|id| held_in.get(id)?.clone()),
                    parents: parents.remove(node.id.as_str()).unwrap_or_default(),
                    is_away: node.away.is_some(),
                    states: State::of(node),
                    sets: sets.of(document, node),
                    cited: sets.cited(document, node),
                    named: vec![fold(&node.identifier).trim().to_owned()],
                    on: Vec::new(),
                    item: None,
                    pattern: None,
                    within: None,
                    point: None,
                }
            })
            .collect();
        let elements = entries.len();
        let mut links = Links::default();
        links.add(view, &places);
        links.cite(&entries);
        let mut add = |item: &Item| {
            let module = item.module.as_deref();
            let module = module.and_then(|id| held_in.get(id)?.clone());
            let set = sets.add(texts_of(item));
            entries.push(entry_of(item, None, set, module, &places));
            entries.len() - 1
        };
        let mut joined = Vec::new();
        for item in items::of_case(document, view) {
            add(&item);
            joined.extend(Joined::of(&item));
        }
        let patterns = items::patterns(document, language);
        for (item, view) in &patterns {
            add(item);
            let mut places = HashMap::new();
            for node in &view.nodes {
                let mut held = Item::new(Kind::Element(node.kind), &node.id, &node.identifier);
                held.states = State::of(node);
                held.pattern.clone_from(&item.pattern);
                let name = node.name.as_deref();
                held = held.with(Field::Name, name, node.name_language.as_deref());
                held.texts.extend(
                    descriptions(document, &node.id, false)
                        .into_iter()
                        .map(|text| (text.field, text.original, text.language)),
                );
                places.entry(node.id.as_str()).or_insert(add(&held));
            }
            links.add(view, &places);
        }
        let mut sets = sets.sets;
        let mut languages = Vec::new();
        sets.iter_mut().for_each(|set| spoken(set, &mut languages));
        Self {
            of_case: sets.len(),
            sets: sets.into_iter().map(Arc::from).collect(),
            joined: Arc::from(joined),
            words: Arc::default(),
            more_words: OnceLock::new(),
            languages,
            below: Arc::new(Below::new(view)),
            links: Arc::new(links),
            looked: looked(&entries, elements),
            elements,
            patterns: patterns
                .into_iter()
                .map(|(item, _)| (item.id, item.identifier))
                .collect(),
            entries: entries.into_iter().map(Arc::new).collect(),
            modules,
        }
    }

    /// These and those of `items`, what there is to find that is not in the
    /// case's file: nothing of the case is read again.
    #[must_use]
    pub fn and(&self, items: &[Item]) -> Self {
        let mut all = self.clone();
        all.more_words = OnceLock::new();
        let elements = self.entries.iter().take(self.elements);
        let places: HashMap<&str, usize> = elements
            .enumerate()
            .map(|(place, entry)| (entry.id.as_str(), place))
            .collect();
        for (place, item) in items.iter().enumerate() {
            let mut texts = texts_of(item);
            spoken(&mut texts, &mut all.languages);
            all.sets.push(Arc::from(texts));
            let set = all.sets.len() - 1;
            let mut entry = entry_of(item, Some(place), set, None, &places);
            // It is where the first element it is about is.
            let first = entry.on.first().and_then(|&at| self.entries.get(at));
            entry.module = first.and_then(|first| first.module.clone());
            all.entries.push(Arc::new(entry));
        }
        all.looked = looked(&all.entries, all.elements);
        all
    }

    /// The words of all the texts.
    pub(crate) fn words(&self) -> [&Words; 2] {
        let (case, more) = self.sets.split_at(self.of_case);
        let of = |sets: &[Arc<[Text]>]| Words::of(sets.iter().flat_map(|set| set.iter()));
        [
            self.words.get_or_init(|| of(case)),
            self.more_words.get_or_init(|| of(more)),
        ]
    }

    /// Whether a text has `term`, or what counts as it.
    pub(crate) fn has(&self, term: &Term) -> bool {
        let mut texts = self.sets.iter().flat_map(|set| set.iter());
        texts.any(|text| term.all_places(&text.folded.text).next().is_some())
    }

    /// How many of each kind of thing a search looks through, none left out.
    pub fn looked(&self) -> &[(Looked, usize)] {
        &self.looked
    }
}

impl Joined {
    /// Of a term of the case, if it has both. A pattern's parameter stands for
    /// what is not known yet.
    fn of(item: &Item) -> Option<Self> {
        let name = item.aliases.first()?;
        let is_term = item.kind == Kind::Term
            && item.pattern.is_none()
            && !tokens::is_token(&item.identifier)
            && fold(name).trim() != fold(&item.identifier).trim();
        is_term.then(|| Self {
            name: name.clone(),
            text: item.identifier.clone(),
        })
    }
}

fn texts_of(item: &Item) -> Vec<Text> {
    let own = item.texts.iter();
    std::iter::once(Text::new(Field::Identifier, &item.identifier, None))
        .chain(own.map(|(field, text, language)| Text {
            is_name: item.kind == Kind::Problem,
            ..Text::new(*field, text, language.as_deref())
        }))
        .collect()
}

/// The entry of `item`, the one at `place` of those handed in if it is one,
/// with its texts at `set`; `places` has the elements'.
fn entry_of(
    item: &Item,
    place: Option<usize>,
    set: usize,
    module: Option<Arc<Module>>,
    places: &HashMap<&str, usize>,
) -> Entry {
    let names = std::iter::once(&item.identifier).chain(&item.aliases);
    let on = item.on.iter();
    Entry {
        id: item.id.clone(),
        kind: item.kind,
        identifier: item.identifier.clone(),
        name: None,
        name_language: None,
        module,
        parents: Vec::new(),
        is_away: false,
        states: item.states.clone(),
        sets: vec![set],
        cited: Vec::new(),
        named: names.map(|name| fold(name).trim().to_owned()).collect(),
        on: on
            .filter_map(|id| places.get(id.as_str()).copied())
            .collect(),
        item: place,
        pattern: item.pattern.clone(),
        within: item.within.clone(),
        point: item.point.clone(),
    }
}

fn looked(entries: &[impl std::borrow::Borrow<Entry>], elements: usize) -> Vec<(Looked, usize)> {
    let mut counts = vec![(Looked::Elements, elements)];
    for entry in entries.iter().skip(elements) {
        let entry = entry.borrow();
        let of = match entry.kind {
            _ if entry.pattern.is_some() => Looked::Patterns,
            Kind::Element(_) => Looked::Elements,
            Kind::Term => Looked::Terms,
            Kind::Module => Looked::Modules,
            Kind::Line => Looked::Lines,
            Kind::ClaimPoint => Looked::ClaimPoints,
            Kind::Pattern => Looked::Patterns,
            Kind::Finding => Looked::Findings,
            Kind::Proposal => Looked::Proposals,
            Kind::Problem => Looked::Problems,
        };
        match counts.iter_mut().find(|(what, _)| *what == of) {
            Some((_, count)) => *count += 1,
            None => counts.push((of, 1)),
        }
    }
    counts
}

/// Says of each text which language it is in, by its place in `languages`, to
/// which one not there yet is added.
fn spoken(texts: &mut [Text], languages: &mut Vec<String>) {
    for text in texts {
        if text.field == Field::Identifier {
            continue;
        }
        let tag = text::primary(text.language.as_deref().unwrap_or("en"));
        if tag.is_empty() {
            continue;
        }
        let place = languages.iter().position(|each| *each == tag);
        text.spoken = Some(place.unwrap_or_else(|| {
            languages.push(tag);
            languages.len() - 1
        }));
    }
}

/// The sets of texts read so far.
#[derive(Default)]
struct Sets<'d> {
    sets: Vec<Vec<Text>>,
    /// The set with the descriptions of an element, or with its first alone.
    held: HashMap<(&'d str, bool), usize>,
    /// The set of each document and location cited, and of each cited in
    /// another file, as written.
    cited: HashMap<&'d str, usize>,
}

impl<'d> Sets<'d> {
    /// The sets with the texts `node` shows, in every language they are in.
    fn of(&mut self, document: &'d Document, node: &'d Node) -> Vec<usize> {
        let mut own = vec![Text::new(Field::Identifier, &node.identifier, None)];
        if let Some(name) = &node.name {
            own.push(Text::new(Field::Name, name, node.name_language.as_deref()));
        }
        // An away element shows the texts of the element it cites, and one of
        // a linked file only as the view reads it.
        let cited = match &node.away {
            Some(away) => away.file.is_none().then_some(away.cites.as_str()),
            None => Some(node.id.as_str()),
        };
        // A context that shows a term's definition, in every language of it.
        let term = node.term.as_ref().filter(|term| term.statement);
        let shared = [
            cited.map(|id| (id, false)),
            term.map(|term| (term.term.as_str(), true)),
        ];
        let mut sets: Vec<usize> = shared
            .into_iter()
            .flatten()
            .map(|(id, first)| self.held(document, id, first))
            .collect();
        // What the view drew from anything else: whatever is read is found.
        if let Some(statement) = &node.statement {
            let is_held = sets
                .iter()
                .filter_map(|&set| self.sets.get(set))
                .any(|set| {
                    set.iter()
                        .take_while(|text| text.field == Field::Statement)
                        .any(|text| text.original == *statement)
                });
            if !is_held {
                let language = node.statement_language.as_deref();
                own.push(Text::new(Field::Statement, statement, language));
            }
        }
        sets.insert(0, self.add(own));
        sets
    }

    /// The sets of what `node` cites, or the element it is away from; what a
    /// linked file's element cites is of that file.
    fn cited(&mut self, document: &'d Document, node: &'d Node) -> Vec<usize> {
        let id = match &node.away {
            Some(away) if away.file.is_some() => return Vec::new(),
            Some(away) => away.cites.as_str(),
            None => node.id.as_str(),
        };
        let Some(element) = document.get(id) else {
            return Vec::new();
        };
        let end = ReferenceEnd::ReferencedArtifactElement;
        let inside = element.references(end).iter().map(|id| id.as_str());
        let outside = element.hrefs(end).iter().map(|href| (href.as_str(), true));
        let mut sets = Vec::new();
        for (id, is_href) in inside.map(|id| (id, false)).chain(outside) {
            let set = match self.cited.get(id) {
                Some(&set) => set,
                None => {
                    let texts = if is_href {
                        vec![Text::new(Field::Location, id, Some(text::NO_LANGUAGE))]
                    } else {
                        document
                            .get(id)
                            .map(|cited| evidence(document, cited))
                            .unwrap_or_default()
                    };
                    let set = self.add(texts);
                    self.cited.insert(id, set);
                    set
                }
            };
            if !sets.contains(&set) {
                sets.push(set);
            }
        }
        sets
    }

    fn held(&mut self, document: &Document, id: &'d str, first: bool) -> usize {
        if let Some(&set) = self.held.get(&(id, first)) {
            return set;
        }
        let set = self.add(descriptions(document, id, first));
        self.held.insert((id, first), set);
        set
    }

    fn add(&mut self, texts: Vec<Text>) -> usize {
        self.sets.push(texts);
        self.sets.len() - 1
    }
}

/// What stands between the parts of a document in one text.
const BETWEEN: &str = " \u{B7} ";

/// What a case holds of a document or a location it cites. A term's text is
/// the glossary's.
fn evidence(document: &Document, cited: SacmElement<'_>) -> Vec<Text> {
    let mut texts = Vec::new();
    if matches!(
        cited.kind(),
        ElementKind::Term | ElementKind::Expression | ElementKind::Category
    ) {
        return texts;
    }
    let name = cited.name();
    let named = name.and_then(|name| text::value_text(document, name));
    let tag = |key| af_gsn::evidence::tag_text(document, cited, key);
    let said = |part: Option<&str>| {
        part.filter(|part| !part.trim().is_empty())
            .map(str::to_owned)
    };
    let document_cited = Cited {
        name: said(named),
        version: said(cited.version()),
        date: said(cited.date()),
    };
    let parts = [
        document_cited.name.clone(),
        document_cited.version.clone(),
        document_cited.date.clone(),
        tag(af_gsn::evidence::OWNER_KEY),
        tag(af_gsn::evidence::STATUS_KEY),
    ];
    let parts: Vec<String> = parts
        .into_iter()
        .flatten()
        .filter(|part| !part.trim().is_empty())
        .collect();
    if !parts.is_empty() {
        let mut at = document_cited
            .name
            .as_ref()
            .map_or(0, |name| name.len() + BETWEEN.len());
        let mut places = Vec::new();
        for (part, said) in [
            (Part::Version, &document_cited.version),
            (Part::Date, &document_cited.date),
        ] {
            if let Some(said) = said {
                places.push((part, at..at + said.len()));
                at += said.len() + BETWEEN.len();
            }
        }
        let language = name.and_then(text::marked_language);
        texts.push(Text {
            document: Some(Arc::new(document_cited)),
            parts: places,
            ..Text::new(Field::Cited, &parts.join(BETWEEN), language)
        });
    }
    let locations = cited.location().map(|location| location.values());
    for value in locations.unwrap_or_default() {
        if let Some(read) = text::value_text(document, value) {
            let language = text::marked_language(value);
            texts.push(Text::new(Field::Location, read, language));
        }
    }
    texts.extend(
        descriptions(document, cited.id().as_str(), false)
            .into_iter()
            .map(|text| Text {
                field: Field::Cited,
                ..text
            }),
    );
    texts
}

/// The descriptions of the element `id`, or its first alone, in every language
/// of each.
pub(crate) fn descriptions(document: &Document, id: &str, first: bool) -> Vec<Text> {
    let mut texts = Vec::new();
    let element = document.get(id);
    let descriptions = element.iter().flat_map(|element| element.descriptions());
    let most = if first { 1 } else { usize::MAX };
    for (index, description) in descriptions.take(most).enumerate() {
        let field = if index == 0 {
            Field::Statement
        } else {
            Field::Description
        };
        let values = description.content().map(|content| content.values());
        for value in values.unwrap_or_default() {
            if let Some(read) = text::value_text(document, value) {
                let language = text::marked_language(value);
                texts.push(Text::new(field, read, language));
            }
        }
    }
    texts
}

impl Entry {
    /// Whether `typed` names it: `G23`, or with its module before it,
    /// `[Braking]G23` or `Braking G23`.
    pub(crate) fn is_named(&self, typed: &Query) -> bool {
        let module = self.module.as_ref().map_or("", |module| &module.folded);
        let is_it = |whole: &str, identifier: &str| {
            let in_brackets = || {
                whole
                    .strip_prefix('[')?
                    .strip_prefix(module)?
                    .strip_prefix(']')
            };
            let before = || whole.strip_prefix(module)?.strip_prefix(' ');
            is_same_identifier(whole, identifier)
                || (!module.is_empty()
                    && in_brackets()
                        .or_else(before)
                        .is_some_and(|rest| is_same_identifier(rest.trim_start(), identifier)))
        };
        let mut wholes = typed.wholes.iter();
        wholes.any(|whole| self.named.iter().any(|name| is_it(whole, name)))
    }

    /// What says what it is: its statement, else its name, in the language
    /// read where it is in that, of the texts that are `allowed`.
    pub(crate) fn first_text<'t>(
        &self,
        all: &'t Texts,
        reads: &str,
        allowed: impl Fn(&Text) -> bool,
    ) -> Option<&'t Text> {
        let of = |field| {
            let sets = self.sets.iter().filter_map(|&set| all.sets.get(set));
            let is_it = |text: &&Text| text.field == field && allowed(text);
            let mut texts = sets.flat_map(|set| set.iter()).filter(is_it);
            let first = texts.clone().next();
            texts.find(|text| text.is_in(reads)).or(first)
        };
        of(Field::Statement).or_else(|| of(Field::Name))
    }
}
