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

use std::collections::{HashMap, HashSet, VecDeque};

use af_gsn::view::{Edge, EdgeKind, Node, NodeKind, View, argument_package_of, module_identifier};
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

/// A claim of the register (CA-2 of `docs/roadmap/cse-assessment.md`; V9 of
/// the mapping record): a node a pairing names, with its evidence and the
/// argument the case gives for it (CA-3). In a well-formed case it is drawn
/// as a Goal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    /// The node, with what it says; for a row of a relationship
    /// (`of_relationship`), the relationship's SACM id as its id and its
    /// identifier, saying nothing.
    pub node: Side,
    /// The row is of a relationship, not a node: one counter evidence
    /// challenges that the view draws no line for, or that a chain of
    /// challenges coming back on itself leads to. No node of the diagram is
    /// its claim, and its pieces are kept rather than left out.
    pub of_relationship: bool,
    /// It is defeated (DF10): drawn with GSN's cross.
    pub defeated: bool,
    /// The module that draws it, nearest first (`Node::module`): the SACM id
    /// of an argument package or a contract module, which choosing the row
    /// shows (CA-4); `None` for a node in no module.
    pub module: Option<String>,
    /// That module's identifier (MX5), as its compartment names it.
    pub module_name: Option<String>,
    /// Its evidence: the live pieces, then those whose relationship is
    /// defeated; in each, the pieces that support it, then those that
    /// challenge it or one of its supports, each in the pairings' order.
    pub evidence: Vec<Piece>,
    /// The Justifications in its context, then in the context of each
    /// Strategy its evidence comes through, in that order (CA-3).
    pub justifications: Vec<Justification>,
    /// The assurance claim points on its evidence's relationships (CA-3,
    /// E11), each once, in the order of the evidence.
    pub acps: Vec<ClaimAcp>,
}

/// A piece of evidence of a claim: one of its pairings (V5), so a piece
/// cited twice, as through two away solutions, is two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// The line it is drawn as, which choosing it selects.
    pub line: Line,
    pub evidence: Side,
    /// It challenges the claim, or one of its supports (CS2).
    pub counter: bool,
    /// What it challenges, when that is a support of the claim rather than
    /// the claim itself: a line or a relationship (CE2 of the CSE sample).
    pub against: Option<Against>,
    /// The Strategy it supports the claim through (CS3).
    pub via: Option<NodeRef>,
    /// The Strategies above `via` it passes through to the claim, the
    /// uppermost first: empty but under a Strategy drawn beneath another,
    /// which the view does not draw (see [`climb`]).
    pub through: Vec<NodeRef>,
    /// The away solution it is cited through (MX20).
    pub away: Option<AwayLine>,
    /// The SACM id of the argument package that holds the evidence.
    pub package: Option<String>,
    /// Its relationship is defeated (DF10).
    pub defeated: bool,
    /// The locations of the `Resource`s the evidence cites (V4), as the
    /// evidence register reads them.
    pub locations: Vec<String>,
}

/// A support of a claim that counter evidence challenges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Against {
    /// The SACM id of the relationship challenged.
    pub relationship: String,
    /// What it is by: the nodes its lines lead to, the Strategy left out,
    /// or, for a challenge, the counter evidence it starts at. Empty for a
    /// relationship the view draws no line for.
    pub by: Vec<NodeRef>,
    /// The support is defeated (DF4, DF10): a challenge of it succeeded,
    /// and the diagram crosses its first line.
    pub defeated: bool,
    /// What is challenged is a context line (an `AssertedContext`, E2): a
    /// challenge of a context the claim is set in, not of a support.
    pub context: bool,
    /// What is challenged is itself a challenge (a relationship with
    /// `isCounter` set, E5): the piece counters it, and so stands for the
    /// claim the challenge is against rather than against it (GSN v3
    /// §1:6.3.13, §1:6.3.14, §2:11.3.2).
    pub challenge: bool,
}

/// A Justification in the context of a claim or of its Strategy (CA-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Justification {
    pub node: Side,
    /// The node whose context it is in: the claim, or a Strategy.
    pub on: NodeRef,
}

/// An assurance claim point on a relationship of a claim's evidence (CA-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimAcp {
    /// The SACM id of the confidence `Claim`.
    pub claim: String,
    /// Its label, as the diagram draws it.
    pub label: String,
    /// The package of its confidence argument, when it is another than the
    /// relationship's: what the ACP opens.
    pub package: Option<String>,
    /// The SACM id of the relationship it is on.
    pub relationship: String,
    /// The claim's pieces of evidence on that relationship, each once.
    pub on: Vec<NodeRef>,
    /// What its confidence `Claim` says: a node's, or an ACP description's
    /// (R17), and the `lang` of each.
    pub name: Option<String>,
    pub statement: Option<String>,
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
}

/// The claims of `document`, as `view` (its view) draws them (CA-2, CA-3):
/// each node a pairing names, in the view's order, with its pieces of
/// evidence and its argument; locations read in `language` (T3).
///
/// Counter evidence of a node is a piece of that node's row. Counter
/// evidence of a line or a relationship is a piece of the row of each claim
/// that relationship supports: the node its lines leave, or, from a
/// Strategy, the claim of the relationship's own line into the Strategy,
/// else the claims above the Strategy, through chained Strategies, or the
/// topmost Strategy where none is drawn above; a challenge of a challenge,
/// of the claim the challenge's own target supports; a challenge of a
/// context line, of the node set in that context. Counter evidence of a
/// relationship the view draws no line for is a piece of a row of that
/// relationship (`of_relationship`), as is counter evidence in a chain of
/// challenges that comes back on itself. So every pairing is a piece of a
/// row, and one that several claims rest on is a piece of each of their
/// rows.
pub fn claims(document: &Document, view: &View, language: &str) -> Vec<Claim> {
    let nodes: HashMap<&str, &Node> = view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let node_ref = |id: &str| NodeRef {
        id: id.to_owned(),
        identifier: nodes
            .get(id)
            .map_or_else(|| id.to_owned(), |node| node.shown_identifier()),
    };
    let order: HashMap<&str, usize> = view
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.as_str(), index))
        .collect();
    let mut lines_of: HashMap<&str, Vec<&Edge>> = HashMap::new();
    let mut above: HashMap<&str, Vec<&str>> = HashMap::new();
    // The support relationships whose lines end at each node.
    let mut inferences_into: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut context: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in &view.edges {
        lines_of
            .entry(edge.relationship.as_str())
            .or_default()
            .push(edge);
        match edge.kind {
            EdgeKind::SupportedBy => {
                above
                    .entry(edge.to.as_str())
                    .or_default()
                    .push(edge.from.as_str());
                inferences_into
                    .entry(edge.to.as_str())
                    .or_default()
                    .push(edge.relationship.as_str());
            }
            EdgeKind::InContextOf => context
                .entry(edge.from.as_str())
                .or_default()
                .push(edge.to.as_str()),
            _ => {}
        }
    }
    let is_strategy = |id: &str| {
        nodes
            .get(id)
            .is_some_and(|node| node.kind == NodeKind::Strategy)
    };
    let locations: HashMap<String, Vec<String>> =
        crate::evidence::evidence(document, view, language)
            .into_iter()
            .map(|evidence| {
                let texts = evidence
                    .locations
                    .into_iter()
                    .map(|location| location.text)
                    .collect();
                (evidence.id, texts)
            })
            .collect();

    let mut rows: Vec<(String, Vec<Piece>)> = Vec::new();
    let mut row_of: HashMap<String, usize> = HashMap::new();
    let mut add = |claim: &str, piece: Piece| {
        let at = *row_of.entry(claim.to_owned()).or_insert_with(|| {
            rows.push((claim.to_owned(), Vec::new()));
            rows.len() - 1
        });
        // Two pairings of one line whose claims climb to one row are one piece of it.
        let known = rows[at].1.iter().any(|each| {
            each.line == piece.line
                && each.evidence.id == piece.evidence.id
                && each.away == piece.away
                && each.counter == piece.counter
        });
        if !known {
            rows[at].1.push(piece);
        }
    };
    let mut known = HashMap::new();
    for pairing in pairings(document, view) {
        let (claims, against) = match &pairing.claim {
            // A support is in the row its challenge would be in: through a
            // Strategy drawn under another, the claims above both.
            Target::Node(node) if !pairing.counter => {
                (support_rows(&node.id, &above, &is_strategy), None)
            }
            Target::Node(node) => (vec![node.id.clone()], None),
            Target::Line { relationship, .. } | Target::Relationship { relationship } => {
                let claims = supported(relationship, &lines_of, &above, &is_strategy, &mut known);
                let element = document.get(relationship.as_str());
                let challenge = element.is_some_and(|element| element.is_counter());
                let context = element.is_some_and(|element| {
                    element.kind() == sacm::model::ElementKind::AssertedContext
                });
                let by = support_by(relationship, &lines_of, &is_strategy)
                    .into_iter()
                    .map(|id| node_ref(&id))
                    .collect();
                (
                    claims,
                    Some(Against {
                        relationship: relationship.clone(),
                        by,
                        defeated: pairing.claim_defeated,
                        context,
                        challenge,
                    }),
                )
            }
        };
        // A support whose claim is a Strategy, under another: the
        // Strategies it passes through, the uppermost first.
        let through = match &pairing.claim {
            Target::Node(node) if !pairing.counter && is_strategy(&node.id) => {
                let mut passed = climb(&node.id, &above, &is_strategy).1;
                passed.reverse();
                passed.iter().map(|id| node_ref(id)).collect()
            }
            _ => Vec::new(),
        };
        let piece = Piece {
            line: pairing.line,
            locations: locations
                .get(&pairing.evidence.id)
                .cloned()
                .unwrap_or_default(),
            evidence: pairing.evidence,
            counter: pairing.counter,
            against,
            via: pairing.via,
            through,
            away: pairing.away,
            package: pairing.package,
            defeated: pairing.defeated,
        };
        for claim in claims {
            add(&claim, piece.clone());
        }
    }
    // In the view's order; a row of a relationship last.
    rows.sort_by_key(|(id, _)| order.get(id.as_str()).copied().unwrap_or(usize::MAX));

    let mut acps: HashMap<&str, Vec<&af_gsn::view::Acp>> = HashMap::new();
    for acp in &view.acps {
        acps.entry(acp.relationship.as_str()).or_default().push(acp);
    }
    let said = |id: &str| {
        nodes
            .get(id)
            .copied()
            .or_else(|| view.descriptions.iter().find(|node| node.id == id))
    };
    let mut module_names: HashMap<String, Option<String>> = HashMap::new();
    rows.into_iter()
        .map(|(id, mut evidence)| {
            let node = nodes.get(id.as_str()).copied();
            // Live pieces first, then those whose relationship is defeated,
            // which support or challenge nothing while the defeat stands
            // (DF4, DF10); in each, those that support first, each in the
            // pairings' order.
            evidence.sort_by_key(|piece| (piece.defeated, piece.counter));
            let mut justifications = Vec::new();
            let mut seen = std::collections::HashSet::new();
            // The claim, then each piece's Strategies, the uppermost first.
            let on = std::iter::once(id.clone()).chain(evidence.iter().flat_map(|piece| {
                piece
                    .through
                    .iter()
                    .chain(&piece.via)
                    .map(|strategy| strategy.id.clone())
                    .collect::<Vec<_>>()
            }));
            for on in on {
                for justification in context.get(on.as_str()).into_iter().flatten() {
                    let Some(drawn) = nodes.get(justification) else {
                        continue;
                    };
                    if drawn.kind == NodeKind::Justification
                        && seen.insert((justification.to_string(), on.clone()))
                    {
                        justifications.push(Justification {
                            node: side_of(drawn),
                            on: node_ref(&on),
                        });
                    }
                }
            }
            let mut claim_acps: Vec<ClaimAcp> = Vec::new();
            for piece in &evidence {
                // Its line's relationship, and the inferences into each
                // Strategy above its own that it passes through.
                let mut carried = vec![piece.line.relationship.as_str()];
                for strategy in &piece.through {
                    for relationship in inferences_into
                        .get(strategy.id.as_str())
                        .into_iter()
                        .flatten()
                    {
                        if !carried.contains(relationship) {
                            carried.push(relationship);
                        }
                    }
                }
                for acp in carried
                    .iter()
                    .flat_map(|relationship| acps.get(relationship).into_iter().flatten())
                {
                    let evidence_ref = NodeRef {
                        id: piece.evidence.id.clone(),
                        identifier: piece.evidence.identifier.clone(),
                    };
                    if let Some(known) = claim_acps.iter_mut().find(|known| {
                        known.claim == acp.claim && known.relationship == acp.relationship
                    }) {
                        if !known.on.contains(&evidence_ref) {
                            known.on.push(evidence_ref);
                        }
                        continue;
                    }
                    let text = said(&acp.claim);
                    claim_acps.push(ClaimAcp {
                        claim: acp.claim.clone(),
                        label: acp.label.clone(),
                        package: acp.package.clone(),
                        relationship: acp.relationship.clone(),
                        on: vec![evidence_ref],
                        name: text.and_then(|node| node.name.clone()),
                        statement: text.and_then(|node| node.statement.clone()),
                        name_language: text.and_then(|node| node.name_language.clone()),
                        statement_language: text.and_then(|node| node.statement_language.clone()),
                    });
                }
            }
            let Some(node) = node else {
                return Claim {
                    node: Side {
                        id: id.clone(),
                        identifier: id,
                        name: None,
                        statement: None,
                        name_language: None,
                        statement_language: None,
                    },
                    of_relationship: true,
                    defeated: false,
                    module: None,
                    module_name: None,
                    evidence,
                    justifications,
                    acps: claim_acps,
                };
            };
            let module_name = node.module.as_ref().and_then(|module| {
                module_names
                    .entry(module.clone())
                    .or_insert_with(|| module_identifier(document, module))
                    .clone()
            });
            Claim {
                node: side_of(node),
                of_relationship: false,
                defeated: node.defeated,
                module: node.module.clone(),
                module_name,
                evidence,
                justifications,
                acps: claim_acps,
            }
        })
        .collect()
}

/// A node, with what it says.
fn side_of(node: &Node) -> Side {
    Side {
        id: node.id.clone(),
        identifier: node.shown_identifier(),
        name: node.name.clone(),
        statement: node.statement.clone(),
        name_language: node.name_language.clone(),
        statement_language: node.statement_language.clone(),
    }
}

/// The rows the relationship `relationship` supports, in the view's order
/// of its lines: the node each of its lines leaves, or, for a line from a
/// Strategy, the claims above the Strategy ([`above_strategy`]); for a
/// challenge, the rows of what it challenges, however long the chain. A
/// relationship the view draws no line for is its own row, as is one whose
/// chain of challenges only comes back on itself: the counter evidence is
/// never left out.
///
/// `known` has the rows of each relationship met before in the same view,
/// none for one whose chain comes back on itself. So each is gone through
/// once, and a chain of thousands in a file made to hold up the register
/// does not (#1681, #1772).
fn supported(
    relationship: &str,
    lines_of: &HashMap<&str, Vec<&Edge>>,
    above: &HashMap<&str, Vec<&str>>,
    is_strategy: &impl Fn(&str) -> bool,
    known: &mut HashMap<String, Vec<String>>,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut push = |id: &str| {
        if !found.iter().any(|known| known == id) {
            found.push(id.to_owned());
        }
    };
    // The chain gone through: a relationship has one target, so one is next.
    let mut chain: Vec<&str> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut next = Some(relationship);
    while let Some(relationship) = next.take() {
        if let Some(rows) = known.get(relationship) {
            rows.iter().for_each(|row| push(row));
            break;
        }
        if !seen.insert(relationship) {
            break;
        }
        chain.push(relationship);
        let Some(lines) = lines_of.get(relationship).filter(|lines| !lines.is_empty()) else {
            push(relationship);
            break;
        };
        for edge in lines {
            match edge.kind {
                EdgeKind::Challenge if edge.to_relationship => next = Some(&edge.to),
                EdgeKind::Challenge => push(&edge.to),
                // A line from a Strategy: the inference's own line into the
                // Strategy names its claim, so a Strategy under two Goals, of
                // two inferences, gives each its own; with none, as under
                // another Strategy, the claims above it.
                _ if is_strategy(&edge.from) => {
                    let into_it = lines
                        .iter()
                        .any(|line| line.kind != EdgeKind::Challenge && line.to == edge.from);
                    if !into_it {
                        for claim in above_strategy(&edge.from, above, is_strategy) {
                            push(&claim);
                        }
                    }
                }
                _ => {
                    for claim in support_rows(&edge.from, above, is_strategy) {
                        push(&claim);
                    }
                }
            }
        }
    }
    for each in chain {
        known.insert(each.to_owned(), found.clone());
    }
    if found.is_empty() {
        found.push(relationship.to_owned());
    }
    found
}

/// The rows a support of the node `claim` is in: the node, or, for a
/// Strategy (one drawn under another Strategy), the claims above it, by the
/// rule [`supported`] places a challenge of the support by, so that a
/// support and its challenge are in one row.
fn support_rows(
    claim: &str,
    above: &HashMap<&str, Vec<&str>>,
    is_strategy: &impl Fn(&str) -> bool,
) -> Vec<String> {
    if is_strategy(claim) {
        above_strategy(claim, above, is_strategy)
    } else {
        vec![claim.to_owned()]
    }
}

/// The claims above the Strategy `strategy`, in the view's order: the
/// nodes its lines leave, climbing through each Strategy among them (a
/// chain of Strategies); a Strategy with nothing drawn above it, itself.
fn above_strategy(
    strategy: &str,
    above: &HashMap<&str, Vec<&str>>,
    is_strategy: &impl Fn(&str) -> bool,
) -> Vec<String> {
    climb(strategy, above, is_strategy).0
}

/// The claims above the Strategy `strategy` ([`above_strategy`]), and the
/// Strategies passed through on the way, `strategy` first, lowest first.
///
/// The view draws no Strategy under another today: GSN v3 Table 1:2-2
/// permits SupportedBy from a Strategy to a Goal only, the editor offers
/// none (W14), and SACM's `ArgumentReasoning` hangs off one inference, whose
/// target is a claim. The climb keeps a chain a later view might draw, or a
/// Strategy with nothing above it, from losing a piece or its argument.
fn climb(
    strategy: &str,
    above: &HashMap<&str, Vec<&str>>,
    is_strategy: &impl Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>) {
    let mut found: Vec<String> = Vec::new();
    let mut passed: Vec<String> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut next: VecDeque<&str> = VecDeque::from([strategy]);
    while let Some(id) = next.pop_front() {
        if !seen.insert(id) {
            continue;
        }
        passed.push(id.to_owned());
        match above.get(id).filter(|over| !over.is_empty()) {
            None => {
                if !found.iter().any(|known| known == id) {
                    found.push(id.to_owned());
                }
            }
            Some(over) => {
                for claim in over {
                    if is_strategy(claim) {
                        next.push_back(claim);
                    } else if !found.iter().any(|known| known == claim) {
                        found.push((*claim).to_owned());
                    }
                }
            }
        }
    }
    // Strategies drawn above one another in a circle: the Strategy itself.
    if found.is_empty() {
        found.push(strategy.to_owned());
    }
    (found, passed)
}

/// What the relationship `relationship` is by: the nodes its lines lead
/// to, the Strategy left out, or the counter evidence a challenge starts
/// at; in the view's order.
fn support_by(
    relationship: &str,
    lines_of: &HashMap<&str, Vec<&Edge>>,
    is_strategy: &impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for edge in lines_of.get(relationship).into_iter().flatten() {
        let end = if edge.kind == EdgeKind::Challenge {
            &edge.from
        } else {
            &edge.to
        };
        if !is_strategy(end) && !found.contains(end) {
            found.push(end.clone());
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use af_gsn::view::{Edge, EdgeKind};

    use super::{above_strategy, support_rows, supported};

    /// Counter evidence of an inference through a Strategy drawn under
    /// another Strategy is of the claims above both (#1330); a Strategy with
    /// nothing above it is its own row, as are Strategies drawn above one
    /// another in a circle.
    #[test]
    fn the_claims_above_a_strategy_climb_chained_strategies() {
        let strategy = |id: &str| id.starts_with('S');
        let above: HashMap<&str, Vec<&str>> = HashMap::from([
            ("S2", vec!["S1"]),
            ("S1", vec!["G1", "S0"]),
            ("S0", vec!["G0"]),
        ]);
        assert_eq!(above_strategy("S2", &above, &strategy), ["G1", "G0"]);
        assert_eq!(above_strategy("S9", &above, &strategy), ["S9"]);
        let circle: HashMap<&str, Vec<&str>> =
            HashMap::from([("S1", vec!["S2"]), ("S2", vec!["S1"])]);
        assert_eq!(above_strategy("S1", &circle, &strategy), ["S1"]);
    }

    /// A Solution under a Strategy drawn beneath another Strategy, and the
    /// challenge of its line, are in one row (#1330): pairings name the
    /// upper Strategy as its claim, and both climb to the Goal above.
    #[test]
    fn a_support_and_its_challenge_under_chained_strategies_are_in_one_row() {
        let edge =
            |from: &str, to: &str, kind: EdgeKind, relationship: &str, to_relationship: bool| {
                Edge {
                    from: from.to_owned(),
                    to: to.to_owned(),
                    to_relationship,
                    kind,
                    relationship: relationship.to_owned(),
                    multiplicity: None,
                    defeated: false,
                }
            };
        let edges = [
            edge("G1", "S1", EdgeKind::SupportedBy, "I1", false),
            edge("S1", "S2", EdgeKind::SupportedBy, "I2", false),
            edge("S2", "Sn1", EdgeKind::SupportedBy, "I2", false),
            edge("CE1", "I2", EdgeKind::Challenge, "K1", true),
        ];
        let mut lines_of: HashMap<&str, Vec<&Edge>> = HashMap::new();
        let mut above: HashMap<&str, Vec<&str>> = HashMap::new();
        for each in &edges {
            lines_of
                .entry(each.relationship.as_str())
                .or_default()
                .push(each);
            if each.kind == EdgeKind::SupportedBy {
                above
                    .entry(each.to.as_str())
                    .or_default()
                    .push(each.from.as_str());
            }
        }
        let strategy = |id: &str| id.starts_with('S') && !id.starts_with("Sn");
        // Sn1's pairing names S1, the node its inference's line into S2 leaves.
        assert_eq!(support_rows("S1", &above, &strategy), ["G1"]);
        let mut known = HashMap::new();
        for relationship in ["K1", "I2", "K1"] {
            assert_eq!(
                supported(relationship, &lines_of, &above, &strategy, &mut known),
                ["G1"]
            );
        }
        assert_eq!(support_rows("G1", &above, &strategy), ["G1"]);
    }
}
