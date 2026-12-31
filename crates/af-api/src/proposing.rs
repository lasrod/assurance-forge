//! The review's proposals: started, shown, accepted, made again after a change
//! of the case, and closed.

use crate::contract::{self, EditResult};
use crate::refusals::{NOTHING_OPEN, refused};
use crate::reviewing::{DescribedNames, proposal_changes};
use crate::{Core, Proposed, count};
use af_gsn::commands;
use af_session::Session;

/// How many proposals of `review` still wait to be made again, and its revision.
fn rebasing(review: &af_review::Review, waiting: usize) -> contract::Rebasing {
    contract::Rebasing {
        waiting: u32::try_from(waiting).unwrap_or(u32::MAX),
        review_revision: review.revision(),
    }
}

impl Core {
    /// Makes the open proposals again after each change of the case one a
    /// call, as the shell asks for each ([`Core::rebase_next`]), so the
    /// change is answered first (RS6 of `docs/roadmap/responsiveness.md`).
    /// Every open proposal is still made again after every change (AU2);
    /// until it is, it is shown as last judged and being checked, and what
    /// needs it made again makes it first: an accept, Make again, an open,
    /// an agent's answer about it, and the review's report. The shells,
    /// whose pages ask, turn it on; a core with none to ask (af-mcp's own,
    /// the tests) makes them inside the change, as before.
    pub fn rebase_in_slices(&mut self, on: bool) {
        self.rebase_in_slices = on;
        if !on {
            self.settle_proposals();
        }
    }

    /// Makes the next open proposal that waits again on the case as it is
    /// (RS6): one proposal a call. `None` when nothing is open.
    pub fn rebase_next(&mut self) -> Option<contract::Rebasing> {
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        let open = self.open.as_mut()?;
        let before = open.review.revision();
        let waiting = if open.review.waiting() == 0 {
            0
        } else {
            let (case, review) = open.case_and_review(false);
            review.rebase_next(case, &language)
        };
        if open.review.revision() != before {
            open.problems = None;
        }
        Some(rebasing(&open.review, waiting))
    }

    /// Makes every open proposal that waits again now (RS6): before the
    /// review is written to a report, whose proposals are current only on
    /// the case they were made against.
    pub fn settle_proposals(&mut self) {
        self.settle(None, false);
    }

    /// Makes proposal `id` again now if it waits, with those built on the
    /// same, before the others that wait (RS6): what an accept, an open and
    /// the rest do first, and what the Review tab asks for the one it is to
    /// open next (RT9, #1926). How many still wait, and the review's
    /// revision; `None` when nothing is open.
    pub fn settle_proposal(&mut self, id: &str) -> Option<contract::Rebasing> {
        self.settle(Some(id), false);
        self.open
            .as_ref()
            .map(|open| rebasing(&open.review, open.review.waiting()))
    }

    /// Makes proposal `id` again now if it waits, with those built on the
    /// same, or every one for `None` (RS6): on the case, in `session`
    /// with a proposal open when `in_view`, as an agent's answer has it.
    /// The problem list, which carries the review's revision, is made
    /// again if that moved.
    pub(crate) fn settle(&mut self, id: Option<&str>, in_view: bool) {
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        let Some(open) = self.open.as_mut() else {
            return;
        };
        if open.review.waiting() == 0 {
            return;
        }
        let before = open.review.revision();
        let (case, review) = open.case_and_review(in_view);
        match id {
            Some(id) => review.settle(id, case, &language),
            None => review.settle_all(case, &language),
        }
        if open.review.revision() != before {
            open.problems = None;
        }
    }

    /// The file text of the new pattern the accepted proposal `id` holds
    /// (TP18 b; T8), which [`Core::open_proposed_pattern`] opens: `None`
    /// for no such proposal, or one not an accepted new pattern.
    pub fn accepted_pattern(&self, id: &str) -> Option<String> {
        self.open
            .as_ref()
            .and_then(|open| open.review.proposal(id))
            .filter(|proposal| {
                matches!(proposal.status, af_review::ProposalStatus::Accepted { .. })
            })
            .and_then(|proposal| proposal.pattern.clone())
    }

    /// Accepts the new pattern proposal `id` (TP18 b; T8): it is recorded
    /// accepted, the case unchanged, and with `resolve`, those of the
    /// findings it answers that are in `findings` resolved by `by` with that
    /// note, as [`Core::accept_chain_read`] resolves them. The interface then opens
    /// it with [`Core::open_proposed_pattern`], once the user has answered
    /// for the case open. `AF-REVIEW-041` for a proposal of commands, which
    /// [`Core::accept_proposal`] takes, and `AF-EDIT-094` for a text that is
    /// no pattern file, `AF-EDIT-146` for one of more lines than a file is
    /// opened with.
    pub fn accept_pattern_proposal(
        &mut self,
        id: &str,
        resolve: Option<&str>,
        findings: &[contract::FindingRead],
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let refused = self
            .open
            .as_ref()
            .and_then(|open| open.review.proposal(id))
            .and_then(|proposal| proposal.pattern.as_deref())
            .and_then(|text| {
                use sacm::xmi::{self, Mode, ReadOptions};
                if af_gsn::lines::ids(text.as_bytes()) > af_gsn::lines::IDS_MAX {
                    return Some(commands::Refusal::PatternLines);
                }
                let read = xmi::read(
                    text.as_bytes(),
                    &ReadOptions::default().with_mode(Mode::Strict),
                );
                match read {
                    Ok(read) if af_gsn::pattern::is_pattern(read.document()) => {
                        af_gsn::lines::too_many(read.document())
                            .then_some(commands::Refusal::PatternLines)
                    }
                    _ => Some(commands::Refusal::NotAPattern),
                }
            });
        if let Some(refusal) = refused {
            return contract::ReviewResult::Refused {
                code: refusal.code().to_owned(),
                arguments: vec![id.to_owned()],
            };
        }
        let language = self.fallback();
        let leave = self.left_open(&[id.to_owned()], findings);
        self.reviewed(|review, case| {
            crate::reviewing::all_as_shown(review, findings)?;
            review
                .accept_pattern(id, case.document, &language, resolve, &leave, by, at)
                .map(|_| Some(id.to_owned()))
        })
    }

    /// Starts a proposal on the case, answering the finding `answers` if
    /// given, by `by`, at `at`, and shows it: the case as it leaves it,
    /// changing nothing yet. Every edit then goes into it (PP3, PP8).
    pub fn start_proposal(
        &mut self,
        answers: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let id = match open.review.start(open.session.document(), answers, by, at) {
            Ok(proposal) => proposal.id.clone(),
            Err(refusal) => return refused(refusal.code),
        };
        let draft = Session::unbounded(open.session.document().clone(), self.revision);
        let case = std::mem::replace(&mut open.session, draft);
        open.proposed = Some(Proposed {
            id: id.clone(),
            case,
            answering: false,
        });
        self.show(Some(id))
    }

    /// Opens the proposal `id` and shows it: its commands made again on a
    /// copy of the case (PP3). A stale or a decided one is refused.
    pub fn open_proposal(&mut self, id: &str) -> EditResult {
        // Made again on the case first, if it waits to be (RS6).
        self.settle_proposal(id);
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let draft = match open
            .review
            .open(id, open.session.document(), self.revision, &language)
        {
            Ok(draft) => draft,
            Err(refusal) => return refused(refusal.code),
        };
        let case = std::mem::replace(&mut open.session, draft);
        open.proposed = Some(Proposed {
            id: id.to_owned(),
            case,
            answering: false,
        });
        self.show(Some(id.to_owned()))
    }

    /// Closes the proposal open, at `at`, and shows the case again (PP8).
    /// It is kept, unless it was started in this opening and changes
    /// nothing.
    pub fn close_proposal(&mut self, at: f64) -> EditResult {
        if self.open.is_none() {
            return refused(NOTHING_OPEN);
        }
        if !self.closed(at) {
            return refused(af_review::PROPOSAL_OPEN);
        }
        self.show(None)
    }

    /// Accepts the proposal `id` (PP5): the case becomes what it leaves, as
    /// one change Undo takes back. The proposal open is closed first. With
    /// `resolve`, each finding it answers is resolved by `by` with that note,
    /// in the interface's words.
    pub fn accept_proposal(
        &mut self,
        id: &str,
        resolve: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> EditResult {
        self.accept_chain(&[id.to_owned()], &[resolve.map(str::to_owned)], by, at)
    }

    /// Accepts the chain `ids` as [`Core::accept_chain_read`] does, none
    /// of the findings they answer left open and what was shown of them not
    /// asked.
    pub fn accept_chain(
        &mut self,
        ids: &[String],
        resolve: &[Option<String>],
        by: Option<&str>,
        at: f64,
    ) -> EditResult {
        self.accept_chain_leaving(ids, resolve, &[], by, at)
    }

    /// Accepts the chain `ids` (AU4): the first proposal, built on none, and
    /// each built on the one before, as the user confirmed them, as one
    /// change Undo takes back; each recorded accepted, and those of the
    /// findings each answers that are in `findings` resolved by `by` with
    /// its note in `resolve`, in the same order; any other stays open, as
    /// the user left it (#1929). Where one of `findings` is no longer as it
    /// was shown, nothing is accepted (`AF-REVIEW-076`): the agent that
    /// filed it may have changed it since it was read. The proposal open is
    /// closed first.
    pub fn accept_chain_read(
        &mut self,
        ids: &[String],
        resolve: &[Option<String>],
        findings: &[contract::FindingRead],
        by: Option<&str>,
        at: f64,
    ) -> EditResult {
        if let Some(open) = self.open.as_ref()
            && let Err(refusal) = crate::reviewing::all_as_shown(&open.review, findings)
        {
            return match refusal.arguments.into_iter().next() {
                Some(finding) => EditResult::RefusedFor {
                    code: refusal.code.to_owned(),
                    finding,
                },
                None => refused(refusal.code),
            };
        }
        let leave = self.left_open(ids, findings);
        self.accept_chain_leaving(ids, resolve, &leave, by, at)
    }

    /// The findings the proposals `ids` answer that are not in `findings`,
    /// those the user read and has resolved.
    fn left_open(&self, ids: &[String], findings: &[contract::FindingRead]) -> Vec<String> {
        let Some(open) = self.open.as_ref() else {
            return Vec::new();
        };
        ids.iter()
            .filter_map(|id| open.review.proposal(id))
            .flat_map(|proposal| &proposal.answers)
            .filter(|answered| !findings.iter().any(|read| read.id == **answered))
            .cloned()
            .collect()
    }

    /// [`Core::accept_chain_read`], once what was read of the findings is
    /// checked: those of `leave` stay open.
    fn accept_chain_leaving(
        &mut self,
        ids: &[String],
        resolve: &[Option<String>],
        leave: &[String],
        by: Option<&str>,
        at: f64,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        // Accept carries no revision: made again on the case first, if they
        // wait to be, and refused as stale if that holds one so (RS6).
        if let Some(first) = ids.first() {
            self.settle_proposal(first);
        }
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        let Some(open) = self.open.as_ref() else {
            return refused(NOTHING_OPEN);
        };
        // What the accept would refuse, refused before the proposal open is
        // closed, so a refusal leaves it shown.
        if let Err(refusal) = open.review.chain_acceptable(ids, open.case().document()) {
            return refused(refusal.code);
        }
        if let Some(code) = self.away_text_refused(ids) {
            return refused(code);
        }
        let shown = open
            .proposed
            .as_ref()
            .filter(|proposed| ids.contains(&proposed.id));
        if let Some(proposed) = shown {
            // Closing may drop it, when it changes nothing, or leave one
            // built on it stale, when it was edited (#974): seen on a copy.
            let (case, draft) = (proposed.case.document(), open.session.document());
            let mut closed = open.review.clone();
            let dropped = matches!(closed.close(case, draft, at), Ok(false));
            if dropped {
                return refused(af_review::PROPOSAL_EMPTY);
            }
            if let Err(refusal) = closed.chain_acceptable(ids, case) {
                return refused(refusal.code);
            }
            // Together they may change nothing, one taking back another.
            let last = ids.last().map(String::as_str).unwrap_or_default();
            match closed.leaves(last, case, &language) {
                Ok(left) if left.last().is_some_and(|(_, left)| left == case) => {
                    return refused(af_review::PROPOSAL_EMPTY);
                }
                Ok(_) => {}
                Err(refusal) => return refused(refusal.code),
            }
        }
        if shown.is_some() && self.closed(at) {
            self.show(None);
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .review
            .accept_chain(ids, &mut open.session, &language, resolve, leave, by, at)
        {
            Ok(record) => {
                // The findings they answer, resolved by a person (MF17).
                open.sessions.as_filed(&open.review);
                self.changed(&record, None)
            }
            Err(refusal) => refused(refusal.code),
        }
    }

    /// Rejects the proposal `id`, by `by`, with an optional note (PP6). The
    /// proposal open is refused (`AF-REVIEW-016`): the interface closes it
    /// first. Those built on it that wait are made again with it first
    /// (RS6, #1754): each goes on naming what it makes.
    pub fn reject_proposal(
        &mut self,
        id: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.settle_proposal(id);
        self.reviewed(|review, _| review.reject(id, by, note, at).map(|_| None))
    }

    /// Opens the decided proposal `id` again (#1655), with those accepted in
    /// the same step: one rejected, or one accepted whose accept was undone,
    /// which redo then no longer makes again. Each is judged on the case as
    /// it is. The proposal open is refused (`AF-REVIEW-016`), as is one
    /// whose change is in the case (`AF-REVIEW-075`).
    pub fn reopen_proposal(&mut self, id: &str) -> contract::ReviewResult {
        let language = self.fallback();
        let undone: Vec<u32> = self.open.as_ref().map_or_else(Vec::new, |open| {
            open.review
                .proposals()
                .iter()
                .filter_map(|proposal| match proposal.status {
                    af_review::ProposalStatus::Accepted { revision, .. } => revision,
                    _ => None,
                })
                .filter(|made| open.session.undone(*made))
                .collect()
        });
        let mut forget = None;
        let result = self.reviewed(|review, case| {
            let (_, accepted) =
                review.reopen_proposal(id, case, &language, &|made| undone.contains(&made))?;
            forget = accepted;
            Ok(None)
        });
        if let (Some(made), Some(open)) = (forget, self.open.as_mut()) {
            open.session.forget_redo(made);
        }
        result
    }

    /// Sets why the proposal `id` is proposed (AU8), or clears it when
    /// `why` is empty: a person's proposal, made in the interface, while
    /// it waits; an agent's why is its own (AF-REVIEW-043).
    pub fn set_proposal_why(&mut self, id: &str, why: Option<&str>) -> contract::ReviewResult {
        self.reviewed(|review, _| review.set_why(id, why).map(|_| None))
    }

    /// Makes the proposal `id` again on the case as it is (PP7).
    pub fn remake_proposal(&mut self, id: &str, at: f64) -> contract::ReviewResult {
        // Made again as the rebase makes it first, if it waits to be (RS6):
        // the problem list follows the review's revision even when Make
        // again then refuses.
        self.settle_proposal(id);
        let language = self.fallback();
        // W95 (#742): made again, it clears only an element still drawn
        // away; otherwise it stays stale, its linked file changed (SF6).
        // W62 (#1366): nor writes the own text of one drawn away. Asked of
        // the case, not of a proposal open in its place (#1366).
        if let Some(open) = self.open.as_ref() {
            let case = open.case().document();
            let on = match open.review.proposal(id).and_then(|p| p.after.as_deref()) {
                Some(after) => open
                    .review
                    .leaves(after, case, &language)
                    .ok()
                    .and_then(|mut left| left.pop())
                    .map(|(_, document)| document),
                None => None,
            };
            // As a step not made again is said (PP7): the proposal, the
            // step's place, and why.
            if let Some((index, code)) =
                self.away_text_refused_on(open, id, on.as_ref().unwrap_or(case))
            {
                return contract::ReviewResult::Refused {
                    code: af_review::PROPOSAL_NOT_MADE.to_owned(),
                    arguments: vec![id.to_owned(), (index + 1).to_string(), code.to_owned()],
                };
            }
        }
        self.reviewed(|review, case| {
            review
                .remake(id, case.document, &language, at)
                .map(|_| None)
        })
    }

    /// Removes the proposal `id`, open or rejected (PP6): the proposal open
    /// is closed first, and the case shown.
    pub fn remove_proposal(&mut self, id: &str, at: f64) -> EditResult {
        let open_here = self
            .open
            .as_ref()
            .and_then(|open| open.proposed.as_ref())
            .is_some_and(|proposed| proposed.id == id);
        let shown = (open_here && self.closed(at)).then(|| self.show(None));
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let (case, review) = open.case_and_review(false);
        let removed = review.remove_proposal(id, case);
        open.problems = None;
        match (removed, shown) {
            // Closed and dropped as changing nothing, or removed: shown.
            (_, Some(shown)) => shown,
            (Ok(_), None) => EditResult::Reviewed {
                review_revision: open.review.revision(),
            },
            (Err(refusal), None) => refused(refusal.code),
        }
    }

    /// The proposal open, and what it changes against the case (PP4):
    /// `None` when none is open.
    pub fn proposing(&self) -> Option<contract::Proposing> {
        let open = self.open.as_ref()?;
        let proposed = open.proposed.as_ref()?;
        let case = proposed.case.document();
        let shown = open.session.document();
        let proposal = open.review.proposal(&proposed.id);
        // Built on others (AU4): their changes are theirs, against the case,
        // and its own are against what they leave.
        let built_on = proposal
            .and_then(|proposal| proposal.after.as_deref())
            .and_then(|after| open.review.leaves(after, case, &self.fallback()).ok());
        let case_view = open.linked.view(case, &open.reads);
        // #945: what the agent's answer lists (#936), for the review in the
        // application: each relationship it gives other premises that keeps
        // its description, against what it starts from.
        let kept = |from: &sacm::model::Document| {
            let relationships: Vec<String> = af_review::kept_descriptions(from, shown)
                .into_iter()
                .map(|(relationship, _)| relationship)
                .collect();
            DescribedNames::default().of(shown, &open.view, &relationships)
        };
        let (added, changed, removed, after, described) = match built_on
            .as_ref()
            .and_then(|left| left.last().map(|(_, base)| (left, base)))
        {
            Some((left, base)) => {
                let base_view = open.linked.view(base, &open.reads);
                let (added, changed, removed) =
                    proposal_changes(base, shown, &open.view, &base_view);
                let (their_added, their_changed, their_removed) =
                    proposal_changes(case, base, &base_view, &case_view);
                // What it changes of theirs is its own change, drawn once.
                let theirs = |list: Vec<String>| {
                    list.into_iter()
                        .filter(|id| !added.contains(id) && !changed.contains(id))
                        .collect::<Vec<_>>()
                };
                let after = contract::ProposingAfter {
                    ids: left.iter().map(|(id, _)| id.clone()).collect(),
                    added: theirs(their_added),
                    changed: theirs(their_changed),
                    removed: their_removed,
                };
                (added, changed, removed, Some(after), kept(base))
            }
            None => {
                let (added, changed, removed) =
                    proposal_changes(case, shown, &open.view, &case_view);
                (added, changed, removed, None, kept(case))
            }
        };
        Some(contract::Proposing {
            revision: self.revision,
            id: proposed.id.clone(),
            answers: proposal.map_or_else(Vec::new, |proposal| proposal.answers.clone()),
            commands: count(proposal.map_or(0, |proposal| proposal.steps.len())),
            added,
            changed,
            removed,
            described,
            after,
        })
    }

    /// Closes the proposal open, if one is, at `at`: the case's session is
    /// put back. `false` when none is open.
    pub(crate) fn closed(&mut self, at: f64) -> bool {
        let Some(open) = self.open.as_mut() else {
            return false;
        };
        let Some(proposed) = open.proposed.take() else {
            return false;
        };
        let draft = std::mem::replace(&mut open.session, proposed.case);
        // Only "none open" is refused, and one is.
        let _ = open
            .review
            .close(open.session.document(), draft.document(), at);
        true
    }

    /// What is shown has changed, the case or a proposal of it: a new
    /// revision, which the session shown goes on from, and every view
    /// derived again (PP3).
    pub(crate) fn show(&mut self, proposal: Option<String>) -> EditResult {
        let shown = self.open.as_ref().map_or(0, |open| open.session.revision());
        self.revision = self.revision.max(shown) + 1;
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.session.advance(self.revision);
        }
        self.derive();
        EditResult::Shown {
            revision: self.revision,
            proposal,
        }
    }
}
