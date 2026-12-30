//! What is shown: the diagram, an element, the problems and the registers.

use crate::{Shared, lock};
use tauri::ipc::Response;

/// The problem list at the revision, or `None` when nothing is open.
#[tauri::command]
pub(crate) fn problems(state: Shared<'_>) -> Result<Option<af_api::contract::Problems>, String> {
    Ok(lock(&state)?.core.problems())
}

/// What a search of the case for `typed` finds, at most `limit` results a group
/// (#1918), among what `filters` allow, or `None` when nothing is open.
#[tauri::command]
pub(crate) fn find(
    state: Shared<'_>,
    typed: String,
    limit: u32,
    filters: af_api::contract::FindFilters,
    near: Option<String>,
) -> Result<Option<af_api::contract::Found>, String> {
    let shared = lock(&state)?;
    Ok(shared.core.find(&typed, limit, &filters, near.as_deref()))
}

/// What the element `id` is connected to, one step away, or `None` when nothing
/// is open.
#[tauri::command]
pub(crate) fn connections(
    state: Shared<'_>,
    id: String,
) -> Result<Option<Vec<af_api::contract::FindConnections>>, String> {
    let shared = lock(&state)?;
    Ok(shared.core.connections(&id))
}

/// Takes the problem list in words, for `find` to look through.
#[tauri::command]
pub(crate) fn find_in_problems(
    state: Shared<'_>,
    problems: af_api::contract::FindProblems,
) -> Result<(), String> {
    lock(&state)?.core.find_in_problems(problems);
    Ok(())
}

/// The legend of GSN's symbols and those the diagram shown draws (#1320).
#[tauri::command]
pub(crate) fn legend(state: Shared<'_>) -> Result<Option<af_api::contract::Legend>, String> {
    Ok(lock(&state)?.core.legend())
}

/// The Assurance Overview's figures (#1488).
#[tauri::command]
pub(crate) fn overview(state: Shared<'_>) -> Result<Option<af_api::contract::Overview>, String> {
    Ok(lock(&state)?.core.assurance_overview())
}

/// The overview's pictures of `ids`, modules' or nodes' (#1488).
#[tauri::command]
pub(crate) fn overview_pictures(
    state: Shared<'_>,
    ids: Vec<String>,
) -> Result<Option<Vec<af_api::contract::OverviewPicture>>, String> {
    Ok(lock(&state)?.core.overview_pictures(&ids))
}

#[tauri::command]
pub(crate) fn outline(state: Shared<'_>) -> Result<Option<af_api::contract::Outline>, String> {
    Ok(lock(&state)?.core.outline())
}

#[tauri::command]
pub(crate) fn packages(state: Shared<'_>) -> Result<Vec<af_api::contract::Package>, String> {
    Ok(lock(&state)?.core.packages())
}

/// `DiagramAt` as JSON, written from the core's diagram without copying it.
#[tauri::command]
pub(crate) fn diagram(state: Shared<'_>) -> Result<Response, String> {
    let mut desktop = lock(&state)?;
    let json = match desktop.core.diagram_ref() {
        Some(at) => serde_json::to_string(&at),
        None => serde_json::to_string(&None::<()>),
    }
    .map_err(|_| "core-serialize".to_owned())?;
    Ok(Response::new(json))
}

#[tauri::command]
pub(crate) fn element(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ElementDetails>, String> {
    Ok(lock(&state)?.core.element(&id))
}

#[tauri::command]
pub(crate) fn relationship(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::RelationshipDetails>, String> {
    Ok(lock(&state)?.core.relationship(&id))
}

#[tauri::command]
pub(crate) fn module_line(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ModuleLine>, String> {
    Ok(lock(&state)?.core.module_line(&id))
}

#[tauri::command]
pub(crate) fn show_package(package: Option<String>, state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?.core.show_package(package.as_deref()))
}

#[tauri::command]
pub(crate) fn show_architecture(of: Option<String>, state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?.core.show_architecture(of.as_deref()))
}

#[tauri::command]
pub(crate) fn evidence(
    state: Shared<'_>,
) -> Result<Option<af_api::contract::EvidenceRegister>, String> {
    Ok(lock(&state)?.core.evidence())
}

#[tauri::command]
pub(crate) fn cse(state: Shared<'_>) -> Result<Option<af_api::contract::CseRegister>, String> {
    Ok(lock(&state)?.core.cse())
}

/// The SCCG catalogue built in.
#[tauri::command]
pub(crate) fn guidelines(
    state: Shared<'_>,
) -> Result<Option<af_api::contract::Guidelines>, String> {
    Ok(lock(&state)?.core.guidelines())
}

#[tauri::command]
pub(crate) fn glossary(state: Shared<'_>) -> Result<Option<af_api::contract::Glossary>, String> {
    Ok(lock(&state)?.core.glossary())
}

#[tauri::command]
pub(crate) fn term_uses(state: Shared<'_>) -> Result<Option<af_api::contract::TermUses>, String> {
    Ok(lock(&state)?.core.term_uses())
}

#[tauri::command]
pub(crate) fn glossary_uses(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::GlossaryUses>, String> {
    Ok(lock(&state)?.core.glossary_uses(&id))
}

#[tauri::command]
pub(crate) fn history(state: Shared<'_>) -> Result<af_api::contract::History, String> {
    Ok(lock(&state)?.core.history())
}
