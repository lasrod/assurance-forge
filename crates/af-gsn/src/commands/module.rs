//! A module added, renamed and removed (W57 to W59; modular plan MX15 a): an
//! `ArgumentPackage` beside another, named as the user typed it; its name
//! changed; and one that holds nothing, and that nothing refers to or into,
//! deleted. Each is one `sacm::edit::batch`. A module's name is what GSN
//! draws as its identifier (MX5), so it must not be empty or another
//! module's or contract module's name or id, and a new module's id is none
//! of their names: then MX5 and R28 draw each as it is. A contract module
//! (an `ArgumentPackageBinding` the view draws, R30) is renamed and removed
//! alike (W73; the contracts plan's K2, CA8).

use std::collections::HashSet;

use sacm::edit::{
    self, BatchError, BatchMutation, CreateArgumentPackage, DeleteElement, EditError,
    PackageDeletePolicy,
};
use sacm::model::{
    AbstractClass, Document, ElementId, ElementKind as SacmKind, LangString, SacmElement,
};

use super::{AddError, Added, Refusal, TextSet, name_operation};
use crate::view::is_module;

/// W57: adds an empty argument package named `name`, without the space
/// around it, beside the argument package `beside`: as the last child of
/// what holds it, or at the top of the file when nothing does. With none,
/// beside the first argument package in document order; with no argument
/// package, in the first `AssuranceCasePackage` at the top of the file;
/// with none, at the top. The name is written without a language, as W34
/// and W51 name a package they make. Its id is libSACM's generated one,
/// unless another module has that as its name: then the next
/// `argument_package_<n>` that is free and no module's name, so that MX5
/// keeps drawing that module by its name. The package made is the element
/// answered.
///
/// # Errors
///
/// [`Refusal::NotAModule`] when `beside` is no argument package;
/// [`Refusal::HoldsArgument`] when what would hold it holds an argument
/// (MX21 a); [`Refusal::ModuleNameEmpty`] and [`Refusal::ModuleNameTaken`] for the
/// name; [`AddError::Edit`] when libSACM refuses it: a name with a
/// character a file cannot hold. The document is then unchanged.
pub fn add_module(
    document: &mut Document,
    beside: Option<&str>,
    name: &str,
) -> Result<Added, AddError> {
    let parent = place(document, beside).map_err(AddError::Refused)?;
    made_in(document, parent, name)
}

/// W57 as MX21 (a) extends it: adds an empty argument package named `name`
/// inside the argument package `inside`, as its last child, which makes
/// `inside` a module of modules (GSN v3 §1:4.1.3). Named and given its id
/// as [`add_module`] names one. The package made is the element answered.
///
/// # Errors
///
/// [`Refusal::NotAModule`] when `inside` is no argument package (a contract
/// module holds no module); [`Refusal::HoldsArgument`] when it holds an
/// argument, which SACM 2.3 cannot hold beside modules (§11.4);
/// [`Refusal::ModuleNameEmpty`] and [`Refusal::ModuleNameTaken`] for the
/// name; [`AddError::Edit`] when libSACM refuses it. The document is then
/// unchanged.
pub fn add_module_inside(
    document: &mut Document,
    inside: &str,
    name: &str,
) -> Result<Added, AddError> {
    let holder = document
        .get(inside)
        .filter(|element| element.kind() == SacmKind::ArgumentPackage)
        .ok_or(AddError::Refused(Refusal::NotAModule))?
        .id()
        .clone();
    made_in(document, Some(holder), name)
}

/// W57: an empty argument package named `name` made in `parent`, or at the
/// top of the file; refused into a package that holds an argument (MX21 a).
fn made_in(
    document: &mut Document,
    parent: Option<ElementId>,
    name: &str,
) -> Result<Added, AddError> {
    super::takes_modules(document, parent.as_ref()).map_err(AddError::Refused)?;
    let name = checked_name(document, None, name).map_err(AddError::Refused)?;
    let operation = match parent {
        Some(parent) => CreateArgumentPackage::new(parent, LangString::new(name)),
        None => CreateArgumentPackage::root(LangString::new(name)),
    };
    let operation = unnamed_id(
        document,
        operation,
        |operation, id| operation.with_id(id),
        "argument_package_",
    );
    let mut made = String::new();
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let created = tx.apply(operation)?;
        made = created.created_ids()[0].as_str().to_owned();
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Added {
        element: made,
        mutation,
    })
}

/// W58, W73: renames the argument package or contract module `package` to
/// `name`, without the
/// space around it, as W16 sets a node's name: `SetName`, the value
/// replaced and its language kept. [`TextSet::Unchanged`] when it is named
/// that already.
///
/// # Errors
///
/// [`Refusal::NotAModule`] when `package` is no argument package or
/// contract module; [`Refusal::ModuleNameEmpty`] and
/// [`Refusal::ModuleNameTaken`] for the name; [`Refusal::TextIsExpression`] for a name that is an
/// `ExpressionLangString`; [`AddError::Edit`] when libSACM refuses it. The
/// document is then unchanged.
pub fn rename_module(
    document: &mut Document,
    package: &str,
    name: &str,
) -> Result<TextSet, AddError> {
    let element = module(document, package).map_err(AddError::Refused)?;
    let name = checked_name(document, Some(package), name).map_err(AddError::Refused)?;
    let Some(operation) = name_operation(element, name, None)? else {
        return Ok(TextSet::Unchanged);
    };
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// W59, W73: whether the argument package or contract module `package` can
/// be removed: it holds
/// nothing but its own description, notes, constraints and tagged values,
/// and no link to an element of another file or content libSACM preserves
/// without reading it; nothing outside it refers to it or to what it holds;
/// and it is not the last element at the top of the file, which a file
/// cannot be written without. The removal is
/// also planned, without changing the document, so that a reference
/// libSACM refuses it for is said here as the command would say it.
///
/// # Errors
///
/// [`Refusal::NotAModule`], [`Refusal::ModuleNotEmpty`],
/// [`Refusal::ModuleReferredTo`], [`Refusal::ModuleIsTheFile`], or
/// [`Refusal::NamedByMetadata`] when XMI metadata names it or what it holds
/// (#799).
pub fn module_removal(document: &Document, package: &str) -> Result<(), Refusal> {
    let element = module(document, package)?;
    let held: Vec<SacmElement<'_>> = std::iter::once(element)
        .chain(element.descendants().map(|(held, _)| held))
        .collect();
    // An element of another file it holds is a proxy, not a child; content
    // libSACM keeps without reading it would be lost unseen.
    if element
        .children()
        .any(|child| !child.kind().is_a(AbstractClass::UtilityElement))
        || held
            .iter()
            .any(|each| !each.proxies().is_empty() || each.has_preserved_content())
    {
        return Err(Refusal::ModuleNotEmpty);
    }
    if element.parent().is_none() && document.roots().count() == 1 {
        return Err(Refusal::ModuleIsTheFile);
    }
    let inside: HashSet<&str> = held.iter().map(|each| each.id().as_str()).collect();
    let referred = inside.iter().any(|id| {
        document
            .referrers(*id)
            .iter()
            .any(|referrer| !inside.contains(referrer.holder().id().as_str()))
    });
    if referred {
        return Err(Refusal::ModuleReferredTo);
    }
    match edit::check(document, &removal(package).into()) {
        Err(EditError::PartReference { .. }) => Err(Refusal::ModuleReferredTo),
        Err(EditError::MetadataReference { .. }) => Err(Refusal::NamedByMetadata),
        // Any other refusal is a fault in these rules: the command says it.
        _ => Ok(()),
    }
}

/// The `DeleteElement` that removes the argument package `package` with what
/// it holds.
fn removal(package: &str) -> DeleteElement {
    DeleteElement::new(package).with_package_policy(PackageDeletePolicy::DeleteRecursively)
}

/// W59, W73: removes the argument package or contract module `package`,
/// which [`module_removal`]
/// allows: `DeleteElement`, with its own description, notes, constraints
/// and tagged values.
///
/// # Errors
///
/// What [`module_removal`] refuses; [`AddError::Edit`] when libSACM refuses
/// it, which is a fault in these rules. The document is then unchanged.
pub fn remove_module(document: &mut Document, package: &str) -> Result<BatchMutation, AddError> {
    module_removal(document, package).map_err(AddError::Refused)?;
    let operation = removal(package);
    edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)
}

/// `operation`, with an id no module or contract module has as its name
/// (W57, W71): libSACM's generated one when none has it, else the next
/// `<prefix><n>` that is free (no element, part or preserved content holds
/// it, and no reference or XMI metadata names it: #778), that libSACM
/// accepts and that none has as its name; libSACM's generated one again
/// when there is none. `with_id` gives the operation an id.
pub(super) fn unnamed_id<O>(
    document: &Document,
    operation: O,
    with_id: impl Fn(O, String) -> O,
    prefix: &str,
) -> O
where
    O: Clone + Into<edit::Operation>,
{
    let Ok(preview) = edit::preview(document, &operation.clone().into()) else {
        // The batch says why.
        return operation;
    };
    let Some(generated) = preview
        .mutation()
        .created_id()
        .map(|id| id.as_str().to_owned())
    else {
        return operation;
    };
    if !module_named(document, &generated) {
        return operation;
    }
    let first = generated
        .strip_prefix(prefix)
        .and_then(|n| n.parse::<u64>().ok())
        .unwrap_or(0);
    let candidates = (1u64..)
        .map_while(|step| first.checked_add(step))
        .map(|n| format!("{prefix}{n}"));
    // A free candidate is refused only for a module's name, or by libSACM
    // for what refuses every id, so the search ends past the names.
    let refused = |candidate: &str| {
        module_named(document, candidate)
            || edit::check(
                document,
                &with_id(operation.clone(), candidate.to_owned()).into(),
            )
            .is_err()
    };
    match super::free_id::first_free(document, candidates, refused, module_names(document)) {
        Some(candidate) => with_id(operation, candidate),
        None => operation,
    }
}

/// What a module's or a contract module's name must not be another's of:
/// an argument package, an interface (MX5) or a binding (R28), whose
/// identifier would otherwise fall back to its id.
fn is_named_module(kind: SacmKind) -> bool {
    is_module(kind) || kind == SacmKind::ArgumentPackageBinding
}

/// Whether a module, an interface or a contract module ([`is_named_module`])
/// has `id` as its name, without the space around it: an id a new one must
/// not have, or that one would be drawn by its id (MX5, R28).
pub(super) fn module_named(document: &Document, id: &str) -> bool {
    document.elements().any(|element| {
        is_named_module(element.kind())
            && element.name().and_then(LangString::content).map(str::trim) == Some(id)
    })
}

/// How many modules, interfaces and contract modules ([`is_named_module`])
/// there are: at most that many names [`module_named`] finds.
pub(super) fn module_names(document: &Document) -> usize {
    document
        .elements()
        .filter(|element| is_named_module(element.kind()))
        .count()
}

/// The argument package `id`, or the contract module `id` (W73: an
/// `ArgumentPackageBinding` the view draws, R30).
fn module<'a>(document: &'a Document, id: &str) -> Result<SacmElement<'a>, Refusal> {
    document
        .get(id)
        .filter(|element| {
            element.kind() == SacmKind::ArgumentPackage || crate::view::is_contract_module(*element)
        })
        .ok_or(Refusal::NotAModule)
}

/// What a new module goes into (W57): `None` for the top of the file.
fn place(document: &Document, beside: Option<&str>) -> Result<Option<ElementId>, Refusal> {
    if let Some(beside) = beside {
        let package = module(document, beside)?;
        if package.kind() != SacmKind::ArgumentPackage {
            return Err(Refusal::NotAModule);
        }
        return Ok(package.parent().map(|parent| parent.id().clone()));
    }
    if let Some(first) = document
        .elements()
        .find(|element| element.kind() == SacmKind::ArgumentPackage)
    {
        return Ok(first.parent().map(|parent| parent.id().clone()));
    }
    Ok(document
        .roots()
        .find(|root| root.kind() == SacmKind::AssuranceCasePackage)
        .map(|root| root.id().clone()))
}

/// `name` without the space around it, which no other module (an argument
/// package or an interface, as MX5 counts them) or contract module (R28)
/// of the case than `except` has as its name, also without the space
/// around it, or as its id. A pattern package's are its own (R35, #889).
pub(super) fn checked_name<'a>(
    document: &Document,
    except: Option<&str>,
    name: &'a str,
) -> Result<&'a str, Refusal> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Refusal::ModuleNameEmpty);
    }
    let taken = document.elements().any(|element| {
        is_named_module(element.kind())
            && Some(element.id().as_str()) != except
            && (element.id().as_str() == name
                || element.name().and_then(LangString::content).map(str::trim) == Some(name))
            && af_terms::scope::pattern_package_of(document, element).is_none()
    });
    if taken {
        return Err(Refusal::ModuleNameTaken);
    }
    Ok(name)
}
