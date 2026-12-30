//! The problem list, and the repairs it offers.

use crate::contract::details::{HeldLine, NodeKind};
use crate::contract::opening::{DiagnosticCounts, MessageArgument};
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The problem list at a revision (plan decisions P1 to P6,
/// `docs/roadmap/milestone-1-problems.md`): errors, then warnings, then
/// information; within each, GSN, SACM, read, diagram.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Problems {
    pub revision: u32,
    /// The review's revision the list was made at: its Review source comes
    /// from the review, which changes on its own (FI6).
    pub review_revision: u32,
    pub problems: Vec<Problem>,
    /// How many of each severity, what the status bar shows: every problem,
    /// those of the diagram among the information.
    pub counts: DiagnosticCounts,
}

/// One problem: a code, the values its words take, and what it is about. The
/// frontend words it (P5).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub source: ProblemSource,
    pub severity: ProblemSeverity,
    /// Such as `AF-GSN-001`, `SACM-REF-001` or `AF-VIEW-003`.
    pub code: String,
    /// The requirement it enforces: a GSN v3 requirement, such as
    /// `GSN3-CORE-014`, or a row of libSACM's functionality matrix.
    pub requirement: Option<String>,
    /// libSACM's template id, such as `SACM-MULT-001/too-many`: which form
    /// of the code it is, for the frontend's words.
    pub template: Option<String>,
    pub arguments: Vec<MessageArgument>,
    /// What it is about; the first is the one to show.
    pub elements: Vec<ProblemElement>,
    /// The SACM id of the relationship it is about, if any.
    pub relationship: Option<String>,
    /// Where in the file, for what libSACM reported reading it.
    pub line: Option<u32>,
    pub column: Option<u32>,
    /// The repairs the editor can make of it, in the order they are
    /// offered (F1 of `docs/roadmap/milestone-2-repair.md`); empty when it
    /// has none.
    pub repairs: Vec<ProblemRepair>,
}

/// A repair of a problem: an edit the editor makes, with what it is made
/// on. One that cannot be made here says why (`refusal`), and is not
/// offered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ProblemRepair {
    /// Join `element`, which `relationship` joins by a support line, as
    /// context in its place: `Core::repair_join` (W27). `described`: when
    /// `relationship` stays without it and keeps its description, written
    /// for the premises it had, the identifier of what it is to (W25,
    /// #944), as a removal's `described`.
    #[serde(rename_all = "camelCase")]
    MakeContext {
        element: String,
        relationship: String,
        described: Vec<String>,
    },
    /// Remove the line from `from` to `to` of `relationship`:
    /// `Core::line_removal` and `Core::remove_line` (W37).
    #[serde(rename_all = "camelCase")]
    RemoveLine {
        relationship: String,
        from: String,
        to: String,
        refusal: Option<String>,
        /// With `AF-EDIT-015`, the line it is refused for when that is
        /// what the line holds (#940); null otherwise.
        held: Option<HeldLine>,
    },
    /// Clear the undeveloped mark of the Goal `element`:
    /// `Core::set_undeveloped` (W26).
    #[serde(rename_all = "camelCase")]
    ClearUndeveloped {
        element: String,
        refusal: Option<String>,
    },
    /// Mark `element`, below a ball, uninstantiated:
    /// `Core::set_uninstantiated` (W54; pattern plan PT6).
    #[serde(rename_all = "camelCase")]
    MarkUninstantiated {
        element: String,
        refusal: Option<String>,
    },
    /// Remove the label of the hollow ball on the line from `from` to `to`
    /// of `relationship`: `Core::set_multiplicity` with `optional` again,
    /// as a hollow ball takes no label (W55). `marks`: that marks `to`
    /// uninstantiated too, which it is not yet (PT6).
    #[serde(rename_all = "camelCase")]
    RemoveLabel {
        relationship: String,
        from: String,
        to: String,
        marks: bool,
        refusal: Option<String>,
    },
    /// Remove the ball on the line from `from` to `to` of `relationship`,
    /// with its label, the node's mark left as it is:
    /// `Core::set_multiplicity` with null (W55). AF-GSN-012's repair in a
    /// case, which adds no notation (W65; TP20). `labelled`: a label goes
    /// with it. `unmarks`: the node is a choice whose mark goes with its
    /// ball, nothing else needing it (W91).
    #[serde(rename_all = "camelCase")]
    RemoveBall {
        relationship: String,
        from: String,
        to: String,
        labelled: bool,
        unmarks: bool,
        refusal: Option<String>,
    },
    /// Remove the label of the ball on the line into `element`, alone, the
    /// ball and the mark as the file has them: `Core::set_text` with
    /// `MultiplicityLabel` and an empty text (W56). AF-GSN-013's repair in a
    /// case (W65; TP20).
    #[serde(rename_all = "camelCase")]
    ClearLabel {
        element: String,
        refusal: Option<String>,
    },
    /// Clear the away element `element`'s own identifier, name and
    /// statement, so that only the cited element's, which the diagram draws,
    /// remain: `Core::clear_away_text` (W95). AF-GSN-015's repair (#742).
    #[serde(rename_all = "camelCase")]
    ClearAwayText {
        element: String,
        refusal: Option<String>,
    },
    /// Remove the away element `element`, which no line reaches, as a node
    /// is removed: `Core::remove` (W18). AF-GSN-036's repair (#1324).
    #[serde(rename_all = "camelCase")]
    RemoveAway {
        element: String,
        refusal: Option<String>,
    },
    /// Renumber `nodes`, which share one identifier, the first keeping it:
    /// `Core::renumber` with `nodes` (W38). `given` is each other node with
    /// the identifier it would get.
    #[serde(rename_all = "camelCase")]
    Renumber {
        nodes: Vec<String>,
        given: Vec<RenumberedNode>,
        refusal: Option<String>,
    },
    /// Make the Strategy `strategy` the reasoning of the one relationship
    /// above it, which supports `goal`: `Core::fold_strategy` (W39). `goal`
    /// is null when it is refused.
    #[serde(rename_all = "camelCase")]
    FoldStrategy {
        strategy: String,
        goal: Option<String>,
        /// The Goal's identifier (T1), for the words: the problem names only
        /// the Strategy.
        goal_identifier: Option<String>,
        refusal: Option<String>,
    },
    /// Remove the `Resource` `resource`, which nothing cites, with what it
    /// holds: `Core::remove_resource` (W52).
    #[serde(rename_all = "camelCase")]
    RemoveResource {
        resource: String,
        refusal: Option<String>,
    },
    /// Remove the `Artifact` `artifact`, which nothing cites, with what it
    /// holds: `Core::remove_artifact` (W103, #1380).
    #[serde(rename_all = "camelCase")]
    RemoveArtifact {
        artifact: String,
        refusal: Option<String>,
    },
    /// Declare `token` a parameter of the pattern:
    /// `Core::declare_parameter` (W79). AF-GSN-027's repair (TP5).
    #[serde(rename_all = "camelCase")]
    DeclareParameter {
        token: String,
        refusal: Option<String>,
    },
    /// Remove the parameter `term`, written `token`, which no text uses:
    /// `Core::remove_term` (W43). AF-GSN-028's repair (TP5).
    #[serde(rename_all = "camelCase")]
    RemoveParameter {
        term: String,
        token: String,
        refusal: Option<String>,
    },
    /// Choose the language of the case's texts with none, in the editor's
    /// dialog, which counts them with `Core::untagged_texts` and tags them
    /// with `Core::tag_untagged` (W92): AF-LANG-001's repair (#1307). No
    /// edit is made until the person chooses a language there.
    #[serde(rename_all = "camelCase")]
    TagUntagged {},
}

/// A node a renumbering gives a new identifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RenumberedNode {
    /// The SACM id.
    pub element: String,
    /// Its name (T2), which tells it from the others that share its
    /// identifier; null when it has none.
    pub name: Option<String>,
    /// The `lang` of its name, which the repair's words give it (WCAG
    /// 3.1.2, #1190); null for none.
    pub name_language: Option<String>,
    pub identifier: String,
}

/// An element a problem is about.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ProblemElement {
    /// The SACM id.
    pub id: String,
    /// Its GSN identifier and kind, when the diagram draws it as a node; a
    /// module's identifier (MX5) for an argument package or an interface,
    /// which has no kind.
    pub identifier: Option<String>,
    pub kind: Option<NodeKind>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ProblemSeverity {
    Error,
    Warning,
    Info,
}

/// Where a problem comes from (P1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ProblemSource {
    /// Where the argument breaks GSN's rules.
    Gsn,
    /// What libSACM's validation finds in the document.
    Sacm,
    /// What libSACM reported reading the file, and the file's texts with
    /// no language (AF-LANG-001, #1307).
    Read,
    /// What the diagram does not draw, or draws neutral.
    Diagram,
    /// The evidence register's (AF-REG-001 to 003, and 005).
    Evidence,
    /// The glossary's, in a case with one (AF-GLOS-001 to 003).
    Glossary,
    /// SCCG's pre-checks: candidates, by the check's id (milestone 3, step 5).
    Guidelines,
    /// The review's open findings (`AF-REVIEW-101`, `AF-REVIEW-102`; milestone
    /// 4, step 1, FI10): from the session's review, not from the file.
    Review,
}
