//! Which repairs a GSN problem has (F1 and F4 of
//! `docs/roadmap/milestone-2-repair.md`).
//!
//! A repair is an edit the editor already makes, chosen by the rule the
//! argument breaks: joining an element as context (W27), removing a line
//! (W37), clearing the undeveloped mark (W26), renumbering a shared
//! identifier (W38), making a Strategy at an end the reasoning of its
//! relationship (W39), marking a node uninstantiated (W54) or removing a
//! hollow ball's label (W55) in a pattern file, and in a case removing a
//! ball (W55) or a label alone (W56), which add no notation (W65). [`repairs`] lists those a
//! finding has, each with why it cannot be made here, so the problem list
//! can offer those that can, and say why when none can. Nothing is changed.
//!
//! A line's removal is checked here by its plan alone (`line_removable`),
//! not by making it on a copy: the list is derived at every revision, and a
//! copy per line would cost one document per line. Whether the result keeps
//! every node's kind (AF-EDIT-037) is found when the repair is asked for.

use std::collections::HashSet;

use sacm::model::Document;

use super::{
    Line, Refusal, balls, label_removal, line_removable, renumbering, repairable, strategy_fold,
    undeveloped_change, uninstantiated_change,
};
use crate::view::{EdgeKind, MultiplicityKind, View};
use crate::wellformed::{Finding, Rule};

/// One repair of a problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repair {
    /// Join `element`, which `relationship` joins by a support line, as
    /// context in its place (W27).
    MakeContext {
        element: String,
        relationship: String,
    },
    /// Remove the line from `from` to `to` of `relationship` (W37), or why
    /// it cannot be removed.
    RemoveLine {
        relationship: String,
        from: String,
        to: String,
        refusal: Option<Refusal>,
    },
    /// Clear the undeveloped mark of the Goal `element` (W26), or why it
    /// cannot be cleared.
    ClearUndeveloped {
        element: String,
        refusal: Option<Refusal>,
    },
    /// Renumber `nodes`, which share one identifier, the first keeping it
    /// (W38): `given` is each other node with the identifier it would get,
    /// or why they cannot be renumbered.
    Renumber {
        nodes: Vec<String>,
        given: Vec<(String, String)>,
        refusal: Option<Refusal>,
    },
    /// Make the Strategy `strategy` the reasoning of the one relationship
    /// above it, which supports `goal` (W39), or why it cannot be.
    FoldStrategy {
        strategy: String,
        goal: Option<String>,
        refusal: Option<Refusal>,
    },
    /// Mark the node `element`, below a ball, uninstantiated (W54), or why
    /// it cannot be marked (pattern plan PT6).
    MarkUninstantiated {
        element: String,
        refusal: Option<Refusal>,
    },
    /// Remove the label of the hollow ball on the line from `from` to `to`
    /// of `relationship`: the ball set to a hollow one again, which takes no
    /// label (W55), or why it cannot be. `marks`: setting it marks `to`
    /// uninstantiated too, which it is not yet (PT6, [`Balls::marks`]). The
    /// pattern editor's repair of AF-GSN-013.
    RemoveLabel {
        relationship: String,
        from: String,
        to: String,
        marks: bool,
        refusal: Option<Refusal>,
    },
    /// Remove the ball on the line from `from` to `to` of `relationship`,
    /// with its label (W55, None), the node's mark left as it is, or why it
    /// cannot be: AF-GSN-012's repair in a case, which adds no notation
    /// (W65, TP20). `labelled`: a label goes with it.
    RemoveBall {
        relationship: String,
        from: String,
        to: String,
        labelled: bool,
        refusal: Option<Refusal>,
    },
    /// Remove the label of the ball on the line into `element`, alone: the
    /// ball and the node's mark left as the file has them (W56 with an empty
    /// text), or why it cannot be. AF-GSN-013's repair in a case (W65, TP20).
    ClearLabel {
        element: String,
        refusal: Option<Refusal>,
    },
}

/// The repairs of `finding`, where `view` is the view of `document` the
/// finding was made of (`wellformed::check`), in the order they are offered.
/// Empty for a Strategy with no Goal (AF-GSN-008), which has none: the file
/// does not say which Goal it reasons for; and for pattern notation
/// (AF-GSN-011), which instantiating would repair, and no command does yet
/// (pattern plan PT13). A ball on a concrete node (AF-GSN-012) and a label on
/// a hollow ball (AF-GSN-013) are repaired in a pattern file by adding the
/// notation they lack, and in a case by removing what is wrong, the ball or
/// the label alone, as a case adds no notation (W65, TP20).
pub fn repairs(document: &Document, view: &View, finding: &Finding) -> Vec<Repair> {
    let pattern = crate::pattern::is_pattern(document);
    let line = || match (finding.relationship.as_deref(), finding.nodes.as_slice()) {
        (Some(relationship), [from, to]) => {
            Some(remove_line(document, view, relationship, from, to))
        }
        _ => None,
    };
    match finding.rule {
        // F1: the user chooses which line of the cycle goes.
        // Only a line whose removal breaks the circle: one where another
        // circle through the same nodes would leave the problem as it was is
        // no repair of it.
        Rule::Cycle => {
            let members: HashSet<&str> = finding.nodes.iter().map(String::as_str).collect();
            let mut seen: HashSet<(&str, &str, &str)> = HashSet::new();
            let lines: Vec<(&str, &str, &str)> = view
                .edges
                .iter()
                .filter(|edge| {
                    edge.kind == EdgeKind::SupportedBy
                        && !edge.to_relationship
                        && members.contains(edge.from.as_str())
                        && members.contains(edge.to.as_str())
                        && seen.insert((&edge.relationship, &edge.from, &edge.to))
                })
                .map(|edge| {
                    (
                        edge.relationship.as_str(),
                        edge.from.as_str(),
                        edge.to.as_str(),
                    )
                })
                .collect();
            lines
                .iter()
                .filter(|line| !circle_without(&members, &lines, **line))
                .map(|(relationship, from, to)| remove_line(document, view, relationship, from, to))
                .collect()
        }
        Rule::LeafSupported
        | Rule::LeafHasContext
        | Rule::NotContextual
        | Rule::StrategySupportedByNonGoal => line().into_iter().collect(),
        // W27 where it can be made; under a Strategy, which W27 does not
        // repair (U7), and wherever else it cannot, the line goes.
        Rule::ContextualSupports => {
            let joined = finding.relationship.as_deref().and_then(|relationship| {
                finding
                    .nodes
                    .iter()
                    .find(|node| repairable(document, view, node, relationship).is_ok())
                    .map(|element| Repair::MakeContext {
                        element: element.clone(),
                        relationship: relationship.to_owned(),
                    })
            });
            match joined {
                Some(repair) => vec![repair],
                None => line().into_iter().collect(),
            }
        }
        Rule::UndevelopedSupported => finding
            .nodes
            .first()
            .map(|element| Repair::ClearUndeveloped {
                element: element.clone(),
                refusal: undeveloped_change(document, view, element, false).err(),
            })
            .into_iter()
            .collect(),
        Rule::DuplicateIdentifier => {
            let (given, refusal) = match renumbering(document, view, &finding.nodes) {
                Ok(given) => (given, None),
                Err(refusal) => (Vec::new(), Some(refusal)),
            };
            vec![Repair::Renumber {
                nodes: finding.nodes.clone(),
                given,
                refusal,
            }]
        }
        // W39: each Strategy the relationship has at an end.
        Rule::StrategyAtEnd => finding
            .nodes
            .iter()
            .map(|strategy| match strategy_fold(document, view, strategy) {
                Ok(fold) => Repair::FoldStrategy {
                    strategy: strategy.clone(),
                    goal: Some(fold.goal),
                    refusal: None,
                },
                Err(refusal) => Repair::FoldStrategy {
                    strategy: strategy.clone(),
                    goal: None,
                    refusal: Some(refusal),
                },
            })
            .collect(),
        Rule::StrategyUnsupported | Rule::PatternNotation => Vec::new(),
        // W65 (TP20): in a case, the ball goes, with its label.
        Rule::BallOnInstantiated if !pattern => {
            match (finding.relationship.as_deref(), finding.nodes.as_slice()) {
                (Some(relationship), [from, to]) => {
                    let line = Line {
                        relationship,
                        from,
                        to,
                    };
                    let (labelled, refusal) = match balls(document, view, line) {
                        Ok(balls) => (balls.labelled, None),
                        Err(refusal) => (false, Some(refusal)),
                    };
                    vec![Repair::RemoveBall {
                        relationship: relationship.to_owned(),
                        from: from.clone(),
                        to: to.clone(),
                        labelled,
                        refusal,
                    }]
                }
                _ => Vec::new(),
            }
        }
        // W65 (TP20): in a case, the label alone goes.
        Rule::LabelOnHollowBall if !pattern => finding
            .nodes
            .get(1)
            .map(|element| Repair::ClearLabel {
                element: element.clone(),
                refusal: label_removal(document, view, element).err(),
            })
            .into_iter()
            .collect(),
        // PT6: the element below a ball is uninstantiated.
        Rule::BallOnInstantiated => finding
            .nodes
            .get(1)
            .map(|element| Repair::MarkUninstantiated {
                element: element.clone(),
                refusal: uninstantiated_change(document, view, element, true).err(),
            })
            .into_iter()
            .collect(),
        // W55: a hollow ball set again drops the label it cannot take.
        Rule::LabelOnHollowBall => {
            match (finding.relationship.as_deref(), finding.nodes.as_slice()) {
                (Some(relationship), [from, to]) => {
                    let line = Line {
                        relationship,
                        from,
                        to,
                    };
                    let (marks, refusal) = match balls(document, view, line) {
                        Ok(balls) => (
                            balls.marks,
                            balls
                                .choices
                                .iter()
                                .find(|(kind, _)| *kind == Some(MultiplicityKind::Optional))
                                .and_then(|(_, refusal)| *refusal),
                        ),
                        Err(refusal) => (false, Some(refusal)),
                    };
                    vec![Repair::RemoveLabel {
                        relationship: relationship.to_owned(),
                        from: from.clone(),
                        to: to.clone(),
                        marks,
                        refusal,
                    }]
                }
                _ => Vec::new(),
            }
        }
    }
}

fn remove_line(
    document: &Document,
    view: &View,
    relationship: &str,
    from: &str,
    to: &str,
) -> Repair {
    let line = Line {
        relationship,
        from,
        to,
    };
    Repair::RemoveLine {
        relationship: relationship.to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
        refusal: line_removable(document, view, line).err(),
    }
}

/// Whether `members` still support each other in a circle without `gone`,
/// one of `lines`: every member reaches every other by the lines left. A
/// single member is a circle only by a line from it to itself.
fn circle_without(
    members: &HashSet<&str>,
    lines: &[(&str, &str, &str)],
    gone: (&str, &str, &str),
) -> bool {
    let left: Vec<(&str, &str)> = lines
        .iter()
        .filter(|line| **line != gone)
        .map(|(_, from, to)| (*from, *to))
        .collect();
    if members.len() == 1 {
        return left.iter().any(|(from, to)| from == to);
    }
    let Some(start) = members.iter().next() else {
        return false;
    };
    let reach = |forward: bool| {
        let mut reached: HashSet<&str> = HashSet::from([*start]);
        let mut queue = vec![*start];
        while let Some(at) = queue.pop() {
            for (from, to) in &left {
                let (here, next) = if forward { (*from, *to) } else { (*to, *from) };
                if here == at && reached.insert(next) {
                    queue.push(next);
                }
            }
        }
        reached
    };
    let all = |reached: HashSet<&str>| members.iter().all(|member| reached.contains(member));
    all(reach(true)) && all(reach(false))
}
