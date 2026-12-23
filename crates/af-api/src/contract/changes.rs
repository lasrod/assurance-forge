//! What a change file held beside the case affects there (#1489).

use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// What opening a change file did (WC5, #1489).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ChangesOpened {
    /// It is held beside the case: [`crate::Core::change_impact`] says what
    /// it affects.
    Opened,
    /// Nothing changed: an `AF-CHANGE-*` code with its arguments, or nothing
    /// open (`AF-EDIT-007`).
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// What the change file held affects in the open case (WC6, WC7).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ChangeImpact {
    pub revision: u32,
    /// What is proposed, as the file names it.
    pub name: String,
    /// When the file was made, as written; null when it does not say.
    pub made_at: Option<String>,
    /// Every report the evidence cites, in the order first cited.
    pub reports: Vec<ChangeReport>,
    /// The evidence that cites no report, by SACM id: of it nothing is known.
    pub no_report: Vec<String>,
    /// The nodes that rest on something the open file does not hold, by SACM
    /// id: whatever is said of the rest, of that nothing is known.
    pub elsewhere: Vec<String>,
    /// The away Solutions that repeat those two in another module, by SACM
    /// id: no more is known of them.
    pub unknown_repeats: Vec<String>,
    /// What rests on those, by SACM id. What rests on a report is its own
    /// `rests`.
    pub above_unknown: Vec<String>,
    /// The keys of the file no report cited as evidence covers.
    pub unused: Vec<String>,
}

/// A report cited as evidence, and what the change is to it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ChangeReport {
    /// The SACM id of its `Artifact`.
    pub artifact: String,
    /// Its name as T2 reads it, and the `lang` of it; null for none.
    pub name: Option<String>,
    pub name_language: Option<String>,
    pub version: Option<String>,
    pub state: ChangeState,
    /// What it covers; first the report itself, when the file names it.
    pub inputs: Vec<ChangeInput>,
    /// It covers something the open file does not hold too.
    pub unread: bool,
    /// The Solutions that cite it, by SACM id.
    pub evidence: Vec<String>,
    /// The away Solutions that repeat that evidence in another module.
    pub repeats: Vec<String>,
    /// The goals and strategies that rest on those, by SACM id.
    pub rests: Vec<String>,
    /// The lines between them.
    pub lines: Vec<ChangeLine>,
    /// What is asked of it, which a decision is told: the same text while
    /// its version and what changed of what it covers are the same (WC9).
    /// Not for reading.
    pub question: String,
    /// What was decided of it for this change (WC8), kept in the review;
    /// null when it is still to be decided.
    pub decision: Option<ChangeDecision>,
    /// What an agent suggests be decided, waiting for a person (WC11); null
    /// for none, and once it is decided.
    pub suggestion: Option<ChangeSuggestion>,
}

/// What an agent suggests be decided of a report. It decides nothing.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ChangeSuggestion {
    pub verdict: ChangeVerdict,
    pub reason: String,
    /// The agent's client.
    pub client: String,
    pub at: f64,
}

/// What a person decided of a report to look at again.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ChangeDecision {
    pub verdict: ChangeVerdict,
    /// Why; never null for one still valid.
    pub reason: Option<String>,
    pub by: Option<String>,
    /// When, in milliseconds since 1970.
    pub at: f64,
    /// The agent whose suggestion it is as it stood; null for a person's own.
    pub suggested_by: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ChangeVerdict {
    /// The change does not touch what the report shows, for a reason.
    StillValid,
    /// The evidence, or a claim it supports, has to be brought up to date.
    NeedsUpdate,
}

/// A line of the diagram, as its `DiagramEdge` names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ChangeLine {
    pub relationship: String,
    pub from: String,
    pub to: String,
}

/// What is to be done with a report. Never that it is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ChangeState {
    /// Something it covers is at another version.
    LookAgain,
    /// All it covers is at the version it examined.
    NotAffected,
    /// The case or the file does not say enough to tell.
    NotKnown,
}

/// Something a report covers, compared with the change file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ChangeInput {
    /// It is the report itself, not something it covers.
    pub itself: bool,
    /// Null for one without a key, which no file can name.
    pub key: Option<String>,
    pub name: Option<String>,
    pub name_language: Option<String>,
    /// The versions the report examined.
    pub examined: Vec<String>,
    /// It is covered at a version the case does not say, too or only.
    pub unversioned: bool,
    /// The version the file gives; null when it does not name it.
    pub now: Option<String>,
    /// What changed, in the file's words.
    pub note: Option<String>,
    pub compared: Compared,
}

/// How a version examined compares with the file's, as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum Compared {
    Changed,
    Same,
    NotKnown,
}
