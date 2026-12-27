//! Patterns, and the library's folders they are kept in.

use crate::commands::opening::watching;
use crate::commands::telling_agents;
use crate::library::{self, LibraryFolder};
use crate::{CASE_EXTENSIONS, Shared, file_name, lock, opening};
use af_api::contract::OpenedFile as Opened;
use af_files::Capped;
use std::path::Path;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

/// The folders of the pattern library, each with the files in it the panel
/// lists (TP9). `async`, and the files read on a blocking thread with the
/// lock let go: a slow or unreachable drive holds neither the core nor the
/// commands queued behind this one (`off_main`).
#[tauri::command]
pub(crate) async fn pattern_library(state: Shared<'_>) -> Result<Vec<LibraryFolder>, String> {
    let (folders, look) = library_folders(&state)?;
    tauri::async_runtime::spawn_blocking(move || {
        let read = |id: &String| library::read_folder(id, look);
        folders.iter().map(read).collect()
    })
    .await
    .map_err(|_| "core-poisoned".to_owned())
}

/// The folders of the library, and what is asked where they lead.
fn library_folders(state: &Shared<'_>) -> Result<(Vec<String>, crate::named::Look), String> {
    let mut desktop = lock(state)?;
    Ok((desktop.pattern_folders().folders().to_vec(), desktop.look))
}

/// The text of a file of a library folder (TP9), which the page asks for
/// only when it has not read the file at its stamp: `None` when it is in no
/// folder kept or is gone, empty when it is too large or not UTF-8. Read as
/// `pattern_library` reads, off the commands' thread and with the lock let
/// go.
#[tauri::command]
pub(crate) async fn library_text(id: String, state: Shared<'_>) -> Result<Option<String>, String> {
    let (folders, look) = library_folders(&state)?;
    tauri::async_runtime::spawn_blocking(move || library::text(&folders, &id, look))
        .await
        .map_err(|_| "core-poisoned".to_owned())
}

/// Patterns ▸ Add Folder… (TP9): the folder chosen in the system's folder
/// dialog kept in the library, or `None` when the dialog is cancelled. Not on
/// the main thread: the dialog blocks.
#[tauri::command]
pub(crate) async fn add_pattern_folder(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: Shared<'_>,
) -> Result<Option<String>, String> {
    let Some(chosen) = app
        .dialog()
        .file()
        .set_parent(&window)
        .blocking_pick_folder()
    else {
        return Ok(None);
    };
    let path = chosen
        .into_path()
        .map_err(|_| "file-unreadable".to_owned())?;
    Ok(Some(lock(&state)?.pattern_folders().add(&path)))
}

/// Takes a folder off the pattern library. Nothing in it changes.
#[tauri::command]
pub(crate) fn remove_pattern_folder(id: String, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.pattern_folders().remove(&id);
    Ok(())
}

/// Opens a pattern file of a library folder, or answers `None` when it is
/// not one or is no longer there.
#[tauri::command]
pub(crate) fn open_library_file(
    app: tauri::AppHandle,
    id: String,
    state: Shared<'_>,
    cancels: State<'_, opening::Cancels>,
    ticket: Option<String>,
) -> Result<Option<Opened>, String> {
    let mut watch = watching(&app, ticket, Some(file_name(Path::new(&id))), &cancels);
    telling_agents(&app, &state, |desktop| {
        desktop.open_library_file_watched(&id, &mut watch)
    })?
}

/// What the Patterns panel shows of the pattern file whose text is `text`
/// (TP9). Nothing open changes.
#[tauri::command]
pub(crate) fn pattern_summary(
    text: String,
    state: Shared<'_>,
) -> Result<af_api::contract::PatternSummaryResult, String> {
    Ok(lock(&state)?.core.pattern_summary(&text))
}

#[tauri::command]
pub(crate) fn remove_pattern(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_pattern(&id, revision))
}

/// Sets a topic of the open pattern's description (W77), in `language`,
/// one of `edit_languages`; without it, in the interface language (LG2).
#[tauri::command]
pub(crate) fn set_pattern_text(
    topic: af_api::contract::PatternTopic,
    text: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    let mut desktop = lock(&state)?;
    Ok(match language {
        Some(language) => desktop.core.set_pattern_text_in(topic, &text, &language),
        None => desktop.core.set_pattern_text(topic, &text),
    })
}

/// Declares a token of the open pattern a parameter (W79).
#[tauri::command]
pub(crate) fn declare_parameter(
    token: String,
    definition: String,
    new_package_name: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .declare_parameter(&token, &definition, &new_package_name))
}

/// What Use pattern… asks of the pattern file whose text is `text` (W80,
/// W81; TP11).
#[tauri::command]
pub(crate) fn pattern_form(
    text: String,
    state: Shared<'_>,
) -> Result<af_api::contract::PatternFormResult, String> {
    Ok(lock(&state)?.core.pattern_form(&text))
}

/// What Instantiate… on the node `id` asks (pattern templates plan, T10):
/// the Goal the branch hangs from and the form of the pattern it makes.
#[tauri::command]
pub(crate) fn instantiate_form(
    id: String,
    state: Shared<'_>,
) -> Result<af_api::contract::InstantiateFormResult, String> {
    Ok(lock(&state)?.core.instantiate_form(&id))
}

/// What the use of the pattern whose file text is `text` would leave (W80):
/// the dialog's preview. Nothing of the case changes.
#[tauri::command]
pub(crate) fn pattern_preview(
    text: String,
    ask: af_api::contract::PatternUseAsk,
    state: Shared<'_>,
) -> Result<af_api::contract::PatternPreview, String> {
    Ok(lock(&state)?.core.pattern_preview(&text, &ask))
}

/// Use pattern…'s file (W80): a pattern file the user chooses in the
/// system's open dialog, read as text, with its name; `None` when the
/// dialog is cancelled. It starts beside the open case. Nothing is opened:
/// the page hands the text to `pattern_form`.
#[tauri::command]
pub(crate) async fn pick_pattern_file(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: Shared<'_>,
) -> Result<Option<PickedPattern>, String> {
    let start = lock(&state)?.beside("sacm");
    let mut dialog = app
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("SACM", &CASE_EXTENSIONS);
    if let Some(folder) = start.as_ref().and_then(|path| path.parent()) {
        dialog = dialog.set_directory(folder);
    }
    let Some(chosen) = dialog.blocking_pick_file() else {
        return Ok(None);
    };
    let path = chosen
        .into_path()
        .map_err(|_| "file-unreadable".to_owned())?;
    // A pattern is read as the library reads one, to its cap (SD14): one
    // larger is no pattern file, as text that is not UTF-8 is not.
    let bytes = match af_files::read_capped(&path, library::MAX_BYTES) {
        Ok(Capped::Bytes(bytes)) => bytes,
        Ok(Capped::TooLarge(_)) => Vec::new(),
        Err(_) => return Err("file-unreadable".to_owned()),
    };
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(Some(PickedPattern {
        name,
        // Not UTF-8 is not a pattern file, and is not read in part: the
        // core refuses the empty text (AF-EDIT-094).
        text: String::from_utf8(bytes).unwrap_or_default(),
    }))
}

/// A pattern file chosen for Use pattern…: its name and its text.
#[derive(serde::Serialize)]
pub(crate) struct PickedPattern {
    name: String,
    text: String,
}

/// Uses the pattern whose file text is `text` in the open case (W80, W81).
#[tauri::command]
pub(crate) fn use_pattern(
    text: String,
    ask: af_api::contract::PatternUseAsk,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.use_pattern(&text, &ask, revision))
}
