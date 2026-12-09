//! Whether an id Assurance Forge chooses itself is free (issue #778).
//!
//! libSACM checks an id the caller gives only against the ids in use
//! (`Document::is_id_in_use`): an id that only a dangling reference or XMI
//! metadata (an `xmi:Difference`'s `container`, an `xmi:Add`'s `addition`,
//! an `xmi:Replace`'s `replacement`) names is accepted, and that reference
//! or metadata then names the new element: what the file says changes
//! unseen. The ids libSACM generates skip such ids (LIB-COMPAT-026), and
//! since sacm 0.6.0 it says whether an id is free in that sense
//! (`Document::is_id_free`, LIB-API-029), which this asks. Before 0.6.0 it
//! was asked by previewing a copy of an empty package with that id, which
//! keeps an id exactly when it is an `NCName` and free.

use sacm::model::Document;

/// Whether `id` is free in `document`: no element, part, preserved content
/// or XMI metadata holds it, and no reference, typed or preserved, nor any
/// IDREF of XMI metadata names it (`Document::is_id_free`). Its form is not
/// checked: an operation given an `id` that is no `NCName` is refused by
/// libSACM, as it was when this was asked of a copy.
fn is_free(document: &Document, id: &str) -> bool {
    document.is_id_free(id)
}

/// The first of `candidates` that is free ([`is_free`]) and that `refused`
/// does not refuse. `None` once more than `refusals` free candidates have
/// been refused: the caller counts what `refused` can refuse, such as the
/// modules' names, so that the search ends. The candidates passed over as
/// not free are finitely many, each held or named by something in the
/// document.
pub(super) fn first_free(
    document: &Document,
    candidates: impl IntoIterator<Item = String>,
    refused: impl Fn(&str) -> bool,
    refusals: usize,
) -> Option<String> {
    let mut passed = 0usize;
    for candidate in candidates {
        if !is_free(document, &candidate) {
            continue;
        }
        if !refused(&candidate) {
            return Some(candidate);
        }
        passed += 1;
        if passed > refusals {
            return None;
        }
    }
    None
}
