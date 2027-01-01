//! Removing a node and what is under it (W18 to W20 in
//! `docs/standards/sacm-gsn-mapping.md`).
//!
//! [`removal`] answers what a removal would delete, which the interface shows
//! before it is made; [`remove`] makes it, as one `sacm::edit::batch`.
//!
//! What is under a node is what the diagram draws below it: what it is
//! supported by and in the context of, and what challenges it. A node under
//! it goes with it only when everything it is drawn under goes too; a node
//! also drawn under one that stays, stays, and loses only its line to what
//! goes.

use std::collections::{HashMap, HashSet};

use sacm::edit::{
    self, AddReference, BatchError, BatchMutation, CrossPackageReferencePolicy, DeleteElement,
    ReferenceDeletePolicy, RemoveReference,
};
use sacm::model::{
    AbstractClass, AssertionDeclaration, Document, ElementId, ReferenceEnd, SacmElement,
};

use super::named::unnamed;
use super::remove_acp::released;
use super::{AddError, DrawnEnds, Refusal, joins_another_file, package_of, placeholder, plain};
use crate::across::gaining_in;
use crate::interfaces::{emptied_interfaces, interface_citations};
use crate::view::{Code, EdgeKind, NodeKind, View, can_hold_placeholder};

/// What removing a node would delete, as the diagram draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removal {
    /// The SACM ids of the nodes it deletes: the node chosen first, then
    /// what goes with it, each after a node it is drawn under.
    pub nodes: Vec<String>,
    /// The ACPs it takes, as the relationship and the confidence Claim,
    /// other than descriptions, which `nodes` lists: one whose Claim goes
    /// from a line that stays, or whose line goes while its Claim stays
    /// (W19).
    pub acps: Vec<(String, String)>,
    /// The citations in interfaces that publish a node it deletes, which go
    /// with it (W18, MX16): each as the node and the citation, in the order
    /// of `nodes`.
    pub publications: Vec<(String, String)>,
    /// The interfaces the editor made that those citations leave holding
    /// nothing, which go with them, so their modules share everything
    /// again (MX16, decided 6 December 2026).
    pub interfaces: Vec<String>,
    /// The relationships that stay, lose a source and keep their
    /// description, which may still speak of what went (#929): said, so it
    /// is not kept unseen. In the order the removal finds them.
    pub described: Vec<String>,
    /// The module references that stay and would stand for a goal more: one
    /// made for an ACP that goes, which stays (V16, #1827).
    pub references: Vec<String>,
}

/// What a removal made.
#[derive(Clone, Debug)]
pub struct Removed {
    /// A node the removed one was drawn under, which stays: the interface
    /// selects it. `None` for a node at the top level.
    pub parent: Option<String>,
    /// What libSACM changed.
    pub mutation: BatchMutation,
}

/// What removing the node `id` would delete, where `view` is the view of
/// `document` as it is.
///
/// # Errors
///
/// [`Refusal::NotANode`] when the diagram draws no node `id`;
/// [`Refusal::CitedByAway`] when an away element that stays cites what
/// would be deleted (W63); [`Refusal::Entangled`] when something the
/// diagram does not draw refers to what would be deleted, or a node holds
/// more than its text (W19); and [`Refusal::NamedByMetadata`] when XMI
/// metadata names it (#799).
pub fn removal(document: &Document, view: &View, id: &str) -> Result<Removal, Refusal> {
    Plan::of(document, view, id).map(|plan| Removal {
        references: gaining_references(document, view, id, &plan),
        nodes: plan.nodes,
        acps: plan.acps,
        publications: plan.publications,
        interfaces: plan.interfaces,
        described: plan.described,
    })
}

/// The module references that `plan`, the removal of `id`, leaves standing
/// for a goal more: one made for an ACP that goes, while the goal stays.
fn gaining_references(document: &Document, view: &View, id: &str, plan: &Plan) -> Vec<String> {
    let left: Vec<(String, String)> = plan
        .acps
        .iter()
        .filter(|(_, claim)| !plan.nodes.contains(claim))
        .cloned()
        .collect();
    if left.is_empty() {
        return Vec::new();
    }
    // An interface that goes too changes which goals its module shares, so
    // the removal is made on a copy.
    if !plan.interfaces.is_empty() {
        let mut made = document.clone();
        if remove(&mut made, view, id).is_err() {
            return Vec::new();
        }
        let after = crate::view::view(&made, "en");
        let claims = left.iter().map(|(_, claim)| claim.as_str()).collect();
        return gaining_in((document, view), (&made, &after), &claims);
    }
    let mut references = released(document, view, &left);
    references.retain(|reference| !plan.nodes.contains(reference));
    references
}

/// Removes the node `id` and what goes with it (W18 to W20), as
/// [`removal`] says.
///
/// # Errors
///
/// What [`removal`] refuses, as [`AddError::Refused`]; [`AddError::Edit`]
/// when libSACM refused an operation, which is a fault in these rules. The
/// document is then unchanged.
pub fn remove(document: &mut Document, view: &View, id: &str) -> Result<Removed, AddError> {
    let plan = Plan::of(document, view, id).map_err(AddError::Refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), Failure> {
        // W20: an inference that keeps its Strategy and loses every Goal
        // holds the place of the next one, before the last is taken out.
        for (inference, package) in &plan.held {
            let premise = placeholder(tx, package)?;
            tx.apply(AddReference::new(
                inference.clone(),
                ReferenceEnd::Source,
                premise,
            ))?;
        }
        // W18: a relationship that stays loses only the sources that go.
        for (relationship, end, element) in &plan.scrubbed {
            tx.apply(RemoveReference::new(
                relationship.clone(),
                *end,
                element.clone(),
            ))?;
        }
        // Relationships first, so that what they name is no longer referred
        // to; one already deleted with a relationship it named is skipped.
        let mut deleted: HashSet<String> = HashSet::new();
        for element in &plan.deleted {
            if !tx.document().contains(element.as_str()) {
                continue;
            }
            let made = tx.apply(
                DeleteElement::new(element.clone())
                    .with_reference_policy(ReferenceDeletePolicy::DeleteReferencingRelationships)
                    .with_cross_package_policy(CrossPackageReferencePolicy::ApplyReferencePolicy),
            )?;
            deleted.extend(made.deleted_ids().iter().map(|id| id.as_str().to_owned()));
        }
        // Exactly what was shown is deleted, with what each element holds.
        let exact = plan
            .deleted
            .iter()
            .all(|element| deleted.contains(element.as_str()))
            && deleted
                .iter()
                .all(|element| plan.held_within.contains(element));
        if exact {
            Ok(())
        } else {
            Err(Failure::Unexpected)
        }
    })
    .map_err(|failure| match failure {
        Failure::Edit(error) => AddError::Edit(error),
        Failure::Unexpected => AddError::Refused(Refusal::Entangled),
    })?;
    Ok(Removed {
        parent: plan.parent,
        mutation,
    })
}

/// Why a removal's batch was rolled back.
enum Failure {
    Edit(BatchError),
    /// libSACM would delete more, or less, than the plan: something refers
    /// to it that the plan did not see.
    Unexpected,
}

impl From<BatchError> for Failure {
    fn from(error: BatchError) -> Self {
        Failure::Edit(error)
    }
}

/// A removal worked out, before anything is changed.
struct Plan {
    /// The nodes, as [`Removal::nodes`].
    nodes: Vec<String>,
    /// Every element to delete: the citations in interfaces that publish a
    /// node that goes (MX16), then the relationships, then the nodes, then
    /// the placeholders of the Strategies that go.
    deleted: Vec<ElementId>,
    /// The ids of those elements and of everything they hold: what libSACM
    /// may delete.
    held_within: HashSet<String>,
    /// A relationship that stays, and a source of it that goes.
    scrubbed: Vec<(ElementId, ReferenceEnd, ElementId)>,
    /// The ACPs that go, as the relationship and the confidence Claim.
    acps: Vec<(String, String)>,
    /// The interface citations that go, as [`Removal::publications`].
    publications: Vec<(String, String)>,
    /// The emptied interfaces that go, as [`Removal::interfaces`].
    interfaces: Vec<String>,
    /// An inference that stays with its Strategy and loses every Goal, and
    /// the package its placeholder goes into.
    held: Vec<(ElementId, ElementId)>,
    parent: Option<String>,
    /// As [`Removal::described`].
    described: Vec<String>,
}

/// The away elements that stay and cite a node the removal of `id` would
/// delete, directly or through interface citations (W63; modular plan
/// MX13), in the order the view draws them: what refuses the removal with
/// [`Refusal::CitedByAway`]. Empty when there are none, or `id` is no node.
pub fn removal_citers(document: &Document, view: &View, id: &str) -> Vec<String> {
    if !view.nodes.iter().any(|node| node.id == id) {
        return Vec::new();
    }
    let spread = Spread::of(document, view, id);
    citers(view, &spread.going)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// The away elements of `view` that are not in `going` and cite one that
/// is: `Away::cites` is the element read through interface citations
/// (R20), so a citation through an interface counts too.
fn citers<'v>(view: &'v View, going: &HashSet<&str>) -> Vec<&'v str> {
    view.nodes
        .iter()
        .filter(|node| {
            !going.contains(node.id.as_str())
                && node
                    .away
                    .as_ref()
                    .is_some_and(|away| going.contains(away.cites.as_str()))
        })
        .map(|node| node.id.as_str())
        .collect()
}

/// What a removal of a node takes, as W18 spreads it: the nodes that go
/// and the relationships with them.
struct Spread<'v> {
    /// What each node is drawn under, with the relationship of the line.
    parents: HashMap<&'v str, Vec<(&'v str, &'v str)>>,
    /// The nodes that go, the one chosen first.
    nodes: Vec<&'v str>,
    going: HashSet<&'v str>,
    relationships: Relationships,
}

impl<'v> Spread<'v> {
    fn of(document: &Document, view: &'v View, id: &'v str) -> Self {
        // A choice's inference holds a place as a Strategy's does (W20), so
        // the last alternative leaves the choice and its bound, as removing
        // its line does (W51; #1757).
        let strategies: HashSet<&str> = view
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, NodeKind::Strategy | NodeKind::Choice))
            .map(|node| node.id.as_str())
            .collect();

        // What each node is drawn under: the node an edge leaves, or for a
        // challenge, what it challenges, a node or a relationship; with the
        // relationship that draws the edge, since the line is gone when that
        // relationship goes even if the node it leaves stays.
        let mut parents: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();
        for edge in &view.edges {
            let (child, parent) = if edge.kind == EdgeKind::Challenge {
                (edge.from.as_str(), edge.to.as_str())
            } else {
                (edge.to.as_str(), edge.from.as_str())
            };
            if child != parent {
                parents
                    .entry(child)
                    .or_default()
                    .push((parent, edge.relationship.as_str()));
            }
        }

        // W18: the node, then each node all of whose parents go, until no
        // more do.
        let mut nodes: Vec<&str> = vec![id];
        let mut going: HashSet<&str> = HashSet::from([id]);
        let mut relationships = Relationships::of(document, &strategies, &going);
        loop {
            let mut grew = false;
            for node in &view.nodes {
                let candidate = node.id.as_str();
                if going.contains(candidate) {
                    continue;
                }
                let Some(above) = parents.get(candidate) else {
                    continue;
                };
                // A line goes with the relationship that draws it. A
                // Strategy's inference that holds a place (W20) stays, so a
                // Strategy goes this way only when nothing would draw it.
                let gone = |(parent, line): &(&str, &str)| {
                    going.contains(parent)
                        || relationships.deleted.contains(*parent)
                        || relationships.deleted.contains(*line)
                };
                if above.iter().all(gone) {
                    nodes.push(candidate);
                    going.insert(candidate);
                    grew = true;
                }
            }
            if !grew {
                break;
            }
            relationships = Relationships::of(document, &strategies, &going);
        }
        Spread {
            parents,
            nodes,
            going,
            relationships,
        }
    }
}

impl Plan {
    fn of(document: &Document, view: &View, id: &str) -> Result<Plan, Refusal> {
        let node = view
            .nodes
            .iter()
            .find(|node| node.id == id)
            .ok_or(Refusal::NotANode)?;
        // W85: a choice is removed by its own command, its alternatives
        // kept under the Goal; removing it as a node would take them too.
        if node.kind == NodeKind::Choice {
            return Err(Refusal::AtChoice);
        }
        let Spread {
            parents,
            nodes,
            going,
            relationships,
        } = Spread::of(document, view, id);
        // W63 (MX13): an away element that stays would cite nothing. It is
        // another module's argument, which this removal does not change:
        // the user removes it first.
        if !citers(view, &going).is_empty() {
            return Err(Refusal::CitedByAway);
        }
        let placeholders: HashSet<&str> = view
            .unplaced
            .iter()
            .filter(|item| item.code == Code::Placeholder)
            .map(|item| item.id.as_str())
            .collect();

        let nodes = ordered(id, &nodes, &parents);

        // MX16: what an interface publishes goes with it: the citations in
        // interfaces that read through to a node that goes, each before
        // what it cites, and before the nodes.
        let mut publications: Vec<(String, String)> = Vec::new();
        let mut deleted: Vec<ElementId> = Vec::new();
        for node in &nodes {
            for citation in interface_citations(document, node) {
                if !deleted.contains(&citation) {
                    publications.push(((*node).to_owned(), citation.as_str().to_owned()));
                    deleted.push(citation);
                }
            }
        }
        let published: HashSet<ElementId> = deleted.iter().cloned().collect();
        // MX16: an interface the editor made, left holding nothing, goes
        // after its citations, as clearing the last public mark takes it.
        let emptied = emptied_interfaces(document, &deleted);
        deleted.extend(emptied.iter().cloned());

        // The relationships in document order, then the nodes, then the
        // placeholders the deleted inferences held.
        let mut placeholders_going: Vec<ElementId> = Vec::new();
        for element in document.elements() {
            let element_id = element.id().as_str();
            if relationships.deleted.contains(element_id) {
                deleted.push(element.id().clone());
                for source in element.sources() {
                    if placeholders.contains(source.as_str()) {
                        placeholders_going.push(source.clone());
                    }
                }
            }
        }
        for node in &nodes {
            if let Some(element) = document.get(*node) {
                deleted.push(element.id().clone());
            }
        }
        deleted.extend(placeholders_going);
        // R17: a description only the deleted relationships named goes with
        // them, and is listed: it would otherwise be drawn as a Goal of its
        // own, which nobody asked for.
        let mut described: Vec<&str> = Vec::new();
        for description in &view.descriptions {
            let referrers = document.referrers(description.id.as_str());
            let only_ours = !referrers.is_empty()
                && referrers.iter().all(|referrer| {
                    referrer.end() == ReferenceEnd::MetaClaim
                        && relationships
                            .deleted
                            .contains(referrer.holder().id().as_str())
                });
            if let (true, Some(element)) = (only_ours, document.get(description.id.as_str())) {
                deleted.push(element.id().clone());
                described.push(description.id.as_str());
            }
        }
        let all: HashSet<&str> = deleted.iter().map(ElementId::as_str).collect();
        // MX16: a citation in an interface that something else names, such
        // as a relationship of an interface, which the diagram does not
        // draw (R15), would change unseen: refused, as W19 refuses. An away
        // element citing one is refused above (W63). Between the citations
        // themselves only a promotion's citedElement is part of what goes;
        // one naming another by any other link, such as a metaClaim, is
        // refused too.
        for citation in &published {
            for referrer in document.referrers(citation.as_str()) {
                let holder = referrer.holder().id();
                let goes = if published.contains(holder) {
                    referrer.end() == ReferenceEnd::CitedElement
                } else {
                    all.contains(holder.as_str())
                };
                if !goes {
                    return Err(Refusal::Entangled);
                }
            }
        }
        // W19: a relationship that goes takes its metaClaim links; one the
        // diagram does not draw as an ACP, as one that names a claim in
        // another file, would go unseen: refused.
        let drawn = DrawnEnds::of(view);
        for id in &relationships.deleted {
            let Some(relationship) = document.get(id.as_str()) else {
                continue;
            };
            // A relationship no line is drawn for, one between artifacts
            // (E10) or with an end that cannot be placed (E7), is not
            // listed by the removal either (#1757).
            if !drawn.draws(id.as_str()) {
                return Err(Refusal::Entangled);
            }
            if !relationship.hrefs(ReferenceEnd::MetaClaim).is_empty() {
                return Err(Refusal::Entangled);
            }
            // Nor is the source it has in another file, whose support the
            // removal would end (#1830), nor an end in this file that none
            // of its lines goes to.
            if joins_another_file(relationship) || !drawn.whole(relationship) {
                return Err(Refusal::Entangled);
            }
            for claim in relationship.meta_claims() {
                let drawn = view
                    .acps
                    .iter()
                    .any(|acp| acp.relationship == id.as_str() && acp.claim == claim.as_str());
                if !drawn {
                    return Err(Refusal::Entangled);
                }
            }
        }
        // The ACPs whose line goes and whose Claim stays: a confidence
        // argument elsewhere, or a goal of the argument, loses its ACP.
        let mut acps: Vec<(String, String)> = view
            .acps
            .iter()
            .filter(|acp| {
                relationships.deleted.contains(acp.relationship.as_str())
                    && !all.contains(acp.claim.as_str())
            })
            .map(|acp| (acp.relationship.clone(), acp.claim.clone()))
            .collect();

        // W19: what refers to what goes. A relationship that stays loses the
        // source; anything else, which the diagram does not draw, refuses.
        let mut scrubbed: Vec<(ElementId, ReferenceEnd, ElementId)> = Vec::new();
        let mut keeping: Vec<String> = Vec::new();
        let mut held_within: HashSet<String> = HashSet::new();
        // Whether `element` goes: it, or what holds it, is deleted.
        let goes = |element: SacmElement<'_>| {
            let mut within = Some(element);
            while let Some(ancestor) = within {
                if all.contains(ancestor.id().as_str()) {
                    return true;
                }
                within = ancestor.parent();
            }
            false
        };
        for element_id in &deleted {
            let Some(element) = document.get(element_id.as_str()) else {
                continue;
            };
            // An emptied interface holds only the citations that go first.
            if !emptied.contains(element_id)
                && element
                    .children()
                    .any(|child| !child.kind().is_a(AbstractClass::UtilityElement))
            {
                return Err(Refusal::Entangled);
            }
            let mut stack = vec![element];
            while let Some(inner) = stack.pop() {
                held_within.insert(inner.id().as_str().to_owned());
                stack.extend(inner.children());
            }
            for referrer in document.referrers(element_id.as_str()) {
                let holder = referrer.holder();
                if goes(holder) {
                    continue;
                }
                // A relationship that stays loses the source, or the ACP
                // the diagram draws for this confidence Claim (E11), which
                // goes with it and is listed. A metaClaim the diagram does
                // not draw is not changed for the user: refused.
                let end = referrer.end();
                let drawn_acp = end == ReferenceEnd::MetaClaim
                    && view.acps.iter().any(|acp| {
                        acp.relationship == holder.id().as_str() && acp.claim == element_id.as_str()
                    });
                if drawn_acp {
                    acps.push((
                        holder.id().as_str().to_owned(),
                        element_id.as_str().to_owned(),
                    ));
                }
                // DF8: what is defeated is the relationship with all its
                // sources; one taken out would leave a defeat nobody
                // declared. Said first, as `changeable` says it: the defeat
                // is what the user clears.
                if end == ReferenceEnd::Source
                    && holder.assertion_declaration() == Some(AssertionDeclaration::Defeated)
                {
                    return Err(Refusal::Defeated);
                }
                // A source taken out of a relationship with an ACP would
                // change what the ACP is about (W25): refused.
                let carries = view
                    .acps
                    .iter()
                    .any(|acp| acp.relationship == holder.id().as_str());
                if end == ReferenceEnd::Source && carries {
                    return Err(Refusal::Entangled);
                }
                // #929: a source is taken out of a relationship that stays
                // only when "B supports C" says no more than "A and B
                // support C" did of it: nothing claims anything about it
                // and it declares nothing but support. Its description
                // stays with it, as W25 keeps one with an inference that
                // loses a premise, and is listed, so it is not kept unseen.
                if end == ReferenceEnd::Source
                    && holder.kind().is_a(AbstractClass::AssertedRelationship)
                {
                    // One no line is drawn for would lose it unseen, as one
                    // that goes would go (#1757).
                    if !drawn.draws(holder.id().as_str()) {
                        return Err(Refusal::Entangled);
                    }
                    keeps_its_meaning(document, holder, &goes)?;
                    let id = holder.id().as_str().to_owned();
                    if holder.descriptions().next().is_some() && !keeping.contains(&id) {
                        keeping.push(id);
                    }
                }
                if holder.kind().is_a(AbstractClass::AssertedRelationship)
                    && (end == ReferenceEnd::Source || drawn_acp)
                {
                    let held = (holder.id().clone(), end, element_id.clone());
                    if !scrubbed.contains(&held) {
                        scrubbed.push(held);
                    }
                } else {
                    return Err(Refusal::Entangled);
                }
            }
        }

        // #799: XMI metadata, or a reference to a name or a text, that
        // names what goes would name nothing: libSACM refuses the delete,
        // so it is refused here, before the menu offers it.
        unnamed(document, &deleted)?;

        let mut held: Vec<(ElementId, ElementId)> = Vec::new();
        for inference in &relationships.held {
            let element = document.get(inference.as_str()).ok_or(Refusal::Entangled)?;
            // A premise in another file still supports it: it holds no
            // place for a first one (#1830), as W37 answers its line.
            if joins_another_file(element) || !drawn.whole(element) {
                return Err(Refusal::Entangled);
            }
            let package = package_of(element)?;
            held.push((element.id().clone(), package));
        }

        let parent = parents.get(id).and_then(|above| {
            above
                .iter()
                .find(|(parent, _)| {
                    !going.contains(*parent) && view.nodes.iter().any(|node| node.id == *parent)
                })
                .map(|(parent, _)| (*parent).to_owned())
        });

        Ok(Plan {
            nodes: nodes
                .into_iter()
                .chain(described)
                .map(str::to_owned)
                .collect(),
            deleted,
            held_within,
            scrubbed,
            acps: {
                acps.sort();
                acps.dedup();
                acps
            },
            publications,
            interfaces: emptied
                .iter()
                .map(|interface| interface.as_str().to_owned())
                .collect(),
            held,
            parent,
            described: keeping,
        })
    }
}

/// Whether `relationship`, which stays and loses a source, says of what is
/// left only what it said of all its sources (#929): W37's question, but
/// for what it holds, which stays with it (W25). What refers to it and
/// `goes` with the removal does not count.
///
/// # Errors
///
/// [`Refusal::PremiseLineChallenged`] when a challenge that stays targets
/// it (AF-EDIT-120), as W37 refuses a challenged line (AF-EDIT-038); [`Refusal::Entangled`] when anything else that
/// stays refers to it, it has a `metaClaim`, in this file or another, or it is declared other than
/// asserted, abstract or cited (AF-EDIT-015).
fn keeps_its_meaning(
    document: &Document,
    relationship: SacmElement<'_>,
    goes: &dyn Fn(SacmElement<'_>) -> bool,
) -> Result<(), Refusal> {
    let referrers: Vec<_> = document
        .referrers(relationship.id().as_str())
        .into_iter()
        .filter(|referrer| !goes(referrer.holder()))
        .collect();
    if referrers
        .iter()
        .any(|referrer| referrer.end() == ReferenceEnd::Target && referrer.holder().is_counter())
    {
        return Err(Refusal::PremiseLineChallenged);
    }
    if !referrers.is_empty()
        || !relationship.meta_claims().is_empty()
        || !relationship.hrefs(ReferenceEnd::MetaClaim).is_empty()
    {
        return Err(Refusal::Entangled);
    }
    if !plain(relationship) {
        super::declaration::note(relationship, false);
        return Err(Refusal::Entangled);
    }
    Ok(())
}

/// `nodes`, the nodes a removal of `id` takes, listed from the node chosen
/// down, each after a node it is drawn under that also goes; one whose
/// line went with its relationship and whose parents stay comes after
/// them. `parents` is what each node is drawn under.
fn ordered<'v>(
    id: &'v str,
    nodes: &[&'v str],
    parents: &HashMap<&'v str, Vec<(&'v str, &'v str)>>,
) -> Vec<&'v str> {
    #[cfg(test)]
    if super::reference::searching() {
        return reference::ordered(id, nodes, parents);
    }
    // What each node that goes is drawn under, its children in the order
    // of `nodes`: looked up, where each node listed searched every node
    // that goes, which grew with the square of what goes (H4).
    let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
    for candidate in nodes {
        for (parent, _) in parents.get(candidate).into_iter().flatten() {
            let list = children.entry(*parent).or_default();
            if list.last() != Some(candidate) {
                list.push(candidate);
            }
        }
    }
    let mut ordered: Vec<&str> = vec![id];
    let mut listed: HashSet<&str> = HashSet::from([id]);
    let mut next = 0;
    while next < ordered.len() {
        let above = ordered[next];
        next += 1;
        for candidate in children.get(above).into_iter().flatten() {
            if listed.insert(candidate) {
                ordered.push(candidate);
            }
        }
    }
    for candidate in nodes {
        if listed.insert(candidate) {
            ordered.push(candidate);
        }
    }
    ordered
}

/// The removal's lists as they were made before H4's indexes, kept to check
/// that the answers are the same (P3 of `docs/roadmap/responsiveness.md`).
#[cfg(test)]
mod reference {
    use std::collections::HashMap;

    /// [`super::ordered`] as it was: each node listed searched every node
    /// that goes.
    pub(super) fn ordered<'v>(
        id: &'v str,
        nodes: &[&'v str],
        parents: &HashMap<&'v str, Vec<(&'v str, &'v str)>>,
    ) -> Vec<&'v str> {
        let mut ordered: Vec<&str> = vec![id];
        let mut next = 0;
        while next < ordered.len() {
            let above = ordered[next];
            next += 1;
            for candidate in nodes {
                let under = parents
                    .get(candidate)
                    .is_some_and(|list| list.iter().any(|(parent, _)| *parent == above));
                if under && !ordered.contains(candidate) {
                    ordered.push(candidate);
                }
            }
        }
        for candidate in nodes {
            if !ordered.contains(candidate) {
                ordered.push(candidate);
            }
        }
        ordered
    }
}

/// The relationships a removal of `nodes` deletes, and those it keeps for
/// their Strategy (W20).
struct Relationships {
    deleted: HashSet<String>,
    /// Inferences whose reasoning is a Strategy that stays, and whose every
    /// source goes.
    held: Vec<String>,
}

impl Relationships {
    /// W18: a relationship goes when its target or its reasoning goes, or
    /// every source goes; a relationship that a deleted one names goes on
    /// the same terms, until no more do. An inference that loses every
    /// source but keeps a Strategy stays (W20).
    fn of(document: &Document, strategies: &HashSet<&str>, nodes: &HashSet<&str>) -> Self {
        let mut dead: HashSet<String> = nodes.iter().map(|node| (*node).to_owned()).collect();
        let mut deleted: HashSet<String> = HashSet::new();
        let mut touched: Vec<String> = Vec::new();
        let mut queue: Vec<String> = dead.iter().cloned().collect();
        while let Some(id) = queue.pop() {
            for referrer in document.referrers(id.as_str()) {
                let relationship = referrer.holder();
                if !relationship
                    .kind()
                    .is_a(AbstractClass::AssertedRelationship)
                {
                    continue;
                }
                let relationship_id = relationship.id().as_str();
                if dead.contains(relationship_id) {
                    continue;
                }
                let is_dead = |end: &ElementId| dead.contains(end.as_str());
                let end_dead = relationship.target().is_some_and(is_dead)
                    || relationship.reasoning().is_some_and(is_dead);
                let sources_dead = !relationship.sources().is_empty()
                    && relationship.sources().iter().all(is_dead);
                // Only an inference R16 would hide a placeholder in: any other
                // would draw the placeholder W20 adds as a Goal nobody asked for.
                let keeps_strategy = relationship
                    .reasoning()
                    .is_some_and(|reasoning| strategies.contains(reasoning.as_str()))
                    && can_hold_placeholder(document, relationship);
                if end_dead || (sources_dead && !keeps_strategy) {
                    dead.insert(relationship_id.to_owned());
                    deleted.insert(relationship_id.to_owned());
                    queue.push(relationship_id.to_owned());
                } else if sources_dead {
                    touched.push(relationship_id.to_owned());
                }
            }
        }
        let mut held: Vec<String> = Vec::new();
        for id in touched {
            if !deleted.contains(&id) && !held.contains(&id) {
                held.push(id);
            }
        }
        Self { deleted, held }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{generated, reference};
    use super::removal;
    use crate::view::view;

    #[test]
    fn every_removal_lists_what_it_did_before_the_index() {
        // H4: what goes with each node is listed in the order it was,
        // refusals and all.
        let mut cases = generated::samples();
        cases.push(("generated".to_owned(), generated::case(300), "en"));
        for (name, document, language) in &cases {
            let shown = view(document, language);
            for node in &shown.nodes {
                let indexed = removal(document, &shown, &node.id);
                let searched = reference::with(|| removal(document, &shown, &node.id));
                assert_eq!(indexed, searched, "{name}: {}", node.id);
            }
        }
    }
}
