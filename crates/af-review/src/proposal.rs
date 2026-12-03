//! Review proposals (milestone 4, step 2; "Review proposals" in `ARCHITECTURE.md`).
//!
//! A [`Proposal`] is a list of the interface's own commands, each with the
//! ids it created ([`af_session::Step`]), and the case it was made against
//! (PP1). It is shown by making its commands again on a copy of the case
//! ([`Review::open`], PP3), accepted as one command of the case that undo
//! takes back ([`Review::accept`], PP5), or rejected. It is current while
//! the case is the document it was made against, and stale otherwise
//! ([`Review::proposal_state`], PP2): worked out, never stored, so undoing
//! the case back makes it current again.
//!
//! One proposal is open at a time. While it is, the user changes nothing
//! else in the review (PP8): the findings are checked against the case,
//! which the interface is not showing. An agent, which reads the case
//! (DL11), still files findings, marks and proposals against it (AU5); the
//! open proposal is not touched.

use std::sync::Arc;

use af_session::{ChangeRecord, Replayed, RunError, Session, Step};
use sacm::model::Document;
use serde::{Deserialize, Serialize};

use crate::{FINDING_UNKNOWN, Refusal, Review, text};

/// No proposal with this id.
pub const PROPOSAL_UNKNOWN: &str = "AF-REVIEW-012";
/// The proposal is stale: the case has changed since it was made.
pub const PROPOSAL_STALE: &str = "AF-REVIEW-013";
/// Made again, one of its commands was refused, or created a different
/// number of elements.
pub const PROPOSAL_NOT_MADE: &str = "AF-REVIEW-014";
/// The proposal is accepted or rejected already.
pub const PROPOSAL_DECIDED: &str = "AF-REVIEW-015";
/// A proposal is open already, or none is.
pub const PROPOSAL_OPEN: &str = "AF-REVIEW-016";
/// The proposal changes nothing.
pub const PROPOSAL_EMPTY: &str = "AF-REVIEW-017";
/// Findings are not filed or changed while a proposal is open.
pub const PROPOSING: &str = "AF-REVIEW-018";
/// A command of a proposal filed whole was refused: its place from 1, and
/// the rules' code if they gave one (DL9).
pub const COMMAND_REFUSED: &str = "AF-REVIEW-028";
/// A command of a proposal filed whole names an element neither in the
/// case nor given by an earlier command's `created`: its place from 1, and
/// the id (DL9).
pub const ELEMENT_UNKNOWN: &str = "AF-REVIEW-029";
/// Made again after the case changed, the proposal meets the change: the
/// case created, changed or deleted a node, line or element that one of its
/// commands names or now changes or deletes (AU2). The proposal, and that
/// element's id, with its identifier when it is a node.
pub const PROPOSAL_CONFLICT: &str = "AF-REVIEW-030";
/// Made again after the case changed, a command of the proposal does what
/// it did not in its last run (AU2): the proposal, the command's place from
/// 1, and the id of a node, line or element it now changes or deletes, with
/// its identifier when it is a node; none when it now creates a different
/// number of elements or changes nothing.
pub const PROPOSAL_REACHES: &str = "AF-REVIEW-031";

/// Whether a proposal is open, accepted or rejected (PP1). Flattened into
/// the proposal, whose own `by` is who made it: who decided is written as
/// `decidedBy`, so a recovery copy does not hold the key twice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum ProposalStatus {
    Open,
    /// Accepted at `at`, by `by`; the accept made the case's `revision`,
    /// which a proposal read from a report does not know (RR4).
    Accepted {
        at: f64,
        #[serde(rename = "decidedBy")]
        by: Option<String>,
        revision: Option<u32>,
    },
    /// Rejected at `at`, by `by`, with an optional note of why.
    Rejected {
        at: f64,
        #[serde(rename = "decidedBy")]
        by: Option<String>,
        note: Option<String>,
    },
}

/// Why the case's last change left an open proposal stale (AU2): a code
/// and its arguments, as a refusal gives them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    pub code: String,
    pub arguments: Vec<String>,
}

/// An element a proposal created that has another id or identifier now
/// than when the proposal was filed, made again after the case changed
/// (AU3). Identifiers are a node's, when it is one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Renamed {
    pub was: String,
    pub is: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was_identifier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_identifier: Option<String>,
}

/// A proposal made again on the case by [`Review::rebase`]: its id, and the
/// ids its commands created before and now, each pair once and only where
/// they differ. A proposal built on it is given them (AU4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rebased {
    pub id: String,
    pub ids: Vec<(String, String)>,
}

/// A proposal (PP1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    /// `P1`, `P2`, …: never reused in a review.
    pub id: String,
    /// The finding it answers, if any.
    pub answers: Option<String>,
    /// Its commands, in order, with the ids each created.
    pub steps: Vec<Step>,
    /// Who made it, if they gave a name.
    pub by: Option<String>,
    pub made_at: f64,
    pub edited_at: Option<f64>,
    #[serde(flatten)]
    pub status: ProposalStatus,
    /// The MCP client that filed it for its user's agent (MF8, RA16), as
    /// it names itself; `None` for a person's, filed in the interface.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    /// In a recovery copy: whether it was current when the copy was made
    /// (PP11). Not used otherwise.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) current: bool,
    /// The elements it created that have another id or identifier now than
    /// when it was filed (AU3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub renamed: Vec<Renamed>,
    /// Why the case's last change left it stale (AU2), kept while it stays
    /// stale; `None` for one never held so. A recovery copy keeps it: the
    /// copy restores the case it was worked out against (PP11). Shown only
    /// while the proposal is stale: undone back, it is current.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Held>,
    /// The case it was made against: `None` for one restored from a copy
    /// that was stale then, which stays stale until made again (PP2).
    /// Shared with every proposal made against the same case: the rebase
    /// makes them all against one copy (AU2).
    #[serde(skip)]
    pub(crate) against: Option<Arc<Document>>,
}

impl Proposal {
    /// A proposal as a report or a copy keeps it: made against no case yet,
    /// until [`Review::restore`] takes it in.
    pub(crate) fn kept_as(
        id: String,
        answers: Option<String>,
        steps: Vec<Step>,
        by: Option<String>,
        made_at: f64,
        edited_at: Option<f64>,
        status: ProposalStatus,
    ) -> Self {
        Self {
            id,
            answers,
            steps,
            by,
            made_at,
            edited_at,
            status,
            client: None,
            current: false,
            renamed: Vec::new(),
            held: None,
            against: None,
        }
    }
}

/// A proposal against the case as it is (PP2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposalState {
    Current,
    Stale,
}

impl Review {
    /// The proposals, in the order they were made.
    pub fn proposals(&self) -> &[Proposal] {
        &self.proposals
    }

    /// The proposal `id`.
    pub fn proposal(&self, id: &str) -> Option<&Proposal> {
        self.proposals.iter().find(|proposal| proposal.id == id)
    }

    /// The proposal open, if one is.
    pub fn open_proposal(&self) -> Option<&str> {
        self.open.as_deref()
    }

    /// Proposal `proposal` against `case`, the case's document as it is
    /// (PP2). A decided proposal is not current or stale; it is reported
    /// against the case all the same.
    pub fn proposal_state(&self, proposal: &Proposal, case: &Document) -> ProposalState {
        if proposal.against.as_deref() == Some(case) {
            ProposalState::Current
        } else {
            ProposalState::Stale
        }
    }

    /// Starts a proposal against `case`, answering the finding `answers` if
    /// given, and opens it: it changes nothing yet (PP8).
    pub fn start(
        &mut self,
        case: &Document,
        answers: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> Result<&Proposal, Refusal> {
        self.not_proposing(PROPOSAL_OPEN)?;
        if let Some(answers) = answers
            && self.finding(answers).is_none()
        {
            return Err(Refusal::new(FINDING_UNKNOWN, vec![answers.to_owned()]));
        }
        self.last_proposal = self.last_proposal.saturating_add(1);
        let id = format!("P{}", self.last_proposal);
        self.proposals.push(Proposal {
            id: id.clone(),
            answers: answers.map(str::to_owned),
            steps: Vec::new(),
            by: text(by),
            made_at: at,
            edited_at: None,
            status: ProposalStatus::Open,
            client: None,
            current: false,
            renamed: Vec::new(),
            held: None,
            against: Some(Arc::new(case.clone())),
        });
        self.open = Some(id);
        self.started = true;
        self.opened_steps = Vec::new();
        self.revision += 1;
        Ok(self.proposals.last().unwrap_or_else(|| unreachable!()))
    }

    /// What the commands `steps` leave of `case`, run on a copy of it in the
    /// view made for `language` (DL9): a session holding them, and the ids
    /// each command created, in order.
    ///
    /// A command names an element of the case, or one an earlier command
    /// of the group gave in its `created`: each id given there stands for
    /// the one made in its place, as a proposal made again is (PP7). An agent
    /// previews a group, copies each command's `created` from the answer,
    /// and names the new elements by them; a command put in front then
    /// shifts nothing. An id neither in the case nor given so is refused,
    /// never guessed at.
    ///
    /// # Errors
    ///
    /// [`ELEMENT_UNKNOWN`] for a command naming an element neither in the
    /// case nor given by an earlier command; [`COMMAND_REFUSED`] for the
    /// first command refused, or that created fewer or more elements than
    /// its `created` gives while a later one names one of them;
    /// [`PROPOSAL_EMPTY`] when they change nothing.
    pub fn made(
        case: &Document,
        steps: &[Step],
        language: &str,
    ) -> Result<(Session, Vec<Vec<String>>), Refusal> {
        let refused = |index: usize, error: Option<RunError>| {
            let mut arguments = vec![(index + 1).to_string()];
            if let Some(RunError::Refused(code)) = error {
                arguments.push(code.to_owned());
            }
            Refusal::new(COMMAND_REFUSED, arguments)
        };
        let mut session = Session::unbounded(case.clone(), 0);
        let mut ids = std::collections::HashMap::new();
        let mut given: std::collections::HashSet<&str> = std::collections::HashSet::new();
        let mut created = Vec::with_capacity(steps.len());
        for (index, step) in steps.iter().enumerate() {
            if !step.command.runnable() {
                return Err(refused(index, None));
            }
            if let Some(unknown) = step
                .command
                .ids()
                .into_iter()
                .find(|id| case.get(id.as_str()).is_none() && !given.contains(id.as_str()))
            {
                return Err(Refusal::new(
                    ELEMENT_UNKNOWN,
                    vec![(index + 1).to_string(), unknown],
                ));
            }
            let command = step.command.with_ids(&ids);
            let made = session
                .run(&command, language)
                .map_err(|error| refused(index, Some(error)))?
                .map(|record| record.created)
                .unwrap_or_default();
            given.extend(step.created.iter().map(String::as_str));
            if !step.created.is_empty() {
                if made.len() != step.created.len() {
                    let named = steps[index + 1..]
                        .iter()
                        .any(|later| step.created.iter().any(|id| later.command.names(id)));
                    if named {
                        return Err(refused(index, None));
                    }
                } else {
                    for (was, is) in step.created.iter().zip(&made) {
                        if was != is {
                            ids.insert(was.clone(), is.clone());
                        }
                    }
                }
            }
            created.push(made);
        }
        if session.document() == case {
            return Err(Refusal::new(PROPOSAL_EMPTY, Vec::new()));
        }
        Ok((session, created))
    }

    /// Files a proposal whole against `case`, from `made`, the session
    /// [`Review::made`] gave for its commands on `case` (DL9): answering the
    /// finding `answers` if given, by `by` and stamped with `client`, the MCP
    /// client that filed it (MF8). It is not opened: the user opens, accepts
    /// or rejects it. Taken while another is open (AU5): `case` is the case,
    /// not the open proposal, which is not touched.
    ///
    /// # Errors
    ///
    /// [`FINDING_UNKNOWN`] for a finding the review has not.
    pub fn propose(
        &mut self,
        case: &Document,
        made: &Session,
        answers: Option<&str>,
        by: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<&Proposal, Refusal> {
        self.answerable(answers)?;
        self.last_proposal = self.last_proposal.saturating_add(1);
        self.proposals.push(Proposal {
            id: format!("P{}", self.last_proposal),
            answers: answers.map(str::to_owned),
            steps: made.steps(),
            by: text(by),
            made_at: at,
            edited_at: None,
            status: ProposalStatus::Open,
            client: text(client),
            current: false,
            renamed: Vec::new(),
            held: None,
            against: Some(Arc::new(case.clone())),
        });
        self.revision += 1;
        Ok(self.proposals.last().unwrap_or_else(|| unreachable!()))
    }

    /// Refused with [`FINDING_UNKNOWN`] when `answers` names a finding the
    /// review has not: what a proposal answers is checked before it is
    /// previewed or filed.
    pub fn answerable(&self, answers: Option<&str>) -> Result<(), Refusal> {
        match answers {
            Some(answers) if self.finding(answers).is_none() => {
                Err(Refusal::new(FINDING_UNKNOWN, vec![answers.to_owned()]))
            }
            _ => Ok(()),
        }
    }

    /// Opens proposal `id`: a session over a copy of `case` with its
    /// commands made again, at `revision`, for the interface to show and
    /// edit (PP3). A stale or a decided proposal is not opened.
    pub fn open(
        &mut self,
        id: &str,
        case: &Document,
        revision: u32,
        language: &str,
    ) -> Result<Session, Refusal> {
        self.not_proposing(PROPOSAL_OPEN)?;
        let index = self.proposal_index(id)?;
        let proposal = &self.proposals[index];
        undecided(proposal)?;
        if self.proposal_state(proposal, case) == ProposalState::Stale {
            return Err(Refusal::new(PROPOSAL_STALE, vec![id.to_owned()]));
        }
        let session = Session::replayed(case.clone(), revision, &proposal.steps, language)
            .map_err(|replayed| not_made(id, &replayed))?;
        self.open = Some(id.to_owned());
        self.started = false;
        self.opened_steps = proposal.steps.clone();
        // Nothing else in the review changes while it is open: a change of
        // what the interface may offer.
        self.revision += 1;
        Ok(session)
    }

    /// The open proposal's commands are now `steps`, as its session holds
    /// them after an edit, an undo or a redo in it (PP3). Undo, Redo,
    /// Restore and Accept are not a proposal's (PP1): a list holding one is
    /// refused, naming its place. An edit carries no time: the proposal's
    /// is given at [`Review::close`].
    pub fn record(&mut self, steps: Vec<Step>) -> Result<&Proposal, Refusal> {
        let id = self
            .open
            .clone()
            .ok_or_else(|| Refusal::new(PROPOSAL_OPEN, Vec::new()))?;
        if let Some(index) = steps.iter().position(|step| !step.command.runnable()) {
            return Err(Refusal::new(
                PROPOSAL_NOT_MADE,
                vec![id, (index + 1).to_string()],
            ));
        }
        let index = self.proposal_index(&id)?;
        let proposal = &mut self.proposals[index];
        if proposal.steps != steps {
            proposal.steps = steps;
            // An element renamed that the proposal no longer creates is
            // not said renamed (AU3).
            let created: Vec<&String> = proposal
                .steps
                .iter()
                .flat_map(|step| &step.created)
                .collect();
            proposal.renamed.retain(|pair| created.contains(&&pair.is));
            self.revision += 1;
        }
        Ok(&self.proposals[index])
    }

    /// Closes the open proposal, whose session's document is `result`: it
    /// is kept, unless it was started in this opening and changes nothing
    /// against `case`, when it is dropped (PP8). One kept before is kept
    /// whatever it now changes: it is removed only when the user asks
    /// (PP6). One whose commands changed while it was open was edited at
    /// `at`. Gives whether it was kept.
    pub fn close(&mut self, case: &Document, result: &Document, at: f64) -> Result<bool, Refusal> {
        let id = self
            .open
            .take()
            .ok_or_else(|| Refusal::new(PROPOSAL_OPEN, Vec::new()))?;
        let kept = !std::mem::take(&mut self.started) || result != case;
        let opened = std::mem::take(&mut self.opened_steps);
        if !kept {
            self.proposals.retain(|proposal| proposal.id != id);
        } else if let Some(proposal) = self.proposals.iter_mut().find(|proposal| proposal.id == id)
            && proposal.steps != opened
        {
            proposal.edited_at = Some(at);
        }
        self.revision += 1;
        Ok(kept)
    }

    /// Accepts proposal `id` (PP5): its commands made again on the case, and
    /// the document they leave put in its place as one command undo takes
    /// back. With `resolve`, the finding it answers is resolved by `by` with
    /// that note, in the interface's words. Undo of the accept leaves the
    /// review as it is: the proposal stays accepted (FI6).
    pub fn accept(
        &mut self,
        id: &str,
        case: &mut Session,
        language: &str,
        resolve: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> Result<ChangeRecord, Refusal> {
        self.not_proposing(PROPOSAL_OPEN)?;
        let index = self.proposal_index(id)?;
        let proposal = &self.proposals[index];
        undecided(proposal)?;
        if self.proposal_state(proposal, case.document()) == ProposalState::Stale {
            return Err(Refusal::new(PROPOSAL_STALE, vec![id.to_owned()]));
        }
        let made = Session::replayed(
            case.document().clone(),
            case.revision(),
            &proposal.steps,
            language,
        )
        .map_err(|replayed| not_made(id, &replayed))?;
        let answers = proposal.answers.clone();
        let record = case
            .accept(made.document().clone(), id)
            .ok_or_else(|| Refusal::new(PROPOSAL_EMPTY, vec![id.to_owned()]))?;
        self.proposals[index].status = ProposalStatus::Accepted {
            at,
            by: text(by),
            revision: Some(record.revision),
        };
        self.revision += 1;
        if let (Some(note), Some(answers)) = (resolve, answers) {
            // A finding removed since is not there to resolve, and one
            // resolved already keeps who resolved it and why.
            if self
                .finding(&answers)
                .is_some_and(|finding| finding.status == crate::Status::Open)
            {
                self.resolve(&answers, by, Some(note), at)?;
            }
        }
        Ok(record)
    }

    /// Rejects proposal `id`, by `by`, with an optional note of why (PP6).
    pub fn reject(
        &mut self,
        id: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> Result<&Proposal, Refusal> {
        self.not_proposing(PROPOSAL_OPEN)?;
        let index = self.proposal_index(id)?;
        undecided(&self.proposals[index])?;
        self.proposals[index].status = ProposalStatus::Rejected {
            at,
            by: text(by),
            note: text(note),
        };
        self.revision += 1;
        Ok(&self.proposals[index])
    }

    /// Removes proposal `id`, open or rejected; an accepted one is kept, as
    /// the record of what changed the case (PP6). The open proposal is
    /// closed first; while another is open, nothing is removed. Its id is
    /// not given again.
    pub fn remove_proposal(&mut self, id: &str) -> Result<Proposal, Refusal> {
        if self.open.as_deref().is_some_and(|open| open != id) {
            return Err(Refusal::new(PROPOSAL_OPEN, Vec::new()));
        }
        let index = self.proposal_index(id)?;
        if matches!(
            self.proposals[index].status,
            ProposalStatus::Accepted { .. }
        ) {
            return Err(Refusal::new(PROPOSAL_DECIDED, vec![id.to_owned()]));
        }
        if self.open.as_deref() == Some(id) {
            self.open = None;
            self.started = false;
        }
        self.revision += 1;
        Ok(self.proposals.remove(index))
    }

    /// Makes proposal `id` again against `case` (PP7): its commands run on
    /// a copy of it, an element one of them created given the id it gets
    /// this time. If every one applies, the proposal is made against the
    /// case now; if one is refused, nothing changes. A current proposal is
    /// left as it is.
    pub fn remake(
        &mut self,
        id: &str,
        case: &Document,
        language: &str,
        at: f64,
    ) -> Result<&Proposal, Refusal> {
        self.not_proposing(PROPOSAL_OPEN)?;
        let index = self.proposal_index(id)?;
        let proposal = &self.proposals[index];
        undecided(proposal)?;
        if self.proposal_state(proposal, case) == ProposalState::Current {
            return Ok(&self.proposals[index]);
        }
        let (made, records) = Session::replayed_each(case.clone(), 0, &proposal.steps, language)
            .map_err(|replayed| not_made(id, &replayed))?;
        // The identifiers its elements had, from the case it was last made
        // against, when it has one (AU3).
        let then = proposal
            .against
            .as_ref()
            .and_then(|was| Session::replayed((**was).clone(), 0, &proposal.steps, language).ok())
            .map(|last| af_gsn::view::view(last.document(), language));
        let renamed = renames(
            &proposal.steps,
            &records,
            then.as_ref(),
            &af_gsn::view::view(made.document(), language),
        );
        let proposal = &mut self.proposals[index];
        proposal.steps = made.steps();
        compose(&mut proposal.renamed, renamed);
        proposal.held = None;
        proposal.against = Some(Arc::new(case.clone()));
        proposal.edited_at = Some(at);
        self.revision += 1;
        Ok(&self.proposals[index])
    }

    /// This review as a recovery copy keeps it, at `at` (PP11): each
    /// proposal saying whether it is current against `case`; the open one
    /// as it stands, edited at `at` if its commands changed since it was
    /// opened, since a crash never closes it; and a proposal started and
    /// not yet changed left out, as its close would drop it.
    #[must_use]
    pub fn kept(&self, case: &Document, at: f64) -> Review {
        let mut kept = self.clone();
        kept.proposals.retain(|proposal| self.holds(proposal));
        for proposal in &mut kept.proposals {
            proposal.current = proposal.against.as_deref() == Some(case);
            if self.open.as_deref() == Some(proposal.id.as_str())
                && proposal.steps != self.opened_steps
            {
                proposal.edited_at = Some(at);
            }
        }
        kept
    }

    /// The proposals that would be lost unkept: every one but a proposal
    /// started in this opening that holds no command yet.
    pub(crate) fn held(&self) -> impl Iterator<Item = &Proposal> {
        self.proposals
            .iter()
            .filter(|proposal| self.holds(proposal))
    }

    fn holds(&self, proposal: &Proposal) -> bool {
        !(self.started
            && self.open.as_deref() == Some(proposal.id.as_str())
            && proposal.steps.is_empty())
    }

    /// Refused with `code` while a proposal is open.
    pub(crate) fn not_proposing(&self, code: &'static str) -> Result<(), Refusal> {
        match &self.open {
            Some(open) => Err(Refusal::new(code, vec![open.clone()])),
            None => Ok(()),
        }
    }

    /// The proposals of `kept`, a review read back, made against `case`
    /// where they were current when the copy was made.
    pub(crate) fn restore_proposals(&mut self, kept: &mut Review, case: &Document) {
        let highest = kept
            .proposals
            .iter()
            .filter_map(|proposal| proposal.id.strip_prefix('P')?.parse::<u32>().ok())
            .max()
            .unwrap_or(0);
        self.last_proposal = kept.last_proposal.max(highest).max(self.last_proposal);
        self.proposals = std::mem::take(&mut kept.proposals);
        let shared = Arc::new(case.clone());
        for proposal in &mut self.proposals {
            proposal.against = proposal.current.then(|| Arc::clone(&shared));
            proposal.current = false;
        }
        self.open = None;
        self.started = false;
    }

    fn proposal_index(&self, id: &str) -> Result<usize, Refusal> {
        self.proposals
            .iter()
            .position(|proposal| proposal.id == id)
            .ok_or_else(|| Refusal::new(PROPOSAL_UNKNOWN, vec![id.to_owned()]))
    }
}

/// Refused when `proposal` is accepted or rejected.
fn undecided(proposal: &Proposal) -> Result<(), Refusal> {
    match proposal.status {
        ProposalStatus::Open => Ok(()),
        _ => Err(Refusal::new(PROPOSAL_DECIDED, vec![proposal.id.clone()])),
    }
}

/// [`PROPOSAL_NOT_MADE`]: the proposal, the command's place in it from 1,
/// and its own code if it has one.
fn not_made(id: &str, replayed: &Replayed) -> Refusal {
    let mut arguments = vec![id.to_owned(), (replayed.index + 1).to_string()];
    if let Some(RunError::Refused(code)) = &replayed.error {
        arguments.push((*code).to_owned());
    }
    Refusal::new(PROPOSAL_NOT_MADE, arguments)
}

// ===== The rebase (AU2, AU3) =====

impl Review {
    /// Makes every open proposal again on `case`, the case's document after
    /// a change of it outside a proposal: an accept, an edit, Undo, Redo or
    /// Restore (AU2). A proposal made against `case` already, the one open,
    /// and one stale with no case to compare (PP11) are left as they are.
    ///
    /// Each is made again as Make again makes it (PP7) and judged by what
    /// the change of the case touched against what its commands touch: it
    /// becomes current against `case`, with its commands naming the ids they
    /// now give (AU3), or it stays stale with why ([`Proposal::held`]).
    /// Proposals are made again in the order they were made; a proposal
    /// built on another would be made after it, given its ids (AU4).
    ///
    /// The review's revision moves only when a proposal's commands, its ids
    /// or its reason change: whether it is current is worked out at each
    /// revision of the case (PP2), as before.
    pub fn rebase(&mut self, case: &Document, language: &str) -> Vec<Rebased> {
        // Most changes of the case find no proposal to make again: the copy
        // and the view are made only when one is.
        let waiting = self.proposals.iter().any(|proposal| {
            proposal.status == ProposalStatus::Open
                && self.open.as_deref() != Some(proposal.id.as_str())
                && proposal.against.as_deref().is_some_and(|was| was != case)
        });
        if !waiting {
            return Vec::new();
        }
        let case_view = af_gsn::view::view(case, language);
        let shared = Arc::new(case.clone());
        // The case each was made against, its view and what the change of
        // the case touched: the same for every proposal made against it.
        let mut changes: Vec<(Arc<Document>, af_gsn::view::View, Vec<String>)> = Vec::new();
        let mut rebased = Vec::new();
        let mut moved = false;
        for index in 0..self.proposals.len() {
            let proposal = &self.proposals[index];
            if proposal.status != ProposalStatus::Open
                || self.open.as_deref() == Some(proposal.id.as_str())
            {
                continue;
            }
            let Some(was) = proposal.against.clone() else {
                continue;
            };
            if *was == *case {
                continue;
            }
            let known = changes
                .iter()
                .position(|(known, _, _)| Arc::ptr_eq(known, &was) || **known == *was);
            let at = known.unwrap_or_else(|| {
                let was_view = af_gsn::view::view(&was, language);
                let touched = case_touched(&was, &was_view, case, &case_view);
                changes.push((Arc::clone(&was), was_view, touched));
                changes.len() - 1
            });
            let (_, was_view, touched) = &changes[at];
            let again = made_again(
                proposal, &was, was_view, touched, case, &case_view, language,
            );
            let proposal = &mut self.proposals[index];
            match again {
                Ok(Again { steps, renamed }) => {
                    let ids: Vec<(String, String)> = renamed
                        .iter()
                        .filter(|pair| pair.was != pair.is)
                        .map(|pair| (pair.was.clone(), pair.is.clone()))
                        .collect();
                    if proposal.steps != steps || !renamed.is_empty() || proposal.held.is_some() {
                        moved = true;
                    }
                    proposal.steps = steps;
                    compose(&mut proposal.renamed, renamed);
                    proposal.held = None;
                    proposal.against = Some(Arc::clone(&shared));
                    rebased.push(Rebased {
                        id: proposal.id.clone(),
                        ids,
                    });
                }
                Err(held) => {
                    if proposal.held.as_ref() != Some(&held) {
                        proposal.held = Some(held);
                        moved = true;
                    }
                }
            }
        }
        if moved {
            self.revision += 1;
        }
        rebased
    }

    /// The open proposal's elements renamed, with the identifiers `view`,
    /// the proposal as shown, gives them now: the user may change one in it
    /// after the rebase renumbered it (AU3). One given back the identifier
    /// it was filed with, under the same id, is renamed no more.
    pub fn identified(&mut self, view: &af_gsn::view::View) {
        let Some(open) = self.open.clone() else {
            return;
        };
        let Some(proposal) = self
            .proposals
            .iter_mut()
            .find(|proposal| proposal.id == open)
        else {
            return;
        };
        let before = proposal.renamed.clone();
        for pair in &mut proposal.renamed {
            if let Some(node) = view.nodes.iter().find(|node| node.id == pair.is) {
                pair.is_identifier = Some(node.identifier.clone());
            }
        }
        proposal
            .renamed
            .retain(|pair| pair.was != pair.is || pair.was_identifier != pair.is_identifier);
        if proposal.renamed != before {
            self.revision += 1;
        }
    }
}

/// A proposal made again on the case: its commands as they now run, and
/// each element they created that has another id or identifier now.
struct Again {
    steps: Vec<Step>,
    renamed: Vec<Renamed>,
}

/// `proposal`, last made against `was`, made again on `case` (AU2): its
/// commands as they now run, or why it is stale.
fn made_again(
    proposal: &Proposal,
    was: &Document,
    was_view: &af_gsn::view::View,
    touched: &[String],
    case: &Document,
    case_view: &af_gsn::view::View,
    language: &str,
) -> Result<Again, Held> {
    let id = proposal.id.clone();
    let held = |code: &str, mut arguments: Vec<String>| {
        arguments.insert(0, id.clone());
        Held {
            code: code.to_owned(),
            arguments,
        }
    };
    let unmade = |replayed: &Replayed| {
        let refusal = not_made(&id, replayed);
        Held {
            code: refusal.code.to_owned(),
            arguments: refusal.arguments,
        }
    };
    let steps = &proposal.steps;
    let (last, last_records) =
        Session::replayed_each(was.clone(), 0, steps, language).map_err(|r| unmade(&r))?;
    let (now, now_records) =
        Session::replayed_each(case.clone(), 0, steps, language).map_err(|r| unmade(&r))?;
    if now.document() == case {
        return Err(held(PROPOSAL_EMPTY, Vec::new()));
    }
    let last_view = af_gsn::view::view(last.document(), language);
    let now_view = af_gsn::view::view(now.document(), language);
    let named = |element: &str, view: &af_gsn::view::View| {
        let identifier = view
            .nodes
            .iter()
            .find(|node| node.id == element)
            .map(|node| node.identifier.clone());
        let mut arguments = vec![element.to_owned()];
        arguments.extend(identifier);
        arguments
    };
    // A command that does what it did not in its last run: it now creates
    // another number of elements, changes nothing, or reaches an element of
    // the case it did not reach then, as a removal that now takes a node
    // the user added under the one it removes.
    for (index, (step, (then, now_record))) in steps
        .iter()
        .zip(last_records.iter().zip(&now_records))
        .enumerate()
    {
        let place = (index + 1).to_string();
        let made = now_record.as_ref().map_or(0, |record| record.created.len());
        if made != step.created.len() || (then.is_some() && now_record.is_none()) {
            return Err(held(PROPOSAL_REACHES, vec![place]));
        }
        let reached_then = then
            .as_ref()
            .map(|record| reach(record, was, was_view, last.document(), &last_view))
            .unwrap_or_default();
        let reached_now = now_record
            .as_ref()
            .map(|record| reach(record, case, case_view, now.document(), &now_view))
            .unwrap_or_default();
        if let Some(grown) = reached_now
            .iter()
            .find(|element| !reached_then.contains(*element))
        {
            let grown = grown.split(' ').nth(1).unwrap_or(grown);
            let mut arguments = vec![place];
            arguments.extend(named(grown, case_view));
            return Err(held(PROPOSAL_REACHES, arguments));
        }
    }
    // What the change of the case touched, against what the commands name
    // and what their run on the case now changes and deletes.
    let mut theirs: Vec<String> = Vec::new();
    for (step, record) in now.steps().iter().zip(now_records.iter().flatten()) {
        for named in step.command.ids() {
            theirs.extend(named_by(case, case_view, &named));
        }
        theirs.extend(reach(record, case, case_view, now.document(), &now_view));
    }
    if let Some(met) = theirs.iter().find(|element| touched.contains(*element)) {
        // A line is said by the node it leaves, the one it was drawn for.
        let met = met.split(' ').nth(1).unwrap_or(met);
        let view = if case.get(met).is_some() {
            case_view
        } else {
            was_view
        };
        return Err(held(PROPOSAL_CONFLICT, named(met, view)));
    }
    let renamed = renames(steps, &now_records, Some(&last_view), &now_view);
    Ok(Again {
        steps: now.steps(),
        renamed,
    })
}

/// What a change of the case created, changed or deleted, from `was` to
/// `case`, as the nodes, lines and elements it touched: a line removed
/// touches its two ends too, as PP4 has them changed.
fn case_touched(
    was: &Document,
    was_view: &af_gsn::view::View,
    case: &Document,
    case_view: &af_gsn::view::View,
) -> Vec<String> {
    let changes = sacm::compare::changes(was, case);
    let mut touched: Vec<String> = Vec::new();
    for id in changes.created_ids().iter().chain(changes.changed_ids()) {
        touched.extend(touches(case, case_view, was_view, id.as_str()));
    }
    for id in changes.deleted_ids() {
        touched.extend(touches(was, was_view, case_view, id.as_str()));
        touched.extend(ends(was_view, id.as_str()));
    }
    touched
}

/// What of `case` a command's run changed or deleted, by `record`, as
/// nodes, lines and elements: a part it created of a node the case has (a
/// first statement) is that node changed; what it created whole is the
/// proposal's, not the case's, and so is a line to it. `made` is the
/// document the run left.
fn reach(
    record: &ChangeRecord,
    case: &Document,
    case_view: &af_gsn::view::View,
    made: &Document,
    made_view: &af_gsn::view::View,
) -> Vec<String> {
    let mut reached: Vec<String> = Vec::new();
    for id in record.changed.iter().chain(&record.deleted) {
        if case.get(id.as_str()).is_some() {
            reached.extend(touches(case, case_view, made_view, id));
            if record.deleted.contains(id) {
                reached.extend(ends(case_view, id));
            }
        } else {
            reached.extend(touches(made, made_view, case_view, id));
        }
    }
    for id in &record.created {
        reached.extend(touches(made, made_view, case_view, id));
    }
    reached.retain(|key| match key.split(' ').collect::<Vec<_>>()[..] {
        [_, from, to] => case.get(from).is_some() && case.get(to).is_some(),
        _ => case.get(key.as_str()).is_some(),
    });
    // A line of a relationship the proposal made, between nodes the case
    // has (a second parent): its id is made anew at each run, so the line
    // is said by its ends alone.
    for key in &mut reached {
        if let [relationship, from, to] = key.split(' ').collect::<Vec<_>>()[..]
            && case.get(relationship).is_none()
        {
            *key = format!("+ {from} {to}");
        }
    }
    reached.sort();
    reached.dedup();
    reached
}

/// A line as touches are compared: its relationship and its two ends.
fn line(edge: &af_gsn::view::Edge) -> String {
    format!("{} {} {}", edge.relationship, edge.from, edge.to)
}

/// What the element `id` of `document` touches, as nodes, lines and
/// elements, as PP4 maps an element (AU2): the node it is or is a part of;
/// for a relationship, the lines it draws in `view` that `other` does not
/// draw, and those `other` draws that `view` does not, or the relationship
/// itself when the two draw the same; an element no node or line holds
/// stands for itself (a term, a category, a location of evidence), and a
/// package for nothing. A relationship is one SACM element for all the
/// lines of an inference: a Goal added under a Strategy changes it, and
/// touches only the line added.
fn touches(
    document: &Document,
    view: &af_gsn::view::View,
    other: &af_gsn::view::View,
    id: &str,
) -> Vec<String> {
    let Some(first) = document.get(id) else {
        return Vec::new();
    };
    let mut at = Some(first);
    while let Some(element) = at {
        let id = element.id().as_str();
        if view.nodes.iter().any(|node| node.id == id) {
            return vec![id.to_owned()];
        }
        let lines = |view: &af_gsn::view::View| -> Vec<String> {
            view.edges
                .iter()
                .filter(|edge| edge.relationship == id)
                .map(line)
                .collect()
        };
        let drawn = lines(view);
        if !drawn.is_empty() {
            let there = lines(other);
            let differ: Vec<String> = drawn
                .iter()
                .filter(|line| !there.contains(line))
                .chain(there.iter().filter(|line| !drawn.contains(line)))
                .cloned()
                .collect();
            // The same lines on both sides: the relationship itself
            // changed (its order, a text), not a line of it. Said as all its
            // lines, it would take in lines the other side added.
            return if differ.is_empty() {
                vec![id.to_owned()]
            } else {
                differ
            };
        }
        at = element.parent();
    }
    if first.kind().is_package() {
        Vec::new()
    } else {
        vec![first.id().as_str().to_owned()]
    }
}

/// What a command names, as touches are compared: the node it is or is a
/// part of, or the element itself where no node holds it, and nothing for a
/// relationship or a package. A line a command names is by its two nodes,
/// which it names too, and by what its run changes ([`reach`]).
fn named_by(document: &Document, view: &af_gsn::view::View, id: &str) -> Option<String> {
    let first = document.get(id)?;
    let mut at = Some(first);
    while let Some(element) = at {
        let id = element.id().as_str();
        if view.nodes.iter().any(|node| node.id == id) {
            return Some(id.to_owned());
        }
        if view.edges.iter().any(|edge| edge.relationship == id) {
            return None;
        }
        at = element.parent();
    }
    (!first.kind().is_package()).then(|| first.id().as_str().to_owned())
}

/// The two ends of the lines the relationship `id` draws in `view`.
fn ends(view: &af_gsn::view::View, id: &str) -> Vec<String> {
    view.edges
        .iter()
        .filter(|edge| edge.relationship == id)
        .flat_map(|edge| [edge.from.clone(), edge.to.clone()])
        .collect()
}

/// `renamed`, the elements renamed since the proposal was filed, followed
/// by `now`, those renamed by the latest making again: an element renamed
/// twice keeps its first id and identifier and takes its latest.
fn compose(renamed: &mut Vec<Renamed>, now: Vec<Renamed>) {
    // Only what was kept before follows a pair of this making again: two
    // pairs of one making again, `claim_1` to `claim_2` and `claim_2` to
    // `claim_3`, are two elements, not one renamed twice.
    let kept = renamed.len();
    let mut new = Vec::new();
    for pair in now {
        match renamed[..kept].iter_mut().find(|kept| kept.is == pair.was) {
            Some(kept) => {
                kept.is = pair.is;
                kept.is_identifier = pair.is_identifier;
            }
            None => new.push(pair),
        }
    }
    renamed.extend(new);
    renamed.retain(|pair| pair.was != pair.is || pair.was_identifier != pair.is_identifier);
}

/// Each element `steps` created that `records`, their run this time, gave
/// another id or identifier: identifiers from `then`, the view of their last
/// run when there is one, and `now`, the view of this one.
fn renames(
    steps: &[Step],
    records: &[Option<ChangeRecord>],
    then: Option<&af_gsn::view::View>,
    now: &af_gsn::view::View,
) -> Vec<Renamed> {
    let identifier = |view: &af_gsn::view::View, id: &str| {
        view.nodes
            .iter()
            .find(|node| node.id == id)
            .map(|node| node.identifier.clone())
    };
    steps
        .iter()
        .zip(records)
        .flat_map(|(step, record)| {
            let made = record
                .as_ref()
                .map(|record| record.created.clone())
                .unwrap_or_default();
            step.created.iter().cloned().zip(made).collect::<Vec<_>>()
        })
        .map(|(was, is)| Renamed {
            was_identifier: then.and_then(|view| identifier(view, &was)),
            is_identifier: identifier(now, &is),
            was,
            is,
        })
        .filter(|pair| {
            pair.was != pair.is || (then.is_some() && pair.was_identifier != pair.is_identifier)
        })
        .collect()
}
