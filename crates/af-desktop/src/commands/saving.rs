//! The case, its review and what is exported, written where a dialog or the case
//! itself says.

use crate::commands::{header, raw};
use crate::saving::{NOT_WRITABLE, SHELL_FAILED, SavedThenReview, with_review};
use crate::{CASE_EXTENSIONS, Shared, face_index, file_name, lock, recent};
use af_api::contract::{ReviewOpened, SaveResult, SvgExport};
use af_files::write_whole;
use af_layout::FaceName;
use std::path::{Path, PathBuf};
use tauri::ipc::Request;
use tauri_plugin_dialog::DialogExt;

pub(crate) fn save_refused(code: &str) -> SaveResult {
    SaveResult::Refused {
        code: code.to_owned(),
        document: None,
    }
}

/// The save dialog, for a file of the kind `filter` names, starting at
/// `start` or with the name `name`.
fn choose_path(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    start: Option<PathBuf>,
    name: &str,
    filter: (&str, &[&str]),
) -> Option<PathBuf> {
    let mut dialog = app
        .dialog()
        .file()
        .set_parent(window)
        .add_filter(filter.0, filter.1);
    match start {
        Some(path) => {
            if let Some(folder) = path.parent() {
                dialog = dialog.set_directory(folder);
            }
            dialog = dialog.set_file_name(file_name(&path));
        }
        None => dialog = dialog.set_file_name(name),
    }
    dialog.blocking_save_file()?.into_path().ok()
}

/// The system's save dialog, starting at the file Save writes, or with
/// `name` when there is none; `None` when it is cancelled. The window is its
/// parent, so nothing else can be done in the window while it is open. It
/// blocks: not on the main thread.
pub(crate) fn choose_save_path(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    start: Option<PathBuf>,
    name: &str,
) -> Option<PathBuf> {
    choose_path(app, window, start, name, ("SACM", &CASE_EXTENSIONS))
}

/// The name of the open case's review report or its Markdown, by the
/// case's file name `case` (RR7): af-mcp names it the same way.
pub fn review_name(case: &str, extension: &str) -> String {
    af_review::report::name_beside(case, extension)
}

/// The findings exported from the case named `case` (CR9 of the challenge
/// round): its name without its SACM extension, then `.findings.` and
/// `extension`, as the page names them (`ui/src/core/reviewFile.ts`).
pub fn findings_name(case: &str, extension: &str) -> String {
    let beside = review_name(case, extension);
    let stem = beside
        .strip_suffix(&format!(".review.{extension}"))
        .unwrap_or(&beside);
    format!("{stem}.findings.{extension}")
}

/// The Claims and evidence CSV of the case named `case` (#1330): its name
/// without its SACM extension, then `.claims-and-evidence.csv`, as the page
/// names it (`ui/src/core/reviewFile.ts`).
pub fn claims_evidence_name(case: &str) -> String {
    let beside = review_name(case, "csv");
    let stem = beside.strip_suffix(".review.csv").unwrap_or(&beside);
    format!("{stem}.claims-and-evidence.csv")
}

/// File ▸ Save of the document at `revision`: to the file it was read from
/// or last saved to; Save As… when there is none (S6). `name` is the file
/// name the page shows, which the save dialog then starts with. Then the
/// review at `review_revision`, the one on screen, when it has something
/// to save (SG5 of the agent save plan); `None` saves the case alone.
#[tauri::command]
pub(crate) async fn save(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    name: String,
    revision: u32,
    review_revision: Option<u32>,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    let known = {
        let desktop = lock(&state)?;
        if let Some(refused) = desktop.refused_before_asking() {
            return Ok(refused);
        }
        desktop.save_path().map(Path::to_owned)
    };
    let (path, chosen) = match known {
        Some(path) => (path, false),
        None => match choose_save_path(&app, &window, None, &name) {
            Some(path) => (path, true),
            None => return Ok(SaveResult::Cancelled),
        },
    };
    let then = lock(&state)?.save_with_review(&path, revision, chosen, review_revision);
    review_then(&app, &window, &state, then)
}

/// The rest of a save of the case and its review (SG5 of the agent save
/// plan): where the review goes asked, when [`Desktop::save_with_review`](crate::Desktop::save_with_review)
/// left it to ask, as Save Review asks (RR7). Cancelled, the case stays
/// saved and the review not.
fn review_then(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    state: &Shared<'_>,
    then: SavedThenReview,
) -> Result<SaveResult, String> {
    match then {
        SavedThenReview::Done(saved) => Ok(saved),
        SavedThenReview::Ask {
            saved,
            start,
            revision,
            review_revision,
        } => {
            let review = match choose_path(
                app,
                window,
                Some(start),
                "review.json",
                ("Review", &["json"]),
            ) {
                // The case is on disk now: a lock that cannot be taken
                // refuses the review alone, not the save.
                Some(path) => match lock(state) {
                    Ok(mut desktop) => desktop.save_review_to(
                        &path,
                        revision,
                        review_revision,
                        recent::now() as f64,
                        true,
                    ),
                    Err(_) => save_refused(SHELL_FAILED),
                },
                None => SaveResult::Cancelled,
            };
            Ok(with_review(saved, review))
        }
    }
}

/// File ▸ Save Review: to the report the review was opened from or last
/// saved to; Save Review As… when there is none (RR7). `at` is the page's
/// clock.
#[tauri::command]
pub(crate) async fn save_review(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    revision: u32,
    review_revision: u32,
    at: f64,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    let known = lock(&state)?.review_path().map(Path::to_owned);
    let (path, chosen) = match known {
        Some(path) => (path, false),
        None => {
            let beside = lock(&state)?.beside("json");
            match choose_path(&app, &window, beside, "review.json", ("Review", &["json"])) {
                Some(path) => (path, true),
                None => return Ok(SaveResult::Cancelled),
            }
        }
    };
    Ok(lock(&state)?.save_review_to(&path, revision, review_revision, at, chosen))
}

/// File ▸ Save Review As…: to a report the user names, beside the case by
/// default (RR7).
#[tauri::command]
pub(crate) async fn save_review_as(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    revision: u32,
    review_revision: u32,
    at: f64,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    let start = {
        let desktop = lock(&state)?;
        desktop
            .review_path()
            .map(Path::to_owned)
            .or_else(|| desktop.beside("json"))
    };
    let Some(path) = choose_path(&app, &window, start, "review.json", ("Review", &["json"])) else {
        return Ok(SaveResult::Cancelled);
    };
    Ok(lock(&state)?.save_review_to(&path, revision, review_revision, at, true))
}

/// File ▸ Open Review…: a report the user chooses, in place of the review
/// (RR6). `None` when the dialog is cancelled.
#[tauri::command]
pub(crate) async fn open_review_dialog(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    at: f64,
    state: Shared<'_>,
) -> Result<Option<ReviewOpened>, String> {
    let start = lock(&state)?.beside("json");
    let mut dialog = app
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("Review", &["json"]);
    if let Some(folder) = start.as_ref().and_then(|path| path.parent()) {
        dialog = dialog.set_directory(folder);
    }
    let Some(chosen) = dialog.blocking_pick_file() else {
        return Ok(None);
    };
    let path = chosen
        .into_path()
        .map_err(|_| "file-unreadable".to_owned())?;
    lock(&state)?.open_review_from(&path, at).map(Some)
}

/// A report the page read itself (a drop), in place of the review (RR6),
/// as the raw body, its time in a header: it has no path, so Save Review
/// asks where.
#[tauri::command]
pub(crate) fn open_review_bytes(
    request: Request<'_>,
    state: Shared<'_>,
) -> Result<ReviewOpened, String> {
    let bytes = raw(&request)?;
    let at = header(&request, "af-at")
        .and_then(|at| at.parse::<f64>().ok())
        .unwrap_or_default();
    let mut desktop = lock(&state)?;
    let opened = desktop.core.open_review(&bytes, at);
    if matches!(opened, ReviewOpened::Opened { .. }) {
        desktop.review_file = None;
    }
    Ok(opened)
}

/// Whether a report is beside the open case, which the page offers to open
/// (RR9).
#[tauri::command]
pub(crate) fn review_beside(state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?
        .beside("json")
        .is_some_and(|path| path.is_file()))
}

/// Opens the report beside the open case, in place of the review (RR9).
#[tauri::command]
pub(crate) fn open_review_beside(
    at: f64,
    state: Shared<'_>,
) -> Result<Option<ReviewOpened>, String> {
    let mut desktop = lock(&state)?;
    let Some(path) = desktop.beside("json") else {
        return Ok(None);
    };
    desktop.open_review_from(&path, at).map(Some)
}

/// Export Findings… (CR9 of the challenge round): `text`, which the page
/// made of what the Review tab lists, to a file the user names, beside the
/// case by default, whole or not at all: Markdown with `format` `md`, CSV
/// with `csv`; any other is an error of the call, before any dialog.
#[tauri::command]
pub(crate) async fn save_findings(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    text: String,
    format: String,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    let (kind, extension) = match format.as_str() {
        "md" => ("Markdown", "md"),
        "csv" => ("CSV", "csv"),
        other => return Err(format!("no format {other}: md or csv")),
    };
    let start = lock(&state)?.findings_beside(extension);
    let name = format!("findings.{extension}");
    let Some(path) = choose_path(&app, &window, start, &name, (kind, &[extension])) else {
        return Ok(SaveResult::Cancelled);
    };
    if write_whole(&path, text.as_bytes()).is_err() {
        return Ok(save_refused(NOT_WRITABLE));
    }
    Ok(SaveResult::Saved {
        revision: 0,
        name: file_name(&path),
        relinked: None,
        review: None,
    })
}

/// Export as CSV… of the Claims and evidence tab (CA-5 of
/// `docs/roadmap/cse-assessment.md`, #1330): `text`, which the page made of
/// the register as the tab shows it, to a file the user names, beside the
/// case by default, whole or not at all.
#[tauri::command]
pub(crate) async fn save_claims_evidence(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    text: String,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    let start = lock(&state)?.claims_evidence_beside();
    let Some(path) = choose_path(
        &app,
        &window,
        start,
        "claims-and-evidence.csv",
        ("CSV", &["csv"]),
    ) else {
        return Ok(SaveResult::Cancelled);
    };
    if write_whole(&path, text.as_bytes()).is_err() {
        return Ok(save_refused(NOT_WRITABLE));
    }
    Ok(SaveResult::Saved {
        revision: 0,
        name: file_name(&path),
        relinked: None,
        review: None,
    })
}

/// File ▸ Export Review as Markdown…: `text`, which the page made, to a
/// file the user names, beside the case by default, whole or not at all
/// (RR10).
#[tauri::command]
pub(crate) async fn save_review_markdown(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    text: String,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    let start = lock(&state)?.beside("md");
    let Some(path) = choose_path(&app, &window, start, "review.md", ("Markdown", &["md"])) else {
        return Ok(SaveResult::Cancelled);
    };
    if write_whole(&path, text.as_bytes()).is_err() {
        return Ok(save_refused(NOT_WRITABLE));
    }
    Ok(SaveResult::Saved {
        revision: 0,
        name: file_name(&path),
        relinked: None,
        review: None,
    })
}

/// What the export dialog offers to split the diagram shown at (X2).
#[tauri::command]
pub(crate) fn export_split_offer(
    state: Shared<'_>,
    file: String,
) -> Result<Option<af_api::contract::ExportSplitOffer>, String> {
    Ok(lock(&state)?.core.export_split_offer(&file))
}

/// File ▸ Export ▸ Diagram as SVG… (X1 of the diagram export plan): the
/// file `request` asks for, made by the core, to where the user chooses,
/// beside the case by default, whole or not at all (DX17).
#[tauri::command]
pub(crate) async fn export_svg(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    request: SvgExport,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    export_with(&app, &window, &state, |core| core.export_svg(&request))
}

/// File ▸ Export ▸ Interactive Diagram… (X3 of the diagram export plan):
/// the page `request` asks for, made by the core, written as an SVG is.
#[tauri::command]
pub(crate) async fn export_page(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    request: af_api::contract::PageExport,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    export_with(&app, &window, &state, |core| core.export_page(&request))
}

/// What `draw` makes, its faces embedded, to where the user chooses.
fn export_with(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    state: &Shared<'_>,
    draw: impl FnOnce(&mut af_api::Core) -> Result<af_export::Export, &'static str>,
) -> Result<SaveResult, String> {
    // Drawn while the core is held; its faces embedded after, so the page's
    // calls and the agent's are not kept waiting while they are compressed.
    let (drawn, fonts, beside) = {
        let mut desktop = lock(state)?;
        let drawn = draw(&mut desktop.core);
        let fonts = FaceName::ALL.map(|face| {
            desktop
                .core
                .font_bytes(face)
                .map(<[u8]>::to_vec)
                .unwrap_or_default()
        });
        let folder = desktop
            .file
            .as_ref()
            .and_then(|file| file.path.parent().map(Path::to_owned));
        (drawn, fonts, folder)
    };
    let export = match drawn {
        Ok(export) => export,
        Err(code) => return Ok(save_refused(code)),
    };
    let bytes = match af_export::pack(&export, |face| &fonts[face_index(face)]) {
        Ok(bytes) => bytes,
        Err(refusal) => return Ok(save_refused(refusal.code())),
    };
    let name = export.name();
    let filter: (&str, &[&str]) = if name.ends_with(".zip") {
        ("ZIP", &["zip"])
    } else if name.ends_with(".html") {
        ("HTML", &["html"])
    } else {
        ("SVG", &["svg"])
    };
    let start = beside.map(|folder| folder.join(name));
    let Some(path) = choose_path(app, window, start, name, filter) else {
        return Ok(SaveResult::Cancelled);
    };
    if write_whole(&path, &bytes).is_err() {
        return Ok(save_refused(NOT_WRITABLE));
    }
    Ok(SaveResult::Saved {
        revision: 0,
        name: file_name(&path),
        relinked: None,
        review: None,
    })
}

/// File ▸ Save As… of the document at `revision`: to a file the user names
/// in the save dialog, and the review beside it as `<case>.review.json`
/// when it holds something (SG5 of the agent save plan), at
/// `review_revision`; `None` saves the case alone.
#[tauri::command]
pub(crate) async fn save_as(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    name: String,
    revision: u32,
    review_revision: Option<u32>,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    let known = {
        let desktop = lock(&state)?;
        // A file open read-only is refused before the dialog opens (#1027).
        if let Some(refused) = desktop.refused_before_asking() {
            return Ok(refused);
        }
        desktop.save_path().map(Path::to_owned)
    };
    let Some(path) = choose_save_path(&app, &window, known, &name) else {
        return Ok(SaveResult::Cancelled);
    };
    let then = lock(&state)?.save_with_review(&path, revision, true, review_revision);
    review_then(&app, &window, &state, then)
}
