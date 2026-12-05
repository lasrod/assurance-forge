//! The public decorator set and cleared (W67 in
//! `docs/standards/sacm-gsn-mapping.md`; M7 of the modular plan,
//! `docs/roadmap/modular-extension.md`, MX16): the inverse of R26.
//!
//! Public means some interface of the element's module cites it (MX16 b).
//! Setting it adds a citation of the element to the one interface that
//! implements its argument package, made in the package when it has none;
//! clearing it removes the citations in interfaces that read through to it
//! (`crate::interfaces::interface_citations`). Each is one
//! `sacm::edit::batch`.

use sacm::edit::{
    self, BatchError, CreateArgumentPackageInterface, CreateArtifactReference, CreateClaim,
    DeleteElement,
};
use sacm::model::{
    Document, ElementId, ElementKind as SacmKind, LangString, ReferenceEnd, SacmElement,
};

use super::{AddError, Refusal, TextSet, argument_package};
use crate::interfaces::{interface_citations, package_interfaces};
use crate::view::{NodeKind, View, is_module};

/// W67: why the public mark of the node `id` cannot be set to `public`, or
/// `Ok` with whether that would change anything.
///
/// # Errors
///
/// [`Refusal::NotANode`]. When setting it, [`Refusal::KindUnknown`] for a
/// node drawn neutral, [`Refusal::NotPublishable`] for a node no
/// away element may repeat (MX7, MX9), [`Refusal::NoPackage`] for one in
/// no argument package, and [`Refusal::SeveralInterfaces`] when several
/// interfaces implement its package. When clearing it,
/// [`Refusal::PublicCitedByAway`] while an away element cites one of the
/// citations it would remove ([`public_citers`] names them), and
/// [`Refusal::Entangled`] when anything else refers to one.
pub fn public_change(
    document: &Document,
    view: &View,
    id: &str,
    public: bool,
) -> Result<bool, Refusal> {
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .ok_or(Refusal::NotANode)?;
    let element = document.get(id).ok_or(Refusal::NotANode)?;
    if node.public == public {
        return Ok(false);
    }
    if public {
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
        let package = argument_package(element).ok_or(Refusal::NoPackage)?;
        // MX16: "refused when it has several": which interface the user
        // means cannot be told.
        if package_interfaces(document, package.as_str()).len() > 1 {
            return Err(Refusal::SeveralInterfaces);
        }
    } else {
        if !public_citers(document, view, id).is_empty() {
            return Err(Refusal::PublicCitedByAway);
        }
        let citations = interface_citations(document, id);
        // Anything else that names a citation removed, such as a binding's
        // relationship (R15), which the diagram does not draw, would change
        // unseen: refused, as W19 refuses. Only one citation citing another
        // (a promotion) is part of what goes; a citation naming another by
        // any other link, such as a metaClaim, is refused too.
        for citation in &citations {
            for referrer in document.referrers(citation.as_str()) {
                let holder = referrer.holder();
                if !(citations.contains(holder.id())
                    && referrer.end() == ReferenceEnd::CitedElement)
                {
                    return Err(Refusal::Entangled);
                }
            }
        }
    }
    Ok(true)
}

/// MX16, MX13: the away elements that cite one of the interface citations
/// clearing the public mark of `id` would remove, directly or through
/// further interface citations, in the order the view draws them: what
/// refuses it with [`Refusal::PublicCitedByAway`]. An away element that
/// cites the element itself does not: it is drawn as before, and the GSN
/// check says its module no longer publishes it (AF-GSN-016).
pub fn public_citers(document: &Document, view: &View, id: &str) -> Vec<String> {
    let citations = interface_citations(document, id);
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

/// W67: makes the node `id` public, or clears the mark. Setting it is
/// `CreateClaim` (declared `asCited`) or `CreateArtifactReference`, of the
/// element's own class, in the interface that implements its argument
/// package, with `isCitation` and `citedElement` naming it, as W60 and W66
/// cite (§11.5: "an ArgumentPackageInterface may contain an 'asCited'
/// Claim, with its 'citedElement' pointing to the Claim"); when the package
/// has no interface, first `CreateArgumentPackageInterface` in it,
/// implementing it, with no name and an id no module is named by, so that
/// MX5 identifies every module as before. Clearing it is `DeleteElement` of
/// each citation in an interface that reads through to it. An interface
/// left with nothing stays: the file keeps it, and with it the module still
/// has an interface (MX6, AF-GSN-016).
///
/// # Errors
///
/// What [`public_change`] refuses, as [`AddError::Refused`];
/// [`AddError::Edit`] when libSACM refuses an operation, which is a fault in
/// these rules. The document is then unchanged.
pub fn set_public(
    document: &mut Document,
    view: &View,
    id: &str,
    public: bool,
) -> Result<TextSet, AddError> {
    if !public_change(document, view, id, public).map_err(AddError::Refused)? {
        return Ok(TextSet::Unchanged);
    }
    let element = document
        .get(id)
        .ok_or(AddError::Refused(Refusal::NotANode))?;
    let cited = element.id().clone();
    let claim = element.kind() == SacmKind::Claim;
    let mutation = if public {
        let package = argument_package(element).ok_or(AddError::Refused(Refusal::NoPackage))?;
        let existing = package_interfaces(document, package.as_str())
            .into_iter()
            .next();
        let made = existing
            .is_none()
            .then(|| interface_id(document, package.as_str()));
        edit::batch(document, |tx| -> Result<(), BatchError> {
            let interface = match (&existing, &made) {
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
            let created = if claim {
                tx.apply(CreateClaim::new(interface, LangString::default()))?
            } else {
                tx.apply(CreateArtifactReference::new(
                    interface,
                    LangString::default(),
                ))?
            };
            let citation = created.created_ids()[0].clone();
            super::away::cite(tx, &citation, &cited, claim)?;
            Ok(())
        })
    } else {
        let citations = interface_citations(document, id);
        edit::batch(document, |tx| -> Result<(), BatchError> {
            for citation in citations {
                tx.apply(DeleteElement::new(citation))?;
            }
            Ok(())
        })
    }
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// An id for a new interface of `package`: `<package>_interface`, or the
/// first `<package>_interface_<n>` from 2, that no element has and no
/// module has as its name (MX5: a module named by another's id is drawn
/// by its own id).
fn interface_id(document: &Document, package: &str) -> ElementId {
    let named = |id: &str| {
        document.elements().any(|element| {
            is_module(element.kind())
                && element.name().and_then(LangString::content).map(str::trim) == Some(id)
        })
    };
    let base = format!("{package}_interface");
    std::iter::once(base.clone())
        .chain((2u64..).map(|n| format!("{base}_{n}")))
        .find(|candidate| !document.contains(candidate.as_str()) && !named(candidate))
        .map(ElementId::from)
        .unwrap_or_else(|| ElementId::from(base))
}
