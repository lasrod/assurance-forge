//! The CSE register (CS1 to CS4 of `docs/roadmap/milestone-3-cse.md`; V5 to
//! V8 of `docs/standards/sacm-gsn-mapping.md`): each pairing of a piece of
//! evidence with a claim it supports or challenges.
//!
//! A pairing is read from the view's lines, as the evidence is (V1, V2): a
//! `SupportedBy` line ending at a node drawn as a Solution, or a challenge
//! line starting at one. Its subject is the relationship the line is drawn
//! for, which other pairings may share (CS4); its assurance claim points
//! are that relationship's (E11), the carrier of an assessment once one is
//! written (CS8).
//!
//! An away solution (R25) is no evidence of its own: it says the evidence
//! it cites supports a claim of its module. So its lines pair that evidence,
//! where it is, with the claim, each pairing marked as away (MX20 of
//! `docs/roadmap/modular-extension.md`).

use std::collections::HashMap;

use af_gsn::view::{Edge, EdgeKind, Node, NodeKind, View, argument_package_of};
use sacm::model::Document;

use crate::evidence::{NodeRef, Target, line};

/// A node of a pairing, with what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    /// The SACM id.
    pub id: String,
    /// Its GSN identifier (T1).
    pub identifier: String,
    /// Its name and statement as the view draws them (T2, T3).
    pub name: Option<String>,
    pub statement: Option<String>,
    /// The `lang` of each, as the view gives it (#1190, WCAG 3.1.2):
    /// `None` for one in no language.
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
}

/// The line of the diagram a pairing is drawn as: the one ending at its
/// evidence, or, for counter evidence, starting at it. It names one edge of
/// the view, as the interface selects one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub relationship: String,
    pub from: String,
    pub to: String,
}

/// An assurance claim point on a pairing's relationship (E11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Acp {
    /// The SACM id of the confidence `Claim`.
    pub claim: String,
    /// Its label, as the diagram draws it.
    pub label: String,
}

/// A pairing of a piece of evidence with a claim it supports or challenges
/// (V5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pairing {
    /// The line it is drawn as (CS7), and the relationship that carries it,
    /// which the other pairings of that relationship share (CS4, V7).
    pub line: Line,
    /// The evidence: a node drawn as a Solution (V1).
    pub evidence: Side,
    /// What it supports or challenges: a node, a line, or a relationship the
    /// view draws no line for (V2).
    pub claim: Target,
    /// The claim's name and statement, when it is a node, and the `lang`
    /// of each (#1190).
    pub claim_name: Option<String>,
    pub claim_statement: Option<String>,
    pub claim_name_language: Option<String>,
    pub claim_statement_language: Option<String>,
    /// It challenges its claim (CS2).
    pub counter: bool,
    /// The Strategy it supports its claim through (CS3, V6).
    pub via: Option<NodeRef>,
    /// The assurance claim points of its relationship (V8), which the
    /// diagram draws on the relationship's first line.
    pub acps: Vec<Acp>,
    /// The SACM id of the argument package that holds the evidence.
    pub package: Option<String>,
    /// The away solution it is paired through (modular plan MX20): the
    /// line is the away solution's, in the module that cites the evidence;
    /// `None` for the evidence's own lines.
    pub away: Option<AwayLine>,
    /// Its relationship is defeated (GSN v3 Table 1:6-2; challenges plan
    /// DF4, DF10): a challenge of it succeeded, and the diagram crosses its
    /// first line. The evidence no longer supports, or challenges, its
    /// claim while the defeat stands.
    pub defeated: bool,
    /// Its claim is defeated (DF3, DF7, DF10): a node with GSN's cross, an
    /// away element of a defeated one, or a defeated line.
    pub claim_defeated: bool,
}

/// The away solution a pairing is made through (MX20): it says the evidence
/// it cites supports, or challenges, a claim of its own module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AwayLine {
    /// The SACM id of the away solution.
    pub id: String,
    /// The module its compartment names (MX5): the package that holds the
    /// evidence, or the interface it is cited through.
    pub module_name: String,
}

/// The pairings of `document`, as `view` (its view) draws them: for each
/// piece of evidence in document order, its support lines, then its
/// challenge lines, in the view's order; then, for each away solution that
/// cites it, in the view's order, that away solution's lines the same way,
/// each pairing the evidence with a claim of the away solution's module
/// (MX20).
pub fn pairings(document: &Document, view: &View) -> Vec<Pairing> {
    let nodes: HashMap<&str, &Node> = view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    // Each identifier as it is shown: `[Module]G1` where two modules' nodes
    // share it (MX22).
    let node_ref = |id: &str| NodeRef {
        id: id.to_owned(),
        identifier: nodes
            .get(id)
            .map_or_else(|| id.to_owned(), |node| node.shown_identifier()),
    };
    let mut first_line: HashMap<&str, &Edge> = HashMap::new();
    // Support lines by the node they end at; challenge lines by the node
    // they start at; and the support lines ending at each node by
    // relationship, which find an inference's target above its Strategy.
    let mut ending: HashMap<&str, Vec<&Edge>> = HashMap::new();
    let mut starting: HashMap<&str, Vec<&Edge>> = HashMap::new();
    let mut into: HashMap<(&str, &str), Vec<&str>> = HashMap::new();
    for edge in &view.edges {
        first_line.entry(edge.relationship.as_str()).or_insert(edge);
        match edge.kind {
            EdgeKind::SupportedBy => {
                ending.entry(edge.to.as_str()).or_default().push(edge);
                into.entry((edge.relationship.as_str(), edge.to.as_str()))
                    .or_default()
                    .push(edge.from.as_str());
            }
            EdgeKind::Challenge => starting.entry(edge.from.as_str()).or_default().push(edge),
            _ => {}
        }
    }
    let mut acps: HashMap<&str, Vec<Acp>> = HashMap::new();
    for acp in &view.acps {
        acps.entry(acp.relationship.as_str())
            .or_default()
            .push(Acp {
                claim: acp.claim.clone(),
                label: acp.label.clone(),
            });
    }
    let side = |node: &Node| Side {
        id: node.id.clone(),
        identifier: node.shown_identifier(),
        name: node.name.clone(),
        statement: node.statement.clone(),
        name_language: node.name_language.clone(),
        statement_language: node.statement_language.clone(),
    };
    let claim_node = |id: &str| (Target::Node(node_ref(id)), nodes.get(id).copied());
    // GSN's cross (DF10): on a node, or on a relationship, set on every
    // line the view draws for it.
    let defeated_relationship = |id: &str| first_line.get(id).is_some_and(|edge| edge.defeated);
    let claim_defeated = |claim: &Target| match claim {
        Target::Node(node) => nodes
            .get(node.id.as_str())
            .is_some_and(|node| node.defeated),
        Target::Line { relationship, .. } | Target::Relationship { relationship } => {
            defeated_relationship(relationship)
        }
    };

    // MX20: the away solutions citing each piece of evidence, in the view's
    // order.
    let mut citing: HashMap<&str, Vec<&Node>> = HashMap::new();
    for node in &view.nodes {
        if let Some(away) = node
            .away
            .as_ref()
            .filter(|_| node.kind == NodeKind::Solution)
        {
            citing.entry(away.cites.as_str()).or_default().push(node);
        }
    }

    let mut found = Vec::new();
    // V1: an away solution is no evidence here; the evidence it repeats is
    // paired through its lines, marked as away (modular plan MX20).
    for evidence in view
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Solution && node.away.is_none())
    {
        let package = argument_package_of(document, &evidence.id);
        // The evidence's own lines, then each away solution's.
        let carriers = std::iter::once((evidence, None)).chain(
            citing
                .get(evidence.id.as_str())
                .into_iter()
                .flatten()
                .map(|node| {
                    let away = node.away.as_ref().map(|away| AwayLine {
                        id: node.id.clone(),
                        module_name: away.module_name.clone(),
                    });
                    (*node, away)
                }),
        );
        for (carrier, away) in carriers {
            let mut pair = |edge: &Edge,
                            claim: (Target, Option<&Node>),
                            counter: bool,
                            via: Option<NodeRef>| {
                let (claim, said) = claim;
                let claim_defeated = claim_defeated(&claim);
                found.push(Pairing {
                    line: Line {
                        relationship: edge.relationship.clone(),
                        from: edge.from.clone(),
                        to: edge.to.clone(),
                    },
                    evidence: side(evidence),
                    claim,
                    claim_name: said.and_then(|node| node.name.clone()),
                    claim_statement: said.and_then(|node| node.statement.clone()),
                    claim_name_language: said.and_then(|node| node.name_language.clone()),
                    claim_statement_language: said.and_then(|node| node.statement_language.clone()),
                    counter,
                    via,
                    acps: acps
                        .get(edge.relationship.as_str())
                        .cloned()
                        .unwrap_or_default(),
                    package: package.clone(),
                    away: away.clone(),
                    defeated: edge.defeated,
                    claim_defeated,
                });
            };
            for edge in ending.get(carrier.id.as_str()).into_iter().flatten() {
                let above = nodes.get(edge.from.as_str());
                let targets = into.get(&(edge.relationship.as_str(), edge.from.as_str()));
                match (above.map(|node| node.kind), targets) {
                    // Through a Strategy: the inference's targets are its claims (CS3).
                    (Some(NodeKind::Strategy), Some(targets)) => {
                        for target in targets {
                            pair(edge, claim_node(target), false, Some(node_ref(&edge.from)));
                        }
                    }
                    _ => pair(edge, claim_node(&edge.from), false, None),
                }
            }
            for edge in starting.get(carrier.id.as_str()).into_iter().flatten() {
                let claim = if edge.to_relationship {
                    (line(&edge.to, &first_line, &node_ref, 0), None)
                } else {
                    claim_node(&edge.to)
                };
                pair(edge, claim, true, None);
            }
        }
    }
    found
}
