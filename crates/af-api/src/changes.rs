//! A change file held beside the open case, and what it affects there
//! (#1489, step 2 of `docs/roadmap/change-impact.md`). It is of the session:
//! never written to the case, and gone with it.

use crate::Core;
use crate::agent::Context;
use crate::contract::{
    ChangeDecision, ChangeImpact, ChangeInput, ChangeLine, ChangeReport, ChangeState,
    ChangeSuggestion, ChangeVerdict, ChangesOpened, Compared, DecidedInput, KeptDecision,
    KeptSuggestion, ReviewResult,
};
use crate::refusals::NOTHING_OPEN;
use af_agent::{Of, Refusal, change as agent, codes};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

/// The largest change file read, in bytes: a shell reads one at most to this
/// and one byte more (SD14).
#[must_use]
pub fn changes_bytes_max() -> u64 {
    af_changes::file::LARGEST as u64
}

/// The answer to a change file a shell found larger than
/// [`changes_bytes_max`]: the one held stays.
#[must_use]
pub fn changes_too_large() -> ChangesOpened {
    refused(&af_changes::Refusal::TooLarge)
}

/// Refused when what is asked of `report` now is not `shown`.
fn as_shown(report: &af_changes::ReportImpact, shown: &str) -> Result<(), af_review::Refusal> {
    if question(report) == shown {
        return Ok(());
    }
    Err(af_review::Refusal {
        code: af_review::DECIDED_ON_OTHER,
        arguments: vec![report.artifact.clone()],
    })
}

fn nothing_to_decide(artifact: &str) -> af_review::Refusal {
    af_review::Refusal {
        code: af_review::NOTHING_TO_DECIDE,
        arguments: vec![artifact.to_owned()],
    }
}

fn refused(refusal: &af_changes::Refusal) -> ChangesOpened {
    ChangesOpened::Refused {
        code: refusal.code().to_owned(),
        arguments: refusal.arguments(),
    }
}

impl Core {
    /// Holds the change file `bytes` beside the open case, in place of any
    /// held before; one refused leaves that one. The case is not changed,
    /// so one opened read-only takes it too.
    pub fn open_changes(&mut self, bytes: &[u8]) -> ChangesOpened {
        let Some(open) = self.open.as_mut() else {
            return ChangesOpened::Refused {
                code: NOTHING_OPEN.to_owned(),
                arguments: Vec::new(),
            };
        };
        match af_changes::read(bytes) {
            Ok(file) => {
                open.changes = Some(file);
                ChangesOpened::Opened
            }
            Err(refusal) => refused(&refusal),
        }
    }

    /// Lets the change file go; whether there was one.
    pub fn close_changes(&mut self) -> bool {
        self.open
            .as_mut()
            .is_some_and(|open| open.changes.take().is_some())
    }

    /// The report `artifact` as the change file held affects it, with the
    /// change's name, when it is to be looked at again.
    fn to_decide(&self, artifact: &str) -> Option<(String, af_changes::ReportImpact)> {
        let open = self.open.as_ref()?;
        let file = open.changes.as_ref()?;
        af_changes::impact(open.session.document(), &open.view, file)
            .reports
            .into_iter()
            .find(|report| {
                report.artifact == artifact && report.state == af_changes::State::LookAgain
            })
            .map(|report| (file.name.clone(), report))
    }

    /// Decides on the report `artifact` for the change held (WC8), by `by`
    /// at `at`, in place of what was decided of it for the same change. Kept
    /// in the review: the case is not changed. Refused with AF-REVIEW-061
    /// for a report the change does not affect, and AF-REVIEW-062 for one
    /// held still valid without a reason. `question` is the report's
    /// [`ChangeReport::question`] as shown: when the case or the change file
    /// asks another by now, nothing is decided (AF-REVIEW-064).
    pub fn decide_change(
        &mut self,
        artifact: &str,
        question: &str,
        verdict: ChangeVerdict,
        reason: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> ReviewResult {
        let found = self.to_decide(artifact);
        self.reviewed(|review, _| {
            let (change, report) = found.ok_or_else(|| nothing_to_decide(artifact))?;
            as_shown(&report, question)?;
            review
                .decide(af_review::Decision {
                    about: changed(&report),
                    report: report.artifact,
                    name: report.name,
                    version: report.version,
                    verdict: match verdict {
                        ChangeVerdict::StillValid => af_review::Verdict::StillValid,
                        ChangeVerdict::NeedsUpdate => af_review::Verdict::NeedsUpdate,
                    },
                    reason: reason.map(str::to_owned),
                    // The review says so, from what was suggested.
                    suggested_by: None,
                    by: by.map(str::to_owned),
                    at,
                    change,
                })
                .map(|()| None)
        })
    }

    /// Takes back what was decided of the report `artifact` for the change
    /// held, as [`Core::decide_change`] is told it: it is to be decided again.
    pub fn undecide_change(&mut self, artifact: &str, question: &str) -> ReviewResult {
        let found = self.to_decide(artifact);
        self.reviewed(|review, _| {
            let (_, report) = found.ok_or_else(|| nothing_to_decide(artifact))?;
            as_shown(&report, question)?;
            review.undecide(artifact, question).map(|_| None)
        })
    }

    /// Decides on the report `artifact` as an agent suggested, by `by` at
    /// `at`. `made` is the [`ChangeSuggestion::at`] shown: with another in
    /// its place by now nothing is decided (AF-REVIEW-067). `question` is as
    /// [`Core::decide_change`] is told it.
    pub fn accept_suggestion(
        &mut self,
        artifact: &str,
        question: &str,
        made: f64,
        by: Option<&str>,
        at: f64,
    ) -> ReviewResult {
        let found = self.to_decide(artifact);
        self.reviewed(|review, _| {
            let (_, report) = found.ok_or_else(|| nothing_to_decide(artifact))?;
            as_shown(&report, question)?;
            review
                .accept_suggestion(artifact, question, made, by, at)
                .map(|()| None)
        })
    }

    /// Takes away what an agent suggested of the report `artifact`, as
    /// [`Core::accept_suggestion`] is told it.
    pub fn dismiss_suggestion(
        &mut self,
        artifact: &str,
        question: &str,
        made: f64,
    ) -> ReviewResult {
        self.reviewed(|review, _| review.dismiss(artifact, question, made).map(|()| None))
    }

    /// `change_impact` (WC11): the reports the change file held is compared
    /// with, a page of them, of the case as it is without a proposal shown.
    pub(crate) fn agent_impact(
        &self,
        of: Of,
        asked: &agent::ChangeImpactRequest,
    ) -> Result<agent::ChangeImpact, Refusal> {
        let (Some(open), Some(impact)) = (self.open.as_ref(), self.change_impact()) else {
            return Err(refused_with(codes::NO_CHANGE_FILE, Vec::new()));
        };
        let identifiers: HashMap<&str, &str> = open
            .view
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node.identifier.as_str()))
            .collect();
        let named = |id: &String| agent::NodeNamed {
            id: id.clone(),
            identifier: identifiers
                .get(id.as_str())
                .map_or_else(String::new, |found| (*found).to_owned()),
        };
        let rows: Vec<agent::AffectedReport> = impact
            .reports
            .into_iter()
            .map(|each| affected(each, &named))
            .collect();
        // A page is of one change file too: another in its place, or the
        // same one corrected, is another list.
        let mut file = DefaultHasher::new();
        format!("{:?}", open.changes).hash(&mut file);
        let state = format!("{}/{:x}", of.state, file.finish());
        let (reports, next) = crate::agent::page(
            "change_impact",
            &rows,
            asked.limit,
            asked.cursor.as_deref(),
            &state,
        )?;
        Ok(agent::ChangeImpact {
            of,
            change: impact.name,
            made_at: impact.made_at,
            reports,
            no_report: impact.no_report,
            elsewhere: impact.elsewhere,
            unused: impact.unused,
            next,
        })
    }

    /// `suggest_decision` (WC11): kept in the review for a person to accept
    /// or not. Nothing is decided by it.
    pub(crate) fn agent_suggest(
        &mut self,
        of: Of,
        asked: agent::SuggestDecision,
        context: &Context<'_>,
    ) -> Result<agent::SuggestionFiled, Refusal> {
        if self.open.as_ref().is_none_or(|open| open.changes.is_none()) {
            return Err(refused_with(codes::NO_CHANGE_FILE, Vec::new()));
        }
        let found = self.to_decide(&asked.report);
        // Stopped as filing is (RP6, RP8), by the evidence that cites it.
        let cited_by = found
            .as_ref()
            .map_or(&[][..], |(_, report)| &report.evidence);
        self.not_stopped(context, cited_by)?;
        let name = found
            .as_ref()
            .and_then(|(_, report)| report.name.clone())
            .unwrap_or_else(|| asked.report.clone());
        let result = self.reviewed(|review, _| {
            let (change, report) = found.ok_or_else(|| nothing_to_decide(&asked.report))?;
            as_shown(&report, &asked.question)?;
            review
                .suggest(af_review::Suggestion {
                    about: changed(&report),
                    report: report.artifact,
                    name: report.name,
                    version: report.version,
                    verdict: match asked.verdict {
                        agent::Verdict::StillValid => af_review::Verdict::StillValid,
                        agent::Verdict::NeedsUpdate => af_review::Verdict::NeedsUpdate,
                    },
                    reason: asked.reason,
                    client: context
                        .client
                        .unwrap_or(af_review::UNNAMED_CLIENT)
                        .to_owned(),
                    at: context.at,
                    change,
                })
                .map(|()| None)
        });
        match result {
            ReviewResult::Done { .. } => Ok(agent::SuggestionFiled {
                of,
                report: asked.report,
                name,
            }),
            ReviewResult::Refused { code, arguments } => Err(Refusal { code, arguments }),
        }
    }

    /// What the change file held affects in the open case as it is now, or
    /// `None` with no case or no file. Of what is drawn, so of a proposal
    /// while one is shown, as the overview is.
    pub fn change_impact(&self) -> Option<ChangeImpact> {
        let open = self.open.as_ref()?;
        let file = open.changes.as_ref()?;
        let impact = af_changes::impact(open.session.document(), &open.view, file);
        Some(ChangeImpact {
            revision: self.revision,
            name: file.name.clone(),
            made_at: file.made_at.clone(),
            reports: impact
                .reports
                .into_iter()
                .map(|each| {
                    let question = question(&each);
                    let decision = open.review.decision(&question).map(decided);
                    let suggestion = open
                        .review
                        .suggestion(&question)
                        .filter(|_| decision.is_none())
                        .map(suggested);
                    report(each, question, decision, suggestion)
                })
                .collect(),
            no_report: impact.no_report,
            elsewhere: impact.elsewhere,
            unknown_repeats: impact.unknown_repeats,
            above_unknown: impact.above_unknown,
            unused: impact.unused,
        })
    }
}

/// What of what `report` covers has changed: what a decision on it is about
/// (WC9).
fn changed(report: &af_changes::ReportImpact) -> Vec<af_review::ChangedInput> {
    report
        .inputs
        .iter()
        .filter(|input| input.compared == af_changes::Compared::Changed)
        .filter_map(|input| {
            Some(af_review::ChangedInput {
                key: input.key.clone()?,
                name: input.name.clone(),
                examined: input.examined.clone(),
                now: input.now.clone()?,
            })
        })
        .collect()
}

/// A decision as the review keeps it.
pub(crate) fn kept(decision: &af_review::Decision) -> KeptDecision {
    KeptDecision {
        report: decision.report.clone(),
        name: decision.name.clone(),
        change: decision.change.clone(),
        about: about(&decision.about),
        decision: decided(decision),
    }
}

/// A suggestion as the review keeps it.
pub(crate) fn waits(suggestion: &af_review::Suggestion) -> KeptSuggestion {
    KeptSuggestion {
        report: suggestion.report.clone(),
        name: suggestion.name.clone(),
        change: suggestion.change.clone(),
        about: about(&suggestion.about),
        question: suggestion.question(),
        suggestion: suggested(suggestion),
    }
}

fn about(inputs: &[af_review::ChangedInput]) -> Vec<DecidedInput> {
    inputs
        .iter()
        .map(|input| DecidedInput {
            key: input.key.clone(),
            name: input.name.clone(),
            examined: input.examined.clone(),
            now: input.now.clone(),
        })
        .collect()
}

/// What is asked of `report`, by what a decision on it is told.
fn question(report: &af_changes::ReportImpact) -> String {
    af_review::question(
        &report.artifact,
        report.version.as_deref(),
        &changed(report),
    )
}

fn verdict(verdict: af_review::Verdict) -> ChangeVerdict {
    match verdict {
        af_review::Verdict::StillValid => ChangeVerdict::StillValid,
        af_review::Verdict::NeedsUpdate => ChangeVerdict::NeedsUpdate,
    }
}

fn suggested(suggestion: &af_review::Suggestion) -> ChangeSuggestion {
    ChangeSuggestion {
        verdict: verdict(suggestion.verdict),
        reason: suggestion.reason.clone(),
        client: suggestion.client.clone(),
        at: suggestion.at,
    }
}

fn refused_with(code: &str, arguments: Vec<String>) -> Refusal {
    Refusal {
        code: code.to_owned(),
        arguments,
    }
}

/// A report as an agent reads it.
fn affected(
    report: ChangeReport,
    named: &impl Fn(&String) -> agent::NodeNamed,
) -> agent::AffectedReport {
    let said = |verdict| match verdict {
        ChangeVerdict::StillValid => agent::Verdict::StillValid,
        ChangeVerdict::NeedsUpdate => agent::Verdict::NeedsUpdate,
    };
    // What the evidence supports directly: the other end of each line at it.
    let evidence: HashSet<&String> = report.evidence.iter().chain(&report.repeats).collect();
    let mut cited_for: Vec<&String> = Vec::new();
    for line in &report.lines {
        let end = match (evidence.contains(&line.from), evidence.contains(&line.to)) {
            (false, true) => &line.from,
            (true, false) => &line.to,
            _ => continue,
        };
        if !cited_for.contains(&end) {
            cited_for.push(end);
        }
    }
    agent::AffectedReport {
        cited_for: cited_for.into_iter().map(named).collect(),
        cited_by: report.evidence.iter().map(named).collect(),
        rests: u32::try_from(report.rests.len()).unwrap_or(u32::MAX),
        state: match report.state {
            ChangeState::LookAgain => agent::Affected::LookAgain,
            ChangeState::NotAffected => agent::Affected::NotAffected,
            ChangeState::NotKnown => agent::Affected::NotKnown,
        },
        question: (report.state == ChangeState::LookAgain).then_some(report.question),
        decision: report.decision.map(|each| agent::Decided {
            verdict: said(each.verdict),
            reason: each.reason,
            by: each.by,
            suggested_by: each.suggested_by,
        }),
        suggestion: report.suggestion.map(|each| agent::Suggested {
            verdict: said(each.verdict),
            reason: each.reason,
            client: each.client,
        }),
        report: report.artifact,
        name: report.name,
        version: report.version,
        unread: report.unread,
        covers: report
            .inputs
            .into_iter()
            .map(|input| agent::Covered {
                itself: input.itself,
                key: input.key,
                name: input.name,
                examined: input.examined,
                now: input.now,
                note: input.note,
                compared: match input.compared {
                    Compared::Changed => agent::Compared::Changed,
                    Compared::Same => agent::Compared::Same,
                    Compared::NotKnown => agent::Compared::NotKnown,
                },
            })
            .collect(),
    }
}

fn decided(decision: &af_review::Decision) -> ChangeDecision {
    ChangeDecision {
        verdict: verdict(decision.verdict),
        suggested_by: decision.suggested_by.clone(),
        reason: decision.reason.clone(),
        by: decision.by.clone(),
        at: decision.at,
    }
}

fn report(
    report: af_changes::ReportImpact,
    question: String,
    decision: Option<ChangeDecision>,
    suggestion: Option<ChangeSuggestion>,
) -> ChangeReport {
    ChangeReport {
        artifact: report.artifact,
        name: report.name,
        name_language: report.name_language,
        version: report.version,
        state: match report.state {
            af_changes::State::LookAgain => ChangeState::LookAgain,
            af_changes::State::NotAffected => ChangeState::NotAffected,
            af_changes::State::NotKnown => ChangeState::NotKnown,
        },
        inputs: report
            .inputs
            .into_iter()
            .map(|input| ChangeInput {
                itself: input.itself,
                key: input.key,
                name: input.name,
                name_language: input.name_language,
                examined: input.examined,
                unversioned: input.unversioned,
                now: input.now,
                note: input.note,
                compared: match input.compared {
                    af_changes::Compared::Changed => Compared::Changed,
                    af_changes::Compared::Same => Compared::Same,
                    af_changes::Compared::NotKnown => Compared::NotKnown,
                },
            })
            .collect(),
        unread: report.unread,
        evidence: report.evidence,
        repeats: report.repeats,
        rests: report.rests,
        lines: report
            .lines
            .into_iter()
            .map(|line| ChangeLine {
                relationship: line.relationship,
                from: line.from,
                to: line.to,
            })
            .collect(),
        question,
        decision,
        suggestion,
    }
}
