//! What a person makes of an agent's word that a finding no longer applies
//! (#832, #1929): whether the word still stands for the element as it is
//! ([`Standing`]), confirming it, which resolves the finding, and taking the
//! last decision on a finding back in one step.
//!
//! An agent only says the word ([`Review::no_longer_applies_by`]). Nothing
//! here is reached by an agent's tool.

use crate::challenge::Outcome;
use crate::{
    Case, FINDING_CHANGED, FiledAgainst, Finding, PROPOSING, Refusal, Review, element_changes,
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

/// The last decision a person made on a finding: what [`Review::take_back`]
/// gives back.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Decided {
    before: Finding,
    after: Finding,
    /// The proposal whose accept had resolved it before.
    accepted_with: Option<String>,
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
    /// word given at `said` says, by `by`: it is resolved as
    /// [`Outcome::NoLongerApplies`], or, for a challenge, as fixed (CR7).
    /// The word stays, as what it was resolved on.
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
        said: f64,
        by: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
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
        if word.at.to_bits() != said.to_bits() {
            return Err(Refusal::new(FINDING_CHANGED, vec![id.to_owned()]));
        }
        let outcome = if challenge {
            Outcome::Fixed
        } else {
            Outcome::NoLongerApplies
        };
        Ok(self.resolve_at(index, by, None, Some(outcome), at))
    }

    /// The finding whose last decision [`Review::take_back`] would take
    /// back: the last one resolved, confirmed or said to still apply in this
    /// opening, while it is as that left it.
    pub fn takes_back(&self) -> Option<&str> {
        let decided = self.decided.as_ref()?;
        (self.finding(&decided.after.id) == Some(&decided.after)).then_some(&decided.after.id)
    }

    /// Takes back the last decision on a finding, `id`: it is as it was
    /// before, an agent's word on it too, which reopening it takes away
    /// (#832).
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-018` while a proposal is open, `AF-REVIEW-009` for no such
    /// finding, and [`FINDING_CHANGED`] where the last decision was on
    /// another, or it has changed since.
    pub fn take_back(&mut self, id: &str) -> Result<&Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self.index(id)?;
        let changed = || Refusal::new(FINDING_CHANGED, vec![id.to_owned()]);
        if self.takes_back() != Some(id) {
            return Err(changed());
        }
        let decided = self.decided.take().ok_or_else(changed)?;
        if let Some(proposal) = decided.accepted_with {
            self.resolved_with.insert(id.to_owned(), proposal);
        }
        self.findings[index] = decided.before;
        self.revision += 1;
        Ok(&self.findings[index])
    }

    /// Keeps the decision just made on the finding at `index`, which was
    /// `before`.
    pub(crate) fn decided_on(
        &mut self,
        index: usize,
        before: Finding,
        accepted_with: Option<String>,
    ) {
        let after = self.findings[index].clone();
        self.decided = Some(Decided {
            before,
            after,
            accepted_with,
        });
    }
}

impl FiledAgainst {
    /// The element `id` of `case` as it is, for a word given of it now.
    pub(crate) fn now(case: Case<'_>, id: &str) -> Option<Self> {
        case.node(id).and_then(|node| Self::read(case, node))
    }
}
