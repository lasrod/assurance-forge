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

use super::module::{module_named, module_names};
use super::named::unnamed;
use super::{AddError, Refusal, TextSet, argument_package, package_of};
use crate::interfaces::{Interfaced, emptied_interfaces, interface_citations, package_interfaces};
use crate::view::{NodeKind, View};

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
/// [`Refusal::Entangled`] when anything else refers to one, and
/// [`Refusal::NamedByMetadata`] when XMI metadata names one (#799).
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
        let package = package_of(element)?;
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
        // Anything else that names a citation removed, such as a
        // relationship of an interface, which the diagram does not draw
        // (R15), would change unseen: refused, as W19 refuses. Only one citation citing another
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
        // #799: a citation XMI metadata names would leave it naming
        // nothing, which libSACM refuses. An emptied interface it names
        // stays ([`emptied_interfaces`]).
        unnamed(document, &citations)?;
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

/// MX16, decided by the user on 6 December 2026 ("warn, and switch
/// back"): what making the node `id` public does to its module when the
/// module has no interface. The interface made for it narrows the module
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
}

/// [`Narrowing`]: `None` when setting the mark of `id` makes no interface:
/// it cannot be set, is set, or its module has an interface already.
pub fn public_narrowing(document: &Document, view: &View, id: &str) -> Option<Narrowing> {
    if public_change(document, view, id, true) != Ok(true) {
        return None;
    }
    let package = argument_package(document.get(id)?)?;
    if !package_interfaces(document, package.as_str()).is_empty() {
        return None;
    }
    // An element already public, or held in a module an interface already
    // narrows, is reported or not as before: only what this interface
    // newly narrows is named.
    let interfaced = Interfaced::of(document);
    let within = |cited: &str| {
        let mut holder = document.get(cited).and_then(SacmElement::parent);
        while let Some(container) = holder {
            if container.id() == &package {
                return true;
            }
            holder = container.parent();
        }
        false
    };
    let affected = view
        .nodes
        .iter()
        .filter(|node| {
            node.away.as_ref().is_some_and(|away| {
                let cited = away.cites.as_str();
                cited != id && !interfaced.holds(document, cited) && within(cited)
            })
        })
        .map(|node| node.id.clone())
        .collect();
    Some(Narrowing {
        package: package.as_str().to_owned(),
        affected,
    })
}

/// MX16, decided by the user on 6 December 2026: the interfaces clearing
/// the mark of `id` removes with it, those the editor made that it leaves
/// holding nothing, so their modules share everything again. Empty when it
/// cannot be cleared, or is not set.
pub fn public_widening(document: &Document, view: &View, id: &str) -> Vec<ElementId> {
    if public_change(document, view, id, false) != Ok(true) {
        return Vec::new();
    }
    emptied_interfaces(document, &interface_citations(document, id))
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
/// each citation in an interface that reads through to it and publishes
/// it; an interface the editor made, left with nothing, goes in the same
/// step ([`public_widening`]), so the module shares everything again. Any
/// other interface left with nothing stays: the file keeps it, and with it
/// the module still has an interface (MX6, AF-GSN-016).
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
        let package = package_of(element).map_err(AddError::Refused)?;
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
            super::away::cite(tx, &citation, &super::away::Cited::from(&cited), claim)?;
            Ok(())
        })
    } else {
        let citations = interface_citations(document, id);
        let emptied = emptied_interfaces(document, &citations);
        edit::batch(document, |tx| -> Result<(), BatchError> {
            for citation in citations {
                tx.apply(DeleteElement::new(citation))?;
            }
            // An interface the editor made, left with nothing: removed in
            // the same step, so the module shares everything again (MX16).
            for interface in emptied {
                tx.apply(DeleteElement::new(interface))?;
            }
            Ok(())
        })
    }
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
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
