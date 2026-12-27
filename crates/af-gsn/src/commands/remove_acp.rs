//! Removing an assurance claim point (ACP) from its line (W35 in
//! `docs/standards/sacm-gsn-mapping.md`).
//!
//! [`acp_removal`] answers what removing an ACP deletes, which the interface
//! shows before it is made; [`remove_acp`] makes it, as one
//! `sacm::edit::batch`.
//!
//! The relationship's `metaClaim` loses the confidence Claim. A description
//! (R17) goes with it, since nothing else would show it. A confidence
//! argument in a package of its own is kept or deleted with the ACP, as the
//! user chooses; so is a goal of the line's own package the editor made for
//! the ACP (A10), with what is under it, as removing the goal would take it
//! (W18). Any other goal of the line's own package stays: only the ACP goes.

use std::collections::HashSet;

use sacm::edit::{
    self, BatchError, BatchMutation, DeleteElement, PackageDeletePolicy, RemoveReference,
};
use sacm::model::{AbstractClass, Document, ElementId, ReferenceEnd, SacmElement};

use super::declaration::note_line;
use super::named::unnamed;
use super::{AddError, DrawnEnds, HeldLine, Refusal, held_by, remove};
use crate::across::gaining;
use crate::view::{ACP_GOAL, ACP_KEY, Code, EdgeKind, NodeKind, View, tagged_value};

/// What removing an ACP deletes, as the diagram draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcpRemoval {
    /// The description the ACP shows (R17), which goes with it. `None` for a
    /// confidence argument, a goal of the line's argument, or a description
    /// another ACP also shows, which stays for that one.
    pub description: Option<String>,
    /// The confidence argument, which may be kept or deleted with the ACP:
    /// one in an argument package of its own, or a goal of the line's
    /// package the editor made for the ACP (A10). `None` for any other
    /// Claim in the line's package.
    pub argument: Option<ConfidenceArgument>,
    /// The module references that would stand for the confidence goal too
    /// once the ACP goes and the goal stays (V16, #1827).
    pub references: Vec<String>,
}

/// A confidence argument that may be deleted with its ACP: in a package of
/// its own (W34's "confidence argument"), or a goal of the line's own package
/// the editor made for the ACP (W34's "goal in this module", A10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfidenceArgument {
    /// The SACM id of its package, which goes with it; `None` for a goal of
    /// the line's own package, whose package stays.
    pub package: Option<String>,
    /// The nodes deleting it deletes: the confidence Claim first. For a
    /// package, then the other nodes the view draws in it, then the
    /// descriptions it holds, each in document order; for a local goal, what
    /// removing the goal deletes (W18), each after a node it is drawn under.
    pub nodes: Vec<String>,
    /// Why it cannot be deleted with the ACP, or `None`. The ACP may still be
    /// removed alone.
    pub refusal: Option<Refusal>,
    /// With [`Refusal::Entangled`], the line it is refused for, when that is
    /// what the line holds ([`super::held_by`]).
    pub held: Option<HeldLine>,
}

/// W35: what removing the ACP that `relationship` carries for the Claim
/// `claim` would delete, where `view` is the view of `document` as it is.
///
/// # Errors
///
/// [`Refusal::NotAnAcp`] when the view draws no such ACP;
/// [`Refusal::NamedByMetadata`] when XMI metadata names the description
/// that goes with it (#799).
pub fn acp_removal(
    document: &Document,
    view: &View,
    relationship: &str,
    claim: &str,
) -> Result<AcpRemoval, Refusal> {
    let acp = view
        .acps
        .iter()
        .find(|acp| acp.relationship == relationship && acp.claim == claim)
        .ok_or(Refusal::NotAnAcp)?;
    // R17: a description only this relationship names goes with its ACP; it
    // would otherwise be drawn as a Goal nobody asked for.
    let described = view.descriptions.iter().any(|node| node.id == claim);
    let only_ours = document.referrers(claim).iter().all(|referrer| {
        referrer.end() == ReferenceEnd::MetaClaim && referrer.holder().id().as_str() == relationship
    });
    let description = (described && only_ours).then(|| claim.to_owned());
    // #799: a description XMI metadata names would leave it naming nothing,
    // which libSACM refuses; it goes with the ACP, so the ACP stays.
    if let Some(element) = description.as_deref().and_then(|id| document.get(id)) {
        unnamed(document, [element.id()])?;
    }
    let argument = match &acp.package {
        Some(package) => Some(confidence_argument(
            document,
            view,
            relationship,
            claim,
            package,
        )?),
        None => local_goal(document, view, relationship, claim),
    };
    Ok(AcpRemoval {
        description,
        argument,
        references: released(
            document,
            view,
            &[(relationship.to_owned(), claim.to_owned())],
        ),
    })
}

/// The module references of `view` that would stand for a goal more once the
/// ACPs `going`, each as its relationship and its Claim, go and their Claims
/// stay: a goal made for an ACP counts among its module's top goals when no
/// ACP names it (V16, #1827).
pub(super) fn released(
    document: &Document,
    view: &View,
    going: &[(String, String)],
) -> Vec<String> {
    if going.is_empty() {
        return Vec::new();
    }
    let going: HashSet<(&str, &str)> = going
        .iter()
        .map(|(relationship, claim)| (relationship.as_str(), claim.as_str()))
        .collect();
    let gained: HashSet<&str> = gaining(document, view, &going)
        .into_values()
        .flatten()
        .collect();
    view.nodes
        .iter()
        .filter(|node| gained.contains(node.id.as_str()))
        .map(|node| node.id.clone())
        .collect()
}

/// Removes the ACP that `relationship` carries for the Claim `claim`, as
/// [`acp_removal`] says: with its description, and with its confidence
/// argument when `with_argument` is set and it has one.
///
/// # Errors
///
/// What [`acp_removal`] refuses, and the confidence argument's refusal when
/// it is to be deleted, as [`AddError::Refused`]; [`AddError::Edit`] when
/// libSACM refused an operation, which is a fault in these rules. The
/// document is then unchanged.
pub fn remove_acp(
    document: &mut Document,
    view: &View,
    relationship: &str,
    claim: &str,
    with_argument: bool,
) -> Result<BatchMutation, AddError> {
    let plan = acp_removal(document, view, relationship, claim).map_err(AddError::Refused)?;
    let argument = match plan.argument {
        Some(argument) if with_argument => {
            if let Some(refusal) = argument.refusal {
                // Named as the menu names it: `acp_removal` took the note.
                if let Some(held) = argument.held {
                    note_line(held);
                }
                return Err(AddError::Refused(refusal));
            }
            match argument.package {
                Some(package) => Some(package),
                // A10: the goal goes as removing it takes it (W18), and the
                // ACP with it, which that removal lists as its only one.
                None => {
                    return remove::remove(document, view, claim).map(|removed| removed.mutation);
                }
            }
        }
        _ => None,
    };
    let holder = document
        .get(relationship)
        .map(|element| element.id().clone())
        .ok_or(AddError::Refused(Refusal::NotAnAcp))?;
    let named = document
        .get(claim)
        .map(|element| element.id().clone())
        .ok_or(AddError::Refused(Refusal::NotAnAcp))?;
    // What may be deleted: the description and the package, with all they
    // hold.
    let mut expected: HashSet<String> = HashSet::new();
    let mut roots: Vec<ElementId> = Vec::new();
    for id in plan.description.iter().chain(&argument) {
        if let Some(element) = document.get(id.as_str()) {
            expected.extend(held_within(element));
            roots.push(element.id().clone());
        }
    }
    edit::batch(document, |tx| -> Result<(), Failure> {
        tx.apply(RemoveReference::new(
            holder.clone(),
            ReferenceEnd::MetaClaim,
            named.clone(),
        ))?;
        let mut deleted: HashSet<String> = HashSet::new();
        for root in &roots {
            // Nothing else refers to it now: libSACM refuses if something
            // does, and the batch is rolled back.
            let made = tx.apply(
                DeleteElement::new(root.clone())
                    .with_package_policy(PackageDeletePolicy::DeleteRecursively),
            )?;
            deleted.extend(made.deleted_ids().iter().map(|id| id.as_str().to_owned()));
        }
        // Exactly what was shown is deleted, no less and no more.
        if deleted == expected {
            Ok(())
        } else {
            Err(Failure::Unexpected)
        }
    })
    .map_err(|failure| match failure {
        Failure::Edit(error) => AddError::Edit(error),
        Failure::Unexpected => AddError::Refused(Refusal::Entangled),
    })
}

/// Why a removal's batch was rolled back.
enum Failure {
    Edit(BatchError),
    /// libSACM would delete more, or less, than the plan.
    Unexpected,
}

impl From<BatchError> for Failure {
    fn from(error: BatchError) -> Self {
        Failure::Edit(error)
    }
}

/// The confidence argument in `package`, and whether it may be deleted with
/// the ACP: only when it holds nothing but the argument the diagram draws,
/// and nothing outside it refers into it but this ACP, or is referred to from
/// it but by a citation (W35).
fn confidence_argument(
    document: &Document,
    view: &View,
    relationship: &str,
    claim: &str,
    package: &str,
) -> Result<ConfidenceArgument, Refusal> {
    let element = document.get(package).ok_or(Refusal::NotAnAcp)?;
    let held = held_within(element);
    let drawn: HashSet<&str> = view
        .nodes
        .iter()
        .chain(&view.descriptions)
        .map(|node| node.id.as_str())
        .chain(
            view.unplaced
                .iter()
                .filter(|item| item.code == Code::Placeholder)
                .map(|item| item.id.as_str()),
        )
        .collect();

    let mut nodes: Vec<String> = vec![claim.to_owned()];
    nodes.extend(
        view.nodes
            .iter()
            .chain(&view.descriptions)
            .filter(|node| node.id != claim && held.contains(node.id.as_str()))
            .map(|node| node.id.clone()),
    );

    // What the dialog lists, the lines between them, and what the diagram
    // never shows on its own: the placeholders W20 adds (which a node's
    // removal takes unlisted too) and utility elements. A relationship the
    // diagram does not draw would go unseen, as would an end none of its
    // lines goes to: refused.
    let lines = DrawnEnds::of(view);
    let shown = |element: SacmElement<'_>| {
        drawn.contains(element.id().as_str())
            || (lines.draws(element.id().as_str()) && lines.whole(element))
            || element.kind().is_a(AbstractClass::UtilityElement)
    };
    // Content libSACM keeps without reading it, and an element of another
    // file, are not children: a deletion would take them unseen, as a
    // module's removal says too (W59).
    let unread = held.iter().any(|id| {
        document
            .get(id.as_str())
            .is_some_and(|inner| !inner.proxies().is_empty() || inner.has_preserved_content())
    });
    // Nor a `metaClaim` the diagram draws no ACP for.
    let acps: HashSet<(&str, &str)> = view
        .acps
        .iter()
        .map(|acp| (acp.relationship.as_str(), acp.claim.as_str()))
        .collect();
    let named = |element: SacmElement<'_>| {
        element
            .meta_claims()
            .iter()
            .all(|named| acps.contains(&(element.id().as_str(), named.as_str())))
    };
    // Every child is looked at, the first last: a hidden reasoning is named
    // wherever it is among what else refuses, and of several the first.
    let children: Vec<SacmElement<'_>> = element.children().collect();
    let (contents, held_line) = held_by(|| {
        let mut contents = !unread;
        for child in children.into_iter().rev() {
            contents &= shown(child) && named(child);
        }
        contents.then_some(()).ok_or(Refusal::Entangled)
    });
    let contents = contents.is_ok();
    let incoming = held.iter().all(|id| {
        document.referrers(id.as_str()).iter().all(|referrer| {
            let holder = referrer.holder().id().as_str();
            held.contains(holder)
                || (holder == relationship
                    && referrer.end() == ReferenceEnd::MetaClaim
                    && id == claim)
        })
    });
    // A line from the confidence argument to a node outside it is drawn
    // there too, and what it names in another file, an end of a line or the
    // artifact a Solution stands for, is not (#1830); a citation of either
    // only names it.
    let outgoing = held.iter().all(|id| {
        document.get(id.as_str()).is_none_or(|inner| {
            ReferenceEnd::ALL
                .iter()
                .filter(|end| **end != ReferenceEnd::CitedElement)
                .all(|end| {
                    inner.hrefs(*end).is_empty()
                        && inner
                            .references(*end)
                            .iter()
                            .all(|named| held.contains(named.as_str()))
                })
        })
    });
    Ok(ConfidenceArgument {
        package: Some(package.to_owned()),
        nodes,
        // #799: nor deleted while XMI metadata outside it names it or what
        // it holds.
        refusal: if contents && incoming && outgoing {
            unnamed(document, [element.id()]).err()
        } else {
            Some(Refusal::Entangled)
        },
        held: held_line,
    })
}

/// A10: the goal of the line's own package the editor made as the ACP's
/// confidence argument (tagged `assuranceForge.gsn.acp` = `goal`, W34, a
/// mark linking it takes away, W36), with what removing it would delete
/// (W18), and whether it may be deleted with the ACP: only when that removal
/// takes this ACP and no other, and nothing the ACP's menu does not list,
/// such as an interface's citation of it. `None` for any other Claim: a goal
/// linked to the ACP stays, and so does one the argument has since taken in,
/// which a line reaches, or which challenges something: it is part of the
/// argument now, and no longer a top goal of its own.
fn local_goal(
    document: &Document,
    view: &View,
    relationship: &str,
    claim: &str,
) -> Option<ConfidenceArgument> {
    let element = document.get(claim)?;
    let goal = view
        .nodes
        .iter()
        .any(|node| node.id == claim && node.kind == NodeKind::Goal);
    // A top goal, as W36 offers one: reached by no line, challenging nothing.
    let joined = view.edges.iter().any(|edge| {
        if edge.kind == EdgeKind::Challenge {
            edge.from == claim
        } else {
            edge.to == claim
        }
    });
    if tagged_value(element, ACP_KEY) != Some(ACP_GOAL) || !goal || joined {
        return None;
    }
    let ours = (relationship.to_owned(), claim.to_owned());
    let (removal, held) = held_by(|| remove::removal(document, view, claim));
    Some(match removal {
        Ok(removal) => {
            let alone = removal.acps == [ours]
                && removal.publications.is_empty()
                && removal.interfaces.is_empty()
                && removal.described.is_empty();
            ConfidenceArgument {
                package: None,
                nodes: removal.nodes,
                refusal: (!alone).then_some(Refusal::Entangled),
                held: None,
            }
        }
        Err(refusal) => ConfidenceArgument {
            package: None,
            nodes: vec![claim.to_owned()],
            refusal: Some(refusal),
            held,
        },
    })
}

/// The ids of `element` and of everything it holds.
fn held_within(element: SacmElement<'_>) -> HashSet<String> {
    let mut held = HashSet::new();
    let mut stack = vec![element];
    while let Some(inner) = stack.pop() {
        held.insert(inner.id().as_str().to_owned());
        stack.extend(inner.children());
    }
    held
}
