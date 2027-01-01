//! The argument's nodes and lines: what may be done, and doing it.

use crate::{Shared, lock};

#[tauri::command]
pub(crate) fn add_choices(
    parent: Option<String>,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AddChoices>, String> {
    Ok(lock(&state)?.core.add_choices(parent.as_deref()))
}

#[tauri::command]
pub(crate) fn add(
    parent: Option<String>,
    kind: af_api::contract::ElementKind,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add(parent.as_deref(), kind, revision))
}

#[tauri::command]
pub(crate) fn multiplicity_choices(
    relationship: String,
    from: String,
    to: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::MultiplicityChoices>, String> {
    Ok(lock(&state)?
        .core
        .multiplicity_choices(&relationship, &from, &to))
}

#[tauri::command]
pub(crate) fn set_multiplicity(
    relationship: String,
    from: String,
    to: String,
    kind: Option<af_api::contract::MultiplicityKind>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_multiplicity(&relationship, &from, &to, kind, revision))
}

#[tauri::command]
pub(crate) fn acp_choices(
    relationship: String,
    from: String,
    to: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AcpChoices>, String> {
    Ok(lock(&state)?.core.acp_choices(&relationship, &from, &to))
}

#[tauri::command]
pub(crate) fn acp_node_refusal(id: String, state: Shared<'_>) -> Result<Option<String>, String> {
    Ok(lock(&state)?.core.acp_node_refusal(&id))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) fn add_acp(
    relationship: String,
    from: String,
    to: String,
    kind: af_api::contract::AcpKind,
    package_name: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .add_acp(&relationship, &from, &to, kind, &package_name, revision))
}

#[tauri::command]
pub(crate) fn link_acp(
    relationship: String,
    from: String,
    to: String,
    claim: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .link_acp(&relationship, &from, &to, &claim, revision))
}

#[tauri::command]
pub(crate) fn acp_removal(
    relationship: String,
    claim: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AcpRemoval>, String> {
    Ok(lock(&state)?.core.acp_removal(&relationship, &claim))
}

#[tauri::command]
pub(crate) fn remove_acp(
    relationship: String,
    claim: String,
    with_argument: bool,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .remove_acp(&relationship, &claim, with_argument, revision))
}

#[tauri::command]
pub(crate) fn move_to_line(
    id: String,
    relationship: String,
    from: String,
    to: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .move_to_line(&id, &relationship, &from, &to, revision))
}

#[tauri::command]
pub(crate) fn defeat_choice(
    at: String,
    from: Option<String>,
    to: Option<String>,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::DefeatChoice>, String> {
    let line = from.as_deref().zip(to.as_deref());
    Ok(lock(&state)?.core.defeat_choice(&at, line))
}

#[tauri::command]
pub(crate) fn set_defeated(
    at: String,
    from: Option<String>,
    to: Option<String>,
    defeated: bool,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    let line = from.as_deref().zip(to.as_deref());
    Ok(lock(&state)?
        .core
        .set_defeated(&at, line, defeated, revision))
}

#[tauri::command]
pub(crate) fn clear_declaration(
    relationship: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .clear_declaration(&relationship, revision))
}

#[tauri::command]
pub(crate) fn challenge_choices(
    at: String,
    from: Option<String>,
    to: Option<String>,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AddChoices>, String> {
    let line = from.as_deref().zip(to.as_deref());
    Ok(lock(&state)?.core.challenge_choices(&at, line))
}

#[tauri::command]
pub(crate) fn challenge(
    at: String,
    from: Option<String>,
    to: Option<String>,
    kind: af_api::contract::ElementKind,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    let line = from.as_deref().zip(to.as_deref());
    Ok(lock(&state)?.core.challenge(&at, line, kind, revision))
}

#[tauri::command]
pub(crate) fn move_targets(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::MoveTargets>, String> {
    Ok(lock(&state)?.core.move_targets(&id))
}

#[tauri::command]
pub(crate) fn move_node(
    id: String,
    to: Option<String>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.move_node(&id, to.as_deref(), revision))
}

/// Which modules the node `id` may be moved into (W105, #1359).
#[tauri::command]
pub(crate) fn module_targets(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ModuleTargets>, String> {
    Ok(lock(&state)?.core.module_targets(&id))
}

/// Moves the node `id`, with what is under it only through it, into the
/// module `module` (W105, #1359).
#[tauri::command]
pub(crate) fn move_to_module(
    id: String,
    module: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.move_to_module(&id, &module, revision))
}

#[tauri::command]
pub(crate) fn connect_targets(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ConnectTargets>, String> {
    Ok(lock(&state)?.core.connect_targets(&id))
}

#[tauri::command]
pub(crate) fn connect_node(
    id: String,
    to: String,
    as_context: Option<bool>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .connect_node(&id, &to, as_context, revision))
}

#[tauri::command]
pub(crate) fn connect_children(
    parent: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ConnectTargets>, String> {
    Ok(lock(&state)?.core.connect_children(&parent))
}

#[tauri::command]
pub(crate) fn connect_child(
    parent: String,
    child: String,
    as_context: Option<bool>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .connect_child(&parent, &child, as_context, revision))
}

#[tauri::command]
pub(crate) fn set_undeveloped(
    id: String,
    undeveloped: bool,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_undeveloped(&id, undeveloped, revision))
}

#[tauri::command]
pub(crate) fn set_uninstantiated(
    id: String,
    uninstantiated: bool,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_uninstantiated(&id, uninstantiated, revision))
}

#[tauri::command]
pub(crate) fn set_public(
    id: String,
    public: bool,
    module: Option<String>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_public(&id, public, module.as_deref(), revision))
}

#[tauri::command]
pub(crate) fn set_supported_by_contract(
    id: String,
    supported_by_contract: bool,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_supported_by_contract(&id, supported_by_contract, revision))
}

#[tauri::command]
pub(crate) fn repair_join(
    id: String,
    relationship: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.repair_join(&id, &relationship, revision))
}

#[tauri::command]
pub(crate) fn removal(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::Removal>, String> {
    Ok(lock(&state)?.core.removal(&id))
}

#[tauri::command]
pub(crate) fn remove(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove(&id, revision))
}

#[tauri::command]
pub(crate) fn line_removal(
    relationship: String,
    from: String,
    to: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::LineRemoval>, String> {
    Ok(lock(&state)?.core.line_removal(&relationship, &from, &to))
}

#[tauri::command]
pub(crate) fn remove_line(
    relationship: String,
    from: String,
    to: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .remove_line(&relationship, &from, &to, revision))
}

#[tauri::command]
pub(crate) fn renumber(
    elements: Vec<String>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.renumber(&elements, revision))
}

#[tauri::command]
pub(crate) fn fold_strategy(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.fold_strategy(&id, revision))
}

#[tauri::command]
pub(crate) fn add_choice(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_choice(&id, revision))
}

#[tauri::command]
pub(crate) fn remove_choice(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_choice(&id, revision))
}

#[tauri::command]
pub(crate) fn undo(
    revision: Option<u32>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.undo_asked(revision))
}

#[tauri::command]
pub(crate) fn redo(state: Shared<'_>) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.redo())
}
