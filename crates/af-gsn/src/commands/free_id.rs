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
/// IDREF of XMI metadata names it; `None` when that cannot be told because
/// `id` is no id libSACM accepts (no `NCName`), which an operation given it
/// is refused for.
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
