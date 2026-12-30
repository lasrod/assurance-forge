//! The page's commands: each one of the core's or the shell's, on the desktop's
//! lock. None takes a path from the page (`tests/commands.rs`, TM2).

pub(crate) mod agents;
pub(crate) mod changes;
pub(crate) mod editing;
pub(crate) mod modules;
pub(crate) mod opening;
pub(crate) mod patterns;
pub(crate) mod registers;
pub(crate) mod reviewing;
pub(crate) mod saving;
pub(crate) mod showing;
pub(crate) mod texts;

use crate::window::CloseHold;
use crate::{Desktop, Shared, link, lock, unpack_fonts};
use af_layout::Style;
pub(crate) use agents::this_agent_server;
pub use opening::percent_decoded;
pub(crate) use saving::save_refused;
pub use saving::{claims_evidence_name, findings_name, review_name, save_commands};
use serde::Deserialize;
use tauri::State;
use tauri::ipc::{InvokeBody, Request};

/// The page has loaded the fonts: they arrive as one body (see
/// [`unpack_fonts`]), with the interface language in a header.
#[tauri::command]
pub(crate) fn start(request: Request<'_>, state: Shared<'_>) -> Result<(), String> {
    let lengths = header(&request, "af-font-lengths").ok_or("font-lengths")?;
    let fonts = unpack_fonts(&raw(&request)?, lengths)?;
    let mut desktop = lock(&state)?;
    desktop.core.set_fonts(fonts);
    if let Some(language) = header(&request, "af-language") {
        desktop.core.set_language(language);
    }
    Ok(())
}

/// The page has asked about the changes that are not saved, and the window
/// may close: it closes without asking again.
#[tauri::command]
pub(crate) fn quit(window: tauri::WebviewWindow, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.choose_quit();
    window.destroy().map_err(|_| "window-not-closed".to_owned())
}

/// The page heard the window's close, and asks about the changes.
#[tauri::command]
pub(crate) fn close_heard(hold: State<'_, CloseHold>) {
    hold.heard();
}

#[tauri::command]
pub(crate) fn set_language(language: String, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.core.set_language(&language);
    Ok(())
}

/// Reads the open case in `language`, one of its two (#1690). Answers
/// whether the diagram may have changed.
#[tauri::command]
pub(crate) fn read_in(language: String, state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?.core.read_in(&language))
}

/// View ▸ Draw shared elements once (#996): a shared leaf drawn once, or
/// under each node that uses it. Answers whether the diagram changes.
#[tauri::command]
pub(crate) fn set_shared_leaves(once: bool, state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?.core.set_shared_leaves(once))
}

#[tauri::command]
pub(crate) fn set_style(style: TextStyle, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.core.set_style(Style {
        text_size: style.text_size,
        text_line_height: style.text_line_height,
        identifier_size: style.identifier_size,
        identifier_line_height: style.identifier_line_height,
    });
    Ok(())
}

fn raw(request: &Request<'_>) -> Result<Vec<u8>, String> {
    match request.body() {
        InvokeBody::Raw(bytes) => Ok(bytes.clone()),
        InvokeBody::Json(_) => Err("body-not-bytes".to_owned()),
    }
}

fn header<'a>(request: &'a Request<'_>, name: &str) -> Option<&'a str> {
    request.headers().get(name)?.to_str().ok()
}

/// Runs `change` on the desktop, then tells the page what it changed for
/// agents: a question about the case that was open is gone with it (DL6),
/// and a question left on the page could not be answered.
fn telling_agents<T>(
    app: &tauri::AppHandle,
    state: &Shared<'_>,
    change: impl FnOnce(&mut Desktop) -> T,
) -> Result<T, String> {
    let (value, events) = {
        let mut desktop = lock(state)?;
        let value = change(&mut desktop);
        (value, desktop.take_agent_events())
    };
    link::emit(app, events);
    Ok(value)
}

/// The text sizes in CSS px, from DATUM's type tokens as the page resolved them.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextStyle {
    text_size: f32,
    text_line_height: f32,
    identifier_size: f32,
    identifier_line_height: f32,
}
