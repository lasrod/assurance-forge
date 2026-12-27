//! Giving a node another parent (W47 to W50 in
//! `docs/standards/sacm-gsn-mapping.md`), which GSN v3 allows: "one element
//! can have multiple parents and children" (§1:2.2.2); or its first, when it
//! is joined to nothing (W47 since #1324); and connecting a child from the
//! parent (W96, #1324).
//!
//! [`connect_targets`] answers, for a node, where it may be connected and
//! why not elsewhere, which the interface shows while the user chooses;
//! [`connect_node`] makes the connection, as one `sacm::edit::batch`.
//! [`connect_children`] answers the same from the parent's side, for every
//! node at once, and [`connect_child`] makes it: a node of the parent's
//! module is connected as [`connect_node`] connects it, and an element of
//! another module, drawn in the whole case, is cited by an away element in
//! the parent's module, one joined to nothing there being reused (W60,
//! W66).
//!
//! A connection adds one line of the diagram. The node, its text, what is
//! under it and every line it already has stay as they are. The new line is
//! of the kind its lines are: what supports gets a support line, and what is
//! context a context line. A node joined to nothing gets the line its kind
//! takes, as a move gives one (W22); an away goal or a module reference,
//! which take either, gets the one the user chose (`as_context`).
//!
//! In a contract module (#1629) an away element joined to nothing goes
//! under an away goal there, by the lines W72 lets it be added with; no
//! other connection is made there (W74).

use std::collections::{HashMap, HashSet};

use sacm::edit::{
    self, AddReference, BatchError, BatchMutation, CreateAssertedContext, CreateAssertedEvidence,
    CreateAssertedInference, DeleteElement, EditError, RemoveReference,
};
use sacm::model::{Document, ElementId, LangString, ReferenceEnd};

use super::away::{AwayPlanner, away_join, under_cited};
use super::move_node::{Strategies, Under, above_drawn};
use super::named::{Names, deleted_by, unnamed};
use super::{
    AddError, Added, Nodes, Refusal, argument_package, changeable, held_place, package_of,
};
use crate::across::Circles;
use crate::view::{Edge, EdgeKind, Node, NodeKind, View};

/// Whether one node can take the node connected, or, from the parent's side
/// ([`connect_children`]), whether one node can be connected under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectTarget {
    /// The SACM id of the node.
    pub node: String,
    /// Why the connection cannot be made there by any line, or `None` when
    /// it can.
    pub refusal: Option<Refusal>,
    /// Connecting there by support also clears this Goal's undeveloped
    /// decorator (W11).
    pub develops: bool,
    /// The relationship that gains the node as a source and keeps its
    /// description, written for the sources it had (W25, W50, #937): said,
    /// so it is not kept unseen. Empty when refused.
    pub described: Vec<String>,
    /// With [`Refusal::Entangled`], the line it is refused for, as a
    /// move's (#940).
    pub held: Option<super::HeldLine>,
    /// It may be connected there by a support line.
    pub support: bool,
    /// It may be connected there by a context line. With `support` too, the
    /// user chooses which: an away goal or a module reference joined to
    /// nothing, or an element of another module cited by a new away goal
    /// (#1324).
    pub context: bool,
    /// From the parent's side, for an element of another module: the away
    /// element of the parent's module that cites it and is joined to
    /// nothing, which is connected in its place (W96).
    pub reuses: Option<String>,
    /// From the parent's side, for an element of another module: an away
    /// element citing it is made in the parent's module and connected (W60,
    /// W66, W96).
    pub cites: bool,
}

/// Where a node may be connected, or what may be connected under one.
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
    /// The join chosen, where the node's kind took either and it was joined
    /// to nothing; `None` where its kind or its lines said it.
    pub as_context: Option<bool>,
}

/// What connecting a child made (W96).
#[derive(Clone, Debug)]
pub struct ChildConnected {
    /// The node connected: the child, or the away element connected for it,
    /// reused or made.
    pub element: String,
    /// The join chosen, where the child took either; `None` where its kind
    /// or its lines said it.
    pub as_context: Option<bool>,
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
/// [`Refusal::BallHasOneParent`], [`Refusal::JoinNotMoved`] or
/// [`Refusal::NoPackage`].
pub fn connect_targets(
    document: &Document,
    view: &View,
    id: &str,
) -> Result<ConnectTargets, Refusal> {
    let index = Nodes::of(view);
    let lines = Lines::of(view);
    let connectors = Connector::either(document, &index, &lines, id)?;
    let under = under_connected(document, view, &index, id);
    let citing = citing_parents(view, &index, id);
    let strategies = Strategies::of(document, view);
    let names = Names::new(document);
    let nodes = view
        .nodes
        .iter()
        .map(|node| {
            let circular = Circular {
                drawn: under.drawn.contains(node.id.as_str()),
                support: under.support.contains(node.id.as_str()),
                held: under.held.contains(node.id.as_str()),
                cited: citing.contains(node.id.as_str()),
            };
            answer(
                document,
                view,
                &index,
                &strategies,
                &names,
                &connectors,
                &node.id,
                &node.id,
                circular,
            )
        })
        .collect();
    Ok(ConnectTargets { nodes })
}

/// Connects the node `id` under the node `to`, as [`connect_targets`] says.
///
/// # Errors
///
/// As [`connect_node_as`], for a node whose kind or lines say its join.
pub fn connect_node(
    document: &mut Document,
    view: &View,
    id: &str,
    to: &str,
) -> Result<Connected, AddError> {
    connect_node_as(document, view, id, to, None)
}

/// Connects the node `id` under the node `to`, as [`connect_targets`] says,
/// as context when `as_context` is `Some(true)` and by support when
/// `Some(false)`: read only for a node joined to nothing whose kind takes
/// either line, an away goal or a module reference; any other gets the line
/// its kind or its lines take.
///
/// # Errors
///
/// What [`connect_targets`] refuses, as [`AddError::Refused`], among them
/// [`Refusal::JoinUnsaid`] for a node that takes either line with
/// `as_context` `None`, and [`Refusal::Entangled`] when something makes a
/// claim about the inference the node would be added to (W50);
/// [`AddError::Edit`] when libSACM refused an operation, which is a fault
/// in these rules. The document is then unchanged.
pub fn connect_node_as(
    document: &mut Document,
    view: &View,
    id: &str,
    to: &str,
    as_context: Option<bool>,
) -> Result<Connected, AddError> {
    let index = Nodes::of(view);
    let lines = Lines::of(view);
    let under = under_connected(document, view, &index, id);
    let circular = Circular {
        drawn: under.drawn.contains(to),
        support: under.support.contains(to),
        held: under.held.contains(to),
        cited: citing_parents(view, &index, id).contains(to),
    };
    let connector = match Connector::of(document, &index, &lines, id, as_context) {
        // A node that takes either line goes where only one may with that
        // one; it is asked only where both may (#1324).
        Err(Refusal::JoinUnsaid) => {
            let mut either =
                Connector::either(document, &index, &lines, id).map_err(AddError::Refused)?;
            let target = answer(
                document,
                view,
                &index,
                &Strategies::of(document, view),
                &Names::new(document),
                &either,
                to,
                to,
                circular,
            );
            match (target.support, target.context) {
                (true, true) => return Err(AddError::Refused(Refusal::JoinUnsaid)),
                (false, true) => either.pop(),
                // Support alone, or neither: support, refused there with
                // its reason, as the place is answered.
                _ => either.into_iter().next(),
            }
            .ok_or(AddError::Refused(Refusal::JoinUnsaid))?
        }
        other => other.map_err(AddError::Refused)?,
    };
    connector.make(document, view, &index, to, circular)
}

/// What may be connected under the node `parent` (W96): every node of the
/// view, in its order, each answered as [`connect_targets`] answers that
/// node at `parent`; an element of another module, which the whole case
/// draws, as an away element citing it would be added there (W60, W66) or,
/// when one in the parent's module cites it and is joined to nothing, as
/// that one would be connected. The parent itself is refused as under
/// itself (AF-EDIT-018).
///
/// # Errors
///
/// Why nothing can be connected under `parent`: [`Refusal::NotANode`],
/// [`Refusal::KindUnknown`], [`Refusal::Leaf`], [`Refusal::UnderReference`],
/// [`Refusal::UnderAway`], [`Refusal::AtChoice`], and
/// [`Refusal::InContractModule`] or [`Refusal::NoPackage`] for a parent in
/// no argument package of its own, where W72 adds away elements instead.
pub fn connect_children(
    document: &Document,
    view: &View,
    parent: &str,
) -> Result<ConnectTargets, Refusal> {
    let index = Nodes::of(view);
    let home = parent_package(document, &index, parent)?;
    let lines = Lines::of(view);
    let strategies = Strategies::of(document, view);
    let names = Names::new(document);
    // What the parent is under, by the lines a connection may not close a
    // circle through: a child among them is under itself there (#954).
    let drawn = above_drawn(view, parent);
    // And through other modules (#1757).
    let circles = Circles::of(document, view);
    let through = circles.above([parent]);
    let unjoined = unjoined_away(document, view, &lines, &home);
    // What the away elements under the parent cite, found once (H4).
    let cited = cited_under(view, &index, parent);
    let mut away: Option<AwayPlanner<'_>> = None;
    let mut cited_above: Option<HashSet<&str>> = None;
    let nodes = view
        .nodes
        .iter()
        .map(|node| {
            let in_home = document
                .get(&node.id)
                .and_then(argument_package)
                .is_some_and(|package| package == home);
            // Cited under the parent already: not reused, refused below.
            let reused = (!in_home && !cited.contains(node.id.as_str()))
                .then(|| unjoined.get(node.id.as_str()).copied())
                .flatten();
            // Reused, the element is cited as a new away element would cite
            // it: what Add Away refuses of it is refused (MX6, W60, W66).
            if reused.is_some() {
                let planner =
                    away.get_or_insert_with(|| AwayPlanner::new(document, view, &circles, parent));
                let mut target = away_answer(document, view, &index, planner, node);
                if target.refusal.is_some() {
                    target.reuses = reused.map(str::to_owned);
                    return target;
                }
            }
            if in_home || reused.is_some() {
                let child = reused.unwrap_or(node.id.as_str());
                let circular = Circular {
                    // An away element, a reused one among them, is under
                    // what the element it repeats stands above (W60), as a
                    // new one would be.
                    drawn: drawn.contains(child)
                        || index
                            .get(child)
                            .and_then(|node| node.away.as_ref())
                            .is_some_and(|away| {
                                cited_above
                                    .get_or_insert_with(|| super::away::above(view, parent))
                                    .contains(away.cites.as_str())
                            }),
                    support: through.support.contains(child),
                    held: through.confidence.contains(child),
                    // A child under the parent already is refused so too.
                    cited: index
                        .get(child)
                        .and_then(|node| node.away.as_ref())
                        .is_some_and(|away| cited.contains(away.cites.as_str())),
                };
                let mut target = match Connector::either(document, &index, &lines, child) {
                    Ok(connectors) => answer(
                        document,
                        view,
                        &index,
                        &strategies,
                        &names,
                        &connectors,
                        parent,
                        &node.id,
                        circular,
                    ),
                    Err(refusal) => refused(&node.id, refusal, None),
                };
                target.reuses = reused.map(str::to_owned);
                return target;
            }
            // An element of another module, cited from here (W60, W66); not
            // again where an away element under the parent cites it, once
            // it could be cited.
            let planner =
                away.get_or_insert_with(|| AwayPlanner::new(document, view, &circles, parent));
            let target = away_answer(document, view, &index, planner, node);
            if target.refusal.is_none() && cited.contains(node.id.as_str()) {
                return refused(&node.id, Refusal::AlreadyThere, None);
            }
            target
        })
        .collect();
    Ok(ConnectTargets { nodes })
}

/// Connects the node `child` under the node `parent`, as
/// [`connect_children`] says (W96): a node of the parent's module as
/// [`connect_node_as`] connects it; an element of another module by the
/// away element of the parent's module that cites it and is joined to
/// nothing, the first the view draws, else by a new one, as [`super::add_away`]
/// adds it (W60, W66). `as_context` is read where the child takes either
/// line: an away goal or a module reference joined to nothing, or a Goal of
/// another module, cited by an away goal.
///
/// # Errors
///
/// What [`connect_children`] refuses there, as [`AddError::Refused`], among
/// them [`Refusal::JoinUnsaid`] where the child takes either line and
/// `as_context` is `None`; [`AddError::Edit`] when libSACM refused an
/// operation, which is a fault in these rules. The document is then
/// unchanged.
pub fn connect_child(
    document: &mut Document,
    view: &View,
    parent: &str,
    child: &str,
    as_context: Option<bool>,
) -> Result<ChildConnected, AddError> {
    let index = Nodes::of(view);
    let home = parent_package(document, &index, parent).map_err(AddError::Refused)?;
    let node = index
        .get(child)
        .ok_or(AddError::Refused(Refusal::NotANode))?;
    let in_home = document
        .get(child)
        .and_then(argument_package)
        .is_some_and(|package| package == home);
    let cited = !in_home && cited_under(view, &index, parent).contains(child);
    let reused = if in_home || cited {
        None
    } else {
        let lines = Lines::of(view);
        unjoined_away(document, view, &lines, &home)
            .get(child)
            .map(|away| (*away).to_owned())
    };
    let circles = Circles::of(document, view);
    // Reused, the element is cited as a new away element would cite it:
    // what Add Away refuses of it is refused (MX6, W60, W66).
    if reused.is_some() {
        let planner = AwayPlanner::new(document, view, &circles, parent);
        if let Some(refusal) = away_answer(document, view, &index, &planner, node).refusal {
            return Err(AddError::Refused(refusal));
        }
    }
    if in_home || reused.is_some() {
        let element = reused.unwrap_or_else(|| child.to_owned());
        let connected = connect_node_as(document, view, &element, parent, as_context)?;
        return Ok(ChildConnected {
            element,
            as_context: connected.as_context,
            mutation: connected.mutation,
        });
    }
    // Cited under the parent already: what the menu says of it, its own
    // refusal first (W96).
    if cited {
        let planner = AwayPlanner::new(document, view, &circles, parent);
        let target = away_answer(document, view, &index, &planner, node);
        return Err(AddError::Refused(
            target.refusal.unwrap_or(Refusal::AlreadyThere),
        ));
    }
    let kind = node
        .kind
        .element_kind()
        .ok_or(AddError::Refused(Refusal::AwayNotOfKind))?;
    if !super::AWAY_KINDS.contains(&kind) {
        return Err(AddError::Refused(Refusal::AwayNotOfKind));
    }
    // A Goal cited where only one line may go is cited with that line; it
    // is asked only where both may (#1324).
    let as_context = as_context.or_else(|| {
        (kind == super::ElementKind::Goal)
            .then(|| {
                let planner = AwayPlanner::new(document, view, &circles, parent);
                let target = away_answer(document, view, &index, &planner, node);
                match (target.support, target.context) {
                    (true, true) => None,
                    (false, true) => Some(true),
                    // Support alone, or neither: support, refused with its
                    // reason, as the place is answered.
                    _ => Some(false),
                }
            })
            .flatten()
    });
    let joined_as_context = away_join(kind, as_context).map_err(AddError::Refused)?;
    let Added { element, mutation } =
        super::add_away(document, view, parent, kind, child, joined_as_context)?;
    Ok(ChildConnected {
        element,
        as_context: (kind == super::ElementKind::Goal).then_some(joined_as_context),
        mutation,
    })
}

/// [`Under::of`] for a connection of the node `id`: an away element is also
/// under every node the element it repeats stands above, where W60 refuses
/// an away element repeating it (AF-EDIT-018): one joined to nothing,
/// connected, would argue in a circle as a new one would (#1324).
fn under_connected<'v>(
    document: &Document,
    view: &'v View,
    index: &Nodes<'v>,
    id: &'v str,
) -> Under<'v> {
    let mut under = Under::of(document, view, id);
    let node = index.get(id);
    if let Some(away) = node.and_then(|node| node.away.as_ref()) {
        under.drawn.extend(under_cited(view, &away.cites));
        // The top away goal of a contract module supports what it cites;
        // under another, it is supported by it, and by all that supports it.
        if node.is_some_and(|node| node.contract.is_some()) {
            let cited = Circles::of(document, view).below([away.cites.as_str()]);
            under.support.extend(cited.support);
            under.held.extend(cited.confidence);
        }
    }
    under
}

/// The argument package of the parent `parent`, under which something may
/// be connected, or why nothing may (W96).
fn parent_package(
    document: &Document,
    index: &Nodes<'_>,
    parent: &str,
) -> Result<ElementId, Refusal> {
    let node = index.get(parent).ok_or(Refusal::NotANode)?;
    if node.away.is_some() {
        return Err(Refusal::UnderAway);
    }
    match node.kind {
        NodeKind::Goal | NodeKind::Strategy => {}
        NodeKind::Neutral | NodeKind::Module | NodeKind::Contract => {
            return Err(Refusal::KindUnknown);
        }
        NodeKind::Choice => return Err(Refusal::AtChoice),
        NodeKind::Solution | NodeKind::Context | NodeKind::Assumption | NodeKind::Justification => {
            return Err(Refusal::Leaf);
        }
        NodeKind::ModuleReference | NodeKind::ContractReference => {
            return Err(Refusal::UnderReference);
        }
    }
    package_of(document.get(parent).ok_or(Refusal::NotANode)?)
}

/// What the away elements under the node `parent`, by a line other than a
/// challenge, cite: Connect Child… refuses a second away element citing one
/// of them (AF-EDIT-019), as it refuses a node of the parent's module that
/// is under it already, and reuses none for it (W96).
fn cited_under<'v>(view: &'v View, index: &Nodes<'v>, parent: &str) -> HashSet<&'v str> {
    view.edges
        .iter()
        .filter(|edge| {
            edge.kind != EdgeKind::Challenge && !edge.to_relationship && edge.from == parent
        })
        .filter_map(|edge| index.get(&edge.to)?.away.as_ref())
        .map(|away| away.cites.as_str())
        .collect()
}

/// The nodes under which another away element, by a line other than a
/// challenge, cites what the away element `id` cites: where a second is
/// refused as there already (AF-EDIT-019, W96). None for a node that is no
/// away element.
fn citing_parents<'v>(view: &'v View, index: &Nodes<'v>, id: &str) -> HashSet<&'v str> {
    let Some(cites) = index.get(id).and_then(|node| node.away.as_ref()) else {
        return HashSet::new();
    };
    view.edges
        .iter()
        .filter(|edge| edge.kind != EdgeKind::Challenge && !edge.to_relationship && edge.to != id)
        .filter(|edge| {
            index
                .get(&edge.to)
                .and_then(|node| node.away.as_ref())
                .is_some_and(|away| away.cites == cites.cites)
        })
        .map(|edge| edge.from.as_str())
        .collect()
}

/// The away elements of the package `home` that are joined to nothing,
/// by what each cites: the first the view draws for each (W96).
fn unjoined_away<'v>(
    document: &Document,
    view: &'v View,
    lines: &Lines<'_>,
    home: &ElementId,
) -> HashMap<&'v str, &'v str> {
    let mut found: HashMap<&'v str, &'v str> = HashMap::new();
    for node in &view.nodes {
        let Some(away) = &node.away else { continue };
        let id = node.id.as_str();
        // A challenge joins it too, at either end (W32), and an ACP that
        // names it as its confidence Claim (E11).
        if away.file.is_some()
            || lines.above.contains_key(id)
            || lines.challenged.contains(id)
            || lines.challengers.contains(id)
            || view.acps.iter().any(|acp| acp.claim == id)
        {
            continue;
        }
        let here = document
            .get(&node.id)
            .and_then(argument_package)
            .is_some_and(|package| package == *home);
        if here {
            found.entry(away.cites.as_str()).or_insert(node.id.as_str());
        }
    }
    found
}

/// A refused place.
fn refused(node: &str, refusal: Refusal, held: Option<super::HeldLine>) -> ConnectTarget {
    ConnectTarget {
        node: node.to_owned(),
        refusal: Some(refusal),
        develops: false,
        described: Vec::new(),
        held,
        support: false,
        context: false,
        reuses: None,
        cites: false,
    }
}

/// Whether the node `node` of another module may be cited under the parent
/// `planner` plans for, as [`super::add_away`] would answer (W60, W66).
fn away_answer(
    document: &Document,
    view: &View,
    index: &Nodes<'_>,
    planner: &AwayPlanner<'_>,
    node: &Node,
) -> ConnectTarget {
    let Some(kind) = node
        .kind
        .element_kind()
        .filter(|kind| super::AWAY_KINDS.contains(kind))
    else {
        return refused(&node.id, Refusal::AwayNotOfKind, None);
    };
    let joins: &[bool] = match kind {
        super::ElementKind::Goal => &[false, true],
        super::ElementKind::Solution => &[false],
        _ => &[true],
    };
    let mut target = refused(&node.id, Refusal::AwayNotOfKind, None);
    let mut first: Option<Refusal> = None;
    for &as_context in joins {
        match planner.check(document, view, index, kind, &node.id, as_context) {
            Ok(plan) => {
                if target.refusal.is_some() {
                    target.refusal = None;
                    target.develops = plan.develops;
                    target.described = plan.described(document);
                }
                if as_context {
                    target.context = true;
                } else {
                    target.support = true;
                }
                target.cites = true;
            }
            Err(refusal) => {
                first.get_or_insert(refusal);
            }
        }
    }
    if target.refusal.is_some() {
        target.refusal = first;
    }
    target
}

/// Whether a connection under `to` would close a circle: `to` is drawn
/// under the node connected, or its argument holds `to` through an ACP
/// (W48, #954).
#[derive(Clone, Copy)]
struct Circular {
    drawn: bool,
    /// A line of support would, through another module (#1757).
    support: bool,
    held: bool,
    /// The node is an away element, and another away element under `to`
    /// cites what it cites: a second there is refused as there already
    /// (AF-EDIT-019, W96).
    cited: bool,
}

/// The answer for one place, `to`, listed as `listed`, of the connectors of
/// one node: one, or two where it takes either line.
#[allow(clippy::too_many_arguments)]
fn answer(
    document: &Document,
    view: &View,
    index: &Nodes<'_>,
    strategies: &Strategies,
    names: &Names,
    connectors: &[Connector],
    to: &str,
    listed: &str,
    circular: Circular,
) -> ConnectTarget {
    let mut target: Option<ConnectTarget> = None;
    let mut first: Option<(Refusal, Option<super::HeldLine>)> = None;
    for connector in connectors {
        // What a place is offered with is what the connection would do:
        // its steps are worked out too, so a place W50 refuses is refused
        // here and not only once the connection is made.
        let (outcome, held) = super::held_by(|| {
            connector
                .onto(document, index, strategies, to, circular)
                .and_then(|develops| {
                    connector
                        .steps(document, view, strategies, to, develops)
                        .and_then(|(steps, premises)| {
                            names.unnamed(deleted_by(&steps))?;
                            Ok((develops, super::described(document, &premises)))
                        })
                })
        });
        match outcome {
            Ok((develops, described)) => {
                let made = target.get_or_insert_with(|| ConnectTarget {
                    node: listed.to_owned(),
                    refusal: None,
                    develops,
                    described,
                    held: None,
                    support: false,
                    context: false,
                    reuses: None,
                    cites: false,
                });
                match connector.role {
                    Role::Support => made.support = true,
                    Role::Context => made.context = true,
                }
            }
            Err(refusal) => {
                first.get_or_insert((refusal, held));
            }
        }
    }
    target.unwrap_or_else(|| {
        let (refusal, held) = first.unwrap_or((Refusal::NotANode, None));
        refused(listed, refusal, held)
    })
}

/// The lines of the view by the node they are drawn to, and the nodes that
/// challenge something, found once (H4).
struct Lines<'v> {
    /// The lines other than challenges to each node, from another node.
    /// A challenge says nothing of the line a node takes under a parent,
    /// so it is kept apart.
    above: HashMap<&'v str, Vec<&'v Edge>>,
    /// The counter goals and counter evidence.
    challengers: HashSet<&'v str>,
    /// The nodes a counter goal or counter evidence challenges.
    challenged: HashSet<&'v str>,
}

impl<'v> Lines<'v> {
    fn of(view: &'v View) -> Self {
        let mut above: HashMap<&'v str, Vec<&'v Edge>> = HashMap::new();
        let mut challengers = HashSet::new();
        let mut challenged = HashSet::new();
        for edge in &view.edges {
            if edge.kind == EdgeKind::Challenge {
                challengers.insert(edge.from.as_str());
                if !edge.to_relationship {
                    challenged.insert(edge.to.as_str());
                }
            } else if edge.to != edge.from {
                above.entry(edge.to.as_str()).or_default().push(edge);
            }
        }
        Lines {
            above,
            challengers,
            challenged,
        }
    }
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
    /// The module that holds it, and the line made: an argument package, or
    /// a contract module when `in_contract`.
    package: ElementId,
    /// An away element of a contract module, joined to nothing (W72).
    in_contract: bool,
    /// The role is the one asked for: the node is joined to nothing and its
    /// kind takes either line.
    chosen: bool,
}

impl Connector {
    /// [`Connector::of`], or, for a node that takes either line, one
    /// connector for each, support first.
    fn either(
        document: &Document,
        index: &Nodes<'_>,
        lines: &Lines<'_>,
        id: &str,
    ) -> Result<Vec<Connector>, Refusal> {
        match Connector::of(document, index, lines, id, None) {
            Err(Refusal::JoinUnsaid) => Ok(vec![
                Connector::of(document, index, lines, id, Some(false))?,
                Connector::of(document, index, lines, id, Some(true))?,
            ]),
            other => other.map(|connector| vec![connector]),
        }
    }

    /// W47: the node, and the lines it is drawn under.
    fn of(
        document: &Document,
        index: &Nodes<'_>,
        lines: &Lines<'_>,
        id: &str,
        as_context: Option<bool>,
    ) -> Result<Connector, Refusal> {
        let node = index.get(id).ok_or(Refusal::NotANode)?;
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
        if lines.challengers.contains(id) {
            return Err(Refusal::NotConnectable);
        }
        let element = document.get(id).ok_or(Refusal::NotANode)?;
        let above: &[&Edge] = lines.above.get(id).map_or(&[], Vec::as_slice);
        if let Some(contract) = &node.contract {
            return Connector::in_contract(element.id(), node, contract, above, as_context);
        }
        let package = package_of(element)?;
        // PT7: a ball decorates the node's one line (R18, W55); a second
        // would leave the tag saying nothing (AF-VIEW-017).
        if !above.is_empty() && super::multiplicity::has_ball(element) {
            return Err(Refusal::BallHasOneParent);
        }
        let (role, chosen) = if above.is_empty() {
            // Joined to nothing (#1324): the line its kind takes, as a move
            // gives one (W22); an away goal (§1:4.3.8) or a module reference
            // (Table 1:4-1) takes either, which is asked.
            let either = match as_context {
                Some(true) => Ok(Role::Context),
                Some(false) => Ok(Role::Support),
                None => Err(Refusal::JoinUnsaid),
            };
            match node.kind {
                NodeKind::Goal if node.away.is_some() => (either?, true),
                NodeKind::ModuleReference => (either?, true),
                NodeKind::Goal | NodeKind::Solution | NodeKind::ContractReference => {
                    (Role::Support, false)
                }
                _ => (Role::Context, false),
            }
        } else {
            // Every line it has is of one kind GSN allows it, from a parent
            // GSN allows: the new line is of that kind. A line GSN does not
            // allow, or a neutral one, is not copied (the repair is the
            // Problems panel's).
            let role_of = |edge: &&Edge| {
                let parent = index.get(&edge.from).map(|node| node.kind)?;
                match (edge.kind, node.kind, parent) {
                    (
                        EdgeKind::SupportedBy,
                        NodeKind::Goal,
                        NodeKind::Goal | NodeKind::Strategy,
                    )
                    | (
                        EdgeKind::SupportedBy,
                        NodeKind::Solution
                        | NodeKind::ModuleReference
                        | NodeKind::ContractReference,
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
                    // An away goal as context (§1:4.3.8, W60).
                    (
                        EdgeKind::InContextOf,
                        NodeKind::Goal,
                        NodeKind::Goal | NodeKind::Strategy,
                    ) if node.away.is_some() => Some(Role::Context),
                    _ => None,
                }
            };
            let mut roles = above.iter().map(role_of);
            let role = roles.next().flatten().ok_or(Refusal::JoinNotMoved)?;
            if roles.any(|other| other != Some(role)) {
                return Err(Refusal::JoinNotMoved);
            }
            (role, false)
        };
        Ok(Connector {
            id: element.id().clone(),
            kind: node.kind,
            role,
            parents: above.iter().map(|edge| edge.from.clone()).collect(),
            package,
            in_contract: false,
            chosen,
        })
    }

    /// W47 in a contract module (#1629): an away element joined to nothing
    /// takes the line W72 adds it with, an away goal support and an away
    /// context, assumption or justification context. Refused as W72 refuses
    /// the add: an away solution, and an away goal asked for as context
    /// (AF-EDIT-066). An element of its own, and one with a line already,
    /// are not connected there (AF-EDIT-079, W74).
    fn in_contract(
        id: &ElementId,
        node: &Node,
        contract: &str,
        above: &[&Edge],
        as_context: Option<bool>,
    ) -> Result<Connector, Refusal> {
        if node.away.is_none() || !above.is_empty() {
            return Err(Refusal::InContractModule);
        }
        let role = match node.kind {
            NodeKind::Goal if as_context != Some(true) => Role::Support,
            NodeKind::Context | NodeKind::Assumption | NodeKind::Justification => Role::Context,
            _ => return Err(Refusal::UnderAway),
        };
        Ok(Connector {
            id: id.clone(),
            kind: node.kind,
            role,
            parents: HashSet::new(),
            package: ElementId::from(contract),
            in_contract: true,
            chosen: false,
        })
    }

    /// Makes the connection under `to`.
    fn make(
        &self,
        document: &mut Document,
        view: &View,
        index: &Nodes<'_>,
        to: &str,
        circular: Circular,
    ) -> Result<Connected, AddError> {
        let strategies = Strategies::of(document, view);
        let develops = self
            .onto(document, index, &strategies, to, circular)
            .map_err(AddError::Refused)?;
        let (steps, _) = self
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
        Ok(Connected {
            mutation,
            as_context: self.chosen.then_some(self.role == Role::Context),
        })
    }

    /// W48: whether the node may be connected under `to`, and whether that
    /// develops the Goal it goes under (W11).
    fn onto(
        &self,
        document: &Document,
        nodes: &Nodes<'_>,
        strategies: &Strategies,
        to: &str,
        circular: Circular,
    ) -> Result<bool, Refusal> {
        // §1:2.2.2: no loop. What is under the node, by any line, cannot be
        // above it too.
        if circular.drawn {
            return Err(Refusal::UnderItself);
        }
        if circular.cited {
            return Err(Refusal::AlreadyThere);
        }
        if self.parents.contains(to) {
            return Err(Refusal::AlreadyThere);
        }
        // Looked up, not searched for: a search of every node for each
        // place made the menu grow with the square of the case (H4).
        let node = nodes.get(to).ok_or(Refusal::NotANode)?;
        if let (true, Some(contract)) = (self.in_contract, &node.contract) {
            return self.onto_in_contract(node, contract, circular);
        }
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
                super::repair::develops_strategy(
                    document,
                    to,
                    self.role == Role::Support && node.undeveloped,
                )?
            }
        };
        let element = document.get(to).ok_or(Refusal::NotANode)?;
        if argument_package(element).as_ref() != Some(&self.package) {
            return Err(Refusal::OtherPackage);
        }
        // #1757, #954: a place GSN would take, which closes a circle of
        // support through another module, or one through an ACP; asked last, so a place no node of the kind could take gives
        // that reason.
        if self.role == Role::Support && circular.support {
            return Err(Refusal::UnderItself);
        }
        if circular.held {
            return Err(Refusal::ConfidenceOfItself);
        }
        Ok(develops)
    }

    /// W48 in a contract module (#1629): under an away goal of the same one
    /// (W72). It is never developed: an away goal's declaration is
    /// `asCited` (MX3).
    fn onto_in_contract(
        &self,
        node: &Node,
        contract: &str,
        circular: Circular,
    ) -> Result<bool, Refusal> {
        if contract != self.package.as_str() {
            return Err(Refusal::OtherPackage);
        }
        if node.away.is_none() {
            return Err(Refusal::ContractOwnElement);
        }
        if node.kind != NodeKind::Goal {
            return Err(Refusal::UnderAway);
        }
        if self.role == Role::Support && circular.support {
            return Err(Refusal::UnderItself);
        }
        if circular.held {
            return Err(Refusal::ConfidenceOfItself);
        }
        Ok(false)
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
            steps.extend(super::repair::developing(document, &to));
        }
        Ok((steps, premises))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{argument_package, generated, reference};
    use super::{connect_children, connect_targets};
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

    #[test]
    fn a_child_is_answered_from_the_parent_as_from_the_child() {
        // W96 (#1324): what Connect Child… offers under a parent is, for
        // each node of the parent's module, what Connect to Parent… offers
        // that node at the parent: found from the parent's side, with what
        // the parent is under found once, it gives the same answers.
        let mut cases = generated::samples();
        cases.push(("generated".to_owned(), generated::case(300), "en"));
        for (name, document, language) in &cases {
            let shown = view(document, language);
            // Each node's places, asked once.
            let targets: std::collections::HashMap<&str, _> = shown
                .nodes
                .iter()
                .map(|node| {
                    (
                        node.id.as_str(),
                        connect_targets(document, &shown, &node.id),
                    )
                })
                .collect();
            for parent in &shown.nodes {
                let Ok(children) = connect_children(document, &shown, &parent.id) else {
                    continue;
                };
                let home = document.get(&parent.id).and_then(argument_package);
                let at_home = |id: &str| document.get(id).and_then(argument_package) == home;
                for child in children
                    .nodes
                    .iter()
                    .filter(|child| child.reuses.is_none() && at_home(&child.node))
                {
                    let Ok(places) = &targets[child.node.as_str()] else {
                        assert!(
                            child.refusal.is_some(),
                            "{name}: {} under {}",
                            child.node,
                            parent.id
                        );
                        continue;
                    };
                    let place = places
                        .nodes
                        .iter()
                        .find(|place| place.node == parent.id)
                        .unwrap_or_else(|| panic!("{name}: {} is listed", parent.id));
                    let mut from_parent = child.clone();
                    from_parent.node = parent.id.clone();
                    assert_eq!(
                        &from_parent, place,
                        "{name}: {} under {}",
                        child.node, parent.id
                    );
                }
            }
        }
    }
}
