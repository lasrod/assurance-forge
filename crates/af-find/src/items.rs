//! What a case has beside its elements, each as something to find: terms,
//! modules, lines, assurance claim points and patterns. Findings, proposals and
//! problems are not in the case's file, and are handed in as [`Item`]s.

use std::collections::HashSet;

use af_gsn::architecture;
use af_gsn::view::{self, NodeKind, View};
use af_terms::{scope, text};
use sacm::model::Document;

use crate::Field;
use crate::filter::State;
use crate::fold::fold;

/// What a result is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Element(NodeKind),
    /// A term of the glossary.
    Term,
    /// A module or a contract module.
    Module,
    /// A line, by its relationship.
    Line,
    /// An assurance claim point, by its claim.
    ClaimPoint,
    /// A pattern package the case holds.
    Pattern,
    Finding,
    Proposal,
    Problem,
}

/// Something to find that is no element.
#[derive(Clone, Debug)]
pub struct Item {
    pub kind: Kind,
    /// What it is opened by: a SACM id, or the id of a finding or a proposal.
    pub id: String,
    /// What it is called, and what is typed for it alone.
    pub identifier: String,
    /// What else is typed for it alone, such as a term's name beside its text.
    pub aliases: Vec<String>,
    /// The elements it is about, by SACM id, the first the one to show.
    pub on: Vec<String>,
    /// The module that holds it, by SACM id.
    pub module: Option<String>,
    /// The pattern package that holds it, or that it is.
    pub pattern: Option<String>,
    pub states: Vec<State>,
    /// The glossary a term is in, by its name.
    pub within: Option<String>,
    pub point: Option<Point>,
    /// Its texts, each with its `lang` as an element's text has it: `""` for
    /// one that is in no language known.
    pub texts: Vec<(Field, String, Option<String>)>,
}

/// Where an assurance claim point is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    /// The relationship it is on, by SACM id.
    pub line: String,
    /// Its claim is a text of its own, which no diagram draws, and not a goal.
    pub is_description: bool,
}

impl Item {
    pub fn new(kind: Kind, id: &str, identifier: &str) -> Self {
        Self {
            kind,
            id: id.to_owned(),
            identifier: identifier.to_owned(),
            aliases: Vec::new(),
            on: Vec::new(),
            module: None,
            pattern: None,
            states: Vec::new(),
            within: None,
            point: None,
            texts: Vec::new(),
        }
    }

    /// The same with `text`, unless that is empty.
    #[must_use]
    pub fn with(mut self, field: Field, text: Option<&str>, language: Option<&str>) -> Self {
        if let Some(text) = text.filter(|text| !text.trim().is_empty()) {
            let language = language.map(str::to_owned);
            self.texts.push((field, text.to_owned(), language));
        }
        self
    }

    /// The same with the descriptions of the element `id`.
    fn described(mut self, document: &Document, id: &str) -> Self {
        self.texts.extend(descriptions(document, id));
        self
    }
}

/// Every description of the element `id`, in every language of each.
fn descriptions(document: &Document, id: &str) -> Vec<(Field, String, Option<String>)> {
    crate::texts::descriptions(document, id, false)
        .into_iter()
        .map(|text| (text.field, text.original, text.language))
        .collect()
}

/// All of them, in the order they stand in a group when they match as well.
pub(crate) fn of_case(document: &Document, view: &View) -> Vec<Item> {
    let mut items = terms(document);
    items.extend(modules(document));
    items.extend(lines(document, view));
    items.extend(claim_points(document, view));
    items
}

fn terms(document: &Document) -> Vec<Item> {
    let glossary = af_terms::glossary(document, text::DEFAULT_LANGUAGE);
    let mut items = Vec::new();
    for package in glossary.packages {
        for term in package.terms {
            let mut item = Item::new(Kind::Term, &term.id, &term.value)
                .described(document, &term.id)
                .with(Field::Description, term.source.as_deref(), Some(""));
            // One with no text yet is called by its name.
            if item.identifier.trim().is_empty() {
                item.identifier = term.name.clone().unwrap_or_else(|| term.id.clone());
            }
            if let Some(name) = term.name.filter(|name| *name != item.identifier) {
                // "Safety goal" says nothing more of "safety goal".
                if fold(&name) != fold(&item.identifier) {
                    item = item.with(Field::Name, Some(&name), Some(""));
                }
                item.aliases.push(name);
            }
            item.pattern.clone_from(&package.pattern);
            item.within.clone_from(&package.name);
            items.push(item);
        }
    }
    items
}

fn modules(document: &Document) -> Vec<Item> {
    let modules = architecture::modules(document).into_iter();
    modules
        .map(|module| {
            let mut item = Item::new(Kind::Module, &module.id, &module.identifier)
                .described(document, &module.id);
            item.module = module.holder;
            item
        })
        .collect()
}

/// The lines that have something to read: a description, or that they are
/// defeated.
fn lines(document: &Document, view: &View) -> Vec<Item> {
    let called = Called::new(view);
    let mut seen = HashSet::new();
    let mut items = Vec::new();
    for edge in &view.edges {
        if !seen.insert(edge.relationship.as_str()) {
            continue;
        }
        let id = edge.relationship.as_str();
        let mut item =
            Item::new(Kind::Line, id, &called.line(&edge.from, &edge.to)).described(document, id);
        if edge.defeated {
            item.states.push(State::Defeated);
        }
        if item.texts.is_empty() && !edge.defeated {
            continue;
        }
        item.on = vec![edge.from.clone(), edge.to.clone()];
        item.module = view::argument_package_of(document, id);
        items.push(item);
    }
    items
}

fn claim_points(document: &Document, view: &View) -> Vec<Item> {
    let points = view.acps.iter().map(|point| {
        let mut item = Item::new(Kind::ClaimPoint, &point.claim, &point.label);
        item.point = Some(Point {
            line: point.relationship.clone(),
            is_description: point.description,
        });
        // The text of a goal is the goal's, which is found itself.
        if point.description {
            item = item.described(document, &point.claim);
        }
        item.on = vec![point.from.clone(), point.to.clone()];
        item.module = view::argument_package_of(document, &point.relationship);
        item
    });
    points.collect()
}

/// The patterns the case holds, each with its view, whose elements are found
/// too.
pub(crate) fn patterns(document: &Document, language: &str) -> Vec<(Item, View)> {
    let views = view::pattern_views(document, language);
    scope::pattern_packages(document)
        .into_iter()
        .zip(views)
        .map(|(package, view)| {
            let id = package.id().as_str();
            let name = package
                .name()
                .and_then(|name| text::value_text(document, name));
            let mut item = Item::new(Kind::Pattern, id, name.unwrap_or(id)).described(document, id);
            item.pattern = Some(id.to_owned());
            (item, view)
        })
        .collect()
}

/// What the ends of a line are called.
struct Called<'v>(std::collections::HashMap<&'v str, String>);

impl<'v> Called<'v> {
    fn new(view: &'v View) -> Self {
        let nodes = view.nodes.iter();
        Self(
            nodes
                .map(|node| (node.id.as_str(), node.shown_identifier()))
                .collect(),
        )
    }

    fn line(&self, from: &str, to: &str) -> String {
        let called = |id: &str| self.0.get(id).cloned().unwrap_or_else(|| id.to_owned());
        format!("{} \u{2192} {}", called(from), called(to))
    }
}
