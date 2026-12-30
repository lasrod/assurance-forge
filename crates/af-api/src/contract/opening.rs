//! What opening a file answers, and how far an open has come.

use crate::contract::patterns::PatternFile;
use serde::Serialize;
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// What opening a file gave.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum OpenResult {
    /// The file was read. Its diagram is at `revision`. Its problem list
    /// is not made yet: the shell reads it after the diagram, and the
    /// counts with it (RS7 of `docs/roadmap/responsiveness.md`).
    #[serde(rename_all = "camelCase")]
    Opened {
        revision: u32,
        /// Why the file is open read-only, as a code: AF-OPEN-005 for a GSN
        /// Metamodel file (GF-1, GM4), whose edits and Save are refused.
        /// Null for a file that can be edited.
        read_only: Option<String>,
        nodes: u32,
        edges: u32,
        /// The view's codes and the elements it did not place.
        view_codes: u32,
        /// What the file says of itself when it is a pattern, every root an
        /// abstract `AssuranceCasePackage` (TP2, R24): it opens in the
        /// pattern editor (TP19). Null for a case. Boxed: its description
        /// makes it much larger than a refusal.
        pattern: Option<Box<PatternFile>>,
    },
    /// libSACM refused the file, or the user cancelled the open
    /// ([`OPEN_CANCELLED`]). Nothing is open.
    Refused(Refusal),
}

/// AF-OPEN-004: the user cancelled the open (RS8 of
/// `docs/roadmap/responsiveness.md`), answered by the core on the desktop,
/// and by the page itself in the browser, where the worker is stopped.
/// Nothing is open after it.
pub const OPEN_CANCELLED: &str = "AF-OPEN-004";

/// AF-OPEN-008: the file has more lines and assurance claim points than one
/// is opened with (`af_gsn::lines::LINES_MAX`; FL2 of the threat model):
/// refused before anything is drawn, with `lines` and `max`. Nothing is open.
pub const TOO_MANY_LINES: &str = "AF-OPEN-008";

/// AF-OPEN-009: the diagram of the file would repeat more text than one is
/// opened with (`af_gsn::lines::REPEATED_MAX`): ids at each line that names
/// them, texts at each citation and under each parent that shares them. Refused as AF-OPEN-008 is, with
/// `size` and `max`, in bytes.
pub const TOO_MUCH_REPEATED: &str = "AF-OPEN-009";

/// A diagram, a pattern's preview or an export wants the Japanese faces,
/// which the web application has not handed in yet (#1124): never said to
/// the user or an agent, since the shell hands the faces in and asks again
/// (`Core::add_japanese`). Not a code of the contract's codes: only the web
/// shell meets it, and answers it itself.
pub const FACES_WANTED: &str = "faces-wanted";

/// An open's phase (RS9 of `docs/roadmap/responsiveness.md`), sent as its
/// code as it starts: the interface words it, and counts it as a step of
/// [`OpenPhase::COUNT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
pub enum OpenPhase {
    /// AF-OPEN-001: reading the file, libSACM's strict read: one call, so
    /// nothing is counted within it.
    #[serde(rename = "AF-OPEN-001")]
    Reading,
    /// AF-OPEN-002: checking the case: reading it as GSN, the view and what
    /// it cannot show. The problem list comes after the diagram (RS7).
    #[serde(rename = "AF-OPEN-002")]
    Checking,
    /// AF-OPEN-003: laying out the diagram, every text measured.
    #[serde(rename = "AF-OPEN-003")]
    LayingOut,
}

impl OpenPhase {
    /// How many phases an open has.
    pub const COUNT: u32 = 3;

    /// The phase's code, as it is sent.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Reading => "AF-OPEN-001",
            Self::Checking => "AF-OPEN-002",
            Self::LayingOut => "AF-OPEN-003",
        }
    }
}

/// A file a shell read itself (named on the desktop application's command
/// line, or chosen in its open dialog): the file's name and what opening it
/// gave.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OpenedFile {
    pub name: String,
    pub result: OpenResult,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticCounts {
    pub errors: u32,
    pub warnings: u32,
    pub infos: u32,
}

/// A read refusal: libSACM's code, its sentence form as a stable template id,
/// and the values that fill it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Refusal {
    /// Such as `SACM-XML-001`.
    pub code: String,
    /// Such as `SACM-XML-001/malformed`.
    pub template: String,
    pub arguments: Vec<MessageArgument>,
    /// 1-based, where the refusal points.
    pub line: Option<u32>,
    pub column: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MessageArgument {
    pub name: String,
    pub value: ArgumentValue,
    /// For a text that quotes a case's text, its `lang`, which the words
    /// give it (WCAG 3.1.2, #1190): null for a text with no language, which
    /// is read and marked as English (#1307); `""` for a term's text, which
    /// is in no language (LG7). Absent for the interface's words, an
    /// identifier or a count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub language: Option<Option<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum ArgumentValue {
    Text(String),
    Count(#[cfg_attr(feature = "typescript", ts(type = "number"))] u64),
}
