//! A pattern package removed from a case (pattern templates plan, TP14 and
//! T5; W82 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! The copy of a pattern a use made (W80, R35) is read only: no edit
//! changes what it holds (AF-EDIT-103). It is removed whole, and only when
//! no element outside it names one of its elements by `abstractForm`, as
//! W54's AF-EDIT-051 refuses clearing the mark of an element so named: an
//! instance's `abstractForm` would otherwise name nothing (SACM 2.3 §8.2).
//! A Goal of the case that stands for the copy's uninstantiated top (TP10,
//! W81) is the exception, decided by the user on 8 December 2026 (#880,
//! option b): it does not keep the copy, and its `abstractForm` is cleared
//! in the batch that removes it, so one undo brings both back.

use std::collections::HashSet;

use sacm::edit::{
    self, BatchError, BatchMutation, DeleteElement, EditError, PackageDeletePolicy,
    ReferenceDeletePolicy, SetReferences,
};
use sacm::model::{Document, ElementId, ElementKind as SacmKind, ReferenceEnd, SacmElement};

use super::{AddError, Refusal};
use crate::view::NodeKind;

/// W82: whether the pattern package `package` of a case can be removed: it
/// is one (R35), no element outside it names one of its elements as its
/// `abstractForm` (an instance, R36) but a Goal that stands for its
/// uninstantiated top (#880), nothing else outside it refers to it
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
    unlinked(document, package).map(drop)
}

/// What [`pattern_removal`] checks, and the Goals of the case that stand
/// for the package's top, whose `abstractForm` the removal clears, by id.
fn unlinked(document: &Document, package: &str) -> Result<Vec<ElementId>, Refusal> {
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
    // Each reference from outside. Only a concrete element naming one by
    // `abstractForm` is an instance (R36), which Element Properties shows as
    // one; any other reference is refused as a module's is. A Goal standing
    // for the top is unlinked, not counted (#880).
    let mut top: Option<Option<String>> = None;
    let mut unlinked: Vec<ElementId> = Vec::new();
    let (mut instance, mut other) = (false, false);
    for each in &held {
        for referrer in document.referrers(each.id()) {
            let holder = referrer.holder();
            if inside.contains(holder.id().as_str()) {
                continue;
            }
            if referrer.end() != ReferenceEnd::AbstractForm || holder.is_abstract() {
                other = true;
                continue;
            }
            let top = top.get_or_insert_with(|| top_of(document, package));
            if top.as_deref() == Some(each.id().as_str()) && stands_for_top(document, holder) {
                unlinked.push(holder.id().clone());
            } else {
                instance = true;
            }
        }
    }
    if instance {
        return Err(Refusal::PatternInUse);
    }
    if other {
        return Err(Refusal::ModuleReferredTo);
    }
    if held
        .iter()
        .any(|each| !each.proxies().is_empty() || each.has_preserved_content())
    {
        return Err(Refusal::PatternHoldsUnread);
    }
    unlinked.sort();
    unlinked.dedup();
    // The Goals' `abstractForm` goes in the same batch: planned alone, the
    // delete takes it off their end, as clearing it first would.
    let planned = if unlinked.is_empty() {
        removal(package)
    } else {
        removal(package).with_reference_policy(ReferenceDeletePolicy::ScrubReferences)
    };
    match edit::check(document, &planned.into()) {
        Err(EditError::PartReference { .. }) => Err(Refusal::ModuleReferredTo),
        Err(EditError::MetadataReference { .. }) => Err(Refusal::NamedByMetadata),
        // Any other refusal is a fault in these rules: the command says it.
        _ => Ok(unlinked),
    }
}

/// The SACM id of the top of the pattern package `package`, as a use reads
/// a pattern's (W81): the one node no support or context line reaches, a
/// Goal, and uninstantiated. `None` for any other shape.
fn top_of(document: &Document, package: &str) -> Option<String> {
    let view = crate::view::pattern_view(document, package, af_terms::text::DEFAULT_LANGUAGE)?;
    match crate::parameters::tops(&view).as_slice() {
        [top]
            if view
                .nodes
                .iter()
                .any(|node| node.id == *top && node.kind == NodeKind::Goal)
                && document.get(top).is_some_and(SacmElement::is_abstract) =>
        {
            Some(top.clone())
        }
        _ => None,
    }
}

/// Whether `holder`, which names the top of a pattern package by
/// `abstractForm`, is a Goal of the case standing for it (TP10, W81): a
/// concrete `Claim`, no citation, in no pattern package.
fn stands_for_top(document: &Document, holder: SacmElement<'_>) -> bool {
    holder.kind() == SacmKind::Claim
        && !holder.is_abstract()
        && !holder.is_citation()
        && af_terms::scope::pattern_package_of(document, holder).is_none()
}

/// The `DeleteElement` that removes the package `package` with all it holds.
fn removal(package: &str) -> DeleteElement {
    DeleteElement::new(package).with_package_policy(PackageDeletePolicy::DeleteRecursively)
}

/// W82: removes the pattern package `package`, which [`pattern_removal`]
/// allows, whole, in one batch: the `abstractForm` of each Goal that stands
/// for its top cleared (`SetReferences`, #880), then one `DeleteElement` of
/// it with all it holds.
///
/// # Errors
///
/// What [`pattern_removal`] refuses; [`AddError::Edit`] when libSACM
/// refuses it, which is a fault in these rules. The document is then
/// unchanged.
pub fn remove_pattern(document: &mut Document, package: &str) -> Result<BatchMutation, AddError> {
    let unlinked = unlinked(document, package).map_err(AddError::Refused)?;
    let operation = removal(package);
    edit::batch(document, |tx| -> Result<(), BatchError> {
        for goal in unlinked {
            tx.apply(SetReferences::clear(goal, ReferenceEnd::AbstractForm))?;
        }
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)
}
