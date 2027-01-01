//! The desktop application: the interface (`ui/`) in a Tauri window, on the
//! core (`af-api`).
//!
//! This shell, `af-mcp` and `af-wasm` are the only crates that touch the
//! outside world. Here that is the file system (a file named on the command
//! line, the open and save dialogs, saving, the list of recent files) and the
//! window. The page loads DATUM's measured faces once and hands the same bytes
//! to the core, as it does in the browser.
//!
//! A save writes what the core gives (`Core::write`, checked to read back as
//! the document) to a temporary file beside the target and renames it over
//! the target, so a failed save leaves the file as it was (plan decision
//! S4). A file that has changed on disk since it was read or last written is
//! not overwritten (S5). Closing the window with changes that are not saved
//! is held here and asked about in the page (S9).
//!
//! While the document has changes that are not saved, the page asks for a
//! recovery copy about a second after each change, and this shell keeps it
//! in the working folder beside the file (`recovery`, plan decisions R1 to
//! R8). A copy found when a file opens is offered before anything else; the
//! copy goes when the changes are saved, undone, or given up by the user
//! (Close, opening another file, the window's end).
//!
//! The commands are the browser core's (`ui/src/core/Core.ts`), so the
//! interface is the same code on both (plan decision D1).
//!
//! `af-desktop [--smoke] [FILE]` opens `FILE` at start and writes one line
//! saying what was read to standard error. `--smoke` exits after that line:
//! it is how CI checks that the application starts. It also writes where
//! the application finds af-mcp, the bundle and the plugin (`af_connect::setup`),
//! which CI's package jobs check in the installed application.

pub mod address;
pub mod library;
pub mod opening;
pub mod recent;
pub mod recovery;
pub mod security_log;

mod cases;
mod changes;
mod commands;
mod copies;
mod copy_lock;
mod named;
mod saving;
#[cfg(test)]
mod tests;
mod window;

use commands::this_agent_server;
pub use commands::{
    claims_evidence_name, findings_name, percent_decoded, review_name, save_commands,
};
use saving::{FileOnDisk, digest};
pub use saving::{ReviewTarget, SavedThenReview};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
pub use window::{CLOSE_REQUESTED, CloseHold, close_wants_asking, window_destroyed};

use af_api::Core;
use af_api::contract::{DiagnosticCounts, FoundRecovery, OpenResult, OpenedFile as Opened};
use af_files::Capped;
use af_layout::{FaceName, Fonts, Style};
use tauri::{Emitter, Manager, State, WindowEvent};

use library::PatternFolders;
use recent::RecentFiles;

pub mod link;
pub mod off_main;

/// What the command line asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    /// A file to open at start.
    pub file: Option<PathBuf>,
    /// Exit once the file named has been read and logged.
    pub smoke: bool,
}

impl Args {
    /// The arguments after the program's name. The first one that is not a
    /// flag is the file; flags the shell does not know are ignored.
    pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Self {
        let mut parsed = Self::default();
        for arg in args {
            if arg == "--smoke" {
                parsed.smoke = true;
            } else if !arg.starts_with("--") && parsed.file.is_none() {
                parsed.file = Some(PathBuf::from(arg));
            }
        }
        parsed
    }
}

/// The line written to standard error for a file named on the command line:
/// `af-desktop opened file=… revision=1 nodes=8 edges=7 errors=1 warnings=1`
/// (`counts`, the problem list's, which the open no longer makes: RS7),
/// or `refused` with the code and location. Codes, not sentences: it is read
/// by scripts.
pub fn log_line(path: &Path, result: &OpenResult, counts: DiagnosticCounts) -> String {
    let file = path.display();
    match result {
        OpenResult::Opened {
            revision,
            nodes,
            edges,
            ..
        } => format!(
            "af-desktop opened file={file} revision={revision} nodes={nodes} edges={edges} errors={} warnings={}",
            counts.errors, counts.warnings
        ),
        OpenResult::Refused(refusal) => format!(
            "af-desktop refused file={file} code={} line={} column={}",
            refusal.code,
            refusal
                .line
                .map_or_else(|| "-".to_owned(), |line| line.to_string()),
            refusal
                .column
                .map_or_else(|| "-".to_owned(), |column| column.to_string())
        ),
    }
}

/// The five measured faces, sent by the page as one body with their lengths
/// in a header, in [`Fonts::new`]'s order.
///
/// # Errors
///
/// `font-lengths` when the lengths do not add up to the body, or
/// `font-unreadable:<face>` for a face the shaper cannot read: the codes
/// `af-wasm` gives.
pub fn unpack_fonts(body: &[u8], lengths: &str) -> Result<Fonts, String> {
    let lengths: Vec<usize> = lengths
        .split(',')
        .map(|length| length.trim().parse::<usize>())
        .collect::<Result<_, _>>()
        .map_err(|_| "font-lengths".to_owned())?;
    if lengths.len() != 5 || lengths.iter().sum::<usize>() != body.len() {
        return Err("font-lengths".to_owned());
    }
    let mut faces = Vec::with_capacity(5);
    let mut start = 0;
    for length in lengths {
        faces.push(body[start..start + length].to_vec());
        start += length;
    }
    let [
        sans_regular,
        sans_semibold,
        japanese_regular,
        japanese_semibold,
        mono_regular,
    ] = <[Vec<u8>; 5]>::try_from(faces).map_err(|_| "font-lengths".to_owned())?;
    Fonts::new(
        sans_regular,
        sans_semibold,
        japanese_regular,
        japanese_semibold,
        mono_regular,
    )
    .map_err(|error| format!("font-unreadable:{}", face_name(error.face)))
}

/// `face`'s place in [`FaceName::ALL`], the order the export's faces are
/// held in.
fn face_index(face: FaceName) -> usize {
    FaceName::ALL
        .iter()
        .position(|each| *each == face)
        .unwrap_or_default()
}

fn face_name(face: FaceName) -> &'static str {
    match face {
        FaceName::SansRegular => "SansRegular",
        FaceName::SansSemiBold => "SansSemiBold",
        FaceName::JapaneseRegular => "JapaneseRegular",
        FaceName::JapaneseSemiBold => "JapaneseSemiBold",
        FaceName::MonoRegular => "MonoRegular",
    }
}

/// The name a window shows for `path`: its file name.
fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// The largest list the application keeps of its own (the recent files,
/// the pattern library's folders) that it reads back (SD14): one larger was
/// not written by it, and is read as no list.
const STORE_BYTES_MAX: u64 = 1024 * 1024;

/// What a list the application keeps in `store` holds, if it can be read
/// and is no larger than [`STORE_BYTES_MAX`].
fn read_store(store: &Path) -> Option<Vec<u8>> {
    match af_files::read_capped(store, STORE_BYTES_MAX).ok()? {
        Capped::Bytes(bytes) => Some(bytes),
        Capped::TooLarge(_) => None,
    }
}

/// The case file at `path`, read whole if it is no larger than libSACM
/// reads (SD14): its length first, then at most the cap and one byte.
fn read_case(path: &Path) -> std::io::Result<Capped> {
    af_files::read_capped(path, af_api::case_bytes_max())
}

pub use af_files::write_whole;

/// What the window's commands share: the core, the file named on the
/// command line until the page has taken it, the file the open document is
/// saved to, and the recent files.
pub struct Desktop {
    core: Core,
    /// How a path the case names is resolved (`named::leads_to`).
    look: named::Look,
    initial: Option<Opened>,
    /// The file named on the command line, when it opened: recorded as a
    /// recent file once the list is loaded.
    initial_path: Option<(PathBuf, OpenResult)>,
    /// Where Save writes; `None` when nothing is open, or the open document
    /// came without a path (a file dropped on the window): Save is then
    /// Save As… (S6).
    file: Option<FileOnDisk>,
    recent: RecentFiles,
    /// The folders of the pattern library (TP9).
    patterns: PatternFolders,
    /// A recovery copy found when the open file was opened, not yet restored
    /// or discarded: nothing is written over it, and closing the file leaves
    /// it (R5).
    found: Option<Vec<u8>>,
    /// What the page is told of the copy found: offered, or set aside.
    found_said: Option<FoundRecovery>,
    /// The file's own copy is there but was not read just now (held by
    /// another program): untouched, neither restored nor discarded (#1116).
    /// Those beside it are offered all the same.
    found_unread: bool,
    /// The locks of the copies that are this session's, or offered in it:
    /// what tells other windows that one is at work on them (#1828).
    locks: Vec<copy_lock::CopyLock>,
    /// Where the copy found is when it is one set aside beside the file by
    /// an earlier session (#1062), offered after the file's own (#1088);
    /// `None` for the file's own copy.
    found_at: Option<PathBuf>,
    /// The copy told last as one the core cannot read, where it was set
    /// aside, and a hash of what it holds (`None`: larger than is read), until
    /// the page asks on: Discard deletes it (#1783).
    unread: Option<(PathBuf, Option<u64>)>,
    /// The copies set aside beside the file by earlier sessions, newest
    /// first, still to be offered once the copy found is answered (#1088).
    earlier: Vec<PathBuf>,
    /// The file `earlier` and `found_at` are beside: a save to another
    /// file neither offers them as its own nor takes one as its copy.
    earlier_of: Option<PathBuf>,
    /// The folder of the copies could not be listed as the file opened, which
    /// is said once.
    unlisted: bool,
    /// A window at work keeps a copy of the file's changes, which is said once.
    at_work: bool,
    /// That another's copy of the same file is there beside this session's
    /// (#1828) has been said, once while the file is open.
    other_said: bool,
    /// What is still to be said of the copies and the report beside the file
    /// that are behind a link to another computer, and of the file opened
    /// through a link into another folder (#1901), by its codes.
    elsewhere_unsaid: Vec<&'static str>,
    /// That the copies there are not used has been said, or will be.
    copies_said_elsewhere: bool,
    /// Where this session last wrote or restored its copy, and a hash of
    /// what it holds: what tells it from one another window has written
    /// there since (#1795, #1828).
    own_copy: Option<(PathBuf, u64)>,
    /// This session's copy beside the file the case was in before a Save
    /// As…, which alone holds the review's changes until a copy beside the
    /// new file does: then it goes (#1795).
    superseded: Option<(PathBuf, u64)>,
    /// The copies of this session's, or discarded in it, that could not be
    /// deleted (#1795): each keep tries again, and none is offered.
    unremoved: Vec<copies::Unremoved>,
    /// The file whose copy could not be deleted, still to be said by a keep.
    unremoved_unsaid: Option<String>,
    /// The copy restored was of other content than the file holds (R6):
    /// File ▸ Save is Save As… until the case is saved.
    save_as_only: bool,
    /// The window has ended: no copy is kept after it.
    ended: bool,
    /// The user chose to close the window when the page asked (`quit`).
    quit_chosen: bool,
    /// What the save under way has left of [`saving::SAVE_WAITS`] once its case
    /// is written, for its review; `None` between saves.
    save_waits: Option<std::time::Duration>,
    /// The review report the review was opened from or last saved to, which
    /// Save Review writes (RR7), and what it held then (#1746); `None` until
    /// there is one.
    review_file: Option<FileOnDisk>,
    /// Whether the user chose that report in a dialog: one beside the case,
    /// which nobody named, is not looked for through a link to another
    /// computer.
    review_chosen: bool,
    /// The name of a case opened without a path (a drop), as the page gave
    /// it: what an agent's answers name.
    unplaced_name: Option<String>,
    /// Agents over MCP: the setting, the link and the grants (milestone 5,
    /// step 2).
    agents: link::AgentLink,
    /// The security event log (SD13), kept once the window's setup names
    /// its folder.
    security: security_log::SecurityLog,
}

impl Desktop {
    /// The core, as the page's commands reach it: for tests, which act as
    /// the user does in the window while an agent calls over the link.
    pub fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    /// A core with no fonts yet, with `args.file` opened if there is one.
    /// Returns the log line for that file.
    pub fn start(args: &Args) -> (Self, Option<String>) {
        let mut core = Core::without_fonts(Style::default(), "en");
        // The page asks for the open proposals made again after each change
        // of the case, one a call (RS6).
        core.rebase_in_slices(true);
        let mut initial = None;
        let mut initial_path = None;
        let mut file = None;
        let mut line = None;
        if let Some(path) = &args.file {
            match read_case(path) {
                Ok(read) => {
                    let (result, content) = match read {
                        Capped::Bytes(bytes) => (core.open(&bytes), digest(&bytes)),
                        Capped::TooLarge(length) => (core.open_too_large(length), 0),
                    };
                    if matches!(result, OpenResult::Opened { .. }) {
                        file = Some(FileOnDisk {
                            path: path.clone(),
                            content,
                        });
                    }
                    let counts = core
                        .problems()
                        .map(|problems| problems.counts)
                        .unwrap_or_default();
                    line = Some(log_line(path, &result, counts));
                    initial_path = Some((path.clone(), result.clone()));
                    initial = Some(Opened {
                        name: file_name(path),
                        result,
                    });
                }
                Err(error) => {
                    line = Some(format!(
                        "af-desktop unreadable file={} error={:?}",
                        path.display(),
                        error.kind()
                    ));
                }
            }
        }
        let mut desktop = Self {
            core,
            look: &af_files::paths::System,
            initial,
            initial_path,
            file,
            recent: RecentFiles::default(),
            patterns: PatternFolders::default(),
            found: None,
            found_said: None,
            found_unread: false,
            locks: Vec::new(),
            found_at: None,
            unread: None,
            earlier: Vec::new(),
            earlier_of: None,
            unlisted: false,
            at_work: false,
            other_said: false,
            elsewhere_unsaid: Vec::new(),
            copies_said_elsewhere: false,
            own_copy: None,
            superseded: None,
            unremoved: Vec::new(),
            unremoved_unsaid: None,
            save_as_only: false,
            ended: false,
            quit_chosen: false,
            save_waits: None,
            review_file: None,
            review_chosen: false,
            unplaced_name: None,
            agents: link::AgentLink::new(),
            security: security_log::SecurityLog::default(),
        };
        desktop.look_for_recovery();
        (desktop, line)
    }
}

type Shared<'a> = State<'a, Mutex<Desktop>>;

/// The desktop for a page's command: refused with `core-poisoned` once a
/// panic poisoned the lock, so that no command acts on a core it may have
/// left half changed, nor keeps, discards or removes its recovery copy
/// (#1154).
fn lock(state: &Mutex<Desktop>) -> Result<std::sync::MutexGuard<'_, Desktop>, String> {
    state.lock().map_err(|_| "core-poisoned".to_owned())
}

/// The extensions the open and save dialogs offer for a case (NC6). `sacm`
/// is first: the Windows save dialog adds it to a name typed without one,
/// and it is a new case's. `xmi` and `xml` stay, for the files named so
/// before.
pub const CASE_EXTENSIONS: [&str; 3] = ["sacm", "xmi", "xml"];

/// Starts the application with `args`. Returns the process's exit code.
pub fn run(args: Args) -> i32 {
    let (desktop, line) = Desktop::start(&args);
    if let Some(line) = &line {
        eprintln!("{line}");
    }
    // A smoke run fails when the file it names did not open.
    let smoke_code = if args.file.is_none() || desktop.initial_opened() {
        0
    } else {
        2
    };
    let smoke = args.smoke;
    // A command that panics is written to it (V16.3.4), outside the lock
    // the panic poisons.
    let security = desktop.security_log();
    // And one outside them: an `async` command, a thread of its own.
    security.hear_uncaught_panics();
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(desktop))
        .manage(CloseHold::default())
        .manage(opening::Cancels::default())
        // Off the main thread, in the order they arrive (RS4, P4).
        .invoke_handler(off_main::off_main_thread(
            tauri::generate_handler![
                commands::start,
                commands::agents::agents,
                commands::agents::agents_server,
                commands::agents::open_agent_file,
                commands::agents::agent_tools,
                commands::agents::connect_agent_tool,
                commands::agents::disconnect_agent_tool,
                commands::agents::open_address,
                commands::agents::open_product_address,
                commands::agents::set_agents,
                commands::agents::tell_agents,
                commands::agents::tell_agents_patterns,
                commands::agents::answer_agent,
                commands::agents::withdraw_agent_library,
                commands::agents::withdraw_agent_always,
                commands::agents::set_agent_findings_cap,
                commands::reviewing::review,
                commands::reviewing::rebase_next,
                commands::reviewing::settle_proposal,
                commands::reviewing::file_finding,
                commands::reviewing::edit_finding,
                commands::reviewing::resolve_finding,
                commands::reviewing::reopen_finding,
                commands::reviewing::confirm_finding,
                commands::reviewing::confirm_no_longer,
                commands::reviewing::confirm_together,
                commands::reviewing::take_back_finding,
                commands::reviewing::remove_finding,
                commands::reviewing::packet,
                commands::reviewing::mark_nothing_found,
                commands::reviewing::remove_mark,
                commands::reviewing::remove_assessment,
                commands::reviewing::ask_review,
                commands::reviewing::ask_challenge,
                commands::reviewing::file_challenge,
                commands::reviewing::resolve_challenge,
                commands::reviewing::record_challenge,
                commands::reviewing::record_refutation,
                commands::reviewing::withdraw_review_request,
                commands::reviewing::dismiss_review_request,
                commands::reviewing::start_proposal,
                commands::reviewing::open_proposal,
                commands::reviewing::close_proposal,
                commands::reviewing::accept_proposal,
                commands::reviewing::accept_pattern_proposal,
                commands::reviewing::open_proposed_pattern,
                commands::reviewing::accept_chain,
                commands::reviewing::accept_proposal_saving,
                commands::reviewing::accept_chain_saving,
                commands::reviewing::reject_proposal,
                commands::reviewing::set_proposal_why,
                commands::reviewing::reopen_proposal,
                commands::reviewing::remake_proposal,
                commands::reviewing::remove_proposal,
                commands::reviewing::proposing,
                commands::opening::initial_file,
                commands::opening::open,
                commands::opening::cancel_open,
                commands::opening::new_case,
                commands::opening::new_pattern,
                commands::opening::open_dialog,
                commands::opening::recent_files,
                commands::opening::open_recent,
                commands::opening::forget_recent,
                commands::patterns::pattern_library,
                commands::patterns::library_text,
                commands::patterns::add_pattern_folder,
                commands::patterns::remove_pattern_folder,
                commands::patterns::open_library_file,
                commands::patterns::pattern_summary,
                commands::opening::import_questions,
                commands::opening::import_gsn_metamodel,
                commands::showing::outline,
                commands::showing::overview,
                commands::showing::overview_pictures,
                commands::showing::legend,
                commands::showing::problems,
                commands::showing::find,
                commands::showing::connections,
                commands::showing::find_in_problems,
                commands::showing::packages,
                commands::saving::export_split_offer,
                commands::opening::close,
                commands::showing::diagram,
                commands::showing::element,
                commands::showing::relationship,
                commands::showing::module_line,
                commands::editing::add_choices,
                commands::editing::add,
                commands::editing::removal,
                commands::editing::remove,
                commands::editing::move_targets,
                commands::editing::move_node,
                commands::editing::module_targets,
                commands::editing::move_to_module,
                commands::saving::save_review,
                commands::saving::save_review_as,
                commands::saving::open_review_dialog,
                commands::changes::open_changes_dialog,
                commands::changes::open_changes_bytes,
                commands::changes::close_changes,
                commands::changes::change_impact,
                commands::changes::decide_change,
                commands::changes::undecide_change,
                commands::changes::accept_suggestion,
                commands::changes::dismiss_suggestion,
                commands::saving::open_review_bytes,
                commands::saving::review_beside,
                commands::saving::open_review_beside,
                commands::saving::save_review_markdown,
                commands::saving::save_findings,
                commands::saving::save_claims_evidence,
                commands::saving::export_svg,
                commands::saving::export_page,
                commands::editing::connect_targets,
                commands::editing::connect_node,
                commands::editing::connect_children,
                commands::editing::connect_child,
                commands::editing::set_undeveloped,
                commands::editing::set_uninstantiated,
                commands::editing::set_public,
                commands::texts::clear_away_text,
                commands::editing::set_supported_by_contract,
                commands::registers::add_term_context,
                commands::editing::repair_join,
                commands::editing::challenge_choices,
                commands::editing::challenge,
                commands::editing::defeat_choice,
                commands::editing::set_defeated,
                commands::editing::clear_declaration,
                commands::texts::untagged_texts,
                commands::texts::tag_untagged,
                commands::editing::move_to_line,
                commands::showing::show_package,
                commands::showing::show_architecture,
                commands::editing::acp_choices,
                commands::editing::multiplicity_choices,
                commands::editing::set_multiplicity,
                commands::editing::acp_node_refusal,
                commands::editing::add_acp,
                commands::editing::link_acp,
                commands::editing::acp_removal,
                commands::editing::remove_acp,
                commands::editing::line_removal,
                commands::editing::remove_line,
                commands::editing::renumber,
                commands::editing::fold_strategy,
                commands::editing::add_choice,
                commands::editing::remove_choice,
                commands::showing::glossary,
                commands::showing::evidence,
                commands::registers::set_evidence_location,
                commands::registers::set_evidence_artifact,
                commands::registers::citable_evidence,
                commands::registers::cite_evidence,
                commands::registers::stop_citing,
                commands::registers::case_inputs,
                commands::registers::set_covers,
                commands::registers::remove_resource,
                commands::registers::remove_artifact,
                commands::showing::cse,
                commands::showing::glossary_uses,
                commands::registers::add_term,
                commands::registers::set_term_text,
                commands::registers::set_term_categories,
                commands::registers::remove_term,
                commands::registers::add_glossary,
                commands::registers::set_glossary_name,
                commands::registers::add_category,
                commands::registers::set_category_name,
                commands::registers::remove_category,
                commands::modules::away_choices,
                commands::modules::add_away,
                commands::opening::linked_files,
                commands::opening::read_linked_file,
                commands::opening::link_file,
                commands::opening::link_failed,
                commands::modules::add_module_reference,
                commands::modules::add_module,
                commands::modules::add_module_inside,
                commands::modules::contract_participants,
                commands::modules::contract_table,
                commands::modules::add_contract_module,
                commands::modules::rename_module,
                commands::modules::set_case_name,
                commands::modules::set_package_description,
                commands::modules::remove_module,
                commands::patterns::remove_pattern,
                commands::showing::term_uses,
                commands::texts::set_text,
                commands::texts::set_statement_language,
                commands::texts::remove_statement_text,
                commands::texts::add_description,
                commands::texts::set_description_text,
                commands::texts::remove_description,
                commands::texts::edit_languages,
                commands::texts::choose_second_language,
                commands::texts::clear_second_language,
                commands::patterns::set_pattern_text,
                commands::patterns::declare_parameter,
                commands::patterns::pattern_form,
                commands::patterns::instantiate_form,
                commands::patterns::use_pattern,
                commands::patterns::pattern_preview,
                commands::patterns::pick_pattern_file,
                commands::editing::undo,
                commands::editing::redo,
                commands::showing::history,
                commands::saving::save,
                commands::saving::save_as,
                commands::opening::recovery_found,
                commands::opening::restore_recovery,
                commands::opening::discard_recovery,
                commands::opening::recovery_next,
                commands::opening::keep_recovery,
                commands::quit,
                commands::close_heard,
                commands::set_language,
                commands::read_in,
                commands::set_shared_leaves,
                commands::showing::guidelines,
                commands::set_style
            ],
            security,
        ))
        .on_window_event(|window, event| match event {
            // Changes that are not saved: the page asks first (S9).
            WindowEvent::CloseRequested { api, .. } => {
                let state = window.state::<Mutex<Desktop>>();
                if window.state::<CloseHold>().hold(close_wants_asking(&state)) {
                    api.prevent_close();
                    let _ = window.emit(CLOSE_REQUESTED, ());
                }
            }
            WindowEvent::Destroyed => window_destroyed(&window.state::<Mutex<Desktop>>()),
            _ => {}
        })
        .setup(move |app| {
            // The main window, made here rather than from the configuration
            // alone, so its webview has the guard (#1081, CS11).
            af_window::main_window(app, "af-desktop")?;
            // A smoke run leaves the user's recent files alone.
            if !smoke {
                if let Ok(directory) = app.path().app_config_dir() {
                    let state = app.state::<Mutex<Desktop>>();
                    if let Ok(mut desktop) = state.lock() {
                        desktop.load_recent(directory.join("recent.json"));
                        desktop.load_pattern_folders(directory.join("pattern-folders.json"));
                    }
                }
                // The security event log (SD13), in the data folder.
                if let Ok(directory) = app.path().app_data_dir() {
                    let state = app.state::<Mutex<Desktop>>();
                    if let Ok(desktop) = state.lock() {
                        desktop.keep_security_log_in(directory);
                    }
                }
            }
            if smoke {
                // The window exists by now: the shell has started.
                let window = app.get_webview_window("main").is_some();
                eprintln!("af-desktop smoke window={window}");
                // What the MCP dialog's setup would offer, as this
                // installation lays it out (#793).
                let server = this_agent_server(app.handle());
                eprintln!(
                    "{}",
                    af_connect::setup::smoke_line("af-desktop", server.as_ref())
                );
                app.handle().exit(if window { smoke_code } else { 3 });
            }
            Ok(())
        });
    #[cfg(target_os = "macos")]
    let builder = builder
        .menu(window::macos_menu)
        .on_menu_event(|app, event| window::on_menu(app, &event));
    let built = builder.build(tauri::generate_context!());
    let app = match built {
        Ok(app) => app,
        Err(error) => {
            eprintln!("af-desktop failed error={error}");
            return 1;
        }
    };
    app.run_return(|_, _| {})
}
