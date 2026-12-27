//! A module reference added (W68 in `docs/standards/sacm-gsn-mapping.md`;
//! M8 of the modular plan, `docs/roadmap/modular-extension.md`, MX17).
//!
//! [`reference_choice`] answers, for a node, whether a module reference can
//! go under it in support and as context, and [`referable`] which modules it
//! may name; [`add_module_reference`] adds one, as one `sacm::edit::batch`.
//! What is added is an `ArtifactReference` of the parent's argument package
//! whose `referencedArtifactElement` is the one `ArgumentPackage` chosen,
//! with no text or identifier of its own, joined to the parent by
//! `AssertedEvidence` (support) or `AssertedContext` (context): the inverse
//! of R27. A contract reference is not added: the contracts plan makes
//! contract modules (K2, W71) and leaves contract references to the files
//! that hold them. Neither goes into a contract module (AF-EDIT-081, CA7).

use sacm::edit::{
    self, BatchError, CreateArtifactReference, CreateAssertedContext, CreateAssertedEvidence,
    SetReferences,
};
use sacm::model::{Document, ElementId, LangString, ReferenceEnd};

use super::contract_module::is_case_module;
use super::{AddError, Added, Parent, Plan, Refusal, Target, plan};
use crate::ElementKind;
use crate::view::View;
use crate::wellformed::refers_back;

/// Whether a module reference can go under a node, in support and as
/// context (GSN v3 Table 1:4-2: "goal-to-module_reference" under both,
/// "strategy-to-module_reference" under `InContextOf` only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReferenceChoice {
    /// Why it cannot be added in support, by evidence, or `None`.
    pub refusal: Option<Refusal>,
    /// Why it cannot be added as context, or `None`.
    pub context_refusal: Option<Refusal>,
}

/// Whether a module reference can go under `parent`, where `view` is the
/// whole case's view of `document`: refused as a Solution added there is in
/// support, as a Context as context, and with [`Refusal::ReferenceNotElsewhere`]
/// when no module of the case may be named from there (none in a pattern's
/// copy, R35).
pub fn reference_choice(document: &Document, view: &View, parent: &str) -> ReferenceChoice {
    let elsewhere = place(document, view, parent, ElementKind::Context)
        .ok()
        .is_some_and(|plan| {
            document.elements().any(|module| {
                is_case_module(document, module)
                    && referable(document, &plan.package, module.id().as_str())
            })
        });
    let joined = |kind: ElementKind| {
        place(document, view, parent, kind)
            .err()
            .or_else(|| (!elsewhere).then_some(Refusal::ReferenceNotElsewhere))
    };
    ReferenceChoice {
        refusal: joined(ElementKind::Solution),
        context_refusal: joined(ElementKind::Context),
    }
}

/// W68: whether a module reference that goes into the argument package
/// `home` may name the argument package `module`: another than `home`, not
/// one that holds `home`, and not one whose module references lead back to
/// either, whose argument would then support itself (GSN v3 §1:4.3.7;
/// AF-GSN-019's `refers_back`).
pub fn referable(document: &Document, home: &ElementId, module: &str) -> bool {
    !refers_back(document, home.as_str(), module)
}

/// Adds a module reference under the node `parent`, naming the argument
/// package `module`, where `view` is the whole case's view of `document` as
/// it is: joined by evidence (support), or as context when `as_context`
/// (W68). Support under an undeveloped Goal develops it (W11). The
/// reference is the element answered.
///
/// # Errors
///
/// [`AddError::Refused`] as [`reference_choice`] refuses there; with
/// [`Refusal::NotAModule`] when `module` is no argument package of the file,
/// or is one in a pattern's copy (R35), and [`Refusal::ReferenceNotElsewhere`] when it is the parent's, or holds
/// it. [`AddError::Edit`] when libSACM refuses an operation, which is a
/// fault in these rules. The document is then unchanged.
pub fn add_module_reference(
    document: &mut Document,
    view: &View,
    parent: &str,
    module: &str,
    as_context: bool,
) -> Result<Added, AddError> {
    let kind = if as_context {
        ElementKind::Context
    } else {
        ElementKind::Solution
    };
    let plan = place(document, view, parent, kind).map_err(AddError::Refused)?;
    let named = document
        .get(module)
        .filter(|element| is_case_module(document, *element))
        .ok_or(AddError::Refused(Refusal::NotAModule))?
        .id()
        .clone();
    if !referable(document, &plan.package, module) {
        return Err(AddError::Refused(Refusal::ReferenceNotElsewhere));
    }
    // W60's circle, by a reference: a goal it would stand for is the parent,
    // or stands above it through an away element (#1771).
    let above = super::away::above(document, view, parent);
    if crate::view::referenced_goals(document, view, module)
        .iter()
        .any(|goal| above.contains(goal))
    {
        return Err(AddError::Refused(Refusal::UnderItself));
    }
    let package = plan.package.clone();
    let mut made: Option<String> = None;
    // W11.
    let developed = plan.developed(document);
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let created = tx.apply(CreateArtifactReference::new(
            package.clone(),
            LangString::default(),
        ))?;
        let reference = created.created_ids()[0].clone();
        tx.apply(SetReferences::new(
            reference.clone(),
            ReferenceEnd::ReferencedArtifactElement,
            [named.clone()],
        ))?;
        match &plan.parent {
            Parent::Goal(node) | Parent::Strategy { node, .. } if as_context => {
                tx.apply(CreateAssertedContext::new(
                    package.clone(),
                    LangString::default(),
                    [reference.clone()],
                    node.clone(),
                ))?;
            }
            Parent::Goal(goal) => {
                tx.apply(CreateAssertedEvidence::new(
                    package.clone(),
                    LangString::default(),
                    [reference.clone()],
                    goal.clone(),
                ))?;
            }
            // `place` refuses the rest: support under a Strategy, and the
            // canvas.
            Parent::Canvas | Parent::Strategy { .. } => {}
        }
        for step in developed {
            tx.apply(step)?;
        }
        made = Some(reference.as_str().to_owned());
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Added {
        element: made.unwrap_or_default(),
        mutation,
    })
}

/// Where an add of `kind` under `parent` goes, as the add menu plans it: a
/// module reference is refused where a Solution (support) or a Context
/// (context) is.
fn place(
    document: &Document,
    view: &View,
    parent: &str,
    kind: ElementKind,
) -> Result<Plan, Refusal> {
    // CA7 (W74): "A module reference cannot be used within a contract
    // module" (Table 1:4-1), under any node of one or on its canvas.
    if document
        .get(parent)
        .is_some_and(crate::view::is_contract_module)
    {
        return Err(Refusal::ReferenceInContract);
    }
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == parent)
        .ok_or(Refusal::NotANode)?;
    if node.contract.is_some() {
        return Err(Refusal::ReferenceInContract);
    }
    plan(document, view, Target::Node(parent), kind, None)
}
