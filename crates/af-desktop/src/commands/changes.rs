//! What a change to the product affects in the open case (#1489).

use crate::commands::raw;
use crate::{Shared, lock};
use af_api::contract::{ChangeImpact, ChangeVerdict, ChangesOpened, ReviewResult};
use tauri::ipc::Request;
use tauri_plugin_dialog::DialogExt;

/// Review ▸ Open Change File…. `None` when the dialog is cancelled.
#[tauri::command]
pub(crate) async fn open_changes_dialog(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: Shared<'_>,
) -> Result<Option<ChangesOpened>, String> {
    let start = lock(&state)?.beside("json");
    let mut dialog = app
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("Change file", &["json"]);
    if let Some(folder) = start.as_ref().and_then(|path| path.parent()) {
        dialog = dialog.set_directory(folder);
    }
    let Some(chosen) = dialog.blocking_pick_file() else {
        return Ok(None);
    };
    let path = chosen
        .into_path()
        .map_err(|_| "file-unreadable".to_owned())?;
    lock(&state)?.open_changes_from(&path).map(Some)
}

/// A change file the page read itself, as the raw body.
#[tauri::command]
pub(crate) fn open_changes_bytes(
    request: Request<'_>,
    state: Shared<'_>,
) -> Result<ChangesOpened, String> {
    let bytes = raw(&request)?;
    Ok(lock(&state)?.core.open_changes(&bytes))
}

#[tauri::command]
pub(crate) fn close_changes(state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?.core.close_changes())
}

/// What the change file held affects in the open case as it is now.
#[tauri::command]
pub(crate) fn change_impact(state: Shared<'_>) -> Result<Option<ChangeImpact>, String> {
    Ok(lock(&state)?.core.change_impact())
}

/// What is decided of a report the change affects, kept in the review.
#[tauri::command]
pub(crate) fn decide_change(
    artifact: String,
    question: String,
    verdict: ChangeVerdict,
    reason: Option<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<ReviewResult, String> {
    Ok(lock(&state)?.core.decide_change(
        &artifact,
        &question,
        verdict,
        reason.as_deref(),
        by.as_deref(),
        at,
    ))
}

/// Decides on a report as the suggestion made at `made` says.
#[tauri::command]
pub(crate) fn accept_suggestion(
    artifact: String,
    question: String,
    made: f64,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .accept_suggestion(&artifact, &question, made, by.as_deref(), at))
}

/// Takes away the suggestion made at `made` on a report.
#[tauri::command]
pub(crate) fn dismiss_suggestion(
    artifact: String,
    question: String,
    made: f64,
    state: Shared<'_>,
) -> Result<ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .dismiss_suggestion(&artifact, &question, made))
}

#[tauri::command]
pub(crate) fn undecide_change(
    artifact: String,
    question: String,
    state: Shared<'_>,
) -> Result<ReviewResult, String> {
    Ok(lock(&state)?.core.undecide_change(&artifact, &question))
}
