//! A change to the product held beside the case, as an agent reads it, and
//! what it suggests be decided (WC11 of `docs/roadmap/change-impact.md`,
//! #1489). A person decides.

use crate::answers::Of;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `change_impact`: a page of the reports the change is compared with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeImpactRequest {
    /// How many reports, at most 200; 50 when absent.
    pub limit: Option<u32>,
    /// Where the page before ended: its `next`.
    pub cursor: Option<String>,
}

/// `suggest_decision`: what to decide on a report, for the user to accept
/// or not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SuggestDecision {
    /// The report's id, as `change_impact` gives it.
    pub report: String,
    /// The report's `question` as `change_impact` gave it, unchanged: when
    /// the case or the change file asks another by now, it is refused.
    pub question: String,
    /// Still valid, or needs an update.
    pub verdict: Verdict,
    /// Why, from what the report says and what changed. The user judges the
    /// suggestion by it, and accepted, it is the reason recorded.
    pub reason: String,
}

/// What is decided, or suggested, of a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// The change does not touch what the report shows, and the goals it
    /// supports still claim enough.
    StillValid,
    /// What it shows has to be shown again for the change, or a goal it
    /// supports has to say more than it does.
    NeedsUpdate,
}

/// What a change is to a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Affected {
    /// Something it covers is at another version: a person looks at it again.
    LookAgain,
    /// All it covers is at the version it examined.
    NotAffected,
    /// The case or the change file does not say enough to tell.
    NotKnown,
}

/// How a version examined compares with the change file's, as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Compared {
    Changed,
    Same,
    NotKnown,
}

/// What `change_impact` answers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ChangeImpact {
    pub of: Of,
    /// The change's name, in the change file's words.
    pub change: String,
    /// When the change file was made, as it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_at: Option<String>,
    /// The reports the evidence cites, in the order first cited.
    pub reports: Vec<AffectedReport>,
    /// Evidence that cites no report, by node id: of it nothing is known.
    pub no_report: Vec<String>,
    /// Nodes that rest on something in another file, by id: of that nothing
    /// is known.
    pub elsewhere: Vec<String>,
    /// The change file's keys that no report covers.
    pub unused: Vec<String>,
    /// The cursor of the next page of reports, if there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// A report, and what the change is to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AffectedReport {
    /// The SACM id of its artifact.
    pub report: String,
    /// Its name, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its own version, as the case has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// What is to be done with it.
    pub state: Affected,
    /// What the case says it covers; empty when it says nothing.
    pub covers: Vec<Covered>,
    /// It covers something in another file too, which is not read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unread: bool,
    /// The Solutions that cite it. `cited_file` on one reads the file it
    /// cites.
    pub cited_by: Vec<NodeNamed>,
    /// What those support directly.
    pub cited_for: Vec<NodeNamed>,
    /// How many goals and strategies rest on it, up to the top.
    pub rests: u32,
    /// For `suggest_decision`, given back unchanged; absent for a report
    /// with nothing to decide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// What the user decided of it for this change; absent until they do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<Decided>,
    /// What an agent suggested, waiting for the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggestion: Option<Suggested>,
}

/// Something a report covers, compared with the change file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Covered {
    /// It is the report itself, named by the change file.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub itself: bool,
    /// The key the change file names it by; absent when the case gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Its name, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The versions the report examined.
    pub examined: Vec<String>,
    /// The version the change file gives; absent when it does not name it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<String>,
    /// What changed, in the change file's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// How the versions examined compare with now.
    pub compared: Compared,
}

/// A node, by its id and the identifier it is drawn with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NodeNamed {
    /// Its SACM id.
    pub id: String,
    /// The identifier it is drawn with.
    pub identifier: String,
}

/// What the user decided of a report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Decided {
    /// Still valid, or needs an update.
    pub verdict: Verdict,
    /// Why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Who decided it, when they gave a name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// The agent whose suggestion they accepted as it stood.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_by: Option<String>,
}

/// What an agent suggested of a report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Suggested {
    /// Still valid, or needs an update.
    pub verdict: Verdict,
    /// Why.
    pub reason: String,
    /// The agent that suggested it.
    pub client: String,
}

/// What `suggest_decision` answers: the suggestion waits for the user.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SuggestionFiled {
    pub of: Of,
    /// The report's id.
    pub report: String,
    /// Its name, or its id when it has none.
    pub name: String,
}
