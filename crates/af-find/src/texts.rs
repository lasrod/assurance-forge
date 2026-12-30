//! The texts of a case that a search looks through, each folded once.

use std::collections::HashMap;

use af_gsn::view::{self, Node, NodeKind, View};
use af_terms::text;
use sacm::model::{Document, LangString};

use crate::Field;
use crate::fold::{Folded, fold};
use crate::query::{Query, Term};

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
    pub(crate) parents: Vec<(String, String)>,
    pub(crate) is_away: bool,
    pub(crate) texts: Vec<Text>,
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
        let shown: HashMap<&str, String> = view
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node.shown_identifier()))
            .collect();
        let mut parents: HashMap<&str, Vec<(String, String)>> = HashMap::new();
        for edge in &view.edges {
            // A challenge points at what it challenges; every other line from
            // what stands above.
            let (above, below) = match edge.kind {
                view::EdgeKind::Challenge => (&edge.to, &edge.from),
                _ => (&edge.from, &edge.to),
            };
            if let Some(identifier) = shown.get(above.as_str()) {
                let parents = parents.entry(below).or_default();
                if parents.iter().all(|(id, _)| id != above) {
                    parents.push((above.clone(), identifier.clone()));
                }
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
                    texts: texts(document, node),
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

/// The texts `node` shows, in every language they are held in.
fn texts(document: &Document, node: &Node) -> Vec<Text> {
    let mut texts = vec![Text::new(Field::Identifier, &node.identifier, None)];
    if let Some(name) = &node.name {
        texts.push(Text::new(Field::Name, name, node.name_language.as_deref()));
    }
    // An away element shows the texts of the element it cites, and one of a
    // linked file only as the view reads it.
    let own = match &node.away {
        Some(away) => away.file.is_none().then_some(away.cites.as_str()),
        None => Some(node.id.as_str()),
    };
    if let Some(element) = own.and_then(|id| document.get(id)) {
        for (index, description) in element.descriptions().enumerate() {
            let field = if index == 0 {
                Field::Statement
            } else {
                Field::Description
            };
            let values = description
                .content()
                .map(|content| content.values())
                .unwrap_or_default();
            add(&mut texts, document, field, values);
        }
    }
    // A context that shows a term's definition, in every language of it.
    if let Some(term) = node.term.as_ref().filter(|term| term.statement)
        && let Some(term) = document.get(term.term.as_str())
        && let Some(definition) = term.descriptions().next().and_then(|first| first.content())
    {
        add(&mut texts, document, Field::Statement, definition.values());
    }
    // What the view drew from anything else: whatever is read is found.
    if let Some(statement) = &node.statement
        && texts.iter().all(|text| text.original != *statement)
    {
        texts.push(Text::new(
            Field::Statement,
            statement,
            node.statement_language.as_deref(),
        ));
    }
    texts
}

fn add(texts: &mut Vec<Text>, document: &Document, field: Field, values: &[LangString]) {
    for value in values {
        if let Some(read) = text::value_text(document, value) {
            texts.push(Text::new(field, read, text::marked_language(value)));
        }
    }
}

impl Entry {
    /// Whether `typed` names it: `G23`, or with its module before it,
    /// `[Braking]G23` or `Braking G23`.
    pub(crate) fn is_named(&self, typed: &Query) -> bool {
        let Some(identifier) = self.texts.first().map(|text| text.folded.text.as_str()) else {
            return false;
        };
        let is = |typed: &Term| typed.is_all_of(identifier);
        if typed.whole.as_ref().is_some_and(is) {
            return true;
        }
        let module = self.module_folded.as_str();
        let whole = typed.folded.as_str();
        let rest = whole
            .strip_prefix('[')
            .and_then(|rest| rest.strip_prefix(module)?.strip_prefix(']'))
            .or_else(|| whole.strip_prefix(module)?.strip_prefix(' '));
        rest.filter(|_| !module.is_empty())
            .and_then(|rest| Term::phrase(rest.trim_start()))
            .is_some_and(|rest| is(&rest))
    }

    /// What says what it is: its statement, else its name.
    pub(crate) fn first_text(&self) -> Option<&Text> {
        let of = |field| self.texts.iter().find(|text| text.field == field);
        of(Field::Statement).or_else(|| of(Field::Name))
    }
}
