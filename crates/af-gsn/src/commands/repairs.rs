//! Which repairs a GSN problem has (F1 and F4 of
//! `docs/roadmap/milestone-2-repair.md`).
//!
//! A repair is an edit the editor already makes, chosen by the rule the
//! argument breaks: joining an element as context (W27), removing a line
//! (W37), clearing the undeveloped mark (W26), renumbering a shared
//! identifier (W38), making a Strategy at an end the reasoning of its
//! relationship (W39), marking a node uninstantiated (W54) or removing a
//! hollow ball's label (W55) in a pattern file, and in a case removing a
//! ball (W55) or a label alone (W56), which add no notation (W65), and
//! clearing an away element's own text (W95), and removing an away element
//! joined to nothing (W18, #1324). [`repairs`] lists those a
//! finding has, each with why it cannot be made here, so the problem list
//! can offer those that can, and say why when none can. Nothing is changed.
//!
//! A line's removal is checked here as its command checks it
//! (`line_removable`), so one the command would refuse is shown with its
//! refusal rather than offered and refused (#1365): by its plan, and by
//! whether the result draws every node as it is (AF-EDIT-037, and
//! AF-EDIT-015 for one no longer drawn or newly drawn). That is decided
//! from the view where it is certain, which it is for nearly every line,
//! since the list is derived at every revision (H4); only a removal that
//! may change what R16 or R17 draw, or an `ArtifactReference` the view
//! cannot decide, is made on a copy.

use std::collections::{HashMap, HashSet};

use sacm::model::Document;

use super::renumber::Numbering;
use super::{
    Line, Refusal, balls, label_removal, line_removable, repair_described, strategy_fold,
    undeveloped_change, uninstantiated_change,
};
use crate::view::{EdgeKind, MultiplicityKind, NodeKind, View};
use crate::wellformed::{Finding, Rule};

/// One repair of a problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repair {
    /// Join `element`, which `relationship` joins by a support line, as
    /// context in its place (W27). `described`: `relationship`, when it
    /// stays without `element` and keeps its description, written for the
    /// premises it had (W25, #944).
    MakeContext {
        element: String,
        relationship: String,
        described: Vec<String>,
    },
    /// Remove the line from `from` to `to` of `relationship` (W37), or why
    /// it cannot be removed.
    RemoveLine {
        relationship: String,
        from: String,
        to: String,
        refusal: Option<Refusal>,
        /// With [`Refusal::Entangled`], the line it is refused for and what
        /// it holds (#940).
        held: Option<super::HeldLine>,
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
    /// uninstantiated too, which it is not yet (PT6, [`Balls::marks`](super::Balls::marks)). The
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
    /// (W65, TP20). `labelled`: a label goes with it. `unmarks`: on a
    /// choice, its mark goes too, as nothing else needs it (W91,
    /// [`Balls::unmarks`](super::Balls::unmarks)).
    RemoveBall {
        relationship: String,
        from: String,
        to: String,
        labelled: bool,
        unmarks: bool,
        refusal: Option<Refusal>,
    },
    /// Remove the label of the ball on the line into `element`, alone: the
    /// ball and the node's mark left as the file has them (W56 with an empty
    /// text), or why it cannot be. AF-GSN-013's repair in a case (W65, TP20).
    ClearLabel {
        element: String,
        refusal: Option<Refusal>,
    },
    /// Clear the away element `element`'s own identifier, name and
    /// statement, so that only the cited element's remain (W95), or why it
    /// cannot be: AF-GSN-015's repair (#742).
    ClearAwayText {
        element: String,
        refusal: Option<Refusal>,
    },
    /// Remove the away element `element`, joined to nothing, as a node is
    /// removed (W18), or why it cannot be: AF-GSN-036's repair (#1324). Its
    /// other repair, connecting it again (W96), is a choice of a parent,
    /// which the canvas makes.
    RemoveAway {
        element: String,
        refusal: Option<Refusal>,
    },
    /// Declare `token` a parameter of the pattern (W79), or why it cannot
    /// be: AF-GSN-027's repair (TP5).
    DeclareParameter {
        token: String,
        refusal: Option<Refusal>,
    },
    /// Remove the parameter `term`, written `token`, which no text uses
    /// (W43), or why it cannot be: AF-GSN-028's repair (TP5).
    RemoveParameter {
        term: String,
        token: String,
        refusal: Option<af_terms::edit::Refusal>,
    },
}

/// The repairs of `finding`, where `view` is the view of `document` the
/// finding was made of (`wellformed::check`), in the order they are offered.
/// Empty for a Strategy with no Goal (AF-GSN-008), which has none: the file
/// does not say which Goal it reasons for; and for pattern notation
/// (AF-GSN-011), which instantiating would repair, and no command does yet
/// (pattern plan PT13); and for an away element citing what its
/// module does not publish (AF-GSN-016), which the author of that module
/// decides (W67); and for a goal to be supported by contract that is
/// supported (AF-GSN-020), where the author says which of the mark and the
/// support goes (W70). A line from an away element (AF-GSN-014)
/// is removed, as a line under a Solution is (AF-GSN-002). An away
/// element's own text (AF-GSN-015) is cleared, which W62 does not change:
/// only the cited element's text, drawn already, remains (W95, #742). A ball on a concrete node (AF-GSN-012) and a label on
/// a hollow ball (AF-GSN-013) are repaired in a pattern file by adding the
/// notation they lack, and in a case by removing what is wrong, the ball or
/// the label alone, as a case adds no notation (W65, TP20).
pub fn repairs(document: &Document, view: &View, finding: &Finding) -> Vec<Repair> {
    Repairs::new(document, view).of(finding)
}

/// The repairs of many findings of one view, as [`repairs`] gives each:
/// what they read of the case is made once, for a whole problem list, where
/// each finding's read the whole case again, which made a list with many
/// shared identifiers grow with the square of the case (H4 of
/// `docs/roadmap/responsiveness.md`).
pub struct Repairs<'v> {
    document: &'v Document,
    view: &'v View,
    pattern: bool,
    numbering: std::cell::OnceCell<Numbering<'v>>,
    /// The nodes and lines the repairs asked for have gone over.
    read: std::cell::Cell<usize>,
}

/// The nodes and lines the repairs of one problem list may go over: most
/// repairs read the whole diagram for each finding, so a case with a problem
/// at each of many nodes would take minutes. A case of 1,000 nodes and lines
/// is given its repairs for 200,000 problems, one of 100,000 for 2,000; the
/// problems after those are listed with no repair, and get theirs once
/// earlier ones are gone.
const READ_MAX: usize = 200_000_000;

impl<'v> Repairs<'v> {
    /// For the findings of `view`, the view of `document`.
    pub fn new(document: &'v Document, view: &'v View) -> Self {
        Self {
            document,
            view,
            pattern: crate::pattern::is_pattern(document),
            numbering: std::cell::OnceCell::new(),
            read: std::cell::Cell::new(0),
        }
    }

    /// The repairs of `finding`, as [`repairs`] gives them; none once the
    /// list has gone over [`READ_MAX`]. Renumbering reads the case once for
    /// the whole list, so it is always given.
    pub fn of(&self, finding: &Finding) -> Vec<Repair> {
        let (document, view) = (self.document, self.view);
        if finding.rule != Rule::DuplicateIdentifier {
            let read = self.read.get() + view.nodes.len() + view.edges.len();
            if read > READ_MAX {
                return Vec::new();
            }
            self.read.set(read);
        }
        found(document, view, self.pattern, finding, || {
            self.numbering.get_or_init(|| Numbering::of(document, view))
        })
    }
}

/// The repairs of `finding`, `numbering` giving what renumbering reads.
fn found<'v>(
    document: &Document,
    view: &View,
    pattern: bool,
    finding: &Finding,
    numbering: impl FnOnce() -> &'v Numbering<'v>,
) -> Vec<Repair> {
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
            circle_needs(&members, &lines)
                .into_iter()
                .map(|at| lines[at])
                .map(|(relationship, from, to)| remove_line(document, view, relationship, from, to))
                .collect()
        }
        Rule::LeafSupported
        | Rule::LeafHasContext
        | Rule::NotContextual
        | Rule::StrategySupportedByNonGoal
        | Rule::AwayDeveloped
        | Rule::ReferenceDeveloped
        | Rule::ContractAsContext => line().into_iter().collect(),
        // W27 where it can be made; under a Strategy, which W27 does not
        // repair (U7), and wherever else it cannot, the line goes.
        Rule::ContextualSupports => {
            let joined = finding.relationship.as_deref().and_then(|relationship| {
                finding.nodes.iter().find_map(|node| {
                    repair_described(document, view, node, relationship)
                        .ok()
                        .map(|described| Repair::MakeContext {
                            element: node.clone(),
                            relationship: relationship.to_owned(),
                            described,
                        })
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
            let (given, refusal) = match numbering().renumbering(&finding.nodes) {
                Ok(given) => (given, None),
                Err(refusal) => (Vec::new(), Some(refusal)),
            };
            vec![Repair::Renumber {
                nodes: finding.nodes.clone(),
                given,
                refusal,
            }]
        }
        // W39: each Strategy the relationship has at an end. A choice
        // there (R37) is not folded: no command makes one a reasoning.
        Rule::StrategyAtEnd => finding
            .nodes
            .iter()
            .filter(|node| {
                view.nodes
                    .iter()
                    .any(|drawn| drawn.id == **node && drawn.kind == NodeKind::Strategy)
            })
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
        // W95: an away element's own text cleared, which W62 refuses to set
        // (AF-EDIT-067): what the diagram draws, the cited element's, stays.
        Rule::AwayTextDiffers => finding
            .nodes
            .first()
            .map(|element| Repair::ClearAwayText {
                element: element.clone(),
                refusal: super::away_text_clearing(document, view, element).err(),
            })
            .into_iter()
            .collect(),
        // #1324: an away element joined to nothing is removed, as a node is
        // (W18); connecting it again needs a parent, chosen on the canvas.
        Rule::AwayUnjoined => finding
            .nodes
            .first()
            .map(|element| Repair::RemoveAway {
                element: element.clone(),
                refusal: super::removal(document, view, element).err(),
            })
            .into_iter()
            .collect(),
        Rule::StrategyUnsupported
        | Rule::PatternNotation
        | Rule::AwayNotPublished
        | Rule::ReferenceToOwnModule
        | Rule::ContractGoalSupported
        // What a contract module may not hold (CA6, CA7): which of the
        // element and its place is wrong is the author's to say.
        | Rule::ReferenceInContract
        | Rule::ContractMarkInContract
        | Rule::PublicInContract
        | Rule::AwayOutsideContract
        // Support between modules (CA12, K4): which line, citation,
        // reference or support goes is the authors' of the modules to say.
        | Rule::CycleAcrossModules
        | Rule::ContractTopSupported
        // A defeat no challenge targets (DF6, G7): a challenge added, or
        // the defeat cleared (W88), is the author's to choose.
        | Rule::DefeatUnchallenged
        // A line part of its own confidence argument (#954): which line,
        // or which ACP, goes is the author's to say.
        | Rule::CircularConfidence
        // A counter goal with nothing under it (#1329): the counter
        // argument developed, or the goal marked undeveloped, is the
        // author's to choose.
        | Rule::CounterGoalUndeveloped => Vec::new(),
        // W65 (TP20): in a case, the ball goes, with its label.
        Rule::BallOnInstantiated if !pattern => {
            match (finding.relationship.as_deref(), finding.nodes.as_slice()) {
                (Some(relationship), [from, to]) => {
                    let line = Line {
                        relationship,
                        from,
                        to,
                    };
                    // The None choice's refusal, as set_ball(None) says it:
                    // XMI metadata naming the ball's tag or its label (#799).
                    let (labelled, unmarks, refusal) = match balls(document, view, line) {
                        Ok(balls) => (
                            balls.labelled,
                            balls.unmarks,
                            balls
                                .choices
                                .iter()
                                .find(|(kind, _)| kind.is_none())
                                .and_then(|(_, refusal)| *refusal),
                        ),
                        Err(refusal) => (false, false, Some(refusal)),
                    };
                    vec![Repair::RemoveBall {
                        relationship: relationship.to_owned(),
                        from: from.clone(),
                        to: to.clone(),
                        labelled,
                        unmarks,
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
    let (removable, held) = super::held_by(|| line_removable(document, view, line));
    Repair::RemoveLine {
        relationship: relationship.to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
        refusal: removable.err(),
        held,
    }
}

/// The lines, by their place in `lines` and in that order, without which
/// `members` no longer support each other in a circle: every member then does
/// not reach every other. All of a line's ends are members.
///
/// Every member is reached from one of them by a tree of lines, and reaches it
/// by another. Without a line in neither tree both are whole, so only the
/// trees' lines are tried: fewer than two for each member, where a circle of a
/// few hundred goals may have a hundred thousand lines.
fn circle_needs(members: &HashSet<&str>, lines: &[(&str, &str, &str)]) -> Vec<usize> {
    if members.len() == 1 {
        // A circle by each line from it to itself.
        return if lines.len() == 1 {
            vec![0]
        } else {
            Vec::new()
        };
    }
    let index: HashMap<&str, usize> = members
        .iter()
        .enumerate()
        .map(|(at, member)| (*member, at))
        .collect();
    // From each member, the member at a line's other end and the line.
    let mut onward: Vec<Vec<(usize, usize)>> = vec![Vec::new(); members.len()];
    let mut back = onward.clone();
    for (at, (_, from, to)) in lines.iter().enumerate() {
        if let (Some(&from), Some(&to)) = (index.get(from), index.get(to)) {
            onward[from].push((to, at));
            back[to].push((from, at));
        }
    }
    // The tree of lines that reaches every member without `gone`, if one does.
    let tree = |next: &[Vec<(usize, usize)>], gone: Option<usize>| {
        let mut reached = vec![false; next.len()];
        reached[0] = true;
        let mut queue = vec![0];
        let mut tree = Vec::new();
        while let Some(at) = queue.pop() {
            for &(other, line) in &next[at] {
                if Some(line) != gone && !reached[other] {
                    reached[other] = true;
                    tree.push(line);
                    queue.push(other);
                }
            }
        }
        (tree.len() + 1 == next.len()).then_some(tree)
    };
    let mut needed = Vec::new();
    for next in [&onward, &back] {
        let Some(lines) = tree(next, None) else {
            // They were in no circle: no line is what makes them one.
            return (0..lines.len()).collect();
        };
        needed.extend(
            lines
                .into_iter()
                .filter(|line| tree(next, Some(*line)).is_none()),
        );
    }
    needed.sort_unstable();
    needed.dedup();
    needed
}

/// [`circle_needs`] asked of one line, as it was before: whether `members`
/// still support each other in a circle without `gone`,
/// one of `lines`: every member reaches every other by the lines left. A
/// single member is a circle only by a line from it to itself.
#[cfg(test)]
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

#[cfg(test)]
mod tests {
    use super::super::{generated, reference};
    use std::collections::HashSet;

    use super::{Repairs, circle_needs, circle_without, repairs};
    use crate::view::view;
    use crate::wellformed::{Rule, check};

    #[test]
    fn the_lines_a_circle_needs_are_those_it_is_none_without() {
        // Circles of every kind, by a fixed sequence of numbers: few lines and
        // many, two lines between the same goals, a goal under itself.
        let names = ["a", "b", "c", "d", "e", "f"];
        let mut number = 7_u32;
        let mut next = |below: usize| {
            number = number.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (number >> 16) as usize % below
        };
        let (mut some, mut none) = (0, 0);
        for _ in 0..3000 {
            let members: HashSet<&str> = names[..1 + next(names.len())].iter().copied().collect();
            let ring = if members.len() == 1 { 0 } else { members.len() };
            let extra = next(6) + usize::from(ring == 0);
            let relationships: Vec<String> = (0..ring + extra).map(|at| format!("r{at}")).collect();
            let lines: Vec<(&str, &str, &str)> = relationships
                .iter()
                .enumerate()
                .map(|(at, relationship)| {
                    let (from, to) = if at < ring {
                        (at, (at + 1) % ring)
                    } else {
                        (next(members.len()), next(members.len()))
                    };
                    (relationship.as_str(), names[from], names[to])
                })
                .collect();
            let before: Vec<usize> = (0..lines.len())
                .filter(|at| !circle_without(&members, &lines, lines[*at]))
                .collect();
            assert_eq!(circle_needs(&members, &lines), before, "{lines:?}");
            if before.is_empty() {
                none += 1
            } else {
                some += 1
            }
        }
        assert!(some > 500 && none > 500, "{some} with, {none} without");
    }

    #[test]
    fn every_problem_has_the_repairs_it_had_before_the_index() {
        // H4: one problem list's repairs, from what they read of the case
        // made once, are each finding's as they were found alone.
        let mut cases = generated::samples();
        cases.push(("generated".to_owned(), generated::case(300), "en"));
        let mut shared = 0;
        for (name, document, language) in &cases {
            let shown = view(document, language);
            let found = check(document, &shown);
            let list = Repairs::new(document, &shown);
            for finding in &found {
                shared += usize::from(finding.rule == Rule::DuplicateIdentifier);
                let searched = reference::with(|| repairs(document, &shown, finding));
                assert_eq!(list.of(finding), searched, "{name}: {finding:?}");
            }
        }
        assert!(shared >= 6, "setup: {shared} shared identifiers");
    }
}
