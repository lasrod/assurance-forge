//! The evidence register (EV1 to EV6, EV8 of
//! `docs/roadmap/milestone-3-evidence.md`; V1 to V4 of
//! `docs/standards/sacm-gsn-mapping.md`).
//!
//! A row is a node the view draws as a Solution (V1): the view has decided
//! what is evidence (R1, R9), so nothing is derived again here. What it
//! supports and challenges are the view's edges (V2); what it cites is its
//! `referencedArtifactElement` (V3); its locations are those of the
//! `Resource`s it cites directly (V4).

use std::collections::{HashMap, HashSet};

use af_gsn::view::{Edge, EdgeKind, NodeKind, View, argument_package_of, module_identifier};
use sacm::model::{Document, ElementKind as SacmKind, MultiLangString, ReferenceEnd, SacmElement};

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
    /// The `lang` of each, as the view gives it; `None` for none (LG8).
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
    /// It is counter evidence (EV2): it challenges something, or is the
    /// source of a relationship with `isCounter` set, drawn or not.
    pub counter: bool,
    /// The SACM id of the argument package that holds it.
    pub package: Option<String>,
    /// The nodes it supports, by the view's `SupportedBy` lines (V2).
    pub supports: Vec<Target>,
    /// What it challenges, a node or a line (V2, E5).
    pub challenges: Vec<Target>,
    /// What it supports, and what it challenges, through the lines of an
    /// away solution that cites it, in the view's order (V2, V32; modular
    /// plan MX20): what the CSE register pairs it with there.
    pub away_supports: Vec<ThroughAway>,
    pub away_challenges: Vec<ThroughAway>,
    /// What its `referencedArtifactElement` cites, by id, as written (V3).
    pub cites: Vec<Cited>,
    /// What it cites in another document, as written (V3): not resolved.
    pub hrefs: Vec<String>,
    /// The location of each `Resource` it cites directly, each `Resource`
    /// once, in the order first cited (V4).
    pub locations: Vec<Location>,
    /// Each `Artifact` it cites directly, once, in the order first cited,
    /// with its name, version and date as written (§8.6, §12.7, W53).
    pub artifacts: Vec<ArtifactDates>,
}

/// What a piece of evidence supports or challenges through an away
/// solution's line (V32; MX20).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThroughAway {
    pub target: Target,
    /// The SACM id of the away solution.
    pub away: String,
    /// The module identifier (MX5) of the argument package that holds the
    /// away solution, where the line is.
    pub module: String,
}

/// An `Artifact` a piece of evidence cites, with its name (§8.6), version
/// and date (§12.7), as written: SACM gives a date no form (D-DATE).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactDates {
    /// The SACM id of the `Artifact`.
    pub artifact: String,
    /// Its name as T2 reads it, as [`Cited::name`]; `None` when it has none
    /// or an empty one (W12).
    pub name: Option<String>,
    /// The `lang` of its name, as [`Cited::name_language`].
    pub name_language: Option<String>,
    pub version: Option<String>,
    pub date: Option<String>,
    /// The person or team responsible for it, and its approval status, as
    /// written (V38); `None` for none or one of spaces alone.
    pub owner: Option<String>,
    pub status: Option<String>,
    /// What the report examined, each at a version (V37).
    pub covers: Vec<crate::covers::Covered>,
}

/// The key of the `TaggedValue` of an `Artifact` that holds the person or
/// team responsible for it, as the C++ application wrote it (V38, #1416).
pub const OWNER_KEY: &str = "assuranceForge.evidence.owner";
/// The key of the one that holds its approval status (V38, #1416).
pub const STATUS_KEY: &str = "assuranceForge.evidence.status";

/// V38: the text of the first `TaggedValue` `key` of `element`, as written:
/// its first value with one, a term's value for an `ExpressionLangString`
/// (L8); `None` for none, or for spaces alone.
pub fn tag_text(document: &Document, element: SacmElement<'_>, key: &str) -> Option<String> {
    let content = element.tagged_value(key)?.content()?;
    let at = first_text(document, content)?;
    af_terms::text::value_text(document, &content.values()[at]).map(str::to_owned)
}

/// Where in `content` the first value with a text is.
pub(crate) fn first_text(document: &Document, content: &MultiLangString) -> Option<usize> {
    content.values().iter().position(|value| {
        af_terms::text::value_text(document, value).is_some_and(|text| !text.trim().is_empty())
    })
}

/// Every `TaggedValue` of `element` with the key `key`, matched as
/// `SacmElement::tagged_value` matches the first.
pub(crate) fn keyed<'d>(
    element: SacmElement<'d>,
    key: &'static str,
) -> impl Iterator<Item = SacmElement<'d>> {
    element.tagged_values().filter(move |tag| {
        tag.key().is_some_and(|held| {
            held.values()
                .iter()
                .any(|value| value.content() == Some(key))
        })
    })
}

/// A node of the view: its SACM id and GSN identifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeRef {
    pub id: String,
    pub identifier: String,
}

/// What a piece of evidence supports or challenges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A node.
    Node(NodeRef),
    /// A line: the relationship's SACM id, and its first line, from a node to
    /// what its arrow points at, which is a node or, for a challenge of a
    /// line, that line.
    Line {
        relationship: String,
        from: NodeRef,
        to: Box<Target>,
    },
    /// A relationship whose line the view does not draw, or a chain of
    /// challenges that comes back on itself: named by its SACM id alone.
    Relationship { relationship: String },
}

/// An element a piece of evidence cites (V3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cited {
    /// The SACM id, as the reference names it.
    pub id: String,
    /// The SACM class of the element, as SACM 2.3 spells it (`Artifact`,
    /// `Resource`, `Term`…); `None` for an id of no element of the document.
    pub class: Option<&'static str>,
    /// Its name as T2 reads it (a term's value for an
    /// `ExpressionLangString`, L8), or a term's value when it has none;
    /// `None` when it has neither.
    pub name: Option<String>,
    /// The `lang` of its name; `None` when it has none (LG8), or its name
    /// is a term's value, which is in no language.
    pub name_language: Option<String>,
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

/// An `Artifact` or a `Resource` of the file a piece of evidence may cite
/// (W101, #1380), with what tells it apart and who cites it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Citable {
    /// The SACM id of the element.
    pub id: String,
    /// `Artifact` or `Resource`, as SACM 2.3 spells it.
    pub class: &'static str,
    /// Its name as T2 reads it, as [`Cited::name`]; `None` for none or an
    /// empty one (W12).
    pub name: Option<String>,
    /// The `lang` of its name, as [`Cited::name_language`].
    pub name_language: Option<String>,
    /// A `Resource`'s location, read as T3 reads a text, in the language
    /// asked (V4); `None` for an `Artifact`, and for none.
    pub location: Option<String>,
    /// An `Artifact`'s version and date, as written (§12.7).
    pub version: Option<String>,
    pub date: Option<String>,
    /// The pieces of evidence that cite it directly, in the view's order
    /// (EV8): Solutions the view draws, away ones left out (V1).
    pub cited_by: Vec<NodeRef>,
}

/// W101: every `Artifact` and `Resource` of `document` a piece of evidence
/// may cite ([`crate::edit::citable`]), those nothing cites included, in
/// document order, each with the evidence `view` draws that cites it;
/// locations in `language` (T3). An input a report covers (V37) is what a
/// report is about, not evidence: one that says nothing else is left out
/// unless evidence cites it.
pub fn citable(document: &Document, view: &View, language: &str) -> Vec<Citable> {
    let mut cited_by: HashMap<&str, Vec<NodeRef>> = HashMap::new();
    for node in view
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Solution && node.away.is_none())
    {
        let Some(reference) = document.get(&node.id) else {
            continue;
        };
        let mut seen = HashSet::new();
        for id in reference.references(ReferenceEnd::ReferencedArtifactElement) {
            if seen.insert(id.as_str()) {
                cited_by.entry(id.as_str()).or_default().push(NodeRef {
                    id: node.id.clone(),
                    identifier: node.shown_identifier(),
                });
            }
        }
    }
    document
        .elements()
        .filter(|element| crate::edit::citable(document, element.id().as_str()))
        .filter_map(|element| {
            let id = element.id().as_str();
            let citers = cited_by.remove(id);
            if citers.is_none() && crate::covers::only_an_input(document, element) {
                return None;
            }
            Some(Citable {
                id: id.to_owned(),
                class: element.kind().name(),
                name: name(document, element),
                name_language: name_language(document, element),
                location: element.location().and_then(|values| {
                    af_terms::text::in_language(document, values.values(), language)
                        .filter(|text| !text.trim().is_empty())
                        .map(str::to_owned)
                }),
                version: element.version().map(str::to_owned),
                date: element.date().map(str::to_owned),
                cited_by: citers.unwrap_or_default(),
            })
        })
        .collect()
}

/// How deep a chain of challenged lines is followed before it is named by
/// its relationship alone: a chain of challenges may come back on itself.
const DEPTH: usize = 16;

/// The evidence of `document`, as `view` (its view) draws it, in document
/// order; locations in `language` (T3).
pub fn evidence(document: &Document, view: &View, language: &str) -> Vec<Evidence> {
    // Each identifier as it is shown: `[Module]G1` where two modules' nodes
    // share it (MX22).
    let identifiers: HashMap<&str, String> = view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.shown_identifier()))
        .collect();
    let node_ref = |id: &str| NodeRef {
        id: id.to_owned(),
        identifier: identifiers
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.to_owned()),
    };
    // A relationship's first line, and the lines ending at, or starting from,
    // each node.
    let mut first_line: HashMap<&str, &Edge> = HashMap::new();
    let mut supporting: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut challenging: HashMap<&str, Vec<&Edge>> = HashMap::new();
    for edge in &view.edges {
        first_line.entry(edge.relationship.as_str()).or_insert(edge);
        match edge.kind {
            EdgeKind::SupportedBy => supporting
                .entry(edge.to.as_str())
                .or_default()
                .push(&edge.from),
            EdgeKind::Challenge => challenging
                .entry(edge.from.as_str())
                .or_default()
                .push(edge),
            _ => {}
        }
    }
    let line = |relationship: &str| line(relationship, &first_line, &node_ref, 0);
    let challenged = |id: &str| -> Vec<Target> {
        challenging
            .get(id)
            .into_iter()
            .flatten()
            .map(|edge| {
                if edge.to_relationship {
                    line(&edge.to)
                } else {
                    Target::Node(node_ref(&edge.to))
                }
            })
            .collect()
    };
    // V32: the away solutions citing each piece of evidence, in the view's
    // order, with the module each is in.
    let mut citing: HashMap<&str, Vec<(&str, String)>> = HashMap::new();
    for node in view
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Solution)
    {
        if let Some(away) = &node.away {
            let module = argument_package_of(document, &node.id)
                .and_then(|package| module_identifier(document, &package))
                .unwrap_or_default();
            citing
                .entry(away.cites.as_str())
                .or_default()
                .push((node.id.as_str(), module));
        }
    }

    // V1: a citation is no evidence, an away solution (R25) included: the
    // evidence it repeats is listed where it is (modular plan MX20, M5).
    let solutions: Vec<_> = view
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Solution && node.away.is_none())
        .collect();
    // The Resources each piece of evidence cites, each once, in order, and
    // the evidence citing each Resource, for EV8.
    let resources: HashMap<&str, Vec<SacmElement<'_>>> = solutions
        .iter()
        .map(|node| {
            let mut seen = HashSet::new();
            let cited = document
                .get(&node.id)
                .map(|element| element.references(ReferenceEnd::ReferencedArtifactElement))
                .unwrap_or_default()
                .iter()
                .filter(|id| seen.insert(id.as_str()))
                .filter_map(|id| document.get(id.as_str()))
                .filter(|cited| cited.kind() == SacmKind::Resource)
                .collect();
            (node.id.as_str(), cited)
        })
        .collect();
    let mut cited_by: HashMap<&str, Vec<&str>> = HashMap::new();
    for node in &solutions {
        for resource in &resources[node.id.as_str()] {
            cited_by
                .entry(resource.id().as_str())
                .or_default()
                .push(&node.id);
        }
    }

    solutions
        .iter()
        .map(|node| {
            let element = document.get(&node.id);
            let challenges = challenged(&node.id);
            let mut away_supports = Vec::new();
            let mut away_challenges = Vec::new();
            for (away, module) in citing.get(node.id.as_str()).into_iter().flatten() {
                let through = |target: Target| ThroughAway {
                    target,
                    away: (*away).to_owned(),
                    module: module.clone(),
                };
                away_supports.extend(
                    supporting
                        .get(away)
                        .into_iter()
                        .flatten()
                        .map(|from| through(Target::Node(node_ref(from)))),
                );
                away_challenges.extend(challenged(away).into_iter().map(through));
            }
            let counter_in_file = document.referrers(&node.id).iter().any(|referrer| {
                referrer.end() == ReferenceEnd::Source && referrer.holder().is_counter()
            });
            Evidence {
                id: node.id.clone(),
                identifier: node.shown_identifier(),
                name: node.name.clone(),
                statement: node.statement.clone(),
                name_language: node.name_language.clone(),
                statement_language: node.statement_language.clone(),
                counter: !challenges.is_empty() || !away_challenges.is_empty() || counter_in_file,
                package: argument_package_of(document, &node.id),
                supports: supporting
                    .get(node.id.as_str())
                    .into_iter()
                    .flatten()
                    .map(|from| Target::Node(node_ref(from)))
                    .collect(),
                challenges,
                away_supports,
                away_challenges,
                cites: element
                    .map(|element| element.references(ReferenceEnd::ReferencedArtifactElement))
                    .unwrap_or_default()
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
                locations: resources[node.id.as_str()]
                    .iter()
                    .filter_map(|resource| {
                        let values = resource.location()?;
                        let text =
                            af_terms::text::in_language(document, values.values(), language)?;
                        let id = resource.id().as_str();
                        Some(Location {
                            resource: id.to_owned(),
                            text: text.to_owned(),
                            shared_with: cited_by[id]
                                .iter()
                                .filter(|other| **other != node.id)
                                .map(|other| {
                                    identifiers
                                        .get(other)
                                        .cloned()
                                        .unwrap_or_else(|| (*other).to_owned())
                                })
                                .collect(),
                        })
                    })
                    .collect(),
                artifacts: artifacts(document, element),
            }
        })
        .collect()
}

/// Each `Artifact` the `ArtifactReference` `id` cites directly, once, in the
/// order first cited, as [`Evidence::artifacts`] has them: for a node no row
/// is of, such as one drawn neutral.
pub fn artifacts_of(document: &Document, id: &str) -> Vec<ArtifactDates> {
    artifacts(document, document.get(id))
}

/// Each `Artifact` `reference` cites directly, once, in the order first
/// cited, with its name, version and date (W53).
fn artifacts(document: &Document, reference: Option<SacmElement<'_>>) -> Vec<ArtifactDates> {
    let mut seen = HashSet::new();
    reference
        .map(|reference| reference.references(ReferenceEnd::ReferencedArtifactElement))
        .unwrap_or_default()
        .iter()
        .filter(|id| seen.insert(id.as_str()))
        .filter_map(|id| document.get(id.as_str()))
        .filter(|cited| cited.kind() == SacmKind::Artifact)
        .map(|artifact| ArtifactDates {
            artifact: artifact.id().as_str().to_owned(),
            name: name(document, artifact),
            name_language: name_language(document, artifact),
            version: artifact.version().map(str::to_owned),
            date: artifact.date().map(str::to_owned),
            owner: tag_text(document, artifact, OWNER_KEY),
            status: tag_text(document, artifact, STATUS_KEY),
            covers: crate::covers::covers(document, artifact.id().as_str()),
        })
        .collect()
}

/// The relationship `relationship` as its first line: from a node to what
/// its arrow points at, followed through challenged lines.
pub(crate) fn line(
    relationship: &str,
    first_line: &HashMap<&str, &Edge>,
    node_ref: &impl Fn(&str) -> NodeRef,
    depth: usize,
) -> Target {
    let Some(edge) = first_line.get(relationship).filter(|_| depth < DEPTH) else {
        return Target::Relationship {
            relationship: relationship.to_owned(),
        };
    };
    let to = if edge.to_relationship {
        line(&edge.to, first_line, node_ref, depth + 1)
    } else {
        Target::Node(node_ref(&edge.to))
    };
    Target::Line {
        relationship: relationship.to_owned(),
        from: node_ref(&edge.from),
        to: Box::new(to),
    }
}

/// What the id `id` a reference cites is (V3).
fn cited(document: &Document, id: &str) -> Cited {
    let element = document.get(id);
    Cited {
        id: id.to_owned(),
        class: element.map(|element| element.kind().name()),
        name: element.and_then(|element| name(document, element)),
        name_language: element.and_then(|element| name_language(document, element)),
    }
}

/// The `lang` of the name [`name`] reads (#1190): the name's own when it
/// has content, `None` where it has none, which is read as English (#1307);
/// `""` for a term's text, read through an `ExpressionLangString` (L8) or a
/// term's value where the element has no name, which is in no language
/// (SACM 2.3 §10.9: a `String`).
pub(crate) fn name_language(document: &Document, element: SacmElement<'_>) -> Option<String> {
    let reads = |text: &str| !text.trim().is_empty();
    if let Some(name) = element.name()
        && af_terms::text::value_text(document, name).is_some_and(reads)
    {
        return af_terms::text::marked_language(name).map(str::to_owned);
    }
    element
        .value()
        .filter(|text| reads(text))
        .map(|_| af_terms::text::NO_LANGUAGE.to_owned())
}

/// An element's name as T2 reads it, a term's for an `ExpressionLangString`
/// (L8); else a term's value; `None` when neither reads as anything.
pub(crate) fn name(document: &Document, element: SacmElement<'_>) -> Option<String> {
    let blank = |text: &&str| text.trim().is_empty();
    element
        .name()
        .and_then(|name| af_terms::text::value_text(document, name))
        .filter(|text| !blank(text))
        .or_else(|| element.value().filter(|text| !blank(text)))
        .map(str::to_owned)
}
