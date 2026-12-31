//! The review of the case: its findings, marks, packets and requests, and its
//! report.

use crate::contract::{self, EditResult};
use crate::refusals::{
    NOT_MADE, NOTHING_OPEN, OUT_OF_DATE, REVIEW_NOT_REPLACED, REVIEW_NOT_WRITTEN,
    REVIEW_UNAVAILABLE, SAVE_NOTHING_OPEN, edit_code,
};
use crate::saving::{reserve_named, retake};
use crate::{Core, agent, convert, count, millis};
use af_gsn::commands::{self, Challenged};
use af_gsn::view::View;

/// The identifiers relationships that keep a description written for the
/// premises they had are named by (#929, #937), each relationship looked
/// up once: a Move… menu asks it of every place, which may all name the
/// same one (H4 of `docs/roadmap/responsiveness.md`).
#[derive(Default)]
pub(crate) struct DescribedNames {
    known: std::collections::HashMap<String, Option<String>>,
}

impl DescribedNames {
    /// The relationships `described` by the identifier of the node each is
    /// to, each once: for a challenge of a line, the node that line leaves.
    pub(crate) fn of(
        &mut self,
        document: &sacm::model::Document,
        view: &View,
        described: &[String],
    ) -> Vec<String> {
        let mut named: Vec<String> = Vec::new();
        for relationship in described {
            let identifier = self
                .known
                .entry(relationship.clone())
                .or_insert_with(|| {
                    let target = document
                        .get(relationship.as_str())?
                        .target()?
                        .as_str()
                        .to_owned();
                    let node = view
                        .edges
                        .iter()
                        .find(|edge| edge.relationship == target)
                        .map_or(target.as_str(), |edge| edge.from.as_str());
                    view.nodes
                        .iter()
                        .find(|drawn| drawn.id == node)
                        // As the whole case's view shows it (M11): `[Module]G1`.
                        .map(|drawn| drawn.shown_identifier())
                })
                .clone();
            if let Some(identifier) = identifier
                && !named.contains(&identifier)
            {
                named.push(identifier);
            }
        }
        named
    }
}

/// What the document `shown`, as `shown_view` draws it, adds, changes and
/// removes against `case`, as `case_view` draws it (PP4): the nodes (by
/// SACM id; an ACP's description too) and lines (by relationship id) it adds and changes, and the
/// nodes it removes. A proposal open, and one an agent previews (DL9).
pub(crate) fn proposal_changes(
    case: &sacm::model::Document,
    shown: &sacm::model::Document,
    shown_view: &View,
    case_view: &View,
) -> (Vec<String>, Vec<String>, Vec<contract::ProblemElement>) {
    let changes = sacm::compare::changes(case, shown);
    // The node or line an element is, or is a part of, as `view` draws it.
    let drawn = |id: &sacm::model::ElementId, document: &sacm::model::Document, view: &View| {
        let mut at = document.get(id);
        while let Some(element) = at {
            let id = element.id().as_str();
            if af_review::reviewed(view, id).is_some()
                || view.edges.iter().any(|edge| edge.relationship == id)
            {
                return Some(id.to_owned());
            }
            at = element.parent();
        }
        None
    };
    let mut added: Vec<String> = Vec::new();
    let mut changed: Vec<String> = Vec::new();
    let mut note = |id: String, made: bool| {
        if made {
            if !added.contains(&id) {
                added.push(id);
            }
        } else if !changed.contains(&id) {
            changed.push(id);
        }
    };
    for id in changes.created_ids() {
        if let Some(drawn) = drawn(id, shown, shown_view) {
            // A part made for a node or line the case has, as a first
            // statement is: the node changed.
            let made = case.get(&drawn).is_none();
            note(drawn, made);
        }
    }
    for id in changes.changed_ids() {
        if let Some(drawn) = drawn(id, shown, shown_view) {
            let made = case.get(&drawn).is_none();
            note(drawn, made);
        }
    }
    let mut removed = Vec::new();
    for id in changes.deleted_ids() {
        // A line removed, its nodes kept: they changed.
        for edge in case_view
            .edges
            .iter()
            .filter(|edge| edge.relationship == id.as_str())
        {
            for end in [&edge.from, &edge.to] {
                if shown_view.nodes.iter().any(|node| node.id == *end) {
                    note(end.clone(), false);
                }
            }
        }
        match af_review::reviewed(case_view, id.as_str()) {
            Some(node) => removed.push(contract::ProblemElement {
                id: node.id.clone(),
                identifier: Some(node.shown_identifier()),
                // An ACP's description is drawn as no node, so has no kind.
                kind: case_view
                    .nodes
                    .iter()
                    .any(|drawn| drawn.id == node.id)
                    .then(|| convert::node_kind(node.kind)),
            }),
            // A part of a node or line the proposal keeps: it changed.
            None => {
                if let Some(drawn) = drawn(id, case, case_view)
                    && shown.get(&drawn).is_some()
                {
                    note(drawn, false);
                }
            }
        }
    }
    // A node made public or private: the citations that publish it are in
    // an interface, which no node or line draws (R26, W67), so the node
    // itself changed. So did one a module around its own promotes, or no
    // longer does (W107).
    let was_public = af_gsn::interfaces::published_in(case);
    let now_public = af_gsn::interfaces::published_in(shown);
    let of_case: std::collections::HashSet<&str> = case_view
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    for node in &shown_view.nodes {
        if of_case.contains(node.id.as_str())
            && was_public.get(&node.id) != now_public.get(&node.id)
        {
            note(node.id.clone(), false);
        }
    }
    changed.retain(|id| !added.contains(id));
    (added, changed, removed)
}

impl Core {
    /// The review as a report (RR1), saved with the case's file `file` at
    /// `saved_at` (milliseconds since 1970, by the shell's clock). The open
    /// proposal is written as it stands. Nothing is marked saved.
    ///
    /// A proposal waiting to be made again on the case (RS6) is written
    /// against the case it was made against: a shell that makes them in
    /// slices makes them again first ([`Core::settle_proposals`]).
    pub fn write_review(&self, file: &str, saved_at: f64) -> contract::ReviewWrite {
        let Some(open) = self.open.as_ref() else {
            return contract::ReviewWrite::Refused {
                code: SAVE_NOTHING_OPEN.to_owned(),
            };
        };
        let version = af_sccg::built_in()
            .map(|catalogue| catalogue.sccg_version.clone())
            .unwrap_or_default();
        let case = open.case().document();
        let bytes = af_review::report::write(&open.review, case, file, &version, saved_at);
        // Read back before it is given out, as the case's write is (S1): a
        // report that would not open again is never marked saved.
        let reads = af_sccg::built_in().is_ok_and(|catalogue| {
            let view = open.linked.view(case, &open.reads);
            af_review::report::read(
                &bytes,
                af_review::Case {
                    document: case,
                    view: &view,
                    catalogue,
                },
            )
            .is_ok()
        });
        match String::from_utf8(bytes) {
            Ok(json) if reads => contract::ReviewWrite::Written {
                review_revision: open.review.revision(),
                json,
            },
            _ => contract::ReviewWrite::Refused {
                code: REVIEW_NOT_WRITTEN.to_owned(),
            },
        }
    }

    /// The review's revision, which goes up with every change to it; `None`
    /// when nothing is open.
    pub fn review_revision(&self) -> Option<u32> {
        self.open.as_ref().map(|open| open.review.revision())
    }

    /// Whether the review holds anything a report would keep: a finding, a
    /// proposal, a mark or a request. `false` when nothing is open. Save
    /// As… writes a review that does beside the case's new file (SG5 of
    /// the agent save plan).
    pub fn review_holds_something(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| !open.review.is_empty())
    }

    /// The shell has saved what [`Core::write_review`] gave at
    /// `review_revision`, at `at` (milliseconds since 1970, by its clock):
    /// the review is saved, until it changes (RR8). `false`, and nothing
    /// marked, when it has changed since.
    pub fn mark_review_saved(&mut self, review_revision: u32, at: f64) -> bool {
        match self.open.as_mut() {
            Some(open) if open.review.revision() == review_revision => {
                open.review_saved = open.review.kept_revision();
                open.review_saved_empty = open.review.is_empty();
                open.review_saved_at = Some(millis(at));
                // SF6: the report saved records the linked files as read
                // now, which a file changed since is then compared with.
                let now = open.review.linked_now().to_vec();
                open.review.set_linked_recorded(now);
                true
            }
            _ => false,
        }
    }

    /// Replaces the review by the one the report `bytes` holds, checked
    /// against the case (RR3, RR4, RR6), at `at`. A proposal open is closed
    /// first; when it cannot be, nothing changes (`AF-REPORT-008`). The
    /// review is then saved: it is the report's.
    pub fn open_review(&mut self, bytes: &[u8], at: f64) -> contract::ReviewOpened {
        self.read_review(bytes, at, true)
    }

    /// As [`Core::open_review`], for a report no file may hold: the
    /// browser's copy of the one File ▸ Save handed over as a second
    /// download (SG5 of the agent save plan). The review brought back has
    /// changes not saved, so its usual protections hold (RR8): the status
    /// bar, the closing question and the recovery copy.
    pub fn open_review_unsaved(&mut self, bytes: &[u8], at: f64) -> contract::ReviewOpened {
        self.read_review(bytes, at, false)
    }

    fn read_review(&mut self, bytes: &[u8], at: f64, saved: bool) -> contract::ReviewOpened {
        let refused = |code: &str, arguments: Vec<String>| contract::ReviewOpened::Refused {
            code: code.to_owned(),
            arguments,
        };
        let Some(open) = self.open.as_ref() else {
            return refused(NOTHING_OPEN, Vec::new());
        };
        let Ok(catalogue) = af_sccg::built_in() else {
            return refused(REVIEW_UNAVAILABLE, Vec::new());
        };
        // Read first, against the case: a report that does not read leaves
        // the review, and any proposal open, as they are.
        let read = {
            let case = open.case().document();
            let view = open.linked.view(case, &open.reads);
            af_review::report::read_saved(
                bytes,
                af_review::Case {
                    document: case,
                    view: &view,
                    catalogue,
                },
            )
        };
        let (kept, saved_at) = match read {
            Ok(read) => read,
            Err(refusal) => return refused(refusal.code, refusal.arguments),
        };
        if open.proposed.is_some() {
            if !self.closed(at) {
                return refused(REVIEW_NOT_REPLACED, Vec::new());
            }
            self.show(None);
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN, Vec::new());
        };
        let document = open.session.document().clone();
        open.review.replace(kept, &document);
        retake(open);
        // The review is another: what a session filed is in it or not as
        // the report says, and an id may be another finding's.
        open.sessions = agent::Sessions::default();
        if saved {
            open.review_saved = open.review.kept_revision();
            open.review_saved_empty = open.review.is_empty();
            // Saved when the report says it was, by the clock that saved it.
            open.review_saved_at = Some(millis(saved_at));
        } else {
            // Taking it in was a change, which moved the review's revision
            // on from the one last saved: it has changes not saved, and no
            // time it was saved.
            open.review_saved_at = None;
        }
        open.problems = None;
        let case = af_review::Case {
            document: &document,
            view: &open.view,
            catalogue,
        };
        let review = &open.review;
        let (mut stale, mut orphaned) = (0, 0);
        let states = review
            .findings()
            .iter()
            .map(|finding| review.state(case, finding))
            .chain(
                review
                    .marks()
                    .iter()
                    .map(|mark| review.mark_state(case, mark)),
            )
            .chain(
                review
                    .challenge_marks()
                    .iter()
                    .map(|mark| review.challenge_mark_state(case, mark)),
            );
        for state in states {
            match state {
                af_review::State::Stale(_) => stale += 1,
                af_review::State::Orphaned => orphaned += 1,
                af_review::State::Current => {}
            }
        }
        // A pass assessed one guideline at a time is one check, as a pass
        // marked is.
        let assessed = review.assessed_passes();
        for pass in &assessed {
            let states = review.assessment_states(case, pass.iter().copied());
            if states.contains(&af_review::State::Orphaned) {
                orphaned += 1;
            } else if states
                .iter()
                .any(|state| matches!(state, af_review::State::Stale(_)))
            {
                stale += 1;
            }
        }
        // Each distinct case a proposal was made against compared once.
        let now = review.case_now(&document);
        stale += review
            .proposals()
            .iter()
            .filter(|proposal| {
                proposal.status == af_review::ProposalStatus::Open
                    && review.state_now(proposal, &now) == af_review::ProposalState::Stale
            })
            .count();
        contract::ReviewOpened::Opened {
            revision: self.revision,
            review_revision: review.revision(),
            findings: count(review.findings().len()),
            marks: count(review.marks().len() + review.challenge_marks().len() + assessed.len()),
            proposals: count(review.proposals().len()),
            stale: count(stale),
            orphaned: count(orphaned),
        }
    }

    /// The review of the open case (FI1, FI4): every finding with its state
    /// against the case as it is. `None` when nothing is open.
    pub fn review(&self) -> Option<contract::Review> {
        let open = self.open.as_ref()?;
        let catalogue = af_sccg::built_in().ok()?;
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue,
        };
        let case_view = open
            .proposed
            .as_ref()
            .map(|proposed| open.linked.view(proposed.case.document(), &open.reads));
        let against = open.case().document();
        // What the proposals others are built on leave, so an element one
        // of those created is named in the changes of one built on it (AU4).
        let mut bases: Vec<String> = open
            .review
            .proposals()
            .iter()
            .filter(|proposal| proposal.status == af_review::ProposalStatus::Open)
            .filter_map(|proposal| proposal.after.clone())
            .collect();
        bases.sort();
        bases.dedup();
        let base_views: std::collections::HashMap<String, (View, sacm::model::Document)> = bases
            .iter()
            .filter_map(|after| {
                let mut left = open
                    .review
                    .leaves_shown(after, against, &self.fallback())
                    .ok()?;
                let (_, document) = left.pop()?;
                Some((
                    after.clone(),
                    (open.linked.view(&document, &open.reads), document),
                ))
            })
            .collect();
        // The case as it is, and the proposal shown, if one is.
        let (shown, case_now) = match (&open.proposed, case_view.as_ref()) {
            (Some(proposed), Some(case_now)) => (Some((&proposed.id, &open.view)), case_now),
            _ => (None, &open.view),
        };
        // A proposal is named from its own preview, what the ones it is
        // built on leave, then the case: never from another's.
        let views_of = |proposal: &af_review::Proposal| -> Vec<&View> {
            shown
                .filter(|(id, _)| **id == proposal.id)
                .map(|(_, view)| view)
                .into_iter()
                .chain(
                    proposal
                        .after
                        .as_ref()
                        .and_then(|after| base_views.get(after))
                        .map(|(view, _)| view),
                )
                .chain(std::iter::once(case_now))
                .collect()
        };
        // Its modules by their module identifier (MX5) as they were before
        // it: from the case, what the ones it is built on leave, then its
        // own preview, for a module it made itself.
        let documents_of = |proposal: &af_review::Proposal| -> Vec<&sacm::model::Document> {
            std::iter::once(against)
                .chain(
                    proposal
                        .after
                        .as_ref()
                        .and_then(|after| base_views.get(after))
                        .map(|(_, document)| document),
                )
                .chain(
                    shown
                        .filter(|(id, _)| **id == proposal.id)
                        .map(|_| open.session.document()),
                )
                .collect()
        };
        // Each case a proposal was made against compared with the case once.
        let now = open.review.case_now(against);
        // Those that wait, shown as last judged, on the case before the
        // change that set them waiting (RS6).
        let judged = open
            .review
            .judged_now(&|state| open.case().document_at(state));
        let state_of = |proposal: &af_review::Proposal| {
            if open.review.waits(&proposal.id) {
                open.review.judged_state(proposal, &judged)
            } else {
                open.review.state_now(proposal, &now)
            }
        };
        let (coverage, snapshots) = convert::coverage(&open.review, case);
        Some(contract::Review {
            revision: open.review.revision(),
            sccg_version: catalogue.sccg_version.clone(),
            proposals: {
                let mut pattern_files = open.pattern_files.borrow_mut();
                let proposals: Vec<_> = open
                    .review
                    .proposals()
                    .iter()
                    .map(|proposal| {
                        // One waiting to be made again on the case is shown as
                        // last judged, being checked (RS6).
                        let checking = open.review.waits(&proposal.id);
                        let mut made = convert::proposal(
                            proposal,
                            state_of(proposal),
                            &views_of(proposal),
                            &documents_of(proposal),
                            proposal
                                .after
                                .as_ref()
                                .and_then(|after| base_views.get(after))
                                .map_or(against, |(_, document)| document),
                            &mut pattern_files,
                            &self.language,
                        );
                        made.checking = checking;
                        made.reopens =
                            af_review::Review::reopens(proposal, &|made| open.session.undone(made));
                        made.pattern = pattern_files.proposed(proposal, &open.reads);
                        // Why, only while it is stale: one held so and undone
                        // back is current, and keeps its reason unshown (AU2).
                        let held = if checking {
                            (made.state == contract::ProposalState::Stale)
                                .then(|| proposal.held.clone())
                                .flatten()
                        } else {
                            open.review.stale_reason_now(proposal, &now)
                        };
                        made.held = held.map(|held| contract::ProposalHeld {
                            code: held.code,
                            arguments: held.arguments,
                        });
                        if proposal.status == af_review::ProposalStatus::Open {
                            if proposal.after.is_none() {
                                // Offered only as far as each is current: a
                                // stale one would refuse the accept.
                                let chain: Vec<String> = open
                                    .review
                                    .chain(&proposal.id)
                                    .into_iter()
                                    .take_while(|id| {
                                        open.review.proposal(id).is_some_and(|each| {
                                            state_of(each) == af_review::ProposalState::Current
                                        })
                                    })
                                    .collect();
                                if chain.len() > 1 {
                                    made.chain = chain;
                                }
                            }
                            made.built_on_it = open.review.built_on(&proposal.id);
                        }
                        made
                    })
                    .collect();
                pattern_files.settle();
                proposals
            },
            open: open.review.open_proposal().map(str::to_owned),
            marks: open
                .review
                .marks()
                .iter()
                .map(|mark| convert::mark(mark, open.review.mark_state(case, mark), &open.view))
                .collect(),
            requests: open
                .review
                .requests()
                .iter()
                .map(|request| contract::ReviewRequestKept {
                    id: request.id.clone(),
                    scope: request.scope.into(),
                    nodes: request.nodes.clone(),
                    by: request.by.clone(),
                    at: request.at,
                    kind: (request.kind == af_review::RequestKind::Challenge)
                        .then_some(contract::RequestKind::Challenge),
                    status: match request.status {
                        af_review::RequestStatus::Active => contract::ReviewRequestStatus::Active,
                        af_review::RequestStatus::Withdrawn { at } => {
                            contract::ReviewRequestStatus::Withdrawn { at }
                        }
                        af_review::RequestStatus::Dismissed { at } => {
                            contract::ReviewRequestStatus::Dismissed { at }
                        }
                        af_review::RequestStatus::Replaced { at } => {
                            contract::ReviewRequestStatus::Replaced { at }
                        }
                    },
                })
                .collect(),
            // The active request's nodes with the passes of each one's
            // profile, read on the case, not a proposal shown (RP2): the
            // roles read once, for a request of the whole case.
            request_nodes: open
                .review
                .active_request()
                .map(|request| {
                    let roles = af_sccg::roles(case_now);
                    request
                        .nodes
                        .iter()
                        .map(|id| {
                            let profile = roles
                                .get(id.as_str())
                                .and_then(|role| af_sccg::profile_of(catalogue, *role));
                            contract::ReviewRequestNode {
                                // Only a node whose profile has SU.1 is
                                // challenged (CR5, CR6): any other is not
                                // counted in a challenge request.
                                challenged: (request.kind == af_review::RequestKind::Challenge
                                    && profile.is_some_and(|profile| {
                                        profile
                                            .guideline_ids
                                            .iter()
                                            .any(|id| id == af_review::CHALLENGE_GUIDELINE)
                                    }))
                                .then(|| open.review.challenge_checked(request, id)),
                                id: id.clone(),
                                profile: profile.map(|profile| profile.id.clone()),
                                passes: profile
                                    .map(|profile| {
                                        profile
                                            .review_passes
                                            .iter()
                                            .map(|pass| pass.id.clone())
                                            .collect()
                                    })
                                    .unwrap_or_default(),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default(),
            next_request: open.review.next_request(),
            decisions: (!open.review.decisions().is_empty()).then(|| {
                open.review
                    .decisions()
                    .iter()
                    .map(crate::changes::kept)
                    .collect()
            }),
            suggestions: Some(
                open.review
                    .waiting_suggestions()
                    .map(crate::changes::waits)
                    .collect::<Vec<_>>(),
            )
            .filter(|waiting| !waiting.is_empty()),
            snapshots,
            assessments: (!open.review.assessments().is_empty())
                .then(|| convert::assessments(&open.review, case)),
            coverage,
            challenged: (!open.review.challenge_marks().is_empty()).then(|| {
                open.review
                    .challenge_marks()
                    .iter()
                    .map(|mark| {
                        convert::mark(
                            mark,
                            open.review.challenge_mark_state(case, mark),
                            &open.view,
                        )
                    })
                    .collect()
            }),
            findings: open
                .review
                .findings()
                .iter()
                .map(|finding| {
                    convert::finding(
                        finding,
                        open.review.state(case, finding),
                        open.review.standing(case, finding),
                        &open.view,
                        catalogue,
                    )
                })
                .collect(),
        })
    }

    /// Files a finding on the node `node` (FI3), at `at` (milliseconds since
    /// 1970, by the frontend's clock).
    pub fn file_finding(
        &mut self,
        node: &str,
        guidelines: &[String],
        problem: &str,
        repair: Option<&str>,
        reviewer: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.file_with(node, guidelines, problem, repair, None, reviewer, at)
    }

    /// Files a challenge on the node `node`: a finding that says its kind
    /// of doubt (CR4 of the challenge round), checked as [`Core::file_finding`]
    /// checks one.
    #[allow(clippy::too_many_arguments)]
    pub fn file_challenge(
        &mut self,
        node: &str,
        guidelines: &[String],
        problem: &str,
        repair: Option<&str>,
        doubt: contract::Doubt,
        reviewer: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.file_with(
            node,
            guidelines,
            problem,
            repair,
            Some(doubt.into()),
            reviewer,
            at,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn file_with(
        &mut self,
        node: &str,
        guidelines: &[String],
        problem: &str,
        repair: Option<&str>,
        doubt: Option<af_review::Doubt>,
        reviewer: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let content = af_review::Content {
            guidelines: guidelines.to_vec(),
            problem: problem.to_owned(),
            repair: repair.map(str::to_owned),
            doubt,
        };
        self.reviewed(|review, case| {
            review
                .file(case, node, content, reviewer, at)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// Changes what the finding `id` says (FI3). A challenge keeps its
    /// kind of doubt. `shown` is what it said when the edit began, none when
    /// it was not shown (#1800).
    pub fn edit_finding(
        &mut self,
        id: &str,
        shown: Option<&contract::FindingShown>,
        guidelines: &[String],
        problem: &str,
        repair: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let doubt = self
            .open
            .as_ref()
            .and_then(|open| open.review.finding(id))
            .and_then(|finding| finding.doubt);
        let content = af_review::Content {
            guidelines: guidelines.to_vec(),
            problem: problem.to_owned(),
            repair: repair.map(str::to_owned),
            doubt,
        };
        self.reviewed(|review, case| {
            as_shown(review, id, shown)?;
            // Editing one open takes an agent's word on it away: not unread.
            if let Some(shown) = shown
                && let Some(finding) = review.finding(id)
                && finding.status == af_review::Status::Open
            {
                review.as_said(id, said(shown))?;
            }
            review
                .edit(case, id, content, at)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// Resolves the finding `id`, by `by`, with an optional note. `shown` is
    /// what it said to them, and it is refused with `AF-REVIEW-076` when it
    /// says something else (#1800); `None` where nothing was shown.
    pub fn resolve_finding(
        &mut self,
        id: &str,
        shown: Option<&contract::FindingShown>,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.reviewed(|review, _| {
            as_shown(review, id, shown)?;
            // A challenge is refused as one first: it ends another way.
            if review
                .finding(id)
                .is_some_and(|finding| finding.doubt.is_none())
            {
                review.says_how(id, note)?;
            }
            review
                .resolve(id, by, note, at)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// Resolves the challenge `id` as fixed or refuted (CR7 of the
    /// challenge round), by `by`, with a note: a refutation's is required
    /// (`AF-REVIEW-046`). A finding with no kind of doubt is refused
    /// (`AF-REVIEW-050`): it is resolved with [`Core::resolve_finding`],
    /// whose `shown` this has.
    pub fn resolve_challenge(
        &mut self,
        id: &str,
        shown: Option<&contract::FindingShown>,
        ending: contract::ChallengeEnding,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let ending = match ending {
            contract::ChallengeEnding::Fixed => af_review::challenge::Ending::Fixed,
            contract::ChallengeEnding::Refuted => af_review::challenge::Ending::Refuted,
        };
        self.reviewed(|review, case| {
            as_shown(review, id, shown)?;
            // A refutation's is asked for by its own code.
            if ending == af_review::challenge::Ending::Fixed
                && review
                    .finding(id)
                    .is_some_and(|finding| finding.doubt.is_some())
            {
                review.says_how(id, note)?;
            }
            review
                .resolve_challenge(case.view, id, ending, by, note, at)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// Records the challenge `id` in the case (CR7 of the challenge round),
    /// by `by`, with an optional note, as the case of `revision` showed it:
    /// a counter goal on the finding's node (W31), or on the inference into
    /// a Strategy (W29), with W31's command, its statement the finding's
    /// problem for the user to edit, as one change Undo takes back; the
    /// finding is resolved as recorded, naming it. Undone, the finding is
    /// open again until it is redone (FI6): that is worked out from the
    /// case, not kept. `shown` as for [`Core::resolve_finding`].
    pub fn record_challenge(
        &mut self,
        id: &str,
        shown: Option<&contract::FindingShown>,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
        revision: u32,
    ) -> contract::RecordResult {
        self.record_in_case(id, shown, by, note, at, revision, false)
    }

    /// Refutes the challenge `id`, by `by`, with `note`, its reason, and
    /// records it in the case (CR8 of the challenge round), as the case of
    /// `revision` showed it, as one change Undo takes back: the counter goal
    /// CR7 records ([`Core::record_challenge`]); a second counter goal, its
    /// statement the note, challenging the first one's challenge line
    /// (W29, W31; GSN v3 §1:6.3.13); and that line marked defeated (W87),
    /// as DF6 allows once it is challenged. The finding is resolved as
    /// refuted, naming both. Undone, it stays refuted: the refutation is the
    /// person's judgement, kept in the review. Refused with
    /// `AF-REVIEW-046` for no note, and as `record_challenge` is; nothing is
    /// then changed.
    pub fn record_refutation(
        &mut self,
        id: &str,
        shown: Option<&contract::FindingShown>,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
        revision: u32,
    ) -> contract::RecordResult {
        self.record_in_case(id, shown, by, note, at, revision, true)
    }

    /// [`Core::record_challenge`], or with `refuted`,
    /// [`Core::record_refutation`].
    #[allow(clippy::too_many_arguments)]
    fn record_in_case(
        &mut self,
        id: &str,
        shown: Option<&contract::FindingShown>,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
        revision: u32,
        refuted: bool,
    ) -> contract::RecordResult {
        let refused = |code: &str, arguments: Vec<String>| contract::RecordResult::Refused {
            code: code.to_owned(),
            arguments,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN, Vec::new());
        };
        // First: a finding changed is said also where the case has moved on.
        if let Err(refusal) = as_shown(&open.review, id, shown) {
            return refused(refusal.code, refusal.arguments);
        }
        if revision != self.revision {
            return refused(OUT_OF_DATE, Vec::new());
        }
        let checked = if refuted {
            open.review.refutable(&open.view, id, note)
        } else {
            open.review.recordable(&open.view, id)
        };
        let (node, problem) = match checked {
            Ok(finding) => (finding.node.clone(), finding.problem.clone()),
            Err(refusal) => return refused(refusal.code, refusal.arguments),
        };
        let made = if refuted {
            open.session
                .challenge_refuted(
                    &open.view,
                    Challenged::Node(&node),
                    &problem,
                    note.unwrap_or_default().trim(),
                    &self.language,
                )
                .map(|(made, record)| (made.counter_goal, Some(made.countered_by), record))
        } else {
            open.session
                .challenge_stated(
                    &open.view,
                    Challenged::Node(&node),
                    &problem,
                    &self.language,
                )
                .map(|(added, record)| (added.element, None, record))
        };
        let (counter_goal, countered_by, record) = match made {
            Ok(made) => made,
            Err(commands::AddError::Refused(refusal)) => {
                return refused(
                    af_review::NOT_CHALLENGEABLE,
                    vec![refusal.code().to_owned(), node],
                );
            }
            Err(commands::AddError::Edit(error)) => {
                return refused(edit_code(&error), Vec::new());
            }
        };
        // Which change made the counter goals, to tell them from a node
        // given their ids later (#1092).
        open.review.recording(
            id,
            std::iter::once(counter_goal.as_str()).chain(countered_by.as_deref()),
            record.revision,
        );
        // Checked above, on the case as it was shown: not refused now.
        let _ = match &countered_by {
            Some(countered_by) => open.review.refuted_recorded(
                &open.view,
                id,
                af_review::Refutation {
                    counter_goal: counter_goal.clone(),
                    countered_by: countered_by.clone(),
                },
                by,
                note,
                at,
            ),
            None => open
                .review
                .recorded(&open.view, id, &counter_goal, by, note, at),
        };
        open.problems = None;
        open.sessions.as_filed(&open.review);
        match self.changed(&record, Some(counter_goal.clone())) {
            EditResult::Applied {
                revision,
                created,
                changed,
                deleted,
                ..
            } => contract::RecordResult::Recorded {
                revision,
                // Read after the change: the open proposals made again on
                // the case may have moved the review on (AU2).
                review_revision: self.open.as_ref().map_or(0, |open| open.review.revision()),
                counter_goal,
                countered_by,
                created,
                changed,
                deleted,
            },
            _ => refused(NOT_MADE, Vec::new()),
        }
    }

    /// Opens the finding `id` again: not a challenge whose counter goal is in
    /// the case (`AF-REVIEW-051`), which undoing or removing that one opens.
    pub fn reopen_finding(&mut self, id: &str) -> contract::ReviewResult {
        self.reviewed(|review, case| {
            review
                .reopen_in(case, id)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// The reviewer says the finding `id` still applies to its node as it is
    /// (FI4). Refused with `AF-REVIEW-076` where the finding, or an agent's
    /// word on it that this takes away, is not as `shown`.
    pub fn confirm_finding(
        &mut self,
        id: &str,
        shown: &contract::FindingShown,
    ) -> contract::ReviewResult {
        self.reviewed(|review, case| {
            as_shown(review, id, Some(shown))?;
            review.as_said(id, said(shown))?;
            review
                .confirm(case, id)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// A person confirms that the finding `id` no longer applies, as the
    /// agent's word `shown` says, by `by` (#1929): refused with
    /// `AF-REVIEW-079` for one no agent's word stands on, which needs work,
    /// and with `AF-REVIEW-076` where the finding or the word is not as
    /// `shown`. No agent's tool reaches this.
    pub fn confirm_no_longer(
        &mut self,
        id: &str,
        shown: &contract::FindingShown,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.reviewed(|review, case| {
            as_shown(review, id, Some(shown))?;
            review
                .confirm_no_longer(case, id, word_read(id, shown)?, by, at)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// A person confirms that the findings `each` no longer apply, by `by`
    /// (#1929), in one step that `take_back_finding` takes back, each
    /// recorded as confirmed together with the others. All or none: refused
    /// as `confirm_no_longer` refuses the first of them it would, which is
    /// the argument. No agent's tool reaches this.
    pub fn confirm_together(
        &mut self,
        each: &[contract::FindingRead],
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.reviewed(|review, case| {
            let mut read = Vec::with_capacity(each.len());
            for one in each {
                // Each whole before the next, so the first that would be
                // refused alone is the one named.
                as_shown(review, &one.id, Some(&one.shown))?;
                let said = word_read(&one.id, &one.shown)?;
                review.confirmable(case, &one.id, said)?;
                read.push((one.id.as_str(), said));
            }
            review.confirm_together(case, &read, by, at)?;
            Ok(each.first().map(|one| one.id.clone()))
        })
    }

    /// Takes back the last decision on the finding `id` (#1929), the one
    /// `History::takes_back` names: it is as it was before it was resolved,
    /// confirmed, opened again or said to still apply, an agent's word on it
    /// too; and so are those confirmed together with it. Refused with
    /// `AF-REVIEW-076` where that is not what Undo would
    /// take back next, or the finding has changed since; the decision is
    /// then forgotten.
    pub fn take_back_finding(&mut self, id: &str) -> contract::ReviewResult {
        let step = self.open.as_ref().and_then(|open| open.session.can_undo());
        let mut count = 0;
        let mut result = self.reviewed(|review, case| {
            count = review.takes_back_count();
            review
                .take_back(case, id, step)
                .map(|finding| Some(finding.id.clone()))
        });
        if let contract::ReviewResult::Done { taken_back, .. } = &mut result {
            *taken_back = Some(u32::try_from(count).unwrap_or(u32::MAX));
        }
        result
    }

    /// Removes the finding `id`, one filed by mistake: not a challenge whose
    /// counter goal is in the case (`AF-REVIEW-051`).
    pub fn remove_finding(&mut self, id: &str) -> contract::ReviewResult {
        self.reviewed(|review, case| review.remove_in(case.view, id).map(|_| None))
    }

    /// The review packet of the node `node`, as the case is shown, in the
    /// interface language, with the user's `intent`, if any (PK1, PK6): as
    /// an agent is given it, whichever language the case is read in (#1690).
    pub fn packet(&mut self, node: &str, intent: Option<&str>) -> contract::PacketResult {
        let language = &self.language;
        let shown = self
            .open
            .as_mut()
            .filter(|open| open.reads != *language)
            .map(|open| {
                open.linked.draw(language);
                let view = open.linked.view(open.session.document(), language);
                (
                    std::mem::replace(&mut open.reads, language.clone()),
                    std::mem::replace(&mut open.view, view),
                )
            });
        let packet = self.packet_for(node, intent, None, &std::collections::BTreeSet::new());
        if let (Some(open), Some((reads, view))) = (self.open.as_mut(), shown) {
            open.linked.draw(&reads);
            open.reads = reads;
            open.view = view;
        }
        packet
    }

    /// The packet of `node` read for the review that filed `current`,
    /// whose findings are not prior findings (V29, MF17); of the pass
    /// `pass` alone, when one is given (#807).
    pub(crate) fn packet_for(
        &self,
        node: &str,
        intent: Option<&str>,
        pass: Option<&str>,
        current: &std::collections::BTreeSet<String>,
    ) -> contract::PacketResult {
        let (Some(open), Ok(catalogue)) = (self.open.as_ref(), af_sccg::built_in()) else {
            return contract::PacketResult::Refused {
                code: REVIEW_UNAVAILABLE.to_owned(),
                arguments: Vec::new(),
            };
        };
        let document = open.session.document();
        let case = af_review::Case {
            document,
            view: &open.view,
            catalogue,
        };
        let glossary = af_terms::glossary(document, &open.reads);
        let sources = af_review::Sources {
            glossary: &glossary,
            review: &open.review,
            current,
        };
        let built = af_review::packet(case, sources, node, intent).and_then(|packet| match pass {
            Some(_) if packet.status.is_some() => Ok(packet),
            Some(pass) => packet.of_pass(pass),
            None => Ok(packet),
        });
        match built {
            Ok(packet) => contract::PacketResult::Packet {
                revision: self.revision,
                packet: Box::new(convert::packet(&packet, &open.view, catalogue)),
            },
            Err(refusal) => contract::PacketResult::Refused {
                code: refusal.code.to_owned(),
                arguments: refusal.arguments,
            },
        }
    }

    /// Marks the pass `pass` of the node `node` (none for a profile without
    /// passes) as having found nothing, by `by`, at `at` (PK7).
    pub fn mark_nothing_found(
        &mut self,
        node: &str,
        pass: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.reviewed(|review, case| {
            review
                .mark_nothing_found(case, node, pass, by, at)
                .map(|_| None)
        })
    }

    /// Marks the node `node` as challenged with nothing found, by `by`, at
    /// `at` (CR6 of the challenge round).
    pub fn mark_challenged(
        &mut self,
        node: &str,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.reviewed(|review, case| review.mark_challenged(case, node, by, at).map(|_| None))
    }

    /// Removes the mark of CR6 of the node `node`.
    pub fn remove_challenge_mark(&mut self, node: &str) -> contract::ReviewResult {
        self.reviewed(|review, _| review.remove_challenge_mark(node).map(|_| None))
    }

    /// Assesses guidelines of the node `node` one by one (D3 of the SCCG
    /// 0.12 plan), by `by`, at `at`: each with its code, and for
    /// `cannot_judge` the supporting package and reason. Refused,
    /// with nothing assessed, if any one is.
    pub fn assess(
        &mut self,
        node: &str,
        asked: &[contract::AssessGuideline],
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let asked = convert::assess(asked);
        self.reviewed(|review, case| review.assess(case, node, &asked, by, at).map(|()| None))
    }

    /// Removes the assessment of `guideline` on the node `node` (D3).
    pub fn remove_assessment(&mut self, node: &str, guideline: &str) -> contract::ReviewResult {
        self.reviewed(|review, _| review.remove_assessment(node, guideline).map(|_| None))
    }

    /// Removes the mark of the pass `pass` of the node `node` (PK7).
    pub fn remove_mark(&mut self, node: &str, pass: Option<&str>) -> contract::ReviewResult {
        self.reviewed(|review, _| review.remove_mark(node, pass).map(|_| None))
    }

    /// Asks the user's own agent to review `nodes`, by `by`, at `at`
    /// (DL16): a review request, replacing the one active. Its id is the
    /// result's `finding`.
    pub fn ask_review(
        &mut self,
        scope: contract::ReviewScope,
        nodes: Vec<String>,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.ask_for(af_review::RequestKind::Review, scope, nodes, by, at)
    }

    /// Asks the user's own agent to challenge `nodes` (CR3 of the challenge
    /// round), as [`Core::ask_review`] asks for a review: one request is
    /// active at a time, of either kind.
    pub fn ask_challenge(
        &mut self,
        scope: contract::ReviewScope,
        nodes: Vec<String>,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.ask_for(af_review::RequestKind::Challenge, scope, nodes, by, at)
    }

    fn ask_for(
        &mut self,
        kind: af_review::RequestKind,
        scope: contract::ReviewScope,
        nodes: Vec<String>,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let result = self.reviewed(|review, case| {
            review
                .ask_for(case, kind, scope.into(), nodes, by, at)
                .map(|request| Some(request.id.clone()))
        });
        // A new review starts: what agents filed in the one before is an
        // earlier review's from now on, in the same session too (MF17), and
        // a request cancelled stops nothing more (RP6).
        if let (contract::ReviewResult::Done { .. }, Some(open)) = (&result, self.open.as_mut()) {
            open.sessions.asked();
        }
        result
    }

    /// Withdraws the active review request `id` at `at` (DL16): the
    /// interface's Cancel review, taken while a proposal is open too (RP4
    /// of `docs/roadmap/review-progress.md`). Its review ends (RP7), and
    /// until a new request starts every af-mcp session is refused a packet
    /// of its nodes and a filing on them (RP6, AF-MCP-024). What was filed
    /// stays as it was (RP9).
    pub fn withdraw_review_request(&mut self, id: &str, at: f64) -> contract::ReviewResult {
        let mut nodes = Vec::new();
        let result = self.reviewed(|review, _| {
            review.withdraw_request(id, at).map(|request| {
                nodes.clone_from(&request.nodes);
                Some(request.id.clone())
            })
        });
        if let (contract::ReviewResult::Done { .. }, Some(open)) = (&result, self.open.as_mut()) {
            open.sessions.cancelled(id, &nodes);
        }
        result
    }

    /// Dismisses the active review request `id` at `at`, every node checked
    /// (DL16).
    pub fn dismiss_review_request(&mut self, id: &str, at: f64) -> contract::ReviewResult {
        self.reviewed(|review, _| {
            review
                .dismiss_request(id, at)
                .map(|request| Some(request.id.clone()))
        })
    }

    /// Runs `change` on the open review; the problem list is made again
    /// when the review changed (FI10).
    pub(crate) fn reviewed(
        &mut self,
        change: impl FnOnce(
            &mut af_review::Review,
            af_review::Case<'_>,
        ) -> Result<Option<String>, af_review::Refusal>,
    ) -> contract::ReviewResult {
        let (Some(open), Ok(catalogue)) = (self.open.as_mut(), af_sccg::built_in()) else {
            return contract::ReviewResult::Refused {
                code: REVIEW_UNAVAILABLE.to_owned(),
                arguments: Vec::new(),
            };
        };
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue,
        };
        open.review.at_step(open.session.can_undo());
        let before = open.review.revision();
        let marked: Vec<(String, Option<String>)> = open
            .review
            .marks()
            .iter()
            .map(|mark| (mark.node.clone(), mark.pass.clone()))
            .collect();
        let challenged: Vec<String> = open
            .review
            .challenge_marks()
            .iter()
            .map(|mark| mark.node.clone())
            .collect();
        match change(&mut open.review, case) {
            Ok(finding) => {
                if open.review.revision() != before {
                    open.problems = None;
                    // A finding a person resolved, edited, confirmed or
                    // removed is an earlier review's at once (MF17).
                    open.sessions.as_filed(&open.review);
                    // What a proposal rejected made, before the next edit
                    // makes anything (#1536).
                    reserve_named(open);
                }
                let unmarked = marked
                    .into_iter()
                    .filter(|(node, pass)| {
                        !open
                            .review
                            .marks()
                            .iter()
                            .any(|mark| mark.node == *node && mark.pass == *pass)
                    })
                    .map(|(node, pass)| contract::Unmarked {
                        node,
                        pass,
                        challenge: None,
                    })
                    // The marks of CR6 a challenge took away, or removed.
                    .chain(
                        challenged
                            .into_iter()
                            .filter(|node| {
                                !open
                                    .review
                                    .challenge_marks()
                                    .iter()
                                    .any(|mark| mark.node == *node)
                            })
                            .map(|node| contract::Unmarked {
                                node,
                                pass: None,
                                challenge: Some(true),
                            }),
                    )
                    .collect();
                contract::ReviewResult::Done {
                    revision: open.review.revision(),
                    finding,
                    unmarked,
                    taken_back: None,
                }
            }
            Err(refusal) => contract::ReviewResult::Refused {
                code: refusal.code.to_owned(),
                arguments: refusal.arguments,
            },
        }
    }
}

/// The agent's word that a finding no longer applies, as it was `shown`.
fn said(shown: &contract::FindingShown) -> Option<af_review::Said<'_>> {
    shown
        .no_longer_applies
        .as_ref()
        .map(|word| af_review::Said {
            at: word.at,
            by: word.by.as_deref(),
            client: word.client.as_deref(),
            reason: &word.reason,
            against: word.against.as_deref(),
        })
}

/// The agent's word `shown` was read with, to confirm the finding `id` on:
/// shown with none, no word was read and none is confirmed.
fn word_read<'a>(
    id: &str,
    shown: &'a contract::FindingShown,
) -> Result<af_review::Said<'a>, af_review::Refusal> {
    said(shown).ok_or_else(|| af_review::Refusal {
        code: af_review::NOT_TO_CONFIRM,
        arguments: vec![id.to_owned()],
    })
}

/// Whether each of `read`, which accepting `answered` is to resolve, is as
/// it was shown (#1929): one changed, withdrawn, removed or resolved since is
/// refused with `AF-REVIEW-076`, named.
pub(crate) fn all_as_shown(
    review: &af_review::Review,
    read: &[contract::FindingRead],
) -> Result<(), af_review::Refusal> {
    for one in read {
        as_shown(review, &one.id, Some(&one.shown))?;
        let there = review
            .finding(&one.id)
            .is_some_and(|finding| !matches!(finding.status, af_review::Status::Withdrawn { .. }));
        if !there {
            return Err(af_review::Refusal {
                code: af_review::FINDING_CHANGED,
                arguments: vec![one.id.clone()],
            });
        }
    }
    Ok(())
}

/// Whether the finding `id` is as `shown`, where the caller says what was
/// shown (#1800).
fn as_shown(
    review: &af_review::Review,
    id: &str,
    shown: Option<&contract::FindingShown>,
) -> Result<(), af_review::Refusal> {
    let Some(shown) = shown else {
        return Ok(());
    };
    let Some(finding) = review.finding(id) else {
        return Ok(());
    };
    let resolved = match &finding.status {
        af_review::Status::Open => None,
        af_review::Status::Resolved {
            by, note, outcome, ..
        } => Some(contract::ResolvedShown {
            by: by.clone(),
            note: note.clone(),
            outcome: outcome.as_ref().map(crate::convert::challenge_outcome),
        }),
        // Refused as withdrawn, by what is asked of it.
        af_review::Status::Withdrawn { .. } => return Ok(()),
    };
    let now = contract::FindingShown {
        node: finding.node.clone(),
        guidelines: finding.guidelines.clone(),
        problem: finding.problem.clone(),
        repair: finding.repair.clone(),
        doubt: finding.doubt.map(Into::into),
        resolved,
        // Checked only by what takes it away or confirms it.
        no_longer_applies: shown.no_longer_applies.clone(),
    };
    if now == *shown {
        return Ok(());
    }
    Err(af_review::Refusal {
        code: af_review::FINDING_CHANGED,
        arguments: vec![id.to_owned()],
    })
}
