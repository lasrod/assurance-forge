//! What a person decided of a report a change to the product affects (WC8 and
//! WC9 of `docs/roadmap/change-impact.md`, #1489): that it is still valid,
//! with why, or that new evidence is needed. Kept in the review, never in
//! the case.
//!
//! A decision is about what had changed when it was made: another version of
//! any of it is another question, which that decision does not answer.

use crate::proposal::PROPOSING;
use crate::{Refusal, Review, text};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// The change held affects no such report, so there is nothing to decide.
/// The report is the argument.
pub const NOTHING_TO_DECIDE: &str = "AF-REVIEW-061";
/// A report held still valid with no reason, or a blank one: the reason is
/// what a later assessor asks for. The report is the argument.
pub const VALID_WITHOUT_REASON: &str = "AF-REVIEW-062";
/// No such decision to take back. The report is the argument.
pub const DECISION_UNKNOWN: &str = "AF-REVIEW-063";

/// What is asked of the report is not what was shown when it was decided on:
/// the case or the change file moved meanwhile. The report is the argument.
pub const DECIDED_ON_OTHER: &str = "AF-REVIEW-064";

/// What was decided of a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    StillValid,
    NeedsNewEvidence,
}

/// Something a report covers that had changed when it was decided on.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangedInput {
    /// The key the change file names it by.
    pub key: String,
    /// Its name in the case then, for who reads the review without it.
    pub name: Option<String>,
    /// The versions the report examined.
    pub examined: Vec<String>,
    /// The version it was changed to.
    pub now: String,
}

/// A person's decision on one report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Decision {
    /// The SACM id of the report's `Artifact`.
    pub report: String,
    /// The report's name then.
    pub name: Option<String>,
    /// The report's own version then.
    pub version: Option<String>,
    pub verdict: Verdict,
    /// Why; always there for one still valid.
    pub reason: Option<String>,
    pub by: Option<String>,
    pub at: f64,
    /// The name of the change it was decided for.
    pub change: String,
    /// What had changed, at least one.
    pub about: Vec<ChangedInput>,
}

/// What a decision answers, as one text: the report, at its version, and
/// what had changed, from which versions to which. Neither their order nor
/// their names count. Another text is another question (WC9); a new issue
/// of the report is one, as what was read then may not be in it.
pub fn question(report: &str, version: Option<&str>, about: &[ChangedInput]) -> String {
    let mut all: Vec<(&str, Vec<&str>, &str)> = about
        .iter()
        .map(|input| {
            let mut examined: Vec<&str> = input.examined.iter().map(String::as_str).collect();
            examined.sort_unstable();
            (input.key.as_str(), examined, input.now.as_str())
        })
        .collect();
    all.sort_unstable();
    serde_json::to_string(&(report, version, all)).unwrap_or_default()
}

impl Decision {
    fn question(&self) -> String {
        question(&self.report, self.version.as_deref(), &self.about)
    }
}

impl Review {
    /// The decisions, in the order they were first made.
    pub fn decisions(&self) -> &[Decision] {
        &self.decisions
    }

    /// The decision that answers `question` ([`question`]), if one was made:
    /// one for other versions does not (WC9).
    pub fn decision(&self, question: &str) -> Option<&Decision> {
        self.decisions
            .iter()
            .find(|each| each.question() == question)
    }

    /// Keeps `decision`, in place of one on the same report for the same
    /// change. One for other versions stays, as what was decided then.
    ///
    /// # Errors
    ///
    /// [`NOTHING_TO_DECIDE`] with nothing changed, [`VALID_WITHOUT_REASON`],
    /// and `AF-REVIEW-018` while a proposal is open.
    pub fn decide(&mut self, mut decision: Decision) -> Result<(), Refusal> {
        self.not_proposing(PROPOSING)?;
        if decision.about.is_empty() {
            return Err(Refusal::new(NOTHING_TO_DECIDE, vec![decision.report]));
        }
        decision.reason = text(decision.reason.as_deref());
        decision.by = text(decision.by.as_deref());
        if decision.verdict == Verdict::StillValid && decision.reason.is_none() {
            return Err(Refusal::new(VALID_WITHOUT_REASON, vec![decision.report]));
        }
        let question = decision.question();
        match self
            .decisions
            .iter()
            .position(|each| each.question() == question)
        {
            Some(index) => self.decisions[index] = decision,
            None => self.decisions.push(decision),
        }
        self.revision += 1;
        Ok(())
    }

    /// Takes back the decision on `report` that answers `question`: it is
    /// to be decided again.
    ///
    /// # Errors
    ///
    /// [`DECISION_UNKNOWN`], and `AF-REVIEW-018` while a proposal is open.
    pub fn undecide(&mut self, report: &str, question: &str) -> Result<Decision, Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self
            .decisions
            .iter()
            .position(|each| each.question() == question)
            .ok_or_else(|| Refusal::new(DECISION_UNKNOWN, vec![report.to_owned()]))?;
        self.revision += 1;
        Ok(self.decisions.remove(index))
    }

    /// The first decision no build writes, by its report: one still valid
    /// with no reason, about nothing, or made twice for the same change.
    pub fn decision_not_written(&self) -> Option<&str> {
        // Each question met once, in one pass: a file may hold very many.
        let mut answered = HashSet::new();
        self.decisions
            .iter()
            .find(|each| {
                let blank = each
                    .reason
                    .as_deref()
                    .is_some_and(|text| text.trim().is_empty());
                each.about.is_empty()
                    || blank
                    || (each.verdict == Verdict::StillValid && each.reason.is_none())
                    || !answered.insert(each.question())
            })
            .map(|each| each.report.as_str())
    }
}
