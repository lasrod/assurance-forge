//! What a person decided of a report a change to the product affects (WC8 and
//! WC9 of `docs/roadmap/change-impact.md`, #1489): that it is still valid,
//! with why, or that it, or a claim it supports, needs an update. Kept in
//! the review, never in the case.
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

/// An agent's suggestion on a report a person has decided on already: the
/// decision stands. The report is the argument.
pub const DECIDED_ALREADY: &str = "AF-REVIEW-065";
/// A suggestion with no reason, or a blank one: the person judges it by its
/// reason. The report is the argument.
pub const SUGGESTED_WITHOUT_REASON: &str = "AF-REVIEW-066";
/// No such suggestion to dismiss. The report is the argument.
pub const SUGGESTION_UNKNOWN: &str = "AF-REVIEW-067";

/// What was decided of a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    StillValid,
    NeedsUpdate,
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
    /// The agent whose suggestion it is, verdict and reason as suggested;
    /// absent for a person's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_by: Option<String>,
}

/// What an agent suggests be decided on a report, and why (WC11). It
/// decides nothing: a person takes it as theirs, or not.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Suggestion {
    /// The SACM id of the report's `Artifact`.
    pub report: String,
    /// The report's name then.
    pub name: Option<String>,
    /// The report's own version then.
    pub version: Option<String>,
    pub verdict: Verdict,
    pub reason: String,
    /// The agent's client.
    pub client: String,
    pub at: f64,
    /// The name of the change it was suggested for.
    pub change: String,
    /// What had changed, at least one.
    pub about: Vec<ChangedInput>,
}

impl Suggestion {
    /// What it answers ([`question`]).
    pub fn question(&self) -> String {
        question(&self.report, self.version.as_deref(), &self.about)
    }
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
        // An agent's only as it stands: another verdict or reason is the
        // person's own.
        decision.suggested_by = self
            .suggestion(&question)
            .filter(|each| {
                each.verdict == decision.verdict
                    && Some(each.reason.as_str()) == decision.reason.as_deref()
            })
            .map(|each| each.client.clone());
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

    /// What agents suggested, in the order first suggested.
    pub fn suggestions(&self) -> &[Suggestion] {
        &self.suggestions
    }

    /// The suggestion that answers `question` ([`question`]), if there is
    /// one, decided on since or not.
    pub fn suggestion(&self, question: &str) -> Option<&Suggestion> {
        self.suggestions
            .iter()
            .find(|each| each.question() == question)
    }

    /// Keeps an agent's `suggestion`, in place of one for the same question.
    ///
    /// # Errors
    ///
    /// [`NOTHING_TO_DECIDE`] with nothing changed,
    /// [`SUGGESTED_WITHOUT_REASON`], and [`DECIDED_ALREADY`].
    pub fn suggest(&mut self, mut suggestion: Suggestion) -> Result<(), Refusal> {
        let refused = |code| Err(Refusal::new(code, vec![suggestion.report.clone()]));
        if suggestion.about.is_empty() {
            return refused(NOTHING_TO_DECIDE);
        }
        let Some(reason) = text(Some(&suggestion.reason)) else {
            return refused(SUGGESTED_WITHOUT_REASON);
        };
        let question = suggestion.question();
        if self.decision(&question).is_some() {
            return refused(DECIDED_ALREADY);
        }
        // As a person's is, so that accepted it is the same.
        suggestion.reason = reason.trim().to_owned();
        match self
            .suggestions
            .iter()
            .position(|each| each.question() == question)
        {
            Some(index) => self.suggestions[index] = suggestion,
            None => self.suggestions.push(suggestion),
        }
        self.revision += 1;
        Ok(())
    }

    /// What agents suggested that is not decided on.
    pub fn waiting_suggestions(&self) -> impl Iterator<Item = &Suggestion> {
        let decided: HashSet<String> = self.decisions.iter().map(Decision::question).collect();
        self.suggestions
            .iter()
            .filter(move |each| !decided.contains(&each.question()))
    }

    /// Where the suggestion that answers `question` is, when it is still the
    /// one made at `made`: a later one in its place is not what was read.
    fn as_read(&self, report: &str, question: &str, made: f64) -> Result<usize, Refusal> {
        self.suggestions
            .iter()
            .position(|each| each.question() == question && each.at.to_bits() == made.to_bits())
            .ok_or_else(|| Refusal::new(SUGGESTION_UNKNOWN, vec![report.to_owned()]))
    }

    /// Decides on `report` as the suggestion made at `made` says, by `by`
    /// at `at`: what is recorded is what was suggested, and its agent.
    ///
    /// # Errors
    ///
    /// [`SUGGESTION_UNKNOWN`] when that one is not held any more, and as
    /// [`Review::decide`].
    pub fn accept_suggestion(
        &mut self,
        report: &str,
        question: &str,
        made: f64,
        by: Option<&str>,
        at: f64,
    ) -> Result<(), Refusal> {
        let suggestion = self.suggestions[self.as_read(report, question, made)?].clone();
        self.decide(Decision {
            report: suggestion.report,
            name: suggestion.name,
            version: suggestion.version,
            verdict: suggestion.verdict,
            reason: Some(suggestion.reason),
            by: by.map(str::to_owned),
            at,
            change: suggestion.change,
            about: suggestion.about,
            suggested_by: None,
        })
    }

    /// Takes away the suggestion on `report` that answers `question`, made
    /// at `made`.
    ///
    /// # Errors
    ///
    /// [`SUGGESTION_UNKNOWN`] when that one is not held any more, and
    /// `AF-REVIEW-018` while a proposal is open.
    pub fn dismiss(&mut self, report: &str, question: &str, made: f64) -> Result<(), Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self.as_read(report, question, made)?;
        self.suggestions.remove(index);
        self.revision += 1;
        Ok(())
    }

    /// The first suggestion no build writes, by its report: one with no
    /// reason, about nothing, or made twice for the same change.
    pub fn suggestion_not_written(&self) -> Option<&str> {
        let mut answered = HashSet::new();
        self.suggestions
            .iter()
            .find(|each| {
                each.about.is_empty()
                    || each.reason.trim().is_empty()
                    || !answered.insert(each.question())
            })
            .map(|each| each.report.as_str())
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
