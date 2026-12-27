//! The public decorator set and cleared (W67 and W107 in
//! `docs/standards/sacm-gsn-mapping.md`; M7 of the modular plan,
//! `docs/roadmap/modular-extension.md`, MX16): the inverse of R26.
//!
//! Public means some interface of the element's module cites it (MX16 b).
//! Setting it adds a citation of the element to the one interface that
//! implements its argument package, made in the package when it has none;
//! clearing it removes the citations in interfaces that read through to it
//! (`crate::interfaces::interface_citations`).
//!
//! A module of modules promotes what a module in it publishes (W107, #1361;
//! GSN v3 §1:4.6.5): its interface cites the inner interface's citation,
//! and a Goal's context is promoted with it. The modules a node may be
//! public in are its own and each one around it ([`public_modules`]). Each
//! change is planned ([`public_plan`]) and is one `sacm::edit::batch`.

use std::collections::{HashMap, HashSet};

use sacm::edit::{
    self, BatchError, CreateArgumentPackageInterface, CreateArtifactReference, CreateClaim,
    DeleteElement,
};
use sacm::model::{
    Document, ElementId, ElementKind as SacmKind, LangString, ReferenceEnd, SacmElement,
};

use super::module::{module_named, module_names};
use super::named::{Named, named, unnamed};
use super::{AddError, Refusal, TextSet, argument_package, package_of};
use crate::interfaces::{Interfaced, emptied_interfaces, interface_citations, package_interfaces};
use crate::view::{
    EdgeKind, Node, NodeKind, View, goals_in, is_contract_module, marked_public, referenced_goals,
};
use crate::wellformed::{through_interface, within};

/// The modules the element `id` may be public in, by the SACM ids of their
/// argument packages: its own, then each module of modules around it, from
/// the innermost out (GSN v3 §1:4.6.5). Empty for an element in no argument
/// package, or in a contract module.
pub fn public_modules(document: &Document, id: &str) -> Vec<ElementId> {
    let mut modules = Vec::new();
    let mut next = document.get(id).and_then(argument_package);
    while let Some(package) = next {
        next = document
            .get(package.as_str())
            .and_then(|package| package.parent())
            .filter(|parent| parent.kind() == SacmKind::ArgumentPackage)
            .map(|parent| parent.id().clone());
        modules.push(package);
    }
    modules
}

/// The argument package whose interface holds the citation `citation`.
fn published_in(document: &Document, citation: &str) -> Option<ElementId> {
    document.get(citation)?.parent()?.implements().cloned()
}

/// Whether an interface of the module `module` publishes the element `id`
/// (R26): one that implements that argument package itself, not one around
/// it or in it.
pub fn is_public_in(document: &Document, id: &str, module: &str) -> bool {
    citation_in(document, id, module).is_some()
}

/// The citation that publishes `id` in an interface of `module`: of
/// several, the one that reads through the fewest others.
fn citation_in(document: &Document, id: &str, module: &str) -> Option<ElementId> {
    interface_citations(document, id)
        .into_iter()
        .rev()
        .find(|citation| {
            published_in(document, citation.as_str()).is_some_and(|package| package == *module)
        })
}

/// One element published by a [`PublicPlan`].
#[derive(Clone, Debug, PartialEq, Eq)]
struct Publication {
    /// Its SACM id.
    id: ElementId,
    /// Whether it is a `Claim`, so cited by one declared `asCited`.
    claim: bool,
    /// What the first citation written cites: the element, or the outermost
    /// citation that publishes it already.
    cites: ElementId,
    /// The first module it is written in, by its place in
    /// [`PublicPlan::modules`]; every module after it is written too.
    from: usize,
}

/// What setting or clearing the public mark of a node changes (W67, W107).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicPlan {
    /// The modules written in, the node's own first; none when clearing.
    /// Each with its interface, or `None` for one to be made in it.
    modules: Vec<(ElementId, Option<ElementId>)>,
    publications: Vec<Publication>,
    /// The citations removed, the citing before the cited.
    removed: Vec<ElementId>,
    /// The Goal's context whose promotion changes with it (§1:4.6.5), in
    /// the order the view draws it.
    pub with: Vec<String>,
}

/// The nodes joined to the node `goal` as its context that are of the same
/// argument package and that an away element may repeat (MX7), in the order
/// of their lines, each once: a Context, an Assumption or a Justification,
/// or a Goal as context. Not an away element or a module reference, which
/// stands for what another module publishes.
fn context_of<'v>(document: &Document, view: &'v View, goal: &str) -> Vec<&'v Node> {
    let package = document.get(goal).and_then(argument_package);
    let mut found: Vec<&Node> = Vec::new();
    for edge in &view.edges {
        if edge.kind != EdgeKind::InContextOf || edge.to_relationship || edge.from != goal {
            continue;
        }
        let Some(node) = view.nodes.iter().find(|node| node.id == edge.to) else {
            continue;
        };
        let publishable = document.get(node.id.as_str()).is_some_and(|element| {
            super::away::repeatable(view, element, node) && argument_package(element) == package
        });
        if publishable && !found.iter().any(|each| each.id == node.id) {
            found.push(node);
        }
    }
    found
}

/// W67, W107: what setting the public mark of the node `id` to `public`
/// changes, or `None` when it is that already. `module` names one of its
/// [`public_modules`]: to publish it there, through every module between
/// it and the outermost one in it that publishes it already, or to stop
/// publishing it there and in every module around that. Without `module`,
/// it is published in its own module, or in none.
///
/// # Errors
///
/// [`Refusal::NotANode`], and [`Refusal::NotAround`] when `module` is none
/// of its [`public_modules`]. When setting it, [`Refusal::KindUnknown`] for
/// a node drawn neutral, [`Refusal::NotPublishable`] for a node no
/// away element may repeat (MX7, MX9), [`Refusal::NoPackage`] for one in
/// no argument package, and [`Refusal::SeveralInterfaces`] when several
/// interfaces implement a module it is to be written in. When clearing it,
/// [`Refusal::PublicCitedByAway`] while an away element cites one of the
/// citations it would remove ([`public_citers`] names them), and
/// [`Refusal::Entangled`] when anything else refers to one, and
/// [`Refusal::NamedByMetadata`] when XMI metadata names one (#799).
pub fn public_plan(
    document: &Document,
    view: &View,
    id: &str,
    public: bool,
    module: Option<&str>,
) -> Result<Option<PublicPlan>, Refusal> {
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .ok_or(Refusal::NotANode)?;
    let element = document.get(id).ok_or(Refusal::NotANode)?;
    let is_set = match module {
        None => node.public,
        Some(module) => {
            // CA7 (W74), said before what modules are around it.
            if public && node.contract.is_some() {
                return Err(Refusal::DecoratorInContract);
            }
            if !public_modules(document, id)
                .iter()
                .any(|each| *each == *module)
            {
                return Err(Refusal::NotAround);
            }
            is_public_in(document, id, module)
        }
    };
    if is_set == public {
        return Ok(None);
    }
    if public {
        publish(document, view, node, element, module).map(Some)
    } else {
        withdraw(document, view, node, module).map(Some)
    }
}

/// [`public_plan`] to publish `node`.
fn publish(
    document: &Document,
    view: &View,
    node: &Node,
    element: SacmElement<'_>,
    module: Option<&str>,
) -> Result<PublicPlan, Refusal> {
    // CA7 (W74): a contract module "does not have a module interface of
    // its own and cannot publish public elements" (GSN v3 §1:4.7.3).
    // A mark a file left there (AF-GSN-023) is still cleared.
    if node.contract.is_some() {
        return Err(Refusal::DecoratorInContract);
    }
    // A node drawn neutral is not made public; one an interface
    // publishes is still made private, which needs no kind.
    if node.kind == NodeKind::Neutral {
        return Err(Refusal::KindUnknown);
    }
    // GSN v3 Table 1:4-1: the decorator says the element "can be
    // referenced as an away element", so it goes only on what one may
    // repeat (MX7): not a Strategy, a counter goal or counter evidence,
    // and not an away element, which a citation of would be a signpost
    // (MX9, R22).
    if !super::away::repeatable(view, element, node) {
        return Err(Refusal::NotPublishable);
    }
    package_of(element)?;
    let mut modules = public_modules(document, &node.id);
    let last = module
        .and_then(|module| modules.iter().position(|each| *each == *module))
        .unwrap_or(0);
    modules.truncate(last + 1);
    let publication = |element: SacmElement<'_>| {
        let id = element.id().clone();
        let outermost = modules.iter().enumerate().rev().find_map(|(at, module)| {
            Some((at, citation_in(document, id.as_str(), module.as_str())?))
        });
        let (from, cites) =
            outermost.map_or_else(|| (0, id.clone()), |(at, citation)| (at + 1, citation));
        Publication {
            claim: element.kind() == SacmKind::Claim,
            id,
            cites,
            from,
        }
    };
    let mut publications = vec![publication(element)];
    // §1:4.6.5: a promotion "should ensure that the associated contextual
    // elements for promoted goals are also promoted".
    let mut with = Vec::new();
    if last > 0 && node.kind == NodeKind::Goal {
        for context in context_of(document, view, &node.id) {
            let Some(element) = document.get(context.id.as_str()) else {
                continue;
            };
            let publication = publication(element);
            if publication.from <= last {
                publications.push(publication);
                with.push(context.id.clone());
            }
        }
    }
    let first = publications
        .iter()
        .map(|publication| publication.from)
        .min()
        .unwrap_or(0);
    let mut written = Vec::new();
    for (at, module) in modules.into_iter().enumerate() {
        // Where the node is published already its context joins it; else
        // MX16: "refused when it has several": which interface the user
        // means cannot be told.
        let interface = if at < first {
            None
        } else if let Some(interface) = citation_in(document, &node.id, module.as_str())
            .and_then(|citation| Some(document.get(citation.as_str())?.parent()?.id().clone()))
        {
            Some(interface)
        } else {
            let mut interfaces = package_interfaces(document, module.as_str());
            if interfaces.len() > 1 {
                return Err(Refusal::SeveralInterfaces);
            }
            interfaces.pop()
        };
        written.push((module, interface));
    }
    Ok(PublicPlan {
        modules: written,
        publications,
        removed: Vec::new(),
        with,
    })
}

/// The citations that publish `id` in `module` or a module around it, or
/// in any with no `module`, the citing before the cited.
fn citations_from(document: &Document, id: &str, module: Option<&str>) -> Vec<ElementId> {
    let citations = interface_citations(document, id);
    let Some(module) = module else {
        return citations;
    };
    let modules = public_modules(document, id);
    let from = modules.iter().position(|each| *each == *module);
    let outer: HashSet<&str> = modules
        .iter()
        .skip(from.unwrap_or(modules.len()))
        .map(ElementId::as_str)
        .collect();
    citations
        .into_iter()
        .filter(|citation| {
            published_in(document, citation.as_str())
                .is_some_and(|package| outer.contains(package.as_str()))
        })
        .collect()
}

/// [`public_plan`] to stop publishing `node`.
fn withdraw(
    document: &Document,
    view: &View,
    node: &Node,
    module: Option<&str>,
) -> Result<PublicPlan, Refusal> {
    if !public_citers_in(document, view, &node.id, module).is_empty() {
        return Err(Refusal::PublicCitedByAway);
    }
    let mut removed = citations_from(document, &node.id, module);
    // Anything else that names a citation removed, such as a
    // relationship of an interface, which the diagram does not draw
    // (R15), would change unseen: refused, as W19 refuses. Only one citation citing another
    // (a promotion) is part of what goes; a citation naming another by
    // any other link, such as a metaClaim, is refused too.
    if !removed
        .iter()
        .all(|citation| free(document, citation, &removed))
    {
        return Err(Refusal::Entangled);
    }
    // #799: a citation XMI metadata names would leave it naming
    // nothing, which libSACM refuses. An emptied interface it names
    // stays ([`emptied_interfaces`]).
    unnamed(document, &removed)?;
    let mut with = Vec::new();
    if node.kind == NodeKind::Goal {
        for context in context_of(document, view, &node.id) {
            let goes = context_withdrawn(document, view, &node.id, &context.id, &removed);
            if !goes.is_empty() {
                removed.extend(goes);
                with.push(context.id.clone());
            }
        }
    }
    Ok(PublicPlan {
        modules: Vec::new(),
        publications: Vec::new(),
        removed,
        with,
    })
}

/// Whether nothing but a citation in `going`, by its `citedElement`, names
/// the citation `citation`.
fn free(document: &Document, citation: &ElementId, going: &[ElementId]) -> bool {
    document
        .referrers(citation.as_str())
        .iter()
        .all(|referrer| {
            going.contains(referrer.holder().id()) && referrer.end() == ReferenceEnd::CitedElement
        })
}

/// W107: the promotions of `context` that go with those of the Goal `goal`
/// in `removed`: from the outermost module in, for as long as the Goal goes
/// from that module and nothing else needs the context there: no other
/// Goal it is the context of is public in it, and nothing names the
/// citation. Never the context's mark in its own module, which a promotion
/// does not own.
fn context_withdrawn(
    document: &Document,
    view: &View,
    goal: &str,
    context: &str,
    removed: &[ElementId],
) -> Vec<ElementId> {
    let left: HashSet<ElementId> = removed
        .iter()
        .filter_map(|citation| published_in(document, citation.as_str()))
        .collect();
    let others: Vec<&str> = view
        .edges
        .iter()
        .filter(|edge| {
            edge.kind == EdgeKind::InContextOf
                && !edge.to_relationship
                && edge.to == context
                && edge.from != goal
        })
        .map(|edge| edge.from.as_str())
        .collect();
    let citations = interface_citations(document, context);
    let mut going: Vec<ElementId> = Vec::new();
    for module in public_modules(document, context).iter().skip(1).rev() {
        let here: Vec<ElementId> = citations
            .iter()
            .filter(|citation| published_in(document, citation.as_str()).as_ref() == Some(module))
            .cloned()
            .collect();
        if here.is_empty() {
            continue;
        }
        let with_these: Vec<ElementId> = going.iter().chain(&here).cloned().collect();
        let needed = !left.contains(module)
            || others
                .iter()
                .any(|other| is_public_in(document, other, module.as_str()))
            || here.iter().any(|citation| {
                !free(document, citation, &with_these) || named(document, citation) != Named::Not
            });
        if needed {
            break;
        }
        going = with_these;
    }
    going
}

/// W67: why the public mark of the node `id` cannot be set to `public`, or
/// `Ok` with whether that would change anything: [`public_plan`] with no
/// module named.
///
/// # Errors
///
/// What [`public_plan`] refuses.
pub fn public_change(
    document: &Document,
    view: &View,
    id: &str,
    public: bool,
) -> Result<bool, Refusal> {
    public_plan(document, view, id, public, None).map(|plan| plan.is_some())
}

/// MX16, MX13: the away elements that cite one of the interface citations
/// clearing the public mark of `id` would remove, directly or through
/// further interface citations, in the order the view draws them: what
/// refuses it with [`Refusal::PublicCitedByAway`]. An away element that
/// cites the element itself does not: it is drawn as before, and the GSN
/// check says its module no longer publishes it (AF-GSN-016).
pub fn public_citers(document: &Document, view: &View, id: &str) -> Vec<String> {
    public_citers_in(document, view, id, None)
}

/// [`public_citers`] of what clearing the mark in `module`, and in the
/// modules around it, would remove (W107).
pub fn public_citers_in(
    document: &Document,
    view: &View,
    id: &str,
    module: Option<&str>,
) -> Vec<String> {
    let citations = citations_from(document, id, module);
    if citations.is_empty() {
        return Vec::new();
    }
    view.nodes
        .iter()
        .filter(|node| {
            node.away.is_some()
                && document
                    .get(node.id.as_str())
                    .and_then(SacmElement::cited_element)
                    .is_some_and(|cited| citations.contains(cited))
        })
        .map(|node| node.id.clone())
        .collect()
}

/// MX16, decided by the user on 6 December 2026 ("warn, and switch
/// back"): what making a node public does to a module it gives its first
/// interface. That narrows the module
/// (MX6 c, GSN v3 §2:9.6.7): from then on it publishes only its public
/// elements, and each away element elsewhere that cites another of its
/// elements then cites what it does not publish (AF-GSN-016).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Narrowing {
    /// The argument package given an interface.
    pub package: String,
    /// The away elements that then cite what it does not publish, in the
    /// order the view draws them.
    pub affected: Vec<String>,
    /// The module references that then stand for other goals than they did
    /// (V16), in the order the view draws them (#1771): each names the
    /// module, or one held in it with no interface of its own, which stood
    /// for its top goals and stands for those an interface publishes; or one
    /// that holds the module, with no interface of its own but in a module
    /// that has one, which stands for the goal made public too.
    pub references: Vec<String>,
}

impl PublicPlan {
    /// What it narrows: each module it gives a first interface, the node's
    /// own first. An away element is affected in the innermost of them
    /// that holds what it cites.
    pub fn narrowings(&self, document: &Document, view: &View) -> Vec<Narrowing> {
        let first = self.first();
        let mut narrowings: Vec<Narrowing> = self
            .modules
            .iter()
            .skip(first)
            .filter(|(_, interface)| interface.is_none())
            .map(|(package, _)| Narrowing {
                package: package.as_str().to_owned(),
                affected: Vec::new(),
                references: Vec::new(),
            })
            .collect();
        if narrowings.is_empty() {
            return narrowings;
        }
        // Only what an interface made newly narrows is named: what the
        // module citing it could cite before, and then no longer (AF-GSN-016).
        let interfaced = Interfaced::of(document);
        let after = self.published(&interfaced);
        for node in &view.nodes {
            let Some(away) = node.away.as_ref().filter(|away| away.file.is_none()) else {
                continue;
            };
            let (cited, from) = (away.cites.as_str(), node.module.as_deref());
            // Through an interface it is published; and what one publishes
            // is a contract's to cite as before (CA6).
            if through_interface(document, away)
                || (node.contract.is_some() && interfaced.is_public(document, cited))
                || interfaced.withholds(document, cited, from).is_some()
            {
                continue;
            }
            let Some(module) = after.withholds(document, cited, from) else {
                continue;
            };
            if let Some(narrowing) = narrowings
                .iter_mut()
                .find(|narrowing| narrowing.package == module)
            {
                narrowing.affected.push(node.id.clone());
            }
        }
        let mut changes: HashMap<&str, Option<usize>> = HashMap::new();
        for node in &view.nodes {
            let Some(named) = node.reference.as_ref().map(|names| names.names.as_str()) else {
                continue;
            };
            let at = *changes.entry(named).or_insert_with(|| {
                self.changes_goals(document, view, (&interfaced, &after), &narrowings, named)
            });
            if let Some(at) = at {
                narrowings[at].references.push(node.id.clone());
            }
        }
        narrowings
    }

    /// The away elements that then cite what is not public, and did not
    /// before (AF-GSN-016), in the view's order, where it stops publishing:
    /// each cites the element itself, which refuses nothing (MX13). What a
    /// contract module cites, AF-GSN-024 says, and is not counted.
    pub fn unpublishes(&self, document: &Document, view: &View) -> Vec<String> {
        if self.removed.is_empty() {
            return Vec::new();
        }
        let before = Interfaced::of(document);
        let mut gone = self.removed.clone();
        gone.extend(self.emptied(document));
        let after = Interfaced::without(document, &gone);
        view.nodes
            .iter()
            .filter(|node| {
                node.contract.is_none()
                    && node.away.as_ref().is_some_and(|away| {
                        let from = node.module.as_deref();
                        away.file.is_none()
                            && !through_interface(document, away)
                            && before.withholds(document, &away.cites, from).is_none()
                            && after.withholds(document, &away.cites, from).is_some()
                    })
            })
            .map(|node| node.id.clone())
            .collect()
    }

    /// What the interfaces publish once it is made.
    fn published(&self, before: &Interfaced) -> Interfaced {
        let mut after = before.clone();
        for each in &self.publications {
            for (package, _) in &self.modules[each.from..] {
                after.publish(each.id.as_str(), package.as_str());
            }
        }
        after
    }

    /// V16: which of `narrowings`, the innermost that holds it or else the
    /// innermost it holds, changes the goals that a module reference naming
    /// `module` stands for, or `None` when they stay as they are; given what
    /// the interfaces publish before and after.
    fn changes_goals(
        &self,
        document: &Document,
        view: &View,
        (interfaced, after): (&Interfaced, &Interfaced),
        narrowings: &[Narrowing],
        module: &str,
    ) -> Option<usize> {
        // What a contract reference stands for no interface says.
        if document.get(module).is_none_or(is_contract_module) {
            return None;
        }
        let around = narrowings.iter().position(|narrowing| {
            narrowing.package == module || within(document, module, &narrowing.package)
        });
        // A module that holds the one narrowed: covered by an interface
        // around it, it stands for what a module around it publishes. Not
        // covered, for its top goals, which no interface in it changes.
        let at = around.or_else(|| {
            let holds = |narrowing: &Narrowing| within(document, &narrowing.package, module);
            interfaced
                .covers(document, module)
                .then(|| narrowings.iter().position(holds))
                .flatten()
        })?;
        let itself = narrowings[at].package == module;
        if !itself && !package_interfaces(document, module).is_empty() {
            return None;
        }
        let place = self.modules.iter().position(|(each, _)| *each == *module);
        let goals: Vec<&str> = goals_in(document, view, module)
            .into_iter()
            .filter(|goal| {
                if itself {
                    marked_public(document, goal, module)
                        || self.publications.iter().any(|each| {
                            each.id == *goal.id && place.is_some_and(|place| each.from <= place)
                        })
                } else {
                    after.publishes_around(document, &goal.id, module)
                }
            })
            .map(|goal| goal.id.as_str())
            .collect();
        (referenced_goals(document, view, module) != goals).then_some(at)
    }

    /// The interfaces it removes, those the editor made that it leaves
    /// holding nothing, so their modules share everything again (MX16,
    /// decided by the user on 6 December 2026).
    pub fn emptied(&self, document: &Document) -> Vec<ElementId> {
        emptied_interfaces(document, &self.removed)
    }

    /// The first module something is written in.
    fn first(&self) -> usize {
        self.publications
            .iter()
            .map(|publication| publication.from)
            .min()
            .unwrap_or(0)
    }
}

/// [`PublicPlan::narrowings`] of making `id` public in its own module:
/// `None` when that makes no interface: the mark
/// cannot be set, is set, or its module has an interface already.
pub fn public_narrowing(document: &Document, view: &View, id: &str) -> Option<Narrowing> {
    public_plan(document, view, id, true, None)
        .ok()??
        .narrowings(document, view)
        .into_iter()
        .next()
}

/// [`PublicPlan::emptied`] of clearing the mark of `id`. Empty when it
/// cannot be cleared, or is not set.
pub fn public_widening(document: &Document, view: &View, id: &str) -> Vec<ElementId> {
    match public_plan(document, view, id, false, None) {
        Ok(Some(plan)) => plan.emptied(document),
        _ => Vec::new(),
    }
}

/// [`set_public_in`] with no module named: W67.
///
/// # Errors
///
/// As [`set_public_in`].
pub fn set_public(
    document: &mut Document,
    view: &View,
    id: &str,
    public: bool,
) -> Result<TextSet, AddError> {
    set_public_in(document, view, id, public, None)
}

/// W67, W107: makes the node `id` public, or clears the mark, in `module`
/// as [`public_plan`] says. Setting it is
/// `CreateClaim` (declared `asCited`) or `CreateArtifactReference`, of the
/// element's own class, in the interface that implements its argument
/// package, with `isCitation` and `citedElement` naming it, as W60 and W66
/// cite (§11.5: "an ArgumentPackageInterface may contain an 'asCited'
/// Claim, with its 'citedElement' pointing to the Claim"); when the package
/// has no interface, first `CreateArgumentPackageInterface` in it,
/// implementing it, with no name and an id no module is named by, so that
/// MX5 identifies every module as before. In a module of modules the same,
/// its citation naming the one a module further in was given (W107).
/// Clearing it is `DeleteElement` of
/// each citation in an interface that reads through to it and publishes
/// it; an interface the editor made, left with nothing, goes in the same
/// step ([`public_widening`]), so the module shares everything again. Any
/// other interface left with nothing stays: the file keeps it, and with it
/// the module still has an interface (MX6, AF-GSN-016).
///
/// # Errors
///
/// What [`public_plan`] refuses, as [`AddError::Refused`];
/// [`AddError::Edit`] when libSACM refuses an operation, which is a fault in
/// these rules. The document is then unchanged.
pub fn set_public_in(
    document: &mut Document,
    view: &View,
    id: &str,
    public: bool,
    module: Option<&str>,
) -> Result<TextSet, AddError> {
    let Some(plan) = public_plan(document, view, id, public, module).map_err(AddError::Refused)?
    else {
        return Ok(TextSet::Unchanged);
    };
    let mutation = edit::batch(document, |tx| write(tx, plan)).map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// W67: makes each node of `ids` public in its own module, in their order,
/// as [`set_public`] makes one, all in one batch, which costs what the
/// document holds. `view` is the document's before the first: what is read
/// from it, what each node is and whether it is public, no other's mark
/// changes.
///
/// # Errors
///
/// The place in `ids` of the first node that cannot be made public, and why,
/// as [`set_public`] says. The document is then unchanged.
pub fn set_all_public(
    document: &mut Document,
    view: &View,
    ids: &[String],
) -> Result<(), (usize, AddError)> {
    edit::batch(document, |tx| {
        for (at, id) in ids.iter().enumerate() {
            let plan = public_plan(tx.document(), view, id, true, None)
                .map_err(|refusal| (at, AddError::Refused(refusal)))?;
            if let Some(plan) = plan {
                write(tx, plan).map_err(|error| (at, AddError::Edit(error)))?;
            }
        }
        Ok(())
    })
    .map(|_| ())
}

/// The operations of `plan`, made of the document `tx` holds.
fn write(tx: &mut edit::Batch<'_>, plan: PublicPlan) -> Result<(), BatchError> {
    let emptied = plan.emptied(tx.document());
    let first = plan.first();
    let made: HashMap<usize, ElementId> = plan
        .modules
        .iter()
        .enumerate()
        .skip(first)
        .filter(|(_, (_, interface))| interface.is_none())
        .map(|(at, (package, _))| (at, interface_id(tx.document(), package.as_str())))
        .collect();
    for citation in plan.removed {
        tx.apply(DeleteElement::new(citation))?;
    }
    // An interface the editor made, left with nothing: removed in
    // the same step, so the module shares everything again (MX16).
    for interface in emptied {
        tx.apply(DeleteElement::new(interface))?;
    }
    let mut cited: Vec<ElementId> = plan
        .publications
        .iter()
        .map(|publication| publication.cites.clone())
        .collect();
    for (at, (package, existing)) in plan.modules.iter().enumerate().skip(first) {
        let interface = match (existing, made.get(&at)) {
            (Some(interface), _) => interface.clone(),
            (None, Some(made)) => {
                tx.apply(
                    CreateArgumentPackageInterface::new(
                        package.clone(),
                        LangString::default(),
                        package.clone(),
                    )
                    .with_id(made.clone()),
                )?;
                made.clone()
            }
            (None, None) => unreachable!("an id is made when there is no interface"),
        };
        for (publication, cited) in plan.publications.iter().zip(&mut cited) {
            if publication.from > at {
                continue;
            }
            let created = if publication.claim {
                tx.apply(CreateClaim::new(interface.clone(), LangString::default()))?
            } else {
                tx.apply(CreateArtifactReference::new(
                    interface.clone(),
                    LangString::default(),
                ))?
            };
            let citation = created.created_ids()[0].clone();
            super::away::cite(
                tx,
                &citation,
                &super::away::Cited::from(&*cited),
                publication.claim,
            )?;
            *cited = citation;
        }
    }
    Ok(())
}

/// An id for a new interface of `package`: `<package>_interface`, or the
/// first `<package>_interface_<n>` from 2, that is free (no element, part
/// or preserved content holds it, and no reference or XMI metadata names
/// it, so that none comes to name the interface: #778) and that no module,
/// interface or contract module has as its name (MX5, R28: one named by
/// another's id is drawn by its own id). Each such name refuses at most one
/// candidate, so one is found. For a package whose id is no `NCName`,
/// `<package>_interface`
/// is taken as free, since `Document::is_id_free` does not check an id's
/// form, and libSACM then refuses it as no `NCName`, so the interface is not
/// made.
fn interface_id(document: &Document, package: &str) -> ElementId {
    let base = format!("{package}_interface");
    let candidates = std::iter::once(base.clone()).chain((2u64..).map(|n| format!("{base}_{n}")));
    super::free_id::first_free(
        document,
        candidates,
        |candidate| module_named(document, candidate),
        module_names(document),
    )
    .map_or_else(|| ElementId::from(base), ElementId::from)
}
