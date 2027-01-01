//! The case's modules, contracts and away elements.

use crate::{Shared, lock};

#[tauri::command]
pub(crate) fn away_choices(
    parent: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AwayChoices>, String> {
    Ok(lock(&state)?.core.away_choices(&parent))
}

#[tauri::command]
pub(crate) fn add_away(
    parent: String,
    kind: af_api::contract::ElementKind,
    cites: String,
    as_context: bool,
    module: Option<String>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_away(
        &parent,
        kind,
        &cites,
        as_context,
        module.as_deref(),
        revision,
    ))
}

#[tauri::command]
pub(crate) fn add_module_reference(
    parent: String,
    module: String,
    as_context: bool,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .add_module_reference(&parent, &module, as_context, revision))
}

#[tauri::command]
pub(crate) fn add_module(
    beside: Option<String>,
    name: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_module(beside.as_deref(), &name))
}

#[tauri::command]
pub(crate) fn add_module_inside(
    inside: String,
    name: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_module_inside(&inside, &name))
}

#[tauri::command]
pub(crate) fn contract_participants(
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ContractParticipants>, String> {
    Ok(lock(&state)?.core.contract_participants())
}

#[tauri::command]
pub(crate) fn contract_table(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ContractTable>, String> {
    Ok(lock(&state)?.core.contract_table(&id))
}

#[tauri::command]
pub(crate) fn add_contract_module(
    name: String,
    participants: Vec<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_contract_module(&name, &participants))
}

#[tauri::command]
pub(crate) fn rename_module(
    id: String,
    name: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.rename_module(&id, &name))
}

/// Sets the case's own name (W93), in `language` when given (LG6); without
/// it, its language kept.
#[tauri::command]
pub(crate) fn set_case_name(
    id: String,
    name: String,
    language: Option<String>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_case_name(&id, &name, language.as_deref(), revision))
}

/// Sets the description of a module, contract module or the case in
/// `language`, one of `edit_languages` (W102, #1358).
#[tauri::command]
pub(crate) fn set_package_description(
    id: String,
    text: String,
    language: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_package_description(&id, &text, &language))
}

#[tauri::command]
pub(crate) fn remove_module(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_module(&id, revision))
}
