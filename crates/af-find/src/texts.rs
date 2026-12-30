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
}

#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) id: String,
    pub(crate) kind: NodeKind,
    pub(crate) identifier: String,
    pub(crate) name: Option<String>,
    pub(crate) name_language: Option<String>,
    pub(crate) module: Option<(String, String)>,
    /// Its module's identifier folded, or nothing.
    module_folded: String,
    /// Where in [`Texts::entries`] what it stands under is.
    pub(crate) parents: Vec<usize>,
    pub(crate) is_away: bool,
    /// Shared with the away elements that show them too.
    pub(crate) texts: Vec<Arc<Text>>,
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
        let mut modules: HashMap<&str, Option<(String, String)>> = HashMap::new();
        for id in view.nodes.iter().filter_map(|node| node.module.as_deref()) {
            modules.entry(id).or_insert_with(|| {
                let identifier = view::module_identifier(document, id)?;
                let folded = fold(&identifier).trim().to_owned();
                Some((identifier, folded))
            });
        }
        let mut held = HashMap::new();
        let entries = view
            .nodes
            .iter()
            .map(|node| {
                let module = node.module.as_deref();
                let named = module.and_then(|id| Some((id, modules.get(id)?.as_ref()?)));
                Entry {
                    id: node.id.clone(),
                    kind: node.kind,
                    identifier: node.shown_identifier(),
                    name: node.name.clone(),
                    name_language: node.name_language.clone(),
                    module: named.map(|(id, (identifier, _))| (id.to_owned(), identifier.clone())),
                    module_folded: named
                        .map(|(_, (_, folded))| folded.clone())
                        .unwrap_or_default(),
                    parents: parents.remove(node.id.as_str()).unwrap_or_default(),
                    is_away: node.away.is_some(),
                    texts: texts(document, node, &mut held),
                }
            })
            .collect();
        Self { entries }
    }

    /// How many elements a search looks through.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The texts `node` shows, in every language they are held in. `held` has those
/// of each element read before: many may cite one.
fn texts<'d>(
    document: &'d Document,
    node: &'d Node,
    held: &mut HashMap<&'d str, Vec<Arc<Text>>>,
) -> Vec<Arc<Text>> {
    let mut texts = vec![Arc::new(Text::new(
        Field::Identifier,
        &node.identifier,
        None,
    ))];
    if let Some(name) = &node.name {
        let language = node.name_language.as_deref();
        texts.push(Arc::new(Text::new(Field::Name, name, language)));
    }
    // An away element shows the texts of the element it cites, and one of a
    // linked file only as the view reads it.
    let own = match &node.away {
        Some(away) => away.file.is_none().then_some(away.cites.as_str()),
        None => Some(node.id.as_str()),
    };
    if let Some(id) = own {
        let own = held.entry(id).or_insert_with(|| descriptions(document, id));
        texts.extend(own.iter().cloned());
    }
    // A context that shows a term's definition, in every language of it.
    if let Some(term) = node.term.as_ref().filter(|term| term.statement) {
        let id = term.term.as_str();
        let own = held.entry(id).or_insert_with(|| descriptions(document, id));
        let definition = own.iter().filter(|text| text.field == Field::Statement);
        texts.extend(definition.cloned());
    }
    // What the view drew from anything else: whatever is read is found.
    if let Some(statement) = &node.statement
        && texts.iter().all(|text| text.original != *statement)
    {
        let language = node.statement_language.as_deref();
        texts.push(Arc::new(Text::new(Field::Statement, statement, language)));
    }
    texts
}

/// Every description of the element `id`, in every language of each.
fn descriptions(document: &Document, id: &str) -> Vec<Arc<Text>> {
    let mut texts = Vec::new();
    let element = document.get(id);
    let descriptions = element.iter().flat_map(|element| element.descriptions());
    for (index, description) in descriptions.enumerate() {
        let field = if index == 0 {
            Field::Statement
        } else {
            Field::Description
        };
        let values = description.content().map(|content| content.values());
        for value in values.unwrap_or_default() {
            if let Some(read) = text::value_text(document, value) {
                let language = text::marked_language(value);
                texts.push(Arc::new(Text::new(field, read, language)));
            }
        }
    }
    texts
}

impl Entry {
    /// Whether `typed` names it: `G23`, or with its module before it,
    /// `[Braking]G23` or `Braking G23`.
    pub(crate) fn is_named(&self, typed: &Query) -> bool {
        let Some(identifier) = self.texts.first().map(|text| text.folded.text.trim()) else {
            return false;
        };
        let module = self.module_folded.as_str();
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
    pub(crate) fn first_text(&self, reads: &str) -> Option<&Text> {
        let of = |field| {
            let mut texts = self.texts.iter().filter(move |text| text.field == field);
            let first = texts.clone().next();
            texts
                .find(|text| text.is_in(reads))
                .or(first)
                .map(Arc::as_ref)
        };
        of(Field::Statement).or_else(|| of(Field::Name))
    }
}
