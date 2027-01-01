//! Files read and written beside the open: linked files, a save, an import, a
//! report and a recovery copy.

use crate::contract::opening::OpenedFile;
use serde::Serialize;
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// What [`crate::Core::write_review`] gave: the review as a report (RR1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ReviewWrite {
    /// The review at `review_revision`, written. It is not saved until the
    /// shell has put it somewhere and said so (`mark_review_saved`).
    #[serde(rename_all = "camelCase")]
    Written { review_revision: u32, json: String },
    /// Nothing is open (`AF-SAVE-001`).
    Refused { code: String },
}

/// A file the open case cites by `href` (`docs/roadmap/modular-files.md`,
/// SF2): read beside it, read-only, once the user chooses to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LinkedFile {
    /// The `href`'s document part as written, such as `steering.sacm`: a URI
    /// relative to the case's folder.
    pub document: String,
    /// How many citations of the case name it.
    pub citations: u32,
    pub state: LinkedState,
    /// When it is `failed`, why: an `AF-LINKED-*` code.
    pub code: Option<String>,
    /// For [`LINKED_NOT_SACM`], the reader's code (`SACM-*`).
    pub cause: Option<String>,
    /// Where the desktop reads it: the path the document part names from
    /// the case's folder, which the user sees before choosing to read it.
    /// Only the desktop fills it, for a case with a folder.
    pub path: Option<String>,
    /// Read, and its bytes differ from those the review report opened or
    /// the recovery copy restored recorded (module files plan SF6).
    pub changed: bool,
}

/// Whether a linked file has been read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum LinkedState {
    /// Not yet: the user has not chosen to read it in this opening.
    Unread,
    /// Read, and held read-only.
    Read,
    /// Not read, by the code beside it.
    Failed,
}

/// What handing in a linked file's bytes did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum LinkResult {
    /// Read: it holds `elements` elements.
    Read { document: String, elements: u32 },
    /// Not read: an `AF-LINKED-*` code, and for [`LINKED_NOT_SACM`] the
    /// reader's code.
    Refused { code: String, cause: Option<String> },
}

/// AF-LINKED-001: no file is where the reference names, from the case's
/// folder.
pub const LINKED_MISSING: &str = "AF-LINKED-001";

/// AF-LINKED-002: the file is outside the folders af-mcp was allowed.
pub const LINKED_NOT_ALLOWED: &str = "AF-LINKED-002";

/// AF-LINKED-003: the system refused to read the file, or it is larger
/// than a case is read (SD14).
pub const LINKED_UNREADABLE: &str = "AF-LINKED-003";

/// AF-LINKED-004: the reference is not relative to the case's folder (an
/// absolute path, a drive, or a scheme such as `https:`): it is kept as it
/// is and never read.
pub const LINKED_NOT_RELATIVE: &str = "AF-LINKED-004";

/// AF-LINKED-005: the case open cites no file by that name, or nothing is
/// open.
pub const LINKED_NOT_CITED: &str = "AF-LINKED-005";

/// AF-LINKED-006: the case has no folder (a file dropped or a new case), so
/// the desktop cannot find the file beside it: the user picks it instead.
pub const LINKED_NO_FOLDER: &str = "AF-LINKED-006";

/// AF-LINKED-007: the file is not SACM 2.3 that a strict read accepts; the
/// reader's code is its cause.
pub const LINKED_NOT_SACM: &str = "AF-LINKED-007";

/// AF-LINKED-008: the file is the case's own (#970): a case citing its
/// own elements by `href` names them by id, and its own file is never read
/// beside it as another.
pub const LINKED_OWN_FILE: &str = "AF-LINKED-008";

/// AF-LINKED-009: the file has more lines, or would have more text repeated,
/// in it or in the case that cites it, than one is opened with
/// (`af_gsn::lines`; FL2 of the threat model).
pub const LINKED_TOO_MUCH: &str = "AF-LINKED-009";

/// Every `AF-LINKED-*` code, in order.
pub const LINKED_CODES: [&str; 9] = [
    LINKED_MISSING,
    LINKED_NOT_ALLOWED,
    LINKED_UNREADABLE,
    LINKED_NOT_RELATIVE,
    LINKED_NOT_CITED,
    LINKED_NO_FOLDER,
    LINKED_NOT_SACM,
    LINKED_OWN_FILE,
    LINKED_TOO_MUCH,
];

/// What opening a review report did (RR6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ReviewOpened {
    /// The report's review replaced the session's, which is now at
    /// `review_revision` and saved; the core is at `revision`. What came
    /// back is counted, with how many findings and marks are stale or
    /// orphaned against the case, and how many open proposals are stale.
    #[serde(rename_all = "camelCase")]
    Opened {
        revision: u32,
        review_revision: u32,
        findings: u32,
        marks: u32,
        proposals: u32,
        stale: u32,
        orphaned: u32,
    },
    /// Nothing changed: an `AF-REPORT-*` code with its arguments, or
    /// nothing open (`AF-EDIT-007`).
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// What [`crate::Core::write`] gave: the open document as SACM 2.3 XMI,
/// checked to read back as the document (plan decision S1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum WriteResult {
    /// The document at `revision`, written. It is not saved until the shell
    /// has put it somewhere and said so (`mark_saved`).
    #[serde(rename_all = "camelCase")]
    Written { revision: u32, xmi: String },
    /// Nothing was written. `code` is an `AF-SAVE-*` code: nothing is open
    /// (`AF-SAVE-001`), libSACM refused to write the document
    /// (`AF-SAVE-002`), or what it wrote does not read back as the document
    /// (`AF-SAVE-003`).
    Refused { code: String },
}

/// What importing the GSN Metamodel file open read-only shows first (GSN
/// Metamodel files plan, GF-2, GM5): what refuses it, and each choice and
/// away context, listed as confirmation of how each is carried. The user
/// decides nothing: each Context is carried as the editor writes one (W5),
/// as the maintainer decided on 13 December 2026.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ImportQuestions {
    /// `refused`: what refuses the file before it is made; not empty, it is
    /// not imported. Empty, the import may still refuse for what is found
    /// making the case (`ImportResult::Refused`).
    #[serde(rename_all = "camelCase")]
    Asked {
        refused: Vec<ImportRefusal>,
        listed: Vec<ImportItem>,
    },
    /// Nothing to import: no file is open, or the one open is no GSN
    /// Metamodel file (`AF-IMPORT-007`).
    Refused { code: String },
}

/// A choice or an away context of a GSN Metamodel file, which have no SACM
/// 2.3 class, carried as PT10 and MX7 say (GM5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ImportItem {
    /// Its `xmi:id`, the identifier it is drawn with (T1).
    pub id: String,
    pub class: ImportClass,
    /// Its name (T2) and statement (T3) as the diagram draws them, each with
    /// its `lang`.
    pub name: Option<String>,
    pub name_language: Option<String>,
    pub statement: Option<String>,
    pub statement_language: Option<String>,
    /// What an away context cites, its `citedElement`: after the import it
    /// is drawn with that Context's identifier and text (R25). Null for a
    /// choice, or one that cites nothing (which refuses the import).
    pub cites: Option<String>,
}

/// The GSN class of an [`ImportItem`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ImportClass {
    Choice,
    AwayContext,
}

/// One reason a GSN Metamodel file is not imported: an `AF-IMPORT-*` code,
/// the element or line it is about (empty for the document's own content),
/// and, for some codes, what of it: an attribute, a child, or another code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ImportRefusal {
    pub code: String,
    pub element: String,
    pub detail: Option<String>,
}

/// What [`crate::Core::import_gsn_metamodel`] gave: the SACM 2.3 case, as
/// XMI read back strictly as the document made, for the shell to write to a
/// new file the user names and open; or why not. The file open is never
/// changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ImportResult {
    Written { xmi: String },
    Refused { refusals: Vec<ImportRefusal> },
}

/// What File ▸ Import GSN Metamodel File… gave, as a shell answers it
/// (GF-2): the new case, written to the file the user named (or downloaded)
/// and opened in place of the file read-only; why not, the file open
/// unchanged and no file written; or nothing, the user having cancelled the
/// save dialog.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ImportOpened {
    Imported { file: OpenedFile },
    Refused { refusals: Vec<ImportRefusal> },
    Cancelled,
}

/// What File ▸ Save or Save As… gave, as a shell answers it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum SaveResult {
    /// The document at `revision` is saved, as the file `name`.
    #[serde(rename_all = "camelCase")]
    Saved {
        revision: u32,
        name: String,
        /// The document parts of the case's `href`s that a save to another
        /// folder rewrote so that each names the same file from there
        /// (module files plan SF8), which the save's confirmation lists;
        /// absent when none was.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        relinked: Option<Vec<Relinked>>,
        /// File ▸ Save's second file (SG5 of the agent save plan): how the
        /// review's report fared once the case was saved, saved, refused
        /// or its dialog cancelled; absent when the review had nothing to
        /// save. The case is saved whatever it says: the two files are not
        /// one transaction.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        review: Option<Box<SaveResult>>,
    },
    /// Nothing was saved, and the file on disk is as it was. `code` is an
    /// `AF-SAVE-*` code: those of [`WriteResult`], the file changed on disk
    /// since it was opened or saved (`AF-SAVE-004`) or not read to tell
    /// (`AF-SAVE-015`), the system refused to write it (`AF-SAVE-005`), or the document changed while it was
    /// being saved (`AF-SAVE-006`); and of a save to another folder (SF8): a file
    /// the case cites by a relative `href` is not there to be named from the
    /// new folder (`AF-SAVE-008`), cannot be named from it (`AF-SAVE-009`),
    /// is reached through a link to another computer (`AF-SAVE-017`),
    /// is the file chosen (`AF-SAVE-010`), a proposal is open
    /// (`AF-SAVE-011`), the file chosen is a link to one in another folder
    /// (`AF-SAVE-016`), or a proxy or an expression, which no edit
    /// rewrites, names it too (`AF-SAVE-012`).
    Refused {
        code: String,
        /// The `href`'s document part the refusal is about, for those of a
        /// save to another folder.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        document: Option<String>,
    },
    /// The user cancelled the save dialog.
    Cancelled,
}

/// One document part of the case's `href`s that a save to another folder
/// rewrote (module files plan SF8): `from` as it was written, `to` naming
/// the same file from the new folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Relinked {
    pub from: String,
    pub to: String,
}

/// What the core gave when the shell asked to keep a recovery copy (plan
/// decisions R1 to R3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum RecoveryCopy {
    /// The copy of the document at `revision`, which has changes that are
    /// not saved: the bytes the shell keeps, as they are.
    #[serde(rename_all = "camelCase")]
    Keep { revision: u32, copy: String },
    /// The document at `revision` is in its saved state: any copy of it goes.
    #[serde(rename_all = "camelCase")]
    Remove { revision: u32 },
    /// No copy was made. `code` is `AF-RECOVER-001` when nothing is open, or
    /// `AF-RECOVER-004` when the document could not be written, or
    /// `AF-RECOVER-005` when the copy would be larger than is read (SD14),
    /// or `AF-RECOVER-006` when the copy found for a read-only file holds
    /// changes to a case and is left as it is (GF-1).
    Refused { code: String },
}

/// What a recovery copy found beside the file just opened is.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum FoundRecovery {
    /// A copy that can be restored: of the file `name`, written at
    /// `written_at` (milliseconds since 1970). `base_matches` is whether the
    /// file holds what it held when the copy's changes began (R6).
    #[serde(rename_all = "camelCase")]
    Found {
        name: String,
        written_at: f64,
        base_matches: bool,
        /// How many review findings it carries (FI12).
        findings: u32,
        /// How many review proposals it carries (PP11).
        proposals: u32,
        /// How many passes it carries as having found nothing (PK8), and
        /// nodes challenged with nothing found (CR6 of the challenge round).
        marks: u32,
        /// How many review requests it carries (DL16).
        requests: u32,
        /// How many decisions on reports a change affects it carries (#1489).
        decisions: u32,
        /// And how many of agents' suggestions on them (WC11).
        suggestions: u32,
        /// The copy holds a review alone, no SACM, made while a GSN
        /// Metamodel file of this name was open read-only (GF-1), and the
        /// file open holds other content: restored, its findings go on this
        /// file's elements of the same ids, which may be other claims, and
        /// the document is left as it is (#1027).
        review_of_other_file: bool,
    },
    /// A copy that cannot be read (R7): not a recovery copy this version
    /// reads (`AF-RECOVER-002`), SACM a strict read refuses
    /// (`AF-RECOVER-003`), larger than is read (`AF-RECOVER-005`, SD14), or
    /// not a file that can be read at all (`AF-RECOVER-008`), each set aside,
    /// where Discard deletes one of the first three (#1783);
    /// not read now, held open by another program or its access refused for
    /// a moment (`AF-RECOVER-007`), left in place to be offered again (I5);
    /// not known to be all, as where they are could not be listed
    /// (`AF-RECOVER-010`); of another window or tab at work, whose it is
    /// (`AF-RECOVER-011`, #1828); `AF-RECOVER-001` when nothing is open. On the
    /// desktop also what is beside the file behind a link to another computer,
    /// which is not followed, and so not used: its copies (`AF-RECOVER-013`),
    /// or its review's report (`AF-REPORT-020`), each said once.
    Unreadable { code: String },
}

/// What the shell did when the page asked it to keep a recovery copy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum KeepResult {
    /// The copy is written.
    Kept,
    /// The copy is written, aside from another copy of the file: a window
    /// open on it too, or an earlier session, has unsaved work there, which
    /// is left as it is (#1062, #1828), which the status says, once while
    /// the file is open (#1088).
    SetAside,
    /// There are no changes that are not saved: the copy is removed, or there
    /// was none.
    Removed,
    /// As `Kept` or `Removed`, and a copy of changes to the file `name` that
    /// were saved, undone or given up could not be deleted (#1795): said
    /// once, tried again at each keep, and offered when the file is opened in
    /// a later run if it is there still. The desktop's alone.
    NotRemoved { name: String },
    /// Nothing was done: the document is no longer at the revision asked
    /// for, or a copy found on open is still to be decided (R5).
    Skipped,
    /// No copy could be written (`AF-RECOVER-004`, R8), or its folder beside
    /// the file is behind a link to another computer, which is not followed
    /// (`AF-RECOVER-013`, the desktop's alone), or the core made
    /// none.
    Refused { code: String },
}
