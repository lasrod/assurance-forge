//! From the view's and the layout's types to the contract's.

use std::collections::HashMap;

use af_layout as layout;

use crate::contract::{
    AcpMark, Arrowhead, Cross, Decorator, Diagram, DiagramEdge, DiagramNode, EdgeKind, ElementKind,
    Head, LineStyle, MultiplicityKind, MultiplicityMark, NodeKind, Point, Rect, Shape, TextLine,
    TextRole,
};

pub(crate) fn node_kind(kind: af_gsn::view::NodeKind) -> NodeKind {
    use af_gsn::view::NodeKind as K;
    match kind {
        K::Goal => NodeKind::Goal,
        K::Strategy => NodeKind::Strategy,
        K::Solution => NodeKind::Solution,
        K::Context => NodeKind::Context,
        K::Assumption => NodeKind::Assumption,
        K::Justification => NodeKind::Justification,
        K::ModuleReference => NodeKind::ModuleReference,
        K::ContractReference => NodeKind::ContractReference,
        K::Choice => NodeKind::Choice,
        K::Neutral => NodeKind::Neutral,
        K::Module => NodeKind::Module,
        K::Contract => NodeKind::Contract,
    }
}

/// The same, the other way.
pub(crate) fn view_kind(kind: NodeKind) -> af_gsn::view::NodeKind {
    use af_gsn::view::NodeKind as K;
    match kind {
        NodeKind::Goal => K::Goal,
        NodeKind::Strategy => K::Strategy,
        NodeKind::Solution => K::Solution,
        NodeKind::Context => K::Context,
        NodeKind::Assumption => K::Assumption,
        NodeKind::Justification => K::Justification,
        NodeKind::ModuleReference => K::ModuleReference,
        NodeKind::ContractReference => K::ContractReference,
        NodeKind::Choice => K::Choice,
        NodeKind::Neutral => K::Neutral,
        NodeKind::Module => K::Module,
        NodeKind::Contract => K::Contract,
    }
}

/// `None` for a kind a later step adds to `af_gsn`, which is not offered
/// until the contract names it.
pub(crate) fn element_kind(kind: af_gsn::ElementKind) -> Option<ElementKind> {
    use af_gsn::ElementKind as K;
    Some(match kind {
        K::Goal => ElementKind::Goal,
        K::Strategy => ElementKind::Strategy,
        K::Solution => ElementKind::Solution,
        K::Context => ElementKind::Context,
        K::Assumption => ElementKind::Assumption,
        K::Justification => ElementKind::Justification,
        _ => return None,
    })
}

pub(crate) fn gsn_element_kind(kind: ElementKind) -> af_gsn::ElementKind {
    use af_gsn::ElementKind as K;
    match kind {
        ElementKind::Goal => K::Goal,
        ElementKind::Strategy => K::Strategy,
        ElementKind::Solution => K::Solution,
        ElementKind::Context => K::Context,
        ElementKind::Assumption => K::Assumption,
        ElementKind::Justification => K::Justification,
    }
}

/// What runs one way between two modules (Table 1:4-4), or `None` when
/// nothing does.
pub(crate) fn module_relation(
    relation: af_gsn::architecture::Relation,
) -> Option<crate::contract::ModuleRelation> {
    match (relation.support, relation.context) {
        (true, true) => Some(crate::contract::ModuleRelation::Composite),
        (true, false) => Some(crate::contract::ModuleRelation::SupportedBy),
        (false, true) => Some(crate::contract::ModuleRelation::InContextOf),
        (false, false) => None,
    }
}

pub(crate) fn edge_kind(kind: af_gsn::view::EdgeKind) -> EdgeKind {
    use af_gsn::view::EdgeKind as K;
    match kind {
        K::SupportedBy => EdgeKind::SupportedBy,
        K::InContextOf => EdgeKind::InContextOf,
        K::Challenge => EdgeKind::Challenge,
        K::Neutral => EdgeKind::Neutral,
    }
}

fn point(point: layout::Point) -> Point {
    Point {
        x: point.x,
        y: point.y,
    }
}

fn rect(rect: layout::Rect) -> Rect {
    Rect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    }
}

fn shape(shape: layout::Shape) -> Shape {
    let r = rect(shape.rect);
    match shape.kind {
        layout::ShapeKind::Rectangle => Shape::Rectangle { rect: r },
        layout::ShapeKind::Parallelogram { skew } => Shape::Parallelogram { rect: r, skew },
        layout::ShapeKind::RoundedRectangle { radius } => {
            Shape::RoundedRectangle { rect: r, radius }
        }
        layout::ShapeKind::Ellipse => Shape::Ellipse { rect: r },
        layout::ShapeKind::Circle => Shape::Circle { rect: r },
        layout::ShapeKind::Dome { height } => Shape::Dome {
            rect: r,
            dome: height,
        },
        layout::ShapeKind::RoundedTop { radius } => Shape::RoundedTop { rect: r, radius },
        layout::ShapeKind::ModuleReference { .. } => Shape::ModuleReference {
            rect: r,
            tab: rect(shape.tabs()[0]),
        },
        layout::ShapeKind::ContractReference { .. } => {
            let tabs = shape.tabs();
            Shape::ContractReference {
                rect: r,
                tab: rect(tabs[0]),
                bottom_tab: rect(tabs[1]),
            }
        }
        layout::ShapeKind::Neutral => Shape::Neutral { rect: r },
        layout::ShapeKind::Diamond => Shape::Diamond { rect: r },
    }
}

fn text_line(line: &layout::TextLine) -> TextLine {
    TextLine {
        text: line.text.clone(),
        role: match line.role {
            layout::TextRole::Identifier => TextRole::Identifier,
            layout::TextRole::Name => TextRole::Name,
            layout::TextRole::Statement => TextRole::Statement,
            layout::TextRole::Package => TextRole::Package,
            layout::TextRole::Acp => TextRole::Acp,
            layout::TextRole::Multiplicity => TextRole::Multiplicity,
            layout::TextRole::Choice => TextRole::Choice,
            layout::TextRole::Module => TextRole::Module,
            layout::TextRole::OffDiagram => TextRole::OffDiagram,
            layout::TextRole::Interface => TextRole::Interface,
        },
        x: line.x,
        baseline: line.baseline,
        width: line.width,
        size: line.size,
        weight: match line.weight {
            layout::Weight::Regular => 400,
            layout::Weight::SemiBold => 600,
        },
    }
}

/// A decorator the canvas draws: never the off-diagram decorator, which
/// only a split export lays out (DX9).
fn decorator(decorator: &layout::Decorator) -> Option<Decorator> {
    Some(match decorator {
        layout::Decorator::Undeveloped { centre, half } => Decorator::Undeveloped {
            centre: point(*centre),
            half: *half,
        },
        layout::Decorator::Uninstantiated { centre, half } => Decorator::Uninstantiated {
            centre: point(*centre),
            half: *half,
        },
        layout::Decorator::Letter {
            text,
            x,
            baseline,
            size,
        } => Decorator::Letter {
            text: text.to_string(),
            x: *x,
            baseline: *baseline,
            size: *size,
        },
        layout::Decorator::Defeated { cross: drawn } => Decorator::Defeated {
            cross: cross(drawn),
        },
        layout::Decorator::ChoiceLabel { label } => Decorator::ChoiceLabel {
            label: text_line(label),
        },
        layout::Decorator::Public { symbol, tab } => Decorator::Public {
            symbol: rect(*symbol),
            tab: rect(*tab),
        },
        layout::Decorator::Contract { symbol, tabs } => Decorator::Contract {
            symbol: rect(*symbol),
            tabs: tabs.map(rect),
        },
        layout::Decorator::Connector {
            square,
            label,
            interfaces,
        } => Decorator::Connector {
            square: rect(*square),
            label: text_line(label),
            interfaces: interfaces.clone(),
        },
        layout::Decorator::OffDiagram { .. } => return None,
    })
}

fn edge(edge: &layout::DiagramEdge) -> DiagramEdge {
    DiagramEdge {
        relationship: edge.relationship.clone(),
        from: edge.from.clone(),
        to: edge.to.clone(),
        to_relationship: edge.to_relationship,
        kind: edge_kind(edge.kind),
        line: match edge.style {
            layout::LineStyle::Solid => LineStyle::Solid,
            layout::LineStyle::Dashed => LineStyle::Dashed,
            layout::LineStyle::Dotted => LineStyle::Dotted,
        },
        points: edge.points.iter().copied().map(point).collect(),
        arrowhead: arrowhead(edge.arrowhead),
        head: edge.head.iter().copied().map(point).collect(),
        acps: edge
            .acps
            .iter()
            .map(|acp| AcpMark {
                claim: acp.claim.clone(),
                package: acp.package.clone(),
                description: acp.description,
                square: rect(acp.square),
                label: text_line(&acp.label),
            })
            .collect(),
        multiplicity: edge.multiplicity.as_ref().map(|ball| MultiplicityMark {
            kind: multiplicity_kind(ball.kind),
            centre: point(ball.centre),
            radius: ball.radius,
            label: ball.label.as_ref().map(text_line),
        }),
        cross: edge.cross.as_ref().map(cross),
        heads: edge
            .heads
            .iter()
            .map(|head| Head {
                arrowhead: arrowhead(head.arrowhead),
                points: head.points.iter().copied().map(point).collect(),
            })
            .collect(),
        bounds: rect(edge.bounds),
    }
}

fn cross(cross: &layout::Cross) -> Cross {
    Cross {
        strokes: cross.strokes.map(|stroke| stroke.map(point)),
    }
}

fn arrowhead(arrowhead: layout::Arrowhead) -> Arrowhead {
    match arrowhead {
        layout::Arrowhead::Filled => Arrowhead::Filled,
        layout::Arrowhead::Hollow => Arrowhead::Hollow,
        layout::Arrowhead::Open => Arrowhead::Open,
        layout::Arrowhead::None => Arrowhead::None,
    }
}

/// A ball that goes with its line (W37, W21), in the contract's form.
pub(crate) fn ball_gone(ball: af_gsn::commands::BallGone) -> crate::contract::BallGone {
    crate::contract::BallGone {
        kind: multiplicity_kind(ball.kind),
        labelled: ball.labelled,
        marked: ball.marked,
    }
}

/// Which ball, as the contract names it.
pub(crate) fn multiplicity_kind(kind: af_gsn::view::MultiplicityKind) -> MultiplicityKind {
    match kind {
        af_gsn::view::MultiplicityKind::Many => MultiplicityKind::Many,
        af_gsn::view::MultiplicityKind::Optional => MultiplicityKind::Optional,
    }
}

pub(crate) fn diagram(diagram: &layout::Diagram) -> Diagram {
    Diagram {
        nodes: diagram
            .nodes
            .iter()
            .map(|node| DiagramNode {
                id: node.id.clone(),
                copy_under: node.copy_under.clone(),
                package: node.package.clone(),
                kind: node_kind(node.kind),
                shape: shape(node.shape),
                text: node.text.iter().map(text_line).collect(),
                terms: node
                    .terms
                    .iter()
                    .map(|mark| crate::contract::TermMark {
                        term: mark.term.clone(),
                        occurrence: mark.occurrence,
                        x: mark.x,
                        baseline: mark.baseline,
                        width: mark.width,
                        size: mark.size,
                    })
                    .collect(),
                links: node
                    .links
                    .iter()
                    .map(|mark| crate::contract::LinkMark {
                        address: mark.address.clone(),
                        occurrence: mark.occurrence,
                        x: mark.x,
                        baseline: mark.baseline,
                        width: mark.width,
                        size: mark.size,
                    })
                    .collect(),
                decorators: node.decorators.iter().filter_map(decorator).collect(),
                away: node.away.as_ref().map(|away| crate::contract::AwayMark {
                    divider: away.divider,
                    symbol: rect(away.symbol),
                    tab: rect(away.tab),
                    label: away.label.iter().map(text_line).collect(),
                    cites: away.cites.clone(),
                    package: away.package.clone(),
                    file: away.file.clone(),
                }),
                opens_module: node.opens_module.clone(),
                opens_architecture: node.opens_architecture,
                bounds: rect(node.bounds),
            })
            .collect(),
        edges: diagram.edges.iter().map(edge).collect(),
        bounds: rect(diagram.bounds),
    }
}

/// A node with its kind where the diagram draws it as one.
type Drawn<'a> = (&'a af_gsn::view::Node, Option<crate::contract::NodeKind>);

/// The kind the diagram draws `node` as; none for an ACP's description,
/// which is reviewed but is no goal (R17, V14).
fn drawn_kind(
    view: &af_gsn::view::View,
    node: &af_gsn::view::Node,
) -> Option<crate::contract::NodeKind> {
    (!af_sccg::described(view, &node.id)).then(|| node_kind(node.kind))
}

/// A finding of the review, with its state, in the contract's form.
pub(crate) fn finding(
    finding: &af_review::Finding,
    state: af_review::State,
    standing: Option<af_review::Standing>,
    view: &af_gsn::view::View,
    catalogue: &af_sccg::Catalogue,
) -> crate::contract::ReviewFinding {
    use crate::contract::{FiledAgainst, FiledText, FindingStatus, ProblemElement, ReviewFinding};
    let node = af_review::reviewed(view, &finding.node);
    let profile = node
        .and_then(|node| af_sccg::role(view, node))
        .and_then(|role| af_sccg::profile_of(catalogue, role))
        .map(|profile| profile.id.clone());
    ReviewFinding {
        profile,
        id: finding.id.clone(),
        node: ProblemElement {
            id: finding.node.clone(),
            identifier: node
                .map(af_gsn::view::Node::shown_identifier)
                .or_else(|| af_review::proposal::id_had(&finding.node)),
            kind: node.and_then(|node| drawn_kind(view, node)),
        },
        guidelines: finding.guidelines.clone(),
        pass: finding.pass.clone(),
        problem: finding.problem.clone(),
        repair: finding.repair.clone(),
        reviewer: finding.reviewer.clone(),
        client: finding.client.clone(),
        filed_at: finding.filed_at,
        edited_at: finding.edited_at,
        sccg_version: finding.sccg_version.clone(),
        filed_against: FiledAgainst {
            role: finding.filed_against.role.clone(),
            identifier: finding.filed_against.identifier.clone(),
            statement: finding
                .filed_against
                .statement
                .iter()
                .map(|text| FiledText {
                    // An empty `lang` is read as English, as none is
                    // (#1307). The review keeps the tag as the file had
                    // it, which tells whether the statement has changed.
                    lang: text.lang.clone().filter(|lang| !lang.is_empty()),
                    text: text.text.clone(),
                })
                .collect(),
        },
        status: match &finding.status {
            af_review::Status::Open => FindingStatus::Open,
            af_review::Status::Withdrawn { at } => FindingStatus::Withdrawn { at: *at },
            af_review::Status::Resolved {
                at,
                by,
                note,
                outcome,
                together,
            } => FindingStatus::Resolved {
                at: *at,
                by: by.clone(),
                note: note.clone(),
                outcome: outcome.as_ref().map(challenge_outcome),
                confirmed: finding.confirmed().then_some(true),
                together: *together,
                counter_goal: outcome
                    .as_ref()
                    .and_then(af_review::Outcome::counter_goal)
                    .map(str::to_owned),
                countered_by: match outcome {
                    Some(af_review::Outcome::Refuted {
                        recorded: Some(refutation),
                    }) => Some(refutation.countered_by.clone()),
                    _ => None,
                },
            },
        },
        doubt: finding.doubt.map(Into::into),
        recorded_gone: finding.recorded_gone(view).then_some(true),
        state: finding_state(state),
        still_applies: finding
            .still_applies
            .as_ref()
            .map(|said| crate::contract::StillApplies {
                at: said.at,
                by: said.by.clone(),
                client: said.client.clone(),
            }),
        no_longer_applies: finding.no_longer_applies.as_ref().map(|said| {
            crate::contract::NoLongerApplies {
                at: said.at,
                by: said.by.clone(),
                client: said.client.clone(),
                reason: said.reason.clone(),
                against: said
                    .said_against
                    .as_ref()
                    .map(af_review::FiledAgainst::digest),
                standing: match standing {
                    Some(af_review::Standing::Current) => crate::contract::WordStanding::Current,
                    Some(af_review::Standing::OutOfDate) => {
                        crate::contract::WordStanding::OutOfDate
                    }
                    Some(af_review::Standing::Unknown) | None => {
                        crate::contract::WordStanding::Unknown
                    }
                },
            }
        }),
        amended: finding
            .amended
            .iter()
            .map(|was| crate::contract::Amendment {
                at: was.at,
                client: was.client.clone(),
                guidelines: was.guidelines.clone(),
                problem: was.problem.clone(),
                repair: was.repair.clone(),
            })
            .collect(),
    }
}

/// A finding's or a mark's state (FI4, PK7).
pub(crate) fn finding_state(state: af_review::State) -> crate::contract::FindingState {
    use crate::contract::{FindingChange, FindingState};
    match state {
        af_review::State::Current => FindingState::Current,
        af_review::State::Orphaned => FindingState::Orphaned,
        af_review::State::Stale(changes) => FindingState::Stale {
            changes: changes
                .into_iter()
                .map(|change| match change {
                    af_review::Change::Role => FindingChange::Role,
                    af_review::Change::Identifier => FindingChange::Identifier,
                    af_review::Change::Statement => FindingChange::Statement,
                    af_review::Change::Guideline { id, replaced_by } => {
                        FindingChange::Guideline { id, replaced_by }
                    }
                    af_review::Change::Profile { id } => FindingChange::Profile { id },
                    af_review::Change::Pass => FindingChange::Pass,
                })
                .collect(),
        },
    }
}

/// A mark (PK7), with its state.
pub(crate) fn mark(
    mark: &af_review::Mark,
    state: af_review::State,
    view: &af_gsn::view::View,
) -> crate::contract::ReviewMark {
    let node = af_review::reviewed(view, &mark.node);
    crate::contract::ReviewMark {
        node: crate::contract::ProblemElement {
            id: mark.node.clone(),
            identifier: node
                .map(af_gsn::view::Node::shown_identifier)
                .or_else(|| af_review::proposal::id_had(&mark.node)),
            kind: node.and_then(|node| drawn_kind(view, node)),
        },
        pass: mark.pass.clone(),
        by: mark.by.clone(),
        client: mark.client.clone(),
        at: mark.at,
        sccg_version: mark.sccg_version.clone(),
        state: finding_state(state),
        profile: node
            .and_then(|node| af_sccg::role(view, node))
            .and_then(|role| {
                af_sccg::built_in()
                    .ok()
                    .and_then(|catalogue| af_sccg::profile_of(catalogue, role))
            })
            .map(|profile| profile.id.clone()),
    }
}

/// The guidelines `review` holds assessed one by one, in order: each node
/// and the case's lines read once, as there may be one for each guideline
/// of each node.
pub(crate) fn assessments(
    review: &af_review::Review,
    case: af_review::Case<'_>,
) -> Vec<crate::contract::ReviewAssessment> {
    let nodes: std::collections::HashMap<&str, Drawn<'_>> = case
        .view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), (node, Some(node_kind(node.kind)))))
        .chain(
            case.view
                .descriptions
                .iter()
                .map(|node| (node.id.as_str(), (node, None))),
        )
        .collect();
    let roles = af_sccg::roles(case.view);
    review
        .assessments()
        .iter()
        .zip(review.assessment_states(case, review.assessments()))
        .map(|(each, state)| {
            let id = each.node.as_str();
            let profile = roles
                .get(id)
                .and_then(|role| af_sccg::profile_of(case.catalogue, *role));
            assessment(each, state, nodes.get(id).copied(), profile)
        })
        .collect()
}

fn assessment(
    assessment: &af_review::Assessment,
    state: af_review::State,
    node: Option<Drawn<'_>>,
    profile: Option<&af_sccg::catalogue::Profile>,
) -> crate::contract::ReviewAssessment {
    let stopped = assessment.cannot_judge.as_ref();
    crate::contract::ReviewAssessment {
        node: crate::contract::ProblemElement {
            id: assessment.node.clone(),
            identifier: node
                .map(|(node, _)| node.shown_identifier())
                .or_else(|| af_review::proposal::id_had(&assessment.node)),
            kind: node.and_then(|(_, kind)| kind),
        },
        pass: assessment.pass.clone(),
        guideline: assessment.guideline.clone(),
        code: assessment_code(assessment.code.into()),
        package: stopped.map(|stopped| stopped.package.clone()),
        package_state: stopped.and_then(|stopped| stopped.state.clone()),
        reason: stopped.and_then(|stopped| stopped.reason.clone()),
        by: assessment.by.clone(),
        client: assessment.client.clone(),
        at: assessment.at,
        sccg_version: assessment.sccg_version.clone(),
        state: finding_state(state),
        profile: profile.map(|profile| profile.id.clone()),
    }
}

pub(crate) fn assessment_code(assessed: af_review::Assessed) -> crate::contract::AssessmentCode {
    match assessed {
        af_review::Assessed::Finding => crate::contract::AssessmentCode::Finding,
        af_review::Assessed::NoFinding => crate::contract::AssessmentCode::NoFinding,
        af_review::Assessed::NotApplicable => crate::contract::AssessmentCode::NotApplicable,
        af_review::Assessed::CannotJudge => crate::contract::AssessmentCode::CannotJudge,
    }
}

/// The guidelines asked to be assessed, as the core takes them.
pub(crate) fn assess(asked: &[crate::contract::AssessGuideline]) -> Vec<af_review::Assess> {
    asked
        .iter()
        .map(|each| af_review::Assess {
            guideline: each.guideline.clone(),
            code: each.code.clone(),
            package: each.package.clone(),
            reason: each.reason.clone(),
        })
        .collect()
}

/// How the passes of each node of `review` stand (D3): the nodes with a
/// finding, a mark or an assessment, or of the active request, that have a
/// profile, in the case's order; `None` for none.
pub(crate) fn coverage(
    review: &af_review::Review,
    case: af_review::Case<'_>,
) -> (
    Option<Vec<crate::contract::NodeCoverage>>,
    Option<Vec<crate::contract::ReviewSnapshot>>,
) {
    let also = review
        .active_request()
        .map(|request| request.nodes.clone())
        .unwrap_or_default();
    let covered = review.coverages(case, &also);
    let snapshots = snapshots(review, &covered);
    let data = review.packet_data();
    let nodes: Vec<crate::contract::NodeCoverage> = covered
        .into_iter()
        .map(|(node, profile, passes)| crate::contract::NodeCoverage {
            different_data: data.differ(&passes),
            node,
            profile,
            passes: passes
                .into_iter()
                .map(|pass| crate::contract::PassCoverage {
                    completed: pass.completed(),
                    clean: pass.clean(),
                    pass: pass.pass,
                    guidelines: pass
                        .guidelines
                        .into_iter()
                        .map(|each| crate::contract::GuidelineCoverage {
                            guideline: each.guideline,
                            assessed: each.assessed.map(assessment_code),
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    ((!nodes.is_empty()).then_some(nodes), snapshots)
}

/// The packets recorded, each with the passes of `covered` judged from it.
fn snapshots(
    review: &af_review::Review,
    covered: &[(String, String, Vec<af_review::PassCoverage>)],
) -> Option<Vec<crate::contract::ReviewSnapshot>> {
    let passes: std::collections::HashMap<&str, &[af_review::PassCoverage]> = covered
        .iter()
        .map(|(node, _, passes)| (node.as_str(), passes.as_slice()))
        .collect();
    let all: Vec<crate::contract::ReviewSnapshot> = review
        .snapshots()
        .iter()
        .map(|snapshot| crate::contract::ReviewSnapshot {
            node: snapshot.node.clone(),
            sccg_version: snapshot.sccg_version.clone(),
            not_performed: snapshot.not_performed.clone(),
            packages: snapshot
                .package_availability
                .iter()
                .map(|(id, supplied)| crate::contract::SuppliedPackage {
                    id: id.clone(),
                    state: words(supplied.state),
                    omitted: supplied.omitted.clone(),
                })
                .collect(),
            passes: passes
                .get(snapshot.node.as_str())
                .into_iter()
                .flat_map(|passes| passes.iter())
                .filter(|pass| snapshot.number > 0 && pass.packets.contains(&snapshot.number))
                .map(|pass| pass.pass.clone())
                .collect(),
        })
        .collect();
    (!all.is_empty()).then_some(all)
}

/// A value serialized as one word: a state or a result, as its JSON says it.
fn words(value: impl serde::Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// A packet as the interface shows it, and its JSON (PK6).
pub(crate) fn packet(
    packet: &af_review::Packet,
    view: &af_gsn::view::View,
    catalogue: &af_sccg::Catalogue,
) -> crate::contract::ReviewPacket {
    use crate::contract::{
        PacketPackageShown, PacketPassShown, PacketPrecheckShown, PacketReason, ProblemElement,
        ReviewPacket,
    };
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == packet.element.element_id);
    ReviewPacket {
        node: ProblemElement {
            id: packet.element.element_id.clone(),
            identifier: Some(packet.element.identifier.clone()),
            kind: node.map(|node| node_kind(node.kind)),
        },
        role: packet.element.element_role.clone(),
        element_type: packet.element.element_type.clone(),
        profile: packet.profile.id.clone(),
        profile_name: packet.profile.display_name.clone(),
        sccg_version: packet.sccg_version.clone(),
        passes: packet
            .passes
            .iter()
            .map(|pass| PacketPassShown {
                id: pass.id.clone(),
                display_name: pass.display_name.clone(),
                question: pass.question.clone(),
                guideline_ids: pass.guideline_ids.clone(),
            })
            .collect(),
        packages: packet
            .data_packages
            .iter()
            .map(|package| PacketPackageShown {
                id: package.id.clone(),
                display_name: catalogue
                    .data_package(&package.id)
                    .map(|found| found.display_name.clone())
                    .unwrap_or_else(|| package.id.clone()),
                required: package.required,
                state: words(package.state),
                data: package
                    .data
                    .as_ref()
                    .map(|data| serde_json::Value::Object(data.clone())),
                reason: package.reason.as_ref().map(|reason| PacketReason {
                    code: reason.code.to_owned(),
                    arguments: reason.arguments.clone(),
                }),
                omitted: package.omitted.clone(),
            })
            .collect(),
        prechecks: packet
            .prechecks
            .iter()
            .map(|result| PacketPrecheckShown {
                id: result.precheck_id.clone(),
                display_name: result.display_name.clone(),
                guideline_ids: result.related_guideline_ids.clone(),
                result: words(result.result),
                missing_fields: result.missing_fields.clone(),
            })
            .collect(),
        json: serde_json::to_string_pretty(packet).unwrap_or_default(),
    }
}

/// What the line of `relationship` in `view` is named in a problem: the
/// identifiers of the nodes it joins, its upper one first, as "G1 – G2, G3".
/// A challenge that points at a line (E5) names that line so, in brackets:
/// "G5 – (G1 – G2)". `None` for what is no line there.
fn line_identifier(view: &af_gsn::view::View, relationship: &str) -> Option<String> {
    line_named(view, relationship, &[])
}

/// How many lines are named one within another; one deeper is named by its
/// SACM id. A file may nest them without end, so a name must have one.
const NESTED_LINES: usize = 4;

/// [`line_identifier`], `within` the lines being named: a file may have one
/// point at another that points back, which is named by its SACM id.
fn line_named(view: &af_gsn::view::View, relationship: &str, within: &[&str]) -> Option<String> {
    if within.len() == NESTED_LINES || within.contains(&relationship) {
        return None;
    }
    let within = [within, &[relationship]].concat();
    let shown = |id: &str| {
        view.nodes
            .iter()
            .find(|node| node.id == id)
            .map(af_gsn::view::Node::shown_identifier)
    };
    let mut lines = view
        .edges
        .iter()
        .filter(|edge| edge.relationship == relationship)
        .peekable();
    let upper = shown(&lines.peek()?.from)?;
    let lower: Vec<String> = lines
        .filter_map(|edge| {
            if edge.to_relationship {
                let line = line_named(view, &edge.to, &within);
                Some(format!("({})", line.as_deref().unwrap_or(&edge.to)))
            } else {
                shown(&edge.to)
            }
        })
        .collect();
    Some(format!("{upper} – {}", lower.join(", ")))
}

/// The line a use of `pattern` is refused for (AF-EDIT-145), as a problem
/// names it; `None` when it is not refused for one.
pub(crate) fn unbuilt_line(pattern: &sacm::model::Document, language: &str) -> Option<String> {
    let line = af_gsn::commands::unbuilt_line(pattern, language)?;
    line_identifier(&af_gsn::view::view(pattern, language), &line)
}

/// A problem of `af-problems`, with each element's identifier and kind when
/// `view` draws it as a node, and a line's by the nodes it joins.
pub(crate) fn problem(
    problem: af_problems::Problem,
    severity: crate::contract::ProblemSeverity,
    reviewed: &HashMap<&str, (&af_gsn::view::Node, bool)>,
    view: &af_gsn::view::View,
) -> crate::contract::Problem {
    use crate::contract::{ArgumentValue, MessageArgument, ProblemElement, ProblemSource};
    let source = match problem.source {
        af_problems::Source::Gsn => ProblemSource::Gsn,
        af_problems::Source::Sacm => ProblemSource::Sacm,
        af_problems::Source::Read => ProblemSource::Read,
        af_problems::Source::Diagram => ProblemSource::Diagram,
        af_problems::Source::Evidence => ProblemSource::Evidence,
        af_problems::Source::Glossary => ProblemSource::Glossary,
        af_problems::Source::Guidelines => ProblemSource::Guidelines,
        af_problems::Source::Review => ProblemSource::Review,
    };
    // A token in a line's description (W109, #1770).
    let names_lines = matches!(problem.code.as_str(), "AF-GSN-027" | "AF-GSN-033");
    crate::contract::Problem {
        source,
        severity,
        code: problem.code,
        requirement: problem.requirement,
        template: problem.template,
        arguments: problem
            .arguments
            .into_iter()
            .map(|(name, value)| MessageArgument {
                // A case's text it quotes, with its language (#1190).
                language: problem
                    .languages
                    .iter()
                    .find(|(quoted, _)| *quoted == name)
                    .map(|(_, language)| language.clone()),
                name,
                value: match value {
                    af_problems::Value::Text(text) => ArgumentValue::Text(text),
                    af_problems::Value::Count(count) => ArgumentValue::Count(count),
                },
            })
            .collect(),
        elements: problem
            .elements
            .into_iter()
            .map(|id| {
                let found = reviewed.get(id.as_str());
                ProblemElement {
                    identifier: found
                        .map(|(node, _)| node.shown_identifier())
                        .or_else(|| names_lines.then(|| line_identifier(view, &id)).flatten()),
                    // An ACP's description is drawn as no node, so has no kind.
                    kind: found
                        .filter(|(_, drawn)| *drawn)
                        .map(|(node, _)| node_kind(node.kind)),
                    id,
                }
            })
            .collect(),
        relationship: problem.relationship,
        line: problem.line,
        column: problem.column,
        repairs: Vec::new(),
    }
}

/// The line a change was refused for, `held`, as the contract names it
/// (#940): by the identifier of the node its lines leave, its Strategy or
/// its target, and of those they go to, as the diagram draws them.
pub(crate) fn held_line(
    document: &sacm::model::Document,
    view: &af_gsn::view::View,
    held: Option<af_gsn::commands::HeldLine>,
) -> Option<crate::contract::HeldLine> {
    use crate::contract::LineHolding;
    use af_gsn::commands::Holding;
    let held = held?;
    let element = document.get(held.relationship.as_str())?;
    let identifier = |id: &str| {
        view.nodes
            .iter()
            .find(|node| node.id == id)
            .map(af_gsn::view::Node::shown_identifier)
    };
    let hidden = held
        .hidden
        .and_then(|id| hidden_element(document, view, id.as_str()));
    // A challenge's line runs from what challenges to what is challenged.
    let challenge = hidden.is_some().then(|| {
        view.edges.iter().find(|edge| {
            edge.relationship == held.relationship.as_str()
                && edge.kind == af_gsn::view::EdgeKind::Challenge
        })
    });
    let (from, to) = if let Some(edge) = challenge.flatten() {
        let to = if edge.to_relationship {
            let line = line_identifier(view, &edge.to).unwrap_or_else(|| edge.to.clone());
            format!("({line})")
        } else {
            identifier(&edge.to)?
        };
        (identifier(&edge.from)?, vec![to])
    } else {
        // A reasoning its lines do not go to is not what they leave.
        let from = element
            .reasoning()
            .filter(|_| hidden.is_none())
            .and_then(|reasoning| identifier(reasoning.as_str()))
            .or_else(|| {
                element
                    .target()
                    .and_then(|target| identifier(target.as_str()))
            })?;
        let mut to: Vec<String> = Vec::new();
        for source in element.sources() {
            if let Some(name) = identifier(source.as_str())
                && !to.contains(&name)
            {
                to.push(name);
            }
        }
        (from, to)
    };
    Some(crate::contract::HeldLine {
        relationship: held.relationship.as_str().to_owned(),
        holding: match held.holding {
            Holding::Assumed => LineHolding::Assumed,
            Holding::Axiomatic => LineHolding::Axiomatic,
            Holding::NeedsSupport => LineHolding::NeedsSupport,
            Holding::AsCited => LineHolding::AsCited,
            Holding::Abstract => LineHolding::Abstract,
            Holding::Cited => LineHolding::Cited,
            Holding::Described => LineHolding::Described,
            Holding::Reasoning => LineHolding::Reasoning,
        },
        from,
        to,
        hidden,
    })
}

/// The element `id`, which a line refers to unseen, as the contract names
/// it: as the diagram draws it elsewhere, or as [`af_gsn::view::undrawn_name`]
/// says.
fn hidden_element(
    document: &sacm::model::Document,
    view: &af_gsn::view::View,
    id: &str,
) -> Option<crate::contract::HiddenElement> {
    let element = document.get(id)?;
    let node = view.nodes.iter().find(|node| node.id == id);
    Some(crate::contract::HiddenElement {
        id: id.to_owned(),
        identifier: node
            .map(af_gsn::view::Node::shown_identifier)
            .unwrap_or_else(|| af_gsn::view::undrawn_name(element)),
        kind: match node {
            Some(node) => Some(node_kind(node.kind)),
            None => (element.kind() == sacm::model::ElementKind::ArgumentReasoning)
                .then_some(NodeKind::Strategy),
        },
    })
}

/// A relationship's declaration, as the contract names it.
/// `None` for a literal a later libSACM adds, which is not named.
pub(crate) fn declaration(
    declaration: sacm::model::AssertionDeclaration,
) -> Option<crate::contract::Declaration> {
    use crate::contract::Declaration;
    use sacm::model::AssertionDeclaration;
    Some(match declaration {
        AssertionDeclaration::Asserted => Declaration::Asserted,
        AssertionDeclaration::NeedsSupport => Declaration::NeedsSupport,
        AssertionDeclaration::Assumed => Declaration::Assumed,
        AssertionDeclaration::Axiomatic => Declaration::Axiomatic,
        AssertionDeclaration::Defeated => Declaration::Defeated,
        AssertionDeclaration::AsCited => Declaration::AsCited,
        _ => return None,
    })
}

/// A repair of a GSN problem, as the contract offers it.
pub(crate) fn repair<'v>(
    repair: af_gsn::commands::Repair,
    document: &sacm::model::Document,
    view: &af_gsn::view::View,
    drawn: impl Fn(&str) -> Option<&'v af_gsn::view::Node>,
    names: &mut crate::DescribedNames,
) -> crate::contract::ProblemRepair {
    use af_gsn::commands::Repair;
    let code = |refusal: Option<af_gsn::commands::Refusal>| {
        refusal.map(|refusal| refusal.code().to_owned())
    };
    match repair {
        Repair::MakeContext {
            element,
            relationship,
            described,
        } => crate::contract::ProblemRepair::MakeContext {
            element,
            relationship,
            described: names.of(document, view, &described),
        },
        Repair::RemoveLine {
            relationship,
            from,
            to,
            refusal,
            held,
        } => crate::contract::ProblemRepair::RemoveLine {
            relationship,
            from,
            to,
            refusal: code(refusal),
            held: held_line(document, view, held),
        },
        Repair::Renumber {
            nodes,
            given,
            refusal,
        } => crate::contract::ProblemRepair::Renumber {
            nodes,
            given: given
                .into_iter()
                .map(|(element, identifier)| {
                    let node = drawn(&element);
                    let name = node
                        .and_then(|node| node.name.clone())
                        .filter(|name| !name.is_empty());
                    crate::contract::RenumberedNode {
                        // As the diagram draws it, with its language (#1190).
                        name_language: name.as_ref().and_then(|_| node?.name_language.clone()),
                        name,
                        element,
                        identifier,
                    }
                })
                .collect(),
            refusal: code(refusal),
        },
        Repair::FoldStrategy {
            strategy,
            goal,
            refusal,
        } => crate::contract::ProblemRepair::FoldStrategy {
            goal_identifier: goal.as_deref().and_then(|goal| {
                view.nodes
                    .iter()
                    .find(|node| node.id == goal)
                    .map(|node| node.identifier.clone())
            }),
            strategy,
            goal,
            refusal: code(refusal),
        },
        Repair::ClearUndeveloped { element, refusal } => {
            crate::contract::ProblemRepair::ClearUndeveloped {
                element,
                refusal: code(refusal),
            }
        }
        Repair::MarkUninstantiated { element, refusal } => {
            crate::contract::ProblemRepair::MarkUninstantiated {
                element,
                refusal: code(refusal),
            }
        }
        Repair::RemoveLabel {
            relationship,
            from,
            to,
            marks,
            refusal,
        } => crate::contract::ProblemRepair::RemoveLabel {
            relationship,
            from,
            to,
            marks,
            refusal: code(refusal),
        },
        Repair::RemoveBall {
            relationship,
            from,
            to,
            labelled,
            unmarks,
            refusal,
        } => crate::contract::ProblemRepair::RemoveBall {
            relationship,
            from,
            to,
            labelled,
            unmarks,
            refusal: code(refusal),
        },
        Repair::ClearLabel { element, refusal } => crate::contract::ProblemRepair::ClearLabel {
            element,
            refusal: code(refusal),
        },
        Repair::ClearAwayText { element, refusal } => {
            crate::contract::ProblemRepair::ClearAwayText {
                element,
                refusal: code(refusal),
            }
        }
        Repair::RemoveAway { element, refusal } => crate::contract::ProblemRepair::RemoveAway {
            element,
            refusal: code(refusal),
        },
        Repair::DeclareParameter { token, refusal } => {
            crate::contract::ProblemRepair::DeclareParameter {
                token,
                refusal: code(refusal),
            }
        }
        Repair::RemoveParameter {
            term,
            token,
            refusal,
        } => crate::contract::ProblemRepair::RemoveParameter {
            term,
            token,
            refusal: refusal.map(|refusal| refusal.code().to_owned()),
        },
    }
}

/// `values` as the contract shows a text in each language (LG2): those
/// that read as something, with the one shown in `language` (LG5).
pub(crate) fn lang_text(
    document: &sacm::model::Document,
    values: &[sacm::model::LangString],
    language: &str,
) -> crate::contract::LangText {
    let read: Vec<(usize, Option<&str>, &str)> = values
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            af_terms::text::value_text(document, value).map(|text| (index, value.lang(), text))
        })
        .collect();
    let place = |at: usize| read.iter().position(|(index, _, _)| *index == at);
    let shown = af_terms::text::in_language_index(document, values, language)
        .and_then(place)
        .map(crate::count);
    let english = af_terms::text::read_as_english(document, values)
        .and_then(place)
        .map(crate::count);
    crate::contract::LangText {
        values: read
            .into_iter()
            .map(|(_, lang, text)| crate::contract::LangValue {
                lang: lang.map(str::to_owned),
                text: text.to_owned(),
            })
            .collect(),
        shown,
        english,
    }
}

/// The values of the first description of `element`, if any.
pub(crate) fn description_values(
    element: Option<sacm::model::SacmElement<'_>>,
) -> Vec<sacm::model::LangString> {
    element
        .and_then(|element| element.descriptions().next())
        .and_then(|description| description.content())
        .map(|content| content.values().to_vec())
        .unwrap_or_default()
}

/// The `lang` of the name of `element`, if it has one (LG6) and the name
/// reads as something: `None` for an empty or absent name, or one with no
/// language, read as English (#1307), as the view's `name_language`
/// (#1171); `""` for a term's text read through an `ExpressionLangString`
/// (L8).
pub(crate) fn name_language(element: Option<sacm::model::SacmElement<'_>>) -> Option<String> {
    let name = element?.name()?;
    if name.is_expression_lang_string() {
        return Some(af_terms::text::NO_LANGUAGE.to_owned());
    }
    name.content()
        .filter(|text| !text.trim().is_empty())
        .and(af_terms::text::marked_language(name))
        .map(str::to_owned)
}

/// A pattern file's summary (TP2 to TP5) in the contract's form: `file`,
/// read from `document`, whose view is `view`, in `language`, with its
/// parameters (T3).
pub(crate) fn pattern_file(
    file: af_gsn::pattern::PatternFile,
    document: &sacm::model::Document,
    view: &af_gsn::view::View,
    language: &str,
) -> crate::contract::PatternFile {
    use af_gsn::pattern::PatternTopic as Topic;
    let text = |topic| file.text(topic).map(str::to_owned);
    // Read once for every token (a pattern may hold very many).
    let declarations = af_gsn::commands::Declarations::new(document);
    let parameters = af_gsn::parameters::listed(document, view, language)
        .into_iter()
        .map(|row| {
            let refusal = match &row.parameter {
                None => declarations
                    .refusal(&row.token)
                    .map(|refusal| refusal.code().to_owned()),
                Some(parameter) if row.nodes.is_empty() => {
                    af_terms::edit::term_removal(document, &parameter.id)
                        .map(|refusal| refusal.code().to_owned())
                }
                Some(_) => None,
            };
            let definition_texts = lang_text(
                document,
                &description_values(
                    row.parameter
                        .as_ref()
                        .and_then(|parameter| document.get(&parameter.id)),
                ),
                language,
            );
            crate::contract::PatternParameter {
                definition_texts,
                term: row.parameter.as_ref().map(|parameter| parameter.id.clone()),
                definition: row.parameter.and_then(|parameter| parameter.definition),
                token: row.token,
                nodes: row.nodes,
                refusal,
            }
        })
        .collect();
    let topic_texts = af_gsn::pattern::PatternTopic::ALL
        .into_iter()
        .filter_map(|topic| {
            let values = af_gsn::pattern::topic_values(document, topic, language);
            let texts = lang_text(document, &values, language);
            (!matches!(topic, Topic::Name | Topic::Identifier | Topic::Version)
                && !texts.values.is_empty())
            .then(|| crate::contract::PatternTopicTexts {
                topic: topic_of(topic),
                texts,
            })
        })
        .collect();
    crate::contract::PatternFile {
        name_language: name_language(document.roots().next()),
        topic_texts,
        parameters,
        alias: text(Topic::Alias),
        intent: text(Topic::Intent),
        motivation: text(Topic::Motivation),
        participants: text(Topic::Participants),
        collaboration: text(Topic::Collaboration),
        applicability: text(Topic::Applicability),
        consequences: text(Topic::Consequences),
        implementation: text(Topic::Implementation),
        examples: text(Topic::Examples),
        known_uses: text(Topic::KnownUses),
        related_patterns: text(Topic::RelatedPatterns),
        name: file.name,
        identifier: file.identifier,
        version: file.version,
    }
}

/// A topic of a pattern's description (W77), between the contract's form
/// and the core's.
pub(crate) fn pattern_topic(topic: crate::contract::PatternTopic) -> af_gsn::pattern::PatternTopic {
    use crate::contract::PatternTopic as From;
    use af_gsn::pattern::PatternTopic as To;
    match topic {
        From::Name => To::Name,
        From::Identifier => To::Identifier,
        From::Version => To::Version,
        From::Alias => To::Alias,
        From::Intent => To::Intent,
        From::Motivation => To::Motivation,
        From::Participants => To::Participants,
        From::Collaboration => To::Collaboration,
        From::Applicability => To::Applicability,
        From::Consequences => To::Consequences,
        From::Implementation => To::Implementation,
        From::Examples => To::Examples,
        From::KnownUses => To::KnownUses,
        From::RelatedPatterns => To::RelatedPatterns,
    }
}

/// [`pattern_topic`] the other way.
pub(crate) fn topic_of(topic: af_gsn::pattern::PatternTopic) -> crate::contract::PatternTopic {
    use crate::contract::PatternTopic as To;
    use af_gsn::pattern::PatternTopic as From;
    match topic {
        From::Name => To::Name,
        From::Identifier => To::Identifier,
        From::Version => To::Version,
        From::Alias => To::Alias,
        From::Intent => To::Intent,
        From::Motivation => To::Motivation,
        From::Participants => To::Participants,
        From::Collaboration => To::Collaboration,
        From::Applicability => To::Applicability,
        From::Consequences => To::Consequences,
        From::Implementation => To::Implementation,
        From::Examples => To::Examples,
        From::KnownUses => To::KnownUses,
        From::RelatedPatterns => To::RelatedPatterns,
    }
}

/// Gives `name` `language` as tagging a case's untagged texts does
/// (#1195): where it has none and reads as something.
fn tag_name(name: &mut sacm::model::LangString, language: Option<&str>) {
    let untagged = name.lang().is_none_or(str::is_empty);
    let reads = name.content().is_some_and(|text| !text.is_empty());
    if let Some(language) = language
        && untagged
        && reads
        && !name.is_expression_lang_string()
    {
        name.set_lang(Some(language.to_owned()));
    }
}

/// A proposal of the review, with its state, in the contract's form. Each
/// element its commands name is drawn from the first of `views` that has
/// it as a node, or as an ACP's description (R17): the case shown, then the
/// case itself. `made_on` is the case its first command runs on: the case,
/// or what the proposal it is built on leaves (AU4). A use of a pattern is
/// named from `pattern_files` (#885). A description it removes is read in
/// `language`.
pub(crate) fn proposal(
    proposal: &af_review::Proposal,
    state: af_review::ProposalState,
    views: &[&af_gsn::view::View],
    documents: &[&sacm::model::Document],
    made_on: &sacm::model::Document,
    pattern_files: &mut PatternFiles,
    language: &str,
) -> crate::contract::ReviewProposal {
    use crate::contract::{
        ProblemElement, ProposalChange, ProposalState, ProposalStatus, ReviewProposal, TextField,
    };
    use af_session::Command;
    let element = |id: String| {
        let node = views.iter().find_map(|view| {
            view.nodes
                .iter()
                .chain(&view.descriptions)
                .find(|node| node.id == id)
        });
        // A module is no node: it is named by its module identifier (MX5),
        // from the first of the documents that holds it.
        let module = || {
            documents.iter().find_map(|document| {
                let element = document.get(&id)?;
                matches!(
                    element.kind(),
                    sacm::model::ElementKind::ArgumentPackage
                        | sacm::model::ElementKind::ArgumentPackageInterface
                        | sacm::model::ElementKind::ArgumentPackageBinding
                )
                .then(|| af_gsn::view::module_identifier(document, &id))
                .flatten()
            })
        };
        ProblemElement {
            identifier: node
                .map(af_gsn::view::Node::shown_identifier)
                .or_else(module),
            kind: node.map(|node| node_kind(node.kind)),
            id,
        }
    };
    // The names its changes so far write, which the next one renames (#1190):
    // `made_on` has them as they were, and no preview has them in between.
    let mut written_names: std::collections::HashMap<String, sacm::model::LangString> =
        std::collections::HashMap::new();
    // The language its changes so far give the names with none (#1195).
    let mut untagged_names: Option<&str> = None;
    // The name and its language of each input its changes so far name, by
    // key (W106).
    let mut input_names: std::collections::HashMap<String, (Option<String>, Option<String>)> =
        std::collections::HashMap::new();
    // The further descriptions of each node its changes so far name one of,
    // as they leave them (#1750): from what the proposal was made on, where
    // that is known. In the case as it is now, a place may be another's.
    let described_on = if proposal.after.is_none() {
        proposal.against()
    } else {
        (state == af_review::ProposalState::Current
            && proposal.status == af_review::ProposalStatus::Open)
            .then_some(made_on)
    };
    let mut further: std::collections::HashMap<String, Vec<Vec<sacm::model::LangString>>> =
        std::collections::HashMap::new();
    let mut described_text = |command: &Command| -> Option<(String, Option<String>)> {
        let document = described_on?;
        let element = match command {
            Command::AddDescription { element, .. }
            | Command::SetDescriptionText { element, .. }
            | Command::RemoveDescription { element, .. } => element,
            _ => return None,
        };
        let held = further
            .entry(element.clone())
            .or_insert_with(|| af_gsn::commands::further_descriptions(document, element));
        let value = |values: &[sacm::model::LangString], at: Option<usize>| {
            let value = &values[at?];
            let text = af_terms::text::value_text(document, value)?.to_owned();
            let tag = value.lang().filter(|lang| !lang.is_empty());
            Some((text, tag.map(str::to_owned)))
        };
        let write = |values: &[sacm::model::LangString], text: &str, language: &str| {
            match af_terms::text::written(document, values, text, language) {
                af_terms::text::Written::Values(values) => values,
                _ => values.to_vec(),
            }
        };
        match command {
            Command::AddDescription { text, language, .. } => {
                held.push(write(&[], text, language));
                None
            }
            Command::SetDescriptionText {
                index,
                text,
                language,
                ..
            } => {
                let at = index.checked_sub(1)?;
                let values = held.get(at)?.clone();
                let had = af_terms::text::written_index(document, &values, language);
                let written = write(&values, text, language);
                if written.is_empty() {
                    held.remove(at);
                } else {
                    held[at] = written;
                }
                value(&values, had)
            }
            Command::RemoveDescription { index, .. } => {
                let at = index.checked_sub(1).filter(|at| *at < held.len())?;
                let values = held.remove(at);
                let read = af_terms::text::in_language_index(document, &values, language);
                value(&values, read)
            }
            _ => None,
        }
    };
    let changes = proposal
        .steps
        .iter()
        .map(|step| {
            let described = described_text(&step.command);
            let command = serde_json::to_value(&step.command)
                .ok()
                .and_then(|value| value.get("command")?.as_str().map(str::to_owned))
                .unwrap_or_default();
            let kind = match &step.command {
                Command::Add { kind, .. }
                | Command::Challenge { kind, .. }
                | Command::AddAway { kind, .. } => element_kind(*kind),
                _ => None,
            };
            let field = match &step.command {
                Command::SetText { field, .. } => Some(match field {
                    af_gsn::commands::TextField::Identifier => TextField::Identifier,
                    af_gsn::commands::TextField::Name => TextField::Name,
                    af_gsn::commands::TextField::Statement => TextField::Statement,
                    af_gsn::commands::TextField::MultiplicityLabel => TextField::MultiplicityLabel,
                    af_gsn::commands::TextField::Participant => TextField::Participant,
                }),
                _ => None,
            };
            let pattern_topic = match &step.command {
                Command::SetPatternText { topic, .. } => Some(topic_of(*topic)),
                _ => None,
            };
            let multiplicity = match &step.command {
                Command::SetMultiplicity {
                    multiplicity: Some(kind),
                    ..
                } => Some(multiplicity_kind(*kind)),
                _ => None,
            };
            // The pattern file's name's language, read with its names.
            let mut pattern_language = None;
            let texts = match &step.command {
                Command::SetText { text, .. }
                | Command::SetPatternText { text, .. }
                | Command::SetTermText { text, .. }
                | Command::SetEvidenceLocation { text, .. }
                | Command::SetEvidenceArtifact { text, .. }
                | Command::SetPackageDescription { text, .. } => vec![text.clone()],
                // Its definition after them, where it has one.
                Command::AddTerm {
                    name,
                    text,
                    definition,
                    ..
                } => [name, text]
                    .into_iter()
                    .chain((!definition.is_empty()).then_some(definition))
                    .cloned()
                    .collect(),
                Command::DeclareParameter {
                    token, definition, ..
                } => vec![token.clone(), definition.clone()],
                // The pattern by its name, identifier and version, as its
                // file says them; the rest of a use is its answers.
                // A copy the case holds already by its pattern's name and
                // version, as a removal names it (T8).
                Command::UsePattern {
                    copy: Some(copy),
                    language,
                    ..
                } => copy_names(documents, copy, Some(language)),
                Command::UsePattern {
                    pattern, language, ..
                } => {
                    let (names, name_language) = pattern_files.names(pattern, language);
                    pattern_language = name_language;
                    names
                }
                // The copy by its pattern's name and version, from the
                // first of the documents that holds it (W82).
                Command::RemovePattern { element } => copy_names(documents, element, None),
                Command::AddCategory { name, .. }
                | Command::SetCategoryName { name, .. }
                | Command::AddGlossary { name, .. }
                | Command::SetGlossaryName { name, .. }
                | Command::AddModule { name, .. }
                | Command::AddModuleInside { name, .. }
                | Command::AddContractModule { name, .. }
                | Command::RenameModule { name, .. }
                | Command::SetCaseName { name, .. } => vec![name.clone()],
                // The language tag the texts with none are given (#1195),
                // which the words name in the interface's language.
                Command::TagUntagged { language } => vec![language.clone()],
                // The languages a statement's text is moved from and to,
                // and what is done with one there (#1307), which the words
                // say: tags and a code, no text of the case.
                Command::SetStatementLanguage {
                    from,
                    to,
                    when_held,
                    ..
                } => vec![
                    from.clone(),
                    to.clone(),
                    match when_held {
                        af_terms::text::WhenHeld::Refuse => "refuse",
                        af_terms::text::WhenHeld::Swap => "swap",
                        af_terms::text::WhenHeld::Replace => "replace",
                    }
                    .to_owned(),
                ],
                Command::RemoveStatementText { language, .. } => vec![language.clone()],
                // A further description's text, and its place (#1364), 1
                // for the second description, which the words say.
                Command::AddDescription { text, .. } => vec![text.clone()],
                Command::SetDescriptionText { text, index, .. } => {
                    vec![text.clone(), index.to_string()]
                }
                Command::RemoveDescription { index, .. } => vec![index.to_string()],
                // The input a report covers, by the name the case has for its
                // key, else the one given, else the key; the version, empty
                // when it stops covering it; and the key, which a file of
                // changes names it by (W106).
                Command::SetCovers {
                    key,
                    name,
                    language,
                    version,
                    ..
                } => {
                    let key = key.trim();
                    let name = name.as_deref().map(str::trim).unwrap_or_default();
                    // One an earlier change adds is no input of `made_on`.
                    if !input_names.contains_key(key) {
                        let held = held_input(made_on, key)
                            .map(|input| (input.name, input.name_language))
                            .or_else(|| {
                                (!name.is_empty())
                                    .then(|| (Some(name.to_owned()), language.clone()))
                            });
                        if let Some(held) = held {
                            input_names.insert(key.to_owned(), held);
                        }
                    }
                    let named = input_names.get(key).and_then(|(name, _)| name.clone());
                    vec![
                        named.unwrap_or_else(|| key.to_owned()),
                        version.as_deref().unwrap_or_default().trim().to_owned(),
                        key.to_owned(),
                    ]
                }
                // A description's text is set by a later change; an argument
                // goes into a package of this name.
                Command::AddAcp {
                    kind: af_gsn::commands::AcpKind::Argument,
                    package_name,
                    ..
                } => vec![package_name.clone()],
                _ => Vec::new(),
            };
            // The language each of `texts` is written in (#1190), as the
            // command writes it: the one it names; English for a term's or a
            // category's name first written (W16); for a name renamed, the
            // language the rename leaves it in (LG6); none for a module's name
            // added, which is written untagged, nor for an identifier, a
            // version, a date or a term's text (LG7).
            let en = || Some(af_terms::text::DEFAULT_LANGUAGE.to_owned());
            let named = |language: &str| Some(language.to_owned()).filter(|tag| !tag.is_empty());
            let held_name =
                |id: &str| name_language(documents.iter().find_map(|document| document.get(id)));
            // As `af_terms::text::renamed` writes it, over the name as the
            // changes before this one leave it.
            let mut renamed_language = |id: &str, text: &str, language: Option<&str>| {
                let name = written_names.get(id).cloned().unwrap_or_else(|| {
                    let mut name = std::iter::once(&made_on)
                        .chain(documents)
                        .find_map(|document| document.get(id))
                        .and_then(|element| element.name().cloned())
                        .unwrap_or_default();
                    tag_name(&mut name, untagged_names);
                    name
                });
                let written = af_terms::text::renamed(&name, text, language).unwrap_or(name);
                let tag = written
                    .lang()
                    .filter(|tag| !tag.is_empty())
                    .map(str::to_owned);
                written_names.insert(id.to_owned(), written);
                tag
            };
            // A description is written into its value in `language`, which
            // keeps its own tag, `en-GB` for `en` (LG1); one with none, or
            // `lang=""` read as English (#1307), takes `language`.
            let described_language = |id: &str, language: &str| {
                let values = description_values(made_on.get(id));
                af_terms::text::written_index(made_on, &values, language)
                    .and_then(|index| values[index].lang().filter(|lang| !lang.is_empty()))
                    .map(str::to_owned)
                    .or_else(|| named(language))
            };
            let mut text_languages = match &step.command {
                Command::SetText {
                    element,
                    field,
                    text,
                    language,
                } => vec![match field {
                    af_gsn::commands::TextField::Identifier => None,
                    af_gsn::commands::TextField::Name => {
                        renamed_language(element, text, Some(language))
                    }
                    af_gsn::commands::TextField::Statement => described_language(element, language),
                    _ => named(language),
                }],
                Command::SetPatternText {
                    topic, language, ..
                } => vec![
                    (!matches!(
                        topic,
                        af_gsn::pattern::PatternTopic::Identifier
                            | af_gsn::pattern::PatternTopic::Version
                    ))
                    .then(|| named(language))
                    .flatten(),
                ],
                Command::SetTermText {
                    element,
                    field,
                    text,
                    language,
                } => vec![match field {
                    af_terms::edit::TermField::Name => {
                        renamed_language(element, text, Some(language))
                    }
                    af_terms::edit::TermField::Definition => described_language(element, language),
                    _ => None,
                }],
                Command::SetEvidenceLocation { language, .. } => vec![named(language)],
                // A package's description, as a statement is written (W102).
                Command::SetPackageDescription {
                    element, language, ..
                } => vec![described_language(element, language)],
                // A further description is written as a statement is (W98,
                // LG1): into its value in the language, which keeps its own
                // tag; its place is in no language.
                Command::AddDescription { language, .. } => vec![named(language)],
                // A removal's place, by the language of the text that goes
                // (#1750), which the words quote.
                Command::RemoveDescription { .. } => {
                    vec![described.as_ref().and_then(|(_, tag)| tag.clone())]
                }
                Command::SetDescriptionText {
                    element,
                    index,
                    language,
                    ..
                } => {
                    let values = af_gsn::commands::further_descriptions(made_on, element)
                        .into_iter()
                        .nth(index.wrapping_sub(1))
                        .unwrap_or_default();
                    vec![
                        af_terms::text::written_index(made_on, &values, language)
                            .and_then(|at| values[at].lang().filter(|lang| !lang.is_empty()))
                            .map(str::to_owned)
                            .or_else(|| named(language)),
                        None,
                    ]
                }
                // A name as a node's is written (LG6), in the Artifact named
                // or the only one cited, or a new one; the other
                // fields in none.
                Command::SetEvidenceArtifact {
                    evidence,
                    artifact,
                    field: af_session::ArtifactField::Name,
                    text,
                    language,
                    ..
                } => {
                    let id = artifact.clone().or_else(|| {
                        af_registers::edit::artifact_set(made_on, evidence, None)
                            .map(|artifact| artifact.id().as_str().to_owned())
                    });
                    vec![match id {
                        Some(id) => renamed_language(&id, text, language.as_deref()),
                        None => af_terms::text::renamed(
                            &sacm::model::LangString::default(),
                            text,
                            language.as_deref(),
                        )
                        .and_then(|name| {
                            name.lang().filter(|tag| !tag.is_empty()).map(str::to_owned)
                        }),
                    }]
                }
                Command::SetEvidenceArtifact { .. } => vec![None],
                Command::SetCovers { key, .. } => vec![
                    input_names
                        .get(key.trim())
                        .and_then(|(name, language)| language.clone().filter(|_| name.is_some())),
                    None,
                    None,
                ],
                Command::AddTerm {
                    definition,
                    language,
                    ..
                } => [en(), None]
                    .into_iter()
                    .chain(
                        (!definition.is_empty())
                            .then(|| language.as_deref().map_or_else(en, named)),
                    )
                    .collect(),
                // Its token is a term's text, in no language (LG7).
                Command::DeclareParameter { .. } => vec![None, en()],
                Command::UsePattern {
                    copy: Some(copy), ..
                } => vec![held_name(copy), None, None],
                Command::UsePattern { .. } => vec![pattern_language, None, None],
                Command::RemovePattern { element } => vec![held_name(element), None],
                Command::AddGlossary { language, .. } | Command::AddCategory { language, .. } => {
                    vec![language.as_deref().map_or_else(en, named)]
                }
                Command::SetCategoryName {
                    element,
                    name,
                    language,
                }
                | Command::SetGlossaryName {
                    element,
                    name,
                    language,
                }
                | Command::SetCaseName {
                    element,
                    name,
                    language,
                } => vec![renamed_language(element, name, language.as_deref())],
                Command::RenameModule { element, name } => {
                    vec![renamed_language(element, name, None)]
                }
                _ => Vec::new(),
            };
            // One for each text: a copy no document holds has none.
            text_languages.resize(texts.len(), None);
            if let Command::TagUntagged { language } = &step.command {
                for name in written_names.values_mut() {
                    tag_name(name, Some(language));
                }
                untagged_names = untagged_names.or(Some(language));
            }
            // What it names an element it adds, for a change after it.
            let added = match &step.command {
                Command::AddTerm { name, .. } => Some(
                    sacm::model::LangString::new(name).with_lang(af_terms::text::DEFAULT_LANGUAGE),
                ),
                Command::AddGlossary { name, language }
                | Command::AddCategory { name, language, .. } => Some(
                    sacm::model::LangString::new(name).with_lang(
                        language
                            .as_deref()
                            .unwrap_or(af_terms::text::DEFAULT_LANGUAGE),
                    ),
                ),
                Command::AddModule { name, .. }
                | Command::AddModuleInside { name, .. }
                | Command::AddContractModule { name, .. }
                | Command::AddAcp {
                    kind: af_gsn::commands::AcpKind::Argument,
                    package_name: name,
                    ..
                } => Some(sacm::model::LangString::new(name)),
                _ => None,
            };
            if let Some(name) = added {
                for id in &step.created {
                    written_names.insert(id.clone(), name.clone());
                }
            }
            let artifact_field = match &step.command {
                Command::SetEvidenceArtifact { field, .. } => Some(match field {
                    af_session::ArtifactField::Name => crate::contract::ArtifactField::Name,
                    af_session::ArtifactField::Version => crate::contract::ArtifactField::Version,
                    af_session::ArtifactField::Date => crate::contract::ArtifactField::Date,
                    af_session::ArtifactField::Owner => crate::contract::ArtifactField::Owner,
                    af_session::ArtifactField::Status => crate::contract::ArtifactField::Status,
                }),
                _ => None,
            };
            // The relationship of a line, in the case before the proposal or
            // made by an earlier change of it.
            let is_line = |id: &str| {
                std::iter::once(&made_on)
                    .chain(documents)
                    .find_map(|document| document.get(id))
                    .is_some_and(|element| {
                        element
                            .kind()
                            .is_a(sacm::model::AbstractClass::AssertedRelationship)
                    })
            };
            let replaced = match &step.command {
                Command::SetText {
                    element,
                    field: af_gsn::commands::TextField::Statement,
                    language,
                    ..
                } if is_line(element) => {
                    let values = af_gsn::commands::text_values(
                        made_on,
                        element,
                        af_gsn::commands::TextField::Statement,
                    );
                    af_terms::text::written_index(made_on, &values, language)
                        .and_then(|index| values[index].content())
                        .filter(|text| !text.is_empty())
                        .map(str::to_owned)
                }
                _ => described.map(|(text, _)| text),
            };
            ProposalChange {
                replaced,
                command,
                kind,
                field,
                pattern_topic,
                artifact_field,
                multiplicity,
                as_context: matches!(
                    &step.command,
                    Command::AddAway {
                        as_context: true,
                        ..
                    } | Command::AddModuleReference {
                        as_context: true,
                        ..
                    } | Command::Connect {
                        as_context: Some(true),
                        ..
                    } | Command::ConnectChild {
                        as_context: Some(true),
                        ..
                    }
                ),
                // The case's own package is in the case before the proposal:
                // no change makes one. A package an earlier change makes is a
                // module or a contract module.
                the_case: match &step.command {
                    Command::SetPackageDescription { element, .. } => made_on
                        .get(element)
                        .is_some_and(af_gsn::commands::is_the_case),
                    _ => false,
                },
                texts,
                text_languages,
                // An add names its parent alone, not the package a top-level
                // Goal goes into: the change in words needs only the node.
                // So does a pattern's use, the Goal it is used on (none for
                // a new top-level Goal).
                elements: match &step.command {
                    Command::Add { parent, .. } => parent.iter().cloned().map(element).collect(),
                    Command::UsePattern { goal, .. } => goal.iter().cloned().map(element).collect(),
                    // A new term names its categories, not the glossary (#1657).
                    Command::AddTerm { categories, .. } => {
                        categories.iter().cloned().map(element).collect()
                    }
                    // A line by its relationship, then the node its lines
                    // leave (its Strategy, or else its conclusion) and its
                    // premises, as a refusal names it, from the first of
                    // the documents that holds it (#940).
                    // A line's description set (W109) is named so too.
                    Command::ClearDeclaration { relationship }
                    | Command::SetText {
                        element: relationship,
                        field: af_gsn::commands::TextField::Statement,
                        ..
                    } if matches!(step.command, Command::ClearDeclaration { .. })
                        || is_line(relationship) =>
                    {
                        let ends = documents
                            .iter()
                            .find_map(|document| {
                                let line = document.get(relationship)?;
                                let from = line.reasoning().or(line.target())?;
                                Some(
                                    std::iter::once(from.as_str().to_owned())
                                        .chain(
                                            line.sources()
                                                .iter()
                                                .map(|source| source.as_str().to_owned()),
                                        )
                                        .collect::<Vec<_>>(),
                                )
                            })
                            .unwrap_or_default();
                        std::iter::once(relationship.clone())
                            .chain(ends)
                            .map(element)
                            .collect()
                    }
                    command => command.ids().into_iter().map(element).collect(),
                },
                created: match &step.command {
                    // An owner or a status given for the first time makes a
                    // tagged value, last (W112): that is a label of the
                    // Artifact, not a new thing to say.
                    Command::SetEvidenceArtifact {
                        field: af_session::ArtifactField::Owner | af_session::ArtifactField::Status,
                        ..
                    } => {
                        let mut made = step.created.clone();
                        made.pop();
                        made
                    }
                    _ => step.created.clone(),
                },
                pattern_values: match &step.command {
                    Command::UsePattern { values, .. } | Command::Instantiate { values, .. } => {
                        values.iter().map(value_given).collect()
                    }
                    _ => Vec::new(),
                },
                pattern_instances: match &step.command {
                    Command::UsePattern { balls, .. } | Command::Instantiate { balls, .. } => balls
                        .iter()
                        .flat_map(|ball| match ball {
                            af_session::PatternBall::Many { instances, .. } => instances
                                .iter()
                                .map(|instance| instance.iter().map(value_given).collect())
                                .collect(),
                            af_session::PatternBall::Optional { .. } => Vec::new(),
                        })
                        .collect(),
                    _ => Vec::new(),
                },
            }
        })
        .collect();
    ReviewProposal {
        id: proposal.id.clone(),
        answers: proposal.answers.clone(),
        changes,
        by: proposal.by.clone(),
        client: proposal.client.clone(),
        made_at: proposal.made_at,
        edited_at: proposal.edited_at,
        status: match &proposal.status {
            af_review::ProposalStatus::Open => ProposalStatus::Open,
            af_review::ProposalStatus::Accepted { at, by, revision } => ProposalStatus::Accepted {
                at: *at,
                by: by.clone(),
                revision: *revision,
            },
            af_review::ProposalStatus::Rejected { at, by, note } => ProposalStatus::Rejected {
                at: *at,
                by: by.clone(),
                note: note.clone(),
            },
        },
        state: match state {
            af_review::ProposalState::Current => ProposalState::Current,
            af_review::ProposalState::Stale => ProposalState::Stale,
        },
        checking: false,
        // Worked out by the caller, which has the session.
        reopens: false,
        // A reason only while it holds: undone back to the case it was
        // made against, the proposal is current again (PP2).
        held: proposal
            .held
            .as_ref()
            .filter(|_| {
                state == af_review::ProposalState::Stale
                    && proposal.status == af_review::ProposalStatus::Open
            })
            .map(|held| crate::contract::ProposalHeld {
                code: held.code.clone(),
                arguments: held.arguments.clone(),
            }),
        renamed: proposal
            .renamed
            .iter()
            .map(|pair| crate::contract::ProposalRenamed {
                was: pair.was.clone(),
                is: pair.is.clone(),
                was_identifier: pair.was_identifier.clone(),
                is_identifier: pair.is_identifier.clone(),
            })
            .collect(),
        after: proposal.after.clone(),
        chain: Vec::new(),
        built_on_it: Vec::new(),
        // Read in the interface language by the caller (`proposed_pattern`).
        pattern: None,
        why: proposal.why.clone(),
    }
}

/// The contract table (CA14) as the contract gives it, at `revision`.
pub(crate) fn contract_table(
    table: af_gsn::contract_table::ContractTable,
    revision: u32,
) -> crate::contract::ContractTable {
    use crate::contract::{
        ContractTable, ContractTableElement, ContractTableHeld, ContractTableMatch,
        ContractTableModule, ContractTableParticipant, ContractTableReference,
    };
    use af_gsn::contract_table::{Cited, ModuleAt};
    let module = |module: ModuleAt| ContractTableModule {
        id: module.id,
        identifier: module.identifier,
    };
    let element = |cited: Cited| ContractTableElement {
        away: cited.away,
        held: cited.held,
        element: cited.element,
        kind: node_kind(cited.kind),
        identifier: cited.identifier,
        name: cited.name,
        statement: cited.statement,
        name_language: cited.name_language,
        statement_language: cited.statement_language,
        module: module(cited.module),
        declared: module(cited.declared),
    };
    ContractTable {
        revision,
        contract: table.contract,
        identifier: table.identifier,
        participants: table
            .participants
            .into_iter()
            .map(|participant| ContractTableParticipant {
                id: participant.id,
                identifier: participant.identifier,
                interface: participant.interface,
                module: participant.module.map(module),
            })
            .collect(),
        matched: table
            .matched
            .into_iter()
            .map(|row| ContractTableMatch {
                required: element(row.required),
                addressed: row.addressed.map(element),
            })
            .collect(),
        consistent: table
            .consistent
            .into_iter()
            .map(|row| ContractTableHeld {
                element: element(row.element),
                of: row.of.into_iter().map(element).collect(),
            })
            .collect(),
        references: table
            .cross_references
            .into_iter()
            .map(|row| ContractTableReference {
                element: element(row.element),
                referenced_from: module(row.referenced_from),
                published: row.published,
            })
            .collect(),
    }
}

/// What Use pattern… asks of a pattern (TP11), for the interface.
pub(crate) fn pattern_form(form: af_gsn::commands::PatternForm) -> crate::contract::PatternForm {
    let parameter = |parameter: af_gsn::commands::FormParameter| crate::contract::FormParameter {
        token: parameter.token,
        definition: parameter.definition,
        definition_language: parameter.definition_language,
    };
    crate::contract::PatternForm {
        name: form.name,
        identifier: form.identifier,
        version: form.version,
        intent: form.intent,
        applicability: form.applicability,
        consequences: form.consequences,
        name_language: form.name_language,
        intent_language: form.intent_language,
        applicability_language: form.applicability_language,
        consequences_language: form.consequences_language,
        top: form.top,
        top_statement: form.top_statement,
        top_statement_language: form.top_statement_language,
        parameters: form.parameters.into_iter().map(parameter).collect(),
        balls: form
            .balls
            .into_iter()
            .map(|ball| crate::contract::FormBall {
                element: ball.element,
                identifier: ball.identifier,
                kind: multiplicity_kind(ball.kind),
                statement: ball.statement,
                statement_language: ball.statement_language,
                label: ball.label,
                label_language: ball.label_language,
                parameters: ball.parameters.into_iter().map(parameter).collect(),
                within: ball.within,
                alternative: ball.alternative,
                choice: ball.choice,
            })
            .collect(),
        choices: form
            .choices
            .into_iter()
            .map(|choice| crate::contract::FormChoice {
                element: choice.element,
                goal: choice.goal,
                label: choice.label,
                label_language: choice.label_language,
                bound: choice.bound,
                alternatives: choice
                    .alternatives
                    .into_iter()
                    .map(|each| crate::contract::FormAlternative {
                        element: each.element,
                        identifier: each.identifier,
                        statement: each.statement,
                        statement_language: each.statement_language,
                    })
                    .collect(),
                within: choice.within,
                alternative: choice.alternative,
            })
            .collect(),
    }
}

/// A choice's answer in a use, as the session records it (T9).
pub(crate) fn pattern_choice(choice: &crate::contract::PatternChoice) -> af_session::PatternChoice {
    af_session::PatternChoice {
        element: choice.element.clone(),
        within: choice.within.iter().map(|row| *row as usize).collect(),
        chosen: choice.chosen.clone(),
    }
}

/// A parameter's value in a use, as the session records it.
pub(crate) fn pattern_value(value: &crate::contract::PatternValue) -> af_session::PatternValue {
    af_session::PatternValue {
        token: value.token.clone(),
        value: value.value.clone(),
    }
}

/// A ball's answer in a use, as the session records it.
pub(crate) fn pattern_ball(ball: &crate::contract::PatternBall) -> af_session::PatternBall {
    match ball {
        crate::contract::PatternBall::Many {
            element,
            within,
            instances,
        } => af_session::PatternBall::Many {
            element: element.clone(),
            within: within.iter().map(|row| *row as usize).collect(),
            instances: instances
                .iter()
                .map(|row| row.iter().map(pattern_value).collect())
                .collect(),
        },
        crate::contract::PatternBall::Optional {
            element,
            within,
            included,
        } => af_session::PatternBall::Optional {
            element: element.clone(),
            within: within.iter().map(|row| *row as usize).collect(),
            included: *included,
        },
    }
}

/// The name and version of the pattern whose copy in the case is the
/// pattern package `id` (R35), read from the first of `documents` that
/// holds it, each empty where it has none: what a proposal that removes it
/// says (W82).
fn copy_names(
    documents: &[&sacm::model::Document],
    id: &str,
    used_in: Option<&str>,
) -> Vec<String> {
    use af_gsn::pattern::{PatternTopic, root_text};
    // A use names the pattern as its file would, in the use's language:
    // its name, identifier and version; a removal, its name and version.
    let language = used_in.unwrap_or(af_terms::text::DEFAULT_LANGUAGE);
    let topics: &[PatternTopic] = if used_in.is_some() {
        &[
            PatternTopic::Name,
            PatternTopic::Identifier,
            PatternTopic::Version,
        ]
    } else {
        &[PatternTopic::Name, PatternTopic::Version]
    };
    documents
        .iter()
        .find_map(|document| {
            let package = document.get(id)?;
            Some(
                topics
                    .iter()
                    .copied()
                    .map(|topic| root_text(document, package, topic, language).unwrap_or_default())
                    .collect(),
            )
        })
        .unwrap_or_default()
}

/// A value a use gives a parameter, as the contract says it.
fn value_given(value: &af_session::PatternValue) -> crate::contract::PatternValue {
    crate::contract::PatternValue {
        token: value.token.clone(),
        value: value.value.clone(),
    }
}

/// What [`pattern_names`] reads of a pattern file: its names, and the
/// name's language.
type Named = (Vec<String>, Option<String>);

/// What the conversions of the review read of pattern files, by language,
/// then text: a pattern file read once for its text and language, not again
/// at every conversion. What one conversion did not ask for, a text the
/// review no longer holds, is dropped at its end ([`Self::settle`]).
struct Asked<V> {
    /// What the last conversion asked for, by language, then text.
    kept: std::collections::HashMap<String, std::collections::HashMap<String, V>>,
    /// What this conversion has asked for so far, read or taken from `kept`.
    asked: std::collections::HashMap<String, std::collections::HashMap<String, V>>,
}

impl<V> Default for Asked<V> {
    fn default() -> Self {
        Self {
            kept: std::collections::HashMap::new(),
            asked: std::collections::HashMap::new(),
        }
    }
}

impl<V: Clone> Asked<V> {
    /// What `read` makes of `text` in `language`, read only if neither this
    /// conversion nor the last asked for it.
    fn get(&mut self, text: &str, language: &str, read: impl FnOnce(&str, &str) -> V) -> V {
        if let Some(value) = self.asked.get(language).and_then(|by| by.get(text)) {
            return value.clone();
        }
        let (text, value) = self
            .kept
            .get_mut(language)
            .and_then(|by| by.remove_entry(text))
            .unwrap_or_else(|| (text.to_owned(), read(text, language)));
        self.asked
            .entry(language.to_owned())
            .or_default()
            .insert(text, value.clone());
        value
    }

    /// Ends a conversion of the review: only what it asked for is kept.
    fn settle(&mut self) {
        self.kept = std::mem::take(&mut self.asked);
    }
}

/// What the review's proposals read of the pattern files they hold: the
/// names of the patterns its proposed uses name (#885), and what each new
/// pattern proposed says of itself (#1351). Each pattern file is read once
/// for its text and language, kept while the review asks for it.
#[derive(Default)]
pub(crate) struct PatternFiles {
    /// The names of the patterns proposed uses name.
    names: Asked<Named>,
    /// What each new pattern proposed says of itself.
    proposed: Asked<crate::contract::ProposedPattern>,
}

impl PatternFiles {
    /// [`pattern_names`] of `text` in `language`, read only if neither
    /// this conversion nor the last asked for it.
    pub(crate) fn names(&mut self, text: &str, language: &str) -> Named {
        // As before: read at every conversion.
        #[cfg(test)]
        if crate::reference::searching() {
            return pattern_names(text, language);
        }
        self.names.get(text, language, pattern_names)
    }

    /// What the new pattern `proposal` proposes says of itself, its texts
    /// read in `language` ([`proposed_pattern`]), read only if neither this
    /// conversion nor the last asked for it; `None` for a proposal of
    /// changes.
    pub(crate) fn proposed(
        &mut self,
        proposal: &af_review::Proposal,
        language: &str,
    ) -> Option<crate::contract::ProposedPattern> {
        let text = proposal.pattern.as_deref()?;
        // As before: read at every conversion.
        #[cfg(test)]
        if crate::reference::searching() {
            return Some(proposed_pattern(text, language));
        }
        Some(self.proposed.get(text, language, proposed_pattern))
    }

    /// Ends a conversion of the review: only what it asked for is kept.
    pub(crate) fn settle(&mut self) {
        self.names.settle();
        self.proposed.settle();
    }
}

#[cfg(test)]
thread_local! {
    /// How many pattern files [`pattern_names`] and [`proposed_pattern`]
    /// have read on this thread.
    pub(crate) static PATTERN_FILES_READ: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// The pattern file text `text` read strictly; `None` for one that does not
/// read, or whose ids would take too much to keep (FL2).
fn read_text(text: &str) -> Option<sacm::xmi::ReadOutput> {
    use sacm::xmi::{self, Mode, ReadOptions};
    if af_gsn::lines::ids(text.as_bytes()) > af_gsn::lines::IDS_MAX {
        return None;
    }
    xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .ok()
}

/// The name, identifier and version of the pattern whose file text is
/// `text`, each empty where it has none or does not read; and the name's
/// language, the value shown (#1190).
fn pattern_names(text: &str, language: &str) -> Named {
    use af_gsn::pattern::{PatternTopic, pattern_text};
    #[cfg(test)]
    PATTERN_FILES_READ.with(|read| read.set(read.get() + 1));
    let read = read_text(text);
    let names = [
        PatternTopic::Name,
        PatternTopic::Identifier,
        PatternTopic::Version,
    ]
    .into_iter()
    .map(|topic| {
        read.as_ref()
            .and_then(|read| pattern_text(read.document(), topic, language))
            .unwrap_or_default()
    })
    .collect();
    let name_language = read.as_ref().and_then(|read| {
        af_gsn::pattern::topic_language(read.document(), PatternTopic::Name, language)
    });
    (names, name_language)
}

/// What the new pattern whose file text is `text` says of itself (TP18 b;
/// T8), its texts read in `language`.
fn proposed_pattern(text: &str, language: &str) -> crate::contract::ProposedPattern {
    #[cfg(test)]
    PATTERN_FILES_READ.with(|read| read.set(read.get() + 1));
    let read = read_text(text);
    let file = read
        .as_ref()
        .and_then(|read| af_gsn::pattern::pattern(read.document(), language));
    let topic_language = |topic| {
        read.as_ref()
            .and_then(|read| af_gsn::pattern::topic_language(read.document(), topic, language))
    };
    crate::contract::ProposedPattern {
        name_language: topic_language(af_gsn::pattern::PatternTopic::Name),
        intent_language: topic_language(af_gsn::pattern::PatternTopic::Intent),
        intent: file
            .as_ref()
            .and_then(|file| file.text(af_gsn::pattern::PatternTopic::Intent))
            .map(str::to_owned),
        name: file.as_ref().and_then(|file| file.name.clone()),
        identifier: file.as_ref().and_then(|file| file.identifier.clone()),
        version: file.and_then(|file| file.version),
    }
}

/// A symbol of the legend (#1320), in the contract's form.
pub(crate) fn legend_symbol(symbol: af_layout::legend::Symbol) -> crate::contract::LegendSymbol {
    use crate::contract::LegendSymbol as L;
    use af_layout::legend::Symbol as S;
    match symbol {
        S::Goal => L::Goal,
        S::Strategy => L::Strategy,
        S::Solution => L::Solution,
        S::Context => L::Context,
        S::Assumption => L::Assumption,
        S::Justification => L::Justification,
        S::Neutral => L::Neutral,
        S::SupportedBy => L::SupportedBy,
        S::InContextOf => L::InContextOf,
        S::NeutralRelationship => L::NeutralRelationship,
        S::Undeveloped => L::Undeveloped,
        S::Uninstantiated => L::Uninstantiated,
        S::Multiplicity => L::Multiplicity,
        S::Optionality => L::Optionality,
        S::Choice => L::Choice,
        S::AwayGoal => L::AwayGoal,
        S::AwaySolution => L::AwaySolution,
        S::AwayContext => L::AwayContext,
        S::AwayAssumption => L::AwayAssumption,
        S::AwayJustification => L::AwayJustification,
        S::ModuleReference => L::ModuleReference,
        S::ContractReference => L::ContractReference,
        S::Public => L::Public,
        S::SupportedByContract => L::SupportedByContract,
        S::Module => L::Module,
        S::ContractModule => L::ContractModule,
        S::InterfaceConnector => L::InterfaceConnector,
        S::ModuleSupportedBy => L::ModuleSupportedBy,
        S::ModuleInContextOf => L::ModuleInContextOf,
        S::ModuleComposite => L::ModuleComposite,
        S::ModuleBothWays => L::ModuleBothWays,
        S::AssuranceClaimPoint => L::AssuranceClaimPoint,
        S::Challenge => L::Challenge,
        S::Defeated => L::Defeated,
    }
}

/// A heading of the legend (#1320), in the contract's form.
pub(crate) fn legend_group(group: af_layout::legend::Group) -> crate::contract::LegendGroup {
    use crate::contract::LegendGroup as L;
    use af_layout::legend::Group as G;
    match group {
        G::Elements => L::Elements,
        G::Relationships => L::Relationships,
        G::Decorators => L::Decorators,
        G::Modules => L::Modules,
        G::Architecture => L::Architecture,
        G::Confidence => L::Confidence,
    }
}

/// The contract's [`crate::contract::WhenHeld`] as the edit takes it.
pub(crate) fn when_held(when_held: crate::contract::WhenHeld) -> af_terms::text::WhenHeld {
    match when_held {
        crate::contract::WhenHeld::Refuse => af_terms::text::WhenHeld::Refuse,
        crate::contract::WhenHeld::Swap => af_terms::text::WhenHeld::Swap,
        crate::contract::WhenHeld::Replace => af_terms::text::WhenHeld::Replace,
    }
}

/// The input `document` has for the key `key` (V37).
fn held_input(document: &sacm::model::Document, key: &str) -> Option<af_registers::covers::Input> {
    af_registers::covers::inputs(document)
        .into_iter()
        .find(|input| input.key == key.trim())
}

/// How a challenge ended, as the contract has it.
pub(crate) fn challenge_outcome(outcome: &af_review::Outcome) -> crate::contract::ChallengeOutcome {
    use crate::contract::ChallengeOutcome;
    match outcome {
        af_review::Outcome::Fixed { .. } => ChallengeOutcome::Fixed,
        af_review::Outcome::Refuted { .. } => ChallengeOutcome::Refuted,
        af_review::Outcome::Recorded { .. } => ChallengeOutcome::Recorded,
        af_review::Outcome::NoLongerApplies => ChallengeOutcome::NoLongerApplies,
    }
}

#[cfg(test)]
mod tests {
    use super::line_identifier;

    /// #1770: a line that points back at one being named, or is nested too
    /// deep, is named by its SACM id, however many lines the file nests.
    #[test]
    fn issue_1770_lines_nested_without_end_are_named_in_short() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/sacm/challenges.sacm.xmi"
        );
        let bytes = std::fs::read(file).expect("setup");
        let read =
            sacm::xmi::read(&bytes, &sacm::xmi::ReadOptions::default()).expect("setup: read");
        let mut view = af_gsn::view::view(read.document(), "en");
        let edge = view.edges[0].clone();
        let upper = view
            .nodes
            .iter()
            .find(|node| node.id == edge.from)
            .expect("setup")
            .shown_identifier();
        let line = |at: usize, to: usize| af_gsn::view::Edge {
            relationship: format!("r{at}"),
            to: format!("r{to}"),
            to_relationship: true,
            ..edge.clone()
        };
        view.edges = vec![line(0, 1), line(1, 0)];
        assert_eq!(
            line_identifier(&view, "r0"),
            Some(format!("{upper} – ({upper} – (r0))"))
        );
        view.edges = (0..20_000).map(|at| line(at, at + 1)).collect();
        assert_eq!(
            line_identifier(&view, "r0"),
            Some(format!(
                "{upper} – ({upper} – ({upper} – ({upper} – (r4))))"
            ))
        );
    }
}
