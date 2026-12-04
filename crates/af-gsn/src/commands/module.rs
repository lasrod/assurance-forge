//! A module added, renamed and removed (W57 to W59; modular plan MX15 a): an
//! `ArgumentPackage` beside another, named as the user typed it; its name
//! changed; and one that holds nothing, and that nothing refers to or into,
//! deleted. Each is one `sacm::edit::batch`. A module's name is what GSN
//! draws as its identifier (MX5), so it must not be empty or another
//! module's name or id, and a new module's id is none of their names: then
//! MX5 draws each as it is.

use std::collections::HashSet;

use sacm::edit::{
    self, BatchError, BatchMutation, CreateArgumentPackage, DeleteElement, EditError,
    PackageDeletePolicy,
};
use sacm::model::{AbstractClass, Document, ElementKind as SacmKind, LangString, SacmElement};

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
/// [`Refusal::ModuleNameEmpty`] and [`Refusal::ModuleNameTaken`] for the
/// name; [`AddError::Edit`] when libSACM refuses it: a name with a
/// character a file cannot hold. The document is then unchanged.
pub fn add_module(
    document: &mut Document,
    beside: Option<&str>,
    name: &str,
) -> Result<Added, AddError> {
    let parent = place(document, beside).map_err(AddError::Refused)?;
    let name = checked_name(document, None, name).map_err(AddError::Refused)?;
    let operation = match parent {
        Some(parent) => CreateArgumentPackage::new(parent, LangString::new(name)),
        None => CreateArgumentPackage::root(LangString::new(name)),
    };
    let operation = unnamed_id(document, operation);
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

/// W58: renames the argument package `package` to `name`, without the
/// space around it, as W16 sets a node's name: `SetName`, the value
/// replaced and its language kept. [`TextSet::Unchanged`] when it is named
/// that already.
///
/// # Errors
///
/// [`Refusal::NotAModule`] when `package` is no argument package;
/// [`Refusal::ModuleNameEmpty`] and [`Refusal::ModuleNameTaken`] for the
/// name; [`Refusal::TextIsExpression`] for a name that is an
/// `ExpressionLangString`; [`AddError::Edit`] when libSACM refuses it. The
/// document is then unchanged.
pub fn rename_module(
    document: &mut Document,
    package: &str,
    name: &str,
) -> Result<TextSet, AddError> {
    let element = module(document, package).map_err(AddError::Refused)?;
    let name = checked_name(document, Some(package), name).map_err(AddError::Refused)?;
    let Some(operation) = name_operation(element, name)? else {
        return Ok(TextSet::Unchanged);
    };
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// W59: whether the argument package `package` can be removed: it holds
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
/// [`Refusal::ModuleReferredTo`] or [`Refusal::ModuleIsTheFile`].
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
        Err(EditError::PartReference { .. } | EditError::MetadataReference { .. }) => {
            Err(Refusal::ModuleReferredTo)
        }
        // Any other refusal is a fault in these rules: the command says it.
        _ => Ok(()),
    }
}

/// The `DeleteElement` that removes the argument package `package` with what
/// it holds.
fn removal(package: &str) -> DeleteElement {
    DeleteElement::new(package).with_package_policy(PackageDeletePolicy::DeleteRecursively)
}

/// W59: removes the argument package `package`, which [`module_removal`]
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

/// `operation`, with an id no module has as its name (W57): libSACM's
/// generated one when none has it, else the next `argument_package_<n>`
/// that libSACM accepts and no module has as its name.
fn unnamed_id(document: &Document, operation: CreateArgumentPackage) -> CreateArgumentPackage {
    const PREFIX: &str = "argument_package_";
    let named = |id: &str| {
        document.elements().any(|element| {
            is_module(element.kind())
                && element.name().and_then(LangString::content).map(str::trim) == Some(id)
        })
    };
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
    if !named(&generated) {
        return operation;
    }
    let first = generated
        .strip_prefix(PREFIX)
        .and_then(|n| n.parse::<u64>().ok())
        .unwrap_or(0);
    // Each candidate passed over is an element's id or a module's name, or
    // named by a reference, so one of these is free.
    let tries = document.elements().count() * 4 + 2;
    (1..=tries as u64)
        .map(|step| format!("{PREFIX}{}", first.saturating_add(step)))
        .find(|candidate| {
            !named(candidate)
                && edit::check(
                    document,
                    &operation.clone().with_id(candidate.as_str()).into(),
                )
                .is_ok()
        })
        .map_or(operation.clone(), |candidate| operation.with_id(candidate))
}

/// The argument package `id`.
fn module<'a>(document: &'a Document, id: &str) -> Result<SacmElement<'a>, Refusal> {
    document
        .get(id)
        .filter(|element| element.kind() == SacmKind::ArgumentPackage)
        .ok_or(Refusal::NotAModule)
}

/// What a new module goes into (W57): `None` for the top of the file.
fn place(
    document: &Document,
    beside: Option<&str>,
) -> Result<Option<sacm::model::ElementId>, Refusal> {
    if let Some(beside) = beside {
        let package = module(document, beside)?;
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
/// package or an interface, as MX5 counts them) than `except` has as its
/// name, also without the space around it, or as its id.
fn checked_name<'a>(
    document: &Document,
    except: Option<&str>,
    name: &'a str,
) -> Result<&'a str, Refusal> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Refusal::ModuleNameEmpty);
    }
    let taken = document.elements().any(|element| {
        is_module(element.kind())
            && Some(element.id().as_str()) != except
            && (element.id().as_str() == name
                || element.name().and_then(LangString::content).map(str::trim) == Some(name))
    });
    if taken {
        return Err(Refusal::ModuleNameTaken);
    }
    Ok(name)
}
