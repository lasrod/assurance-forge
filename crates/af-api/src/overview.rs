//! The Assurance Overview's figures (#1488): for each node drawn, what is to
//! resolve, what is not finished, and whether SCCG has reviewed it, with the
//! totals of each module and of the case. Derived at each read, nothing of
//! it stored, and never one figure for the whole: what is wrong, what is
//! missing and what nobody has looked at are different things.
//!
//! No rule is made here that the application has elsewhere: problems are the
//! problem list's, a location missing is AF-REG-002, a counter goal without
//! support AF-GSN-037, a finding's or a mark's state the review's.

use std::collections::{HashMap, HashSet};

use af_gsn::view::{Edge, EdgeKind, Node, NodeKind, View};
use af_sccg::Role;

use crate::contract::{
    Overview, OverviewCounts, OverviewElement, OverviewGap, OverviewIncomplete, OverviewModule,
    OverviewPicture, OverviewReview, Problem, ProblemSeverity, ProblemSource,
};
use crate::{Core, convert, count, view};

impl Core {
    /// The Assurance Overview of the open case, or `None` when nothing is
    /// open: of what is drawn, so of a proposal while one is shown.
    pub fn assurance_overview(&mut self) -> Option<Overview> {
        let problems = self.problems()?.problems;
        let open = self.open.as_ref()?;
        let catalogue = af_sccg::built_in().ok()?;
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue,
        };
        let (mut elements, unplaced) = argued(case.document, &open.view, &problems);
        reviewed(&mut elements, &open.review, case);

        let mut modules: Vec<OverviewModule> = Vec::new();
        let mut at: HashMap<String, usize> = HashMap::new();
        for element in &elements {
            let Some(id) = &element.module else { continue };
            let index = *at.entry(id.clone()).or_insert_with(|| {
                modules.push(OverviewModule {
                    id: id.clone(),
                    identifier: view::module_identifier(case.document, id).unwrap_or_default(),
                    counts: OverviewCounts::default(),
                });
                modules.len() - 1
            });
            add(&mut modules[index].counts, element);
        }
        let mut counts = OverviewCounts::default();
        for element in &elements {
            add(&mut counts, element);
        }
        counts.errors += unplaced.0;
        counts.warnings += unplaced.1;
        Some(Overview {
            revision: self.revision,
            review_revision: open.review.revision(),
            unplaced_errors: unplaced.0,
            unplaced_warnings: unplaced.1,
            counts,
            modules,
            elements,
        })
    }

    /// The overview's pictures of `ids`, each the SACM id of a module or of
    /// a node, which stands for it and what is under it in its module: the
    /// diagram with the identifiers alone, large enough to read when the
    /// whole is small. The layout is the diagram's own, so a picture shows
    /// every symbol, line and mark GSN has there. An id of neither has none;
    /// `None` when nothing is open or before the fonts are handed in.
    pub fn overview_pictures(&self, ids: &[String]) -> Option<Vec<OverviewPicture>> {
        let open = self.open.as_ref()?;
        let engine = self.engine.as_ref()?;
        let document = open.session.document();
        Some(
            ids.iter()
                .filter_map(|id| {
                    let shown = view::of_package(document, &open.view, id).or_else(|| {
                        let node = open.view.nodes.iter().find(|node| node.id == *id)?;
                        let module = node.module.as_deref()?;
                        Some(under(view::of_package(document, &open.view, module)?, id))
                    })?;
                    Some(OverviewPicture {
                        id: id.clone(),
                        diagram: convert::diagram(&engine.picture(&shown)),
                    })
                })
                .collect(),
        )
    }
}

/// `shown` with the node `top` and what is under it alone: what supports it,
/// is its context or challenges it or a line there, at any depth.
fn under(mut shown: View, top: &str) -> View {
    let mut from: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut against: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, edge) in shown.edges.iter().enumerate() {
        if edge.kind == EdgeKind::Challenge {
            against.entry(edge.to.as_str()).or_default().push(at);
        } else {
            from.entry(edge.from.as_str()).or_default().push(at);
        }
    }
    let mut nodes: HashSet<String> = HashSet::from([top.to_owned()]);
    let mut lines: HashSet<usize> = HashSet::new();
    let mut left = vec![top];
    while let Some(node) = left.pop() {
        let mut at: Vec<usize> = [from.get(node), against.get(node)]
            .into_iter()
            .flatten()
            .flatten()
            .copied()
            .collect();
        while let Some(line) = at.pop() {
            if !lines.insert(line) {
                continue;
            }
            let edge = &shown.edges[line];
            at.extend(
                against
                    .get(edge.relationship.as_str())
                    .into_iter()
                    .flatten(),
            );
            let end = if edge.kind == EdgeKind::Challenge {
                edge.from.as_str()
            } else {
                edge.to.as_str()
            };
            if nodes.insert(end.to_owned()) {
                left.push(end);
            }
        }
    }
    let mut at = 0;
    shown.edges.retain(|_| {
        at += 1;
        lines.contains(&(at - 1))
    });
    shown.nodes.retain(|node| nodes.contains(&node.id));
    let kept: HashSet<&str> = shown
        .edges
        .iter()
        .map(|edge| edge.relationship.as_str())
        .collect();
    shown
        .acps
        .retain(|acp| kept.contains(acp.relationship.as_str()));
    shown
}

/// Each node and ACP's description of `view`, which is reviewed as a node is
/// (V14), with what is to resolve and what is not finished, and
/// the errors and warnings about no node of it.
fn argued(
    document: &sacm::model::Document,
    view: &View,
    problems: &[Problem],
) -> (Vec<OverviewElement>, (u32, u32)) {
    let index: HashMap<&str, usize> = af_review::all_reviewed(view)
        .enumerate()
        .map(|(at, node)| (node.id.as_str(), at))
        .collect();
    let roles = af_sccg::roles(view);
    let supported: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && !edge.defeated)
        .map(|edge| edge.from.as_str())
        .chain(af_gsn::wellformed::supported_by_contracts(document, view))
        .collect();
    let coded = |code: &str| -> HashSet<&str> {
        problems
            .iter()
            .filter(|problem| problem.code == code)
            .filter_map(|problem| problem.elements.first())
            .map(|element| element.id.as_str())
            .collect()
    };
    let no_location = coded(af_registers::problems::Rule::NoLocation.code());
    let counter_goals = coded(af_gsn::wellformed::Rule::CounterGoalUndeveloped.code());
    let unanswered = unanswered(view);

    let mut elements: Vec<OverviewElement> = af_review::all_reviewed(view)
        .map(|node| {
            let id = node.id.as_str();
            // Text: it takes no support, so it lacks none.
            let described = af_sccg::described(view, id);
            let role = roles.get(id).copied();
            let mut incomplete = Vec::new();
            // An away element, or a reference, is finished where it belongs.
            if let Some(role) = role {
                let argues = matches!(node.kind, NodeKind::Goal | NodeKind::Strategy);
                let unsupported = if described {
                    false
                } else if role == Role::Challenge {
                    counter_goals.contains(id)
                } else {
                    argues
                        // Defeated, it is settled, and takes no mark (DF8).
                        && !node.defeated
                        && !node.needs_support()
                        && !supported.contains(id)
                };
                if unsupported {
                    incomplete.push(OverviewIncomplete::NoSupport);
                }
                if node.uninstantiated {
                    incomplete.push(OverviewIncomplete::Uninstantiated);
                }
                if wordless(node) {
                    incomplete.push(OverviewIncomplete::NoText);
                }
                if no_location.contains(id) {
                    incomplete.push(OverviewIncomplete::NoLocation);
                }
            }
            // A mark left on a supported goal is a warning (AF-GSN-010,
            // AF-GSN-020), not a gap.
            let gap = (role.is_some() && !described && !node.defeated && !supported.contains(id))
                .then_some(match (node.undeveloped, node.supported_by_contract) {
                    (true, _) => Some(OverviewGap::Undeveloped),
                    (_, true) => Some(OverviewGap::ByContract),
                    _ => None,
                })
                .flatten();
            OverviewElement {
                id: node.id.clone(),
                module: node.module.clone(),
                errors: 0,
                warnings: 0,
                findings: 0,
                unanswered: unanswered.contains(id),
                gap,
                incomplete,
                review: role.is_some().then_some(OverviewReview::Never),
                changed: false,
                not_judged: false,
            }
        })
        .collect();

    // Each problem once, at the first node it is about; the review's own are
    // its findings.
    let mut unplaced = (0, 0);
    for problem in problems {
        if problem.source == ProblemSource::Review || problem.severity == ProblemSeverity::Info {
            continue;
        }
        let place = problem
            .elements
            .iter()
            .find_map(|element| index.get(element.id.as_str()));
        let error = problem.severity == ProblemSeverity::Error;
        *match (place, error) {
            (Some(at), true) => &mut elements[*at].errors,
            (Some(at), false) => &mut elements[*at].warnings,
            (None, true) => &mut unplaced.0,
            (None, false) => &mut unplaced.1,
        } += 1;
    }
    (elements, unplaced)
}

/// Whether the node says nothing: no statement, and for a Solution, which
/// its work product's name may be all of, no name either.
fn wordless(node: &Node) -> bool {
    let blank = |text: &Option<String>| text.as_deref().is_none_or(|text| text.trim().is_empty());
    blank(&node.statement) && (node.kind != NodeKind::Solution || blank(&node.name))
}

/// The nodes whose challenge stands and waits for an answer: neither they
/// nor their line is defeated, no challenge of either stands, and what they
/// challenge is not itself defeated, which settles it. The answer to a
/// challenge is a challenge too, and waits for none.
fn unanswered(view: &View) -> HashSet<&str> {
    let challenges: Vec<&Edge> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge)
        .collect();
    let defeated: HashSet<&str> = view
        .nodes
        .iter()
        .filter(|node| node.defeated)
        .map(|node| node.id.as_str())
        .chain(
            view.edges
                .iter()
                .filter(|edge| edge.defeated)
                .map(|edge| edge.relationship.as_str()),
        )
        .collect();
    let mut against: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, edge) in challenges.iter().enumerate() {
        against.entry(edge.to.as_str()).or_default().push(at);
    }
    let answers = |edge: &Edge| {
        challenges
            .iter()
            .any(|other| other.from == edge.to || other.relationship == edge.to)
    };
    // Which stand, from those nothing standing is against: each round
    // settles at least one, and what is left challenges in a circle, where
    // none is answered.
    let mut stands: Vec<Option<bool>> = challenges
        .iter()
        .map(|edge| {
            (defeated.contains(edge.from.as_str()) || defeated.contains(edge.relationship.as_str()))
                .then_some(false)
        })
        .collect();
    loop {
        let mut settled = false;
        for (at, edge) in challenges.iter().enumerate() {
            if stands[at].is_some() {
                continue;
            }
            let mut of = [edge.from.as_str(), edge.relationship.as_str()]
                .into_iter()
                .filter_map(|id| against.get(id))
                .flatten()
                .map(|other| stands[*other]);
            let now = if of.clone().any(|each| each == Some(true)) {
                Some(false)
            } else if of.all(|each| each == Some(false)) {
                Some(true)
            } else {
                None
            };
            if now.is_some() {
                stands[at] = now;
                settled = true;
            }
        }
        if !settled {
            break;
        }
    }
    challenges
        .iter()
        .zip(&stands)
        .filter(|(edge, stands)| {
            **stands != Some(false) && !defeated.contains(edge.to.as_str()) && !answers(edge)
        })
        .map(|(edge, _)| edge.from.as_str())
        .collect()
}

/// Puts the review of each element in `elements`: at any time, unlike the
/// Review tab's Checked, which starts over at each request (RP2).
fn reviewed(elements: &mut [OverviewElement], review: &af_review::Review, case: af_review::Case) {
    #[derive(Default)]
    struct Filed<'a> {
        passes: HashSet<Option<&'a str>>,
        any: bool,
        open: u32,
        changed: bool,
        assessed: HashMap<Option<&'a str>, HashSet<&'a str>>,
        /// The guidelines an open finding cites, which it assesses.
        cited: HashSet<&'a str>,
        not_judged: bool,
    }
    let stale = |state: &af_review::State| matches!(state, af_review::State::Stale(_));
    let role_changed = |state: &af_review::State| matches!(state, af_review::State::Stale(changes) if changes.contains(&af_review::Change::Role));
    let mut filed: HashMap<&str, Filed<'_>> = HashMap::new();
    for mark in review.marks() {
        let state = review.mark_state(case, mark);
        let these = filed.entry(mark.node.as_str()).or_default();
        these.any = true;
        these.changed |= stale(&state);
        if !role_changed(&state) {
            these.passes.insert(mark.pass.as_deref());
        }
    }
    for finding in review.findings() {
        // Withdrawn, it was filed by mistake (#997).
        if matches!(finding.status, af_review::Status::Withdrawn { .. }) {
            continue;
        }
        let state = review.state(case, finding);
        let open = finding.is_open_in(case.view);
        let these = filed.entry(finding.node.as_str()).or_default();
        these.open += u32::from(open);
        // A challenge's too: its guideline is not assessed while it is open.
        if open {
            these
                .cited
                .extend(finding.guidelines.iter().map(String::as_str));
        }
        // A challenge asks what could make the claim fail; it is no review
        // against the profile (CR3).
        if finding.doubt.is_some() {
            continue;
        }
        these.any = true;
        these.changed |= open && stale(&state);
        if !role_changed(&state) {
            these.passes.insert(finding.pass.as_deref());
        }
    }
    let states = review.assessment_states(case, review.assessments());
    for (assessment, state) in review.assessments().iter().zip(states) {
        let these = filed.entry(assessment.node.as_str()).or_default();
        these.any = true;
        these.changed |= stale(&state);
        if !role_changed(&state) {
            these
                .assessed
                .entry(assessment.pass.as_deref())
                .or_default()
                .insert(assessment.guideline.as_str());
        }
        these.not_judged |= state == af_review::State::Current
            && assessment.code == af_review::AssessmentCode::CannotJudge;
    }
    let roles = af_sccg::roles(case.view);
    for element in elements {
        let Some(these) = filed.get(element.id.as_str()) else {
            continue;
        };
        element.findings = these.open;
        let Some(role) = roles.get(element.id.as_str()) else {
            continue;
        };
        if !these.any {
            continue;
        }
        element.changed = these.changed;
        element.not_judged = these.not_judged;
        let whole = af_sccg::profile_of(case.catalogue, *role).is_some_and(|profile| {
            // A pass filed in, or each of its guidelines assessed (D3).
            let done = |pass: Option<&str>, guidelines: &[String]| {
                these.passes.contains(&pass)
                    || these.assessed.get(&pass).is_some_and(|assessed| {
                        guidelines.iter().all(|id| {
                            assessed.contains(id.as_str()) || these.cited.contains(id.as_str())
                        })
                    })
            };
            if profile.review_passes.is_empty() {
                done(None, &profile.guideline_ids)
            } else {
                profile
                    .review_passes
                    .iter()
                    .all(|pass| done(Some(pass.id.as_str()), &pass.guideline_ids))
            }
        });
        element.review = Some(if whole && !these.not_judged {
            OverviewReview::Reviewed
        } else {
            OverviewReview::Partly
        });
    }
}

/// Adds `element` to `counts`.
fn add(counts: &mut OverviewCounts, element: &OverviewElement) {
    counts.errors += element.errors;
    counts.warnings += element.warnings;
    counts.findings += element.findings;
    counts.unanswered += u32::from(element.unanswered);
    counts.gaps += u32::from(element.gap.is_some());
    counts.incomplete += u32::from(!element.incomplete.is_empty());
    counts.changed += u32::from(element.changed);
    counts.not_judged += u32::from(element.not_judged);
    match element.review {
        None => return,
        Some(OverviewReview::Never) => counts.never += 1,
        Some(OverviewReview::Partly) => counts.partly += 1,
        Some(OverviewReview::Reviewed) => counts.reviewed += 1,
    }
    counts.elements += count(1);
}
