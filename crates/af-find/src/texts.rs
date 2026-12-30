//! The texts of a case that a search looks through, each folded once.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use af_gsn::view::{self, Node, NodeKind, View};
use af_terms::text;
use sacm::model::Document;

use crate::Field;
use crate::fold::{Folded, fold};
use crate::query::{Query, is_same_identifier};

/// The texts of every element drawn, in the file's order. Made from one state
/// of the case and of no use after it changes.
#[derive(Clone, Debug, Default)]
pub struct Texts {
    pub(crate) entries: Vec<Entry>,
    /// The texts, those of one element together. Many elements may show one
    /// set, and a search reads each set once.
    pub(crate) sets: Vec<Vec<Text>>,
}

/// The module that holds an element: one for all of its elements.
#[derive(Debug)]
pub(crate) struct Module {
    pub(crate) id: String,
    pub(crate) identifier: String,
    folded: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) id: String,
    pub(crate) kind: NodeKind,
    pub(crate) identifier: String,
    pub(crate) name: Option<String>,
    pub(crate) name_language: Option<String>,
    pub(crate) module: Option<Arc<Module>>,
    /// Where in [`Texts::entries`] what it stands under is.
    pub(crate) parents: Vec<usize>,
    pub(crate) is_away: bool,
    /// What it alone shows, its identifier first; then the sets it shares with
    /// the element they are of. Each is a place in [`Texts::sets`].
    pub(crate) sets: Vec<usize>,
    /// Its identifier folded.
    identifier_folded: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Text {
    pub(crate) field: Field,
    /// Its `lang`, or `None` when it has none.
    pub(crate) language: Option<String>,
    pub(crate) original: String,
    pub(crate) folded: Folded,
}

impl Text {
    fn new(field: Field, original: &str, language: Option<&str>) -> Self {
        Self {
            field,
            language: language.map(str::to_owned),
            original: original.to_owned(),
            folded: Folded::new(original),
        }
    }

    /// Whether it is read when the case is read in `language`: one with no
    /// language is read as English (#1307).
    pub(crate) fn is_in(&self, language: &str) -> bool {
        text::is_same_language(self.language.as_deref().unwrap_or("en"), language)
    }
}

impl Texts {
    /// The texts of what `view`, the case's whole view, draws of `document`.
    pub fn new(document: &Document, view: &View) -> Self {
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
        let mut modules: HashMap<&str, Option<Arc<Module>>> = HashMap::new();
        for id in view.nodes.iter().filter_map(|node| node.module.as_deref()) {
            modules.entry(id).or_insert_with(|| {
                let identifier = view::module_identifier(document, id)?;
                let folded = fold(&identifier).trim().to_owned();
                Some(Arc::new(Module {
                    id: id.to_owned(),
                    identifier,
                    folded,
                }))
            });
        }
        let mut sets = Sets::default();
        let entries = view
            .nodes
            .iter()
            .map(|node| {
                let module = node.module.as_deref();
                Entry {
                    id: node.id.clone(),
                    kind: node.kind,
                    identifier: node.shown_identifier(),
                    name: node.name.clone(),
                    name_language: node.name_language.clone(),
                    module: module.and_then(|id| modules.get(id)?.clone()),
                    parents: parents.remove(node.id.as_str()).unwrap_or_default(),
                    is_away: node.away.is_some(),
                    sets: sets.of(document, node),
                    identifier_folded: fold(&node.identifier).trim().to_owned(),
                }
            })
            .collect();
        Self {
            entries,
            sets: sets.sets,
        }
    }

    /// How many elements a search looks through.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The sets of texts read so far.
#[derive(Default)]
struct Sets<'d> {
    sets: Vec<Vec<Text>>,
    /// The set with the descriptions of an element, or with its first alone.
    held: HashMap<(&'d str, bool), usize>,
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

/// The descriptions of the element `id`, or its first alone, in every language
/// of each.
fn descriptions(document: &Document, id: &str, first: bool) -> Vec<Text> {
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
        let identifier = self.identifier_folded.as_str();
        let module = self.module.as_ref().map_or("", |module| &module.folded);
        typed.wholes.iter().any(|whole| {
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
        })
    }

    /// What says what it is: its statement, else its name, in the language
    /// read where it is in that.
    pub(crate) fn first_text<'t>(&self, all: &'t Texts, reads: &str) -> Option<&'t Text> {
        let of = |field| {
            let sets = self.sets.iter().filter_map(|&set| all.sets.get(set));
            let mut texts = sets.flatten().filter(move |text| text.field == field);
            let first = texts.clone().next();
            texts.find(|text| text.is_in(reads)).or(first)
        };
        of(Field::Statement).or_else(|| of(Field::Name))
    }
}
