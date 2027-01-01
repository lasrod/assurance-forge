//! What supports what from another module: the lines AF-GSN-025 and
//! AF-GSN-035 follow besides those the view draws (CA12; V16 of
//! `docs/standards/sacm-gsn-mapping.md`), and whether a line would close a
//! circle of them. The checks and the commands ask the same here, so that
//! what a command refuses is what a check would report (#1757).
//!
//! Each question of many modules or references is indexed: asked of one at
//! a time, each walks every node or element of the case (H4).

use std::collections::{HashMap, HashSet};

use sacm::model::{Document, ElementKind as SacmKind, ReferenceEnd};

use crate::interfaces::holders;
use crate::view::{
    ACP_ARGUMENT, ACP_GOAL, ACP_KEY, AcpsOwn, EdgeKind, Node, NodeKind, View, tagged_value,
};
use crate::wellformed::contract_tops;

/// The argument packages the module references held in each package, at any
/// depth, name. A module reference is read as R27 reads one, however a line
/// reaches it, by either join.
pub(crate) struct References<'d> {
    document: &'d Document,
    named: HashMap<&'d str, Vec<&'d str>>,
}

impl<'d> References<'d> {
    pub(crate) fn of(document: &'d Document) -> Self {
        let mut named: HashMap<&str, Vec<&str>> = HashMap::new();
        for element in document.elements().filter(|element| {
            element.kind() == SacmKind::ArtifactReference
                && element
                    .hrefs(ReferenceEnd::ReferencedArtifactElement)
                    .is_empty()
        }) {
            let [names] = element.references(ReferenceEnd::ReferencedArtifactElement) else {
                continue;
            };
            let Some(module) = document
                .get(names.as_str())
                .filter(|named| named.kind() == SacmKind::ArgumentPackage)
            else {
                continue;
            };
            for holder in holders(document, element.id().as_str()) {
                named.entry(holder).or_default().push(module.id().as_str());
            }
        }
        References { document, named }
    }

    /// AF-GSN-019, as [`crate::wellformed::refers_back`] says it.
    pub(crate) fn back(&self, from: &str, module: &str) -> bool {
        let own: HashSet<&str> = std::iter::once(from)
            .chain(holders(self.document, from))
            .collect();
        let mut followed: HashSet<&str> = HashSet::from([module]);
        let mut stack: Vec<&str> = vec![module];
        while let Some(at) = stack.pop() {
            if own.contains(at) {
                return true;
            }
            for &named in self.named.get(at).into_iter().flatten() {
                if followed.insert(named) {
                    stack.push(named);
                }
            }
        }
        false
    }
}

/// How the goals of a module a reference stands for are chosen (V16).
enum Rule {
    /// It has an interface of its own: what that one publishes.
    Published(HashSet<String>),
    /// None of its own, but held in a module that has one: what an
    /// interface of a module around it publishes.
    Public,
    /// Its top goals.
    Tops,
}

/// The goals a reference to each of `modules` stands for, as
/// [`crate::view::referenced_goals`] says, each module's in the view's
/// order.
pub(crate) fn goals_of<'v, 'm>(
    document: &Document,
    view: &'v View,
    modules: impl IntoIterator<Item = &'m str>,
) -> HashMap<&'m str, Vec<&'v str>> {
    goals_with(document, view, modules, &HashSet::new())
}

/// Of the goals the ACPs `going` name, each as its relationship and its
/// Claim, those that a module reference of `view` would come to stand for
/// were they no longer an ACP's own ([`AcpsOwn`]), those ACPs gone (W35,
/// W37) or their marks (W36), with the references in the view's order. Each
/// names a module with no interface that holds the goal (V16, #1827).
pub(crate) fn gaining<'v>(
    document: &Document,
    view: &'v View,
    going: &HashSet<(&str, &str)>,
) -> HashMap<&'v str, Vec<&'v str>> {
    let claims: HashSet<&str> = going.iter().map(|(_, claim)| *claim).collect();
    let marked = made_for_acps(document, &claims);
    if marked.is_empty() {
        return HashMap::new();
    }
    let modules = || view.nodes.iter().filter_map(names);
    let before = goals_of(document, view, modules());
    let after = goals_with(document, view, modules(), going);
    gained(view, &before, &after, &marked)
}

/// [`gaining`] for an edit that changes more than the ACPs: the references
/// of `after`, the view of `made`, the document once edited, that then stand
/// for one of the goals `claims` and did not in `document`.
pub(crate) fn gaining_in(
    (document, view): (&Document, &View),
    (made, after): (&Document, &View),
    claims: &HashSet<&str>,
) -> Vec<String> {
    let marked = made_for_acps(document, claims);
    if marked.is_empty() {
        return Vec::new();
    }
    let modules = || after.nodes.iter().filter_map(names);
    let found: HashSet<&str> = gained(
        after,
        &goals_of(document, view, modules()),
        &goals_of(made, after, modules()),
        &marked,
    )
    .into_values()
    .flatten()
    .collect();
    after
        .nodes
        .iter()
        .filter(|node| found.contains(node.id.as_str()))
        .map(|node| node.id.clone())
        .collect()
}

/// Those of `claims` that W34 made for an ACP, by the tag it gives them.
fn made_for_acps<'c>(document: &Document, claims: &HashSet<&'c str>) -> HashSet<&'c str> {
    claims
        .iter()
        .copied()
        .filter(|claim| {
            document.get(claim).is_some_and(|goal| {
                matches!(tagged_value(goal, ACP_KEY), Some(ACP_GOAL | ACP_ARGUMENT))
            })
        })
        .collect()
}

/// Each of `claims` that `after` has for a module and `before` has not, with
/// the references of `view` that name the module, in its order.
fn gained<'v>(
    view: &'v View,
    before: &HashMap<&str, Vec<&str>>,
    after: &HashMap<&str, Vec<&'v str>>,
    claims: &HashSet<&str>,
) -> HashMap<&'v str, Vec<&'v str>> {
    // Once per module, however many references name it.
    let new: HashMap<&str, Vec<&'v str>> = after
        .iter()
        .map(|(module, goals)| {
            let had: HashSet<&str> = before.get(module).into_iter().flatten().copied().collect();
            let goals = goals
                .iter()
                .copied()
                .filter(|goal| claims.contains(goal) && !had.contains(goal))
                .collect();
            (*module, goals)
        })
        .collect();
    let mut found: HashMap<&str, Vec<&str>> = HashMap::new();
    for node in &view.nodes {
        for goal in names(node)
            .and_then(|module| new.get(module))
            .into_iter()
            .flatten()
        {
            found.entry(goal).or_default().push(node.id.as_str());
        }
    }
    found
}

/// [`goals_of`], were the ACPs `released` to own no goal.
fn goals_with<'v, 'm>(
    document: &Document,
    view: &'v View,
    modules: impl IntoIterator<Item = &'m str>,
    released: &HashSet<(&str, &str)>,
) -> HashMap<&'m str, Vec<&'v str>> {
    let mut interfaced: Option<crate::interfaces::Interfaced> = None;
    // Each module's rule once, however many references name it.
    let modules: HashSet<&'m str> = modules.into_iter().collect();
    let rules: HashMap<&str, Rule> = modules
        .into_iter()
        .map(|module| {
            let contract = document
                .get(module)
                .is_some_and(crate::view::is_contract_module);
            let own = crate::interfaces::package_interfaces(document, module);
            let rule = if contract {
                Rule::Tops
            } else if !own.is_empty() {
                Rule::Published(
                    own.iter()
                        .flat_map(|interface| {
                            crate::interfaces::publishes(document, interface.as_str())
                        })
                        .collect(),
                )
            } else if interfaced
                .get_or_insert_with(|| crate::interfaces::Interfaced::of(document))
                .covers(document, module)
            {
                Rule::Public
            } else {
                Rule::Tops
            };
            (module, rule)
        })
        .collect();
    let mut goals: HashMap<&str, Vec<&str>> =
        rules.keys().map(|module| (*module, Vec::new())).collect();
    if rules.is_empty() {
        return goals;
    }
    // The modules asked of that hold an element, by the package it is in:
    // the elements of one are held by the same.
    let mut held: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut asked = |id: &str| -> Vec<&'m str> {
        let Some(package) = document.get(id).and_then(|element| element.parent()) else {
            return Vec::new();
        };
        held.entry(package.id().as_str())
            .or_insert_with(|| {
                std::iter::once(package.id().as_str())
                    .chain(holders(document, package.id().as_str()))
                    .filter_map(|holder| rules.get_key_value(holder).map(|(module, _)| *module))
                    .collect()
            })
            .clone()
    };
    // By a line from another of its nodes.
    let mut supported: HashSet<(&str, &str)> = HashSet::new();
    let mut counter: HashSet<&str> = HashSet::new();
    for edge in &view.edges {
        match edge.kind {
            EdgeKind::SupportedBy => {
                for module in asked(&edge.from) {
                    supported.insert((module, edge.to.as_str()));
                }
            }
            EdgeKind::Challenge => {
                counter.insert(edge.from.as_str());
            }
            _ => {}
        }
    }
    let acps = rules
        .values()
        .any(|rule| matches!(rule, Rule::Tops))
        .then(|| AcpsOwn::of(view, released));
    for node in &view.nodes {
        if node.kind != NodeKind::Goal || counter.contains(node.id.as_str()) {
            continue;
        }
        for module in asked(&node.id) {
            // Not in a contract module inside it, which is a module of its
            // own (R30), named by a contract reference.
            if node.contract.as_deref().is_some_and(|own| own != module) {
                continue;
            }
            // Of a contract module itself, its away goals: a goal of its
            // own, which a file may hold (CA4), is no support it gives.
            if node.contract.is_some() && node.away.is_none() {
                continue;
            }
            let stood_for = match &rules[module] {
                Rule::Published(published) => {
                    published.contains(&node.id)
                        || crate::view::marked_public(document, node, module)
                }
                Rule::Public => interfaced.as_ref().is_some_and(|interfaced| {
                    interfaced.publishes_around(document, &node.id, module)
                }),
                Rule::Tops => {
                    !supported.contains(&(module, node.id.as_str()))
                        && !acps.as_ref().is_some_and(|acps| {
                            acps.excludes(document, node, node.module.as_deref(), module, |line| {
                                crate::view::argument_package_of(document, line)
                            })
                        })
                }
            };
            if stood_for && let Some(found) = goals.get_mut(module) {
                found.push(node.id.as_str());
            }
        }
    }
    goals
}

/// The module or contract a module or contract reference names.
fn names(node: &Node) -> Option<&str> {
    node.reference
        .as_ref()
        .filter(|_| node.kind.is_reference())
        .map(|reference| reference.names.as_str())
}

/// The references of `view` that are followed to the goals they stand for,
/// each with the module it names: not a module reference that refers back to
/// the argument it is in, which AF-GSN-019 reports.
fn followed<'v>(view: &'v View, references: &References<'_>) -> Vec<(&'v str, &'v str)> {
    view.nodes
        .iter()
        .filter(|node| node.away.is_none())
        .filter_map(|node| Some((node, names(node)?)))
        .filter(|(node, named)| {
            node.kind != NodeKind::ModuleReference || !references.back(&node.id, named)
        })
        .map(|(node, named)| (node.id.as_str(), named))
        .collect()
}

/// What of `view` supports what through another module: the citations and
/// references, each a line of support between modules, the node supported
/// first. An away element is supported by the element it cites, except that
/// a contract module's top away goal (`tops`) supports it; a reference is
/// supported by the goals it stands for ([`followed`]).
pub(crate) fn support<'v>(
    document: &Document,
    view: &'v View,
    tops: &HashMap<&str, &str>,
    references: &References<'_>,
) -> Vec<(&'v str, &'v str)> {
    let followed = followed(view, references);
    let goals = goals_of(document, view, followed.iter().map(|(_, named)| *named));
    let mut across: Vec<(&str, &str)> = view
        .nodes
        .iter()
        .filter_map(|node| {
            let (id, cites) = (node.id.as_str(), node.away.as_ref()?.cites.as_str());
            Some(if tops.contains_key(id) {
                (cites, id)
            } else {
                (id, cites)
            })
        })
        .collect();
    for (reference, named) in followed {
        across.extend(goals[named].iter().map(|goal| (reference, *goal)));
    }
    across
}

/// The nodes one node leads to, or that lead to it ([`Circles`]).
#[derive(Default)]
pub(crate) struct Reached<'v> {
    /// By lines of support and through other modules, which AF-GSN-025
    /// follows: a line of support that comes back closes a circle.
    pub support: HashSet<&'v str>,
    /// By those, lines of context and ACPs, one ACP at least, which
    /// AF-GSN-035 follows: any line that comes back makes the line of that
    /// ACP part of its own confidence argument.
    pub confidence: HashSet<&'v str>,
    /// By any of those, with or without an ACP: an ACP that comes back is
    /// on such a circle itself.
    pub any: HashSet<&'v str>,
}

/// The lines a circle may go by, found once for every question a command
/// asks of one view.
pub(crate) struct Circles<'v> {
    view: &'v View,
    index: HashMap<&'v str, usize>,
    /// Each line, its upper end first, and what follows it.
    lines: Vec<(usize, usize, By)>,
}

/// What a line of [`Circles`] is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum By {
    Support,
    Context,
    Acp,
}

impl<'v> Circles<'v> {
    pub(crate) fn of(document: &Document, view: &'v View) -> Self {
        let index: HashMap<&str, usize> = view
            .nodes
            .iter()
            .enumerate()
            .map(|(at, node)| (node.id.as_str(), at))
            .collect();
        let mut lines = Vec::with_capacity(view.edges.len());
        let mut add = |upper: &str, lower: &str, by: By| {
            if let (Some(&upper), Some(&lower)) = (index.get(upper), index.get(lower)) {
                lines.push((upper, lower, by));
            }
        };
        for edge in &view.edges {
            match edge.kind {
                EdgeKind::Challenge => {}
                EdgeKind::SupportedBy => add(&edge.from, &edge.to, By::Support),
                _ => add(&edge.from, &edge.to, By::Context),
            }
        }
        for acp in &view.acps {
            add(&acp.from, &acp.claim, By::Acp);
        }
        if view
            .nodes
            .iter()
            .any(|node| node.away.is_some() || node.kind.is_reference())
        {
            let tops = contract_tops(document, view);
            for (upper, lower) in support(document, view, &tops, &References::of(document)) {
                add(upper, lower, By::Support);
            }
        }
        Circles { view, index, lines }
    }

    /// The nodes that lead to one of `ids`, these among them.
    pub(crate) fn above<'i>(&self, ids: impl IntoIterator<Item = &'i str>) -> Reached<'v> {
        self.reach(ids, |(upper, lower, by)| (lower, upper, by))
    }

    /// The nodes that one of `ids` leads to, these among them.
    pub(crate) fn below<'i>(&self, ids: impl IntoIterator<Item = &'i str>) -> Reached<'v> {
        self.reach(ids, |line| line)
    }

    /// The module references that come to stand for a new goal at the top of
    /// the package `home` (V16), as one joined as context is: those naming
    /// it, or one that holds it, that has no interface.
    pub(crate) fn standing_for(&self, document: &Document, home: &str) -> Vec<&'v str> {
        let modules: HashSet<&str> = std::iter::once(home)
            .chain(holders(document, home))
            .collect();
        let mut interfaced = None;
        followed(self.view, &References::of(document))
            .into_iter()
            .filter(|(_, named)| {
                modules.contains(named)
                    && !interfaced
                        .get_or_insert_with(|| crate::interfaces::Interfaced::of(document))
                        .covers(document, named)
            })
            .map(|(reference, _)| reference)
            .collect()
    }

    fn reach<'i>(
        &self,
        ids: impl IntoIterator<Item = &'i str>,
        along: impl Fn((usize, usize, By)) -> (usize, usize, By),
    ) -> Reached<'v> {
        let count = self.view.nodes.len();
        let mut next: Vec<Vec<(usize, By)>> = vec![Vec::new(); count];
        for line in &self.lines {
            let (at, to, by) = along(*line);
            next[at].push((to, by));
        }
        let from: Vec<usize> = ids
            .into_iter()
            .filter_map(|id| self.index.get(id).copied())
            .collect();
        let mut support = vec![false; count];
        let mut stack = from.clone();
        while let Some(at) = stack.pop() {
            if !std::mem::replace(&mut support[at], true) {
                stack.extend(
                    next[at]
                        .iter()
                        .filter(|(_, by)| *by == By::Support)
                        .map(|(to, _)| *to),
                );
            }
        }
        // Each node twice: reached with no ACP on the way, and with one.
        let mut by_acp = vec![[false; 2]; count];
        let mut stack: Vec<(usize, usize)> = from.into_iter().map(|at| (at, 0)).collect();
        while let Some((at, acp)) = stack.pop() {
            if !std::mem::replace(&mut by_acp[at][acp], true) {
                stack.extend(
                    next[at]
                        .iter()
                        .map(|(to, by)| (*to, acp.max(usize::from(*by == By::Acp)))),
                );
            }
        }
        let ids = |reached: &dyn Fn(usize) -> bool| {
            self.view
                .nodes
                .iter()
                .enumerate()
                .filter(|(at, _)| reached(*at))
                .map(|(_, node)| node.id.as_str())
                .collect()
        };
        Reached {
            support: ids(&|at| support[at]),
            confidence: ids(&|at| by_acp[at][1]),
            any: ids(&|at| by_acp[at][0] || by_acp[at][1]),
        }
    }
}
