//! Moving a node, with what is under it only through it, into another
//! module (W105 in `docs/standards/sacm-gsn-mapping.md`; #1359, which
//! amends MX12 (a) of `docs/roadmap/modular-extension.md`).
//!
//! [`module_targets`] answers, for a node, which modules of the case may
//! take it and why each other one cannot, which the dialog lists;
//! [`move_to_module`] makes the move, as one `sacm::edit::batch` of
//! libSACM's `MoveElement`, which keeps every id.
//!
//! What moves is the node and what the diagram draws under it only through
//! it: what it is supported by, in the context of, and challenged by, as a
//! removal spreads (W18), but only what is in the node's own module. A node
//! also drawn under one that stays, stays. The parent stays, and every line
//! stays as it is: the line to the parent now joins two modules, as MX12
//! reads one, and is held by the moved node's module, as 29 of the 30
//! samples hold such a line (#1359, decision 3). A relationship moves with
//! the Strategy that is its reasoning, or, with none, when every source it
//! has moves; one that also draws the line of a node that stays without
//! being its Strategy's, stays where it is.
//!
//! Nothing of the argument changes but the package each moved element is
//! held in: no id, text, reference or relationship.

use std::collections::{HashMap, HashSet};

use af_terms::scope::pattern_package_of;
use sacm::edit::{self, BatchError, BatchMutation, MoveElement};
use sacm::model::{AbstractClass, Document, ElementId, ElementKind as SacmKind, ReferenceEnd};

use super::{AddError, Refusal};
use crate::view::{
    Code, EdgeKind, Node, NodeKind, View, holds_modules, in_hidden_holder, is_contract_module,
    module_identifier,
};

/// One module of the case, and whether it can take the node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleTarget {
    /// Its SACM id: an argument package, or a contract module.
    pub package: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    /// Why the node cannot be moved into it, or `None` when it can.
    pub refusal: Option<Refusal>,
}

/// Where a node may be moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleTargets {
    /// The module the node is in.
    pub from: String,
    /// The nodes that move: the node first, then what goes with it, each
    /// after a node it is drawn under.
    pub nodes: Vec<String>,
    /// Every module of the case, in document order: the argument packages
    /// the view draws as modules, and the contract modules, those of a
    /// pattern's copy included, each with why it cannot take the node.
    pub modules: Vec<ModuleTarget>,
}

/// What a move made.
#[derive(Clone, Debug)]
pub struct MovedToModule {
    /// The nodes moved, as [`ModuleTargets::nodes`].
    pub nodes: Vec<String>,
    /// What libSACM changed.
    pub mutation: BatchMutation,
}

/// Which modules may take the node `id`, where `view` is the whole case's
/// view of `document` as it is.
///
/// # Errors
///
/// Why the node cannot be moved at all: [`Refusal::NotANode`] for an id
/// the view draws as no node; [`Refusal::InContractModule`] for a node of a
/// contract module (W74), [`Refusal::InPatternPackage`] for one of a
/// pattern's copy (TP14), [`Refusal::NoPackage`] for one in no module, and
/// [`Refusal::MovePublic`] when it, or a node that goes with it, is public
/// (R26): its interface would publish an element of another module.
pub fn module_targets(
    document: &Document,
    view: &View,
    id: &str,
) -> Result<ModuleTargets, Refusal> {
    let plan = Plan::of(document, view, id)?;
    let modules = modules(document)
        .into_iter()
        .map(|package| ModuleTarget {
            identifier: module_identifier(document, &package).unwrap_or_else(|| package.clone()),
            refusal: plan.takes(document, view, &package).err(),
            package,
        })
        .collect();
    Ok(ModuleTargets {
        from: plan.from.clone(),
        nodes: plan.nodes.clone(),
        modules,
    })
}

/// Moves the node `id`, with what goes with it, into the module `module`,
/// as [`module_targets`] says: one batch, one undo step.
///
/// # Errors
///
/// What [`module_targets`] refuses for the node, and for the module:
/// [`Refusal::AlreadyThere`] for the node's own module;
/// [`Refusal::NotAModule`] for an id of no module;
/// [`Refusal::ContractOwnElement`] for a contract module, which holds no
/// element of its own (W74); [`Refusal::InPatternPackage`] for a module of
/// a pattern's copy; [`Refusal::HoldsModules`] for a module of modules
/// (MX21 a); [`Refusal::ModuleIdentifierTaken`] where the module has a node
/// with the identifier of one that moves (GSN v3 §1:4.2.2); and
/// [`Refusal::AwayOwnModule`] where an away element would then cite an
/// element of its own module (R22). [`AddError::Edit`] when libSACM refused
/// an operation, which is a fault in these rules. The document is then
/// unchanged.
pub fn move_to_module(
    document: &mut Document,
    view: &View,
    id: &str,
    module: &str,
) -> Result<MovedToModule, AddError> {
    let plan = Plan::of(document, view, id).map_err(AddError::Refused)?;
    if !modules(document).iter().any(|package| package == module) {
        return Err(AddError::Refused(Refusal::NotAModule));
    }
    plan.takes(document, view, module)
        .map_err(AddError::Refused)?;
    let elements = plan.elements(document);
    let target = ElementId::from(module);
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for element in &elements {
            tx.apply(MoveElement::new(element.clone(), target.clone()))?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(MovedToModule {
        nodes: plan.nodes,
        mutation,
    })
}

/// The modules of the case, in document order: every argument package the
/// view draws as a module (none R15 keeps out inside an interface or a case
/// package's binding), and every contract module it draws.
fn modules(document: &Document) -> Vec<String> {
    document
        .elements()
        .filter(|element| {
            (element.kind() == SacmKind::ArgumentPackage && !in_hidden_holder(*element))
                || is_contract_module(*element)
        })
        .map(|element| element.id().as_str().to_owned())
        .collect()
}

/// A move worked out for the node, before a module is chosen.
struct Plan {
    /// The module the node is in.
    from: String,
    /// The nodes that move, as [`ModuleTargets::nodes`].
    nodes: Vec<String>,
    /// The relationships that move with them.
    relationships: HashSet<String>,
    /// The elements the view does not draw that move with them: the
    /// placeholder a moved inference holds (W20), and a description only
    /// moved relationships name (R17).
    held: HashSet<String>,
}

impl Plan {
    fn of(document: &Document, view: &View, id: &str) -> Result<Plan, Refusal> {
        let by_id: HashMap<&str, &Node> = view
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node))
            .collect();
        let node = *by_id.get(id).ok_or(Refusal::NotANode)?;
        let element = document.get(id).ok_or(Refusal::NotANode)?;
        if pattern_package_of(document, element).is_some() {
            return Err(Refusal::InPatternPackage);
        }
        if node.contract.is_some() {
            return Err(Refusal::InContractModule);
        }
        let from = node.module.clone().ok_or(Refusal::NoPackage)?;
        let mine = |other: &str| {
            by_id
                .get(other)
                .is_some_and(|node| node.module.as_deref() == Some(from.as_str()))
        };

        // What each node is drawn under, as a removal reads it (W18): the
        // node an edge leaves, or, for a challenge, what it challenges, a
        // node or a relationship.
        let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
        for edge in &view.edges {
            let (child, parent) = if edge.kind == EdgeKind::Challenge {
                (edge.from.as_str(), edge.to.as_str())
            } else {
                (edge.to.as_str(), edge.from.as_str())
            };
            if child != parent {
                parents.entry(child).or_default().push(parent);
            }
        }
        let placeholders: HashSet<&str> = view
            .unplaced
            .iter()
            .filter(|item| item.code == Code::Placeholder)
            .map(|item| item.id.as_str())
            .collect();

        // The node, then each node of its module all of whose parents move,
        // until no more do; the relationships with them worked out again
        // each round, as a challenge of a line moves when the line does.
        let mut nodes: Vec<&str> = vec![id];
        let mut moving: HashSet<&str> = HashSet::from([id]);
        let mut relationships = moved_relationships(document, &moving, &placeholders, &from);
        loop {
            let mut grew = false;
            for candidate in &view.nodes {
                let candidate = candidate.id.as_str();
                if moving.contains(candidate) || !mine(candidate) {
                    continue;
                }
                let Some(above) = parents.get(candidate) else {
                    continue;
                };
                if above
                    .iter()
                    .all(|parent| moving.contains(parent) || relationships.contains(*parent))
                {
                    nodes.push(candidate);
                    moving.insert(candidate);
                    grew = true;
                }
            }
            if !grew {
                break;
            }
            relationships = moved_relationships(document, &moving, &placeholders, &from);
        }

        // R26: a public node is cited by its module's interface, which would
        // then publish an element of another module: refused, saying so.
        if nodes
            .iter()
            .any(|each| by_id.get(each).is_some_and(|node| node.public))
        {
            return Err(Refusal::MovePublic);
        }

        // What the view does not draw that moves with them: a placeholder
        // a moved inference holds (W20), and a description only moved
        // relationships name (R17), each of the node's module.
        let mut held: HashSet<String> = HashSet::new();
        for relationship in &relationships {
            let Some(relationship) = document.get(relationship.as_str()) else {
                continue;
            };
            for source in relationship.sources() {
                if placeholders.contains(source.as_str())
                    && in_module(document, source.as_str(), &from)
                {
                    held.insert(source.as_str().to_owned());
                }
            }
        }
        for description in &view.descriptions {
            let referrers = document.referrers(description.id.as_str());
            let only_moved = !referrers.is_empty()
                && referrers.iter().all(|referrer| {
                    referrer.end() == ReferenceEnd::MetaClaim
                        && relationships.contains(referrer.holder().id().as_str())
                });
            if only_moved && in_module(document, description.id.as_str(), &from) {
                held.insert(description.id.clone());
            }
        }

        let nodes = ordered(id, &nodes, &parents);
        Ok(Plan {
            from: from.clone(),
            nodes: nodes.into_iter().map(str::to_owned).collect(),
            relationships,
            held,
        })
    }

    /// Whether the nodes may go into `module`, as [`move_to_module`] says.
    fn takes(&self, document: &Document, view: &View, module: &str) -> Result<(), Refusal> {
        if module == self.from {
            return Err(Refusal::AlreadyThere);
        }
        let Some(package) = document.get(module) else {
            return Err(Refusal::NotAModule);
        };
        if pattern_package_of(document, package).is_some() {
            return Err(Refusal::InPatternPackage);
        }
        if is_contract_module(package) {
            return Err(Refusal::ContractOwnElement);
        }
        if holds_modules(package) {
            return Err(Refusal::HoldsModules);
        }
        let moving: HashSet<&str> = self.nodes.iter().map(String::as_str).collect();
        // GSN v3 §1:4.2.2: "each argument module has its own namespace for
        // identifiers", so the module may not have one of those that move,
        // counted as AF-GSN-009 counts them (MX22).
        let counted = |node: &&Node| {
            !matches!(node.kind, NodeKind::Neutral | NodeKind::Choice)
                && node.away.is_none()
                && node.reference.is_none()
        };
        let taken: HashSet<&str> = view
            .nodes
            .iter()
            .filter(counted)
            .filter(|node| node.module.as_deref() == Some(module))
            .map(|node| node.identifier.as_str())
            .collect();
        if view.nodes.iter().filter(counted).any(|node| {
            moving.contains(node.id.as_str()) && taken.contains(node.identifier.as_str())
        }) {
            return Err(Refusal::ModuleIdentifierTaken);
        }
        // R22: an away element cites an element of another module. One of
        // the module that cites a node that moves, or one that moves and
        // cites an element of the module, would cite its own module.
        let own_citation = view.nodes.iter().any(|node| {
            node.away.as_ref().is_some_and(|away| {
                away.file.is_none()
                    && ((node.module.as_deref() == Some(module)
                        && moving.contains(away.cites.as_str()))
                        || (moving.contains(node.id.as_str()) && away.package == module))
            })
        });
        if own_citation {
            return Err(Refusal::AwayOwnModule);
        }
        // A module reference that moves into the module it names would
        // name its own module (W68).
        let own_reference = view.nodes.iter().any(|node| {
            moving.contains(node.id.as_str())
                && node
                    .reference
                    .as_ref()
                    .is_some_and(|reference| reference.names == module)
        });
        if own_reference {
            return Err(Refusal::ReferenceNotElsewhere);
        }
        Ok(())
    }

    /// The elements to move, in document order: the nodes, the
    /// relationships and what they hold that the view does not draw. One
    /// inside another that moves goes with it.
    fn elements(&self, document: &Document) -> Vec<ElementId> {
        let all: HashSet<&str> = self
            .nodes
            .iter()
            .chain(&self.relationships)
            .chain(&self.held)
            .map(String::as_str)
            .collect();
        document
            .elements()
            .filter(|element| all.contains(element.id().as_str()))
            .filter(|element| {
                let mut holder = element.parent();
                while let Some(above) = holder {
                    if all.contains(above.id().as_str()) {
                        return false;
                    }
                    holder = above.parent();
                }
                true
            })
            .map(|element| element.id().clone())
            .collect()
    }
}

/// Whether the element `id` is held in the module `module`, nearest first.
fn in_module(document: &Document, id: &str, module: &str) -> bool {
    crate::view::argument_package_of(document, id).as_deref() == Some(module)
}

/// The relationships of the module `from` that move with the nodes
/// `moving`: one whose reasoning, a Strategy, moves; one with no reasoning
/// whose every source moves or is a placeholder (W20), at least one
/// moving; and, worked out again until no more do, one whose sources are
/// such relationships, such as a challenge of a line that moves.
fn moved_relationships(
    document: &Document,
    moving: &HashSet<&str>,
    placeholders: &HashSet<&str>,
    from: &str,
) -> HashSet<String> {
    let mut moved: HashSet<String> = HashSet::new();
    loop {
        let mut grew = false;
        let mut queue: Vec<&str> = moving.iter().copied().collect();
        queue.extend(moved.iter().map(String::as_str));
        let mut found: Vec<String> = Vec::new();
        for id in queue {
            for referrer in document.referrers(id) {
                let relationship = referrer.holder();
                let relationship_id = relationship.id().as_str();
                if !relationship
                    .kind()
                    .is_a(AbstractClass::AssertedRelationship)
                    || moved.contains(relationship_id)
                    || found.iter().any(|each| each == relationship_id)
                    || !in_module(document, relationship_id, from)
                {
                    continue;
                }
                let goes =
                    |end: &ElementId| moving.contains(end.as_str()) || moved.contains(end.as_str());
                let takes = match relationship.reasoning() {
                    Some(reasoning) => goes(reasoning),
                    None => {
                        let sources = relationship.sources();
                        sources.iter().any(goes)
                            && sources.iter().all(|source| {
                                goes(source) || placeholders.contains(source.as_str())
                            })
                    }
                };
                if takes {
                    found.push(relationship_id.to_owned());
                }
            }
        }
        for relationship in found {
            grew |= moved.insert(relationship);
        }
        if !grew {
            return moved;
        }
    }
}

/// `nodes`, listed from the node chosen down, each after a node it is drawn
/// under that also moves, as a removal lists what it takes.
fn ordered<'v>(
    id: &'v str,
    nodes: &[&'v str],
    parents: &HashMap<&'v str, Vec<&'v str>>,
) -> Vec<&'v str> {
    let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
    for candidate in nodes {
        for parent in parents.get(candidate).into_iter().flatten() {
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
