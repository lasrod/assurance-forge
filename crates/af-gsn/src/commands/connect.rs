//! Giving a node another parent (W47 to W50 in
//! `docs/standards/sacm-gsn-mapping.md`), which GSN v3 allows: "one element
//! can have multiple parents and children" (§1:2.2.2).
//!
//! [`connect_targets`] answers, for a node, where it may be connected and
//! why not elsewhere, which the interface shows while the user chooses;
//! [`connect_node`] makes the connection, as one `sacm::edit::batch`.
//!
//! A connection adds one line of the diagram. The node, its text, what is
//! under it and every line it already has stay as they are. The new line is
//! of the kind its lines are: what supports gets a support line, and what is
//! context a context line.

use std::collections::HashSet;

use sacm::edit::{
    self, AddReference, BatchError, BatchMutation, CreateAssertedContext, CreateAssertedEvidence,
    CreateAssertedInference, DeleteElement, EditError, RemoveReference, SetAssertionDeclaration,
};
use sacm::model::{AssertionDeclaration, Document, ElementId, LangString, ReferenceEnd};

use super::move_node::{Strategies, Under};
use super::named::{Names, deleted_by, unnamed};
use super::{AddError, Nodes, Refusal, argument_package, changeable, held_place, package_of};
use crate::view::{EdgeKind, NodeKind, View};

/// Whether one node can take the node connected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectTarget {
    /// The SACM id of the node.
    pub node: String,
    /// Why the node cannot be connected under it, or `None` when it can.
    pub refusal: Option<Refusal>,
    /// Connecting there also clears this Goal's undeveloped decorator (W11).
    pub develops: bool,
    /// The relationship that gains the node as a source and keeps its
    /// description, written for the sources it had (W25, W50, #937): said,
    /// so it is not kept unseen. Empty when refused.
    pub described: Vec<String>,
    /// With [`Refusal::Entangled`], the line it is refused for, as a
    /// move's (#940).
    pub held: Option<super::HeldLine>,
}

/// Where a node may be connected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectTargets {
    /// Every node of the view, in its order.
    pub nodes: Vec<ConnectTarget>,
}

/// What a connection made.
#[derive(Clone, Debug)]
pub struct Connected {
    /// What libSACM changed.
    pub mutation: BatchMutation,
}

/// Where the node `id` may be connected, where `view` is the view of
/// `document` as it is.
///
/// # Errors
///
/// Why the node cannot be connected at all (W47): [`Refusal::NotANode`],
/// [`Refusal::KindUnknown`], [`Refusal::NotConnectable`],
/// [`Refusal::BallHasOneParent`],
/// [`Refusal::UnderNone`], [`Refusal::JoinNotMoved`] or
/// [`Refusal::NoPackage`].
pub fn connect_targets(
    document: &Document,
    view: &View,
    id: &str,
) -> Result<ConnectTargets, Refusal> {
    let connector = Connector::of(document, view, id)?;
    let under = Under::of(view, id);
    let strategies = Strategies::of(document, view);
    let index = Nodes::of(view);
    let names = Names::new(document);
    let nodes = view
        .nodes
        .iter()
        .map(|node| {
            // What a place is offered with is what the connection would do:
            // its steps are worked out too, so a place W50 refuses is refused
            // here and not only once the connection is made.
            let (answer, held) = super::held_by(|| {
                connector
                    .onto(document, &index, &under, &strategies, &node.id)
                    .and_then(|develops| {
                        connector
                            .steps(document, view, &strategies, &node.id, develops)
                            .and_then(|(steps, premises)| {
                                names.unnamed(deleted_by(&steps))?;
                                Ok((develops, super::described(document, &premises)))
                            })
                    })
            });
            match answer {
                Ok((develops, described)) => ConnectTarget {
                    node: node.id.clone(),
                    refusal: None,
                    develops,
                    described,
                    held: None,
                },
                Err(refusal) => ConnectTarget {
                    node: node.id.clone(),
                    refusal: Some(refusal),
                    develops: false,
                    described: Vec::new(),
                    held,
                },
            }
        })
        .collect();
    Ok(ConnectTargets { nodes })
}

/// Connects the node `id` under the node `to`, as [`connect_targets`] says.
///
/// # Errors
///
/// What [`connect_targets`] refuses, as [`AddError::Refused`], among them
/// [`Refusal::Entangled`] when something makes a claim about the inference
/// the node would be added to (W50); [`AddError::Edit`] when libSACM refused
/// an operation, which is a fault in these rules. The document is then
/// unchanged.
pub fn connect_node(
    document: &mut Document,
    view: &View,
    id: &str,
    to: &str,
) -> Result<Connected, AddError> {
    let connector = Connector::of(document, view, id).map_err(AddError::Refused)?;
    let under = Under::of(view, id);
    let strategies = Strategies::of(document, view);
    let develops = connector
        .onto(document, &Nodes::of(view), &under, &strategies, to)
        .map_err(AddError::Refused)?;
    let (steps, _) = connector
        .steps(document, view, &strategies, to, develops)
        .map_err(AddError::Refused)?;
    // #799: the place a Strategy held is not deleted while XMI metadata
    // names it, as the menu says.
    unnamed(document, deleted_by(&steps)).map_err(AddError::Refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for step in steps {
            tx.apply(step)?;
        }
        Ok(())
    })
    .map_err(|error| match error.error() {
        // W50: something the plan did not see refers to the inference.
        EditError::Referenced { .. } | EditError::NotEmpty { .. } => {
            AddError::Refused(Refusal::Entangled)
        }
        _ => AddError::Edit(error),
    })?;
    Ok(Connected { mutation })
}

/// How the node is joined to what it is drawn under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// By `SupportedBy`.
    Support,
    /// By `InContextOf`.
    Context,
}

/// A node that may be connected, and how it is joined now.
struct Connector {
    id: ElementId,
    kind: NodeKind,
    role: Role,
    /// The nodes it is drawn under.
    parents: HashSet<String>,
    package: ElementId,
}

impl Connector {
    /// W47: the node, and the lines it is drawn under.
    fn of(document: &Document, view: &View, id: &str) -> Result<Connector, Refusal> {
        let node = view
            .nodes
            .iter()
            .find(|node| node.id == id)
            .ok_or(Refusal::NotANode)?;
        match node.kind {
            NodeKind::Neutral | NodeKind::Module | NodeKind::Contract => {
                return Err(Refusal::KindUnknown);
            }
            // A Strategy's second parent would be one reasoning on two
            // inferences, which E1 does not draw as one node.
            NodeKind::Strategy => return Err(Refusal::NotConnectable),
            // W83: a choice is the reasoning of one inference, as a
            // Strategy is.
            NodeKind::Choice => return Err(Refusal::AtChoice),
            _ => {}
        }
        // A counter goal or counter evidence challenges one thing (W32).
        if view
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == id)
        {
            return Err(Refusal::NotConnectable);
        }
        let element = document.get(id).ok_or(Refusal::NotANode)?;
        let package = package_of(element)?;
        let above: Vec<_> = view
            .edges
            .iter()
            .filter(|edge| edge.kind != EdgeKind::Challenge && edge.to == id && edge.from != id)
            .collect();
        if above.is_empty() {
            return Err(Refusal::UnderNone);
        }
        // PT7: a ball decorates the node's one line (R18, W55); a second
        // would leave the tag saying nothing (AF-VIEW-017).
        if super::multiplicity::has_ball(element) {
            return Err(Refusal::BallHasOneParent);
        }
        // Every line it has is of one kind GSN allows it, from a parent GSN
        // allows: the new line is of that kind. A line GSN does not allow, or
        // a neutral one, is not copied (the repair is the Problems panel's).
        let kind_of = |id: &str| {
            view.nodes
                .iter()
                .find(|node| node.id == id)
                .map(|node| node.kind)
        };
        let role_of = |edge: &&crate::view::Edge| {
            let parent = kind_of(&edge.from)?;
            match (edge.kind, node.kind, parent) {
                (EdgeKind::SupportedBy, NodeKind::Goal, NodeKind::Goal | NodeKind::Strategy)
                | (
                    EdgeKind::SupportedBy,
                    NodeKind::Solution | NodeKind::ModuleReference | NodeKind::ContractReference,
                    NodeKind::Goal,
                ) => Some(Role::Support),
                (
                    EdgeKind::InContextOf,
                    NodeKind::Context
                    | NodeKind::Assumption
                    | NodeKind::Justification
                    | NodeKind::ModuleReference,
                    NodeKind::Goal | NodeKind::Strategy,
                ) => Some(Role::Context),
                _ => None,
            }
        };
        let mut roles = above.iter().map(role_of);
        let role = roles.next().flatten().ok_or(Refusal::JoinNotMoved)?;
        if roles.any(|other| other != Some(role)) {
            return Err(Refusal::JoinNotMoved);
        }
        Ok(Connector {
            id: element.id().clone(),
            kind: node.kind,
            role,
            parents: above.iter().map(|edge| edge.from.clone()).collect(),
            package,
        })
    }

    /// W48: whether the node may be connected under `to`, and whether that
    /// develops the Goal it goes under (W11).
    fn onto(
        &self,
        document: &Document,
        nodes: &Nodes<'_>,
        under: &Under<'_>,
        strategies: &Strategies,
        to: &str,
    ) -> Result<bool, Refusal> {
        // §1:2.2.2: no loop. What is under the node, by any line, cannot be
        // above it too.
        if under.drawn.contains(to) {
            return Err(Refusal::UnderItself);
        }
        if self.parents.contains(to) {
            return Err(Refusal::AlreadyThere);
        }
        // Looked up, not searched for: a search of every node for each
        // place made the menu grow with the square of the case (H4).
        let node = nodes.get(to).ok_or(Refusal::NotANode)?;
        // W61 (MX8): nothing goes under an away element.
        if node.away.is_some() {
            return Err(Refusal::UnderAway);
        }
        let develops = match node.kind {
            NodeKind::Neutral | NodeKind::Module | NodeKind::Contract => {
                return Err(Refusal::KindUnknown);
            }
            // W83: an alternative is added under a choice, not connected.
            NodeKind::Choice => return Err(Refusal::AtChoice),
            NodeKind::Solution
            | NodeKind::Context
            | NodeKind::Assumption
            | NodeKind::Justification => return Err(Refusal::Leaf),
            // Table 1:4-2: nothing goes under a module or contract reference.
            NodeKind::ModuleReference | NodeKind::ContractReference => {
                return Err(Refusal::UnderReference);
            }
            // W70 (§1:4.3.2): nothing supports a goal to be supported by
            // contract in its module.
            NodeKind::Goal if self.role == Role::Support && node.supported_by_contract => {
                return Err(Refusal::ContractGoalSupported);
            }
            NodeKind::Goal if self.role == Role::Support && node.undeveloped && node.defeated => {
                // DF8: developing it would write the declaration of a
                // defeated Goal, which says `defeated` until the defeat is
                // cleared.
                return Err(Refusal::Defeated);
            }
            NodeKind::Goal => self.role == Role::Support && node.undeveloped,
            NodeKind::Strategy => {
                if self.role == Role::Support {
                    // GSN: a Strategy is supported only by Goals.
                    if self.kind != NodeKind::Goal {
                        return Err(Refusal::NotUnderStrategy);
                    }
                    if !strategies.one.contains_key(to) {
                        return Err(Refusal::NoOneInference);
                    }
                }
                false
            }
        };
        let element = document.get(to).ok_or(Refusal::NotANode)?;
        if argument_package(element).as_ref() != Some(&self.package) {
            return Err(Refusal::OtherPackage);
        }
        // #954: a place GSN would take, which closes a circle through an
        // ACP; asked last, so a place no node of the kind could take gives
        // that reason.
        if under.held.contains(to) {
            return Err(Refusal::ConfidenceOfItself);
        }
        Ok(develops)
    }

    /// W49, W50: the operations of the connection, in order, and the
    /// relationship that stays and gains the node as a source.
    fn steps(
        &self,
        document: &Document,
        view: &View,
        strategies: &Strategies,
        to: &str,
        develops: bool,
    ) -> Result<(Vec<edit::Operation>, Vec<ElementId>), Refusal> {
        let to = document.get(to).ok_or(Refusal::NotANode)?.id().clone();
        let mut steps: Vec<edit::Operation> = Vec::new();
        let mut premises: Vec<ElementId> = Vec::new();
        let to_strategy = match (self.role, self.kind) {
            (Role::Support, NodeKind::Goal) => strategies.one.get(to.as_str()),
            _ => None,
        };
        if let Some(inference) = to_strategy {
            // W50: a claim about "A and B support C", or its declaration,
            // is not one about "A, B and D support C" (#937).
            changeable(document, inference)?;
            premises.push(inference.clone());
            steps.push(
                AddReference::new(inference.clone(), ReferenceEnd::Source, self.id.clone()).into(),
            );
            // W3: the place the Strategy held is taken.
            if let Some((claim, _tag)) = held_place(document, view, inference) {
                steps.push(
                    RemoveReference::new(inference.clone(), ReferenceEnd::Source, claim.clone())
                        .into(),
                );
                steps.push(DeleteElement::new(claim).into());
            }
        } else {
            let package = self.package.clone();
            let name = LangString::default();
            let source = [self.id.clone()];
            steps.push(match (self.role, self.kind) {
                (Role::Context, _) => {
                    CreateAssertedContext::new(package, name, source, to.clone()).into()
                }
                // R9, R27, R28: evidence, as a reference is written (W68).
                (
                    Role::Support,
                    NodeKind::Solution | NodeKind::ModuleReference | NodeKind::ContractReference,
                ) => CreateAssertedEvidence::new(package, name, source, to.clone()).into(),
                (Role::Support, _) => {
                    CreateAssertedInference::new(package, name, source, to.clone()).into()
                }
            });
        }
        // W11.
        if develops {
            steps.push(SetAssertionDeclaration::new(to, AssertionDeclaration::Asserted).into());
        }
        Ok((steps, premises))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{generated, reference};
    use super::connect_targets;
    use crate::view::view;

    #[test]
    fn every_node_may_be_connected_where_it_could_before_the_index() {
        // H4: the places looked up give every node's Connect… targets as
        // the places searched for did, refusals and all.
        let mut cases = generated::samples();
        cases.push(("generated".to_owned(), generated::case(300), "en"));
        for (name, document, language) in &cases {
            let shown = view(document, language);
            for node in &shown.nodes {
                let indexed = connect_targets(document, &shown, &node.id);
                let searched = reference::with(|| connect_targets(document, &shown, &node.id));
                assert_eq!(indexed, searched, "{name}: {}", node.id);
            }
        }
    }
}
