//! Challenges (the challenge round, `docs/roadmap/challenge-round.md`, G1):
//! a finding that says which kind of doubt it is (CR4), how it ends (CR7),
//! and the mark that a challenge of a node found nothing (CR6).
//!
//! A challenge is a finding with a [`Doubt`]. It is resolved one of three
//! ways, kept with its status as an [`Outcome`]: fixed, refuted with a note
//! that says why, or recorded in the case as a counter goal the finding
//! names. Whether a recorded one's counter goal is still in the case is
//! worked out from the case at each revision, as stale is (FI4), never
//! stored: one whose counter goal is gone is open again
//! ([`Finding::is_open_in`]), and undoing the removal makes it recorded
//! again. The counter goal itself is made by the session, with W31's
//! command (`af-session`, `af-api`); here the finding is checked before and
//! told after.
//!
//! A refuted challenge may also be recorded in the case (CR8): its counter
//! goal, and a second counter goal stating why it does not hold, which
//! challenges the first one's challenge line, marked defeated (GSN v3
//! §1:6.3.13, §1:6.3.14; DF6). The finding stays refuted and names both
//! ([`Refutation`]); the refutation is a judgement kept in the review, so it
//! stays refuted when they are gone, and nothing about them is derived.

use std::borrow::Cow;

use af_gsn::view::View;
use af_sccg::catalogue::{Pass, Profile};
use af_sccg::{Catalogue, Role, profile_of, role};
use serde::{Deserialize, Serialize};

use crate::proposal::PROPOSING;
use crate::request::{Request, RequestKind};
use crate::{
    Case, Change, FINDING_UNKNOWN, FiledAgainst, Finding, MARK_UNKNOWN, Mark, NO_PROFILE, Refusal,
    Review, State, Status, client_of, statement, text,
};

/// The guideline a challenge applies (SCCG's SU.1, "Identify and address
/// plausible challenges to claims, reasoning, and evidence"): a node whose
/// profile has it is one a challenge looks at (CR5, CR6).
pub const CHALLENGE_GUIDELINE: &str = "SU.1";

/// An agent's finding with no kind of doubt, on a node of the challenge
/// request active (CR4); the request's id is the argument.
pub const DOUBT_NEEDED: &str = "AF-REVIEW-045";
/// A challenge resolved as refuted with no note (CR7); the finding's id is
/// the argument.
pub const REFUTED_WITHOUT_NOTE: &str = "AF-REVIEW-046";
/// A challenge recorded in the case whose node cannot be challenged (W29):
/// the code of the rule that refuses the counter goal, then the node's id,
/// are the arguments.
pub const NOT_CHALLENGEABLE: &str = "AF-REVIEW-047";
/// A node marked as challenged with nothing found whose profile does not
/// have SU.1 (CR6): the node's id and its profile's are the arguments.
pub const NO_CHALLENGE_GUIDELINE: &str = "AF-REVIEW-048";
/// A node marked as challenged with nothing found while a challenge on it
/// is open (CR6); the challenge's id is the argument.
pub const CHALLENGE_OPEN: &str = "AF-REVIEW-049";
/// A finding with no kind of doubt resolved as fixed, refuted or recorded,
/// or a challenge resolved as a finding with none is, or made one or not
/// one once resolved (CR7); the finding's id is the argument.
pub const OUTCOME_NOT_OF_FINDING: &str = "AF-REVIEW-050";
/// A challenge recorded again while the counter goal it names is in the
/// case (CR7): the finding's id and the counter goal's are the arguments.
pub const RECORDED_ALREADY: &str = "AF-REVIEW-051";

/// The roles a challenge reaches beyond the profiles SCCG gives SU.1: an
/// Assumption, a Justification and a Context (#1024, decided by the user on
/// 12 December 2026). GSN v3 lets a challenge target each (§1:6.3.5, Table
/// 1:6-2; W29), and SU.1's own statement names "assumption, or stated
/// scope"; SCCG 0.11.0's profiles for them leave it out, so the
/// application adds it ([`review_profile`]). A counter goal's is left as
/// SCCG publishes it.
pub const CHALLENGED_TOO: [Role; 3] = [Role::Assumption, Role::Justification, Role::Context];

/// The id of the pass [`review_profile`] adds for SU.1 to a profile that
/// has passes and none with SU.1. SCCG 0.11.0 gives the profiles of
/// [`CHALLENGED_TOO`] no passes, so none is added today.
pub const CHALLENGE_PASS: &str = "challenge";

/// The review profile of `role` as the application reviews against it: the
/// catalogue's ([`profile_of`]), with SU.1 added for a role of
/// [`CHALLENGED_TOO`] whose profile lacks it (#1024), as every packet gets
/// the change history its profile lacks (#1040). SU.1 goes into the
/// profile's guidelines before the first the catalogue lists after it; in
/// a profile without passes it is then in its one pass, and in one with
/// passes, none of them with it, it is a pass of its own,
/// [`CHALLENGE_PASS`], named and asked by SU.1's own title and statement,
/// so nothing in it is the application's sentence (PK1). Once SCCG gives
/// such a profile SU.1, the profile is the catalogue's, and it is never
/// there twice.
pub fn review_profile(catalogue: &Catalogue, role: Role) -> Option<Cow<'_, Profile>> {
    let profile = profile_of(catalogue, role)?;
    let has = |ids: &[String]| ids.iter().any(|id| id == CHALLENGE_GUIDELINE);
    let guideline = catalogue.guideline(CHALLENGE_GUIDELINE);
    let (true, false, Some(guideline)) = (
        CHALLENGED_TOO.contains(&role),
        has(&profile.guideline_ids),
        guideline,
    ) else {
        return Some(Cow::Borrowed(profile));
    };
    let order = |id: &str| catalogue.guidelines.iter().position(|each| each.id == id);
    let mut added = profile.clone();
    let at = added
        .guideline_ids
        .iter()
        .position(|id| order(id) > order(CHALLENGE_GUIDELINE))
        .unwrap_or(added.guideline_ids.len());
    added
        .guideline_ids
        .insert(at, CHALLENGE_GUIDELINE.to_owned());
    if !added.review_passes.is_empty()
        && !added
            .review_passes
            .iter()
            .any(|pass| has(&pass.guideline_ids))
    {
        added.review_passes.push(Pass {
            id: CHALLENGE_PASS.to_owned(),
            display_name: guideline.title.clone(),
            question: guideline.statement.clone(),
            guideline_ids: vec![CHALLENGE_GUIDELINE.to_owned()],
        });
    }
    Some(Cow::Owned(added))
}

/// Whether the profile of `role`, as [`review_profile`] gives it, has SU.1:
/// whether a node of that role is challenged (CR5, CR6).
pub fn challenged(catalogue: &Catalogue, role: Role) -> bool {
    review_profile(catalogue, role).is_some_and(|profile| {
        profile
            .guideline_ids
            .iter()
            .any(|id| id == CHALLENGE_GUIDELINE)
    })
}

/// The kind of doubt a challenge is (CR4): the three kinds of defeater of
/// eliminative argumentation, by where the answer is to be looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Doubt {
    /// The claim may be false.
    Rebutting,
    /// The reasoning may not follow: a part of the sources not argued
    /// among them too.
    Undercutting,
    /// The evidence may not show what is claimed.
    Undermining,
}

/// How a challenge ended (CR7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "how", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Outcome {
    /// The case was changed to answer it.
    Fixed,
    /// It does not hold; the resolution's note says why. Also recorded in
    /// the case (CR8), it names the counter goals that show it there.
    Refuted {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        recorded: Option<Refutation>,
    },
    /// It holds and stays, as the counter goal `counter_goal`, by its SACM
    /// id, in the case.
    Recorded { counter_goal: String },
}

/// A refuted challenge recorded in the case (CR8), by the SACM ids of what
/// it made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Refutation {
    /// The counter goal stating the doubt, on the finding's node, as CR7
    /// records one; its challenge line is marked defeated.
    pub counter_goal: String,
    /// The counter goal stating why the doubt does not hold, the
    /// resolution's note: it challenges the first one's challenge line.
    pub countered_by: String,
}

impl Outcome {
    /// Refuted, and not recorded in the case.
    pub const REFUTED: Outcome = Outcome::Refuted { recorded: None };

    /// The counter goal it names in the case, recorded (CR7) or refuted and
    /// recorded (CR8).
    pub fn counter_goal(&self) -> Option<&str> {
        match self {
            Outcome::Recorded { counter_goal } => Some(counter_goal),
            Outcome::Refuted {
                recorded: Some(refutation),
            } => Some(&refutation.counter_goal),
            _ => None,
        }
    }

    /// Every counter goal it names in the case: the one recorded (CR7), or
    /// both of a refutation recorded (CR8).
    pub fn counter_goals(&self) -> impl Iterator<Item = &str> {
        let countered_by = match self {
            Outcome::Refuted {
                recorded: Some(refutation),
            } => Some(refutation.countered_by.as_str()),
            _ => None,
        };
        self.counter_goal().into_iter().chain(countered_by)
    }
}

/// What made an element of the case as it is, as the session's history
/// holds it ([`Review::retake`], #1092).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The state before the oldest change in the history: the file as read,
    /// or what a change no longer in the history made.
    Base,
    /// The change that made `revision`; `restored` for the restore of a
    /// recovery copy, which brings its own review.
    Made { revision: u32, restored: bool },
}

/// A finding's status and agent's word once a node that is not its counter
/// goal took the counter goal's id ([`Review::retake`]), from `was`, those
/// it had recorded: a challenge open, with an agent's word said since it was
/// recorded; a refutation refuted, not recorded in the case.
fn taken_from(
    was: &(Status, Option<crate::NoLongerApplies>),
) -> (Status, Option<crate::NoLongerApplies>) {
    match &was.0 {
        Status::Resolved {
            at,
            by,
            note,
            outcome: Some(Outcome::Refuted { .. }),
        } => (
            Status::Resolved {
                at: *at,
                by: by.clone(),
                note: note.clone(),
                outcome: Some(Outcome::REFUTED),
            },
            was.1.clone(),
        ),
        Status::Resolved { at, .. } => (Status::Open, was.1.clone().filter(|said| said.at > *at)),
        other => (other.clone(), was.1.clone()),
    }
}

/// How a person ends a challenge without changing the case here: fixed or
/// refuted. Recording makes a counter goal ([`Review::recorded`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Fixed,
    Refuted,
}

impl Finding {
    /// Whether it is recorded in the case (CR7) and the counter goal it
    /// names is no longer a node of `view`, the case as it is: it is then
    /// shown open again.
    pub fn recorded_gone(&self, view: &View) -> bool {
        match &self.status {
            Status::Resolved {
                outcome: Some(Outcome::Recorded { counter_goal }),
                ..
            } => !view.nodes.iter().any(|node| node.id == *counter_goal),
            _ => false,
        }
    }

    /// The counter goal an agent is told it names in `view`, the case as it
    /// is: a recorded one's, there or not (CR7: gone, it is open again,
    /// [`Finding::recorded_gone`]); a refutation recorded's only while both
    /// of its counter goals are nodes of `view` (CR8: gone, it stays
    /// refuted, recorded no longer all there, as the Review tab says).
    pub fn counter_goal_in(&self, view: &View) -> Option<&str> {
        let Status::Resolved {
            outcome: Some(outcome),
            ..
        } = &self.status
        else {
            return None;
        };
        let there = |id: &str| view.nodes.iter().any(|node| node.id == id);
        match outcome {
            Outcome::Refuted { recorded: Some(_) } if !outcome.counter_goals().all(there) => None,
            _ => outcome.counter_goal(),
        }
    }

    /// Whether it is open against `view`, the case as it is: open, or
    /// recorded with its counter goal gone ([`Finding::recorded_gone`]).
    pub fn is_open_in(&self, view: &View) -> bool {
        self.status == Status::Open || self.recorded_gone(view)
    }

    /// An agent's word that it no longer applies (#832), while it is live:
    /// on an open finding, or on a recorded challenge open again against
    /// `view` when said since it was recorded. Resolving keeps the word as
    /// what the finding was resolved on: history, not live.
    pub fn no_longer_applies_live(&self, view: &View) -> Option<&crate::NoLongerApplies> {
        let said = self.no_longer_applies.as_ref()?;
        let live = match &self.status {
            Status::Open => true,
            Status::Resolved { at, .. } => self.recorded_gone(view) && said.at > *at,
            Status::Withdrawn { .. } => false,
        };
        live.then_some(said)
    }
}

impl Review {
    /// Whether it holds a challenge request, a challenge or a node
    /// challenged with nothing found: what the report's version 10 and the
    /// recovery copy's version 13 hold, and earlier ones do not.
    pub fn holds_challenges(&self) -> bool {
        !self.challenged.is_empty()
            || self.findings.iter().any(|finding| finding.doubt.is_some())
            || self
                .requests
                .iter()
                .any(|request| request.kind == RequestKind::Challenge)
    }

    /// The nodes marked as challenged with nothing found (CR6), in the
    /// order marked.
    pub fn challenge_marks(&self) -> &[Mark] {
        &self.challenged
    }

    /// Marks `node` as challenged with nothing found (CR6), by `by`: a mark
    /// of its own, beside the pass marks (PK7), with no pass. Marked again,
    /// it is taken against the node as it is now.
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-018` while a proposal is open, and as
    /// [`Review::mark_challenged_by`].
    pub fn mark_challenged(
        &mut self,
        case: Case<'_>,
        node: &str,
        by: Option<&str>,
        at: f64,
    ) -> Result<&Mark, Refusal> {
        self.not_proposing(PROPOSING)?;
        self.mark_challenged_by(case, node, by, None, at)
    }

    /// [`Review::mark_challenged`] for an agent, naming its MCP `client`
    /// (MF8); taken while a proposal is open, as an agent's mark is (AU5).
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-001` or `AF-REVIEW-040` for no such node,
    /// `AF-REVIEW-002` for one with no profile, `AF-REVIEW-048` for one
    /// whose profile has no SU.1, and `AF-REVIEW-049` while a challenge on
    /// it is open.
    pub fn mark_challenged_by(
        &mut self,
        case: Case<'_>,
        node: &str,
        by: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<&Mark, Refusal> {
        let at_node = case.node(node).ok_or_else(|| case.not_a_node(node))?;
        let filed_against = FiledAgainst::read(case, at_node)
            .ok_or_else(|| Refusal::new(NO_PROFILE, vec![node.to_owned()]))?;
        let profile = role(case.view, at_node)
            .and_then(|found| review_profile(case.catalogue, found))
            .ok_or_else(|| Refusal::new(NO_PROFILE, vec![node.to_owned()]))?;
        if !profile
            .guideline_ids
            .iter()
            .any(|id| id == CHALLENGE_GUIDELINE)
        {
            return Err(Refusal::new(
                NO_CHALLENGE_GUIDELINE,
                vec![node.to_owned(), profile.id.clone()],
            ));
        }
        if let Some(open) = self.findings.iter().find(|finding| {
            finding.node == node && finding.doubt.is_some() && finding.is_open_in(case.view)
        }) {
            return Err(Refusal::new(CHALLENGE_OPEN, vec![open.id.clone()]));
        }
        let mark = Mark {
            node: node.to_owned(),
            pass: None,
            by: text(by),
            at,
            sccg_version: case.catalogue.sccg_version.clone(),
            filed_against,
            client: client_of(client),
        };
        let index = match self.challenged.iter().position(|each| each.node == node) {
            Some(index) => {
                self.challenged[index] = mark;
                index
            }
            None => {
                self.challenged.push(mark);
                self.challenged.len() - 1
            }
        };
        self.revision += 1;
        Ok(&self.challenged[index])
    }

    /// Removes the mark of CR6 of `node`.
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-018` while a proposal is open; `AF-REVIEW-023`, with the
    /// node and `challenge` as its arguments, when it has none.
    pub fn remove_challenge_mark(&mut self, node: &str) -> Result<Mark, Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self
            .challenged
            .iter()
            .position(|each| each.node == node)
            .ok_or_else(|| {
                Refusal::new(MARK_UNKNOWN, vec![node.to_owned(), "challenge".to_owned()])
            })?;
        self.revision += 1;
        Ok(self.challenged.remove(index))
    }

    /// A mark of CR6 against the case as it is: stale when its node's
    /// role, identifier or statement changed (FI4), or when its profile no
    /// longer has SU.1, as [`Change::Profile`] of it.
    pub fn challenge_mark_state(&self, case: Case<'_>, mark: &Mark) -> State {
        let Some(node) = case.node(&mark.node) else {
            return State::Orphaned;
        };
        let mut changes = Vec::new();
        let now = FiledAgainst::read(case, node);
        let then = &mark.filed_against;
        if now.as_ref().map(|now| now.role.as_str()) != Some(then.role.as_str()) {
            changes.push(Change::Role);
        }
        if node.identifier != then.identifier {
            changes.push(Change::Identifier);
        }
        if statement(case.document, &node.id) != then.statement {
            changes.push(Change::Statement);
        }
        let has_su1 = role(case.view, node).is_some_and(|found| challenged(case.catalogue, found));
        if !changes.contains(&Change::Role) && !has_su1 {
            changes.push(Change::Profile {
                id: CHALLENGE_GUIDELINE.to_owned(),
            });
        }
        if changes.is_empty() {
            State::Current
        } else {
            State::Stale(changes)
        }
    }

    /// Whether `node` of the challenge request `request` is checked (CR6):
    /// marked as challenged with nothing found, or challenged by a finding
    /// filed, or by an earlier challenge cited as still holding (MF18), or
    /// said no longer to hold (#832), at or after the request's time. A challenge its reviewer withdrew
    /// (#997) was filed by mistake, and checks nothing. A review request's
    /// nodes are checked by their passes (DL16), not by this.
    pub fn challenge_checked(&self, request: &Request, node: &str) -> bool {
        request.kind == RequestKind::Challenge
            && request.nodes.iter().any(|each| each == node)
            && (self
                .challenged
                .iter()
                .any(|mark| mark.node == node && mark.at >= request.at)
                || self.findings.iter().any(|finding| {
                    finding.node == node
                        && finding.doubt.is_some()
                        && !matches!(finding.status, Status::Withdrawn { .. })
                        && (finding.filed_at >= request.at
                            || finding
                                .still_applies
                                .as_ref()
                                .is_some_and(|said| said.at >= request.at)
                            || finding
                                .no_longer_applies
                                .as_ref()
                                .is_some_and(|said| said.at >= request.at))
                }))
    }

    /// Resolves the challenge `id` as fixed or refuted (CR7), by `by`, with
    /// a note of how; a refutation's note says why it does not hold.
    /// Resolved again, it ends the new way.
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-018` while a proposal is open, `AF-REVIEW-009` for no
    /// such finding, `AF-REVIEW-050` for one with no kind of doubt,
    /// `AF-REVIEW-051` for one recorded whose counter goal is a node of
    /// `view`, the case as it is (it would stay in the case named by no
    /// finding), and `AF-REVIEW-046` for a refutation with no note.
    pub fn resolve_challenge(
        &mut self,
        view: &View,
        id: &str,
        ending: Ending,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.recordable(view, id)?;
        let index = self.challenge_index(id)?;
        let outcome = match ending {
            Ending::Fixed => Outcome::Fixed,
            Ending::Refuted => {
                if text(note).is_none() {
                    return Err(Refusal::new(REFUTED_WITHOUT_NOTE, vec![id.to_owned()]));
                }
                Outcome::REFUTED
            }
        };
        Ok(self.resolve_at(index, by, note, Some(outcome), at))
    }

    /// Whether the challenge `id` may be refuted with `note` and recorded in
    /// the case (CR8), before its counter goals are made: as
    /// [`Review::recordable`] says, and a refutation's note is required.
    ///
    /// # Errors
    ///
    /// As [`Review::recordable`], and `AF-REVIEW-046` for no note.
    pub fn refutable(
        &self,
        view: &View,
        id: &str,
        note: Option<&str>,
    ) -> Result<&Finding, Refusal> {
        let finding = self.recordable(view, id)?;
        if text(note).is_none() {
            return Err(Refusal::new(REFUTED_WITHOUT_NOTE, vec![id.to_owned()]));
        }
        Ok(finding)
    }

    /// The challenge `id` refuted, by `by`, with `note`, and recorded in the
    /// case as `refutation`, which the session has just made (CR8).
    ///
    /// # Errors
    ///
    /// As [`Review::refutable`] says, of `view`, the case before the
    /// counter goals were made.
    pub fn refuted_recorded(
        &mut self,
        view: &View,
        id: &str,
        refutation: Refutation,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.refutable(view, id, note)?;
        let index = self.challenge_index(id)?;
        let outcome = Outcome::Refuted {
            recorded: Some(refutation),
        };
        Ok(self.resolve_at(index, by, note, Some(outcome), at))
    }

    /// Whether the challenge `id` may be recorded in the case (CR7), before
    /// its counter goal is made: its node is then the one to challenge.
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-018` while a proposal is open, whose case is not the one
    /// shown; `AF-REVIEW-009` for no such finding; `AF-REVIEW-050` for one
    /// with no kind of doubt; `AF-REVIEW-051` for one recorded, or refuted
    /// and recorded (CR8), while a counter goal it names is a node of
    /// `view`, the case as it is, naming the first that is.
    pub fn recordable(&self, view: &View, id: &str) -> Result<&Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        let finding = &self.findings[self.challenge_index(id)?];
        if let Status::Resolved {
            outcome: Some(outcome),
            ..
        } = &finding.status
            && let Some(counter_goal) = outcome
                .counter_goals()
                .find(|counter_goal| view.nodes.iter().any(|node| node.id == *counter_goal))
        {
            return Err(Refusal::new(
                RECORDED_ALREADY,
                vec![id.to_owned(), counter_goal.to_owned()],
            ));
        }
        Ok(finding)
    }

    /// The challenge `id` recorded in the case as `counter_goal`, which the
    /// session has just made on its node (CR7), by `by`, with an optional
    /// note.
    ///
    /// # Errors
    ///
    /// As [`Review::recordable`] says, of `view`, the case before the
    /// counter goal was made.
    pub fn recorded(
        &mut self,
        view: &View,
        id: &str,
        counter_goal: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.recordable(view, id)?;
        let index = self.challenge_index(id)?;
        let outcome = Outcome::Recorded {
            counter_goal: counter_goal.to_owned(),
        };
        Ok(self.resolve_at(index, by, note, Some(outcome), at))
    }

    /// Every SACM id the review names as a counter goal recorded in the case
    /// (CR7, CR8), whether a node holds it now or not: those of each
    /// finding recorded, and of each one [`Review::retake`] has taken while
    /// a node not its counter goal has the id. The core reserves them, so
    /// that libSACM gives none to a new node (#1094).
    pub fn counter_goals_named(&self) -> std::collections::BTreeSet<String> {
        self.findings
            .iter()
            .map(|finding| &finding.status)
            .chain(self.taken.values().map(|(status, _)| status))
            .filter_map(|status| match status {
                Status::Resolved {
                    outcome: Some(outcome),
                    ..
                } => Some(outcome),
                _ => None,
            })
            .flat_map(Outcome::counter_goals)
            .map(str::to_owned)
            .collect()
    }

    /// The finding `id`, recorded in the case (CR7, CR8) as `counter_goals`
    /// by the change that made `revision` in this opening: its record, for
    /// [`Review::retake`] to tell those counter goals from other nodes
    /// later given their ids (#1092).
    pub fn recording<'a>(
        &mut self,
        id: &str,
        counter_goals: impl IntoIterator<Item = &'a str>,
        revision: u32,
    ) {
        for counter_goal in counter_goals {
            self.recordings
                .insert((id.to_owned(), counter_goal.to_owned()), revision);
        }
    }

    /// Each finding recorded in the case (CR7, CR8) that a node of `view`
    /// would show recorded but is not its counter goal, recorded no longer
    /// (#1092); one taken so and not changed since, recorded again once no
    /// such node is in `view`. Whether the review changed.
    ///
    /// A counter goal is named by its SACM id, and one undone leaves its id
    /// free: libSACM gives it to the next node of its kind, and a case read
    /// again any id removed. `origin` says what made each element of
    /// `view`, as the session's history holds it; `base` is the revision of
    /// the state before the oldest change in it. A node is its finding's
    /// counter goal when the change that recorded it made the node, or the
    /// node is older than the history and the recording is not later than
    /// it. A challenge taken is open, as it was shown once its counter goal
    /// was gone; a refutation taken stays refuted, recorded in the case no
    /// longer. Not while a proposal is open, whose case is not the one
    /// shown.
    pub fn retake(&mut self, view: &View, base: u32, origin: impl Fn(&str) -> Origin) -> bool {
        if self.open.is_some() {
            return false;
        }
        let impostor = |finding: &str, counter_goal: &str| {
            if !view.nodes.iter().any(|node| node.id == counter_goal) {
                return false;
            }
            let recorded = self
                .recordings
                .get(&(finding.to_owned(), counter_goal.to_owned()));
            match origin(counter_goal) {
                Origin::Base => recorded.is_some_and(|revision| *revision > base),
                Origin::Made { revision, restored } => {
                    recorded.map_or(!restored, |recorded| *recorded != revision)
                }
            }
        };
        let mut give_back = Vec::new();
        let mut take = Vec::new();
        for (index, finding) in self.findings.iter().enumerate() {
            if let Some(was) = self.taken.get(&finding.id) {
                let still =
                    (finding.status.clone(), finding.no_longer_applies.clone()) == taken_from(was);
                let impostors = matches!(&was.0, Status::Resolved { outcome: Some(outcome), .. }
                    if outcome.counter_goals().any(|counter_goal| impostor(&finding.id, counter_goal)));
                if !still || !impostors {
                    give_back.push((index, still));
                }
            } else if let Status::Resolved {
                outcome: Some(outcome),
                ..
            } = &finding.status
                && outcome
                    .counter_goals()
                    .any(|counter_goal| impostor(&finding.id, counter_goal))
            {
                take.push(index);
            }
        }
        let changed = take.len() + give_back.iter().filter(|(_, still)| *still).count() > 0;
        for (index, still) in give_back {
            let finding = &mut self.findings[index];
            if let Some(was) = self.taken.remove(&finding.id)
                && still
            {
                (finding.status, finding.no_longer_applies) = was;
            }
        }
        for index in take {
            let finding = &mut self.findings[index];
            let was = (finding.status.clone(), finding.no_longer_applies.clone());
            (finding.status, finding.no_longer_applies) = taken_from(&was);
            self.taken.insert(finding.id.clone(), was);
        }
        if changed {
            self.revision += 1;
        }
        changed
    }

    /// Resolves the finding `id` that an accepted proposal answers: a
    /// challenge as fixed (CR7), any other as [`Review::resolve`] does.
    pub(crate) fn resolve_answered(
        &mut self,
        id: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self.index(id)?;
        let outcome = self.findings[index].doubt.map(|_| Outcome::Fixed);
        Ok(self.resolve_at(index, by, note, outcome, at))
    }

    /// CR4: refused when `node` is a node of the challenge request active,
    /// for an agent's finding with no kind of doubt.
    pub(crate) fn doubt_needed(&self, node: &str) -> Result<(), Refusal> {
        match self.active_request() {
            Some(request)
                if request.kind == RequestKind::Challenge
                    && request.nodes.iter().any(|each| each == node) =>
            {
                Err(Refusal::new(DOUBT_NEEDED, vec![request.id.clone()]))
            }
            _ => Ok(()),
        }
    }

    /// The index of the finding `id`, a challenge.
    fn challenge_index(&self, id: &str) -> Result<usize, Refusal> {
        let index = self
            .findings
            .iter()
            .position(|finding| finding.id == id)
            .ok_or_else(|| Refusal::new(FINDING_UNKNOWN, vec![id.to_owned()]))?;
        if self.findings[index].doubt.is_none() {
            return Err(Refusal::new(OUTCOME_NOT_OF_FINDING, vec![id.to_owned()]));
        }
        Ok(index)
    }
}
