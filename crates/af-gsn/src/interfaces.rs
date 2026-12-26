//! What a module's interfaces publish: GSN's public decorator (MX16 of the
//! modular plan, `docs/roadmap/modular-extension.md`; R26 and W67 of
//! `docs/standards/sacm-gsn-mapping.md`).
//!
//! An element is public when an `ArgumentPackageInterface` cites it: GSN v3
//! §2:9.6.2, "all elements that appear in an interface of the module are
//! public and should be rendered with the public decorator in all views";
//! SACM 2.3 §11.6, an interface "refers to ArgumentationElements using
//! isCitation=True that reside within the same ArgumentPackage", and
//! "implements" the package it declares. A citation in an interface may cite
//! a citation in another interface, as a containing module's interface
//! promotes an element of a contained module's (§1:4.6.5): it is read
//! through, each once, as R20 reads an away element's.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use sacm::model::{Document, ElementId, ElementKind as SacmKind, ReferenceEnd, SacmElement};

/// The interface a citation is held in: its parent, when that is an
/// `ArgumentPackageInterface` (§11.6). `None` for any other element.
fn interface_of(element: SacmElement<'_>) -> Option<SacmElement<'_>> {
    element
        .parent()
        .filter(|parent| parent.kind() == SacmKind::ArgumentPackageInterface)
}

/// Whether `element` is a citation held in an interface.
pub fn is_interface_citation(element: SacmElement<'_>) -> bool {
    element.is_citation() && interface_of(element).is_some()
}

/// Whether `interface` implements an argument package that holds `element`,
/// at any depth: its own module, or one it contains (§1:4.6.5), as R20
/// asks of every interface an away element reads through.
fn implements_holder(interface: SacmElement<'_>, element: SacmElement<'_>) -> bool {
    let Some(implemented) = interface.implements() else {
        return false;
    };
    let mut holder = element.parent();
    while let Some(container) = holder {
        if container.id() == implemented && container.kind() == SacmKind::ArgumentPackage {
            return true;
        }
        holder = container.parent();
    }
    false
}

/// What the interface citation `citation` publishes: what it cites, read
/// through further interface citations, each once, to the first element
/// that is no citation in an interface; that element may itself be an away
/// element, which §1:4.6.3 (item 6) lists in an interface as a dependency.
/// `None` when the chain names nothing, goes into another file, returns,
/// or goes through an interface, its own included, that implements no
/// argument package holding the element.
pub fn published_by<'d>(
    document: &'d Document,
    citation: SacmElement<'d>,
) -> Option<SacmElement<'d>> {
    let mut visited: HashSet<&str> = HashSet::from([citation.id().as_str()]);
    let mut interfaces: Vec<SacmElement<'d>> = vec![interface_of(citation)?];
    let mut citing = citation;
    loop {
        if !citing.hrefs(ReferenceEnd::CitedElement).is_empty() {
            return None;
        }
        let cited = document.get(citing.cited_element()?.as_str())?;
        if !visited.insert(cited.id().as_str()) {
            return None;
        }
        match interface_of(cited).filter(|_| cited.is_citation()) {
            Some(interface) => {
                interfaces.push(interface);
                citing = cited;
            }
            None => {
                return interfaces
                    .iter()
                    .all(|interface| implements_holder(*interface, cited))
                    .then_some(cited);
            }
        }
    }
}

/// The SACM ids of every element an interface of the document publishes:
/// the public elements (R26).
pub fn published(document: &Document) -> HashSet<String> {
    document
        .elements()
        .filter(|element| is_interface_citation(*element))
        .filter_map(|citation| published_by(document, citation))
        .map(|element| element.id().as_str().to_owned())
        .collect()
}

/// Where each public element (R26) is published: its SACM id, with those
/// of the argument packages whose interfaces publish it, its own module's
/// and those of the modules around it that promote it (W107).
pub fn published_in(document: &Document) -> BTreeMap<String, BTreeSet<String>> {
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for citation in document
        .elements()
        .filter(|element| is_interface_citation(*element))
    {
        if let Some(element) = published_by(document, citation)
            && let Some(module) = interface_of(citation).and_then(|holder| holder.implements())
        {
            found
                .entry(element.id().as_str().to_owned())
                .or_default()
                .insert(module.as_str().to_owned());
        }
    }
    found
}

/// The SACM ids of the elements the interface `interface` publishes, in
/// the order its citations come: its public elements (R26), each once.
/// Empty when `interface` is no `ArgumentPackageInterface`.
pub fn publishes(document: &Document, interface: &str) -> Vec<String> {
    let Some(interface) = document
        .get(interface)
        .filter(|element| element.kind() == SacmKind::ArgumentPackageInterface)
    else {
        return Vec::new();
    };
    let mut found: Vec<String> = Vec::new();
    for citation in interface.children().filter(|child| child.is_citation()) {
        if let Some(element) = published_by(document, citation) {
            let id = element.id().as_str().to_owned();
            if !found.contains(&id) {
                found.push(id);
            }
        }
    }
    found
}

/// Whether an interface implements an argument package that holds the
/// element `id`, at any depth: its module has an interface, so what may be
/// cited of it is what an interface publishes (MX6 c, GSN v3 §2:9.6.7).
pub fn has_interface(document: &Document, id: &str) -> bool {
    Interfaced::of(document).holds(document, id)
}

/// The argument packages some interface implements, found once for many
/// questions of [`has_interface`].
pub struct Interfaced {
    packages: HashSet<String>,
}

impl Interfaced {
    pub fn of(document: &Document) -> Self {
        Interfaced {
            packages: document
                .elements()
                .filter(|element| element.kind() == SacmKind::ArgumentPackageInterface)
                .filter_map(|interface| interface.implements())
                .map(|package| package.as_str().to_owned())
                .collect(),
        }
    }

    /// [`has_interface`] of the element `id`: an argument package that
    /// holds it, at any depth, is implemented by an interface.
    pub fn holds(&self, document: &Document, id: &str) -> bool {
        self.module(document, id).is_some()
    }

    /// The nearest argument package that holds the element `id`, at any
    /// depth, and that an interface implements: the module whose
    /// interfaces say what of it may be cited.
    pub fn module(&self, document: &Document, id: &str) -> Option<String> {
        if self.packages.is_empty() {
            return None;
        }
        let mut holder = document.get(id).and_then(|element| element.parent());
        while let Some(container) = holder {
            if container.kind() == SacmKind::ArgumentPackage
                && self.packages.contains(container.id().as_str())
            {
                return Some(container.id().as_str().to_owned());
            }
            holder = container.parent();
        }
        None
    }

    /// Whether the argument package `package`, or one that holds it, is
    /// implemented by an interface: what of it may be cited is what an
    /// interface publishes.
    pub fn covers(&self, document: &Document, package: &str) -> bool {
        self.packages.contains(package) || self.holds(document, package)
    }
}

/// The interfaces that removing the interface citations `citations` would
/// leave holding nothing, and that the editor made (W67): unnamed, with
/// the id it gives one (`<package>_interface`, or `<package>_interface_<n>`),
/// nothing else held (a description included), no element of another file
/// and no content libSACM keeps without reading, and nothing naming them:
/// no reference, and no XMI metadata, which libSACM would refuse the
/// delete for (#778). Clearing the last public mark
/// removes such an interface with it, so the module shares everything
/// again (MX16, decided by the user on 6 December 2026). A named
/// interface, or one with another id, is the file's: it stays.
pub fn emptied_interfaces(document: &Document, citations: &[ElementId]) -> Vec<ElementId> {
    let mut emptied: Vec<ElementId> = Vec::new();
    for citation in citations {
        let Some(interface) = document.get(citation.as_str()).and_then(interface_of) else {
            continue;
        };
        if emptied.contains(interface.id()) {
            continue;
        }
        let unnamed = interface
            .name()
            .and_then(sacm::model::LangString::content)
            .is_none_or(|name| name.trim().is_empty());
        let editors_id = interface.implements().is_some_and(|package| {
            let base = format!("{}_interface", package.as_str());
            let id = interface.id().as_str();
            id == base
                || id
                    .strip_prefix(base.as_str())
                    .and_then(|rest| rest.strip_prefix('_'))
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
        let nothing_else = interface
            .children()
            .all(|child| citations.contains(child.id()))
            && interface.proxies().is_empty()
            && !interface.has_preserved_content();
        if unnamed
            && editors_id
            && nothing_else
            && document.referrers(interface.id().as_str()).is_empty()
            && !named_by_metadata(document, interface.id())
        {
            emptied.push(interface.id().clone());
        }
    }
    emptied
}

/// Whether XMI metadata names the interface `id` or what it holds, so
/// that libSACM refuses to delete it (LIB-EDIT-026): the delete asked with
/// every reference to them scrubbed, so that only such a name refuses it.
fn named_by_metadata(document: &Document, id: &ElementId) -> bool {
    crate::commands::named::named(document, id) != crate::commands::named::Named::Not
}

/// The interfaces that implement the argument package `package`, in
/// document order: "the package's interface" that W67 writes into.
pub fn package_interfaces(document: &Document, package: &str) -> Vec<ElementId> {
    // Asked of what names the package, not of every element.
    document
        .referrers(package)
        .into_iter()
        .filter(|referrer| {
            referrer.end() == ReferenceEnd::Implements
                && referrer.position() == 0
                && referrer.holder().kind() == SacmKind::ArgumentPackageInterface
        })
        .map(|referrer| referrer.holder().id().clone())
        .collect()
}

/// The citations held in interfaces that cite the element `id`, directly or
/// through further interface citations, that publish it: a citation in an
/// interface its module does not give (R26) is not one. What clearing its public mark
/// removes (W67), and what its removal takes with it (W18). Listed so that
/// each comes before any it cites: deleted in this order, none is left
/// citing one already gone.
pub fn interface_citations(document: &Document, id: &str) -> Vec<ElementId> {
    let mut found: Vec<ElementId> = Vec::new();
    let mut seen: HashSet<String> = HashSet::from([id.to_owned()]);
    let mut next = 0;
    let mut frontier: Vec<String> = vec![id.to_owned()];
    while next < frontier.len() {
        let cited = frontier[next].clone();
        next += 1;
        for referrer in document.referrers(cited.as_str()) {
            let holder = referrer.holder();
            if referrer.end() == ReferenceEnd::CitedElement
                && is_interface_citation(holder)
                && published_by(document, holder).is_some_and(|element| element.id().as_str() == id)
                && seen.insert(holder.id().as_str().to_owned())
            {
                found.push(holder.id().clone());
                frontier.push(holder.id().as_str().to_owned());
            }
        }
    }
    found.reverse();
    found
}
