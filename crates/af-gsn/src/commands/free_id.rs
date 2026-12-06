//! Whether an id Assurance Forge chooses itself is free (issue #778).
//!
//! libSACM checks an id the caller gives only against the ids in use
//! (`Document::is_id_in_use`): an id that only a dangling reference or XMI
//! metadata (an `xmi:Difference`'s `container`, an `xmi:Add`'s `addition`,
//! an `xmi:Replace`'s `replacement`) names is accepted, and that reference
//! or metadata then names the new element: what the file says changes
//! unseen. The ids libSACM generates skip such ids (LIB-COMPAT-026), but
//! its test of a free id is not public in sacm 0.5.3. A copy keeps an
//! element's id exactly when it is free in that sense, which `CopyElements`
//! documents: an `NCName` that no element, part, preserved content or XMI
//! metadata holds and that no reference names. So the test here asks
//! libSACM what a copy of an empty package with that id would be given,
//! without changing the document.

use sacm::edit::{self, CopyElements, CreateArgumentPackage};
use sacm::model::{Document, ElementId, LangString};

/// Whether `id` is free in `document`: no element, part, preserved content
/// or XMI metadata holds it, and no reference, typed or preserved, nor any
/// IDREF of XMI metadata names it. `None` when libSACM refuses the test:
/// for an `id` that is no `NCName`, which an operation given it is refused
/// for too. (A copy of a bare package as a root is refused for no reason
/// of the document's in sacm 0.5.3.)
pub(super) fn is_free(document: &Document, id: &str) -> Option<bool> {
    let mut probe = Document::new();
    edit::apply(
        &mut probe,
        CreateArgumentPackage::root(LangString::default()).with_id(id),
    )
    .ok()?;
    let copy = CopyElements::root(&probe, [id]).ok()?;
    let preview = edit::preview(document, &copy.into()).ok()?;
    Some(
        preview
            .mutation()
            .created_ids()
            .first()
            .map(ElementId::as_str)
            == Some(id),
    )
}

/// The first of `candidates` that is free ([`is_free`]) and that `refused`
/// does not refuse. `None` when libSACM cannot tell whether one is free,
/// or once more than `refusals` free candidates have been refused: the
/// caller counts what `refused` can refuse, such as the modules' names, so
/// that the search ends. The
/// candidates passed over as not free are finitely many, each held or named
/// by something in the document.
pub(super) fn first_free(
    document: &Document,
    candidates: impl IntoIterator<Item = String>,
    refused: impl Fn(&str) -> bool,
    refusals: usize,
) -> Option<String> {
    let mut passed = 0usize;
    for candidate in candidates {
        if !is_free(document, &candidate)? {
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
