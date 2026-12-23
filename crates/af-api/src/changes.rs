//! A change file held beside the open case, and what it affects there
//! (#1489, step 2 of `docs/roadmap/change-impact.md`). It is of the session:
//! never written to the case, and gone with it.

use crate::Core;
use crate::contract::{
    ChangeDecision, ChangeImpact, ChangeInput, ChangeLine, ChangeReport, ChangeState,
    ChangeVerdict, ChangesOpened, Compared, DecidedInput, KeptDecision, ReviewResult,
};
use crate::refusals::NOTHING_OPEN;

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
                        ChangeVerdict::NeedsNewEvidence => af_review::Verdict::NeedsNewEvidence,
                    },
                    reason: reason.map(str::to_owned),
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
                    report(each, question, decision)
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
        about: decision
            .about
            .iter()
            .map(|input| DecidedInput {
                key: input.key.clone(),
                name: input.name.clone(),
                examined: input.examined.clone(),
                now: input.now.clone(),
            })
            .collect(),
        decision: decided(decision),
    }
}

/// What is asked of `report`, by what a decision on it is told.
fn question(report: &af_changes::ReportImpact) -> String {
    af_review::question(
        &report.artifact,
        report.version.as_deref(),
        &changed(report),
    )
}

fn decided(decision: &af_review::Decision) -> ChangeDecision {
    ChangeDecision {
        verdict: match decision.verdict {
            af_review::Verdict::StillValid => ChangeVerdict::StillValid,
            af_review::Verdict::NeedsNewEvidence => ChangeVerdict::NeedsNewEvidence,
        },
        reason: decision.reason.clone(),
        by: decision.by.clone(),
        at: decision.at,
    }
}

fn report(
    report: af_changes::ReportImpact,
    question: String,
    decision: Option<ChangeDecision>,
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
    }
}
