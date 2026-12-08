//! Defeat marked and cleared, from a node's and a line's menu (W87 and W88
//! in `docs/standards/sacm-gsn-mapping.md`; DF1, DF2, DF5, DF6 and DF8 of
//! the challenges plan, `docs/roadmap/milestone-2-challenges.md`): the
//! inverse of R7 and E5a.
//!
//! GSN v3 §1:6.2.4: "GSN defines a status that may be assigned to elements
//! and relationships: Defeated". SACM 2.3 holds it as the `defeated`
//! literal of `AssertionDeclaration` (§11.8), on a `Claim` and on an
//! `AssertedRelationship`. The declaration is one slot, which also tells a
//! Goal from an Assumption and a Justification and says whether a Goal is
//! undeveloped, so the declaration it replaces is kept in the tag
//! `assuranceForge.gsn.declaration` (DF1, DF2), and clearing the defeat
//! restores it. Each change is one `sacm::edit::batch`, one undo step.

use std::collections::{HashMap, HashSet};

use sacm::edit::{
    self, BatchError, CreateTaggedValue, DeleteElement, SetAssertionDeclaration, SetContent,
};
use sacm::model::{
    AbstractClass, AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, LangString,
    MultiLangString, SacmElement,
};

use super::challenge::Challenged;
use super::named::{unfreed, unnamed};
use super::{AddError, Refusal, TextSet};
use crate::view::{
    DECLARATION_KEY, EdgeKind, NodeKind, View, replaced_declaration,
    replaced_relationship_declaration,
};

/// W87, W88: why `at`, a node or one line of a relationship, cannot be
/// marked defeated (`defeated`) or have its defeat cleared, or `Ok` with
/// whether that would change anything.
///
/// # Errors
///
/// Marking: [`Refusal::NotANode`] for what the view does not draw as a node
/// or a line, a placeholder (R16) and an ACP's description (R17) among
/// them; [`Refusal::AwayRepeats`] for an away element, which shows the
/// cited element's defeat (DF7); [`Refusal::KindUnknown`] for a node or a
/// line drawn neutral; [`Refusal::AtChoice`] for a choice;
/// [`Refusal::NotDefeatable`] for a Strategy, a Solution, a Context, a
/// module, a contract or a reference to one (DF5; gap row 3);
/// [`Refusal::NotTheFirstLine`] for a line other than its relationship's
/// first (W29); and [`Refusal::NotChallenged`] for what no challenge
/// targets (DF6). Clearing: the first four, and
/// [`Refusal::DefeatUnrecorded`] when the element records no declaration
/// the defeat replaced. Either: [`Refusal::NamedByMetadata`] when XMI
/// metadata names a tag the change deletes, or a value of the tag that
/// marking drops (#799, #802).
pub fn defeat_change(
    document: &Document,
    view: &View,
    at: Challenged<'_>,
    defeated: bool,
) -> Result<bool, Refusal> {
    let element = defeatable(document, view, at, defeated)?;
    let declared = element.assertion_declaration();
    let is_defeated = declared == Some(AssertionDeclaration::Defeated);
    if is_defeated == defeated {
        return Ok(false);
    }
    let tags = declaration_tags(element);
    if defeated {
        // The declaration to keep: one the tag can hold, which is every
        // declaration a node or line drawn as a GSN kind may have.
        let keep = recorded(element, declared)?;
        // DF6: what a challenge targets, and nothing else.
        if !challenged(document, view, element.id().as_str()) {
            return Err(Refusal::NotChallenged);
        }
        // #799, #802: the tags the mark deletes or rewrites.
        unnamed(document, tags.get(1..).unwrap_or_default())?;
        if let Some(first) = tags.first() {
            unfreed(document, [&kept(first, keep)])?;
        }
    } else {
        // W88: the declaration restored is the tag's. With none, which a
        // file from another tool may give, it is not known (DF3).
        replaced(element).ok_or(Refusal::DefeatUnrecorded)?;
        unnamed(document, &tags)?;
    }
    Ok(true)
}

/// W87, W88: marks `at` defeated, keeping the declaration it replaces in
/// the tag `assuranceForge.gsn.declaration`, or clears the defeat,
/// restoring that declaration and removing the tag.
///
/// # Errors
///
/// What [`defeat_change`] refuses, as [`AddError::Refused`]; the document
/// is then unchanged.
pub fn set_defeated(
    document: &mut Document,
    view: &View,
    at: Challenged<'_>,
    defeated: bool,
) -> Result<TextSet, AddError> {
    if !defeat_change(document, view, at, defeated).map_err(AddError::Refused)? {
        return Ok(TextSet::Unchanged);
    }
    let element = defeatable(document, view, at, defeated).map_err(AddError::Refused)?;
    let id = element.id().clone();
    let tags = declaration_tags(element);
    let declaration = if defeated {
        recorded(element, element.assertion_declaration()).map_err(AddError::Refused)?
    } else {
        replaced(element).ok_or(AddError::Refused(Refusal::DefeatUnrecorded))?
    };
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        if defeated {
            match tags.split_first() {
                Some((first, rest)) => {
                    tx.apply(kept(first, declaration))?;
                    for tag in rest {
                        tx.apply(DeleteElement::new(tag.clone()))?;
                    }
                }
                None => {
                    tx.apply(CreateTaggedValue::new(
                        id.clone(),
                        LangString::new(DECLARATION_KEY),
                        LangString::new(declaration.as_str()),
                    ))?;
                }
            }
            tx.apply(SetAssertionDeclaration::new(
                id.clone(),
                AssertionDeclaration::Defeated,
            ))?;
        } else {
            for tag in &tags {
                tx.apply(DeleteElement::new(tag.clone()))?;
            }
            tx.apply(SetAssertionDeclaration::new(id.clone(), declaration))?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// DF5: the element `at` names, when it is one a defeat may be marked on or
/// cleared from: a node drawn as a Goal, an Assumption or a Justification
/// (a counter goal too), or the first line of a relationship drawn as
/// `SupportedBy`, `InContextOf` or a challenge. `defeated` is what is
/// asked for: a defeated Claim drawn neutral is already marked.
fn defeatable<'d>(
    document: &'d Document,
    view: &View,
    at: Challenged<'_>,
    defeated: bool,
) -> Result<SacmElement<'d>, Refusal> {
    match at {
        Challenged::Node(id) => {
            // An ACP's description (R17) is in `view.descriptions`, and a
            // placeholder (R16) is not drawn: neither is a node.
            let node = view
                .nodes
                .iter()
                .find(|node| node.id == id)
                .ok_or(Refusal::NotANode)?;
            // DF7: an away element shows the cited element's defeat, and is
            // not defeated on its own (`asCited`, SACM 2.3 §11.8).
            if node.away.is_some() {
                return Err(Refusal::AwayRepeats);
            }
            let element = document.get(id).ok_or(Refusal::NotANode)?;
            match node.kind {
                NodeKind::Goal | NodeKind::Assumption | NodeKind::Justification
                    if element.kind() == SacmKind::Claim =>
                {
                    Ok(element)
                }
                // W88: a defeated Claim drawn neutral has no record of what
                // it replaced (DF3, AF-VIEW-002); that is why it is not
                // cleared. Marked, it is as asked already.
                NodeKind::Neutral
                    if element.kind() == SacmKind::Claim
                        && !element.is_citation()
                        && element.assertion_declaration()
                            == Some(AssertionDeclaration::Defeated) =>
                {
                    if defeated {
                        Ok(element)
                    } else {
                        Err(Refusal::DefeatUnrecorded)
                    }
                }
                NodeKind::Neutral => Err(Refusal::KindUnknown),
                NodeKind::Choice => Err(Refusal::AtChoice),
                _ => Err(Refusal::NotDefeatable),
            }
        }
        Challenged::Line {
            relationship,
            from,
            to,
        } => {
            let first = view
                .edges
                .iter()
                .find(|edge| edge.relationship == relationship)
                .ok_or(Refusal::NotANode)?;
            let line = view
                .edges
                .iter()
                .find(|edge| {
                    edge.relationship == relationship && edge.from == from && edge.to == to
                })
                .ok_or(Refusal::NotANode)?;
            // A cited line (E9) is of no GSN kind.
            if line.kind == EdgeKind::Neutral {
                return Err(Refusal::KindUnknown);
            }
            // W29's rule: the relationship is what is defeated, and its cross
            // is drawn on its first line (DF4), where a challenge of it
            // points; another of its lines has no relationship of its own.
            if !std::ptr::eq(line, first) {
                return Err(Refusal::NotTheFirstLine);
            }
            let element = document.get(relationship).ok_or(Refusal::NotANode)?;
            if !element.kind().is_a(AbstractClass::AssertedRelationship) {
                return Err(Refusal::NotDefeatable);
            }
            Ok(element)
        }
    }
}

/// DF1, DF2: the declaration the tag keeps for `element`, declared
/// `declared`: `asserted` (the default the writer omits) and the others a
/// Claim drawn as a Goal, an Assumption or a Justification may hold, and
/// for a relationship `asCited` too (E6).
fn recorded(
    element: SacmElement<'_>,
    declared: Option<AssertionDeclaration>,
) -> Result<AssertionDeclaration, Refusal> {
    let relationship = element.kind() != SacmKind::Claim;
    match declared.unwrap_or(AssertionDeclaration::Asserted) {
        declaration @ (AssertionDeclaration::Asserted
        | AssertionDeclaration::NeedsSupport
        | AssertionDeclaration::Assumed
        | AssertionDeclaration::Axiomatic) => Ok(declaration),
        AssertionDeclaration::AsCited if relationship => Ok(AssertionDeclaration::AsCited),
        // Not met for what `defeatable` takes: a Claim declared `asCited`
        // that is not a citation is drawn neutral (R7).
        _ => Err(Refusal::NotDefeatable),
    }
}

/// W88: the declaration a defeated element's tag records it replaced, as
/// the view reads it (R7, E5a).
fn replaced(element: SacmElement<'_>) -> Option<AssertionDeclaration> {
    if element.kind() == SacmKind::Claim {
        replaced_declaration(element)
    } else {
        replaced_relationship_declaration(element)
    }
}

/// DF6: whether a challenge the view draws targets the element `id`: a
/// counter relationship whose `target` it is, wherever E5 draws it (at a
/// Strategy for the inference it is the reasoning of), or whose `target` is
/// an away element repeating it, as that shows its defeat (DF7) and is not
/// marked on its own.
fn challenged(document: &Document, view: &View, id: &str) -> bool {
    challenged_targets(document, view).contains(id)
}

/// DF6: every element a challenge the view draws targets, as
/// [`challenged`] asks of one: each counter relationship's `target`, and
/// the element an away element it targets repeats. Made once, so the
/// problem list asks it of every defeated element in one pass (AF-GSN-034,
/// G7).
pub(crate) fn challenged_targets(document: &Document, view: &View) -> HashSet<String> {
    let mut repeated: HashMap<&str, Vec<&str>> = HashMap::new();
    for node in &view.nodes {
        if let Some(away) = &node.away {
            repeated
                .entry(node.id.as_str())
                .or_default()
                .push(away.cites.as_str());
        }
    }
    let mut targets: HashSet<String> = HashSet::new();
    for edge in view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge)
    {
        let Some(target) = document
            .get(&edge.relationship)
            .and_then(|relationship| relationship.target())
        else {
            continue;
        };
        let target = target.as_str();
        for cited in repeated.get(target).into_iter().flatten() {
            targets.insert((*cited).to_owned());
        }
        targets.insert(target.to_owned());
    }
    targets
}

/// The set of the declaration tag `tag` to `declaration`, its one value.
fn kept(tag: &ElementId, declaration: AssertionDeclaration) -> edit::Operation {
    SetContent::new(tag.clone(), MultiLangString::from(declaration.as_str())).into()
}

/// The ids of the element's declaration tags, in document order.
fn declaration_tags(element: SacmElement<'_>) -> Vec<ElementId> {
    element
        .tagged_values()
        .filter(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some(DECLARATION_KEY)
        })
        .map(|tag| tag.id().clone())
        .collect()
}
