//! A contract module made (W71 in `docs/standards/sacm-gsn-mapping.md`; K2
//! of the contracts plan, `docs/roadmap/modular-contracts.md`, CA2, CA3 and
//! CA8): an `ArgumentPackageBinding` named as the user typed it, whose
//! participants are the interfaces of the modules it relates, two or more
//! (SACM 2.3 §11.5, `participantPackage[2..*]` and its OCL; GSN v3
//! §1:4.7.1, §1:4.7.3). It is held beside those modules (CA3): in the
//! nearest package that holds them all, or at the top of the file when none
//! does. It holds nothing when made; its away elements are added in its
//! diagram (W72, `away`), and it is renamed and removed as a module is
//! (W73, `module`).

use sacm::edit::{self, BatchError, CreateArgumentPackageBinding};
use sacm::model::{Document, ElementId, ElementKind as SacmKind, LangString, SacmElement};

use super::module::{checked_name, unnamed_id};
use super::{AddError, Added, Refusal};
use crate::interfaces::package_interfaces;
use crate::view::module_identifier;

/// A module the dialog offers as a participant of a new contract module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Participant {
    /// The SACM id of the argument package.
    pub package: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    /// The SACM id of the one interface that implements it, which the
    /// contract module would name as its participant; `None` when it has
    /// none or several.
    pub interface: Option<String>,
    /// Why it cannot take part: [`Refusal::ParticipantWithoutInterface`]
    /// when no interface implements it, [`Refusal::SeveralInterfaces`] when
    /// several do and which one is meant cannot be told; `None` when it can.
    pub refusal: Option<Refusal>,
}

/// Every argument package of `document`, in document order, with the
/// interface it would take part through, or why it cannot (CA8). One in a
/// pattern's copy is left out: the copy and what it holds are no module of
/// the case (R35).
pub fn contract_participants(document: &Document) -> Vec<Participant> {
    document
        .elements()
        .filter(|element| is_case_module(document, *element))
        .map(|package| {
            let id = package.id().as_str();
            let interface = interface_of(document, id);
            Participant {
                package: id.to_owned(),
                identifier: module_identifier(document, id).unwrap_or_else(|| id.to_owned()),
                interface: interface
                    .as_ref()
                    .ok()
                    .map(|found| found.as_str().to_owned()),
                refusal: interface.err(),
            }
        })
        .collect()
}

/// An argument package of the case's own: not one in a pattern's copy
/// (R35), which no contract module relates, no module reference names and
/// no away element cites (#882, #888).
pub(crate) fn is_case_module(document: &Document, element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::ArgumentPackage
        && af_terms::scope::pattern_package_of(document, element).is_none()
}

/// W71: makes a contract module named `name`, without the space around it,
/// whose participants are the interfaces of the argument packages
/// `modules`, in the order given, a module named twice taking part once
/// (CA2, CA8). It is held in the nearest argument package or assurance case
/// package that holds every one of them, or at the top of the file when
/// none does (CA3). Its name is written without a language, as W57 names a
/// module. Its id is libSACM's generated one unless a module or contract
/// module has that as its name. The binding made is the element answered.
///
/// # Errors
///
/// [`Refusal::ModuleNameEmpty`] and [`Refusal::ModuleNameTaken`] for the
/// name, as W57; [`Refusal::NotAModule`] for a participant that is no
/// argument package, or is one in a pattern's copy (R35);
/// [`Refusal::ParticipantWithoutInterface`] for one that no interface
/// implements, and [`Refusal::SeveralInterfaces`] for one that several do;
/// [`Refusal::TooFewParticipants`] for fewer than two modules;
/// [`AddError::Edit`] when libSACM refuses it: a name with a character a
/// file cannot hold. The document is then unchanged.
pub fn add_contract_module(
    document: &mut Document,
    name: &str,
    modules: &[&str],
) -> Result<Added, AddError> {
    let name = checked_name(document, None, name).map_err(AddError::Refused)?;
    let mut packages: Vec<&str> = Vec::new();
    let mut interfaces: Vec<ElementId> = Vec::new();
    for module in modules {
        document
            .get(module)
            .filter(|element| is_case_module(document, *element))
            .ok_or(AddError::Refused(Refusal::NotAModule))?;
        let interface = interface_of(document, module).map_err(AddError::Refused)?;
        if !packages.contains(module) {
            packages.push(module);
            interfaces.push(interface);
        }
    }
    if packages.len() < 2 {
        return Err(AddError::Refused(Refusal::TooFewParticipants));
    }
    let operation = match holder(document, &packages) {
        Some(parent) => {
            CreateArgumentPackageBinding::new(parent, LangString::new(name), interfaces)
        }
        None => CreateArgumentPackageBinding::root(LangString::new(name), interfaces),
    };
    let operation = unnamed_id(
        document,
        operation,
        |operation, id| operation.with_id(id),
        "argument_package_binding_",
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

/// The one interface that implements the argument package `package` (CA2):
/// refused when there is none, and when there are several, since which one
/// takes part cannot be told (as W67 refuses, MX16).
fn interface_of(document: &Document, package: &str) -> Result<ElementId, Refusal> {
    let mut found = package_interfaces(document, package).into_iter();
    let first = found.next().ok_or(Refusal::ParticipantWithoutInterface)?;
    if found.next().is_some() {
        return Err(Refusal::SeveralInterfaces);
    }
    Ok(first)
}

/// CA3: the nearest argument package or assurance case package that holds
/// every one of `packages`, at any depth; `None` when none does, for the top
/// of the file.
fn holder(document: &Document, packages: &[&str]) -> Option<ElementId> {
    let holders = |id: &str| -> Vec<SacmElement<'_>> {
        let mut found = Vec::new();
        let mut holder = document.get(id).and_then(|element| element.parent());
        while let Some(container) = holder {
            found.push(container);
            holder = container.parent();
        }
        found
    };
    let (first, rest) = packages.split_first()?;
    let others: Vec<Vec<SacmElement<'_>>> = rest.iter().map(|id| holders(id)).collect();
    holders(first)
        .into_iter()
        .filter(|candidate| {
            matches!(
                candidate.kind(),
                SacmKind::ArgumentPackage | SacmKind::AssuranceCasePackage
            )
        })
        .find(|candidate| {
            others
                .iter()
                .all(|chain| chain.iter().any(|held| held.id() == candidate.id()))
        })
        .map(|candidate| candidate.id().clone())
}
