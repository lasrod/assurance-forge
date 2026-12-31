//! What an element is connected to, one step away (FN12 of
//! `docs/architecture/find.md`): by a line, by what it cites, or by citing the
//! same document.

use std::collections::{HashMap, HashSet};

use af_gsn::view::{EdgeKind, View};

use crate::texts::{Entry, Text, Texts};
use crate::{Field, Kind};

/// How one element is connected to another, seen from the first, in the order
/// they are offered: a challenge changes how a claim is read, so it comes
/// first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Relation {
    /// By a challenge of it, or of a line that leaves it.
    ChallengedBy,
    Challenges,
    Supports,
    SupportedBy,
    /// Its context, assumptions and justifications.
    Context,
    InContextOf,
    /// A document or a location; of an away element, the element it repeats,
    /// and of a module or contract reference, the module.
    Cites,
    /// An away element that repeats it.
    CitedBy,
    /// Another element that cites a document it cites.
    SameDocument,
}

/// The elements and documents an element is connected to in one way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connections {
    pub relation: Relation,
    pub to: Vec<Connection>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub to: To,
    /// Of a challenge of a line, the end of that line which is not the
    /// element's own, by its identifier.
    pub line: Option<String>,
    pub is_defeated: bool,
    /// The line between them is, by which it is then connected no longer.
    pub is_line_defeated: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum To {
    Element {
        id: String,
        kind: Kind,
        identifier: String,
        name: Option<String>,
        name_language: Option<String>,
        /// Of one with no name, what it states, and the language of that.
        statement: Option<(String, Option<String>)>,
        /// The module that holds it: its SACM id and its identifier.
        module: Option<(String, String)>,
        pattern: Option<String>,
    },
    /// By its SACM id and its identifier.
    Module { id: String, identifier: String },
    /// By its name, in `language`: `None` where the case gives it none.
    Document {
        name: Option<String>,
        language: Option<String>,
        version: Option<String>,
        date: Option<String>,
    },
    /// The address of what is cited, of which the case says no more.
    Location { address: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Link {
    relation: Relation,
    to: End,
    /// The place of the line's other end, of a challenge of a line.
    line: Option<usize>,
    is_line_defeated: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum End {
    Element(usize),
    Module(String),
}

/// The lines and citations of the elements, by their place in
/// [`Texts::entries`].
#[derive(Clone, Debug, Default)]
pub(crate) struct Links {
    of: HashMap<usize, Vec<Link>>,
    /// Those there, so that two lines between the same two are one connection.
    had: HashSet<(usize, Link)>,
    /// The elements that cite each document, by the place of its set. An away
    /// element cites none itself.
    citers: HashMap<usize, Vec<usize>>,
}

impl Links {
    /// Adds the lines `view` draws, `places` the places of its elements.
    pub(crate) fn add(&mut self, view: &View, places: &HashMap<&str, usize>) {
        let place = |id: &String| places.get(id.as_str()).copied();
        // Of each line the end it leaves, whose line it is, and the other.
        let mut lines: HashMap<&str, (usize, usize)> = HashMap::new();
        for edge in &view.edges {
            let (Some(from), Some(to)) = (place(&edge.from), place(&edge.to)) else {
                continue;
            };
            lines
                .entry(edge.relationship.as_str())
                .or_insert((from, to));
        }
        for edge in &view.edges {
            let Some(from) = place(&edge.from) else {
                continue;
            };
            let (to, line) = match place(&edge.to) {
                Some(to) => (to, None),
                None => match lines.get(edge.to.as_str()) {
                    Some(&(own, other)) => (own, Some(other)),
                    None => continue,
                },
            };
            let (from_is, to_is) = match edge.kind {
                EdgeKind::SupportedBy => (Relation::SupportedBy, Relation::Supports),
                EdgeKind::InContextOf => (Relation::Context, Relation::InContextOf),
                EdgeKind::Challenge => (Relation::Challenges, Relation::ChallengedBy),
                // A cited relationship says none of these.
                EdgeKind::Neutral => continue,
            };
            self.link(from, from_is, End::Element(to), line, edge.defeated);
            self.link(to, to_is, End::Element(from), line, edge.defeated);
        }
        for node in &view.nodes {
            let Some(at) = place(&node.id) else { continue };
            let cited = node.away.as_ref().and_then(|away| place(&away.cites));
            if let Some(cited) = cited {
                self.link(at, Relation::Cites, End::Element(cited), None, false);
                self.link(cited, Relation::CitedBy, End::Element(at), None, false);
            } else if let Some(reference) = &node.reference {
                let module = End::Module(reference.names.clone());
                self.link(at, Relation::Cites, module, None, false);
            }
        }
    }

    /// Adds that each of `entries` cites its documents.
    pub(crate) fn cite(&mut self, entries: &[Entry]) {
        for (place, entry) in entries.iter().enumerate() {
            if entry.is_away {
                continue;
            }
            for &set in &entry.cited {
                self.citers.entry(set).or_default().push(place);
            }
        }
    }

    fn link(
        &mut self,
        from: usize,
        relation: Relation,
        to: End,
        line: Option<usize>,
        is_line_defeated: bool,
    ) {
        let link = Link {
            relation,
            to,
            line,
            is_line_defeated,
        };
        if self.had.insert((from, link.clone())) {
            self.of.entry(from).or_default().push(link);
        }
    }

    /// The other elements that cite a document `entry`, at `place`, cites.
    fn beside(&self, entry: &Entry, place: usize) -> Vec<usize> {
        if entry.is_away {
            return Vec::new();
        }
        let citers = entry.cited.iter().filter_map(|set| self.citers.get(set));
        let mut others: Vec<usize> = citers.flatten().copied().collect();
        others.sort_unstable();
        others.dedup();
        others.retain(|&other| other != place);
        others
    }

    /// How many the element at `place` has in each way, in their order.
    pub(crate) fn counts(
        &self,
        texts: &Texts,
        entry: &Entry,
        place: usize,
    ) -> Vec<(Relation, usize)> {
        let mut counts = std::collections::BTreeMap::new();
        let links = self.of.get(&place).into_iter().flatten();
        for relation in links.map(|link| link.relation) {
            *counts.entry(relation).or_insert(0) += 1;
        }
        for (relation, count) in [
            (Relation::Cites, documents(texts, entry).len()),
            (Relation::SameDocument, self.beside(entry, place).len()),
        ] {
            if count > 0 {
                *counts.entry(relation).or_insert(0) += count;
            }
        }
        counts.into_iter().collect()
    }

    /// Those of the element at `place`, in their order.
    fn of(&self, texts: &Texts, place: usize, reads: &str) -> Vec<Connections> {
        let Some(entry) = texts.entries.get(place) else {
            return Vec::new();
        };
        let mut all: Vec<Connections> = Vec::new();
        let mut add = |relation: Relation, connection: Connection| {
            let had = all.iter_mut().find(|each| each.relation == relation);
            match had {
                Some(had) => had.to.push(connection),
                None => all.push(Connections {
                    relation,
                    to: vec![connection],
                }),
            }
        };
        for link in self.of.get(&place).into_iter().flatten() {
            let identifier = |at: usize| Some(texts.entries.get(at)?.identifier.clone());
            let (to, is_defeated) = match &link.to {
                End::Element(at) => match texts.entries.get(*at) {
                    Some(other) => (element(texts, other, reads), other.is_defeated()),
                    None => continue,
                },
                End::Module(id) => {
                    let module = texts.modules.iter().find(|module| module.id == *id);
                    let Some(module) = module else { continue };
                    let to = To::Module {
                        id: module.id.clone(),
                        identifier: module.identifier.clone(),
                    };
                    (to, false)
                }
            };
            let connection = Connection {
                to,
                line: link.line.and_then(identifier),
                is_defeated,
                is_line_defeated: link.is_line_defeated,
            };
            add(link.relation, connection);
        }
        if !entry.is_away {
            for text in documents(texts, entry) {
                let to = document(text);
                let connection = Connection {
                    to,
                    line: None,
                    is_defeated: false,
                    is_line_defeated: false,
                };
                add(Relation::Cites, connection);
            }
            for other in self.beside(entry, place) {
                if let Some(other) = texts.entries.get(other) {
                    let connection = Connection {
                        to: element(texts, other, reads),
                        line: None,
                        is_defeated: other.is_defeated(),
                        is_line_defeated: false,
                    };
                    add(Relation::SameDocument, connection);
                }
            }
        }
        all.sort_by_key(|each| each.relation);
        all
    }
}

/// What says of each document `entry` cites which it is; its locations, when it
/// cites no more: beside a document, one says where that is.
fn documents<'t>(texts: &'t Texts, entry: &Entry) -> Vec<&'t Text> {
    if entry.is_away {
        return Vec::new();
    }
    let cited = entry.cited.iter().filter_map(|&set| texts.sets.get(set));
    let firsts: Vec<&Text> = cited.filter_map(|set| set.first()).collect();
    let is_document = |text: &&Text| text.field == Field::Cited;
    match firsts.iter().any(is_document) {
        true => firsts.into_iter().filter(is_document).collect(),
        false => firsts,
    }
}

fn document(text: &Text) -> To {
    if text.field == Field::Location {
        let address = text.original.clone();
        return To::Location { address };
    }
    let language = text.language.clone();
    match &text.document {
        Some(cited) => To::Document {
            name: cited.name.clone(),
            language,
            version: cited.version.clone(),
            date: cited.date.clone(),
        },
        // Only described.
        None => To::Document {
            name: Some(text.original.clone()),
            language,
            version: None,
            date: None,
        },
    }
}

fn element(texts: &Texts, entry: &Entry, reads: &str) -> To {
    let is_named = |name: &String| !name.trim().is_empty() && name.trim() != entry.identifier;
    let statement = match entry.name.as_ref().is_some_and(is_named) {
        true => None,
        false => entry
            .first_text(texts, reads, |text| !text.original.trim().is_empty())
            .filter(|text| text.field == Field::Statement)
            .map(|text| (text.original.clone(), text.language.clone())),
    };
    To::Element {
        id: entry.id.clone(),
        kind: entry.kind,
        identifier: entry.identifier.clone(),
        name: entry.name.clone(),
        name_language: entry.name_language.clone(),
        statement,
        module: (entry.module.as_ref())
            .map(|module| (module.id.clone(), module.identifier.clone())),
        pattern: entry.pattern.clone(),
    }
}

/// What the element `id` is connected to, for a case read in `reads`: nothing
/// of what is no element, or is not there.
pub fn connections(texts: &Texts, id: &str, reads: &str) -> Vec<Connections> {
    let mut entries = texts.entries.iter();
    let place = entries.position(|entry| matches!(entry.kind, Kind::Element(_)) && entry.id == id);
    place.map_or_else(Vec::new, |place| texts.links.of(texts, place, reads))
}
