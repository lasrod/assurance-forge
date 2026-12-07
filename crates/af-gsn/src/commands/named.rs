//! Whether something the diagram never shows names what a command would
//! delete, so that libSACM would refuse the delete (issues #799, #802).
//!
//! libSACM refuses to delete an element while XMI metadata outside it names
//! an id it holds (an `xmi:Add`'s `addition`, an `xmi:Difference`'s
//! `container`, an `xmi:Replace`'s `replacement`), or while a reference
//! names its name or a text of it (LIB-EDIT-026, SACM-REF-001): either would
//! be left naming nothing. It refuses a text set that drops values on the
//! same ground: a `SetContent` keeps the values' ids by position, so the
//! ids of the values beyond its new length go. A command that deletes, or
//! shortens a text, asks here first, with what its batch deletes or sets,
//! so that what its menu offers is what it makes; the metadata is never
//! scrubbed, which would change the file unseen.

use std::cell::RefCell;
use std::collections::HashMap;

use sacm::edit::{
    self, CrossPackageReferencePolicy, DeleteElement, EditError, Operation, PackageDeletePolicy,
    ReferenceDeletePolicy,
};
use sacm::model::{Document, ElementId};

use super::Refusal;

/// What names an element, or what it holds, from outside it, that libSACM
/// refuses its delete for whatever the references to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// Nothing does: only references, which the command deals with.
    Not,
    /// XMI metadata does (`EditError::MetadataReference`).
    ByMetadata,
    /// A reference names its name or a text of it
    /// (`EditError::PartReference`).
    ByPart,
}

/// What names the element `id`, or what it holds, from outside it: the
/// delete of it with what it holds asked of libSACM, without changing the
/// document, with every reference to them scrubbed, so that only XMI
/// metadata or a reference to a part refuses it. An element not in the
/// document is named by nothing.
///
/// Public for af-registers, whose removal of a `Resource` asks it (W52,
/// #802).
pub fn named(document: &Document, id: &ElementId) -> Named {
    if !document.contains(id.as_str()) {
        return Named::Not;
    }
    let delete = DeleteElement::new(id.clone())
        .with_package_policy(PackageDeletePolicy::DeleteRecursively)
        .with_reference_policy(ReferenceDeletePolicy::ScrubReferences)
        .with_cross_package_policy(CrossPackageReferencePolicy::ApplyReferencePolicy);
    asked(document, &delete.into())
}

/// What libSACM says names an id `operation` frees: the operation asked of
/// it, without changing the document. Only XMI metadata and a reference to
/// a part are answered here; any other refusal is the command's to say.
fn asked(document: &Document, operation: &Operation) -> Named {
    match edit::check(document, operation) {
        Err(EditError::MetadataReference { .. }) => Named::ByMetadata,
        Err(EditError::PartReference { .. }) => Named::ByPart,
        _ => Named::Not,
    }
}

/// Refuses a change whose batch deletes the elements `deleted`, with what
/// each holds, when something the diagram never shows names one of them
/// from outside it: [`Refusal::NamedByMetadata`] for XMI metadata,
/// [`Refusal::Entangled`] for a reference to its name or a text (W19).
///
/// Each element is asked alone, so metadata held by another element the
/// change also deletes refuses it too, though the batch might delete that
/// one first: such a file is not changed rather than changed in an order
/// that happens to work. Metadata is rare, and an element of a file the
/// editor made holds none.
///
/// # Errors
///
/// [`Refusal::NamedByMetadata`] or [`Refusal::Entangled`], for the first
/// element of `deleted` named.
pub(crate) fn unnamed<'a>(
    document: &Document,
    deleted: impl IntoIterator<Item = &'a ElementId>,
) -> Result<(), Refusal> {
    deleted
        .into_iter()
        .try_for_each(|id| refusal(named(document, id)))
}

/// Refuses a change whose batch makes `operations`, each asked of the
/// document as it is, when something the diagram never shows names an id
/// one of them frees: the element of a `DeleteElement`, with what it
/// holds, as [`unnamed`] asks it, and the values a `SetContent` drops
/// (#802). A text set that drops no value frees nothing, and the other
/// operations free nothing asked of here.
///
/// # Errors
///
/// [`Refusal::NamedByMetadata`] or [`Refusal::Entangled`], for the first
/// operation of `operations` refused.
pub(crate) fn unfreed<'o>(
    document: &Document,
    operations: impl IntoIterator<Item = &'o Operation>,
) -> Result<(), Refusal> {
    operations
        .into_iter()
        .try_for_each(|operation| match operation {
            Operation::DeleteElement(delete) => refusal(named(document, delete.element())),
            Operation::SetContent(_) => refusal(asked(document, operation)),
            _ => Ok(()),
        })
}

/// What a command whose batch deletes an element `named`, or drops a value
/// it names, says.
fn refusal(named: Named) -> Result<(), Refusal> {
    match named {
        Named::Not => Ok(()),
        Named::ByMetadata => Err(Refusal::NamedByMetadata),
        Named::ByPart => Err(Refusal::Entangled),
    }
}

/// The elements the `DeleteElement`s of `operations` delete, in order.
pub(crate) fn deleted_by<'o>(
    operations: impl IntoIterator<Item = &'o Operation>,
) -> impl Iterator<Item = &'o ElementId> {
    operations
        .into_iter()
        .filter_map(|operation| match operation {
            Operation::DeleteElement(delete) => Some(delete.element()),
            _ => None,
        })
}

/// [`unnamed`] for a menu that asks it of many places, each element asked
/// of libSACM once: what a move or a connection deletes is mostly the
/// same line wherever it goes.
pub(crate) struct Names<'d> {
    document: &'d Document,
    known: RefCell<HashMap<ElementId, Named>>,
}

impl<'d> Names<'d> {
    pub(crate) fn new(document: &'d Document) -> Self {
        Self {
            document,
            known: RefCell::new(HashMap::new()),
        }
    }

    /// [`unnamed`], each element's answer kept.
    ///
    /// # Errors
    ///
    /// As [`unnamed`].
    pub(crate) fn unnamed<'a>(
        &self,
        deleted: impl IntoIterator<Item = &'a ElementId>,
    ) -> Result<(), Refusal> {
        for id in deleted {
            let known = self.known.borrow().get(id).copied();
            let answer = known.unwrap_or_else(|| {
                let answer = named(self.document, id);
                self.known.borrow_mut().insert(id.clone(), answer);
                answer
            });
            refusal(answer)?;
        }
        Ok(())
    }
}
