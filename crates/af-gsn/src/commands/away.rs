//! An away goal, assumption or justification added (W60 to W62 in
//! `docs/standards/sacm-gsn-mapping.md`; M3 of the modular plan,
//! `docs/roadmap/modular-extension.md`, MX2 to MX9).
//!
//! [`away_choices`] answers, for a node, which away kinds can be added under
//! it and which elements of which other modules each may cite; [`add_away`]
//! adds one, as one `sacm::edit::batch`. What is added is a `Claim` of the
//! parent's argument package with `isCitation`, `citedElement` naming the
//! element chosen and the declaration `asCited` (MX2, MX3), and no text or
//! identifier of its own (MX4, MX11). It reads back by R19 as an away
//! element of the kind the cited element is drawn as, joined to the parent
//! as W1, W3 and W5 to W7 join that kind.

use sacm::edit::{
    self, AddReference, BatchError, CreateAssertedContext, CreateAssertedInference, CreateClaim,
    DeleteElement, SetAssertionDeclaration, SetFlag, SetReferences,
};
use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, Flag, LangString,
    ReferenceEnd, SacmElement,
};

use std::collections::{HashMap, HashSet};

use super::{AddError, Added, Parent, Plan, Refusal, Target, argument_package, plan};
use crate::ElementKind;
use crate::view::{EdgeKind, Node, NodeKind, PLACEHOLDER_KEY, View, module_identifier};

/// The kinds an away element of this step repeats (MX7), in the order the
/// add menu lists them. Away solutions and contexts come with M4.
pub const AWAY_KINDS: [ElementKind; 3] = [
    ElementKind::Goal,
    ElementKind::Assumption,
    ElementKind::Justification,
];

/// One away kind the add menu lists for a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AwayChoice {
    pub kind: ElementKind,
    /// Why it cannot be added joined as its kind is joined (an away goal by
    /// support, an assumption or a justification as context), or `None`.
    pub refusal: Option<Refusal>,
    /// For an away goal, why it cannot be added joined as context instead
    /// (GSN v3 §1:4.3.8), or `None`; the same as `refusal` for the others,
    /// which are always context.
    pub context_refusal: Option<Refusal>,
}

/// An argument package whose elements an away element under the node may
/// cite (MX6): another argument package of the file than the node's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AwayModule {
    /// Its SACM id.
    pub package: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    /// The nodes it holds that an away element may repeat (MX7), in the
    /// order the view draws them; the kind of each is its node's.
    pub elements: Vec<String>,
}

/// What the add menu offers of away elements under a node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AwayChoices {
    /// The three kinds, in [`AWAY_KINDS`] order.
    pub kinds: Vec<AwayChoice>,
    /// Every argument package other than the parent's, in document order,
    /// each with the elements any of them may cite, possibly none (MX6):
    /// the dialog lists a module with nothing of a kind and says so. None
    /// for a node nothing may go under.
    pub modules: Vec<AwayModule>,
}

/// The away kinds that can go under the node `parent`, where `view` is the
/// whole case's view of `document`, and the elements of other modules each
/// may cite.
pub fn away_choices(document: &Document, view: &View, parent: &str) -> AwayChoices {
    let home = place(document, view, parent, ElementKind::Context)
        .ok()
        .map(|plan| plan.package);
    let modules: Vec<AwayModule> = match &home {
        Some(home) => modules(document, view, home, &above(view, parent)),
        None => Vec::new(),
    };
    let offered = |kind: ElementKind| {
        modules
            .iter()
            .flat_map(|module| &module.elements)
            .any(|id| {
                view.nodes
                    .iter()
                    .any(|node| node.id == *id && node.kind.element_kind() == Some(kind))
            })
    };
    let kinds = AWAY_KINDS
        .iter()
        .map(|&kind| {
            let joined = |context: bool| {
                let refusal = place(document, view, parent, join_kind(kind, context)).err();
                refusal.or_else(|| (!offered(kind)).then_some(Refusal::AwayNotElsewhere))
            };
            AwayChoice {
                kind,
                refusal: joined(false),
                context_refusal: joined(true),
            }
        })
        .collect();
    AwayChoices { kinds, modules }
}

/// Adds an away element of `kind` under the node `parent`, citing the
/// element `cites` of another module, where `view` is the whole case's view
/// of `document` as it is. An away goal is joined by support (W1, W3), or
/// as context when `as_context` (§1:4.3.8); an away assumption or
/// justification always as context (W5 to W7). Support under an undeveloped
/// Goal develops it (W11). The away `Claim` is the element answered.
///
/// # Errors
///
/// [`AddError::Refused`] as [`away_choices`] refuses the kind there, and
/// with [`Refusal::AwayNotElsewhere`] or [`Refusal::AwayNotOfKind`] for an
/// element that may not be cited; [`AddError::Edit`] when libSACM refuses
/// an operation, which is a fault in these rules. The document is then
/// unchanged.
pub fn add_away(
    document: &mut Document,
    view: &View,
    parent: &str,
    kind: ElementKind,
    cites: &str,
    as_context: bool,
) -> Result<Added, AddError> {
    if !AWAY_KINDS.contains(&kind) {
        return Err(AddError::Refused(Refusal::AwayNotOfKind));
    }
    let context = as_context || kind != ElementKind::Goal;
    let plan =
        place(document, view, parent, join_kind(kind, context)).map_err(AddError::Refused)?;
    citable(document, view, &plan.package, cites, kind).map_err(AddError::Refused)?;
    // W60: a repetition of what the parent supports would argue in a circle.
    if above(view, parent).contains(cites) {
        return Err(AddError::Refused(Refusal::UnderItself));
    }
    let cited = ElementId::from(cites);
    let package = plan.package.clone();
    let mut made: Option<String> = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        // W3: the place a Strategy holds for its first Goal becomes the
        // away goal, as it becomes a Goal added there.
        if let (
            false,
            Parent::Strategy {
                placeholder: Some((claim, tag)),
                ..
            },
        ) = (context, &plan.parent)
        {
            tx.apply(DeleteElement::new(tag.clone()))?;
            cite(tx, claim, &cited)?;
            made = Some(claim.as_str().to_owned());
            return Ok(());
        }
        let created = tx.apply(CreateClaim::new(package.clone(), LangString::default()))?;
        let away = created.created_ids()[0].clone();
        cite(tx, &away, &cited)?;
        match (&plan.parent, context) {
            // W5 to W7, and an away goal as context (§1:4.3.8).
            (Parent::Goal(node) | Parent::Strategy { node, .. }, true) => {
                tx.apply(CreateAssertedContext::new(
                    package.clone(),
                    LangString::default(),
                    [away.clone()],
                    node.clone(),
                ))?;
            }
            // W1.
            (Parent::Goal(goal), false) => {
                tx.apply(CreateAssertedInference::new(
                    package.clone(),
                    LangString::default(),
                    [away.clone()],
                    goal.clone(),
                ))?;
                // W11.
                if plan.develops {
                    tx.apply(SetAssertionDeclaration::new(
                        goal.clone(),
                        AssertionDeclaration::Asserted,
                    ))?;
                }
            }
            // W3.
            (
                Parent::Strategy {
                    inference: Some(inference),
                    ..
                },
                false,
            ) => {
                tx.apply(AddReference::new(
                    inference.clone(),
                    ReferenceEnd::Source,
                    away.clone(),
                ))?;
            }
            // `place` refuses the rest.
            (Parent::Canvas | Parent::Strategy { .. }, _) => {}
        }
        made = Some(away.as_str().to_owned());
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Added {
        element: made.unwrap_or_default(),
        mutation,
    })
}

/// W60 (MX2, MX3): `claim` cites `cited`, declared `asCited`.
fn cite(tx: &mut edit::Batch<'_>, claim: &ElementId, cited: &ElementId) -> Result<(), BatchError> {
    tx.apply(SetFlag::new(claim.clone(), Flag::IsCitation, true))?;
    tx.apply(SetReferences::new(
        claim.clone(),
        ReferenceEnd::CitedElement,
        [cited.clone()],
    ))?;
    tx.apply(SetAssertionDeclaration::new(
        claim.clone(),
        AssertionDeclaration::AsCited,
    ))?;
    Ok(())
}

/// The kind an add of the same join is planned as: a Goal for support, a
/// Context for context (W1, W3, W5 to W7).
fn join_kind(kind: ElementKind, context: bool) -> ElementKind {
    if context || kind != ElementKind::Goal {
        ElementKind::Context
    } else {
        ElementKind::Goal
    }
}

/// Where an add of `kind` under `parent` goes, as the add menu plans it:
/// its refusals are an away element's too (W61).
fn place(
    document: &Document,
    view: &View,
    parent: &str,
    kind: ElementKind,
) -> Result<Plan, Refusal> {
    if !view.nodes.iter().any(|node| node.id == parent) {
        return Err(Refusal::NotANode);
    }
    plan(document, view, Target::Node(parent), kind, None)
}

/// MX6, MX7, MX9: whether the element `cites` may be repeated by an away
/// element of `kind` that goes into the argument package `home`.
fn citable(
    document: &Document,
    view: &View,
    home: &ElementId,
    cites: &str,
    kind: ElementKind,
) -> Result<(), Refusal> {
    let element = document.get(cites).ok_or(Refusal::AwayNotOfKind)?;
    let Some(package) = argument_package(element) else {
        return Err(Refusal::AwayNotElsewhere);
    };
    if package == *home {
        return Err(Refusal::AwayNotElsewhere);
    }
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == cites)
        .ok_or(Refusal::AwayNotOfKind)?;
    if !repeatable(view, element, node) || node.kind.element_kind() != Some(kind) {
        return Err(Refusal::AwayNotOfKind);
    }
    Ok(())
}

/// MX7, MX9: a node an away goal, assumption or justification may repeat:
/// a `Claim`, not a citation, drawn as a Goal, an Assumption or a
/// Justification; not a counter goal, which challenges, nor a placeholder
/// (R16), which a citation would make drawn.
fn repeatable(view: &View, element: SacmElement<'_>, node: &Node) -> bool {
    element.kind() == SacmKind::Claim
        && !element.is_citation()
        && node.away.is_none()
        && matches!(
            node.kind,
            NodeKind::Goal | NodeKind::Assumption | NodeKind::Justification
        )
        && crate::view::tagged(element, PLACEHOLDER_KEY).is_none()
        && !view
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == node.id)
}

/// The node `node` and what it is under, by support or context, where a
/// node stands also where an away element repeating it stands (R19): what
/// an away element under `node` may not repeat (W60), or the argument
/// would be circular, as W22 refuses a move under itself.
fn above<'v>(view: &'v View, node: &'v str) -> HashSet<&'v str> {
    let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in view.edges.iter().filter(|edge| {
        !edge.to_relationship && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
    }) {
        parents
            .entry(edge.to.as_str())
            .or_default()
            .push(edge.from.as_str());
    }
    let mut repeated: HashMap<&str, Vec<&str>> = HashMap::new();
    for repetition in &view.nodes {
        if let Some(away) = &repetition.away {
            repeated
                .entry(away.cites.as_str())
                .or_default()
                .push(repetition.id.as_str());
        }
    }
    let mut seen: HashSet<&str> = HashSet::new();
    let mut stack = vec![node];
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        let stands = std::iter::once(id).chain(repeated.get(id).into_iter().flatten().copied());
        for at in stands {
            stack.extend(parents.get(at).into_iter().flatten().copied());
        }
    }
    seen
}

/// The argument packages other than `home`, each with the nodes an away
/// element may repeat, possibly none (MX6: before interfaces are edited,
/// any element of another package).
fn modules(
    document: &Document,
    view: &View,
    home: &ElementId,
    above: &HashSet<&str>,
) -> Vec<AwayModule> {
    let mut found: Vec<AwayModule> = Vec::new();
    for package in document
        .elements()
        .filter(|element| element.kind() == SacmKind::ArgumentPackage && element.id() != home)
    {
        let elements: Vec<String> = view
            .nodes
            .iter()
            .filter(|node| {
                document.get(&node.id).is_some_and(|element| {
                    argument_package(element).as_ref() == Some(package.id())
                        && repeatable(view, element, node)
                        && !above.contains(node.id.as_str())
                })
            })
            .map(|node| node.id.clone())
            .collect();
        // Listed with nothing to cite too, so the dialog can say why it
        // offers nothing from it.
        found.push(AwayModule {
            package: package.id().as_str().to_owned(),
            identifier: module_identifier(document, package.id().as_str())
                .unwrap_or_else(|| package.id().as_str().to_owned()),
            elements,
        });
    }
    found
}
