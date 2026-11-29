//! The evidence register (EV1 to EV6, EV8 of
//! `docs/roadmap/milestone-3-evidence.md`; V1 to V4 of
//! `docs/standards/sacm-gsn-mapping.md`).
//!
//! A row is a node the view draws as a Solution (V1): the view has decided
//! what is evidence (R1, R9), so nothing is derived again here. What it
//! supports and challenges are the view's edges (V2); what it cites is its
//! `referencedArtifactElement` (V3); its locations are those of the
//! `Resource`s it cites directly (V4).

use af_gsn::view::{EdgeKind, NodeKind, View, argument_package_of};
use sacm::model::{Document, ElementKind as SacmKind, ReferenceEnd, SacmElement};

/// A piece of evidence: a node the view draws as a Solution (V1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    /// The SACM id of the `ArtifactReference`.
    pub id: String,
    /// Its GSN identifier (T1).
    pub identifier: String,
    /// Its name and statement as the view draws them (T2, T3).
    pub name: Option<String>,
    pub statement: Option<String>,
    /// It challenges something: counter evidence (E5, EV2).
    pub counter: bool,
    /// The SACM id of the argument package that holds it.
    pub package: Option<String>,
    /// The nodes it supports, by the view's `SupportedBy` lines (V2).
    pub supports: Vec<Target>,
    /// What it challenges, a node or a line (V2, E5).
    pub challenges: Vec<Target>,
    /// What its `referencedArtifactElement` cites, by id, in order (V3).
    pub cites: Vec<Cited>,
    /// What it cites in another document, as written (V3): not resolved.
    pub hrefs: Vec<String>,
    /// The location of each `Resource` it cites directly (V4).
    pub locations: Vec<Location>,
}

/// What a piece of evidence supports or challenges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A node of the view: its SACM id and GSN identifier.
    Node { id: String, identifier: String },
    /// A line of the view: the relationship's SACM id, and the identifiers
    /// of the nodes at the ends of its first line, as the arrow points.
    Line {
        relationship: String,
        from: String,
        to: String,
    },
}

/// An element a piece of evidence cites (V3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cited {
    /// The SACM id, as the reference names it.
    pub id: String,
    /// The SACM class of the element, as SACM 2.3 spells it (`Artifact`,
    /// `Resource`, `Term`…); `None` for an id of no element of the document.
    pub class: Option<&'static str>,
    /// Its name, or a term's value when it has none; `None` when it has
    /// neither.
    pub name: Option<String>,
}

/// The location of a `Resource` a piece of evidence cites (V4, EV6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    /// The SACM id of the `Resource`.
    pub resource: String,
    /// The location, read as T3 reads a text, in the language asked.
    pub text: String,
    /// The GSN identifiers of the other pieces of evidence that cite the
    /// same `Resource` (EV8), in document order.
    pub shared_with: Vec<String>,
}

/// The evidence of `document`, as `view` (its view) draws it, in document
/// order; locations in `language` (T3).
pub fn evidence(document: &Document, view: &View, language: &str) -> Vec<Evidence> {
    let solutions: Vec<_> = view
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Solution)
        .collect();
    let identifier = |id: &str| {
        view.nodes
            .iter()
            .find(|node| node.id == id)
            .map_or_else(|| id.to_owned(), |node| node.identifier.clone())
    };
    // Which evidence cites each Resource, for EV8.
    let cited_by = |resource: &str, by: &str| -> Vec<String> {
        solutions
            .iter()
            .filter(|other| other.id != by)
            .filter(|other| {
                document.get(&other.id).is_some_and(|element| {
                    element
                        .references(ReferenceEnd::ReferencedArtifactElement)
                        .iter()
                        .any(|id| id.as_str() == resource)
                })
            })
            .map(|other| other.identifier.clone())
            .collect()
    };
    solutions
        .iter()
        .map(|node| {
            let element = document.get(&node.id);
            let referenced = element
                .map(|element| element.references(ReferenceEnd::ReferencedArtifactElement))
                .unwrap_or_default();
            let challenges: Vec<Target> = view
                .edges
                .iter()
                .filter(|edge| edge.kind == EdgeKind::Challenge && edge.from == node.id)
                .map(|edge| {
                    if edge.to_relationship {
                        // The challenged relationship's first line names it.
                        let line = view
                            .edges
                            .iter()
                            .find(|line| line.relationship == edge.to && !line.to_relationship);
                        Target::Line {
                            relationship: edge.to.clone(),
                            from: line.map_or_else(String::new, |line| identifier(&line.from)),
                            to: line.map_or_else(String::new, |line| identifier(&line.to)),
                        }
                    } else {
                        Target::Node {
                            id: edge.to.clone(),
                            identifier: identifier(&edge.to),
                        }
                    }
                })
                .collect();
            Evidence {
                id: node.id.clone(),
                identifier: node.identifier.clone(),
                name: node.name.clone(),
                statement: node.statement.clone(),
                counter: !challenges.is_empty(),
                package: argument_package_of(document, &node.id),
                supports: view
                    .edges
                    .iter()
                    .filter(|edge| edge.kind == EdgeKind::SupportedBy && edge.to == node.id)
                    .map(|edge| Target::Node {
                        id: edge.from.clone(),
                        identifier: identifier(&edge.from),
                    })
                    .collect(),
                challenges,
                cites: referenced
                    .iter()
                    .map(|id| cited(document, id.as_str()))
                    .collect(),
                hrefs: element
                    .map(|element| {
                        element
                            .hrefs(ReferenceEnd::ReferencedArtifactElement)
                            .iter()
                            .map(|href| href.as_str().to_owned())
                            .collect()
                    })
                    .unwrap_or_default(),
                locations: referenced
                    .iter()
                    .filter_map(|id| document.get(id.as_str()))
                    .filter(|cited| cited.kind() == SacmKind::Resource)
                    .filter_map(|resource| {
                        let values = resource.location()?;
                        let text =
                            af_terms::text::in_language(document, values.values(), language)?;
                        Some(Location {
                            resource: resource.id().as_str().to_owned(),
                            text: text.to_owned(),
                            shared_with: cited_by(resource.id().as_str(), &node.id),
                        })
                    })
                    .collect(),
            }
        })
        .collect()
}

/// What the id `id` a reference cites is (V3).
fn cited(document: &Document, id: &str) -> Cited {
    let element = document.get(id);
    Cited {
        id: id.to_owned(),
        class: element.map(|element| element.kind().name()),
        name: element.and_then(name),
    }
}

/// An element's name; a term's value when it has none.
fn name(element: SacmElement<'_>) -> Option<String> {
    element
        .name()
        .and_then(|name| name.content())
        .filter(|name| !name.trim().is_empty())
        .or_else(|| element.value())
        .map(str::to_owned)
}
