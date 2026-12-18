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
    Code, EdgeKind, ModuleNames, Node, NodeKind, View, holds_modules, in_hidden_holder,
    is_contract_module,
};

/// One module of the case, and whether it can take the node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleTarget {
    /// Its SACM id: an argument package, or a contract module.
    pub package: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    /// With [`Refusal::AwayOwnModule`]: the identifier of an away element
    /// that would cite its own module, for the reason to name it.
    pub away: Option<String>,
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
/// the view draws as no node; [`Refusal::AtChoice`] for a choice, which
/// stays with the Goal its alternatives support (W83), and
/// [`Refusal::KindUnknown`] for a node drawn neutral, as Move refuses
/// them (W21); [`Refusal::InContractModule`] for a node of a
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
    let fit = Fit::of(&plan, view);
    let names = ModuleNames::new(document);
    let modules = modules(document)
        .into_iter()
        .map(|package| {
            let refusal = plan.takes(document, &fit, &package).err();
            ModuleTarget {
                identifier: document
                    .get(&package)
                    .map_or_else(|| package.clone(), |module| names.identifier(module)),
                away: (refusal == Some(Refusal::AwayOwnModule))
                    .then(|| fit.own_citation.get(&package).cloned())
                    .flatten(),
                refusal,
                package,
            }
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
    plan.takes(document, &Fit::of(&plan, view), module)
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
        // As Move refuses them (W21, W83): a node drawn neutral, whose kind
        // the reading rules could not name, and a choice, which stays with
        // the Goal its alternatives support.
        if node.kind == NodeKind::Neutral {
            return Err(Refusal::KindUnknown);
        }
        if node.kind == NodeKind::Choice {
            return Err(Refusal::AtChoice);
        }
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
        // node or a relationship; and, the other way, what is drawn under
        // each.
        let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
        for edge in &view.edges {
            let (child, parent) = if edge.kind == EdgeKind::Challenge {
                (edge.from.as_str(), edge.to.as_str())
            } else {
                (edge.to.as_str(), edge.from.as_str())
            };
            if child != parent {
                parents.entry(child).or_default().push(parent);
                children.entry(parent).or_default().push(child);
            }
        }
        let placeholders: HashSet<&str> = view
            .unplaced
            .iter()
            .filter(|item| item.code == Code::Placeholder)
            .map(|item| item.id.as_str())
            .collect();

        // The node, then each node of its module all of whose parents move,
        // until no more do, with the relationships that move with them
        // grown as they grow, as a challenge of a line moves when the line
        // does. Each node or relationship that starts to move is looked at
        // once: what refers to it, and what is drawn under it.
        let mut nodes: Vec<&str> = vec![id];
        let mut moving: HashSet<&str> = HashSet::from([id]);
        let mut relationships: HashSet<String> = HashSet::new();
        let mut queue: Vec<String> = vec![id.to_owned()];
        while let Some(next) = queue.pop() {
            let grown = grow_relationships(
                document,
                &moving,
                &mut relationships,
                &next,
                &placeholders,
                &from,
            );
            queue.extend(grown);
            for candidate in children.get(next.as_str()).into_iter().flatten().copied() {
                if moving.contains(candidate) || !mine(candidate) {
                    continue;
                }
                let above = parents.get(candidate).map_or(&[][..], Vec::as_slice);
                if above
                    .iter()
                    .all(|parent| moving.contains(parent) || relationships.contains(*parent))
                {
                    nodes.push(candidate);
                    moving.insert(candidate);
                    queue.push(candidate.to_owned());
                }
            }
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

    /// Whether the nodes may go into `module`, as [`move_to_module`] says,
    /// with `fit` worked out for this plan once for every module.
    fn takes(&self, document: &Document, fit: &Fit, module: &str) -> Result<(), Refusal> {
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
        if fit.identifiers.get(module).is_some_and(|taken| {
            fit.moving_identifiers
                .iter()
                .any(|identifier| taken.contains(identifier))
        }) {
            return Err(Refusal::ModuleIdentifierTaken);
        }
        if fit.own_citation.contains_key(module) {
            return Err(Refusal::AwayOwnModule);
        }
        if fit.own_reference.contains(module) {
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

/// What decides whether a module may take a plan's nodes, read from the
/// view once for every module.
struct Fit {
    /// GSN v3 §1:4.2.2: "each argument module has its own namespace for
    /// identifiers". Each module's identifiers, counted as AF-GSN-009
    /// counts them (MX22).
    identifiers: HashMap<String, HashSet<String>>,
    /// The identifiers of the nodes that move, counted alike.
    moving_identifiers: Vec<String>,
    /// R22: an away element cites an element of another module. The
    /// modules where one would then cite its own module: one of the module
    /// cites a node that moves, or one that moves cites the module.
    /// Each with the identifier of the first such away element.
    own_citation: HashMap<String, String>,
    /// W68: the modules a module reference that moves names, which it
    /// would then be in.
    own_reference: HashSet<String>,
}

impl Fit {
    fn of(plan: &Plan, view: &View) -> Fit {
        let moving: HashSet<&str> = plan.nodes.iter().map(String::as_str).collect();
        let counted = |node: &Node| {
            !matches!(node.kind, NodeKind::Neutral | NodeKind::Choice)
                && node.away.is_none()
                && node.reference.is_none()
        };
        let mut fit = Fit {
            identifiers: HashMap::new(),
            moving_identifiers: Vec::new(),
            own_citation: HashMap::new(),
            own_reference: HashSet::new(),
        };
        for node in &view.nodes {
            let moves = moving.contains(node.id.as_str());
            if counted(node) {
                if let Some(module) = &node.module {
                    fit.identifiers
                        .entry(module.clone())
                        .or_default()
                        .insert(node.identifier.clone());
                }
                if moves {
                    fit.moving_identifiers.push(node.identifier.clone());
                }
            }
            if let Some(away) = node.away.as_ref().filter(|away| away.file.is_none()) {
                if moving.contains(away.cites.as_str()) {
                    if let Some(module) = &node.module {
                        fit.own_citation
                            .entry(module.clone())
                            .or_insert_with(|| node.identifier.clone());
                    }
                }
                if moves {
                    fit.own_citation
                        .entry(away.package.clone())
                        .or_insert_with(|| node.identifier.clone());
                }
            }
            if let Some(reference) = node.reference.as_ref().filter(|_| moves) {
                fit.own_reference.insert(reference.names.clone());
            }
        }
        fit
    }
}

/// Whether the element `id` is held in the module `module`, nearest first.
fn in_module(document: &Document, id: &str, module: &str) -> bool {
    crate::view::argument_package_of(document, id).as_deref() == Some(module)
}

/// Adds to `moved` the relationships of the module `from` that move now
/// that `id`, a node or a relationship, does, and answers them: one whose
/// reasoning, a Strategy, moves; one with no reasoning whose every source
/// moves or is a placeholder (W20), at least one moving; and, as each is
/// added, one whose sources are such relationships, such as a challenge of
/// a line that moves. A relationship can only start to move when one of
/// its ends does, so looking at what refers to each that starts to move,
/// once, finds them all.
fn grow_relationships(
    document: &Document,
    moving: &HashSet<&str>,
    moved: &mut HashSet<String>,
    id: &str,
    placeholders: &HashSet<&str>,
    from: &str,
) -> Vec<String> {
    let mut grown: Vec<String> = Vec::new();
    let mut queue: Vec<String> = vec![id.to_owned()];
    while let Some(next) = queue.pop() {
        for referrer in document.referrers(next.as_str()) {
            let relationship = referrer.holder();
            let relationship_id = relationship.id().as_str();
            if !relationship
                .kind()
                .is_a(AbstractClass::AssertedRelationship)
                || moved.contains(relationship_id)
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
                        && sources
                            .iter()
                            .all(|source| goes(source) || placeholders.contains(source.as_str()))
                }
            };
            if takes {
                moved.insert(relationship_id.to_owned());
                queue.push(relationship_id.to_owned());
                grown.push(relationship_id.to_owned());
            }
        }
    }
    grown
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
