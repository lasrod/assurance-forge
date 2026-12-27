//! Cases opened, made and closed, the files they cite, and what a crash left.

use crate::commands::saving::choose_save_path;
use crate::commands::{header, raw, telling_agents};
use crate::recent::RecentFile;
use crate::{CASE_EXTENSIONS, Desktop, Shared, file_name, lock, opening};
use af_api::contract::{
    EditResult, FoundRecovery, ImportOpened, ImportResult, KeepResult, OpenResult,
    OpenedFile as Opened,
};
use std::path::Path;
use tauri::ipc::Request;
use tauri::{Emitter, State};
use tauri_plugin_dialog::DialogExt;

/// The file named on the command line, once: what the page shows first.
#[tauri::command]
pub(crate) fn initial_file(state: Shared<'_>) -> Result<Option<Opened>, String> {
    Ok(lock(&state)?.initial.take())
}

/// An open the page numbered `ticket`, watched: each phase sent to the
/// page, and the page's Cancel read (RS8, RS9). `name` is the file's.
pub(crate) fn watching<'a>(
    app: &'a tauri::AppHandle,
    ticket: Option<String>,
    name: Option<String>,
    cancels: &'a opening::Cancels,
) -> opening::Watch<'a, impl FnMut(opening::PhaseTold) + 'a> {
    opening::Watch::new(ticket, name, cancels, move |told| {
        // A page that is not listening misses a phase, not the open.
        let _ = app.emit(opening::PHASE_EVENT, told);
    })
}

/// Reads bytes the page has, from a drop or a file input.
#[tauri::command]
pub(crate) fn open(
    app: tauri::AppHandle,
    request: Request<'_>,
    state: Shared<'_>,
    cancels: State<'_, opening::Cancels>,
) -> Result<OpenResult, String> {
    let bytes = raw(&request)?;
    // The file's name, which an agent's answers give the case (DL13): sent
    // percent-encoded, as a header holds ASCII only.
    let name = request
        .headers()
        .get(FILE_NAME_HEADER)
        .and_then(|value| value.to_str().ok())
        .and_then(percent_decoded)
        .filter(|name| !name.is_empty());
    let ticket = header(&request, opening::TICKET_HEADER).map(str::to_owned);
    let mut watch = watching(&app, ticket, name.clone(), &cancels);
    telling_agents(&app, &state, |desktop| {
        desktop.open_unplaced_watched(&bytes, name, &mut watch)
    })
}

/// The files the open case cites by `href` (modular-files plan SF2), each
/// with the path it names from the case's folder, which the page shows the
/// user before they choose to read it.
#[tauri::command]
pub(crate) fn linked_files(state: Shared<'_>) -> Result<Vec<af_api::contract::LinkedFile>, String> {
    Ok(lock(&state)?.linked_files())
}

/// Reads the file the open case cites as `document` from the case's
/// folder, once the user has chosen to on the page (SF2), and hands its
/// bytes to the core, which holds it read-only.
#[tauri::command]
pub(crate) fn read_linked_file(
    document: String,
    state: Shared<'_>,
) -> Result<af_api::contract::LinkResult, String> {
    Ok(lock(&state)?.read_linked_file(&document))
}

/// The header the page names a linked file's document part in.
const LINKED_DOCUMENT_HEADER: &str = "x-linked-document";

/// Bytes the user picked or dropped on the page as the file the open case
/// cites as `document`: for a case with no folder (SF2, as the browser).
#[tauri::command]
pub(crate) fn link_file(
    request: Request<'_>,
    state: Shared<'_>,
) -> Result<af_api::contract::LinkResult, String> {
    let bytes = raw(&request)?;
    let document = request
        .headers()
        .get(LINKED_DOCUMENT_HEADER)
        .and_then(|value| value.to_str().ok())
        .and_then(percent_decoded)
        .ok_or("linked-document")?;
    Ok(lock(&state)?.core.link_file(&document, &bytes))
}

/// The page has no bytes for the file the open case cites as `document`:
/// one the user picked that is too large or unreadable (AF-LINKED-003).
#[tauri::command]
pub(crate) fn link_failed(
    document: String,
    code: String,
    state: Shared<'_>,
) -> Result<bool, String> {
    Ok(lock(&state)?.core.link_failed(&document, &code))
}

/// The page cancels the open it numbered `ticket` (RS8): the open refuses
/// itself at its next phase, with AF-OPEN-004. Run on the main thread
/// (`off_main::ON_MAIN`), not behind the open on the commands' thread.
#[tauri::command]
pub(crate) fn cancel_open(ticket: String, cancels: State<'_, opening::Cancels>) {
    cancels.cancel(ticket);
}

/// The header the page names a dropped file in.
const FILE_NAME_HEADER: &str = "x-file-name";

/// `text` with each `%XX` read as the byte it names, as UTF-8; `None` when
/// it is not.
pub fn percent_decoded(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let high = char::from(rest.next()?).to_digit(16)?;
            let low = char::from(rest.next()?).to_digit(16)?;
            bytes.push(u8::try_from(high * 16 + low).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}

/// Shows the system's open dialog and opens the file chosen, or answers
/// `None` when the dialog is cancelled. Not on the main thread: the dialog
/// blocks.
#[tauri::command]
pub(crate) async fn open_dialog(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: Shared<'_>,
    cancels: State<'_, opening::Cancels>,
    ticket: Option<String>,
) -> Result<Option<Opened>, String> {
    // The window is the dialog's parent, so it takes no input while the
    // dialog is open.
    let Some(chosen) = app
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("SACM", &CASE_EXTENSIONS)
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = chosen
        .into_path()
        .map_err(|_| "file-unreadable".to_owned())?;
    let mut watch = watching(&app, ticket, Some(file_name(&path)), &cancels);
    telling_agents(&app, &state, |desktop| {
        desktop.open_path_watched(&path, &mut watch)
    })?
    .map(Some)
}

/// The files opened lately, most recent first.
#[tauri::command]
pub(crate) fn recent_files(state: Shared<'_>) -> Result<Vec<RecentFile>, String> {
    Ok(lock(&state)?.recent_files().to_vec())
}

/// Opens a recent file, or answers `None` when it is no longer there: it is
/// then off the list.
#[tauri::command]
pub(crate) fn open_recent(
    app: tauri::AppHandle,
    id: String,
    state: Shared<'_>,
    cancels: State<'_, opening::Cancels>,
    ticket: Option<String>,
) -> Result<Option<Opened>, String> {
    let mut watch = watching(&app, ticket, Some(file_name(Path::new(&id))), &cancels);
    telling_agents(&app, &state, |desktop| {
        desktop.open_recent_watched(&id, &mut watch)
    })?
}

#[tauri::command]
pub(crate) fn forget_recent(id: String, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.recent.forget(&id);
    Ok(())
}

/// File ▸ New case (W51): a case with no file yet, named `name`.
#[tauri::command]
pub(crate) fn new_case(
    app: tauri::AppHandle,
    name: String,
    case_name: String,
    package_name: String,
    state: Shared<'_>,
) -> Result<OpenResult, String> {
    telling_agents(&app, &state, |desktop| {
        desktop.new_case(name, &case_name, &package_name)
    })
}

/// File ▸ New pattern… (W64): a pattern with no file yet, named `name`.
#[tauri::command]
pub(crate) fn new_pattern(
    app: tauri::AppHandle,
    name: String,
    pattern_name: String,
    package_name: String,
    identifier: String,
    version: String,
    state: Shared<'_>,
) -> Result<OpenResult, String> {
    telling_agents(&app, &state, |desktop| {
        desktop.new_pattern(name, &pattern_name, &package_name, &identifier, &version)
    })
}

#[tauri::command]
pub(crate) fn close(app: tauri::AppHandle, state: Shared<'_>) -> Result<(), String> {
    telling_agents(&app, &state, Desktop::close)
}

/// What File ▸ Import GSN Metamodel File… shows first (GF-2): what refuses
/// the file open read-only, and its choices and away contexts.
#[tauri::command]
pub(crate) fn import_questions(
    state: Shared<'_>,
) -> Result<af_api::contract::ImportQuestions, String> {
    Ok(lock(&state)?.core.import_questions())
}

/// File ▸ Import GSN Metamodel File… (GF-2, GM5): the file open read-only
/// imported as a SACM 2.3 case, written to a new file the user names in the
/// save dialog, which starts beside it (`name` when it has no path), and
/// opened in place of it, as [`Desktop::import_to`] says. A refusal found
/// making the case is answered before the dialog opens.
#[tauri::command]
pub(crate) async fn import_gsn_metamodel(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    name: String,
    state: Shared<'_>,
    cancels: State<'_, opening::Cancels>,
    ticket: Option<String>,
) -> Result<ImportOpened, String> {
    let (start, made) = {
        let desktop = lock(&state)?;
        match desktop.core.import_gsn_metamodel() {
            ImportResult::Written { xmi } => (desktop.import_start(), xmi),
            ImportResult::Refused { refusals } => return Ok(ImportOpened::Refused { refusals }),
        }
    };
    let Some(path) = choose_save_path(&app, &window, start, &name) else {
        return Ok(ImportOpened::Cancelled);
    };
    let mut watch = watching(&app, ticket, Some(file_name(&path)), &cancels);
    telling_agents(&app, &state, |desktop| {
        desktop.import_to(&path, &made, &mut watch)
    })?
}

/// The recovery copy found when the open file was opened, if any (R5).
#[tauri::command]
pub(crate) fn recovery_found(state: Shared<'_>) -> Result<Option<FoundRecovery>, String> {
    Ok(lock(&state)?.recovery_found())
}

#[tauri::command]
pub(crate) fn restore_recovery(state: Shared<'_>) -> Result<EditResult, String> {
    Ok(lock(&state)?.restore_recovery())
}

#[tauri::command]
pub(crate) fn discard_recovery(state: Shared<'_>) -> Result<(), String> {
    // The page says it in its own words, the same as in the browser (#1783).
    lock(&state)?
        .discard_recovery()
        .map_err(|_| "recovery-not-discarded".to_owned())
}

/// The next copy an earlier session set aside beside the open file, to
/// offer once the one before it is answered (#1088).
#[tauri::command]
pub(crate) fn recovery_next(state: Shared<'_>) -> Result<Option<FoundRecovery>, String> {
    Ok(lock(&state)?.recovery_next())
}

/// Keeps a recovery copy of the document at `revision`, or removes it (R2).
#[tauri::command]
pub(crate) fn keep_recovery(revision: u32, state: Shared<'_>) -> Result<KeepResult, String> {
    Ok(lock(&state)?.keep_recovery(revision))
}
