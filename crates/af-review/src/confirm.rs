//! What a person makes of an agent's word that a finding no longer applies
//! (#832, #1929): whether the word still stands for the element as it is
//! ([`Standing`]), confirming it, which resolves the finding, and taking the
//! decisions on findings back, the last first, each in one step.
//!
//! An agent only says the word ([`Review::no_longer_applies_by`]). Nothing
//! here is reached by an agent's tool.

use crate::challenge::Outcome;
use crate::{
    AcceptedWith, Assessment, Case, FINDING_CHANGED, FiledAgainst, Finding, Mark, NoLongerApplies,
    PROPOSING, Refusal, Review, Status, element_changes, text,
};

/// Confirmed as no longer applying, a finding no agent's word says so of, or
/// whose element changed since the word was given: it needs work, and is
/// resolved with how. The finding is the argument.
pub const NOT_TO_CONFIRM: &str = "AF-REVIEW-079";

/// Whether an agent's word that a finding no longer applies is of its
/// element as it is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The element is as it was when the word was given.
    Current,
    /// The element has changed since, by what makes a finding stale (FI4):
    /// its role, its identifier or its statement in some language; or it is
    /// not in the case.
    OutOfDate,
    /// The word was recorded by a build before #1929, which did not keep
    /// what the element was: it cannot be told, and is not guessed.
    Unknown,
}

/// Resolved by a person with nothing said of how (#1929); the finding is
/// the argument. A refutation without a reason is `AF-REVIEW-046`.
pub const RESOLVED_WITHOUT_NOTE: &str = "AF-REVIEW-080";

/// Two times the same, within what JSON may round one to.
const SAME_TIME: f64 = 0.5;

/// An agent's word that a finding no longer applies, as it was shown to who
/// decides on it.
#[derive(Clone, Copy, Debug)]
pub struct Said<'a> {
    pub at: f64,
    pub by: Option<&'a str>,
    pub client: Option<&'a str>,
    pub reason: &'a str,
    /// The element the word was said of, as [`FiledAgainst::digest`] tells
    /// it; `None` for a word that kept none.
    pub against: Option<&'a str>,
}

impl Said<'_> {
    /// Whether `word` is the one shown: by what it says, who said it and
    /// the element it was said of as well as when, as two may be given at
    /// one time.
    fn is(&self, word: &NoLongerApplies) -> bool {
        (self.at - word.at).abs() < SAME_TIME
            && self.by == word.by.as_deref()
            && self.client == word.client.as_deref()
            && self.reason == word.reason
            && self.against
                == word
                    .said_against
                    .as_ref()
                    .map(FiledAgainst::digest)
                    .as_deref()
    }
}

/// A decision a person made on a finding: what [`Review::take_back`] gives
/// back.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Decided {
    /// Made in one step with the one before it in the list
    /// ([`Review::confirm_together`]), and taken back with it.
    joined: bool,
    /// The case's last change Undo could take back when it was made, by its
    /// revision; 0 for none.
    step: u32,
    before: Finding,
    after: Finding,
    /// The accept that had resolved it before.
    accepted_with: Option<AcceptedWith>,
    /// What it took away with it, an open finding's pass being one that
    /// found something (PK7).
    marks: Vec<Mark>,
    assessments: Vec<Assessment>,
    challenged: Vec<Mark>,
}

/// The review as it is before a decision on a finding.
pub(crate) struct Deciding {
    before: Finding,
    accepted_with: Option<AcceptedWith>,
    marks: Vec<Mark>,
    assessments: Vec<Assessment>,
    challenged: Vec<Mark>,
}

/// Whether a finding a file says was confirmed as no longer applying is as
/// one is confirmed: `fixed` for a `challenge` and for no other, on a word
/// that gives its `reason`. A file that says otherwise claims a decision
/// nobody made. Asked of a report and of a recovery copy alike.
pub(crate) fn confirmation_holds(fixed: bool, challenge: bool, reason: Option<&str>) -> bool {
    fixed == challenge && text(reason).is_some()
}

/// Whether how many a file says were confirmed `together` is as this writes
/// it: two or more, of a finding `confirmed` alone, and no more than `filed`,
/// the last number a finding was given.
pub(crate) fn together_holds(together: Option<u32>, confirmed: bool, filed: u32) -> bool {
    together.is_none_or(|count| confirmed && count > 1 && count <= filed)
}

impl Review {
    /// Whether the word of `finding` stands for its element as it is; `None`
    /// for a finding with no word.
    pub fn standing(&self, case: Case<'_>, finding: &Finding) -> Option<Standing> {
        let said = finding.no_longer_applies.as_ref()?;
        let Some(node) = case.node(&finding.node) else {
            return Some(Standing::OutOfDate);
        };
        Some(match &said.said_against {
            None => Standing::Unknown,
            Some(then) if element_changes(case, node, then).is_empty() => Standing::Current,
            Some(_) => Standing::OutOfDate,
        })
    }

    /// A person confirms that finding `id` no longer applies, as the agent's
    /// word `said` says, by `by`: it is resolved as
    /// [`Outcome::NoLongerApplies`], or, for a challenge, as fixed (CR7),
    /// said to be so confirmed. The word stays, as what it was resolved on.
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-018` while a proposal is open, `AF-REVIEW-009` for no such
    /// finding, `AF-REVIEW-056` for one its reviewer withdrew,
    /// `AF-REVIEW-051` for a challenge whose counter goal is in the case,
    /// [`NOT_TO_CONFIRM`] for one with no live word, or one out of date, and
    /// [`FINDING_CHANGED`] where the word is another than the one read.
    pub fn confirm_no_longer(
        &mut self,
        case: Case<'_>,
        id: &str,
        said: Said<'_>,
        by: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        let (index, outcome) = self.to_confirm(case, id, said)?;
        Ok(self.decide_at(index, by, None, Some(outcome), at))
    }

    /// A person confirms that the findings `ids` no longer apply, each as
    /// the agent's word beside it says, all by `by` at `at`, in one step
    /// that [`Review::take_back`] takes back: each as
    /// [`Review::confirm_no_longer`] confirms one, and said to have been
    /// confirmed together. All or none: one that needs work, or whose word
    /// is another than the one read, is named and nothing is confirmed. Of
    /// none, it does nothing.
    ///
    /// # Errors
    ///
    /// As [`Review::confirm_no_longer`], and [`FINDING_CHANGED`] for one
    /// named twice.
    pub fn confirm_together(
        &mut self,
        case: Case<'_>,
        ids: &[(&str, Said<'_>)],
        by: Option<&str>,
        at: f64,
    ) -> Result<(), Refusal> {
        let mut each: Vec<(usize, Outcome)> = Vec::with_capacity(ids.len());
        for (id, said) in ids {
            let (index, outcome) = self.to_confirm(case, id, *said)?;
            if each.iter().any(|(was, _)| *was == index) {
                return Err(Refusal::new(FINDING_CHANGED, vec![(*id).to_owned()]));
            }
            each.push((index, outcome));
        }
        let count = u32::try_from(each.len()).ok().filter(|count| *count > 1);
        for (place, (index, outcome)) in each.into_iter().enumerate() {
            let deciding = self.deciding(index);
            self.resolve_at(index, by, None, Some(outcome), at);
            if let Status::Resolved { together, .. } = &mut self.findings[index].status {
                *together = count;
            }
            self.decided_on(index, deciding);
            if place > 0
                && let Some(decided) = self.decided.last_mut()
            {
                decided.joined = true;
            }
        }
        Ok(())
    }

    /// Whether [`Review::confirm_no_longer`] would confirm finding `id`.
    ///
    /// # Errors
    ///
    /// As [`Review::confirm_no_longer`].
    pub fn confirmable(&self, case: Case<'_>, id: &str, said: Said<'_>) -> Result<(), Refusal> {
        self.to_confirm(case, id, said).map(|_| ())
    }

    /// Where finding `id` is, and what it is resolved as, when a person may
    /// confirm that it no longer applies as `said` says; refused as
    /// [`Review::confirm_no_longer`] says.
    fn to_confirm(
        &self,
        case: Case<'_>,
        id: &str,
        said: Said<'_>,
    ) -> Result<(usize, Outcome), Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self.index(id)?;
        self.not_withdrawn(index)?;
        let finding = &self.findings[index];
        let challenge = finding.doubt.is_some();
        if challenge {
            self.recordable(case.view, id)?;
        }
        let word = finding
            .no_longer_applies_live(case.view)
            .filter(|_| self.standing(case, finding) != Some(Standing::OutOfDate))
            .ok_or_else(|| Refusal::new(NOT_TO_CONFIRM, vec![id.to_owned()]))?;
        if !said.is(word) {
            return Err(Refusal::new(FINDING_CHANGED, vec![id.to_owned()]));
        }
        let outcome = if challenge {
            Outcome::Fixed { confirmed: true }
        } else {
            Outcome::NoLongerApplies
        };
        Ok((index, outcome))
    }

    /// Refused with [`FINDING_CHANGED`] when the agent's word on finding
    /// `id` that it no longer applies is not `said`, the one shown to who
    /// decides on it, `None` for none.
    ///
    /// # Errors
    ///
    /// As said, and `AF-REVIEW-009` for no such finding.
    pub fn as_said(&self, id: &str, said: Option<Said<'_>>) -> Result<(), Refusal> {
        let word = self.findings[self.index(id)?].no_longer_applies.as_ref();
        let same = match (said, word) {
            (None, None) => true,
            (Some(said), Some(word)) => said.is(word),
            _ => false,
        };
        if same {
            Ok(())
        } else {
            Err(Refusal::new(FINDING_CHANGED, vec![id.to_owned()]))
        }
    }

    /// Refused when a person ends finding `id` with nothing said of how
    /// (#1929). Asked of what a person resolves themselves: an accepted
    /// proposal, a challenge recorded in the case and an agent's word
    /// confirmed say it. One not there or withdrawn is refused as such.
    ///
    /// # Errors
    ///
    /// [`RESOLVED_WITHOUT_NOTE`] for a blank note.
    pub fn says_how(&self, id: &str, note: Option<&str>) -> Result<(), Refusal> {
        let asked = self
            .finding(id)
            .is_some_and(|finding| !matches!(finding.status, Status::Withdrawn { .. }));
        if asked && text(note).is_none() {
            return Err(Refusal::new(RESOLVED_WITHOUT_NOTE, vec![id.to_owned()]));
        }
        Ok(())
    }

    /// The first finding, by its id, that says it was confirmed as no longer
    /// applying in a way no build of this wrote ([`confirmation_holds`],
    /// [`together_holds`]).
    pub fn confirmed_wrongly(&self) -> Option<&str> {
        // How a recovery copy is numbered refuses none: by its ids too.
        let ids = self.findings.iter().map(|finding| finding.id.as_str());
        let filed = self.last.max(crate::highest('F', ids));
        self.findings
            .iter()
            .find(|finding| {
                let Status::Resolved {
                    outcome, together, ..
                } = &finding.status
                else {
                    return false;
                };
                if !together_holds(*together, finding.confirmed(), filed) {
                    return true;
                }
                let Some(outcome) = outcome else {
                    return false;
                };
                let word = finding.no_longer_applies.as_ref();
                finding.confirmed()
                    && !confirmation_holds(
                        *outcome != Outcome::NoLongerApplies,
                        finding.doubt.is_some(),
                        word.map(|word| word.reason.as_str()),
                    )
            })
            .map(|finding| finding.id.as_str())
    }

    /// Told before a decision on a finding: `step` is the last change of the
    /// case Undo can take back, by its revision, `None` for none.
    pub fn at_step(&mut self, step: Option<u32>) {
        self.step = step.unwrap_or(0);
    }

    /// The finding whose last decision Undo takes back next (#1929), where
    /// `step` is the last change of the case it can take back: the last one
    /// resolved, confirmed, opened again or said to still apply in this
    /// opening, unless the case has been changed since, which Undo takes
    /// back first. Of those confirmed together, which are taken back in one
    /// step, the first. None while a proposal is open, whose own changes Undo is
    /// of.
    pub fn takes_back(&self, step: Option<u32>) -> Option<&str> {
        if self.open_proposal().is_some() {
            return None;
        }
        let decided = &self.decided[self.last_decided()?];
        step.is_none_or(|step| step <= decided.step)
            .then_some(decided.after.id.as_str())
    }

    /// Where the decision [`Review::takes_back`] names is among those kept:
    /// two on one finding are at two places (#2023).
    pub fn takes_back_at(&self, step: Option<u32>) -> Option<usize> {
        self.takes_back(step).and_then(|_| self.last_decided())
    }

    /// How many findings [`Review::take_back`] takes back next: more than
    /// one only for those confirmed together (#1929).
    pub fn takes_back_count(&self) -> usize {
        self.last_decided()
            .map_or(0, |from| self.decided.len() - from)
    }

    /// Where the last step's decisions begin in the list: more than one only
    /// for those confirmed together.
    fn last_decided(&self) -> Option<usize> {
        self.decided.iter().rposition(|decided| !decided.joined)
    }

    /// Takes back the last decision on a finding, `id`: it is as it was
    /// before, an agent's word on it too, which reopening it takes away
    /// (#832). What the decision took away comes back; and where the finding
    /// is open again, what was marked or assessed since that an open finding
    /// contradicts goes, as when it is opened again (PK7). Where it was
    /// confirmed together with others, they are all taken back with it.
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-018` while a proposal is open, and [`FINDING_CHANGED`]
    /// where the last decision was on another, or the finding has changed
    /// since or is gone, or one confirmed with it, which is then named: that
    /// step is then forgotten, so that what was done before it can be taken
    /// back.
    pub fn take_back(
        &mut self,
        case: Case<'_>,
        id: &str,
        step: Option<u32>,
    ) -> Result<&Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        let changed = || Refusal::new(FINDING_CHANGED, vec![id.to_owned()]);
        if self.takes_back(step) != Some(id) {
            return Err(changed());
        }
        let from = self.last_decided().ok_or_else(changed)?;
        let step = self.decided.split_off(from);
        for decided in &step {
            if self.finding(&decided.after.id) != Some(&decided.after) {
                return Err(Refusal::new(
                    FINDING_CHANGED,
                    vec![decided.after.id.clone()],
                ));
            }
        }
        for decided in step.into_iter().rev() {
            self.as_it_was(case, decided)?;
        }
        self.revision += 1;
        Ok(&self.findings[self.index(id)?])
    }

    /// Puts the finding `decided` was on back as it was before it.
    fn as_it_was(&mut self, case: Case<'_>, decided: Decided) -> Result<(), Refusal> {
        let id = decided.before.id.clone();
        let index = self.index(&id)?;
        if let Some(accepted) = decided.accepted_with {
            self.resolved_with.insert(id, accepted);
        }
        let node = decided.before.node.clone();
        self.findings[index] = decided.before;
        for mark in decided.marks {
            if !(self.marks.iter()).any(|now| now.node == mark.node && now.pass == mark.pass) {
                self.marks.push(mark);
            }
        }
        for one in decided.assessments {
            if !(self.assessments.iter())
                .any(|now| now.node == one.node && now.guideline == one.guideline)
            {
                self.assessments.push(one);
            }
        }
        for mark in decided.challenged {
            if !self.challenged.iter().any(|now| now.node == mark.node) {
                self.challenged.push(mark);
            }
        }
        // Each open finding of the node: what came back may be of a pass
        // another was filed in since.
        for open in 0..self.findings.len() {
            if self.findings[open].node == node {
                self.unmark(case, open);
            }
        }
        Ok(())
    }

    /// Resolves the finding at `index` as [`Review::resolve_at`] does, by a
    /// person's own decision, which [`Review::take_back`] takes back.
    pub(crate) fn decide_at(
        &mut self,
        index: usize,
        by: Option<&str>,
        note: Option<&str>,
        outcome: Option<Outcome>,
        at: f64,
    ) -> &Finding {
        let deciding = self.deciding(index);
        self.resolve_at(index, by, note, outcome, at);
        self.decided_on(index, deciding);
        &self.findings[index]
    }

    /// The review as it is before a decision on the finding at `index`.
    pub(crate) fn deciding(&self, index: usize) -> Deciding {
        let before = self.findings[index].clone();
        Deciding {
            accepted_with: self.resolved_with.get(&before.id).cloned(),
            before,
            marks: self.marks.clone(),
            assessments: self.assessments.clone(),
            challenged: self.challenged.clone(),
        }
    }

    /// Keeps the decision just made on the finding at `index`, if it changed
    /// anything.
    pub(crate) fn decided_on(&mut self, index: usize, was: Deciding) {
        let after = self.findings[index].clone();
        if after == was.before {
            return;
        }
        fn gone<T: PartialEq>(was: Vec<T>, now: &[T]) -> Vec<T> {
            if was.len() == now.len() {
                return Vec::new();
            }
            was.into_iter().filter(|each| !now.contains(each)).collect()
        }
        self.decided.push(Decided {
            joined: false,
            step: self.step,
            before: was.before,
            after,
            accepted_with: was.accepted_with,
            marks: gone(was.marks, &self.marks),
            assessments: gone(was.assessments, &self.assessments),
            challenged: gone(was.challenged, &self.challenged),
        });
    }
}

impl Finding {
    /// Whether a person resolved it by confirming an agent's word that it no
    /// longer applies (#1929), a challenge too, which ends as fixed.
    pub fn confirmed(&self) -> bool {
        matches!(
            self.status,
            Status::Resolved {
                outcome: Some(Outcome::NoLongerApplies | Outcome::Fixed { confirmed: true }),
                ..
            }
        )
    }
}

impl FiledAgainst {
    /// The element `id` of `case` as it is, for a word given of it now.
    pub(crate) fn now(case: Case<'_>, id: &str) -> Option<Self> {
        case.node(id).and_then(|node| Self::read(case, node))
    }

    /// What tells this element as it was from another: SHA-256 of its role,
    /// its identifier and its statement in each language.
    pub fn digest(&self) -> String {
        let mut parts = vec![self.role.as_str(), self.identifier.as_str()];
        for text in &self.statement {
            // A text with no language is another than one of an empty one.
            parts.extend([
                text.lang.as_ref().map_or("0", |_| "1"),
                text.lang.as_deref().unwrap_or_default(),
                text.text.as_str(),
            ]);
        }
        crate::report::digest_of(&parts)
    }
}
