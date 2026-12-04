//! Renumbering nodes that share one identifier (W38 in
//! `docs/standards/sacm-gsn-mapping.md`; F5 of
//! `docs/roadmap/milestone-2-repair.md`).
//!
//! [`renumbering`] answers the identifiers a repair of AF-GSN-009 would give,
//! which the problem shows; [`renumber`] gives them, as one
//! `sacm::edit::batch`: the first node keeps the identifier, and each other
//! is given the next of its own prefix, by W15. Both work from one plan, so
//! what the problem offers is what the edit makes, refusals included.

use sacm::edit::{self, BatchError, BatchMutation};
use sacm::model::Document;

use super::{AddError, Identifiers, Refusal, identifier_operation};
use crate::ElementKind;
use crate::view::{NodeKind, View};

/// What a renumbering made.
#[derive(Clone, Debug)]
pub struct Renumbered {
    /// What libSACM changed.
    pub mutation: BatchMutation,
}

/// The identifiers renumbering `nodes` would give, where `nodes` are the
/// nodes AF-GSN-009 reports and `view` is the view of `document` as it is:
/// each node but the first, with its new identifier.
///
/// # Errors
///
/// [`Refusal::NothingToRenumber`] unless `nodes` are, each once and in the
/// view's order, every node the view draws with one identifier, at least
/// two; and what W15 refuses for an identifier, such as
/// [`Refusal::TextIsExpression`].
pub fn renumbering(
    document: &Document,
    view: &View,
    nodes: &[String],
) -> Result<Vec<(String, String)>, Refusal> {
    plan(document, view, nodes).map(|given| {
        given
            .into_iter()
            .map(|(id, identifier, _)| (id, identifier))
            .collect()
    })
}

/// Gives each node but the first of `nodes` the identifier [`renumbering`]
/// says (W38).
///
/// # Errors
///
/// What [`renumbering`] refuses, as [`AddError::Refused`];
/// [`AddError::Edit`] when libSACM refused an operation. The document is
/// then unchanged.
pub fn renumber(
    document: &mut Document,
    view: &View,
    nodes: &[String],
) -> Result<Renumbered, AddError> {
    let given = plan(document, view, nodes).map_err(AddError::Refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for (_, _, operation) in given {
            tx.apply(operation)?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Renumbered { mutation })
}

/// Each node but the first, its new identifier, and the W15 operation that
/// gives it.
fn plan(
    document: &Document,
    view: &View,
    nodes: &[String],
) -> Result<Vec<(String, String, edit::Operation)>, Refusal> {
    let first = nodes
        .first()
        .and_then(|id| view.nodes.iter().find(|node| node.id == *id))
        .ok_or(Refusal::NothingToRenumber)?;
    // Exactly the nodes that share it, as AF-GSN-009 names them: a node
    // given twice, or one left out, would keep the problem or renumber the
    // node that keeps the identifier.
    let sharing: Vec<&str> = view
        .nodes
        .iter()
        .filter(|node| {
            node.kind != NodeKind::Neutral
                && node.away.is_none()
                && node.identifier == first.identifier
        })
        .map(|node| node.id.as_str())
        .collect();
    if sharing.len() < 2 || sharing != nodes.iter().map(String::as_str).collect::<Vec<_>>() {
        return Err(Refusal::NothingToRenumber);
    }
    let mut identifiers = Identifiers::of(document, view);
    let mut given = Vec::new();
    for id in &sharing[1..] {
        let node = view
            .nodes
            .iter()
            .find(|node| node.id == *id)
            .ok_or(Refusal::NothingToRenumber)?;
        let identifier = identifiers.next_prefixed(&prefix(&node.identifier, node.kind));
        let element = document.get(*id).ok_or(Refusal::NothingToRenumber)?;
        // W15's own checks, so a refusal is known before it is offered.
        let operation = match identifier_operation(document, view, element, &identifier) {
            Ok(Some(operation)) => operation,
            Ok(None) => return Err(Refusal::NothingToRenumber),
            Err(AddError::Refused(refusal)) => return Err(refusal),
            Err(AddError::Edit(_)) => return Err(Refusal::Entangled),
        };
        given.push(((*id).to_owned(), identifier, operation));
    }
    Ok(given)
}

/// The prefix a node is renumbered under: its identifier, without the space
/// around it (as W15 sets one) and without the digits it ends in; or its
/// kind's (W10) when it ends in none or is only digits.
fn prefix(identifier: &str, kind: NodeKind) -> String {
    let identifier = identifier.trim();
    let stem = identifier.trim_end_matches(|character: char| character.is_ascii_digit());
    if !stem.is_empty() && stem.len() < identifier.len() {
        return stem.to_owned();
    }
    let kind = match kind {
        NodeKind::Strategy => ElementKind::Strategy,
        NodeKind::Solution => ElementKind::Solution,
        NodeKind::Context => ElementKind::Context,
        NodeKind::Assumption => ElementKind::Assumption,
        NodeKind::Justification => ElementKind::Justification,
        NodeKind::Goal | NodeKind::Neutral => ElementKind::Goal,
    };
    kind.identifier_prefix().to_owned()
}
