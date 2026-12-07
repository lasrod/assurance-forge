//! A pattern package removed from a case (pattern templates plan, TP14 and
//! T5; W82 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! The copy of a pattern a use made (W80, R35) is read only: no edit
//! changes what it holds (AF-EDIT-103). It is removed whole, and only when
//! no element outside it names one of its elements by `abstractForm`, as
//! W54's AF-EDIT-051 refuses clearing the mark of an element so named: an
//! instance's `abstractForm` would otherwise name nothing (SACM 2.3 §8.2).

use std::collections::HashSet;

use sacm::edit::{self, BatchError, BatchMutation, DeleteElement, EditError, PackageDeletePolicy};
use sacm::model::{Document, ReferenceEnd, SacmElement};

use super::{AddError, Refusal};

/// W82: whether the pattern package `package` of a case can be removed: it
/// is one (R35), no element outside it names one of its elements as its
/// `abstractForm` (an instance, R36), nothing else outside it refers to it
/// or into it, it holds no link to an element of another file and no
/// content libSACM keeps without reading it (as W59 refuses a module
/// holding them: they would be lost unseen), and no XMI metadata names it
/// or what it holds. The removal is also planned, without changing the
/// document, so that a reference libSACM refuses it for is said here as
/// the command would say it.
///
/// # Errors
///
/// [`Refusal::NotAPatternPackage`], [`Refusal::PatternInUse`],
/// [`Refusal::ModuleReferredTo`], [`Refusal::PatternHoldsUnread`] or
/// [`Refusal::NamedByMetadata`].
pub fn pattern_removal(document: &Document, package: &str) -> Result<(), Refusal> {
    let element = document.get(package).ok_or(Refusal::NotAPatternPackage)?;
    if af_terms::scope::pattern_package_of(document, element)
        .is_none_or(|outermost| outermost.id() != element.id())
    {
        return Err(Refusal::NotAPatternPackage);
    }
    let held: Vec<SacmElement<'_>> = std::iter::once(element)
        .chain(element.descendants().map(|(held, _)| held))
        .collect();
    let inside: HashSet<&str> = held.iter().map(|each| each.id().as_str()).collect();
    // Each reference from outside: its end, and whether its holder is
    // concrete. Only a concrete element naming one by `abstractForm` is an
    // instance (R36), which Element Properties shows as one; any other
    // reference is refused as a module's is.
    let outside: Vec<(ReferenceEnd, bool)> = inside
        .iter()
        .flat_map(|id| document.referrers(*id))
        .filter(|referrer| !inside.contains(referrer.holder().id().as_str()))
        .map(|referrer| (referrer.end(), !referrer.holder().is_abstract()))
        .collect();
    if outside.contains(&(ReferenceEnd::AbstractForm, true)) {
        return Err(Refusal::PatternInUse);
    }
    if !outside.is_empty() {
        return Err(Refusal::ModuleReferredTo);
    }
    if held
        .iter()
        .any(|each| !each.proxies().is_empty() || each.has_preserved_content())
    {
        return Err(Refusal::PatternHoldsUnread);
    }
    match edit::check(document, &removal(package).into()) {
        Err(EditError::PartReference { .. }) => Err(Refusal::ModuleReferredTo),
        Err(EditError::MetadataReference { .. }) => Err(Refusal::NamedByMetadata),
        // Any other refusal is a fault in these rules: the command says it.
        _ => Ok(()),
    }
}

/// The `DeleteElement` that removes the package `package` with all it holds.
fn removal(package: &str) -> DeleteElement {
    DeleteElement::new(package).with_package_policy(PackageDeletePolicy::DeleteRecursively)
}

/// W82: removes the pattern package `package`, which [`pattern_removal`]
/// allows, whole: one `DeleteElement` of it with all it holds, one batch.
///
/// # Errors
///
/// What [`pattern_removal`] refuses; [`AddError::Edit`] when libSACM
/// refuses it, which is a fault in these rules. The document is then
/// unchanged.
pub fn remove_pattern(document: &mut Document, package: &str) -> Result<BatchMutation, AddError> {
    pattern_removal(document, package).map_err(AddError::Refused)?;
    let operation = removal(package);
    edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)
}
