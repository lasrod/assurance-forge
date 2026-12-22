//! A change file held beside the open case, and what it affects there
//! (#1489, step 2 of `docs/roadmap/change-impact.md`). It is of the session:
//! never written to the case, and gone with it.

use crate::Core;
use crate::contract::{
    ChangeImpact, ChangeInput, ChangeLine, ChangeReport, ChangeState, ChangesOpened, Compared,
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
            reports: impact.reports.into_iter().map(report).collect(),
            no_report: impact.no_report,
            elsewhere: impact.elsewhere,
            unused: impact.unused,
        })
    }
}

fn report(report: af_changes::ReportImpact) -> ChangeReport {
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
    }
}
