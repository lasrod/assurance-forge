//! What an edit answers, and what Undo and Redo would take back.

use crate::contract::patterns::PatternFile;
use crate::contract::review::Unmarked;
use serde::Serialize;
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// What a command gave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum EditResult {
    /// The document changed: it is now at `revision`.
    #[serde(rename_all = "camelCase")]
    Applied {
        revision: u32,
        /// The element the interface selects: the one an add made, the node
        /// a removed one was drawn under, or the node moved. Null for undo,
        /// redo, a change of text and the removal of a top-level node.
        element: Option<String>,
        /// The SACM ids the command created, changed and deleted.
        created: Vec<String>,
        changed: Vec<String>,
        deleted: Vec<String>,
        /// The marks of passes that found nothing the change took away (PK7,
        /// #1854): a counter goal gone, as by Undo, opens its challenge
        /// again. Absent for none.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "typescript", ts(optional, as = "Option<Vec<Unmarked>>"))]
        unmarked: Vec<Unmarked>,
        /// The proposals whose accept Undo took back, open again, in the
        /// order they were made (#1949). Absent for none, and where Redo had
        /// edits to make again, which opening them would lose: they were
        /// made after the accept, on what it left.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "typescript", ts(optional, as = "Option<Vec<String>>"))]
        reopened: Vec<String>,
        /// Of an undo or a redo: the revision the edit taken back, or made
        /// again, was first made at, so what it did can be said (#2023).
        /// Absent for any other command.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        edit: Option<u32>,
    },
    /// Nothing changed. `code` is an `AF-EDIT-*` code: why the add cannot be
    /// made, nothing is open (`AF-EDIT-007`), there is nothing to undo or
    /// redo (`AF-EDIT-008`), the add menu was for another revision
    /// (`AF-EDIT-009`), libSACM refused the operations (`AF-EDIT-010`), a
    /// text holds a character a file cannot hold (`AF-EDIT-045`),
    /// why a text cannot be set (`AF-EDIT-011` to `AF-EDIT-014`), or why a
    /// node cannot be removed (`AF-EDIT-005`, `AF-EDIT-011`, `AF-EDIT-015`),
    /// or why it cannot be moved (those of `MoveTargets`, and `AF-EDIT-015`)
    /// or connected (those of `ConnectTargets`),
    /// marked undeveloped (`AF-EDIT-021`, `AF-EDIT-022`) or repaired
    /// (`AF-EDIT-015`, `AF-EDIT-017`, `AF-EDIT-023`).
    Refused { code: String },
    /// Refused as `Refused` is, for the finding `finding`: it is no longer
    /// as it was shown to the person who accepts (`AF-REVIEW-076`, #1929).
    #[serde(rename = "refused")]
    RefusedFor { code: String, finding: String },
    /// A text was set to what it already was: the document, its revision and
    /// its history are as they were.
    Unchanged,
    /// The document is as it was, and the review changed: a recovery copy of
    /// the same document restored its findings alone (FI12). The review is
    /// at `review_revision`.
    #[serde(rename_all = "camelCase")]
    Reviewed { review_revision: u32 },
    /// What is shown changed, at `revision`: the case as the proposal
    /// `proposal` leaves it, or the case itself when null (PP3). Every view
    /// is of the case shown.
    #[serde(rename_all = "camelCase")]
    Shown {
        revision: u32,
        proposal: Option<String>,
    },
}

/// What Edit ▸ Undo and Redo would do, at `revision`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub revision: u32,
    /// Of what is shown: while a proposal is open, its own changes (PP3).
    pub can_undo: bool,
    pub can_redo: bool,
    /// The edit Undo would take back, by the revision it was first made at:
    /// what the shell puts its own steps, as a kind of problem hidden,
    /// between (#2023). Absent with none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub undoes: Option<u32>,
    /// The finding whose last decision Undo takes back next, before any
    /// change of the case, with `take_back_finding` (#1929): of those
    /// confirmed together, which it takes back in one step, the first;
    /// absent for none, and while a proposal is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub takes_back: Option<String>,
    /// Where that decision is among those Undo can take back, which tells
    /// it from another on the same finding (#2023). Absent with none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub takes_back_at: Option<u32>,
    /// The case has changes that are not saved: it is not in the state it
    /// was opened or last saved in. Undo back to that state is saved again
    /// (plan decision S3). A proposal's changes are not the case's.
    pub modified: bool,
    /// The proposal open, whose case is shown; null when the case is.
    pub proposal: Option<String>,
    /// The review has changes not saved to a report: it is not at the
    /// revision it was opened from or last saved to a report at (RR8).
    pub review_modified: bool,
    /// The review's revision (FI6), 0 with nothing open: what a save asked
    /// now saves of it, read without the whole review (SG5 of the agent
    /// save plan).
    pub review_revision: u32,
    /// What the document at `revision` says of itself when it is a pattern
    /// file (R24): read with every revision, so a restore, an undo or a redo
    /// that changes the root packages is followed (TP19). Null for a case,
    /// or nothing open.
    pub pattern: Option<PatternFile>,
    /// How many open proposals wait to be made again on the case as it is
    /// (RS6): the shell asks for each ([`crate::Core::rebase_next`]).
    pub rebasing: u32,
    /// Why the file is open read-only, as a code: AF-OPEN-005 for a GSN
    /// Metamodel file (GF-1, GM4). Null for one that can be edited, or
    /// nothing open.
    pub read_only: Option<String>,
}

/// What [`crate::Core::rebase_next`] or [`crate::Core::settle_proposal`]
/// did: how many open proposals still
/// wait to be made again on the case as it is, and the review's revision,
/// which goes up once every one is made again if one of them changed (RS6).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Rebasing {
    pub waiting: u32,
    pub review_revision: u32,
}
