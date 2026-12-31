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

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use af_session::{ChangeRecord, Replayed, RunError, Session, Step};
use sacm::model::Document;
use serde::{Deserialize, Serialize};

use crate::{Case, FINDING_UNKNOWN, ID_MAX, Refusal, Review, highest, text};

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
/// the rules' code if they gave one (DL9); for AF-EDIT-068, then the ids
/// of the away elements that cite what the removal would delete (W63), and
/// for AF-EDIT-072 those that cite the interface citations clearing a
/// public mark would remove (W67); for AF-EDIT-015 refused for what a line
/// holds, the relationship's id and what it holds, such as `assumed`
/// (#940), and for `reasoning` the id of the element it names.
pub const COMMAND_REFUSED: &str = "AF-REVIEW-028";
/// A command of a proposal filed whole names an element neither in the
/// case nor given by an earlier command's `created`: its place from 1, and
/// the id (DL9).
pub const ELEMENT_UNKNOWN: &str = "AF-REVIEW-029";
/// A command of a proposal names `$name`, a local name, that no earlier
/// command of it gave with `as` (#999): its place from 1, and the name as
/// given, with its `$`.
pub const LOCAL_NAME_UNKNOWN: &str = "AF-REVIEW-052";
/// Two commands of a proposal give the same local name with `as` (#999):
/// the second's place from 1, and the name.
pub const LOCAL_NAME_TWICE: &str = "AF-REVIEW-053";
/// A command of a proposal gives a local name with `as` and creates nothing
/// for it to stand for (#999): its place from 1, and the name.
pub const LOCAL_NAME_NOTHING: &str = "AF-REVIEW-054";
/// Made again after the case changed, the proposal meets the change: the
/// case created, changed or deleted a node, line or element that one of its
/// commands names or now changes or deletes (AU2). The proposal, and that
/// element's id, with its identifier when it is a node.
pub const PROPOSAL_CONFLICT: &str = "AF-REVIEW-030";
/// Made again after the case changed, a command of the proposal does what
/// it did not in its last run (AU2): the proposal, the command's place from
/// 1, and the id of a node, line or element it now changes or deletes, with
/// its identifier when it is a node; none when it now creates a different
/// number of elements or changes nothing, or names by its place another
/// description of a node than it did, or one not known to be the same
/// (#1750).
pub const PROPOSAL_REACHES: &str = "AF-REVIEW-031";
/// The proposal is built on another not yet accepted (AU4): it is accepted
/// with that one, as a chain, or after it. The proposal, and the one it is
/// after.
pub const PROPOSAL_AFTER: &str = "AF-REVIEW-032";
/// The proposal it is built on is rejected, removed or stale (AU4), so it
/// is stale too. The proposal, and the one it is after.
pub const PROPOSAL_AFTER_GONE: &str = "AF-REVIEW-033";
/// The proposal it is built on was edited since it was made (AU4): it is
/// stale until made again on that one as it is now. The proposal, and the
/// one it is after.
pub const PROPOSAL_AFTER_EDITED: &str = "AF-REVIEW-034";
/// The proposal is a new pattern (TP18 b; pattern templates plan, T8): it
/// changes nothing in the case, so it is not shown on it, accepted into it,
/// or built on; accepted, the application opens it as a new pattern. A
/// proposal of commands named where a new pattern's is wanted is refused so
/// too. The proposal is the argument.
pub const PROPOSAL_PATTERN: &str = "AF-REVIEW-041";
/// Why an agent's proposal is proposed is the agent's, given with
/// `propose` (AU8): it is not changed in the interface. The proposal is the
/// argument.
pub const PROPOSAL_WHY_AGENTS: &str = "AF-REVIEW-043";
/// A linked file the proposal was made with (module files plan SF6) is
/// not read now with the same bytes: changed, not there, refused, or not
/// read again in this opening. The proposal is stale until made again.
/// The proposal, and the file's `href` document part.
pub const PROPOSAL_LINKED_CHANGED: &str = "AF-REVIEW-044";
/// A file the proposal's commands cite had no name from the folder the case
/// was saved to (module files plan SF8, #1823): its citation would name
/// whatever is under that name there. The proposal is stale, and not made
/// again. The proposal, and the file's `href` document part.
pub const PROPOSAL_CITED_UNNAMED: &str = "AF-REVIEW-077";
/// The proposal was accepted, and what it changed is in the case, or it is
/// not known to have been undone: it is not opened again (#1655).
pub const PROPOSAL_IN_CASE: &str = "AF-REVIEW-075";
/// Not a refusal: a relationship the proposal gives other premises, by a
/// removal, a move, a connection or an add, keeps its description, which
/// was written for the premises it had and may still name one taken out
/// (W18, W25; #929, #936). What the application's status line says of a
/// removal, said to an agent.
pub const DESCRIPTION_KEPT: &str = "AF-REVIEW-042";

/// The relationships of `case` that `made` keeps with other premises and a
/// description (W25, #936): each as its SACM id and that of what it is to,
/// in the order of `made`. A relationship whose premises are the same, in
/// any order, is not one.
pub fn kept_descriptions(case: &Document, made: &Document) -> Vec<(String, String)> {
    fn premises(element: sacm::model::SacmElement<'_>) -> Vec<String> {
        let mut ids: Vec<String> = element
            .sources()
            .iter()
            .map(|id| id.as_str().to_owned())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
    made.elements()
        .filter(|element| {
            element
                .kind()
                .is_a(sacm::model::AbstractClass::AssertedRelationship)
                && element.descriptions().next().is_some()
        })
        .filter_map(|element| {
            let before = case.get(element.id().as_str())?;
            if premises(before) == premises(element) {
                return None;
            }
            Some((
                element.id().as_str().to_owned(),
                element.target()?.as_str().to_owned(),
            ))
        })
        .collect()
}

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

/// A file the case cites by `href`, read beside it (module files plan
/// SF6): its `href`'s document part as written, and the SHA-256 digest of
/// its bytes as read, `sha256:` and hex.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LinkedDigest {
    pub document: String,
    pub digest: String,
}

/// How an accept left a proposal built on what it accepted (AU4, #1655):
/// the proposal it was built on, and its commands then, which run on what
/// that one leaves. Not kept in a report or a copy: an accept read back is
/// not known to be undone.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Handed {
    from: String,
    steps: Vec<Step>,
}

/// A proposal (PP1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    /// `P1`, `P2`, …: never reused in a review.
    pub id: String,
    /// The findings it answers, each once, in the order given (#1929): none,
    /// one or several. A recovery copy of before that named one alone.
    #[serde(default, deserialize_with = "one_or_several")]
    pub answers: Vec<String>,
    /// Its commands, in order, with the ids each created.
    pub steps: Vec<Step>,
    /// Who made it, if they gave a name.
    pub by: Option<String>,
    pub made_at: f64,
    pub edited_at: Option<f64>,
    #[serde(flatten)]
    pub status: ProposalStatus,
    /// The MCP client that filed it for its user's agent (MF8, RA16), as
    /// it names itself, [`UNNAMED_CLIENT`](crate::UNNAMED_CLIENT) for one
    /// with no name (#965); `None` for a person's, filed in the interface.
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
    /// The open proposal it is built on (AU4): its commands run on the case
    /// as that one leaves it, and may name what that one created. `None`
    /// once that one is accepted, when the case is what it was made on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// What it was built on before that was accepted, while it was current:
    /// built on it again once that is opened again (#1655).
    #[serde(skip)]
    pub(crate) handed: Option<Handed>,
    /// The case it was made against: `None` for one restored from a copy
    /// that was stale then, which stays stale until made again (PP2).
    /// Shared with every proposal made against the same case: the rebase
    /// makes them all against one copy (AU2).
    #[serde(skip)]
    pub(crate) against: Option<Arc<Document>>,
    /// A new pattern's file text (TP18 b; T8): the proposal is a pattern of
    /// its own, not a change of the case, and has no commands. It is never
    /// stale, as nothing in the case is under it; accepted
    /// ([`Review::accept_pattern`]), the application opens the text as a
    /// new pattern with no file, which the user saves where they choose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// Why it is proposed (AU8), as whoever proposed it wrote it: an agent
    /// with `propose`, a person in the Review tab. `None` for none given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// The linked files read when it was made, or last edited or made
    /// again, with their digests (SF6): it is current only while each is
    /// read with the same digest. Empty for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked: Vec<LinkedDigest>,
    /// The files its commands cite that had no name from a folder the case
    /// was saved to, by their `href`s' document parts, kept as they were
    /// written (SF8, #1823): not empty, it is stale and not made again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unnamed: Vec<String>,
}

/// What a proposal answers as a recovery copy holds it: a list, or, from a
/// build that knew one finding alone, its id or null.
fn one_or_several<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Kept {
        One(String),
        Several(Vec<String>),
    }
    Ok(match Option::<Kept>::deserialize(from)? {
        None => Vec::new(),
        Some(Kept::One(id)) => vec![id],
        Some(Kept::Several(ids)) => each_once(&ids),
    })
}

/// `ids`, each once, in the order given.
fn each_once(ids: &[String]) -> Vec<String> {
    let mut once: Vec<String> = Vec::with_capacity(ids.len());
    for id in ids {
        if !once.contains(id) {
            once.push(id.clone());
        }
    }
    once
}

impl Proposal {
    /// Whether it answers the finding `id`.
    pub fn answers_finding(&self, id: &str) -> bool {
        self.answers.iter().any(|answered| answered == id)
    }

    /// A proposal as a report or a copy keeps it: made against no case yet,
    /// until [`Review::restore`] takes it in.
    pub(crate) fn kept_as(
        id: String,
        answers: Vec<String>,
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
            after: None,
            handed: None,
            against: None,
            pattern: None,
            why: None,
            linked: Vec::new(),
            unnamed: Vec::new(),
        }
    }

    /// The case it was made against, when it is known.
    pub fn against(&self) -> Option<&Document> {
        self.against.as_deref()
    }

    /// Whether it is a new pattern (TP18 b), not a change of the case.
    pub fn is_pattern(&self) -> bool {
        self.pattern.is_some()
    }

    /// Whether the case's change that made `made` accepted it.
    fn accepted_at(&self, made: u32) -> bool {
        matches!(self.status, ProposalStatus::Accepted { revision, .. } if revision == Some(made))
    }
}

/// The case as it is, compared once with each case the review's proposals
/// were made against ([`Review::case_now`]). It borrows the review, so it
/// is never kept past a change of it.
pub struct CaseNow<'a> {
    same: Vec<(*const Document, bool)>,
    _review: std::marker::PhantomData<&'a Review>,
}

/// What [`Review::judged_now`] compared: for each case a proposal that
/// waits, or one it is built on, was made against, and each case they were
/// last judged on, whether the two are the same.
#[derive(Debug, Default)]
pub struct JudgedNow {
    same: Vec<((*const Document, u32), bool)>,
    known: Vec<u32>,
}

impl CaseNow<'_> {
    fn is(&self, against: &Option<Arc<Document>>) -> bool {
        against.as_ref().is_some_and(|against| {
            let at = Arc::as_ptr(against);
            self.same.iter().any(|(known, same)| *known == at && *same)
        })
    }
}

/// A proposal against the case as it is (PP2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposalState {
    Current,
    Stale,
}

/// The document part of the file a command of `step` cites.
fn cited_part(step: &Step) -> Option<&str> {
    match &step.command {
        af_session::Command::AddAway { cites, .. } => cites.split_once('#').map(|(part, _)| part),
        _ => None,
    }
}

/// The file a command of `step` cites, by the name `to` gives it (SF8), and
/// whether it had to be named anew.
fn name_anew(step: &mut Step, to: &impl Fn(&str) -> Option<String>) -> bool {
    if let af_session::Command::AddAway { cites, .. } = &mut step.command
        && let Some((part, id)) = cites.split_once('#')
        && let Some(to) = to(part)
    {
        *cites = format!("{to}#{id}");
        return true;
    }
    false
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
    /// against the case all the same. One built on another (AU4) is current
    /// only while that one is undecided and current too.
    pub fn proposal_state(&self, proposal: &Proposal, case: &Document) -> ProposalState {
        self.state_with(proposal, &|against| against.as_deref() == Some(case))
    }

    /// The case as it is, compared once with each case the proposals were
    /// made against: for reading every proposal's state at once
    /// ([`Review::state_now`], [`Review::stale_reason_now`]), where each
    /// whole comparison of two documents takes milliseconds at size.
    pub fn case_now(&self, case: &Document) -> CaseNow<'_> {
        let mut same: Vec<(*const Document, bool)> = Vec::new();
        for proposal in &self.proposals {
            if let Some(against) = &proposal.against {
                let at = Arc::as_ptr(against);
                if !same.iter().any(|(known, _)| *known == at) {
                    same.push((at, **against == *case));
                }
            }
        }
        CaseNow {
            same,
            _review: std::marker::PhantomData,
        }
    }

    /// [`Review::proposal_state`] against the case `now` was made of.
    pub fn state_now(&self, proposal: &Proposal, now: &CaseNow<'_>) -> ProposalState {
        self.state_with(proposal, &|against| now.is(against))
    }

    /// [`Review::stale_reason`] against the case `now` was made of.
    pub fn stale_reason_now(&self, proposal: &Proposal, now: &CaseNow<'_>) -> Option<Held> {
        self.stale_reason_with(proposal, &|against| now.is(against))
    }

    /// [`Review::proposal_state`], `is_case` telling whether a case a
    /// proposal was made against is the case as it is.
    fn state_with(
        &self,
        proposal: &Proposal,
        is_case: &dyn Fn(&Option<Arc<Document>>) -> bool,
    ) -> ProposalState {
        // A new pattern changes nothing in the case: no change of it makes
        // the pattern stale (TP18 b).
        if proposal.is_pattern() {
            return ProposalState::Current;
        }
        // Walked up, never more steps than there are proposals: a review
        // read in is checked to have none built on itself, but a loop is
        // never followed.
        let mut at = proposal;
        for _ in 0..=self.proposals.len() {
            if !is_case(&at.against) || !at.unnamed.is_empty() || self.linked_changed(at).is_some()
            {
                return ProposalState::Stale;
            }
            match at.after.as_deref().map(|after| self.proposal(after)) {
                None => return ProposalState::Current,
                Some(Some(after)) if after.status == ProposalStatus::Open => at = after,
                Some(_) => return ProposalState::Stale,
            }
        }
        ProposalState::Stale
    }

    /// Whether each proposal built on another names one made before it,
    /// as a review this build made does (AU4): one read from a report or a
    /// copy that does not is refused.
    pub fn after_in_order(&self) -> bool {
        self.proposals.iter().enumerate().all(|(index, proposal)| {
            proposal.after.as_ref().is_none_or(|after| {
                self.proposals[..index]
                    .iter()
                    .any(|before| &before.id == after)
            })
        })
    }

    /// The linked files read now, with their digests (SF6), as the shell
    /// gives them after each is read, fails or is forgotten: a proposal
    /// made with one read otherwise is stale. Not a change to save.
    pub fn set_linked(&mut self, now: Vec<LinkedDigest>) {
        if self.linked_now != now {
            self.linked_now = now;
            self.revision += 1;
            self.shown += 1;
        }
    }

    /// The linked files read now, as [`Review::set_linked`] gave them.
    pub fn linked_now(&self) -> &[LinkedDigest] {
        &self.linked_now
    }

    /// The linked files the report opened or the recovery copy restored
    /// recorded as read when it was saved (SF6), for saying which changed
    /// since.
    pub fn linked_recorded(&self) -> &[LinkedDigest] {
        &self.linked_recorded
    }

    /// Sets what [`Review::linked_recorded`] gives.
    pub fn set_linked_recorded(&mut self, recorded: Vec<LinkedDigest>) {
        self.linked_recorded = recorded;
    }

    /// The document part of every linked file the proposals were made with
    /// or their commands cite: what a save to another folder names anew with
    /// the case's (SF8). A file may be given more than once.
    pub fn linked_parts(&self) -> Vec<String> {
        self.proposals
            .iter()
            .flat_map(|proposal| {
                let handed = proposal.handed.iter().flat_map(|handed| &handed.steps);
                let cited = proposal.steps.iter().chain(handed);
                let cited = cited.filter_map(cited_part).map(str::to_owned);
                let read = proposal.linked.iter().map(|linked| linked.document.clone());
                read.chain(cited)
            })
            .collect()
    }

    /// Each case a proposal was made against, once for those that share it.
    pub fn cases(&self) -> impl Iterator<Item = &Document> {
        let mut seen: Vec<*const Document> = Vec::new();
        self.proposals
            .iter()
            .filter_map(|proposal| proposal.against.as_ref())
            .filter(move |against| {
                let at = Arc::as_ptr(against);
                let new = !seen.contains(&at);
                if new {
                    seen.push(at);
                }
                new
            })
            .map(AsRef::as_ref)
    }

    /// The proposals' linked files, the elements of a linked file their
    /// commands cite (`part#id`), and the cases they were made against,
    /// under the document parts a save to another folder rewrote them to
    /// (SF8): each names the same file, so a proposal is as current after it
    /// as before. A case `follows` says is not true of holds a reference that
    /// would name another file from there, as a state undo would return to: a
    /// proposal made against it is stale until made again (PP2). A file a
    /// command cites that `documents` does not tell, while `moves` says that
    /// its name is another file's from another folder, has no name there: the
    /// proposal keeps it as written, and is not made again (#1823).
    pub fn rename_linked(
        &mut self,
        documents: &[af_session::Relinked],
        follows: impl Fn(&Document) -> bool,
        moves: impl Fn(&str) -> bool,
    ) {
        let to = |part: &str| {
            documents
                .iter()
                .find(|each| each.from == part && each.from != each.to)
                .map(|each| each.to.clone())
        };
        // Proposals made against one case still share it.
        let mut cases: Vec<(Arc<Document>, Option<Arc<Document>>)> = Vec::new();
        for proposal in &mut self.proposals {
            let Some(against) = &proposal.against else {
                continue;
            };
            let known = cases.iter().find(|(was, _)| Arc::ptr_eq(was, against));
            let now = known.map(|(_, now)| now.clone()).unwrap_or_else(|| {
                let mut now = (**against).clone();
                let now = follows(&now)
                    .then(|| match af_session::relinked(&mut now, documents) {
                        Ok(Some(_)) => Some(Arc::new(now)),
                        Ok(None) => Some(Arc::clone(against)),
                        Err(_) => None,
                    })
                    .flatten();
                cases.push((Arc::clone(against), now.clone()));
                now
            });
            proposal.against = now;
        }
        let mut renamed = false;
        for proposal in &mut self.proposals {
            let handed = proposal.handed.iter().flat_map(|handed| &handed.steps);
            for part in proposal.steps.iter().chain(handed).filter_map(cited_part) {
                if moves(part)
                    && !documents.iter().any(|each| each.from == part)
                    && !proposal.unnamed.iter().any(|known| known == part)
                {
                    proposal.unnamed.push(part.to_owned());
                    renamed = true;
                }
            }
            // One with no name before names no file told of now.
            let unnamed = &proposal.unnamed;
            let to = |part: &str| to(part).filter(|_| !unnamed.iter().any(|known| known == part));
            // What it was as the one it was built on was accepted: compared
            // with what it is once that is open again (#1655).
            for step in proposal
                .handed
                .iter_mut()
                .flat_map(|handed| &mut handed.steps)
            {
                name_anew(step, &to);
            }
            for linked in &mut proposal.linked {
                if let Some(to) = to(&linked.document) {
                    linked.document = to;
                    renamed = true;
                }
            }
            for step in &mut proposal.steps {
                renamed |= name_anew(step, &to);
            }
        }
        for linked in &mut self.linked_recorded {
            if let Some(to) = to(&linked.document) {
                linked.document = to;
            }
        }
        // A change to save only when a proposal changed.
        if renamed {
            self.revision += 1;
        }
    }

    /// The first linked file `proposal` was made with that is not read now
    /// with the same digest (SF6).
    fn linked_changed<'p>(&self, proposal: &'p Proposal) -> Option<&'p str> {
        proposal
            .linked
            .iter()
            .find(|made| !self.linked_now.contains(made))
            .map(|made| made.document.as_str())
    }

    /// Why `proposal` is stale against `case`, while it is and is
    /// undecided: the reason the case's last change gave (AU2), or, built
    /// on one that is rejected, removed or stale, that one (AU4).
    pub fn stale_reason(&self, proposal: &Proposal, case: &Document) -> Option<Held> {
        self.stale_reason_with(proposal, &|against| against.as_deref() == Some(case))
    }

    fn stale_reason_with(
        &self,
        proposal: &Proposal,
        is_case: &dyn Fn(&Option<Arc<Document>>) -> bool,
    ) -> Option<Held> {
        if proposal.status != ProposalStatus::Open
            || self.state_with(proposal, is_case) == ProposalState::Current
        {
            return None;
        }
        // SF8: what making it again would not help, first.
        if let Some(refusal) = cites_unnamed(proposal) {
            return Some(Held {
                code: refusal.code.to_owned(),
                arguments: refusal.arguments,
            });
        }
        // SF6: a linked file it was made with that is not read now as it
        // was, before any reason the case's last change gave.
        if let Some(part) = self.linked_changed(proposal) {
            return Some(Held {
                code: PROPOSAL_LINKED_CHANGED.to_owned(),
                arguments: vec![proposal.id.clone(), part.to_owned()],
            });
        }
        if let Some(held) = &proposal.held {
            return Some(held.clone());
        }
        // Built on one gone, decided or stale: that one. Built on one
        // current, it waits to be made again on it, with no reason more.
        let after = proposal.after.as_ref()?;
        let current = self.proposal(after).is_some_and(|built_on| {
            built_on.status == ProposalStatus::Open
                && self.state_with(built_on, is_case) == ProposalState::Current
        });
        (!current).then(|| Held {
            code: PROPOSAL_AFTER_GONE.to_owned(),
            arguments: vec![proposal.id.clone(), after.clone()],
        })
    }

    /// The proposals built on `id` (AU4), in the order they were made.
    pub fn after(&self, id: &str) -> Vec<&Proposal> {
        self.proposals
            .iter()
            .filter(|proposal| proposal.after.as_deref() == Some(id))
            .collect()
    }

    /// The chain from `id` (AU4): it, then the one undecided proposal built
    /// on it, and on that one, for as long as there is exactly one. Where
    /// two are built on one, the chain stops there: each was made on that
    /// one, not on the other, and is accepted on its own.
    pub fn chain(&self, id: &str) -> Vec<String> {
        let mut chain = vec![id.to_owned()];
        loop {
            let last = chain.last().map(String::as_str).unwrap_or(id);
            let next: Vec<&Proposal> = self
                .after(last)
                .into_iter()
                .filter(|proposal| proposal.status == ProposalStatus::Open)
                .collect();
            match next[..] {
                [only] => chain.push(only.id.clone()),
                _ => return chain,
            }
        }
    }

    /// What `case` becomes with the proposal `id` and every one it is built
    /// on (AU4), each made again on what the one before leaves, the first on
    /// `case`; with what each leaves, in order. Each must be undecided and
    /// current.
    ///
    /// # Errors
    ///
    /// [`PROPOSAL_UNKNOWN`], [`PROPOSAL_DECIDED`], [`PROPOSAL_STALE`]
    /// naming the proposal of the chain it is about, or
    /// [`PROPOSAL_NOT_MADE`].
    pub fn leaves(
        &self,
        id: &str,
        case: &Document,
        language: &str,
    ) -> Result<Vec<(String, Document)>, Refusal> {
        let mut chain = Vec::new();
        let mut at = Some(id.to_owned());
        while let Some(this) = at {
            if chain.contains(&this) {
                break;
            }
            let proposal = self
                .proposal(&this)
                .ok_or_else(|| Refusal::new(PROPOSAL_UNKNOWN, vec![this.clone()]))?;
            undecided(proposal)?;
            if self.proposal_state(proposal, case) == ProposalState::Stale {
                return Err(Refusal::new(PROPOSAL_STALE, vec![this.clone()]));
            }
            at = proposal.after.clone();
            chain.push(this);
        }
        chain.reverse();
        let mut document = case.clone();
        let mut left = Vec::with_capacity(chain.len());
        for this in chain {
            let steps = &self
                .proposal(&this)
                .map(|p| p.steps.clone())
                .unwrap_or_default();
            document = Session::replayed(document, 0, steps, language)
                .map_err(|replayed| not_made(&this, &replayed))?
                .document()
                .clone();
            left.push((this, document.clone()));
        }
        Ok(left)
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
        let id = self.new_proposal_id();
        self.proposals.push(Proposal {
            id: id.clone(),
            answers: answers.map(str::to_owned).into_iter().collect(),
            steps: Vec::new(),
            by: text(by),
            made_at: at,
            edited_at: None,
            status: ProposalStatus::Open,
            client: None,
            current: false,
            renamed: Vec::new(),
            held: None,
            after: None,
            handed: None,
            against: Some(Arc::new(case.clone())),
            pattern: None,
            why: None,
            linked: self.linked_now.clone(),
            unnamed: Vec::new(),
        });
        self.open = Some(id);
        self.started = true;
        self.opened_steps = Vec::new();
        self.built_while_open = Vec::new();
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
        Self::made_kept(case, steps, language).map(|(session, created, _, _)| (session, created))
    }

    /// As [`Review::made`], with each command that changed the case as it
    /// ran, by the place, from 0, of its step: the ids it names those the
    /// case and the steps before it gave, as `made` paired them. What a
    /// check of the steps asks of the elements they name (#1366).
    ///
    /// # Errors
    ///
    /// As [`Review::made`].
    pub fn made_run(case: &Document, steps: &[Step], language: &str) -> Result<Made, Refusal> {
        Self::made_kept(case, steps, language)
            .map(|(session, created, _, run)| (session, created, run))
    }

    /// `steps` with their local names resolved (#999): `names` gives, for
    /// each step, the name its command's `as` gave, if any. Each command is
    /// run in turn on the case it will be made on (the case now, or the case
    /// at the state `then` the agent read; on what `after` leaves there when
    /// given), a name standing for the first element its command creates,
    /// the node an add adds. An id `$name` is then the id that element has,
    /// and a named step with no `created` is given what it creates there;
    /// one with `created`, which an agent copied, keeps it, and the name is
    /// the id given there for that element. So the steps are as an agent
    /// that previewed each and copied the ids would give them, and are
    /// made, filed and made again on the case as those are. Steps without a
    /// name or a `$` are given back as they are.
    ///
    /// # Errors
    ///
    /// [`LOCAL_NAME_TWICE`], [`LOCAL_NAME_UNKNOWN`] and
    /// [`LOCAL_NAME_NOTHING`], the first in the order of the steps;
    /// [`COMMAND_REFUSED`] for a named step whose `created` does not pair
    /// with what it creates; and what [`Review::leaves`] refuses for
    /// `after`. A command the rules refuse is not: the steps are given back
    /// resolved as far as it, for [`Review::made`] to refuse it in full.
    pub fn named(
        &self,
        mut steps: Vec<Step>,
        names: &[Option<String>],
        after: Option<&str>,
        then: Option<&Document>,
        case: &Document,
        language: &str,
    ) -> Result<Vec<Step>, Refusal> {
        let local = |id: &String| id.starts_with('$');
        let any = names.iter().any(Option::is_some)
            || steps
                .iter()
                .any(|step| step.command.ids().iter().any(local));
        if !any {
            return Ok(steps);
        }
        let base = match (then, after) {
            (None, None) => case.clone(),
            (None, Some(after)) => self
                .leaves(after, case, language)?
                .pop()
                .map_or_else(|| case.clone(), |(_, document)| document),
            (Some(then), None) => then.clone(),
            (Some(then), Some(after)) => self
                .left_then(after, then, language)
                .map_or_else(|| then.clone(), |(left, _)| left),
        };
        let mut session = Session::unbounded(base, 0);
        // Each name, `$` and all, to the id the steps are given for it: the
        // id its command creates, or the id the agent gave for that in the
        // command's `created`, which `made` takes as it.
        let mut named: HashMap<String, String> = HashMap::new();
        // Each id an agent gave in a `created`, to the id its element has
        // here, as `made` pairs them: to run the commands as it will.
        let mut paired: HashMap<String, String> = HashMap::new();
        for (index, step) in steps.iter_mut().enumerate() {
            let place = (index + 1).to_string();
            if let Some(unknown) = step
                .command
                .ids()
                .into_iter()
                .find(|id| local(id) && !named.contains_key(id))
            {
                return Err(Refusal::new(LOCAL_NAME_UNKNOWN, vec![place, unknown]));
            }
            let kept = step.command.with_ids(&named);
            let command = kept.with_ids(&paired);
            // Refused, it is left to [`Review::made`], which says why in
            // full: the commands before it run there as they ran here.
            let Ok(record) = session.run(&command, language) else {
                step.command = kept;
                return Ok(steps);
            };
            let given = record
                .as_ref()
                .map(|record| record.given.clone())
                .unwrap_or_default();
            let name = names.get(index).and_then(Option::as_ref);
            // What stands for the element a name names: the id the step
            // gives for its first.
            let mut first = given.first().cloned();
            if step.created.is_empty() {
                if name.is_some() {
                    step.created.clone_from(&given);
                }
            } else {
                match record
                    .as_ref()
                    .and_then(|record| record.pairing(&step.created))
                {
                    Some(made) => {
                        first = given
                            .first()
                            .and_then(|id| made.iter().position(|each| each == id))
                            .and_then(|at| step.created.get(at).cloned());
                        for (was, is) in step.created.iter().zip(made) {
                            if was != is {
                                paired.insert(was.clone(), is.clone());
                            }
                        }
                    }
                    // Ids that do not pair stand for nothing a name could:
                    // refused as `made` refuses them when a later command
                    // names one.
                    None if name.is_some() => {
                        return Err(Refusal::new(COMMAND_REFUSED, vec![place]));
                    }
                    None => {}
                }
            }
            if let Some(name) = name {
                let key = format!("${name}");
                if named.contains_key(&key) {
                    return Err(Refusal::new(LOCAL_NAME_TWICE, vec![place, name.clone()]));
                }
                let Some(first) = first else {
                    return Err(Refusal::new(LOCAL_NAME_NOTHING, vec![place, name.clone()]));
                };
                named.insert(key, first);
            }
            step.command = kept;
        }
        Ok(steps)
    }

    /// [`Review::made`], with the place in `steps`, from 0, of each step
    /// the session kept: a command that changes nothing is not kept.
    fn made_kept(case: &Document, steps: &[Step], language: &str) -> Result<Kept, Refusal> {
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
        let mut kept = Vec::with_capacity(steps.len());
        let mut ran = Vec::with_capacity(steps.len());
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
            // #940: the line a change of premises is refused for.
            let (run, held) = af_gsn::commands::watched(|| session.run(&command, language));
            let record = run.map_err(|error| {
                let mut refusal = refused(index, Some(error));
                // #940: refused for what a line holds, a declaration among
                // them, it names that relationship and what it holds.
                if refusal.arguments.get(1).map(String::as_str)
                    == Some(af_gsn::commands::Refusal::Entangled.code())
                    && let Some(held) = held
                {
                    refusal
                        .arguments
                        .push(held.relationship.as_str().to_owned());
                    refusal.arguments.push(held.holding.as_str().to_owned());
                    // The reasoning the diagram does not show at it.
                    refusal
                        .arguments
                        .extend(held.hidden.map(|hidden| hidden.as_str().to_owned()));
                }
                // W63 (MX13): a removal refused for the away elements that
                // cite what it would delete names them, after the code.
                if let af_session::Command::Remove { element } = &command
                    && refusal.arguments.get(1).map(String::as_str)
                        == Some(af_gsn::commands::Refusal::CitedByAway.code())
                {
                    let view = af_gsn::view::view(session.document(), language);
                    refusal.arguments.extend(af_gsn::commands::removal_citers(
                        session.document(),
                        &view,
                        element,
                    ));
                }
                // W67 (MX16): clearing a public mark refused for the away
                // elements that cite its interface citations names them.
                if let af_session::Command::SetPublic {
                    element,
                    public: false,
                    module,
                } = &command
                    && refusal.arguments.get(1).map(String::as_str)
                        == Some(af_gsn::commands::Refusal::PublicCitedByAway.code())
                {
                    let view = af_gsn::view::view(session.document(), language);
                    refusal.arguments.extend(af_gsn::commands::public_citers_in(
                        session.document(),
                        &view,
                        element,
                        module.as_deref(),
                    ));
                }
                refusal
            })?;
            if record.is_some() {
                kept.push(index);
                ran.push((index, command.clone()));
            }
            given.extend(step.created.iter().map(String::as_str));
            if !step.created.is_empty() {
                match record
                    .as_ref()
                    .and_then(|record| record.pairing(&step.created))
                {
                    Some(made) => {
                        for (was, is) in step.created.iter().zip(made) {
                            if was != is {
                                ids.insert(was.clone(), is.clone());
                            }
                        }
                    }
                    None => {
                        let named = steps[index + 1..]
                            .iter()
                            .any(|later| step.created.iter().any(|id| later.command.names(id)));
                        if named {
                            return Err(refused(index, None));
                        }
                    }
                }
            }
            created.push(record.map(|record| record.given).unwrap_or_default());
        }
        if session.document() == case {
            return Err(Refusal::new(PROPOSAL_EMPTY, Vec::new()));
        }
        Ok((session, created, kept, ran))
    }

    /// Files a proposal whole against `case`, from `made`, the session
    /// [`Review::made`] gave for its commands on `case` (DL9): answering the
    /// findings `answers`, none, one or several (#1929), by `by` and stamped with `client`, the MCP
    /// client that filed it (MF8). It is not opened: the user opens, accepts
    /// or rejects it. Taken while another is open (AU5): `case` is the case,
    /// not the open proposal, which is not touched. Built on the proposal
    /// `after` (AU4), `made` is its commands on what that one leaves
    /// ([`Review::leaves`]), and it is made against `case` with it.
    ///
    /// # Errors
    ///
    /// [`FINDING_UNKNOWN`] for a finding the review has not; for `after`,
    /// as [`Review::leaves`].
    #[allow(clippy::too_many_arguments)]
    pub fn propose(
        &mut self,
        case: &Document,
        made: &Session,
        answers: &[String],
        by: Option<&str>,
        client: Option<&str>,
        after: Option<&str>,
        why: Option<&str>,
        at: f64,
    ) -> Result<&Proposal, Refusal> {
        self.answerable(answers)?;
        if let Some(after) = after {
            let proposal = self
                .proposal(after)
                .ok_or_else(|| Refusal::new(PROPOSAL_UNKNOWN, vec![after.to_owned()]))?;
            undecided(proposal)?;
            if proposal.is_pattern() {
                return Err(Refusal::new(PROPOSAL_PATTERN, vec![after.to_owned()]));
            }
            if self.proposal_state(proposal, case) == ProposalState::Stale {
                return Err(Refusal::new(PROPOSAL_STALE, vec![after.to_owned()]));
            }
        }
        let id = self.new_proposal_id();
        // Built on the one the user has open, or on one built on it, it is
        // made on that one as it is now (#974): an edit after this holds it
        // stale at the close.
        if let Some(after) = after
            && let Some(open) = self.open.clone()
            && self.chain_reaches(after, &open)
        {
            let then = self
                .proposal(&open)
                .map(|proposal| proposal.steps.clone())
                .unwrap_or_default();
            self.built_while_open.push((id.clone(), then));
        }
        self.proposals.push(Proposal {
            id,
            answers: each_once(answers),
            steps: made.steps(),
            by: text(by),
            made_at: at,
            edited_at: None,
            status: ProposalStatus::Open,
            client: crate::client_of(client),
            current: false,
            renamed: Vec::new(),
            held: None,
            after: after.map(str::to_owned),
            handed: None,
            against: Some(Arc::new(case.clone())),
            pattern: None,
            why: text(why),
            linked: self.linked_now.clone(),
            unnamed: Vec::new(),
        });
        self.revision += 1;
        Ok(self.proposals.last().unwrap_or_else(|| unreachable!()))
    }

    /// Files a new pattern as a proposal (TP18 b; T8): `text`, a pattern
    /// file's text, which the caller has read as one, answering the
    /// findings `answers`, by `by` and stamped with `client`. It holds no
    /// command and is made against no case: nothing in the case changes
    /// when it is accepted, and no change of the case makes it stale.
    ///
    /// # Errors
    ///
    /// [`FINDING_UNKNOWN`] for a finding the review has not.
    pub fn propose_pattern(
        &mut self,
        text: &str,
        answers: &[String],
        by: Option<&str>,
        client: Option<&str>,
        why: Option<&str>,
        at: f64,
    ) -> Result<&Proposal, Refusal> {
        self.answerable(answers)?;
        let id = self.new_proposal_id();
        self.proposals.push(Proposal {
            id,
            answers: each_once(answers),
            steps: Vec::new(),
            by: crate::text(by),
            made_at: at,
            edited_at: None,
            status: ProposalStatus::Open,
            client: crate::client_of(client),
            current: false,
            renamed: Vec::new(),
            held: None,
            after: None,
            handed: None,
            against: None,
            pattern: Some(text.to_owned()),
            why: crate::text(why),
            linked: Vec::new(),
            unnamed: Vec::new(),
        });
        self.revision += 1;
        Ok(self.proposals.last().unwrap_or_else(|| unreachable!()))
    }

    /// Accepts the new pattern `id` (TP18 b; T8), by `by` at `at`: it is
    /// recorded accepted, the case unchanged, and its file text given, for
    /// the application to open as a new pattern. With `resolve`, each
    /// finding it answers that waits on `case` is resolved by `by` with that
    /// note, as [`Review::accept_chain`] resolves them, but those the user
    /// leaves open, `leave` (#1929).
    ///
    /// # Errors
    ///
    /// [`PROPOSAL_UNKNOWN`]; [`PROPOSAL_DECIDED`] for one accepted or
    /// rejected; [`PROPOSAL_PATTERN`] for a proposal of commands, which
    /// [`Review::accept`] takes; [`PROPOSAL_OPEN`] while one is open.
    #[allow(clippy::too_many_arguments)]
    pub fn accept_pattern(
        &mut self,
        id: &str,
        case: &Document,
        language: &str,
        resolve: Option<&str>,
        leave: &[String],
        by: Option<&str>,
        at: f64,
    ) -> Result<String, Refusal> {
        self.not_proposing(PROPOSAL_OPEN)?;
        let index = self.proposal_index(id)?;
        let proposal = &self.proposals[index];
        undecided(proposal)?;
        let Some(text) = proposal.pattern.clone() else {
            return Err(Refusal::new(PROPOSAL_PATTERN, vec![id.to_owned()]));
        };
        let answers = proposal.answers.clone();
        self.proposals[index].status = ProposalStatus::Accepted {
            at,
            by: crate::text(by),
            revision: None,
        };
        self.revision += 1;
        if let Some(note) = resolve {
            for answered in answers {
                if !leave.contains(&answered) && self.answered_waits(&answered, case, language) {
                    self.resolve_answered(&answered, id, by, Some(note), at)?;
                }
            }
        }
        Ok(text)
    }

    /// Refused with [`FINDING_UNKNOWN`], naming the first, when `answers`
    /// names a finding the review has not: what a proposal answers is checked before it is
    /// previewed or filed.
    pub fn answerable(&self, answers: &[String]) -> Result<(), Refusal> {
        match answers.iter().find(|id| self.finding(id).is_none()) {
            Some(unknown) => Err(Refusal::new(FINDING_UNKNOWN, vec![unknown.clone()])),
            None => Ok(()),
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
        self.proposal_index(id)?;
        // Made again on the case first, if it waits to be (RS6).
        self.settle(id, case, language);
        let index = self.proposal_index(id)?;
        let proposal = &self.proposals[index];
        undecided(proposal)?;
        if proposal.is_pattern() {
            return Err(Refusal::new(PROPOSAL_PATTERN, vec![id.to_owned()]));
        }
        if self.proposal_state(proposal, case) == ProposalState::Stale {
            return Err(Refusal::new(PROPOSAL_STALE, vec![id.to_owned()]));
        }
        // Built on another, it is made on what that one leaves (AU4).
        let base = match proposal.after.as_deref() {
            Some(after) => self
                .leaves(after, case, language)?
                .pop()
                .map_or_else(|| case.clone(), |(_, document)| document),
            None => case.clone(),
        };
        let proposal = &self.proposals[index];
        let session = Session::replayed(base, revision, &proposal.steps, language)
            .map_err(|replayed| not_made(id, &replayed))?;
        self.open = Some(id.to_owned());
        self.started = false;
        self.opened_steps = proposal.steps.clone();
        self.built_while_open = Vec::new();
        // Nothing else in the review changes while it is open: a change of
        // what the interface may offer, and of nothing a report holds.
        self.revision += 1;
        self.shown += 1;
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
            // Edited against the linked files as they are read now (SF6).
            proposal.linked.clone_from(&self.linked_now);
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
        let built = std::mem::take(&mut self.built_while_open);
        let mut changed = true;
        let mut held = false;
        if !kept {
            let steps = self
                .proposal(&id)
                .map(|p| p.steps.clone())
                .unwrap_or_default();
            self.dropped_under(&id, &steps, &opened, &built, case);
            self.proposals.retain(|proposal| proposal.id != id);
        } else if let Some(index) = self.proposals.iter().position(|proposal| proposal.id == id) {
            let steps = self.proposals[index].steps.clone();
            changed = steps != opened;
            if changed {
                self.proposals[index].edited_at = Some(at);
            }
            held = self.hold_made_on_other(&id, &steps, &opened, &built, case);
        }
        self.revision += 1;
        // Closed as it was opened: only which one is open changed.
        if !changed && !held {
            self.shown += 1;
        }
        Ok(kept)
    }

    /// Accepts proposal `id` (PP5): its commands made again on the case, and
    /// the document they leave put in its place as one command undo takes
    /// back. With `resolve`, each finding it answers is resolved by `by` with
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
        let resolve = [resolve.map(str::to_owned)];
        self.accept_chain(&[id.to_owned()], case, language, &resolve, &[], by, at)
    }

    /// Accepts the chain `ids` (AU4): the first, built on none, then each
    /// built on the one before: as [`Review::chain`] gives them, or one and
    /// all it needs, also where others are built on those (#1649). The user
    /// confirmed this list, and one built on the last since is not in it.
    /// Each is made again on what the one before leaves, and the case
    /// becomes what the last leaves, as one command undo takes back. Each
    /// is recorded accepted on its own, and the findings each answers
    /// resolved with its note in `resolve`, in the same order, but those the
    /// user leaves open, `leave` (#1929). A proposal
    /// built on one of them and not in the chain is made against what that
    /// one leaves, as an accept of it alone would leave it.
    ///
    /// # Errors
    ///
    /// [`PROPOSAL_AFTER`] naming a proposal of `ids` and the one it is
    /// built on when the list is not such a chain; otherwise as
    /// [`Review::accept`].
    #[allow(clippy::too_many_arguments)]
    pub fn accept_chain(
        &mut self,
        ids: &[String],
        case: &mut Session,
        language: &str,
        resolve: &[Option<String>],
        leave: &[String],
        by: Option<&str>,
        at: f64,
    ) -> Result<ChangeRecord, Refusal> {
        self.not_proposing(PROPOSAL_OPEN)?;
        if let Some(first) = ids.first() {
            self.settle(first, case.document(), language);
        }
        self.chain_acceptable(ids, case.document())?;
        let Some((first, rest)) = ids.split_first() else {
            return Err(Refusal::new(PROPOSAL_UNKNOWN, Vec::new()));
        };
        let last = rest.last().unwrap_or(first);
        let left = self.leaves(last, case.document(), language)?;
        let Some((_, made)) = left.last() else {
            return Err(Refusal::new(PROPOSAL_UNKNOWN, vec![last.clone()]));
        };
        let before = case.document().clone();
        // What each resolves: the findings it answers that wait, but those
        // left open. Two of the chain answering one: the first resolves it.
        let mut resolving: Vec<(&String, String, &String)> = Vec::new();
        for (id, note) in ids.iter().zip(resolve) {
            let (Some(note), Some(proposal)) = (note, self.proposal(id)) else {
                continue;
            };
            for answered in &proposal.answers {
                if !leave.contains(answered)
                    && !resolving.iter().any(|(_, already, _)| already == answered)
                    && self.answered_waits(answered, &before, language)
                {
                    resolving.push((id, answered.clone(), note));
                }
            }
        }
        let record = case
            .accept(made.clone(), first)
            .ok_or_else(|| Refusal::new(PROPOSAL_EMPTY, vec![first.clone()]))?;
        // Each recorded first, so a proposal of the chain keeps what it was
        // built on; then those built on one of them and not in it.
        for (id, _) in &left {
            if let Some(proposal) = self.proposals.iter_mut().find(|p| &p.id == id) {
                proposal.status = ProposalStatus::Accepted {
                    at,
                    by: text(by),
                    revision: Some(record.revision),
                };
            }
        }
        for (id, leaves) in &left {
            self.handed_over(id, &before, leaves);
        }
        self.revision += 1;
        for (id, answered, note) in resolving {
            self.resolve_answered(&answered, id, by, Some(note), at)?;
        }
        Ok(record)
    }

    /// Takes back what an accept made of the finding `id`: not a person's
    /// own Reopen, so an agent's word on it stays.
    fn taken_back(&mut self, case: Case<'_>, id: &str) {
        let Some(accepted) = self.resolved_with.remove(id) else {
            return;
        };
        let Some(index) = self.findings.iter().position(|finding| finding.id == id) else {
            return;
        };
        let finding = &mut self.findings[index];
        if *finding == accepted.after {
            *finding = accepted.before;
        } else if matches!(finding.status, crate::Status::Resolved { .. }) {
            finding.status = accepted.before.status;
        }
        self.unmark(case, index);
    }

    /// Whether the finding `id` waits on the case `document`, so that
    /// accepting a proposal that answers it may resolve it: open, or a
    /// challenge recorded whose counter goal is gone from it, open again
    /// (CR7). The case's view is made only for such a challenge.
    fn answered_waits(&self, id: &str, document: &Document, language: &str) -> bool {
        self.finding(id)
            .is_some_and(|finding| match &finding.status {
                crate::Status::Open => true,
                crate::Status::Resolved {
                    outcome: Some(crate::Outcome::Recorded { .. }),
                    ..
                } => finding.recorded_gone(&af_gsn::view::view(document, language)),
                _ => false,
            })
    }

    /// The undecided proposals built on `id`, which was accepted on the
    /// case `before` and left `leaves` (AU4): those current then were made
    /// on that, and are made against it now, built on none, and so are
    /// those current built on them. One stale then keeps why, and is still
    /// built on `id`: the user makes it again (PP7).
    fn handed_over(&mut self, id: &str, before: &Document, leaves: &Document) {
        let leaves = Arc::new(leaves.clone());
        let current = |proposal: &Proposal| {
            proposal.status == ProposalStatus::Open && proposal.against.as_deref() == Some(before)
        };
        let mut handed = Vec::new();
        for proposal in &mut self.proposals {
            if proposal.after.as_deref() == Some(id) && current(proposal) {
                proposal.after = None;
                proposal.handed = Some(Handed {
                    from: id.to_owned(),
                    steps: proposal.steps.clone(),
                });
                proposal.held = None;
                proposal.against = Some(Arc::clone(&leaves));
                handed.push(proposal.id.clone());
            }
        }
        // Those built on them, and on them: made against the same case, as
        // each was made with them, still built on them.
        while let Some(parent) = handed.pop() {
            for proposal in &mut self.proposals {
                if proposal.after.as_deref() == Some(parent.as_str()) && current(proposal) {
                    proposal.against = Some(Arc::clone(&leaves));
                    proposal.handed = Some(Handed {
                        from: parent.clone(),
                        steps: proposal.steps.clone(),
                    });
                    handed.push(proposal.id.clone());
                }
            }
        }
    }

    /// Takes back [`Review::handed_over`] for the proposals `ids`, open again
    /// (#1655): those that were built on them are again, and those built on
    /// those, one accepted later and undone too among them. Its commands as
    /// they were then, each is made against what the one it is built on was;
    /// changed since, it is held stale until made again (PP7). One that is
    /// current without them, or in the case, stands on its own, unless one
    /// built on it names what they make (#1782). One that was
    /// outdated when they were accepted is built on them still, and names
    /// what they make again too.
    fn handed_back(&mut self, ids: &[String], case: &Document, undone: &dyn Fn(u32) -> bool) {
        let mut back: Vec<String> = ids.to_vec();
        let mut outdated: Vec<String> = Vec::new();
        for index in 0..self.proposals.len() {
            let proposal = &self.proposals[index];
            let Some(handed) = proposal
                .handed
                .as_ref()
                .filter(|handed| back.contains(&handed.from))
            else {
                if let Some(after) = proposal.after.clone()
                    && (back.contains(&after) || outdated.contains(&after))
                {
                    outdated.push(proposal.id.clone());
                    self.named_as_made_above(index, &after);
                }
                continue;
            };
            let in_case = match proposal.status {
                ProposalStatus::Accepted { revision, .. } => !revision.is_some_and(undone),
                _ => {
                    proposal.after.is_none()
                        && proposal.against.as_deref() == Some(case)
                        && !self.leads_to(index, &handed.from)
                }
            };
            if back.contains(&proposal.id) && !ids.contains(&proposal.id) || in_case {
                continue;
            }
            let (id, from) = (proposal.id.clone(), handed.from.clone());
            let then = handed.steps.clone();
            self.named_as_made_above(index, &from);
            let as_then = then.len() == self.proposals[index].steps.len()
                && then
                    .iter()
                    .zip(&self.proposals[index].steps)
                    .all(|(then, now)| then.created == now.created && then.command == now.command);
            let against = self.proposal(&from).and_then(|from| from.against.clone());
            let proposal = &mut self.proposals[index];
            proposal.after = Some(from.clone());
            if as_then && against.is_some() {
                proposal.steps = then;
                proposal.against = against;
                proposal.held = None;
            } else {
                proposal.against = None;
                proposal.held = Some(Held {
                    code: PROPOSAL_AFTER_EDITED.to_owned(),
                    arguments: vec![id.clone(), from],
                });
            }
            if !back.contains(&id) {
                back.push(id);
            }
        }
    }

    /// The ids of what proposal `id` and those it is built on make, up to one
    /// in the case, whose elements have theirs.
    fn made_with(&self, id: &str) -> HashSet<String> {
        let mut made = HashSet::new();
        let mut at = self.proposal(id);
        // Not in a circle, whatever a file says.
        for _ in 0..self.proposals.len() {
            let above = at.filter(|at| !matches!(at.status, ProposalStatus::Accepted { .. }));
            let Some(above) = above else { break };
            made.extend(above.steps.iter().flat_map(|step| &step.created).cloned());
            at = above.after.as_deref().and_then(|id| self.proposal(id));
        }
        made
    }

    /// Whether one built on the proposal at `index`, or on one built on it,
    /// names what `from` and those it is built on make.
    fn leads_to(&self, index: usize, from: &str) -> bool {
        let made = self.made_with(from);
        let mut built = vec![self.proposals[index].id.as_str()];
        // A proposal comes after the one it is built on.
        for proposal in &self.proposals[index + 1..] {
            let on = proposal.after.as_deref();
            if on.is_none_or(|on| !built.contains(&on))
                || matches!(proposal.status, ProposalStatus::Accepted { .. })
            {
                continue;
            }
            let mut named = proposal.steps.iter().flat_map(|step| step.command.ids());
            if named.any(|id| made.contains(stood_in_for(&id))) {
                return true;
            }
            built.push(&proposal.id);
        }
        false
    }

    /// The commands of the proposal at `index`, built on `after`, name what
    /// that one and those it is built on make by the ids those have there
    /// again: another may have had one while they were not in the case, and
    /// what named it was put aside ([`Review::given_anew`], #1782). Changed,
    /// it is held stale until made again.
    fn named_as_made_above(&mut self, index: usize, after: &str) {
        let made = self.made_with(after);
        let proposal = &self.proposals[index];
        let named = proposal.steps.iter().flat_map(|step| step.command.ids());
        let again: HashMap<String, String> = named
            .filter(|id| stands_in(id))
            .map(|id| (id.clone(), stood_in_for(&id).to_owned()))
            .filter(|(_, had)| made.contains(had))
            .collect();
        if again.is_empty() {
            return;
        }
        let proposal = &mut self.proposals[index];
        for step in &mut proposal.steps {
            step.command = step.command.with_ids(&again);
        }
        proposal.against = None;
        proposal.held = Some(Held {
            code: PROPOSAL_AFTER_EDITED.to_owned(),
            arguments: vec![proposal.id.clone(), after.to_owned()],
        });
    }

    /// Checks that `ids` may be accepted as a chain on `case` (AU4), before
    /// anything is closed or changed: each undecided and current, the first
    /// built on none, each built on the one before. Another may be built on
    /// one of them too (#1649): it is not of the chain, and is made against
    /// what the one it is built on leaves.
    ///
    /// # Errors
    ///
    /// As [`Review::accept_chain`] refuses before it runs a command.
    pub fn chain_acceptable(&self, ids: &[String], case: &Document) -> Result<(), Refusal> {
        if ids.is_empty() {
            return Err(Refusal::new(PROPOSAL_UNKNOWN, Vec::new()));
        }
        for (index, id) in ids.iter().enumerate() {
            let proposal = self
                .proposal(id)
                .ok_or_else(|| Refusal::new(PROPOSAL_UNKNOWN, vec![id.clone()]))?;
            undecided(proposal)?;
            if proposal.is_pattern() {
                return Err(Refusal::new(PROPOSAL_PATTERN, vec![id.clone()]));
            }
            let expected = index.checked_sub(1).map(|before| &ids[before]);
            if proposal.after.as_ref() != expected {
                let mut arguments = vec![id.clone()];
                arguments.extend(proposal.after.clone());
                return Err(Refusal::new(PROPOSAL_AFTER, arguments));
            }
            if self.proposal_state(proposal, case) == ProposalState::Stale {
                return Err(Refusal::new(PROPOSAL_STALE, vec![id.clone()]));
            }
        }
        Ok(())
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
        self.left_without(id);
        self.revision += 1;
        Ok(&self.proposals[index])
    }

    /// Whether a decided proposal can be opened again (#1655): one rejected,
    /// one accepted whose accept was undone, `undone` telling so of the
    /// revision the accept made, or a new pattern accepted, which changed
    /// nothing in the case. One whose revision is not known, read from a
    /// report or a copy, is not.
    pub fn reopens(proposal: &Proposal, undone: &dyn Fn(u32) -> bool) -> bool {
        match proposal.status {
            ProposalStatus::Open => false,
            ProposalStatus::Rejected { .. } => true,
            ProposalStatus::Accepted { revision, .. } => {
                proposal.is_pattern() || revision.is_some_and(undone)
            }
        }
    }

    /// Opens the decided proposal `id` again (#1655), with those accepted in
    /// the same step, and judges them against `at`, the case as it is, as a rebase
    /// judges every open proposal (AU2): current, or stale with why. A
    /// finding resolved by the accept is as it was before it, an agent's
    /// word on it too; one changed since keeps the change, and is not
    /// resolved. Answers those opened,
    /// and the revision of the accept they were in, whose redo is to be
    /// forgotten: made again, it would put in the case what is again only
    /// proposed. One open already is left as it is.
    ///
    /// # Errors
    ///
    /// [`PROPOSAL_UNKNOWN`]; [`PROPOSAL_OPEN`] while a proposal is open;
    /// [`PROPOSAL_IN_CASE`] when [`Review::reopens`] says no.
    pub fn reopen_proposal(
        &mut self,
        id: &str,
        at: Case<'_>,
        language: &str,
        undone: &dyn Fn(u32) -> bool,
    ) -> Result<(Vec<String>, Option<u32>), Refusal> {
        let case = at.document;
        self.not_proposing(PROPOSAL_OPEN)?;
        let proposal = &self.proposals[self.proposal_index(id)?];
        if proposal.status == ProposalStatus::Open {
            return Ok((Vec::new(), None));
        }
        if !Self::reopens(proposal, undone) {
            return Err(Refusal::new(PROPOSAL_IN_CASE, vec![id.to_owned()]));
        }
        let accepted = match proposal.status {
            ProposalStatus::Accepted { revision, .. } => revision,
            _ => None,
        };
        // Those that wait are made again first: a rebase starts anew.
        self.settle_all(case, language);
        let ids: Vec<String> = self
            .proposals
            .iter()
            .filter(|each| match (&each.status, accepted) {
                (ProposalStatus::Accepted { revision, .. }, Some(made)) => *revision == Some(made),
                _ => each.id == id,
            })
            .map(|each| each.id.clone())
            .collect();
        for each in &ids {
            let index = self.proposal_index(each)?;
            // Built on one rejected or no longer there, it says so; made
            // against no case, it keeps why.
            let gone = self.proposals[index].after.clone().filter(|after| {
                !ids.contains(after)
                    && self
                        .proposal(after)
                        .is_none_or(|after| matches!(after.status, ProposalStatus::Rejected { .. }))
            });
            let proposal = &mut self.proposals[index];
            proposal.status = ProposalStatus::Open;
            if let Some(after) = gone {
                proposal.held = Some(Held {
                    code: PROPOSAL_AFTER_GONE.to_owned(),
                    arguments: vec![each.clone(), after],
                });
            } else if proposal.against.is_some() {
                proposal.held = None;
            }
            // Only what this accept resolved: another resolution since, also
            // of the same time, is the person's own (#1800).
            for answered in proposal.answers.clone() {
                if self
                    .resolved_with
                    .get(&answered)
                    .is_some_and(|accepted| accepted.proposal == *each)
                {
                    self.taken_back(at, &answered);
                }
            }
        }
        self.revision += 1;
        self.handed_back(&ids, case, undone);
        self.rebase(case, language);
        for each in &ids {
            // Those of them built on another of them are made with it.
            let with = self
                .proposal(each)
                .and_then(|proposal| proposal.after.as_ref())
                .is_some_and(|after| ids.contains(after));
            if !with {
                self.numbered_again(each, case, language)?;
            }
        }
        // Built on one made again on the case while it was decided, it waits
        // for Make again, and says so.
        for each in &ids {
            let index = self.proposal_index(each)?;
            let proposal = &self.proposals[index];
            if let Some(after) = proposal.after.clone()
                && proposal.held.is_none()
                && self.proposal_state(proposal, case) == ProposalState::Stale
            {
                self.proposals[index].held = Some(Held {
                    code: PROPOSAL_AFTER_EDITED.to_owned(),
                    arguments: vec![each.clone(), after],
                });
            }
        }
        // Those built on them, held stale only for want of them.
        let current: Vec<String> = self
            .proposals
            .iter()
            .filter(|each| {
                each.held.is_some()
                    && each.status == ProposalStatus::Open
                    && self.proposal_state(each, case) == ProposalState::Current
            })
            .map(|each| each.id.clone())
            .collect();
        for proposal in &mut self.proposals {
            if current.contains(&proposal.id) {
                proposal.held = None;
            }
        }
        Ok((ids, accepted))
    }

    /// Runs the current proposal `id`, opened again, once more on `case`,
    /// and those current built on it with it: while it was decided the ids
    /// it had made were reserved (#1536), so its elements get others now,
    /// which those built on it are given (AU4). One stale is left as it is.
    fn numbered_again(&mut self, id: &str, case: &Document, language: &str) -> Result<(), Refusal> {
        let index = self.proposal_index(id)?;
        let proposal = &self.proposals[index];
        if proposal.is_pattern() || self.proposal_state(proposal, case) == ProposalState::Stale {
            return Ok(());
        }
        let current: HashSet<String> = self
            .proposals
            .iter()
            .filter(|each| self.proposal_state(each, case) == ProposalState::Current)
            .map(|each| each.id.clone())
            .collect();
        let base = match proposal.after.as_deref() {
            None => None,
            Some(after) => self.leaves(after, case, language)?.pop(),
        };
        let base = base.map_or_else(|| case.clone(), |(_, document)| document);
        let (made, records) = match Session::replayed_each(base, 0, &proposal.steps, language) {
            Ok(made) => made,
            Err(replayed) => {
                // Open, and stale with why, rather than not opened at all.
                let refusal = not_made(id, &replayed);
                let proposal = &mut self.proposals[index];
                proposal.against = None;
                proposal.held = Some(Held {
                    code: refusal.code.to_owned(),
                    arguments: refusal.arguments,
                });
                return Ok(());
            }
        };
        let renamed = renames(
            &proposal.steps,
            &records,
            None,
            &af_gsn::view::view(made.document(), language),
        );
        let given: HashMap<String, String> = renamed
            .iter()
            .filter(|pair| pair.was != pair.is)
            .map(|pair| (pair.was.clone(), pair.is.clone()))
            .collect();
        let proposal = &mut self.proposals[index];
        proposal.steps = made.steps();
        compose(&mut proposal.renamed, renamed);
        let root = (id.to_owned(), given.clone());
        let again = self.made_again_on(id, given, case, language, Some(&current));
        self.carry_ids(Some(root), &again, case);
        Ok(())
    }

    /// [`Review::numbered_again`] of proposal `id` if one current is built on
    /// it, which would name the ids it had: whether it or one built on it has
    /// other commands since.
    fn numbered_as_reserved(&mut self, id: &str, case: &Document, language: &str) -> bool {
        let named = self.proposals.iter().any(|proposal| {
            proposal.after.as_deref() == Some(id)
                && self.proposal_state(proposal, case) == ProposalState::Current
        });
        if !named {
            return false;
        }
        let steps = |review: &Self| -> Vec<Vec<Step>> {
            (review.proposals.iter())
                .map(|proposal| proposal.steps.clone())
                .collect()
        };
        let before = steps(self);
        // It has the proposal it was asked of: not refused.
        let _ = self.numbered_again(id, case, language);
        steps(self) != before
    }

    /// Sets why proposal `id` is proposed (AU8) to `why`, or to none when
    /// it is empty. Only a person's proposal, made in the interface, is
    /// given its why so; an agent's is the agent's, given with `propose`.
    /// While a proposal is open, only that one (PP8). One that holds no
    /// command yet is not given one: closed so, it is dropped (PP8), and
    /// its why with it.
    ///
    /// # Errors
    ///
    /// [`PROPOSAL_UNKNOWN`]; [`PROPOSAL_DECIDED`] for one accepted or
    /// rejected; [`PROPOSAL_WHY_AGENTS`] for one an agent filed;
    /// [`PROPOSAL_EMPTY`] for one that holds no command; [`PROPOSAL_OPEN`]
    /// while another is open.
    pub fn set_why(&mut self, id: &str, why: Option<&str>) -> Result<&Proposal, Refusal> {
        if self.open.as_deref().is_some_and(|open| open != id) {
            return Err(Refusal::new(PROPOSAL_OPEN, Vec::new()));
        }
        let index = self.proposal_index(id)?;
        undecided(&self.proposals[index])?;
        if self.proposals[index].client.is_some() {
            return Err(Refusal::new(PROPOSAL_WHY_AGENTS, vec![id.to_owned()]));
        }
        if self.proposals[index].steps.is_empty() {
            return Err(Refusal::new(PROPOSAL_EMPTY, vec![id.to_owned()]));
        }
        let why = text(why);
        if self.proposals[index].why != why {
            self.proposals[index].why = why;
            self.revision += 1;
        }
        Ok(&self.proposals[index])
    }

    /// Removes proposal `id`, open or rejected; an accepted one is kept, as
    /// the record of what changed the case (PP6). The open proposal is
    /// closed first; while another is open, nothing is removed. Its id is
    /// not given again.
    pub fn remove_proposal(&mut self, id: &str, case: &Document) -> Result<Proposal, Refusal> {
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
        let removed = self.proposals.remove(index);
        // What it made is made no more: those built on it name nothing by
        // those ids, not what another makes with them since.
        let mut gone: HashMap<String, String> = HashMap::new();
        let mut named = self.named_in(case);
        for made in removed.steps.iter().flat_map(|step| &step.created) {
            gone.insert(made.clone(), unnamed_like(made, &mut named));
        }
        self.carry_ids(Some((id.to_owned(), gone)), &[], case);
        self.removed_under(id);
        Ok(removed)
    }

    /// The undecided proposals built on `id`, now rejected, and those built
    /// on them: stale, each naming the one it is built on (AU4).
    fn left_without(&mut self, id: &str) {
        self.held_built_on(id, PROPOSAL_AFTER_GONE, false);
    }

    /// The proposals built on `id`, now removed (#988): those built directly
    /// on it, decided ones too, are built on none, as no proposal of the
    /// review may name one it does not hold (a report or copy that did would
    /// not be read back). The undecided among them are held stale naming it,
    /// made against no case so that Make again runs each on the case (PP7);
    /// those built on them keep what they are built on, each held stale
    /// naming that one, and are made again with it.
    fn removed_under(&mut self, id: &str) {
        self.held_built_on(id, PROPOSAL_AFTER_GONE, true);
        for proposal in &mut self.proposals {
            if proposal.after.as_deref() == Some(id) {
                proposal.after = None;
            }
        }
    }

    /// The undecided proposals built on `id`, and on them, held stale with
    /// `code`, each naming the one it is built on; with `unmade`, made
    /// against no case, so each is made again by the user (PP7), and no
    /// longer waiting for the rebase (RS6), whose result, made on what they
    /// were built on, would make them current again when taken in.
    fn held_built_on(&mut self, id: &str, code: &str, unmade: bool) {
        self.held_built_on_only(id, None, code, unmade);
    }

    /// As [`Review::held_built_on`], of those built directly on `id` only
    /// the ones in `only`, when given, and those built on them. One rejected
    /// is held so too, for when it is opened again (#1655); those built on
    /// it say already that it is rejected.
    fn held_built_on_only(&mut self, id: &str, only: Option<&[String]>, code: &str, unmade: bool) {
        let mut parents = vec![id.to_owned()];
        let mut held = Vec::new();
        let followed: HashSet<String> = self
            .proposals
            .iter()
            .filter(|proposal| {
                self.may_be_open(proposal)
                    // Built on one just removed, no longer there to ask.
                    || proposal.after.as_deref() == Some(id) && self.proposal(id).is_none()
            })
            .map(|proposal| proposal.id.clone())
            .collect();
        while let Some(parent) = parents.pop() {
            for proposal in &mut self.proposals {
                if proposal.after.as_deref() == Some(parent.as_str())
                    && followed.contains(&proposal.id)
                    && (parent != id || only.is_none_or(|only| only.contains(&proposal.id)))
                {
                    proposal.held = Some(Held {
                        code: code.to_owned(),
                        arguments: vec![proposal.id.clone(), parent.clone()],
                    });
                    if unmade {
                        proposal.against = None;
                        held.push(proposal.id.clone());
                    }
                    if proposal.status == ProposalStatus::Open {
                        parents.push(proposal.id.clone());
                    }
                }
            }
        }
        let rebasing = &mut self.rebasing;
        rebasing.waiting.retain(|waiting| !held.contains(waiting));
        rebasing.made.retain(|(made, _)| !held.contains(made));
        rebasing.since.retain(|waiting, _| !held.contains(waiting));
    }

    /// Those built on the open proposal `id`, whose commands are now
    /// `steps`, that were made on other commands of it, held stale with
    /// AF-REVIEW-034 until made again, and those built on them (AU4): they
    /// were made on what it left, never run on what it became. One built
    /// directly on it before it was opened was made on `opened`; one an
    /// agent built on it, or on one built on it, while it was open, on its
    /// commands then, in `built` (#974). Gives whether one was held.
    fn hold_made_on_other(
        &mut self,
        id: &str,
        steps: &[Step],
        opened: &[Step],
        built: &[(String, Vec<Step>)],
        case: &Document,
    ) -> bool {
        let direct = self.made_on_other(id, steps, opened, built);
        let mut held = !direct.is_empty();
        self.held_built_on_only(id, Some(&direct), PROPOSAL_AFTER_EDITED, true);
        for built_on_it in &direct {
            let then = built.iter().find(|(filed, _)| filed == built_on_it);
            self.forget_made(
                built_on_it,
                then.map_or(opened, |(_, then)| then.as_slice()),
                steps,
                case,
            );
        }
        for (filed, then) in built {
            if then.as_slice() == steps {
                continue;
            }
            let Some(after) = self
                .proposal(filed)
                .filter(|proposal| proposal.status == ProposalStatus::Open)
                .and_then(|proposal| proposal.after.clone())
                .filter(|after| after != id)
            else {
                continue;
            };
            self.held_built_on_only(
                &after,
                Some(std::slice::from_ref(filed)),
                PROPOSAL_AFTER_EDITED,
                true,
            );
            self.forget_made(filed, then, steps, case);
            held = true;
        }
        held
    }

    /// Proposal `id`, made on what the commands `then` of the one it is
    /// built on left, and those built on it, name by no id of the case what
    /// those commands made and `steps`, that one's now, no longer do
    /// (#1749): another may have made an element with that id since.
    fn forget_made(&mut self, id: &str, then: &[Step], steps: &[Step], case: &Document) {
        let made = |steps: &[Step]| -> Vec<String> {
            let created = steps.iter().flat_map(|step| &step.created);
            created.cloned().collect()
        };
        let still: HashSet<String> = made(steps).into_iter().collect();
        let mut gone: HashMap<String, String> = HashMap::new();
        let mut named = self.named_in(case);
        for made in made(then).into_iter().filter(|made| !still.contains(made)) {
            let other = unnamed_like(&made, &mut named);
            gone.insert(made, other);
        }
        let Some(proposal) = self.proposals.iter_mut().find(|each| each.id == id) else {
            return;
        };
        for step in &mut proposal.steps {
            step.command = step.command.with_ids(&gone);
        }
        self.carry_ids(Some((id.to_owned(), gone)), &[], case);
    }

    /// The open proposal `id`, whose commands are `steps`, is dropped as it
    /// changes nothing (PP8): those built directly on it are built on none,
    /// made on the case as it left it; one made on other commands of it,
    /// and one built on it while it was open on commands since taken back,
    /// is held stale first, as [`Review::hold_made_on_other`] holds them
    /// (#974).
    fn dropped_under(
        &mut self,
        id: &str,
        steps: &[Step],
        opened: &[Step],
        built: &[(String, Vec<Step>)],
        case: &Document,
    ) {
        self.hold_made_on_other(id, steps, opened, built, case);
        for proposal in &mut self.proposals {
            if proposal.after.as_deref() == Some(id) {
                proposal.after = None;
            }
        }
    }

    /// Whether the chain from proposal `from` up the proposals each is
    /// built on reaches `to`, `from` itself included.
    fn chain_reaches(&self, from: &str, to: &str) -> bool {
        let mut at = Some(from.to_owned());
        for _ in 0..=self.proposals.len() {
            let Some(this) = at else {
                return false;
            };
            if this == to {
                return true;
            }
            at = self.proposal(&this).and_then(|p| p.after.clone());
        }
        false
    }

    /// The undecided proposals built directly on the open proposal `id`,
    /// whose commands are now `steps`, that were made on other commands of
    /// it (AU4, #974): one made before it was opened when `steps` are not
    /// `opened`, its commands then; one an agent built on it while it was
    /// open, in `built` with its commands when that one was made, when
    /// `steps` are not those.
    fn made_on_other(
        &self,
        id: &str,
        steps: &[Step],
        opened: &[Step],
        built: &[(String, Vec<Step>)],
    ) -> Vec<String> {
        self.proposals
            .iter()
            .filter(|proposal| proposal.after.as_deref() == Some(id) && self.may_be_open(proposal))
            .filter(|proposal| {
                let then = built
                    .iter()
                    .find(|(filed, _)| *filed == proposal.id)
                    .map_or(opened, |(_, then)| then.as_slice());
                then != steps
            })
            .map(|proposal| proposal.id.clone())
            .collect()
    }

    /// The proposals built on `id`, those built on them and so on, in the
    /// order they were made (AU4): what rejecting it leaves stale.
    pub fn built_on(&self, id: &str) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        let mut parents = vec![id.to_owned()];
        while let Some(parent) = parents.pop() {
            for proposal in &self.proposals {
                if proposal.after.as_deref() == Some(parent.as_str())
                    && proposal.status == ProposalStatus::Open
                    && !found.contains(&proposal.id)
                {
                    found.push(proposal.id.clone());
                    parents.push(proposal.id.clone());
                }
            }
        }
        found.sort_by_key(|id| self.proposal_index(id).unwrap_or(usize::MAX));
        found
    }

    /// Makes proposal `id` again against `case` (PP7): its commands run on
    /// a copy of it, an element one of them created given the id it gets
    /// this time. If every one applies, the proposal is made against the
    /// case now; if one is refused, nothing changes. A current proposal is
    /// left as it is. Built on another (AU4), it is made on what that one
    /// leaves, which must be current; and those built on it are made again
    /// with it, given its new ids, as a rebase makes them (AU2). One that
    /// cites a file with no name from here is refused (#1823).
    pub fn remake(
        &mut self,
        id: &str,
        case: &Document,
        language: &str,
        at: f64,
    ) -> Result<&Proposal, Refusal> {
        self.not_proposing(PROPOSAL_OPEN)?;
        self.proposal_index(id)?;
        // Made again as the rebase makes it first, if it waits to be (RS6):
        // current then, it is left as it is.
        self.settle(id, case, language);
        let index = self.proposal_index(id)?;
        let proposal = &self.proposals[index];
        undecided(proposal)?;
        if self.proposal_state(proposal, case) == ProposalState::Current {
            return Ok(&self.proposals[index]);
        }
        if let Some(refusal) = cites_unnamed(proposal) {
            return Err(refusal);
        }
        // Built on one since accepted, it is made on the case, which holds
        // what that one made, and is built on none once made (AU4).
        let on_accepted = proposal.after.as_deref().is_some_and(|after| {
            self.proposal(after)
                .is_some_and(|built_on| matches!(built_on.status, ProposalStatus::Accepted { .. }))
        });
        let base = match proposal.after.clone() {
            None => case.clone(),
            Some(_) if on_accepted => case.clone(),
            Some(after) => {
                let gone = || Refusal::new(PROPOSAL_AFTER_GONE, vec![id.to_owned(), after.clone()]);
                let built_on = self.proposal(&after).ok_or_else(gone)?;
                if built_on.status != ProposalStatus::Open
                    || self.proposal_state(built_on, case) == ProposalState::Stale
                {
                    return Err(gone());
                }
                self.leaves(&after, case, language)?
                    .pop()
                    .map_or_else(|| case.clone(), |(_, document)| document)
            }
        };
        let proposal = &self.proposals[index];
        names_gone(id, &proposal.steps, &HashMap::new())?;
        let (made, records) = Session::replayed_each(base.clone(), 0, &proposal.steps, language)
            .map_err(|replayed| not_made(id, &replayed))?;
        self.same_descriptions(proposal, &base, &records, language, &HashMap::new())?;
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
        // What it left in its last run, for those built on it: on the case
        // it was last made against, when it was built on none.
        let left_then = match (&proposal.after, &proposal.against) {
            (None, Some(was)) => Session::replayed((**was).clone(), 0, &proposal.steps, language)
                .ok()
                .map(|last| last.document().clone()),
            _ => None,
        };
        let given: HashMap<String, String> = renamed
            .iter()
            .filter(|pair| pair.was != pair.is)
            .map(|pair| (pair.was.clone(), pair.is.clone()))
            .collect();
        let proposal = &mut self.proposals[index];
        proposal.steps = made.steps();
        compose(&mut proposal.renamed, renamed);
        proposal.held = None;
        proposal.against = Some(Arc::new(case.clone()));
        proposal.edited_at = Some(at);
        // Made again against the linked files as they are read now (SF6).
        proposal.linked.clone_from(&self.linked_now);
        if on_accepted {
            proposal.after = None;
        }
        if proposal.after.is_none() {
            proposal.handed = None;
        }
        self.revision += 1;
        // Those built on it, made again with it: judged as a rebase judges
        // them when what it left is known, else made again as Make again
        // makes them, given its new ids.
        let root = (id.to_owned(), given.clone());
        let again = if let Some(then) = left_then {
            let mut left = HashMap::new();
            left.insert(
                id.to_owned(),
                Left {
                    then: Arc::new(then),
                    now: Arc::new(made.document().clone()),
                    given,
                },
            );
            self.rebase_with(case, language, left, Some(id))
        } else {
            self.made_again_on(id, given, case, language, None)
        };
        self.carry_ids(Some(root), &again, case);
        let index = self.proposal_index(id)?;
        Ok(&self.proposals[index])
    }

    /// The undecided proposals built on `id`, just made again, and on them,
    /// each made again on what the one it is built on now leaves, given the
    /// ids those gave anew (`given`, then each one's own): current, or
    /// stale with the command refused (PP7, AU4). Those made again, each
    /// with its own new ids.
    fn made_again_on(
        &mut self,
        id: &str,
        mut given: HashMap<String, String>,
        case: &Document,
        language: &str,
        only: Option<&HashSet<String>>,
    ) -> Vec<Rebased> {
        let shared = Arc::new(case.clone());
        let mut carried: HashMap<String, HashMap<String, String>> = HashMap::new();
        carried.insert(id.to_owned(), std::mem::take(&mut given));
        let mut again = Vec::new();
        for index in 0..self.proposals.len() {
            let proposal = &self.proposals[index];
            let Some(after) = proposal.after.clone() else {
                continue;
            };
            if proposal.status != ProposalStatus::Open
                || !carried.contains_key(&after)
                || only.is_some_and(|only| !only.contains(&proposal.id))
            {
                continue;
            }
            let ids = carried.get(&after).cloned().unwrap_or_default();
            let base = self
                .leaves(&after, case, language)
                .ok()
                .and_then(|mut left| left.pop().map(|(_, document)| document));
            let this = proposal.id.clone();
            let made = base.as_ref().map(|base| {
                names_gone(&this, &proposal.steps, &ids)?;
                let (made, records) =
                    Session::replayed_given(base.clone(), 0, &proposal.steps, language, &ids)
                        .map_err(|replayed| not_made(&this, &replayed))?;
                self.same_descriptions(proposal, base, &records, language, &ids)?;
                Ok::<_, Refusal>((made, records))
            });
            let proposal = &mut self.proposals[index];
            match made {
                Some(Ok((made, records))) => {
                    let renamed = renames(
                        &proposal.steps,
                        &records,
                        None,
                        &af_gsn::view::view(made.document(), language),
                    );
                    let anew: Vec<(String, String)> = renamed
                        .iter()
                        .filter(|pair| pair.was != pair.is)
                        .map(|pair| (pair.was.clone(), pair.is.clone()))
                        .collect();
                    let mut own = ids;
                    own.extend(anew.iter().cloned());
                    again.push(Rebased {
                        id: this.clone(),
                        ids: anew,
                    });
                    proposal.steps = made.steps();
                    compose(&mut proposal.renamed, renamed);
                    proposal.held = None;
                    proposal.against = Some(Arc::clone(&shared));
                    // Its linked files are kept: only it, made again or
                    // edited itself, takes them as they are now (SF6).
                    carried.insert(this, own);
                }
                Some(Err(refusal)) => {
                    proposal.held = Some(Held {
                        code: refusal.code.to_owned(),
                        arguments: refusal.arguments,
                    });
                    // Current until now, it is not left so.
                    if only.is_some() {
                        proposal.against = None;
                    }
                }
                None => {}
            }
        }
        again
    }

    /// Refused with [`PROPOSAL_REACHES`] and the command's place when a
    /// command of `proposal` names a further description of a node by its
    /// place, and what has the place in this run of its commands,
    /// `records`, is not the description that had it when the proposal was
    /// last made, or is not known to be (#1750): compared by their SACM
    /// ids, one the proposal or those it is built on made by the command
    /// that made it, which no other is that has its id now. `given` are the
    /// ids those it is built on made that its commands name by others yet.
    fn same_descriptions(
        &self,
        proposal: &Proposal,
        base: &Document,
        records: &[Option<ChangeRecord>],
        language: &str,
        given: &HashMap<String, String>,
    ) -> Result<(), Refusal> {
        let steps = &proposal.steps;
        if !steps.iter().any(|step| described(&step.command).is_some()) {
            return Ok(());
        }
        // Its last run: on the case it was made against, or on what those
        // it is built on leave of that one, by the ids they give there.
        let last = proposal.against.as_ref().and_then(|was| {
            let (on, there) = match proposal.after.as_deref() {
                None => ((**was).clone(), HashMap::new()),
                Some(after) => self.left_then(after, was, language)?,
            };
            let mut ids = there.clone();
            ids.extend(given.iter().map(|(named, now)| {
                let there = there.get(now).unwrap_or(now);
                (named.clone(), there.clone())
            }));
            let (_, last) = Session::replayed_given(on.clone(), 0, steps, language, &ids).ok()?;
            Some((on, last, there))
        });
        let (on, last, mut there) = match last {
            Some((on, last, there)) => (Some(on), Some(last), there),
            None => (None, None, HashMap::new()),
        };
        let mut own: HashSet<&str> = HashSet::new();
        for (index, step) in steps.iter().enumerate() {
            let now = records.get(index).and_then(Option::as_ref);
            let then = last.as_ref().and_then(|last| last.get(index)?.as_ref());
            // Changing nothing now, it changes no other. On a node of its
            // own, every description is its own too.
            if let (Some(node), Some(now)) = (described(&step.command), now)
                && !own.contains(node)
            {
                let made_then = |id: &str| there.values().any(|there| there == id);
                let target = written_in(now, node);
                let now = target.and_then(|id| match there.get(id) {
                    Some(there) => Some(there.as_str()),
                    None => (!made_then(id)).then_some(id),
                });
                let then = then.and_then(|then| written_in(then, node));
                // The same id and position can hold a replacement after
                // Undo, or text the user has since changed (#1782). Compare
                // every language on the two inputs, before our own edits.
                let current = target
                    .and_then(|id| base.get(id))
                    .map(|element| element.content());
                let original = then
                    .and_then(|id| on.as_ref()?.get(id))
                    .map(|element| element.content());
                if now.is_none() || now != then || current != original {
                    let place = (index + 1).to_string();
                    let arguments = vec![proposal.id.clone(), place];
                    return Err(Refusal::new(PROPOSAL_REACHES, arguments));
                }
            }
            own.extend(step.created.iter().map(String::as_str));
            if let (Some(now), Some(then)) = (now, then)
                && let (Some(now), Some(then)) =
                    (now.pairing(&step.created), then.pairing(&step.created))
            {
                there.extend(now.iter().cloned().zip(then.iter().cloned()));
            }
        }
        Ok(())
    }

    /// Gives the undecided proposals built on others the ids those got
    /// anew, where they were not made again with them (#1651): one held
    /// stale, or with no case to compare, goes on naming what the one it is
    /// built on made. Left as they were, its commands would name whatever
    /// got the old ids since, and Make again would write there. One rejected
    /// is given them too, as it may be opened again (#1655).
    ///
    /// `again` is what was just made again, each with its own new ids, and
    /// `root` the one the user made again, with its. An id of its own that
    /// one given now is changes for another, so the two stay apart.
    /// `case` is the case as it is.
    fn carry_ids(
        &mut self,
        root: Option<(String, HashMap<String, String>)>,
        again: &[Rebased],
        case: &Document,
    ) {
        let mut carried: HashMap<String, HashMap<String, String>> = root.into_iter().collect();
        if carried.values().all(HashMap::is_empty) && again.iter().all(|each| each.ids.is_empty()) {
            return;
        }
        let mut named: Option<HashSet<String>> = None;
        // A proposal comes after the one it is built on.
        for index in 0..self.proposals.len() {
            let proposal = &self.proposals[index];
            if !self.may_be_open(proposal) || carried.contains_key(&proposal.id) {
                continue;
            }
            let mut ids = proposal
                .after
                .as_ref()
                .and_then(|after| carried.get(after))
                .cloned()
                .unwrap_or_default();
            if let Some(made) = again.iter().find(|each| each.id == proposal.id) {
                ids.extend(made.ids.iter().cloned());
                carried.insert(proposal.id.clone(), ids);
                continue;
            }
            if ids.is_empty() {
                continue;
            }
            let mut own: BTreeMap<String, String> = BTreeMap::new();
            for id in proposal.steps.iter().flat_map(|step| &step.created) {
                if ids.values().any(|given| given == id) {
                    let named = named.get_or_insert_with(|| self.named_in(case));
                    named.extend(ids.values().cloned());
                    own.insert(id.clone(), unnamed_like(id, named));
                }
            }
            ids.extend(own.iter().map(|(was, is)| (was.clone(), is.clone())));
            let proposal = &mut self.proposals[index];
            for step in &mut proposal.steps {
                step.command = step.command.with_ids(&ids);
                for id in &mut step.created {
                    if let Some(other) = own.get(id) {
                        id.clone_from(other);
                    }
                }
            }
            for (was, is) in own {
                match proposal.renamed.iter_mut().find(|pair| pair.is == was) {
                    Some(pair) => pair.is = is,
                    None => proposal.renamed.push(Renamed {
                        was,
                        is,
                        was_identifier: None,
                        is_identifier: None,
                    }),
                }
            }
            carried.insert(proposal.id.clone(), ids);
        }
    }

    /// The case's change that made `revision` made elements that have, as
    /// `anew` tells, the id of others Undo took back (#1782): what the
    /// review says of those is said of none of these. A finding, a mark, a
    /// request or a decision is of an element no longer there, and a
    /// proposal that names one is outdated until filed again, as Make again
    /// refuses it ([`names_gone`]). What a proposal makes itself, or one it
    /// is built on, is its own still.
    ///
    /// Asked when the id is given again, not at the undo, which a redo takes
    /// back.
    ///
    /// Gives what each id the review says something of was changed for, for
    /// what else goes by it.
    pub fn given_anew(
        &mut self,
        revision: u32,
        case: &Document,
        anew: &dyn Fn(&str) -> bool,
    ) -> HashMap<String, String> {
        let commands = self.proposals.iter().flat_map(|proposal| &proposal.steps);
        let mut again: BTreeSet<String> = commands.flat_map(|step| step.command.ids()).collect();
        again.extend(self.told_of().cloned());
        again.retain(|id| anew(id));
        // Most often none, or only what a proposal just accepted made.
        let mut gone: HashMap<String, String> = (again.iter())
            .map(|id| (id.clone(), format!("{id}{GONE}")))
            .collect();
        if self.naming_gone(revision, &gone).is_empty()
            && !self.told_of().any(|id| again.contains(id))
        {
            return HashMap::new();
        }
        let mut named = self.named_in(case);
        for (id, other) in &mut gone {
            *other = unnamed_like(id, &mut named);
        }
        self.hold_naming_gone(revision, &gone);
        for node in self.told_of_mut() {
            if let Some(other) = gone.get(node) {
                node.clone_from(other);
            }
        }
        self.revision += 1;
        gone
    }

    /// A fresh edit inside the open proposal gave these ids to new
    /// elements. Undo followed by the same Add can leave indistinguishable
    /// command lists. Retire the earlier targets now, before recording the
    /// edit, and only in proposals built on this draft (#1782).
    pub fn given_in_proposal<'a>(
        &mut self,
        revision: u32,
        case: &Document,
        ids: impl Iterator<Item = &'a String>,
    ) {
        let Some(open) = &self.open else { return };
        if !self
            .proposals
            .iter()
            .any(|p| p.after.as_ref() == Some(open))
        {
            return;
        }
        let mut named = self.named_in(case);
        let gone = ids
            .map(|id| (id.clone(), unnamed_like(id, &mut named)))
            .collect();
        self.hold_naming_gone(revision, &gone);
    }

    fn hold_naming_gone(&mut self, revision: u32, gone: &HashMap<String, String>) {
        for (index, steps) in self.naming_gone(revision, gone) {
            let proposal = &mut self.proposals[index];
            let held = names_gone(&proposal.id, &steps, &HashMap::new()).err();
            proposal.steps = steps;
            proposal.against = None;
            proposal.held = held.map(|refusal| Held {
                code: refusal.code.to_owned(),
                arguments: refusal.arguments,
            });
        }
    }

    /// The proposals that name an element by an id of `gone`, each by its
    /// place with its commands naming what that is changed for: not what it
    /// makes itself, nor what those it is built on make
    /// ([`Review::made_above`]), nor one accepted by the change that made
    /// `revision`.
    fn naming_gone(
        &self,
        revision: u32,
        gone: &HashMap<String, String>,
    ) -> Vec<(usize, Vec<Step>)> {
        let mut naming = Vec::new();
        if gone.is_empty() {
            return naming;
        }
        for (index, proposal) in self.proposals.iter().enumerate() {
            if proposal.accepted_at(revision) {
                continue;
            }
            if let Some(open) = &self.open
                && !proposal
                    .after
                    .as_ref()
                    .is_some_and(|after| self.chain_reaches(after, open))
            {
                continue;
            }
            let above = self.made_above(proposal, revision);
            let mut gone = gone.clone();
            gone.retain(|id, _| !above.contains(id));
            let mut steps = proposal.steps.clone();
            for step in &mut steps {
                step.command = step.command.with_ids(&gone);
                gone.retain(|id, _| !step.created.contains(id));
            }
            if steps != proposal.steps {
                naming.push((index, steps));
            }
        }
        naming
    }

    /// The ids of what those `proposal` is built on make, and those they are
    /// built on: each not accepted, or accepted by the change that made
    /// `revision`, which left `proposal` built on none ([`Handed`]).
    fn made_above(&self, proposal: &Proposal, revision: u32) -> HashSet<String> {
        let mut made = HashSet::new();
        let mut at = proposal;
        for _ in 0..self.proposals.len() {
            let handed = at.handed.as_ref().map(|handed| &handed.from);
            let handed = handed.filter(|from| {
                self.proposal(from)
                    .is_some_and(|from| from.accepted_at(revision))
            });
            let Some(above) = at.after.as_ref().or(handed) else {
                break;
            };
            let Some(above) = self.proposal(above) else {
                break;
            };
            if self.open.as_ref() == Some(&above.id) {
                break;
            }
            if !matches!(above.status, ProposalStatus::Accepted { .. })
                || above.accepted_at(revision)
            {
                made.extend(above.steps.iter().flat_map(|step| &step.created).cloned());
            }
            at = above;
        }
        made
    }

    /// What [`unnamed_like`] may not give: each id a proposal's commands
    /// name or created, or the review says something of (#1782), and each
    /// element of `case` a file gave an id with the mark in it.
    fn named_in(&self, case: &Document) -> HashSet<String> {
        let mut named: HashSet<String> = self.told_of().cloned().collect();
        for step in self.proposals.iter().flat_map(|proposal| &proposal.steps) {
            named.extend(step.command.ids());
            named.extend(step.created.iter().cloned());
        }
        let there = case.elements().map(|element| element.id().as_str());
        named.extend(there.filter(|id| stands_in(id)).map(str::to_owned));
        named
    }

    /// This review as a recovery copy keeps it, at `at` (PP11): each
    /// proposal saying whether it is current against `case`; the open one
    /// as it stands, edited at `at` if its commands changed since it was
    /// opened, since a crash never closes it; and a proposal started and
    /// not yet changed left out, as its close would drop it.
    #[must_use]
    pub fn kept(&self, case: &Document, at: f64) -> Review {
        // Each distinct case compared once, not once a proposal: a whole
        // comparison takes milliseconds at size.
        let now = self.case_now(case);
        let mut kept = self.clone();
        // Those built on the open one that its close would hold stale are
        // held so in the copy too (AU4, #974).
        // One started and holding no command is left out, as its close
        // would drop it: those built on it are built on none in the copy.
        if let Some(open) = self.open.as_deref()
            && let Some(proposal) = self.proposal(open)
        {
            if self.holds(proposal) {
                kept.hold_made_on_other(
                    open,
                    &proposal.steps,
                    &self.opened_steps,
                    &self.built_while_open,
                    case,
                );
            } else {
                kept.dropped_under(
                    open,
                    &proposal.steps,
                    &self.opened_steps,
                    &self.built_while_open,
                    case,
                );
            }
        }
        kept.proposals.retain(|proposal| self.holds(proposal));
        for proposal in &mut kept.proposals {
            proposal.current = now.is(&proposal.against);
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
        let highest = highest('P', kept.proposals.iter().map(|each| each.id.as_str()));
        self.last_proposal = kept
            .last_proposal
            .max(highest)
            .max(self.last_proposal)
            .min(ID_MAX);
        self.proposals = std::mem::take(&mut kept.proposals);
        let shared = Arc::new(case.clone());
        for proposal in &mut self.proposals {
            // A new pattern is made against no case (TP18 b).
            proposal.against =
                (proposal.current && !proposal.is_pattern()).then(|| Arc::clone(&shared));
            proposal.current = false;
            // A revision of the session the copy was made in: no step of
            // this one, so not one to be found undone (#1655).
            if let ProposalStatus::Accepted { revision, .. } = &mut proposal.status {
                *revision = None;
            }
        }
        self.open = None;
        self.started = false;
        self.rebasing = Rebase::default();
    }

    /// Whether what `proposal` is built on is followed: it is open, or
    /// rejected or accepted and undone, and so may be opened again (#1655).
    /// One accepted is built on one not accepted only once that one was
    /// opened again.
    fn may_be_open(&self, proposal: &Proposal) -> bool {
        !matches!(proposal.status, ProposalStatus::Accepted { .. })
            || proposal
                .after
                .as_deref()
                .and_then(|after| self.proposal(after))
                .is_some_and(|after| !matches!(after.status, ProposalStatus::Accepted { .. }))
    }

    fn proposal_index(&self, id: &str) -> Result<usize, Refusal> {
        self.proposals
            .iter()
            .position(|proposal| proposal.id == id)
            .ok_or_else(|| Refusal::new(PROPOSAL_UNKNOWN, vec![id.to_owned()]))
    }
}

/// The mark in what stands for an element that is made no more, as
/// `claim_5!gone1` ([`unnamed_like`]): an id is an `NCName`, which
/// holds no `!`, so libSACM gives and takes none with it.
const GONE: &str = "!gone";

/// What stands in place of `id`, an element that is made no more or has no
/// id of its own yet: `id` marked ([`GONE`]), so that it is the id of nothing
/// in the case, now or later, nor of a reserved one (#1749); and another than
/// any in `named` ([`Review::named_in`]), which it is added to.
fn unnamed_like(id: &str, named: &mut HashSet<String>) -> String {
    let stem = stood_in_for(id);
    let mut number = 1;
    loop {
        let other = format!("{stem}{GONE}{number}");
        if named.insert(other.clone()) {
            return other;
        }
        number += 1;
    }
}

/// Whether `id` stands for an element that is made no more, or has no id
/// until its proposal is made again ([`GONE`]): nothing can be named by it.
pub fn stands_in(id: &str) -> bool {
    id.contains(GONE)
}

/// The id an element had that `id` stands in for ([`GONE`]), to show it by:
/// `None` where it stands in for none.
pub fn id_had(id: &str) -> Option<String> {
    stands_in(id).then(|| stood_in_for(id).to_owned())
}

/// The id the element had that `id` stands in for ([`GONE`]); `id` itself
/// where it stands in for none.
pub(crate) fn stood_in_for(id: &str) -> &str {
    id.split_once(GONE).map_or(id, |(had, _)| had)
}

/// Refused, as a command that cannot be made is, when one of `steps` names
/// an element that is made no more ([`GONE`]), whatever a file may hold
/// (#1749): by proposal `id`, and the command's place. One of its own is
/// given its id by the command that makes it, and one of `given`, by the
/// proposal it is built on, just made again.
fn names_gone(id: &str, steps: &[Step], given: &HashMap<String, String>) -> Result<(), Refusal> {
    let mut made: HashSet<&str> = HashSet::new();
    for (index, step) in steps.iter().enumerate() {
        let gone = |named: &String| stands_in(named) && !made.contains(named.as_str());
        if step.command.with_ids(given).ids().iter().any(gone) {
            return Err(not_made(id, &Replayed { index, error: None }));
        }
        made.extend(step.created.iter().map(String::as_str));
    }
    Ok(())
}

/// The node of which `command` names a further description by its place.
fn described(command: &af_session::Command) -> Option<&str> {
    match command {
        af_session::Command::SetDescriptionText { element, .. }
        | af_session::Command::RemoveDescription { element, .. } => Some(element),
        _ => None,
    }
}

/// The description that `record`, of a command that names one of `node` by
/// its place, changed or deleted.
fn written_in<'a>(record: &'a ChangeRecord, node: &str) -> Option<&'a str> {
    let touched = record.changed.iter().chain(&record.deleted);
    touched.map(String::as_str).find(|id| *id != node)
}

/// Refused when `proposal` is accepted or rejected.
/// Refused with [`PROPOSAL_CITED_UNNAMED`] where a file it cites had no name
/// from a folder the case was saved to.
fn cites_unnamed(proposal: &Proposal) -> Option<Refusal> {
    let part = proposal.unnamed.first()?;
    Some(Refusal::new(
        PROPOSAL_CITED_UNNAMED,
        vec![proposal.id.clone(), part.clone()],
    ))
}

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

/// What making one proposal again in a rebase came to (AU2): nothing to
/// make, stale with why, or made again on the case with its commands as
/// they now run.
enum Outcome {
    Kept,
    /// Made against the case as it is, as after an Undo: kept, but an id it
    /// makes may be reserved since, and it then gives another (#1817).
    Same,
    Held(Held),
    Made {
        steps: Vec<Step>,
        renamed: Vec<Renamed>,
        ids: Vec<(String, String)>,
    },
}

/// The case a rebase makes proposals again on, and what it keeps from one
/// proposal to the next: its view, the case each was made against with its
/// view and what the change of the case touched, the same for every
/// proposal made against it, and what each made again leaves, for those
/// built on it (AU4).
struct On {
    shared: Arc<Document>,
    view: af_gsn::view::View,
    changes: Vec<(Arc<Document>, af_gsn::view::View, Vec<String>)>,
    left: HashMap<String, Left>,
}

impl On {
    fn new(case: &Document, language: &str, left: HashMap<String, Left>) -> Self {
        Self {
            shared: Arc::new(case.clone()),
            view: af_gsn::view::view(case, language),
            changes: Vec::new(),
            left,
        }
    }
}

/// The rebase made one proposal a slice (RS6 of
/// `docs/roadmap/responsiveness.md`): after a change of the case the
/// proposals wait to be made again, and each slice makes the next. Not
/// the review's content: a copy of the review keeps which proposals wait,
/// and makes them again from the start.
#[derive(Default)]
pub(crate) struct Rebase {
    /// The open proposals not yet made again on the case as it is, in the
    /// order they were made.
    waiting: Vec<String>,
    /// Those made again and not yet taken in, with what each came to: a
    /// proposal is taken in with every one built on the same as it
    /// (AU4), once none of those waits, so a change of the case between
    /// two slices never leaves one made on a case and one built on it on
    /// another.
    made: Vec<(String, Outcome)>,
    /// Whether a proposal taken in changed since the review's revision last
    /// went up for the rebase: it goes up once every one is made again, as
    /// a rebase inside the change moved it once (AU2).
    moved: bool,
    /// The case they are made on, made at the first slice that needs it.
    on: Option<On>,
    /// The session's state of the case each one that waits was last judged
    /// on, the case before the change that set it waiting: it is shown as
    /// it was there until it is made again (RS6).
    since: HashMap<String, u32>,
}

impl Clone for Rebase {
    /// The proposals that wait, those made and not taken in among them: the
    /// copy makes them again from the start.
    fn clone(&self) -> Self {
        let mut waiting = self.waiting.clone();
        waiting.extend(self.made.iter().map(|(id, _)| id.clone()));
        Self {
            waiting,
            made: Vec::new(),
            moved: self.moved,
            on: None,
            since: self.since.clone(),
        }
    }
}

impl PartialEq for Rebase {
    /// Work under way, not what the review holds.
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl std::fmt::Debug for Rebase {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Rebase")
            .field("waiting", &self.waiting)
            .field("made", &self.made.len())
            .field("moved", &self.moved)
            .finish_non_exhaustive()
    }
}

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
        let pending = std::mem::take(&mut self.rebasing).moved;
        let before = self.revision;
        // Kept on the case as it is, as after an Undo: as in slices.
        let same: Vec<String> = (self.proposals.iter())
            .filter(|proposal| {
                proposal.status == ProposalStatus::Open
                    && self.open.as_deref() != Some(proposal.id.as_str())
                    && proposal.against.as_deref() == Some(case)
            })
            .map(|proposal| proposal.id.clone())
            .collect();
        let rebased = self.rebase_with(case, language, HashMap::new(), None);
        self.carry_ids(None, &rebased, case);
        let mut numbered = false;
        for id in same {
            numbered |= self.numbered_as_reserved(&id, case, language);
        }
        if (pending || numbered) && self.revision == before {
            self.revision += 1;
        }
        rebased
    }

    /// [`Review::rebase`], given what proposals made again already leave
    /// (`left`, by id), for those built on them, and, with `within`, only
    /// for the proposals built on that one, and on them.
    fn rebase_with(
        &mut self,
        case: &Document,
        language: &str,
        left: HashMap<String, Left>,
        within: Option<&str>,
    ) -> Vec<Rebased> {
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
        let mut on = Some(On::new(case, language, left));
        let mut rebased = Vec::new();
        let mut moved = false;
        // Made in order, a proposal comes after the one it is built on: that
        // one is made again first, and what it leaves is given to it (AU4).
        for index in 0..self.proposals.len() {
            let outcome = self.made_one(index, case, language, &mut on, within);
            let shared = on.as_ref().map(|on| Arc::clone(&on.shared));
            let (changed, made) = self.taken_in(index, outcome, shared.as_ref());
            moved |= changed;
            rebased.extend(made);
        }
        if moved {
            self.revision += 1;
        }
        rebased
    }

    /// The proposal at `index` made again on `case` (AU2), on `on`, made
    /// now if it is not yet: what it comes to, the proposal left as it is.
    /// What it leaves is kept in `on` for those built on it (AU4).
    fn made_one(
        &self,
        index: usize,
        case: &Document,
        language: &str,
        on: &mut Option<On>,
        within: Option<&str>,
    ) -> Outcome {
        let proposal = &self.proposals[index];
        if proposal.status != ProposalStatus::Open
            || self.open.as_deref() == Some(proposal.id.as_str())
            || within.is_some_and(|within| !self.descends(&proposal.id, within))
        {
            return Outcome::Kept;
        }
        let Some(was) = proposal.against.clone() else {
            return Outcome::Kept;
        };
        if *was == *case {
            return Outcome::Same;
        }
        let on = on.get_or_insert_with(|| On::new(case, language, HashMap::new()));
        let built_on = match proposal.after.as_deref() {
            None => None,
            Some(after) => match on.left.get(after) {
                Some(made) => Some(made.clone()),
                None => {
                    // The one it is built on was not made again on the
                    // case. Current, it was made again by the user, and
                    // this one waits to be made again on it (PP7); else
                    // it is stale, or gone, and so is this one.
                    let current = self.proposal(after).is_some_and(|after| {
                        after.status == ProposalStatus::Open
                            && self.proposal_state(after, case) == ProposalState::Current
                    });
                    // Built on one since accepted, it was stale on its
                    // own when that one was: it keeps why (AU4).
                    let accepted = self.proposal(after).is_some_and(|after| {
                        matches!(after.status, ProposalStatus::Accepted { .. })
                    });
                    if current || accepted {
                        return Outcome::Kept;
                    }
                    return Outcome::Held(Held {
                        code: PROPOSAL_AFTER_GONE.to_owned(),
                        arguments: vec![proposal.id.clone(), after.to_owned()],
                    });
                }
            },
        };
        let known = on
            .changes
            .iter()
            .position(|(known, _, _)| Arc::ptr_eq(known, &was) || **known == *was);
        let at = known.unwrap_or_else(|| {
            let was_view = af_gsn::view::view(&was, language);
            let touched = case_touched(&was, &was_view, case, &on.view);
            on.changes.push((Arc::clone(&was), was_view, touched));
            on.changes.len() - 1
        });
        let (_, was_view, touched) = &on.changes[at];
        let again = made_again(
            &proposal.id,
            &proposal.steps,
            &was,
            was_view,
            touched,
            case,
            &on.view,
            language,
            built_on.as_ref(),
        );
        match again {
            Ok(Again {
                steps,
                renamed,
                then,
                now,
                ..
            }) => {
                let ids: Vec<(String, String)> = renamed
                    .iter()
                    .filter(|pair| pair.was != pair.is)
                    .map(|pair| (pair.was.clone(), pair.is.clone()))
                    .collect();
                // What those built on it were given, and what it gave
                // another id this time, for those built on it: kept only
                // where one is, as two whole documents each.
                if self
                    .proposals
                    .iter()
                    .any(|each| each.after.as_deref() == Some(proposal.id.as_str()))
                {
                    let mut given = built_on.map(|on| on.given).unwrap_or_default();
                    given.extend(ids.iter().cloned());
                    on.left.insert(
                        proposal.id.clone(),
                        Left {
                            then: Arc::new(then),
                            now: Arc::new(now.document().clone()),
                            given,
                        },
                    );
                }
                Outcome::Made {
                    steps,
                    renamed,
                    ids,
                }
            }
            Err(held) => Outcome::Held(held),
        }
    }

    /// What making the proposal at `index` again came to, taken in: made
    /// against `shared`, the case it was made on, or held stale. Whether it
    /// changed what the review shows, and the proposal made again.
    fn taken_in(
        &mut self,
        index: usize,
        outcome: Outcome,
        shared: Option<&Arc<Document>>,
    ) -> (bool, Option<Rebased>) {
        let proposal = &mut self.proposals[index];
        match outcome {
            Outcome::Kept | Outcome::Same => (false, None),
            Outcome::Held(held) => {
                if proposal.held.as_ref() == Some(&held) {
                    return (false, None);
                }
                proposal.held = Some(held);
                (true, None)
            }
            Outcome::Made {
                steps,
                renamed,
                ids,
            } => {
                let Some(shared) = shared else {
                    return (false, None);
                };
                let moved =
                    proposal.steps != steps || !renamed.is_empty() || proposal.held.is_some();
                proposal.steps = steps;
                compose(&mut proposal.renamed, renamed);
                proposal.held = None;
                proposal.against = Some(Arc::clone(shared));
                (
                    moved,
                    Some(Rebased {
                        id: proposal.id.clone(),
                        ids,
                    }),
                )
            }
        }
    }

    // ----- In slices (RS6) -----

    /// The case changed outside a proposal (AU2): every open proposal, but
    /// the one open, made against a case waits to be made again on it, by
    /// [`Review::rebase_next`] one at a time, or by the call that needs it
    /// first ([`Review::settle`]). What was made again for the case before
    /// and not yet taken in is made again for this one.
    ///
    /// `was` is the session's state of the case before the change, if
    /// known: one that did not wait yet is shown as it was judged there
    /// until it is made again ([`Review::judged_now`]).
    pub fn case_changed(&mut self, was: Option<u32>) {
        let waiting: Vec<String> = self
            .proposals
            .iter()
            .filter(|proposal| {
                proposal.status == ProposalStatus::Open
                    && self.open.as_deref() != Some(proposal.id.as_str())
                    && proposal.against.is_some()
            })
            .map(|proposal| proposal.id.clone())
            .collect();
        let mut since = HashMap::new();
        for id in &waiting {
            let judged = if self.waits(id) {
                self.rebasing.since.get(id).copied()
            } else {
                was
            };
            if let Some(state) = judged {
                since.insert(id.clone(), state);
            }
        }
        self.rebasing = Rebase {
            waiting,
            moved: self.rebasing.moved,
            since,
            ..Rebase::default()
        };
    }

    /// Makes the next proposal waiting again on `case`, the case as it is
    /// since [`Review::case_changed`]: one proposal a slice (RS6). How many
    /// still wait after it; 0 once every one is made again, when the
    /// review's revision goes up if one of them changed, as a rebase inside
    /// the change moved it.
    ///
    /// What the next proposal is made on is made ready in a slice of its
    /// own when it is not yet: the case's copy and view, then what changed
    /// since the case it was made against. Each takes about as long as a
    /// proposal, so no slice is much longer than one.
    pub fn rebase_next(&mut self, case: &Document, language: &str) -> usize {
        if let Some(next) = self.rebasing.waiting.first().cloned()
            && self.ready(&next, case, language)
        {
            self.make_waiting(&next, case, language);
        }
        self.take_in_made(case, language);
        self.waiting()
    }

    /// Whether what proposal `id` is made again on is ready: if not, the
    /// first part of it is made now, a slice of its own.
    fn ready(&mut self, id: &str, case: &Document, language: &str) -> bool {
        let Some(proposal) = self.proposal(id) else {
            return true;
        };
        if proposal.status != ProposalStatus::Open
            || self.open.as_deref() == Some(proposal.id.as_str())
        {
            return true;
        }
        let Some(was) = proposal.against.clone() else {
            return true;
        };
        let Some(on) = self.rebasing.on.as_mut() else {
            if *was != *case {
                self.rebasing.on = Some(On::new(case, language, HashMap::new()));
                return false;
            }
            return true;
        };
        if on
            .changes
            .iter()
            .any(|(known, _, _)| Arc::ptr_eq(known, &was) || **known == *was)
            || *was == *case
        {
            return true;
        }
        let was_view = af_gsn::view::view(&was, language);
        let touched = case_touched(&was, &was_view, case, &on.view);
        on.changes.push((was, was_view, touched));
        false
    }

    /// Makes every proposal waiting again on `case` now.
    pub fn settle_all(&mut self, case: &Document, language: &str) {
        while let Some(next) = self.rebasing.waiting.first().cloned() {
            self.make_waiting(&next, case, language);
        }
        self.take_in_made(case, language);
    }

    /// Makes proposal `id` again on `case` now if it waits, before what is
    /// asked of it: an accept, Make again, an open, or an agent's answer
    /// about it (RS6). With it, those it is built on and those built on the
    /// same, so each is made on what the one before it leaves now (AU4).
    pub fn settle(&mut self, id: &str, case: &Document, language: &str) {
        let root = self.root(id);
        let family: Vec<String> = self
            .rebasing
            .waiting
            .iter()
            .filter(|waiting| self.root(waiting) == root)
            .cloned()
            .collect();
        for next in family {
            self.make_waiting(&next, case, language);
        }
        self.take_in_made(case, language);
    }

    /// How many proposals wait to be made again on the case as it is.
    pub fn waiting(&self) -> usize {
        self.rebasing.waiting.len() + self.rebasing.made.len()
    }

    /// What the chain ending in `id` leaves, as [`Review::leaves`] gives
    /// it, for showing: while `id` waits to be made again (RS6), on the
    /// case it was last made against, as it was last judged.
    ///
    /// # Errors
    ///
    /// As [`Review::leaves`].
    pub fn leaves_shown(
        &self,
        id: &str,
        case: &Document,
        language: &str,
    ) -> Result<Vec<(String, Document)>, Refusal> {
        match self
            .proposal(id)
            .and_then(|proposal| proposal.against.clone())
        {
            Some(was) if self.waits(id) => self.leaves(id, &was, language),
            _ => self.leaves(id, case, language),
        }
    }

    /// Whether proposal `id` waits to be made again on the case as it is:
    /// until it is, it is shown as it was last judged, being checked.
    pub fn waits(&self, id: &str) -> bool {
        self.proposal(id)
            .is_some_and(|proposal| proposal.status == ProposalStatus::Open)
            && (self.rebasing.waiting.iter().any(|waiting| waiting == id)
                || self.rebasing.made.iter().any(|(made, _)| made == id))
    }

    /// The cases the proposals that wait were last judged on, each compared
    /// once with each case they and those they are built on were made
    /// against (RS6): for reading their states as last judged
    /// ([`Review::judged_state`]). `document_at` gives the case at a
    /// session's state while its history holds it.
    pub fn judged_now<'d>(&self, document_at: &dyn Fn(u32) -> Option<&'d Document>) -> JudgedNow {
        let mut judged = JudgedNow::default();
        for proposal in &self.proposals {
            let Some(&state) = self.rebasing.since.get(&proposal.id) else {
                continue;
            };
            if !self.waits(&proposal.id) {
                continue;
            }
            let Some(case) = document_at(state) else {
                continue;
            };
            judged.known.push(state);
            let mut at = proposal;
            for _ in 0..=self.proposals.len() {
                if let Some(against) = &at.against {
                    let key = (Arc::as_ptr(against), state);
                    if !judged.same.iter().any(|(known, _)| *known == key) {
                        judged.same.push((key, **against == *case));
                    }
                }
                match at.after.as_deref().and_then(|after| self.proposal(after)) {
                    Some(after) => at = after,
                    None => break,
                }
            }
        }
        judged
    }

    /// Proposal `proposal` as it was last judged: for one that waits to be
    /// made again, until it is (RS6). On the case before the change that
    /// set it waiting, while the session's history holds it (`judged`);
    /// else from what it holds, against a case or held stale (PP2, AU2),
    /// one built on another current only if made against the same case as
    /// that one: not once that one was made again on its own (PP7).
    pub fn judged_state(&self, proposal: &Proposal, judged: &JudgedNow) -> ProposalState {
        if let Some(&state) = self.rebasing.since.get(&proposal.id)
            && judged.known.contains(&state)
        {
            return self.state_with(proposal, &|against| {
                against.as_ref().is_some_and(|against| {
                    judged
                        .same
                        .iter()
                        .any(|(key, same)| *key == (Arc::as_ptr(against), state) && *same)
                })
            });
        }
        self.state_by_itself(proposal)
    }

    /// [`Review::judged_state`] with no case to judge on: from what the
    /// proposal and those it is built on hold.
    fn state_by_itself(&self, proposal: &Proposal) -> ProposalState {
        if proposal.is_pattern() {
            return ProposalState::Current;
        }
        let mut at = proposal;
        for _ in 0..=self.proposals.len() {
            let Some(against) = at.against.as_ref() else {
                return ProposalState::Stale;
            };
            if at.held.is_some() || !at.unnamed.is_empty() || self.linked_changed(at).is_some() {
                return ProposalState::Stale;
            }
            match at.after.as_deref().map(|after| self.proposal(after)) {
                None => return ProposalState::Current,
                Some(Some(after))
                    if after.status == ProposalStatus::Open
                        && after.against.as_ref().is_some_and(|theirs| {
                            Arc::ptr_eq(theirs, against) || **theirs == **against
                        }) =>
                {
                    at = after;
                }
                Some(_) => return ProposalState::Stale,
            }
        }
        ProposalState::Stale
    }

    /// The proposal `id` made again, out of the waiting, with what it came
    /// to kept until it is taken in.
    fn make_waiting(&mut self, id: &str, case: &Document, language: &str) {
        self.rebasing.waiting.retain(|waiting| waiting != id);
        let Ok(index) = self.proposal_index(id) else {
            return;
        };
        let mut on = self.rebasing.on.take();
        let outcome = self.made_one(index, case, language, &mut on, None);
        self.rebasing.on = on;
        self.rebasing.made.push((id.to_owned(), outcome));
    }

    /// Takes in what was made again of each proposal built on the same as
    /// no proposal still waiting (AU4); once none waits, the review's
    /// revision goes up if one changed, and the case made on is let go.
    ///
    /// One kept on the case it was made against is numbered again where an id
    /// it makes is another's meanwhile, and those built on it with it: they
    /// would name the ids they had (#1817).
    fn take_in_made(&mut self, case: &Document, language: &str) {
        let roots: Vec<String> = self
            .rebasing
            .waiting
            .iter()
            .map(|waiting| self.root(waiting))
            .collect();
        let made = std::mem::take(&mut self.rebasing.made);
        let (ready, still): (Vec<_>, Vec<_>) = made
            .into_iter()
            .partition(|(id, _)| !roots.contains(&self.root(id)));
        self.rebasing.made = still;
        let shared = self.rebasing.on.as_ref().map(|on| Arc::clone(&on.shared));
        let mut again = Vec::new();
        let mut same = Vec::new();
        for (id, outcome) in ready {
            if matches!(outcome, Outcome::Same) {
                same.push(id.clone());
            }
            // Decided or removed since it was made again: nothing to take in.
            let Some(index) = self
                .proposals
                .iter()
                .position(|proposal| proposal.id == id && proposal.status == ProposalStatus::Open)
            else {
                continue;
            };
            let (moved, made) = self.taken_in(index, outcome, shared.as_ref());
            self.rebasing.moved |= moved;
            again.extend(made);
        }
        if let Some(case) = shared {
            self.carry_ids(None, &again, &case);
        }
        for id in same {
            self.rebasing.moved |= self.numbered_as_reserved(&id, case, language);
        }
        if self.rebasing.waiting.is_empty() && self.rebasing.made.is_empty() {
            if std::mem::take(&mut self.rebasing.moved) {
                self.revision += 1;
            }
            self.rebasing.on = None;
        }
    }

    /// The first of the proposals `id` is built on, and they on, or `id`
    /// itself: those built on the same are made again together (AU4).
    fn root(&self, id: &str) -> String {
        let mut at = id.to_owned();
        for _ in 0..=self.proposals.len() {
            match self
                .proposal(&at)
                .and_then(|proposal| proposal.after.clone())
                .filter(|after| self.proposal(after).is_some())
            {
                Some(after) => at = after,
                None => break,
            }
        }
        at
    }

    /// Commands an agent made on `then`, an earlier state of the case, made
    /// against `case`, the case now, by AU2's rule (AU6): run on `then` as
    /// [`Review::made`] runs them, then made again on `case` as a proposal
    /// made against `then` would be at the rebase, and judged by what the
    /// change from `then` to `case` touched. The commands name what the case
    /// held then, and, built on the proposal `after`, what it left of the
    /// case then, by the ids they had then; the proposal filed names each
    /// by the id it has now. A command that changes nothing then is not
    /// kept, as [`Review::made`] keeps none; a reason's place is still
    /// that of the command as given.
    ///
    /// # Errors
    ///
    /// [`NotSince::Refused`]: what [`Review::made`] refuses of the commands
    /// on the case then, or [`Review::leaves`] of `after` on the case now.
    /// [`NotSince::Held`]: why a proposal made then would be stale now, as
    /// the rebase holds one, without a proposal's id; built on a proposal
    /// whose commands do not run on the case then, [`PROPOSAL_AFTER_GONE`]
    /// naming it.
    pub fn made_since(
        &self,
        steps: &[Step],
        after: Option<&str>,
        then: &Document,
        case: &Document,
        language: &str,
    ) -> Result<Since, NotSince> {
        // Built on another: on what it leaves now, as filing would be, and
        // on what it left of the case then, with its ids there.
        let (on, given) = match after {
            Some(after) => {
                let now = self
                    .leaves(after, case, language)
                    .map_err(NotSince::Refused)?
                    .pop()
                    .map(|(_, document)| document)
                    .ok_or_else(|| {
                        NotSince::Refused(Refusal::new(PROPOSAL_UNKNOWN, vec![after.to_owned()]))
                    })?;
                let (left, there) = self.left_then(after, then, language).ok_or_else(|| {
                    NotSince::Held(Held {
                        code: PROPOSAL_AFTER_GONE.to_owned(),
                        arguments: vec![after.to_owned()],
                    })
                })?;
                // Named then by the ids they had there, given now's.
                let given: HashMap<String, String> =
                    there.into_iter().map(|(now, then)| (then, now)).collect();
                (Some((left, now)), given)
            }
            None => (None, HashMap::new()),
        };
        let base_then = on.as_ref().map_or(then, |(left, _)| left);
        let (made_then, created_then, kept, _) =
            Review::made_kept(base_then, steps, language).map_err(NotSince::Refused)?;
        let was_view = af_gsn::view::view(then, language);
        let case_view = af_gsn::view::view(case, language);
        let touched = case_touched(then, &was_view, case, &case_view);
        let left = on.clone().map(|(left, now)| Left {
            then: Arc::new(left),
            now: Arc::new(now),
            given,
        });
        let again = made_again(
            "",
            &made_then.steps(),
            then,
            &was_view,
            &touched,
            case,
            &case_view,
            language,
            left.as_ref(),
        )
        .map_err(|mut held| {
            held.arguments.remove(0);
            // A place is of the steps kept: said as the command's given.
            if held.code == PROPOSAL_REACHES || held.code == PROPOSAL_NOT_MADE {
                let given = held
                    .arguments
                    .first()
                    .and_then(|place| place.parse::<usize>().ok())
                    .and_then(|place| kept.get(place.checked_sub(1)?));
                if let (Some(given), Some(place)) = (given, held.arguments.first_mut()) {
                    *place = (given + 1).to_string();
                }
            }
            NotSince::Held(held)
        })?;
        let ids: HashMap<&str, &str> = again
            .renamed
            .iter()
            .filter(|pair| pair.was != pair.is)
            .map(|pair| (pair.was.as_str(), pair.is.as_str()))
            .collect();
        let created = created_then
            .into_iter()
            .map(|made| {
                made.into_iter()
                    .map(|id| {
                        ids.get(id.as_str())
                            .map_or(id.clone(), |is| (*is).to_owned())
                    })
                    .collect()
            })
            .collect();
        // Each command as it ran on the case now, by its step's place: the
        // ids it names those the case and what `after` leaves give now.
        let run = kept
            .iter()
            .zip(again.run)
            .filter_map(|(index, command)| Some((*index, command?)))
            .collect();
        Ok(Since {
            made: again.now,
            on: on.map(|(_, now)| now),
            created,
            run,
        })
    }

    /// What the proposal `id` and every one it is built on leave of `then`,
    /// an earlier state of the case, each run on what the one before left,
    /// the first on `then`; with each id their commands give now that stands
    /// for another there (AU6). `None` when one does not run there.
    fn left_then(
        &self,
        id: &str,
        then: &Document,
        language: &str,
    ) -> Option<(Document, HashMap<String, String>)> {
        let mut chain = Vec::new();
        let mut at = Some(id.to_owned());
        while let Some(this) = at {
            if chain.contains(&this) {
                break;
            }
            at = self.proposal(&this)?.after.clone();
            chain.push(this);
        }
        chain.reverse();
        let mut document = then.clone();
        let mut ids: HashMap<String, String> = HashMap::new();
        for this in &chain {
            let steps = &self.proposal(this)?.steps;
            let (session, records) =
                Session::replayed_given(document, 0, steps, language, &ids).ok()?;
            for (step, record) in steps.iter().zip(&records) {
                let made = match record {
                    Some(record) => record.pairing(&step.created),
                    None => step.created.is_empty().then_some(&[][..]),
                };
                if let Some(made) = made {
                    for (now, there) in step.created.iter().zip(made) {
                        if now != there {
                            ids.insert(now.clone(), there.clone());
                        }
                    }
                }
            }
            document = session.document().clone();
        }
        Some((document, ids))
    }

    /// Whether the proposal `id` is built on `on`, or on one built on it.
    fn descends(&self, id: &str, on: &str) -> bool {
        let mut at = self.proposal(id).and_then(|p| p.after.clone());
        let mut seen = 0;
        while let Some(this) = at {
            if this == on {
                return true;
            }
            seen += 1;
            if seen > self.proposals.len() {
                return false;
            }
            at = self.proposal(&this).and_then(|p| p.after.clone());
        }
        false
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

/// What [`Review::made`] gives, with the place, from 0, of each command
/// the session kept a step of, and each such command as it ran.
type Kept = (
    Session,
    Vec<Vec<String>>,
    Vec<usize>,
    Vec<(usize, af_session::Command)>,
);

/// What [`Review::made_run`] gives: the session, the ids each command
/// created, and each command that changed the case as it ran, by the
/// place, from 0, of its step.
pub type Made = (Session, Vec<Vec<String>>, Vec<(usize, af_session::Command)>);

/// Commands made on an earlier state of the case, made against it now
/// ([`Review::made_since`], AU6).
pub struct Since {
    /// The commands run on the case now, or on what the proposal they are
    /// built on leaves of it: what [`Review::propose`] files.
    pub made: Session,
    /// What the proposal they are built on leaves of the case now, if one.
    pub on: Option<Document>,
    /// The ids each command created, in their order, as they are now.
    pub created: Vec<Vec<String>>,
    /// Each command that changed the case as it ran on the case now, by
    /// the place, from 0, of the command given: the ids it names those it
    /// has now, renamed as the rebase renames them (#1366).
    pub run: Vec<(usize, af_session::Command)>,
}

/// Why commands made on an earlier state of the case are not made against
/// it now ([`Review::made_since`], AU6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotSince {
    /// Refused as they would be on the state they were made on.
    Refused(Refusal),
    /// Stale now, as the rebase holds a proposal (AU2): the code and its
    /// arguments, without a proposal's id.
    Held(Held),
}

/// A proposal made again on the case: its commands as they now run, each
/// element they created that has another id or identifier now, and what it
/// left in its last run and leaves now, for those built on it (AU4).
struct Again {
    steps: Vec<Step>,
    renamed: Vec<Renamed>,
    then: Document,
    now: Session,
    /// Each step's command as it ran now, if it changed the case.
    run: Vec<Option<af_session::Command>>,
}

/// What a proposal made again in a rebase left in its last run and leaves
/// now, with the ids those built on it name that stand for others now: its
/// own and those it was given (AU4).
#[derive(Clone)]
struct Left {
    then: Arc<Document>,
    now: Arc<Document>,
    given: HashMap<String, String>,
}

/// The proposal `id` of `steps`, last made against `was`, made again on
/// `case` (AU2): its commands as they now run, or why it is stale. Built on
/// another (AU4), `on` is what that one left then and leaves now: its
/// commands ran on the one and run on the other, given that one's new ids.
/// It is judged by the change of the case alone, never by what that one
/// changes.
#[allow(clippy::too_many_arguments)]
fn made_again(
    id: &str,
    steps: &[Step],
    was: &Document,
    was_view: &af_gsn::view::View,
    touched: &[String],
    case: &Document,
    case_view: &af_gsn::view::View,
    language: &str,
    on: Option<&Left>,
) -> Result<Again, Held> {
    let held = |code: &str, mut arguments: Vec<String>| {
        arguments.insert(0, id.to_owned());
        Held {
            code: code.to_owned(),
            arguments,
        }
    };
    let unmade = |replayed: &Replayed| {
        let refusal = not_made(id, replayed);
        Held {
            code: refusal.code.to_owned(),
            arguments: refusal.arguments,
        }
    };
    let (base_then, base_now, given) = match on {
        Some(on) => (&*on.then, &*on.now, on.given.clone()),
        None => (was, case, HashMap::new()),
    };
    let (last, last_records) =
        Session::replayed_each(base_then.clone(), 0, steps, language).map_err(|r| unmade(&r))?;
    let (now, now_records) = Session::replayed_given(base_now.clone(), 0, steps, language, &given)
        .map_err(|r| unmade(&r))?;
    if now.document() == base_now {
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
        let paired = match now_record {
            Some(record) => record.pairing(&step.created).is_some(),
            None => step.created.is_empty(),
        };
        if !paired || (then.is_some() && now_record.is_none()) {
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
        // A line's description is of all its premises (W109): written for
        // others than it has now, a premise the user added or took away.
        // And it is the line's own: changed since, the relationship itself
        // is touched, which `reach` says only where the proposal gives the
        // line no other premise (#1751).
        if let af_session::Command::SetText {
            element,
            field: af_gsn::commands::TextField::Statement,
            ..
        } = &step.command
        {
            theirs.extend(
                touched
                    .iter()
                    .filter(|line| {
                        line.strip_prefix(element.as_str())
                            .is_some_and(|ends| ends.is_empty() || ends.starts_with(' '))
                    })
                    .cloned(),
            );
        }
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
    let run = now_records
        .iter()
        .map(|record| record.as_ref().map(|record| record.command.clone()))
        .collect();
    Ok(Again {
        steps: now.steps(),
        renamed,
        then: last.document().clone(),
        now,
        run,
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
    touched.extend(renamed_roots(was, case));
    touched
}

/// The root packages of `after` whose name is not what it was in `before`:
/// a package touches nothing ([`touches`]), but a root's name is a
/// pattern's name (R33), which a proposal sets (W77) and the user may set
/// after it, so a change of it is one of its own.
fn renamed_roots(before: &Document, after: &Document) -> Vec<String> {
    let name = |document: &Document, id: &str| {
        document
            .get(id)
            .and_then(|root| root.name())
            .and_then(|name| name.content().map(str::to_owned))
    };
    after
        .roots()
        .map(|root| root.id().as_str())
        .filter(|id| before.get(id).is_some() && name(before, id) != name(after, id))
        .map(str::to_owned)
        .collect()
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
    // What a report covers is said of that report alone (W106): the input it
    // now names, made or found, and one it left, are no part of what the
    // command does to the case.
    if let af_session::Command::SetCovers { artifact, .. } = &record.command {
        return vec![artifact.clone()]
            .into_iter()
            .filter(|id| case.get(id.as_str()).is_some())
            .collect();
    }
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
    // A root package renamed (W77): its name, which [`touches`] does not
    // say for a package.
    if record
        .changed
        .iter()
        .any(|id| case.roots().any(|root| root.id().as_str() == id.as_str()))
    {
        reached.extend(renamed_roots(case, made));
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
        // What a report covers is the report's (V37).
        if af_session::is_dependency(element) {
            return element
                .references(sacm::model::ReferenceEnd::ArtifactSource)
                .iter()
                .map(|source| source.as_str().to_owned())
                .collect();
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
    // `claim_3`, are two elements, not one renamed twice. And each follows
    // the one that had its id before any of them was given another (#1752).
    let kept: Vec<String> = renamed.iter().map(|pair| pair.is.clone()).collect();
    let mut new = Vec::new();
    for pair in now {
        match kept.iter().position(|is| *is == pair.was) {
            Some(at) => {
                let kept = &mut renamed[at];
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
                .and_then(|record| record.pairing(&step.created))
                .unwrap_or_default();
            step.created
                .iter()
                .cloned()
                .zip(made.iter().cloned())
                .collect::<Vec<_>>()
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
