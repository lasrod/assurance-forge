//! The codes the core refuses with, and a refused edit's answer.

use crate::contract::{EditResult, WriteResult};

/// AF-EDIT-007: nothing is open.
pub(crate) const NOTHING_OPEN: &str = "AF-EDIT-007";

/// AF-EDIT-008: there is nothing to undo, or nothing to redo.
pub(crate) const NOTHING_TO_DO: &str = "AF-EDIT-008";

/// AF-EDIT-009: the document changed after the add menu, or the removal
/// shown, was made.
pub(crate) const OUT_OF_DATE: &str = "AF-EDIT-009";

/// AF-EDIT-010: libSACM refused the operations the writing rules made.
pub(crate) const NOT_MADE: &str = "AF-EDIT-010";

/// AF-EDIT-088: the architecture view is shown, and nothing is added in it
/// (CA13).
pub(crate) const ARCHITECTURE_READ_ONLY: &str = "AF-EDIT-088";

/// AF-EDIT-045: a text given holds a character a SACM file cannot hold (XML
/// 1.0 cannot represent it, as U+0001 or U+FFFF), which libSACM refuses.
const UNREPRESENTABLE: &str = "AF-EDIT-045";

/// The refusal of operations libSACM refused: AF-EDIT-045 for a text a file
/// cannot hold, which the user typed; AF-EDIT-010, a fault in the rules, for
/// any other.
pub(crate) fn not_made(error: &sacm::edit::BatchError) -> EditResult {
    refused(edit_code(error))
}

/// The code of an operation libSACM refused: a character a file cannot
/// hold, or a fault in the rules.
pub(crate) fn edit_code(error: &sacm::edit::BatchError) -> &'static str {
    match error.error() {
        sacm::edit::EditError::UnrepresentableCharacter { .. } => UNREPRESENTABLE,
        _ => NOT_MADE,
    }
}

/// AF-NEW-001: a new case could not be made (W51): a name the interface
/// gave holds a character a file cannot, or the document did not write and
/// read back. A fault, not something the user did.
pub(crate) const NEW_CASE_NOT_MADE: &str = "AF-NEW-001";

/// AF-SAVE-001: nothing is open to save.
pub(crate) const SAVE_NOTHING_OPEN: &str = "AF-SAVE-001";

/// A review report is not opened: a proposal is open and cannot be closed
/// (RR6).
pub(crate) const REVIEW_NOT_REPLACED: &str = "AF-REPORT-008";

/// The review changed while it was being saved: nothing was marked saved.
pub const REVIEW_CHANGED_MEANWHILE: &str = "AF-REPORT-009";

/// The report written did not read back: nothing was written (S1).
pub(crate) const REVIEW_NOT_WRITTEN: &str = "AF-REPORT-010";

/// AF-EXPORT-001: nothing is open to export, or the fonts it is drawn with
/// have not been handed in.
pub(crate) const EXPORT_NOTHING_OPEN: &str = "AF-EXPORT-001";

/// AF-EXPORT-002: a proposal is shown, and an export draws the case.
pub(crate) const EXPORT_PROPOSAL_SHOWN: &str = "AF-EXPORT-002";

/// AF-EXPORT-004: every module was asked of a case that has none.
/// AF-EXPORT-003 and AF-EXPORT-006 are `af_export::Refusal::code`'s.
pub(crate) const EXPORT_NO_MODULES: &str = "AF-EXPORT-004";

/// AF-EXPORT-009: the diagram was asked to be split at a node it cannot be
/// cut at: not a goal or strategy another node supports, or not in the
/// diagram shown (X2, DX7).
pub(crate) const EXPORT_NOT_A_CUT: &str = "AF-EXPORT-009";

/// AF-EXPORT-010: a split was asked of every module: only the diagram
/// shown is split.
pub(crate) const EXPORT_SPLIT_MODULES: &str = "AF-EXPORT-010";

/// AF-SAVE-002: libSACM refused to write the document.
pub(crate) const SAVE_NOT_WRITTEN: &str = "AF-SAVE-002";

/// AF-SAVE-003: what was written does not read back as the document.
pub(crate) const SAVE_NOT_READ_BACK: &str = "AF-SAVE-003";

/// AF-SAVE-008: a save to another folder is refused: a file the case cites
/// by a relative `href` is not there from its folder now, so the shell
/// cannot tell what to name it from the new one (module files plan SF8).
pub const SAVE_LINKED_NOT_THERE: &str = "AF-SAVE-008";

/// AF-SAVE-009: a save to another folder is refused: a relative `href`
/// cannot name the same file from the new folder (another drive).
pub const SAVE_LINKED_NOT_NAMED: &str = "AF-SAVE-009";

/// AF-SAVE-010: the file chosen is one the case cites: a linked file is
/// never written (SF5).
pub const SAVE_OVER_LINKED: &str = "AF-SAVE-010";

/// AF-SAVE-011: a save that rewrites the case's `href`s waits until no
/// proposal is open: the rewrite is a change to the case.
pub const SAVE_RELINK_IN_PROPOSAL: &str = "AF-SAVE-011";

/// AF-SAVE-012: a file a save to another folder would name anew is named
/// by an interface's proxy or an expression, which no edit rewrites (SF8).
pub const SAVE_LINKED_NOT_REWRITTEN: &str = "AF-SAVE-012";

/// AF-SAVE-017: a save to another folder is refused: a file the case cites by
/// a relative `href` is reached through a link to another computer, which is
/// not followed (#1823).
pub const SAVE_LINKED_NOT_FOLLOWED: &str = "AF-SAVE-017";

/// AF-RECOVER-001: nothing is open.
pub(crate) const RECOVER_NOTHING_OPEN: &str = "AF-RECOVER-001";

/// Nothing is open to review, or the catalogue built in is not there.
pub(crate) const REVIEW_UNAVAILABLE: &str = "AF-REVIEW-010";

/// AF-RECOVER-002: not a recovery copy this version reads.
pub(crate) const RECOVER_UNKNOWN: &str = "AF-RECOVER-002";

/// AF-RECOVER-003: the copy's SACM is refused by a strict read.
pub(crate) const RECOVER_NOT_SACM: &str = "AF-RECOVER-003";

/// AF-RECOVER-004: the copy could not be made.
pub(crate) const RECOVER_NOT_WRITTEN: &str = "AF-RECOVER-004";

/// AF-RECOVER-005: the copy is larger than [`crate::RECOVERY_BYTES_MAX`]: one found
/// is not read, and one that large is not kept (SD14).
pub const RECOVER_TOO_LARGE: &str = "AF-RECOVER-005";

/// AF-RECOVER-006: the copy holds changes to a case, and the file open is
/// read-only (GF-1), which takes none: not restored, and kept.
pub(crate) const RECOVER_INTO_READ_ONLY: &str = "AF-RECOVER-006";

/// AF-RECOVER-007: a copy is there but could not be read just now (held
/// open by another program, say): a shell says so and leaves it where it
/// is, to be offered again when its file is next opened (#1106). Said too of
/// one not to be read that could not be moved aside (#1748).
pub const RECOVER_NOT_READ: &str = "AF-RECOVER-007";

/// AF-RECOVER-008: a copy is there but no later read will read it either
/// (a folder under its name, say): set aside as one the core cannot read is
/// (R7, #1106).
pub const RECOVER_NOT_READABLE: &str = "AF-RECOVER-008";

/// AF-RECOVER-009: no copy of the changes is kept, as the file's own copy
/// from an earlier session is held open by another program and nothing may
/// be written over it; kept again once it is read and set aside (#1116).
pub const RECOVER_HELD: &str = "AF-RECOVER-009";

pub(crate) fn write_refused(code: &str) -> WriteResult {
    WriteResult::Refused {
        code: code.to_owned(),
    }
}

pub(crate) fn refused(code: &str) -> EditResult {
    EditResult::Refused {
        code: code.to_owned(),
    }
}

/// A glossary change refused: its `AF-TERM-*` code, or [`not_made`]'s when
/// libSACM refused the operations.
pub(crate) fn term_refused(error: &af_terms::edit::TermError) -> EditResult {
    match error {
        af_terms::edit::TermError::Refused(refusal) => refused(refusal.code()),
        af_terms::edit::TermError::Edit(error) => not_made(error),
    }
}
