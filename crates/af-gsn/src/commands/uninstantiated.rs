//! Setting the uninstantiated mark (W54 in
//! `docs/standards/sacm-gsn-mapping.md`): the inverse of R13.
//!
//! One `sacm::edit::batch`, asked for by the user from a node's menu: GSN's
//! uninstantiated decorator is SACM's `isAbstract` (the attribute table of
//! the mapping record), "to indicate whether an element is part of a pattern
//! or template" (SACM 2.3 §8.2).

use sacm::edit::{self, BatchError, SetFlag};
use sacm::model::{Document, Flag, ReferenceEnd};

use super::{AddError, Refusal, TextSet};
use crate::view::{EdgeKind, NodeKind, View};

/// W54: why the uninstantiated mark of the node `id` cannot be set to
/// `uninstantiated`, or `Ok` with whether that would change anything.
///
/// # Errors
///
/// [`Refusal::NotANode`]; [`Refusal::KindUnknown`] for a node drawn
/// neutral, which is no GSN element; when marking,
/// [`Refusal::PatternOnly`] in a case, which is not a pattern file (W65),
/// and [`Refusal::InstanceOfPattern`] for an element that names an
/// `abstractForm`; when clearing, [`Refusal::BallNeedsMark`] for an element
/// that records a ball of multiplicity or optionality (W55) on a support or
/// context line into it,
/// [`Refusal::ConstraintNeedsMark`] for an
/// element with an `ImplementationConstraint` and
/// [`Refusal::PatternOfInstance`] for one another element names as its
/// `abstractForm`.
pub fn uninstantiated_change(
    document: &Document,
    view: &View,
    id: &str,
    uninstantiated: bool,
) -> Result<bool, Refusal> {
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .ok_or(Refusal::NotANode)?;
    let element = document.get(id).ok_or(Refusal::NotANode)?;
    // Table 1:3-2: "any GSN element type". A neutral node is none the file
    // says (R1, R7, R11, R12).
    if node.kind == NodeKind::Neutral {
        return Err(Refusal::KindUnknown);
    }
    // W83: a choice is the diamond on its lines (Table 1:3-1), no element
    // a pattern leaves to instantiate (Table 1:3-2). Its mark is its ball's
    // (G5-Q1, W55): set with the ball and cleared with it. Marking is
    // offered only to repair a ball a file has on a choice it did not mark
    // (AF-GSN-012).
    if node.kind == NodeKind::Choice
        && !(uninstantiated
            && !element.is_abstract()
            && super::multiplicity::has_ball(element)
            && view
                .edges
                .iter()
                .any(|edge| edge.to == id && !edge.to_relationship && edge.multiplicity.is_some()))
    {
        return Err(Refusal::AtChoice);
    }
    // W74: not in a contract module, where the editor does not set it.
    if node.contract.is_some() {
        return Err(Refusal::InContractModule);
    }
    if element.is_abstract() == uninstantiated {
        return Ok(false);
    }
    // W65 (TP20): a case only clears the mark; it is set in a pattern file.
    if uninstantiated && !crate::pattern::is_pattern(document) {
        return Err(Refusal::PatternOnly);
    }
    // SACM 2.3 §8.2: `abstractForm` is given to a concrete element; one that
    // names it is an instance (SACM-ABS-001).
    if uninstantiated && element.abstract_form().is_some() {
        return Err(Refusal::InstanceOfPattern);
    }
    if !uninstantiated {
        // PT9: a ball stands for a class of instances, which the mark says
        // (W55). Before the constraint: a solid ball's label is one. A tag
        // no line reaches decorates nothing (AF-VIEW-016) and is the file's.
        let line = view.edges.iter().any(|edge| {
            edge.to == id
                && !edge.to_relationship
                && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
        });
        if line && super::multiplicity::has_ball(element) {
            return Err(Refusal::BallNeedsMark);
        }
        // §8.6: implementation constraints are only on an abstract element
        // (SACM-ABS-001).
        if element.implementation_constraints().next().is_some() {
            return Err(Refusal::ConstraintNeedsMark);
        }
        // §8.2: the abstract form of an element is abstract (SACM-ABS-001).
        if document
            .referrers(id)
            .iter()
            .any(|referrer| referrer.end() == ReferenceEnd::AbstractForm)
        {
            return Err(Refusal::PatternOfInstance);
        }
    }
    Ok(true)
}

/// W54: marks the node `id` uninstantiated, or clears the mark: `SetFlag`
/// of `isAbstract`.
///
/// # Errors
///
/// What [`uninstantiated_change`] refuses, as [`AddError::Refused`].
pub fn set_uninstantiated(
    document: &mut Document,
    view: &View,
    id: &str,
    uninstantiated: bool,
) -> Result<TextSet, AddError> {
    if !uninstantiated_change(document, view, id, uninstantiated).map_err(AddError::Refused)? {
        return Ok(TextSet::Unchanged);
    }
    let element = document
        .get(id)
        .ok_or(AddError::Refused(Refusal::NotANode))?
        .id()
        .clone();
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(SetFlag::new(element, Flag::IsAbstract, uninstantiated))?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}
