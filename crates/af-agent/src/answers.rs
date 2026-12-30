//! What an agent is answered: the refusal, the case an answer is of, and the one
//! type every answer is.

use crate::case::{Element, Overview, Problems, Tree};
use crate::change::{ChangeImpact, SuggestionFiled};
use crate::grants;
use crate::patterns::{PatternRead, Patterns};
use crate::requests::CitedLocation;
use crate::review::{
    Filed, Packet, Packets, Proposed, Recorded, Review, ReviewChanges, ReviewRequested,
};
#[cfg(doc)]
use crate::{PACKET_GUIDELINE_FIELDS, saves};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Why a request was not answered: a code and its arguments.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Refusal {
    pub code: String,
    pub arguments: Vec<String>,
}

impl Refusal {
    pub fn new(code: &str, arguments: Vec<String>) -> Self {
        Self {
            code: code.to_owned(),
            arguments,
        }
    }
}

/// Which case an answer is of (MF13): its file name, and an opaque state of
/// who answered, which opening of the case and its revision. A cursor and a
/// request that changes the review carry the state they were made from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Of {
    /// The case, by its file name.
    pub case: String,
    /// Opaque: who answered, which opening of the case and its revision. It
    /// changes when the case changes or another is opened, not with the
    /// review. `propose` takes it as `state`.
    pub state: String,
    /// Who answered (DL3): `file`, af-mcp on a case file, or
    /// `application`, the Assurance Forge application open.
    pub mode: String,
    /// An application is listening, and af-mcp stays on this file until
    /// its review is saved (DL3): `save_review`, and the next call goes to
    /// the application.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waiting: bool,
    /// Why the case is open read-only, as a code: `AF-OPEN-005`, a GSN
    /// Metamodel file (GF-1), drawn, checked and reviewed but never
    /// changed, so `propose` on it is refused with `AF-EDIT-126`. Absent
    /// for a case that can be changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_only: Option<String>,
}

/// Whether the case and the review on disk are what the application holds
/// (#1045, option 4): what `status` and `review_changes` give, so an agent
/// asks the user to save only when something is unsaved. Times are by the
/// shell's clock, in milliseconds since 1970; one the application does not
/// know is absent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SaveState {
    /// The case has changes its file does not hold: edits and accepted
    /// proposals made since it was opened or last saved, or it is a new
    /// case no file holds yet. Undone back to the state saved, it is saved
    /// again. Never on a file, where the case is not changed.
    pub case_unsaved: bool,
    /// When the case was last saved, in this opening of it; absent when it
    /// has not been saved since it was opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_saved_at: Option<u64>,
    /// The review has findings, marks, proposals or decisions its report
    /// does not hold: until it is saved, only the application's recovery
    /// copy keeps them.
    pub review_unsaved: bool,
    /// When the review was last saved to its report in this opening of the
    /// case, else when the report it was opened from was saved (its
    /// `savedAt`); absent when neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_saved_at: Option<u64>,
    /// How a save reaches the disk ([`saves`]): `file`, written in place,
    /// or `download`, handed over by the browser as a download.
    pub saved_by: String,
}

/// `status`: where af-mcp is, before anything is granted or open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Status {
    /// `application` (the Assurance Forge application open), `file` (a
    /// case on a file), or `none` (nothing open yet).
    pub mode: String,
    /// The case open, by its file name; absent when none is, and over the
    /// link until the user lets this client read it (DL6).
    pub case: Option<String>,
    /// Whether a case is open: said before any grant (DL6).
    pub case_open: bool,
    /// The version of the Safety Case Core Guidelines catalogue built in,
    /// which review packets and `guidelines` are of.
    pub sccg_version: String,
    /// The version of Assurance Forge answering, such as `0.4.0-alpha.1`:
    /// af-mcp's on a file, the application's over a link.
    pub server_version: String,
    /// How many folders af-mcp was allowed (MF3).
    pub allowed_folders: u32,
    /// How many applications are listening with Agents (MCP) on (DL3,
    /// DL4): one is the one answering; several, none is.
    pub applications: u32,
    /// An application is listening, and af-mcp stays on its case file
    /// until its review is saved (DL3), as every answer's `of` says.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waiting: bool,
    /// The web link (WL): `waiting` once a pairing code is given and no
    /// page has connected with it, `connected` while a page is, `expired`
    /// once the code expired unused or was dropped; absent before any code
    /// is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web: Option<String>,
    /// Whether the case and the review on disk are what is open (#1045):
    /// absent with no case open, and over the link until the user lets
    /// this client read it (DL6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub save_state: Option<SaveState>,
}

/// `pair`: whether the page has connected with the code (WL5), and the
/// port af-mcp listens on, on 127.0.0.1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Paired {
    /// `connected`, or `waiting` for the page to dial (it does every few
    /// seconds while Agents (MCP) is on there).
    pub page: String,
    /// The port af-mcp listens on, on 127.0.0.1: 47613 unless af-mcp was
    /// started with `--web-port`.
    pub port: u16,
}

/// `cases`: the SACM files in the allowed folders, by path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Cases {
    /// The case files, by path as `open_case` takes it, in order: each file
    /// named `*.sacm.xmi`, `*.sacm.xml`, `*.sacm` or `*.xmi` in an allowed
    /// folder or up to three folders below it, those named with a leading
    /// `.` left out; at most 500.
    pub cases: Vec<String>,
    /// More case files are there than are listed.
    pub more: bool,
}

/// `open_case`: the case opened, and the review beside it if one was read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Opened {
    pub of: Of,
    /// How many nodes the diagram draws.
    pub nodes: u32,
    /// The report beside the case, opened as the review so far (RR6).
    pub review: Option<String>,
    /// The language the case's texts are read in (#806). Absent when its
    /// texts name no language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The languages the case's texts are held in, those of the patterns'
    /// copies in it included: one is read by opening the case again with it
    /// as `language`.
    pub languages: Vec<String>,
}

/// `save_review`: the report written, and the save state after, in this
/// shape in every mode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Saved {
    pub of: Of,
    /// The report written, by its file name. On a file it is always given,
    /// beside the case: the case's name without its SACM extension, then
    /// `.review.json`. In the application it is the review's report, and
    /// absent when nothing was written, the review having no changes not
    /// saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report: Option<String>,
    /// The save state after the save, as `status` gives it (MF24): in the
    /// application the case may still be unsaved, as `save_review` writes
    /// the review alone.
    pub save_state: SaveState,
}

/// `save` (SG6 of the agent save plan): what it wrote, each by its file
/// name, and the save state after.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SaveAnswer {
    /// The case's file, when the case was written: never on a file, nor
    /// when it had no changes not saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case: Option<String>,
    /// The review's report, when the review was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<String>,
    pub save_state: SaveState,
}

/// `guidelines`: each guideline whole, as the catalogue publishes it, when
/// asked for by id; otherwise with the fields of [`PACKET_GUIDELINE_FIELDS`]
/// (MF14).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Guidelines {
    /// The version of the Safety Case Core Guidelines catalogue built in.
    pub sccg_version: String,
    /// Each guideline is whole; when false, it has the fields of
    /// `guideline_fields`.
    pub whole: bool,
    /// The fields each guideline has when it is not whole, as a review
    /// packet gives them; empty when it is.
    pub guideline_fields: Vec<String>,
    /// The guidelines asked for, in the catalogue's order: each as the
    /// catalogue publishes it when `whole`, else with only the fields of
    /// `guideline_fields`.
    pub guidelines: Vec<Value>,
}

/// `outcome`: the ask, and how it ended: `waiting` while the user has not
/// answered, `allowed` or `refused`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OutcomeAnswer {
    /// The ask's id, as given to `outcome`, or as the refusal that asked
    /// gave it.
    pub request: String,
    pub outcome: grants::Outcome,
}

/// What `Core::answer` answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Overview(Overview),
    Element(Box<Element>),
    Tree(Tree),
    Find(crate::FindAnswer),
    Problems(Problems),
    Review(Review),
    Guidelines(Guidelines),
    Packet(Packet),
    Packets(Box<Packets>),
    Recorded(Recorded),
    Filed(Filed),
    Proposed(Proposed),
    ReviewRequested(ReviewRequested),
    Patterns(Patterns),
    Pattern(Box<PatternRead>),
    ReviewChanges(ReviewChanges),
    Cited(CitedLocation),
    ChangeImpact(Box<ChangeImpact>),
    SuggestionFiled(SuggestionFiled),
}

impl Answer {
    /// The answer as the JSON a tool gives.
    pub fn to_value(&self) -> Value {
        let value = match self {
            Answer::Overview(answer) => serde_json::to_value(answer),
            Answer::Element(answer) => serde_json::to_value(answer),
            Answer::Tree(answer) => serde_json::to_value(answer),
            Answer::Find(answer) => serde_json::to_value(answer),
            Answer::Problems(answer) => serde_json::to_value(answer),
            Answer::Review(answer) => serde_json::to_value(answer),
            Answer::Guidelines(answer) => serde_json::to_value(answer),
            Answer::Packet(answer) => serde_json::to_value(answer),
            Answer::Packets(answer) => serde_json::to_value(answer),
            Answer::Recorded(answer) => serde_json::to_value(answer),
            Answer::Filed(answer) => serde_json::to_value(answer),
            Answer::Proposed(answer) => serde_json::to_value(answer),
            Answer::ReviewRequested(answer) => serde_json::to_value(answer),
            Answer::Patterns(answer) => serde_json::to_value(answer),
            Answer::Pattern(answer) => serde_json::to_value(answer),
            Answer::ReviewChanges(answer) => serde_json::to_value(answer),
            Answer::Cited(answer) => serde_json::to_value(answer),
            Answer::ChangeImpact(answer) => serde_json::to_value(answer),
            Answer::SuggestionFiled(answer) => serde_json::to_value(answer),
        };
        value.unwrap_or(Value::Null)
    }
}
