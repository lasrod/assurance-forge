//! Removing one line of the diagram, the nodes at its ends staying (W37 in
//! `docs/standards/sacm-gsn-mapping.md`; F2 and F3 of
//! `docs/roadmap/milestone-2-repair.md`).
//!
//! [`line_removal`] answers what a removal would take, which the interface
//! shows first when an ACP goes with the line; [`remove_line`] makes it, as
//! one `sacm::edit::batch`.
//!
//! A line other than a Strategy's first names one `source` of the
//! relationship it is drawn for: its lower end. That source alone, the
//! relationship goes, unless a Strategy keeps it (W20); one of several, it
//! is taken out of the relationship. No node goes, and none is drawn as
//! another kind than it was: that is checked on the result, which is rolled
//! back otherwise. A ball of multiplicity or optionality on the line, which
//! its lower end records (R18), goes with it, with its label (W55): the
//! node keeps its uninstantiated mark.

use std::collections::HashMap;

use sacm::edit::{
    self, AddReference, BatchError, BatchMutation, DeleteElement, EditError, RemoveReference,
};
use sacm::model::{AbstractClass, Document, ElementId, ReferenceEnd};

use super::multiplicity::{BallGone, ball_going, going_with_line};
use super::named::unnamed;
use super::remove_acp::released;
use super::{
    AddError, DrawnEnds, Line, Refusal, deletable, joins_another_file, package_of, placeholder,
    unlinked,
};
use crate::view::{self, EdgeKind, NodeKind, View, can_hold_placeholder};

/// What removing a line would take with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineRemoval {
    /// The ACPs that go with the line, as the relationship and the
    /// confidence Claim: each one E11 draws on it, when its relationship
    /// goes (W19).
    pub acps: Vec<(String, String)>,
    /// The descriptions (R17) that go with those ACPs: only the line's
    /// relationship names them.
    pub descriptions: Vec<String>,
    /// The ball of multiplicity or optionality on the line, which goes with
    /// it, with its label (W55).
    pub ball: Option<BallGone>,
    /// The module references that would stand for a goal more: one made for
    /// an ACP that goes with the line, which stays (V16, #1827).
    pub references: Vec<String>,
}

/// What a line's removal made.
#[derive(Clone, Debug)]
pub struct LineRemoved {
    /// What libSACM changed.
    pub mutation: BatchMutation,
}

/// What removing `line` would take, where `view` is the view of `document`
/// as it is.
///
/// # Errors
///
/// What [`remove_line`] refuses, found by making the removal on a copy of
/// the document: [`Refusal::NotARemovableLine`],
/// [`Refusal::StrategyLine`], [`Refusal::LineChallenged`],
/// [`Refusal::Entangled`] and [`Refusal::KindFromLine`] (W37), and
/// [`Refusal::NamedByMetadata`] when XMI metadata names what goes (#799).
pub fn line_removal(
    document: &Document,
    view: &View,
    line: Line<'_>,
) -> Result<LineRemoval, Refusal> {
    let plan = Plan::of(document, view, line)?;
    let mut trial = document.clone();
    match apply(&mut trial, &plan) {
        Ok(_) => Ok(LineRemoval {
            ball: ball_going(document, view, line.to),
            references: released(document, view, &plan.acps),
            acps: plan.acps,
            descriptions: plan
                .descriptions
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect(),
        }),
        Err(AddError::Refused(refusal)) => Err(refusal),
        // A fault in these rules: the command says so; the menu refuses.
        Err(AddError::Edit(_)) => Err(Refusal::Entangled),
    }
}

/// Whether `line` can be removed: what [`line_removal`] refuses, cheap
/// enough to ask of every line a problem offers at every revision (H4).
///
/// The plan is worked out for every line. Whether the result draws every
/// node as the kind it is (AF-EDIT-037), and draws the same nodes
/// (AF-EDIT-015), is decided from `view` where that is certain
/// ([`drawn_after`]); only where it is not is the removal made on a copy,
/// as [`remove_line`] checks it (#1365).
///
/// # Errors
///
/// What [`line_removal`] refuses.
pub fn line_removable(document: &Document, view: &View, line: Line<'_>) -> Result<(), Refusal> {
    let plan = Plan::of(document, view, line)?;
    match drawn_after(document, view, line, &plan) {
        Drawn::AsItIs => return Ok(()),
        Drawn::KindChanged => return Err(Refusal::KindFromLine),
        Drawn::Unknown => {}
    }
    match apply(&mut document.clone(), &plan) {
        Ok(_) => Ok(()),
        Err(AddError::Refused(refusal)) => Err(refusal),
        // A fault in these rules: the command says so; the menu refuses.
        Err(AddError::Edit(_)) => Err(Refusal::Entangled),
    }
}

/// What [`drawn_after`] decides of a removal from the view alone.
enum Drawn {
    /// Every node is drawn as it is.
    AsItIs,
    /// A node at an end is drawn as another kind, and nothing else
    /// changes: what [`apply`] refuses with AF-EDIT-037.
    KindChanged,
    /// Not decided here: the removal made on a copy decides.
    Unknown,
}

/// How making `plan`, the removal of `line`, leaves the nodes drawn,
/// decided from `view` alone where that is certain. A removal takes one
/// relationship's reach from the element it takes out (and, deleting the
/// relationship, from its target); it changes nothing else the view reads.
/// So only these can be drawn otherwise:
///
/// - an element R16 or R17 draws by what refers to it, a `Claim` tagged as
///   a Strategy's placeholder or an ACP's description, that the
///   relationship names and the removal does not delete: the placeholder
///   left as an inference's one source is no longer drawn, a description
///   left named only by drawn ACPs is no longer drawn, and either one the
///   removal frees may be drawn ([`Drawn::Unknown`]);
/// - an `ArtifactReference` drawn by the lines that reach it (R9 to R11,
///   R27, R28) at an end that loses the relationship's reach. A module or
///   contract reference stays one: only a relationship that makes it the
///   source of an inference, or counter-evidence, would change it, and a
///   removal adds neither. A Solution or a Context another relationship
///   still reaches by a line of the same kind stays what it is. One that
///   nothing else refers to is reached by nothing and drawn neutral (R11):
///   [`Drawn::KindChanged`], where the removal deletes nothing but the
///   relationship or the reference. Anything else is [`Drawn::Unknown`];
/// - anything in a GSN Metamodel file's line left as read (GF-1):
///   [`Drawn::Unknown`].
fn drawn_after(document: &Document, view: &View, line: Line<'_>, plan: &Plan) -> Drawn {
    let Some(relationship) = document.get(line.relationship) else {
        return Drawn::Unknown;
    };
    if crate::metamodel::in_gsn_direction(document, relationship) {
        return Drawn::Unknown;
    }
    // R16, R17.
    let named = relationship
        .sources()
        .iter()
        .chain(relationship.target())
        .chain(relationship.meta_claims());
    for id in named {
        let deleted = plan.descriptions.contains(id);
        if !deleted
            && document
                .get(id.as_str())
                .is_some_and(view::drawn_by_referrers)
        {
            return Drawn::Unknown;
        }
    }
    // R9 to R11, R27, R28: the end taken out, and the target of a
    // relationship that goes.
    let target = match plan.change {
        Change::Delete { .. } => relationship.target().map(ElementId::as_str),
        Change::HoldPlace { .. } | Change::Scrub { .. } => None,
    };
    let mut drawn = Drawn::AsItIs;
    for end in std::iter::once(line.to).chain(target) {
        let Some(element) = document.get(end) else {
            return Drawn::Unknown;
        };
        if !view::drawn_by_lines(element) {
            continue;
        }
        let Some(node) = view.nodes.iter().find(|node| node.id == end) else {
            return Drawn::Unknown;
        };
        let kept_by = match node.kind {
            NodeKind::ModuleReference | NodeKind::ContractReference => continue,
            // Reached as evidence or context alone, never as a target.
            NodeKind::Solution if end == line.to => EdgeKind::SupportedBy,
            NodeKind::Context if end == line.to => EdgeKind::InContextOf,
            _ => return Drawn::Unknown,
        };
        let still = view.edges.iter().any(|edge| {
            edge.to == end
                && edge.relationship != line.relationship
                && !edge.to_relationship
                && edge.kind == kept_by
        });
        if still {
            continue;
        }
        let only_this = document
            .referrers(end)
            .iter()
            .all(|referrer| referrer.holder().id().as_str() == line.relationship);
        if !only_this || !plan.ball.is_empty() || !plan.descriptions.is_empty() {
            return Drawn::Unknown;
        }
        drawn = Drawn::KindChanged;
    }
    drawn
}

/// Removes `line` (W37), as [`line_removal`] says, where `view` is the view
/// of `document` as it is.
///
/// # Errors
///
/// What [`line_removal`] refuses, as [`AddError::Refused`];
/// [`AddError::Edit`] when libSACM refused an operation, which is a fault
/// in these rules. The document is then unchanged.
pub fn remove_line(
    document: &mut Document,
    view: &View,
    line: Line<'_>,
) -> Result<LineRemoved, AddError> {
    let plan = Plan::of(document, view, line).map_err(AddError::Refused)?;
    let mutation = apply(document, &plan)?;
    Ok(LineRemoved { mutation })
}

/// What the batch of a removal does.
enum Change {
    /// The line's source is the relationship's only one: the relationship
    /// goes, with the descriptions only it names.
    Delete { relationship: ElementId },
    /// The source is the only one of a Strategy's inference, which stays,
    /// holding the place of the next Goal in a new placeholder in `package`
    /// (W20).
    HoldPlace {
        inference: ElementId,
        source: ElementId,
        package: ElementId,
    },
    /// The source is taken out of the relationship, which stays for the
    /// others.
    Scrub {
        relationship: ElementId,
        source: ElementId,
    },
}

/// A removal worked out, before anything is changed.
struct Plan {
    change: Change,
    acps: Vec<(String, String)>,
    descriptions: Vec<ElementId>,
    /// The ball on the line and its label, recorded on its lower end (W55).
    ball: Vec<ElementId>,
}

impl Plan {
    /// The removal of `line`, refused when XMI metadata, or a reference to
    /// a name or a text, names what it deletes (#799): libSACM would refuse
    /// the delete.
    fn of(document: &Document, view: &View, line: Line<'_>) -> Result<Plan, Refusal> {
        let plan = Plan::worked_out(document, view, line)?;
        let relationship = match &plan.change {
            Change::Delete { relationship } => Some(relationship),
            Change::HoldPlace { .. } | Change::Scrub { .. } => None,
        };
        unnamed(
            document,
            relationship
                .into_iter()
                .chain(&plan.descriptions)
                .chain(&plan.ball),
        )?;
        Ok(plan)
    }

    fn worked_out(document: &Document, view: &View, line: Line<'_>) -> Result<Plan, Refusal> {
        // A support or context line the view draws; not a challenge, which
        // goes with its challenger (W18), nor a neutral line.
        let drawn = view.edges.iter().find(|edge| {
            edge.relationship == line.relationship
                && edge.from == line.from
                && edge.to == line.to
                && !edge.to_relationship
        });
        let drawn = drawn.ok_or(Refusal::NotARemovableLine)?;
        if !matches!(drawn.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf) {
            return Err(Refusal::NotARemovableLine);
        }
        let relationship = document
            .get(line.relationship)
            .filter(|element| element.kind().is_a(AbstractClass::AssertedRelationship))
            .ok_or(Refusal::NotARemovableLine)?;
        let is_strategy = |id: &str| {
            view.nodes.iter().any(|node| {
                node.id == id && matches!(node.kind, NodeKind::Strategy | NodeKind::Choice)
            })
        };
        let reasoning = relationship
            .reasoning()
            .map(ElementId::as_str)
            // One its lines do not go to as its reasoning (E8) is no
            // Strategy of it, though a line may go to it as its target.
            .filter(|reasoning| {
                is_strategy(reasoning) && !unlinked(view, line.relationship, reasoning)
            });
        // F3: SACM 2.3 §11.13 gives an inference one target, so a Strategy
        // and its Goals cannot keep their place without the Goal above.
        let to_target = relationship
            .target()
            .is_some_and(|target| target.as_str() == line.from);
        if to_target && reasoning == Some(line.to) {
            return Err(Refusal::StrategyLine);
        }
        // Any other line runs from the target, or from the Strategy, to one
        // source, named once.
        if !(to_target || reasoning == Some(line.from)) {
            return Err(Refusal::NotARemovableLine);
        }
        let named = relationship
            .sources()
            .iter()
            .filter(|source| source.as_str() == line.to)
            .count();
        if named != 1 {
            return Err(Refusal::NotARemovableLine);
        }
        let source = relationship
            .sources()
            .iter()
            .find(|source| source.as_str() == line.to)
            .cloned()
            .ok_or(Refusal::NotARemovableLine)?;
        // W25: a claim about the relationship, a challenge of it above all,
        // is not one about what is left.
        let referrers = document.referrers(line.relationship);
        if referrers.iter().any(|referrer| {
            referrer.end() == ReferenceEnd::Target && referrer.holder().is_counter()
        }) {
            return Err(Refusal::LineChallenged);
        }
        if !referrers.is_empty() {
            return Err(Refusal::Entangled);
        }

        let id = relationship.id().clone();
        let sole = relationship.sources().len() == 1;
        let ball = going_with_line(document, view, line.to);
        if sole && reasoning == Some(line.from) {
            // W20: the Strategy keeps its inference, in which R16 hides the
            // placeholder; any other would draw it as a Goal nobody asked for.
            // W25: what the relationship says of its premises, a description
            // or a declaration, is not carried to fewer of them unseen.
            deletable(document, &id)?;
            if !can_hold_placeholder(document, relationship) {
                return Err(Refusal::Entangled);
            }
            let package = package_of(relationship)?;
            return Ok(Plan {
                change: Change::HoldPlace {
                    inference: id,
                    source,
                    package,
                },
                acps: Vec::new(),
                descriptions: Vec::new(),
                ball,
            });
        }
        if !sole {
            // W25, as above.
            deletable(document, &id)?;
            return Ok(Plan {
                change: Change::Scrub {
                    relationship: id,
                    source,
                },
                acps: Vec::new(),
                descriptions: Vec::new(),
                ball,
            });
        }

        // The relationship goes with what it holds, which is only its text.
        if relationship
            .children()
            .any(|child| !child.kind().is_a(AbstractClass::UtilityElement))
        {
            return Err(Refusal::Entangled);
        }
        // W19: its ACPs go with it and are listed; a metaClaim the diagram
        // does not draw, as one of a claim in another file, would go unseen.
        if !relationship.hrefs(ReferenceEnd::MetaClaim).is_empty() {
            return Err(Refusal::Entangled);
        }
        // Nor is the source it has in another file (#1830), nor a reasoning
        // none of its lines goes to.
        if joins_another_file(relationship) || !DrawnEnds::of(view).whole(relationship) {
            return Err(Refusal::Entangled);
        }
        let mut acps: Vec<(String, String)> = Vec::new();
        for claim in relationship.meta_claims() {
            let drawn = view
                .acps
                .iter()
                .any(|acp| acp.relationship == line.relationship && acp.claim == claim.as_str());
            if !drawn {
                return Err(Refusal::Entangled);
            }
            acps.push((line.relationship.to_owned(), claim.as_str().to_owned()));
        }
        // R17: a description only this relationship names would otherwise
        // be drawn as a Goal of its own.
        let mut descriptions: Vec<ElementId> = Vec::new();
        for description in &view.descriptions {
            let referrers = document.referrers(description.id.as_str());
            let only_ours = !referrers.is_empty()
                && referrers.iter().all(|referrer| {
                    referrer.end() == ReferenceEnd::MetaClaim
                        && referrer.holder().id().as_str() == line.relationship
                });
            if let (true, Some(element)) = (only_ours, document.get(description.id.as_str())) {
                descriptions.push(element.id().clone());
            }
        }
        Ok(Plan {
            change: Change::Delete { relationship: id },
            acps,
            descriptions,
            ball,
        })
    }
}

/// Why a removal's batch was rolled back.
enum Failure {
    Edit(BatchError),
    /// A node is drawn as another kind than it was.
    KindChanged,
    /// A node is no longer drawn, or a new one is.
    NodesChanged,
}

impl From<BatchError> for Failure {
    fn from(error: BatchError) -> Self {
        Failure::Edit(error)
    }
}

/// Makes `plan` on `document`, and keeps it only when every node is drawn
/// as the kind it was.
fn apply(document: &mut Document, plan: &Plan) -> Result<BatchMutation, AddError> {
    let before = kinds(&view::view(document, "en"));
    edit::batch(document, |tx| -> Result<(), Failure> {
        match &plan.change {
            Change::Delete { relationship } => {
                tx.apply(DeleteElement::new(relationship.clone()))?;
                for description in &plan.descriptions {
                    tx.apply(DeleteElement::new(description.clone()))?;
                }
            }
            Change::HoldPlace {
                inference,
                source,
                package,
            } => {
                let premise = placeholder(tx, package)?;
                tx.apply(AddReference::new(
                    inference.clone(),
                    ReferenceEnd::Source,
                    premise,
                ))?;
                tx.apply(RemoveReference::new(
                    inference.clone(),
                    ReferenceEnd::Source,
                    source.clone(),
                ))?;
            }
            Change::Scrub {
                relationship,
                source,
            } => {
                tx.apply(RemoveReference::new(
                    relationship.clone(),
                    ReferenceEnd::Source,
                    source.clone(),
                ))?;
            }
        }
        for part in &plan.ball {
            tx.apply(DeleteElement::new(part.clone()))?;
        }
        let after = kinds(&view::view(tx.document(), "en"));
        if after.len() != before.len() || after.keys().any(|id| !before.contains_key(id)) {
            Err(Failure::NodesChanged)
        } else if after != before {
            Err(Failure::KindChanged)
        } else {
            Ok(())
        }
    })
    .map_err(|failure| match failure {
        Failure::KindChanged => AddError::Refused(Refusal::KindFromLine),
        Failure::NodesChanged => AddError::Refused(Refusal::Entangled),
        Failure::Edit(error) => match error.error() {
            // Something the plan did not see refers to what goes.
            EditError::Referenced { .. } | EditError::NotEmpty { .. } => {
                AddError::Refused(Refusal::Entangled)
            }
            _ => AddError::Edit(error),
        },
    })
}

/// Each node the view draws, by its SACM id, with its kind.
fn kinds(view: &View) -> HashMap<String, NodeKind> {
    view.nodes
        .iter()
        .map(|node| (node.id.clone(), node.kind))
        .collect()
}
