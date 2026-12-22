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
//! the application finds af-mcp, the bundle and the plugin (`agent_setup`),
//! which CI's package jobs check in the installed application.

pub mod address;
pub mod agent_setup;
pub mod guard;
pub mod library;
pub mod network;
pub mod opening;
pub mod recent;
pub mod recovery;
pub mod security_log;

use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use af_api::contract::{
    DiagnosticCounts, EditResult, FoundRecovery, ImportOpened, ImportRefusal, ImportResult,
    KeepResult, OpenResult, OpenedFile as Opened, RecoveryCopy, ReviewOpened, ReviewWrite,
    SaveResult, SvgExport, WriteResult,
};
use af_api::{Core, OpenWatch, Unwatched};
use af_files::Capped;
use af_layout::{FaceName, Fonts, Style};
use serde::Deserialize;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;

use agent_setup::{AgentFile, AgentServer, agent_server};
use library::{LibraryFolder, PatternFolders};
use recent::{RecentFile, RecentFiles};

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

/// What tells one content of a file from another: a hash of its bytes. It is
/// compared only within one run of the application.
fn digest(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

/// The file the open document was read from or last saved to.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FileOnDisk {
    path: PathBuf,
    /// What it held then, as `digest` tells it.
    content: u64,
}

pub use af_files::write_whole;

/// AF-SAVE-004: the file has changed on disk since it was read or saved.
const CHANGED_ON_DISK: &str = "AF-SAVE-004";
/// AF-SAVE-005: the system refused to write the file.
const NOT_WRITABLE: &str = "AF-SAVE-005";
/// AF-SAVE-006: the document changed while it was being saved.
const CHANGED_MEANWHILE: &str = "AF-SAVE-006";
/// AF-SAVE-007: the shell failed to answer, as the page names it when a
/// command fails (`useDocument.ts`).
const SHELL_FAILED: &str = "AF-SAVE-007";
/// AF-SAVE-014: saving on accept (SG9 of the agent save plan) found no file
/// to save the case to, where File ▸ Save would ask (S6, R6).
const NO_FILE_ON_ACCEPT: &str = "AF-SAVE-014";
/// AF-REPORT-015: saving on accept found another file where the review's
/// report goes beside the case, where File ▸ Save would ask (SG5).
const REPORT_PLACE_TAKEN_ON_ACCEPT: &str = "AF-REPORT-015";

/// AF-RECOVER-001: no recovery copy is there to restore.
const NOTHING_FOUND: &str = "AF-RECOVER-001";
/// AF-RECOVER-004: the system refused to write the recovery copy.
const RECOVER_NOT_WRITTEN: &str = "AF-RECOVER-004";

fn save_refused(code: &str) -> SaveResult {
    SaveResult::Refused {
        code: code.to_owned(),
        document: None,
    }
}

/// `saved`, the case's save, with how the review's save after it fared
/// (SG5 of the agent save plan). A case not saved is left as it is.
fn with_review(saved: SaveResult, review: SaveResult) -> SaveResult {
    match saved {
        SaveResult::Saved {
            revision,
            name,
            relinked,
            ..
        } => SaveResult::Saved {
            revision,
            name,
            relinked,
            review: Some(Box::new(review)),
        },
        other => other,
    }
}

/// Where File ▸ Save writes the review's report once the case is saved
/// (SG5 of the agent save plan).
#[derive(Debug, PartialEq, Eq)]
pub enum ReviewTarget {
    /// Written there, without asking.
    Write(PathBuf),
    /// Asked where first, starting there: a file is there that is not the
    /// review's report, as Save Review asks (RR7).
    Ask(PathBuf),
}

/// File ▸ Save of the case, and then of its review (SG5 of the agent save
/// plan), as far as the desktop goes without the user.
#[derive(Debug)]
pub enum SavedThenReview {
    /// Done: the case's save, with the review's in it when it had one.
    Done(SaveResult),
    /// The case is saved; where its review goes is asked first, from
    /// `start`, then saved at `review_revision` with the case at
    /// `revision`.
    Ask {
        saved: SaveResult,
        start: PathBuf,
        revision: u32,
        review_revision: u32,
    },
}

/// What the window's commands share: the core, the file named on the
/// command line until the page has taken it, the file the open document is
/// saved to, and the recent files.
pub struct Desktop {
    core: Core,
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
    /// The copy found is the file's own, there but not read just now (held
    /// by another program): held as found, untouched, neither restored nor
    /// discarded (#1116).
    found_unread: bool,
    /// Where the copy found is when it is one set aside beside the file by
    /// an earlier session (#1062), offered after the file's own (#1088);
    /// `None` for the file's own copy.
    found_at: Option<PathBuf>,
    /// The copies set aside beside the file by earlier sessions, newest
    /// first, still to be offered once the copy found is answered (#1088).
    earlier: Vec<PathBuf>,
    /// The file `earlier` and `found_at` are beside: a save to another
    /// file neither offers them as its own nor puts one back beside it.
    earlier_of: Option<PathBuf>,
    /// A keep set another session's copy aside (#1062) and then could not
    /// write its own: the next keep that writes says the setting aside
    /// (#1088).
    set_aside_unsaid: bool,
    /// The copy restored was of other content than the file holds (R6):
    /// File ▸ Save is Save As… until the case is saved.
    save_as_only: bool,
    /// The window has ended: no copy is kept after it.
    ended: bool,
    /// The user chose to close the window when the page asked (`quit`).
    quit_chosen: bool,
    /// The review report the review was opened from or last saved to, which
    /// Save Review writes (RR7); `None` until there is one.
    review_file: Option<PathBuf>,
    /// The copy beside `file` was there before this session saved to it:
    /// that file's own unsaved work (#1062), which no save, close or keep
    /// of this case removes or writes over: the first keep of this
    /// session's copy there sets it aside. Until this session keeps a copy
    /// there itself.
    foreign_copy: bool,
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
            initial,
            initial_path,
            file,
            recent: RecentFiles::default(),
            patterns: PatternFolders::default(),
            found: None,
            found_said: None,
            found_unread: false,
            found_at: None,
            earlier: Vec::new(),
            earlier_of: None,
            set_aside_unsaid: false,
            save_as_only: false,
            ended: false,
            quit_chosen: false,
            review_file: None,
            foreign_copy: false,
            unplaced_name: None,
            agents: link::AgentLink::new(),
            security: security_log::SecurityLog::default(),
        };
        desktop.look_for_recovery();
        (desktop, line)
    }

    /// Looks for a recovery copy of the file just opened, when it opened: one
    /// the core reads is offered, one it does not is set aside (R7), and one
    /// held by another program for a moment is said and held as found, never
    /// written over or removed in this session (#1116).
    fn look_for_recovery(&mut self) {
        self.found = None;
        self.found_said = None;
        self.found_unread = false;
        self.found_at = None;
        self.earlier = Vec::new();
        self.earlier_of = None;
        self.set_aside_unsaid = false;
        let Some(path) = self.file.as_ref().map(|file| file.path.clone()) else {
            return;
        };
        // Offered after the file's own copy, one at a time (#1088).
        self.earlier = recovery::earlier_copies(&path);
        self.earlier_of = Some(path.clone());
        let (said, bytes) = match recovery::find(&path) {
            recovery::Reading::Gone => return,
            // There, held by another program for a moment: said, and held as
            // found, so that nothing this session does writes over it or
            // removes it; read when the file is next opened (#1116).
            recovery::Reading::NotRead => {
                self.found = Some(Vec::new());
                self.found_unread = true;
                self.found_said = Some(FoundRecovery::Unreadable {
                    code: af_api::RECOVER_NOT_READ.to_owned(),
                });
                return;
            }
            // Never to be read: set aside, as the core's refusal is (R7).
            recovery::Reading::Unreadable => (
                FoundRecovery::Unreadable {
                    code: af_api::RECOVER_NOT_READABLE.to_owned(),
                },
                Vec::new(),
            ),
            recovery::Reading::Read(Capped::Bytes(bytes)) => {
                (self.core.read_recovery(&bytes), bytes)
            }
            // Set aside unread, as the core refuses a copy that large.
            recovery::Reading::Read(Capped::TooLarge(_)) => (
                FoundRecovery::Unreadable {
                    code: af_api::RECOVER_TOO_LARGE.to_owned(),
                },
                Vec::new(),
            ),
        };
        match said {
            FoundRecovery::Found { .. } => self.found = Some(bytes),
            FoundRecovery::Unreadable { .. } => {
                // A copy that could not be set aside stays where it is, held
                // as found: nothing is written over it or removes it, and it
                // cannot be restored (R7).
                if recovery::set_aside(&path, recent::now()).is_none() {
                    self.found = Some(bytes);
                }
            }
        }
        self.found_said = Some(said);
    }

    /// The open file is given up by the user's choice (Close, opening
    /// another, the window's end): its recovery copy goes, unless it is one
    /// found on open and not yet decided on (R3, R5).
    fn give_up_recovery(&mut self) {
        if self.found.take().is_none()
            && !self.foreign_copy
            && let Some(file) = &self.file
        {
            recovery::remove(&file.path);
        }
        self.foreign_copy = false;
        self.found_said = None;
        self.found_unread = false;
        self.found_at = None;
        self.earlier = Vec::new();
        self.earlier_of = None;
        self.set_aside_unsaid = false;
        self.save_as_only = false;
    }

    /// What the page is told of a recovery copy of the file just opened:
    /// one to offer, until it is restored or discarded, or one set aside,
    /// once. One set aside by an earlier session is the page's to ask for
    /// with `recovery_next`, which says it is one (#1088).
    pub fn recovery_found(&mut self) -> Option<FoundRecovery> {
        if self.found_at.is_some() {
            return None;
        }
        match &self.found_said {
            Some(FoundRecovery::Unreadable { .. }) => self.found_said.take(),
            said => said.clone(),
        }
    }

    /// Whether the open file is the one the copies set aside are beside.
    fn beside_earlier(&self) -> bool {
        self.file.as_ref().map(|file| &file.path) == self.earlier_of.as_ref()
    }

    /// Restores the recovery copy found on open, as one command undo takes
    /// back. A copy of other content than the file holds makes File ▸ Save
    /// Save As… (R6).
    pub fn restore_recovery(&mut self) -> EditResult {
        // Nothing of one not read is there to restore (#1116).
        let Some(bytes) = self.found.as_ref().filter(|_| !self.found_unread) else {
            return EditResult::Refused {
                code: NOTHING_FOUND.to_owned(),
            };
        };
        let result = self.core.restore(bytes);
        if result == EditResult::Unchanged {
            // The copy holds what the file holds: nothing to keep it for.
            self.discard_recovery();
        } else if !matches!(result, EditResult::Refused { .. }) {
            if matches!(
                self.found_said,
                Some(FoundRecovery::Found {
                    base_matches: false,
                    ..
                })
            ) {
                self.save_as_only = true;
            }
            // The copy is the session's now: the next one is written over it.
            // One set aside is put back as the file's copy for that, and
            // stays where it is when it cannot be (#1088).
            // Beside another file since (a Save As…), it stays where it
            // is, that file's, offered when it is opened again.
            let beside = self.beside_earlier();
            if let (Some(aside), Some(file), true) = (self.found_at.take(), &self.file, beside) {
                recovery::put_back(&file.path, &aside);
            }
            self.found = None;
            self.found_said = None;
            // The others set aside stay beside the file, offered when it is
            // opened again: restoring one over this would leave this one in
            // Undo alone (#1088).
            self.earlier = Vec::new();
        }
        result
    }

    /// Discards the recovery copy found on open: the only way one is deleted.
    /// Not one held as found unread (#1116): nothing of it was shown to be
    /// discarded.
    pub fn discard_recovery(&mut self) {
        if self.found_unread {
            return;
        }
        if self.found.take().is_some() {
            match (self.found_at.take(), &self.file) {
                // The copy shown, beside whichever file it is.
                (Some(aside), _) => recovery::remove_earlier(&aside),
                (None, Some(file)) => recovery::remove(&file.path),
                (None, None) => {}
            }
        }
        self.found_at = None;
        self.found_said = None;
    }

    /// The next copy an earlier session set aside beside the file (#1062),
    /// newest first, offered as the copy found once the one before it is
    /// answered (#1088): the same one again while it is undecided (a page
    /// loaded again asks anew); `None` while the file's own copy is
    /// undecided, once one is restored, when none is left, or once the case
    /// is saved to another file. One the core cannot read is set aside as
    /// unreadable (R7) and said, once, as one no read will read is; one
    /// that is there but held by another program for a moment is said, and
    /// left to be offered when the file is next opened; only one gone since
    /// the file opened is passed unsaid (#1106).
    pub fn recovery_next(&mut self) -> Option<FoundRecovery> {
        if self.found.is_some() {
            return if self.found_at.is_some() {
                self.found_said.clone()
            } else {
                None
            };
        }
        if !self.beside_earlier() {
            return None;
        }
        let path = self.file.as_ref()?.path.clone();
        while !self.earlier.is_empty() {
            let aside = self.earlier.remove(0);
            let said = match recovery::read_earlier(&aside) {
                // Gone since the file opened: nothing to offer.
                recovery::Reading::Gone => continue,
                // There, but not read just now: said, and left where it is,
                // offered again when the file is next opened (#1106).
                recovery::Reading::NotRead => {
                    return Some(FoundRecovery::Unreadable {
                        code: af_api::RECOVER_NOT_READ.to_owned(),
                    });
                }
                recovery::Reading::Read(Capped::Bytes(bytes)) => {
                    let said = self.core.read_recovery(&bytes);
                    if matches!(said, FoundRecovery::Found { .. }) {
                        self.found = Some(bytes);
                        self.found_at = Some(aside);
                        self.found_said = Some(said.clone());
                        return Some(said);
                    }
                    said
                }
                recovery::Reading::Read(Capped::TooLarge(_)) => FoundRecovery::Unreadable {
                    code: af_api::RECOVER_TOO_LARGE.to_owned(),
                },
                // Never to be read: set aside as unreadable (R7).
                recovery::Reading::Unreadable => FoundRecovery::Unreadable {
                    code: af_api::RECOVER_NOT_READABLE.to_owned(),
                },
            };
            // One that cannot be moved stays where it is, said again when
            // the file is next opened.
            let _ = recovery::set_aside_unreadable(&path, &aside, recent::now());
            return Some(said);
        }
        None
    }

    /// Keeps a recovery copy of the document at `revision`, or removes it
    /// when the document is in its saved state (R2, R3). Nothing is done for
    /// a revision that is not current, while a copy found is undecided, for
    /// a file without a path, or after the window has ended.
    pub fn keep_recovery(&mut self, revision: u32) -> KeepResult {
        let Some(path) = self.file.as_ref().map(|file| file.path.clone()) else {
            return KeepResult::Skipped;
        };
        // The file's own copy held unread is no copy decided on: this
        // session is kept against a crash all the same, once it is set
        // aside (#1116).
        if self.ended
            || (self.found.is_some() && !self.found_unread)
            || revision != self.core.revision()
        {
            return KeepResult::Skipped;
        }
        match self
            .core
            .recovery_copy(&file_name(&path), recent::now() as f64)
        {
            RecoveryCopy::Keep { copy, .. } => {
                if self.found_unread
                    && let Some(refused) = self.set_aside_held(&path)
                {
                    return refused;
                }
                // A copy another session left beside the file this one was
                // saved to is that file's own unsaved work (#1062): set
                // aside whole before this session's is kept there, never
                // written over. One that cannot be set aside keeps this
                // copy out. Set aside, it stays so though this copy then
                // fails to be written: the next keep writes it.
                let theirs = self.foreign_copy
                    && recovery::copy_path(&path).is_some_and(|copy| copy.exists());
                if theirs {
                    if recovery::set_aside_earlier(&path, recent::now()).is_none() {
                        return KeepResult::Refused {
                            code: RECOVER_NOT_WRITTEN.to_owned(),
                        };
                    }
                    self.set_aside_unsaid = true;
                }
                match recovery::keep(&path, copy.as_bytes()) {
                    Ok(()) => {
                        self.foreign_copy = false;
                        // The status says so, though a keep between failed
                        // to write this one (#1088).
                        if std::mem::take(&mut self.set_aside_unsaid) {
                            KeepResult::SetAside
                        } else {
                            KeepResult::Kept
                        }
                    }
                    Err(_) => KeepResult::Refused {
                        code: RECOVER_NOT_WRITTEN.to_owned(),
                    },
                }
            }
            // Nothing to keep; the copy held is no copy of this session's
            // to remove (#1116).
            RecoveryCopy::Remove { .. } if self.found_unread => KeepResult::Skipped,
            RecoveryCopy::Remove { .. } => {
                if !self.foreign_copy {
                    recovery::remove(&path);
                }
                KeepResult::Removed
            }
            RecoveryCopy::Refused { code } => KeepResult::Refused { code },
        }
    }

    /// Tries again to read the file's own copy held unread since the file
    /// opened (#1116): still held, the keep is not made, and says so
    /// (AF-RECOVER-009); read now, or never to be, it is set aside whole as
    /// an earlier session's (#1088), offered at the next open and said with
    /// the keep that follows; gone, nothing is left to protect. `None` once
    /// the keep may go on.
    fn set_aside_held(&mut self, path: &Path) -> Option<KeepResult> {
        match recovery::find(path) {
            recovery::Reading::NotRead => {
                return Some(KeepResult::Refused {
                    code: af_api::RECOVER_HELD.to_owned(),
                });
            }
            recovery::Reading::Gone => {}
            recovery::Reading::Read(_) | recovery::Reading::Unreadable => {
                if recovery::set_aside_earlier(path, recent::now()).is_none() {
                    return Some(KeepResult::Refused {
                        code: RECOVER_NOT_WRITTEN.to_owned(),
                    });
                }
                self.set_aside_unsaid = true;
            }
        }
        self.let_go_of_held();
        None
    }

    /// The file's own copy held unread is this session's no more (#1116):
    /// set aside, gone, or the case saved to another file, whose copy it
    /// is not.
    fn let_go_of_held(&mut self) {
        if std::mem::take(&mut self.found_unread) {
            self.found = None;
            self.found_said = None;
        }
    }

    /// The page asked about the changes not saved, and the user chose to
    /// close the window (`quit`).
    pub fn choose_quit(&mut self) {
        self.quit_chosen = true;
    }

    /// The window has ended. Its copy goes when the user chose that: there
    /// were no changes not saved and no review findings, or the page asked
    /// and the user chose to close (R3, FI12). A close the page did not ask
    /// about (it had stopped, so the second close was not held) leaves the
    /// copy, as a crash does. No copy is kept after.
    pub fn end(&mut self) {
        if self.quit_chosen || (!self.is_modified() && !self.is_review_modified()) {
            self.give_up_recovery();
        }
        self.ended = true;
    }

    /// Reads the recent files kept in `store`, and puts the file named on the
    /// command line first if it opened.
    pub fn load_recent(&mut self, store: PathBuf) {
        self.recent = RecentFiles::load(store);
        if let Some((path, result)) = self.initial_path.take() {
            self.recent.record(&path, &result, recent::now());
        }
    }

    /// The files the open case cites by `href`, each with the path it
    /// names from the case's folder (modular-files plan SF2); none for a
    /// case with no folder, which the user picks instead.
    pub fn linked_files(&self) -> Vec<af_api::contract::LinkedFile> {
        let folder = self.file.as_ref().and_then(|file| file.path.parent());
        let mut files = self.core.linked_files();
        if let Some(folder) = folder {
            for file in &mut files {
                file.path = af_api::linked_path(folder, &file.document)
                    .map(|path| path.display().to_string());
            }
        }
        files
    }

    /// Reads the file the open case cites as `document` from the case's
    /// folder and hands it to the core (SF2): asked only once the user has
    /// chosen to read it. One that is not there, or cannot be read, is
    /// recorded as not read, with the code of why.
    pub fn read_linked_file(&mut self, document: &str) -> af_api::contract::LinkResult {
        use af_api::contract::{self, LinkResult};
        let refused = |code: &str| LinkResult::Refused {
            code: code.to_owned(),
            cause: None,
        };
        // Only a file the case itself cites, by a reference read from the
        // file: the page chooses among them, and names no path (TM2).
        let cited = self
            .core
            .linked_files()
            .iter()
            .any(|file| file.document == document);
        if !cited {
            return refused(contract::LINKED_NOT_CITED);
        }
        let Some(folder) = self.file.as_ref().and_then(|file| file.path.parent()) else {
            return refused(contract::LINKED_NO_FOLDER);
        };
        let Some(path) = af_api::linked_path(folder, document) else {
            return refused(contract::LINKED_NOT_RELATIVE);
        };
        // The case's own file is never read beside it as another (#970).
        let own = self.file.as_ref().and_then(|file| resolved(&file.path));
        if own.is_some() && resolved(&path) == own {
            self.core.link_failed(document, contract::LINKED_OWN_FILE);
            return refused(contract::LINKED_OWN_FILE);
        }
        let code = match read_case(&path) {
            Ok(Capped::Bytes(bytes)) => return self.core.link_file(document, &bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => contract::LINKED_MISSING,
            Ok(Capped::TooLarge(_)) | Err(_) => contract::LINKED_UNREADABLE,
        };
        self.core.link_failed(document, code);
        refused(code)
    }

    /// Reads the file at `path` and opens it. A file that opens becomes the
    /// most recent one.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file cannot be read.
    pub fn open_path(&mut self, path: &Path) -> Result<Opened, String> {
        self.open_path_watched(path, &mut Unwatched)
    }

    /// [`Desktop::open_path`] in its phases, each told to `watch`, which
    /// may cancel it (RS8, RS9): the diagram is laid out as its last phase.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file cannot be read.
    pub fn open_path_watched(
        &mut self,
        path: &Path,
        watch: &mut dyn OpenWatch,
    ) -> Result<Opened, String> {
        let read = read_case(path).map_err(|_| "file-unreadable".to_owned())?;
        Ok(self.open_read(path, read, watch))
    }

    /// Opens what was read from `path`: refused as libSACM refuses a file
    /// over its size limit when it was larger than that (SD14). A file that
    /// opens becomes the most recent one, and the one Save writes; a file
    /// refused, or an open cancelled, is neither.
    fn open_read(&mut self, path: &Path, read: Capped, watch: &mut dyn OpenWatch) -> Opened {
        self.give_up_recovery();
        let (result, content) = match read {
            Capped::Bytes(bytes) => (self.core.open_watched(&bytes, watch), digest(&bytes)),
            Capped::TooLarge(length) => (self.core.open_too_large(length), 0),
        };
        self.recent.record(path, &result, recent::now());
        self.review_file = None;
        self.unplaced_name = None;
        self.agents_case_changed();
        self.file = matches!(result, OpenResult::Opened { .. }).then(|| FileOnDisk {
            path: path.to_owned(),
            content,
        });
        self.look_for_recovery();
        Opened {
            name: file_name(path),
            result,
        }
    }

    /// Opens bytes the page read itself (a drop): there is no path to save
    /// to, so Save is Save As… (S6).
    pub fn open_unplaced(&mut self, bytes: &[u8]) -> OpenResult {
        self.open_unplaced_named(bytes, None)
    }

    /// [`Desktop::open_unplaced`], the case named `name`, as the page read
    /// it: the name an agent's answers give it.
    pub fn open_unplaced_named(&mut self, bytes: &[u8], name: Option<String>) -> OpenResult {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = name;
        self.agents_case_changed();
        self.core.open(bytes)
    }

    /// [`Desktop::open_unplaced_named`] in its phases, each told to
    /// `watch`, which may cancel it (RS8, RS9): the diagram is laid out as
    /// its last phase.
    pub fn open_unplaced_watched(
        &mut self,
        bytes: &[u8],
        name: Option<String>,
        watch: &mut dyn OpenWatch,
    ) -> OpenResult {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = name;
        self.agents_case_changed();
        self.core.open_watched(bytes, watch)
    }

    /// Opens a new case (W51) as a drop opens: with no path, so Save is
    /// Save As… (S6), and named `name`, the name the page gives it, which
    /// the save dialog starts with and an agent's answers give the case.
    /// `case_name` and `package_name` are the interface's words for its
    /// packages.
    pub fn new_case(&mut self, name: String, case_name: &str, package_name: &str) -> OpenResult {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = Some(name);
        self.agents_case_changed();
        self.core.new_case(case_name, package_name)
    }

    /// Opens a new pattern (W64) as a new case opens (NC3): with no path,
    /// named `name`. `pattern_name` and `package_name` are the interface's
    /// words; `identifier` and `version` the user's.
    pub fn new_pattern(
        &mut self,
        name: String,
        pattern_name: &str,
        package_name: &str,
        identifier: &str,
        version: &str,
    ) -> OpenResult {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = Some(name);
        self.agents_case_changed();
        self.core
            .new_pattern(pattern_name, package_name, identifier, version)
    }

    /// Opens the new pattern the accepted proposal `id` holds (TP18 b; T8)
    /// in place of the case, as a new pattern opens (NC3): with no path,
    /// named `name`, its changes not saved until the user saves it where
    /// they choose.
    pub fn open_proposed_pattern(&mut self, name: String, id: &str) -> OpenResult {
        // Refused with the case left open: nothing of it is given up.
        if self.core.accepted_pattern(id).is_none() {
            return self.core.open_proposed_pattern(id);
        }
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = Some(name);
        self.agents_case_changed();
        self.core.open_proposed_pattern(id)
    }

    /// Closes what is open: nothing to save after.
    pub fn close(&mut self) {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = None;
        self.agents_case_changed();
        self.core.close();
    }

    /// Where File ▸ Import GSN Metamodel File… first offers to write the
    /// case made of the file open read-only (GF-2): beside it, named as
    /// [`af_api::gsn_metamodel::import_name`] names it. `None` for a file
    /// with no path (a drop): the dialog starts with the page's name.
    pub fn import_start(&self) -> Option<PathBuf> {
        let file = self.file.as_ref()?;
        let name = af_api::gsn_metamodel::import_name(&file_name(&file.path));
        Some(file.path.with_file_name(name))
    }

    /// Writes `made`, the case the import of the file open read-only gave
    /// before the save dialog was shown, to `path`, which the user chose in
    /// it, and opens it in place of that file (GF-2, GM5). Refused, with
    /// nothing written and the file left open, when:
    ///
    /// - the import no longer gives `made` (another file was opened
    ///   meanwhile, `AF-SAVE-006`), or refuses now;
    /// - `path` is the file imported, never written over
    ///   (`AF-IMPORT-009`);
    /// - the file cites others by a relative `href` and `path` is in
    ///   another folder, from which they would name other files or none
    ///   (`AF-IMPORT-010`), or `path` is one of those files (`AF-SAVE-010`,
    ///   SF5);
    /// - the system refuses to write it (`AF-SAVE-005`).
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file written cannot be read back to open.
    pub fn import_to(
        &mut self,
        path: &Path,
        made: &str,
        watch: &mut dyn OpenWatch,
    ) -> Result<ImportOpened, String> {
        use af_api::gsn_metamodel::{IMPORT_LINKED_ELSEWHERE, IMPORT_OVER_SOURCE};
        let refused = |code: &str, detail: Option<String>| ImportOpened::Refused {
            refusals: vec![ImportRefusal {
                code: code.to_owned(),
                element: String::new(),
                detail,
            }],
        };
        match self.core.import_gsn_metamodel() {
            ImportResult::Written { xmi } if xmi == made => {}
            ImportResult::Written { .. } => return Ok(refused(CHANGED_MEANWHILE, None)),
            ImportResult::Refused { refusals } => return Ok(ImportOpened::Refused { refusals }),
        }
        let source = self.file.as_ref().map(|file| file.path.clone());
        if source
            .as_deref()
            .is_some_and(|source| same_file(source, path))
        {
            return Ok(refused(IMPORT_OVER_SOURCE, None));
        }
        let old = source.as_deref().and_then(Path::parent);
        let moved = match (old, path.parent()) {
            (Some(old), Some(new)) => !same_file(old, new),
            _ => true,
        };
        let target = resolved(path);
        for part in af_api::href_documents(made) {
            // Absolute, or with a scheme, an `href` names the same file
            // from any folder.
            let Some(cited) = old.map_or_else(
                || af_api::linked_path(Path::new(""), &part),
                |old| af_api::linked_path(old, &part),
            ) else {
                continue;
            };
            if moved {
                return Ok(refused(IMPORT_LINKED_ELSEWHERE, Some(part)));
            }
            if target.is_some() && resolved(&cited) == target {
                return Ok(refused(af_api::SAVE_OVER_LINKED, Some(part)));
            }
        }
        if write_whole(path, made.as_bytes()).is_err() {
            return Ok(refused(NOT_WRITABLE, None));
        }
        let opened = self.open_path_watched(path, watch)?;
        Ok(ImportOpened::Imported { file: opened })
    }

    /// Where Save writes, or `None` when Save is Save As…: a file without a
    /// path (S6), or one a copy of other content was restored over (R6).
    pub fn save_path(&self) -> Option<&Path> {
        self.file
            .as_ref()
            .filter(|_| !self.save_as_only)
            .map(|file| file.path.as_path())
    }

    /// Whether the open document has changes that are not saved.
    pub fn is_modified(&self) -> bool {
        self.core.history().modified
    }

    /// Whether the review has changes not saved to a report (RR8).
    pub fn is_review_modified(&self) -> bool {
        self.core.history().review_modified
    }

    /// Where Save Review writes: the report the review was opened from or
    /// last saved to; `None` when Save Review is Save Review As… (RR7).
    pub fn review_path(&self) -> Option<&Path> {
        self.review_file.as_deref()
    }

    /// The report of the open case beside it, `<case>.review.<extension>`
    /// (RR7, RR9, RR10); `None` for a case with no path.
    pub fn beside(&self, extension: &str) -> Option<PathBuf> {
        self.file.as_ref().map(|file| {
            file.path
                .with_file_name(review_name(&file_name(&file.path), extension))
        })
    }

    /// The findings exported from the open case beside it,
    /// `<case>.findings.<extension>` (CR9 of the challenge round); `None`
    /// for a case with no path.
    /// The Claims and evidence CSV beside the open case (#1330), named as
    /// [`claims_evidence_name`] names it.
    pub fn claims_evidence_beside(&self) -> Option<PathBuf> {
        self.file.as_ref().map(|file| {
            file.path
                .with_file_name(claims_evidence_name(&file_name(&file.path)))
        })
    }

    pub fn findings_beside(&self, extension: &str) -> Option<PathBuf> {
        self.file.as_ref().map(|file| {
            file.path
                .with_file_name(findings_name(&file_name(&file.path), extension))
        })
    }

    /// Saves the review as a report to `path`, whole or not at all (RR7),
    /// at `saved_at` (milliseconds since 1970), as it was at `review_revision`
    /// with the case at `revision` when the page asked: a review that has
    /// changed since, or another case opened meanwhile, is not saved
    /// (AF-REPORT-009). The report saved to is the one Save Review writes
    /// from then on. With the case unchanged too, its copy goes (R3, RR8).
    pub fn save_review_to(
        &mut self,
        path: &Path,
        revision: u32,
        review_revision: u32,
        saved_at: f64,
    ) -> SaveResult {
        let history = self.core.history();
        if history.revision != revision || self.core.review_revision() != Some(review_revision) {
            return save_refused(af_api::REVIEW_CHANGED_MEANWHILE);
        }
        let case = self
            .file
            .as_ref()
            .map(|file| file_name(&file.path))
            .unwrap_or_default();
        // Its proposals made again on the case first (RS6).
        self.core.settle_proposals();
        let (review_revision, json) = match self.core.write_review(&case, saved_at) {
            ReviewWrite::Written {
                review_revision,
                json,
            } => (review_revision, json),
            ReviewWrite::Refused { code } => {
                return SaveResult::Refused {
                    code,
                    document: None,
                };
            }
        };
        if write_whole(path, json.as_bytes()).is_err() {
            return save_refused(NOT_WRITABLE);
        }
        if !self.core.mark_review_saved(review_revision, saved_at) {
            return save_refused(af_api::REVIEW_CHANGED_MEANWHILE);
        }
        self.review_file = Some(path.to_owned());
        // Not over a copy that is another file's own work (#1062): a Save
        // As… onto that file names it here.
        if self.found.is_none()
            && !self.foreign_copy
            && !self.is_modified()
            && let Some(file) = &self.file
        {
            recovery::remove(&file.path);
        }
        SaveResult::Saved {
            revision: review_revision,
            name: file_name(path),
            relinked: None,
            review: None,
        }
    }

    /// An agent's `save` (SG6 of the agent save plan), allowed by the user:
    /// as File ▸ Save does, the case to its file and then the review to its
    /// report, each only when it has changes not saved, with no dialog, at
    /// this computer's clock. The case's session is what is written, never
    /// a proposal open (PP3). `review_only` is `save_review` over the link
    /// (SG8). Where Save would ask, the agent is refused: a case only Save
    /// As… writes (no file, or a recovery copy restored over it, R6:
    /// AF-MCP-033) and a read-only GSN Metamodel file (AF-SAVE-013) are not
    /// written, though the review still is where it has a report; a review
    /// with nowhere to go (AF-MCP-033) or whose place beside the case is
    /// another file (AF-MCP-034, after the case is saved, as Save asks after
    /// it) is not. A file changed on disk is not written over (AF-SAVE-004),
    /// and then nothing is.
    pub fn agent_save(&mut self, review_only: bool) -> af_api::agents::SaveWritten {
        use af_api::agents::SaveWritten;
        // Unsaved as the agent is told (SG4): a new case, which no file
        // holds, is unsaved for it though it opens saved for the person.
        let told = self.core.save_state();
        let case_unsaved = !review_only && told.as_ref().is_some_and(|told| told.case_unsaved);
        let review_unsaved = told.as_ref().is_some_and(|told| told.review_unsaved);
        let mut written = SaveWritten::default();
        // The case, as File ▸ Save writes it: refused where Save would ask
        // (a file only Save As… writes, R6, S6) or never writes (a GSN
        // Metamodel file open read-only); the review is still written where
        // it has a place, as Save Review writes it, and the answer is the
        // case's refusal.
        let mut case_refused: Option<String> = None;
        if case_unsaved {
            if let Some(SaveResult::Refused { code, .. }) = self.refused_before_asking() {
                case_refused = Some(code);
            } else if let Some(path) = self.save_path().map(Path::to_path_buf) {
                match self.save_to(&path, self.core.revision(), false) {
                    SaveResult::Saved { name, .. } => written.case = Some(name),
                    // Not written: nor is the review, as File ▸ Save stops.
                    SaveResult::Refused { code, .. } => {
                        written.refused = Some(af_agent::Refusal::new(&code, Vec::new()));
                        return written;
                    }
                    _ => {
                        written.refused =
                            Some(af_agent::Refusal::new(CHANGED_MEANWHILE, Vec::new()));
                        return written;
                    }
                }
            } else {
                case_refused = Some(af_agent::codes::NO_FILE_TO_SAVE.to_owned());
            }
        }
        let mut review_refused: Option<String> = None;
        if review_unsaved {
            let target = match self.review_target(false) {
                Some(ReviewTarget::Write(report)) => Some(report),
                Some(ReviewTarget::Ask(_)) => {
                    review_refused = Some(af_agent::codes::REPORT_PLACE_TAKEN.to_owned());
                    None
                }
                // No case file to be beside: the report it was saved to, else
                // nowhere without a dialog.
                None => {
                    let report = self.review_file.clone();
                    if report.is_none() {
                        review_refused = Some(af_agent::codes::NO_FILE_TO_SAVE.to_owned());
                    }
                    report
                }
            };
            if let (Some(target), Some(review_revision)) = (target, self.core.review_revision()) {
                match self.save_review_to(
                    &target,
                    self.core.history().revision,
                    review_revision,
                    recent::now() as f64,
                ) {
                    SaveResult::Saved { name, .. } => written.review = Some(name),
                    SaveResult::Refused { code, .. } => review_refused = Some(code),
                    _ => review_refused = Some(af_api::REVIEW_CHANGED_MEANWHILE.to_owned()),
                }
            }
        }
        written.refused = case_refused
            .or(review_refused)
            .map(|code| af_agent::Refusal::new(&code, Vec::new()));
        written
    }

    /// Save on accept (SG9 of the agent save plan): after an accept the
    /// core applied, File ▸ Save of the case and then its review as SG5
    /// has it, with no dialog, in the same call to the commands' thread,
    /// so nothing is taken between them; the case at the revision the
    /// accept made (SG10). `None` when `accepted` was not applied: nothing
    /// is saved. Where Save would ask, nothing is asked and that file is
    /// not written: a case only Save As… writes is not saved, nor its
    /// review: one with no file (AF-SAVE-014), or a recovery copy restored
    /// over a file another program changed since (R6), which is refused as
    /// a file changed on disk is (AF-SAVE-004); a review whose place beside the case is another
    /// file is not, the case saved (AF-REPORT-015). A file open read-only
    /// is refused as Save refuses it (AF-SAVE-013). A save refused never
    /// undoes the accept.
    pub fn save_after_accept(&mut self, accepted: &EditResult) -> Option<SaveResult> {
        if !matches!(accepted, EditResult::Applied { .. }) {
            return None;
        }
        if let Some(refused) = self.refused_before_asking() {
            return Some(refused);
        }
        let Some(path) = self.save_path().map(Path::to_path_buf) else {
            // A file is there, but it changed since the copy restored was
            // kept (R6): not "no file".
            let code = if self.file.is_some() && self.save_as_only {
                CHANGED_ON_DISK
            } else {
                NO_FILE_ON_ACCEPT
            };
            return Some(save_refused(code));
        };
        let revision = self.core.revision();
        let review_revision = self.core.review_revision();
        Some(
            match self.save_with_review(&path, revision, false, review_revision) {
                SavedThenReview::Done(saved) => saved,
                SavedThenReview::Ask { saved, .. } => {
                    with_review(saved, save_refused(REPORT_PLACE_TAKEN_ON_ACCEPT))
                }
            },
        )
    }

    /// Where File ▸ Save writes the review once the case is saved (SG5 of
    /// the agent save plan); `None` when it writes none. `follows`: the case
    /// was saved to a file chosen in the save dialog (Save As…, or Save of a
    /// case with no path), and its report follows it beside the new file
    /// as `<case>.review.json` (RR7's default) when the review holds
    /// something, saved or not, or has changes not saved. Otherwise only a
    /// review with changes not saved (RR8) is written: to the report it was
    /// opened from or last saved to, else beside the case. One with nothing
    /// in it has changes only when it held something when last saved or
    /// opened, so it is written emptied, as the browser hands it over; one
    /// that never held anything makes no report. Beside the case, a file
    /// that is not the review's report is not written over unasked.
    pub fn review_target(&self, follows: bool) -> Option<ReviewTarget> {
        let beside = self.beside("json")?;
        let ours = self.review_file.as_deref() == Some(beside.as_path());
        let modified = self.is_review_modified();
        let holds = self.core.review_holds_something();
        if follows {
            if !modified && (ours || !holds) {
                return None;
            }
            // Saved, it is not asked about unasked: when another file is
            // beside the new one, nothing is written, and the old report,
            // the old case's, is no longer the review's link (I2): Save
            // asks, or writes beside the new case, once it changes.
            if !modified && !ours && beside.exists() {
                return None;
            }
        } else {
            if !modified {
                return None;
            }
            if let Some(report) = &self.review_file {
                return Some(ReviewTarget::Write(report.clone()));
            }
        }
        Some(if ours || !beside.exists() {
            ReviewTarget::Write(beside)
        } else {
            ReviewTarget::Ask(beside)
        })
    }

    /// File ▸ Save of the case to `path` (as [`Desktop::save_to`]), and
    /// then of its review where [`Desktop::review_target`] says, at
    /// `review_revision`, the review's revision on screen when the page
    /// asked; `None` saves the case alone (the closing question's Save, the
    /// review's having been answered). Each file is written whole or not at
    /// all, but the two are not one transaction: a review refused leaves
    /// the case saved, and the answer says both. Times are this
    /// computer's clock (`recent::now`).
    pub fn save_with_review(
        &mut self,
        path: &Path,
        revision: u32,
        chosen: bool,
        review_revision: Option<u32>,
    ) -> SavedThenReview {
        // The review on screen, judged before the case's save: a save to
        // another folder rewrites the case's references (SF8), a command
        // of its own, which may move the review's revision too.
        let shown = review_revision.map(|asked| self.core.review_revision() == Some(asked));
        // The review follows the case only to another file: Save As… to the
        // file it is in is a Save.
        let moves = self.file.as_ref().is_none_or(|file| file.path != path);
        let follows = chosen && moves;
        // A copy beside another file saved over is that file's own unsaved
        // work, not this session's (#1062): no save of this case removes it.
        let theirs = moves && recovery::copy_path(path).is_some_and(|copy| copy.exists());
        let saved = self.save_to(path, revision, chosen);
        // The case alone, from the closing question: the review was answered
        // there, saved or given up, so no copy keeps it (I3).
        if review_revision.is_none()
            && self.found.is_none()
            && !theirs
            && !self.foreign_copy
            && matches!(saved, SaveResult::Saved { .. })
        {
            recovery::remove(path);
        }
        let done = self.review_after_save(saved, follows, shown, review_revision);
        // The review still not saved after a save of the case from the
        // page (refused, cancelled to be asked, or failed): a copy of it
        // with the case as now saved is written at once beside the file
        // saved (R2), the same file or another, or the first of a new
        // case. One written before the save may hold an older case, which
        // restored would undo saved edits; without one, a crash before the
        // review is saved would lose its findings. When the new copy is not
        // written, the one from before the save goes, as for a save that
        // leaves nothing unsaved: it holds an older case (I3). Over another
        // file's own copy none is kept (#1062): the review stays unsaved
        // and shown, and the closing question asks about it. The closing
        // question's save keeps none: the review was answered there.
        let case_saved = match &done {
            SavedThenReview::Done(result) | SavedThenReview::Ask { saved: result, .. } => {
                matches!(result, SaveResult::Saved { .. })
            }
        };
        if case_saved
            && review_revision.is_some()
            && self.is_review_modified()
            && self.found.is_none()
            && !theirs
            && !self.foreign_copy
        {
            match self.keep_recovery(self.core.revision()) {
                KeepResult::Kept => {}
                // Written, and a setting aside still to say: the page's
                // next keep says it (#1088).
                KeepResult::SetAside => self.set_aside_unsaid = true,
                _ => recovery::remove(path),
            }
        }
        done
    }

    /// The review's half of [`Desktop::save_with_review`], after the case's
    /// save gave `saved`.
    fn review_after_save(
        &mut self,
        saved: SaveResult,
        follows: bool,
        shown: Option<bool>,
        review_revision: Option<u32>,
    ) -> SavedThenReview {
        let (
            SaveResult::Saved {
                revision: saved_revision,
                ..
            },
            Some(shown),
            Some(asked),
        ) = (&saved, shown, review_revision)
        else {
            return SavedThenReview::Done(saved);
        };
        let saved_revision = *saved_revision;
        let Some(target) = self.review_target(follows) else {
            return SavedThenReview::Done(saved);
        };
        // Changed since the page asked: refused as such (AF-REPORT-009),
        // with no dialog for a save that cannot be made. A saved review
        // following the case to a new file is never refused: nothing of it
        // is lost. Its old report stays on disk, no longer linked: Save asks,
        // or writes beside the new case, once it changes (I2).
        if !shown {
            if follows && !self.is_review_modified() {
                return SavedThenReview::Done(saved);
            }
            return SavedThenReview::Done(with_review(
                saved,
                save_refused(af_api::REVIEW_CHANGED_MEANWHILE),
            ));
        }
        let review_revision = self.core.review_revision().unwrap_or(asked);
        match target {
            ReviewTarget::Write(report) => {
                let review = self.save_review_to(
                    &report,
                    saved_revision,
                    review_revision,
                    recent::now() as f64,
                );
                SavedThenReview::Done(with_review(saved, review))
            }
            ReviewTarget::Ask(start) => SavedThenReview::Ask {
                saved,
                start,
                revision: saved_revision,
                review_revision,
            },
        }
    }

    /// Opens the review report at `path` in place of the review (RR6), at
    /// `at`. A report that opens is the one Save Review writes.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file cannot be read. A report larger than
    /// [`af_review::report::BYTES_MAX`] is refused unread (AF-REPORT-012,
    /// SD14).
    pub fn open_review_from(&mut self, path: &Path, at: f64) -> Result<ReviewOpened, String> {
        let read = af_files::read_capped(path, af_review::report::BYTES_MAX)
            .map_err(|_| "file-unreadable".to_owned())?;
        let opened = match read {
            Capped::Bytes(bytes) => self.core.open_review(&bytes, at),
            Capped::TooLarge(length) => {
                let refusal = af_review::report::too_large(length);
                ReviewOpened::Refused {
                    code: refusal.code.to_owned(),
                    arguments: refusal.arguments,
                }
            }
        };
        if matches!(opened, ReviewOpened::Opened { .. }) {
            self.review_file = Some(path.to_owned());
        }
        Ok(opened)
    }

    /// Why Save or Save As… is refused before the save dialog is opened:
    /// a file open read-only (GF-1) is never saved over, so the user is not
    /// asked where to save it (AF-SAVE-013, #1027), whatever the page has
    /// read of its history yet. `None` when the dialog may be opened.
    pub fn refused_before_asking(&self) -> Option<SaveResult> {
        self.core
            .history()
            .read_only
            .is_some()
            .then(|| save_refused(af_api::gsn_metamodel::SAVE_READ_ONLY))
    }

    /// Saves the open document, as it was at `revision` when the page asked,
    /// to `path`, whole or not at all (S4). A document that has changed
    /// since, or another file opened meanwhile, is not saved (AF-SAVE-006):
    /// what is written is what the user asked to save.
    ///
    /// `chosen` is whether the user chose `path` in the save dialog, which
    /// asks before it replaces a file. When not (File ▸ Save), the file is
    /// not overwritten if it holds something other than what it held when it
    /// was read or last written (S5). The file saved to is the one Save
    /// writes from then on, and the most recent file.
    ///
    /// Saved to another folder than the case's (module files plan SF8),
    /// each relative `href` is rewritten so that it names the same file
    /// from there, as one command undo takes back, and the answer lists
    /// them; one that cannot be (its file is not there now, or is on
    /// another drive) refuses the save, naming it, and nothing is written.
    /// A file the case cites is never written over (SF5).
    pub fn save_to(&mut self, path: &Path, revision: u32, chosen: bool) -> SaveResult {
        if revision != self.core.revision() {
            return save_refused(CHANGED_MEANWHILE);
        }
        let (mut revision, mut xmi) = match self.core.write() {
            WriteResult::Written { revision, xmi } => (revision, xmi),
            WriteResult::Refused { code } => {
                return SaveResult::Refused {
                    code,
                    document: None,
                };
            }
        };
        let relinked = match self.relinks(path, chosen, &xmi) {
            Ok(relinked) => relinked,
            Err((code, document)) => {
                return SaveResult::Refused {
                    code: code.to_owned(),
                    document: Some(document),
                };
            }
        };
        if let Some(document) = self.core.relink_blocked(&relinked) {
            return SaveResult::Refused {
                code: af_api::SAVE_LINKED_NOT_REWRITTEN.to_owned(),
                document: Some(document),
            };
        }
        if !relinked.is_empty() {
            (revision, xmi) = match self.core.write_relinked(&relinked) {
                WriteResult::Written { revision, xmi } => (revision, xmi),
                WriteResult::Refused { code } => {
                    return SaveResult::Refused {
                        code,
                        document: None,
                    };
                }
            };
        }
        if !chosen && self.changed_on_disk(path) {
            return save_refused(CHANGED_ON_DISK);
        }
        if write_whole(path, xmi.as_bytes()).is_err() {
            return save_refused(NOT_WRITABLE);
        }
        // When, by this computer's clock: what an agent is told (#1045).
        let at = recent::now() as f64;
        let marked = if relinked.is_empty() {
            self.core.mark_saved(revision, at)
        } else {
            self.core.mark_saved_relinked(revision, &relinked, at)
        };
        if !marked {
            return save_refused(CHANGED_MEANWHILE);
        }
        // The rewrite is a command of its own: the revision saved is its.
        let revision = self.core.revision();
        // The changes are in a file now: their copy goes (R3), unless the
        // review still has changes not saved (RR8), which it keeps until
        // they are. It is beside the file they were made on; a copy beside
        // the file saved to, when that is another, is that file's own
        // unsaved work: this save leaves it, and keeps no copy over it;
        // the page's next keep sets it aside first (#1062). Saved to another
        // file, the old file's copy goes whatever the review holds: that
        // file is not this case's any more, and a copy is kept beside the
        // new one (R2) while the review is not saved.
        let moved = self.file.as_ref().is_some_and(|file| file.path != path);
        let had_no_file = self.file.is_none();
        let theirs = self.file.as_ref().is_none_or(|file| file.path != path)
            && recovery::copy_path(path).is_some_and(|copy| copy.exists());
        if self.found.is_none()
            && !self.foreign_copy
            && (moved || !self.is_review_modified())
            && let Some(file) = &self.file
        {
            recovery::remove(&file.path);
        }
        if theirs {
            self.foreign_copy = true;
        } else if moved || self.file.is_none() {
            self.foreign_copy = false;
        }
        // A copy set aside beside the old file and not yet said is that
        // file's, offered when it is opened (I5): not said beside this one.
        if moved {
            self.set_aside_unsaid = false;
            // The old file's own copy held unread is that file's, there for
            // its next open: this case is kept beside the new one (#1116).
            self.let_go_of_held();
        }
        self.save_as_only = false;
        // In another folder, a relative reference names another file: the
        // linked files read from the old one are asked for again (SF2),
        // unless the save rewrote each to name the same file (SF8), and
        // the core keeps them under their new names.
        let folder = |file: &FileOnDisk| file.path.parent().map(Path::to_path_buf);
        if relinked.is_empty()
            && self.file.as_ref().and_then(folder) != path.parent().map(Path::to_path_buf)
        {
            self.core.forget_linked_files();
        }
        self.file = Some(FileOnDisk {
            path: path.to_owned(),
            content: digest(xmi.as_bytes()),
        });
        // Saved to another file, a report of the case where it was is not
        // this file's (I2): Save writes the review beside the new file, or
        // asks, from now on, unless that report is the one beside it. The
        // first save of a case with no file too: a report chosen for it
        // before (Save Review As…) was not beside any file of it, and the
        // report follows the case to its file, as RR11's Save As… does.
        if (moved || had_no_file) && self.review_file != self.beside("json") {
            self.review_file = None;
        }
        if let Some((nodes, edges)) = self.core.counts() {
            self.recent.record_counts(path, nodes, edges, recent::now());
        }
        SaveResult::Saved {
            revision,
            name: file_name(path),
            relinked: (!relinked.is_empty()).then_some(relinked),
            review: None,
        }
    }

    /// What a save of the case, written as `xmi`, to `path` rewrites of its
    /// relative `href`s (module files plan SF8): none in the case's own
    /// folder, or for a case with no folder, whose references name nothing
    /// on disk yet; otherwise each document part whose file, found from the
    /// case's folder, is named otherwise from the new one. Refused, with
    /// the document part, when its file is not there now (AF-SAVE-008),
    /// cannot be named from the new folder (AF-SAVE-009: another drive), or
    /// is the file chosen (AF-SAVE-010: a linked file is never written,
    /// SF5).
    fn relinks(
        &self,
        path: &Path,
        chosen: bool,
        xmi: &str,
    ) -> Result<Vec<af_api::contract::Relinked>, (&'static str, String)> {
        let Some(old) = self.file.as_ref().and_then(|file| file.path.parent()) else {
            return Ok(Vec::new());
        };
        let Some(new) = path.parent() else {
            return Ok(Vec::new());
        };
        let moved = !same_file(old, new);
        let parts = af_api::href_documents(xmi);
        // SF5: the file chosen is never one the case cites, unless it is
        // the case's own file, which a reference may name (#970).
        if chosen {
            let target = resolved(path);
            let own = self.file.as_ref().and_then(|file| resolved(&file.path));
            for part in &parts {
                let cited = af_api::linked_path(old, part).and_then(|at| resolved(&at));
                if target.is_some() && cited == target && cited != own {
                    return Err((af_api::SAVE_OVER_LINKED, part.clone()));
                }
            }
        }
        if !moved {
            return Ok(Vec::new());
        }
        let Ok(folder) = std::fs::canonicalize(new) else {
            return Ok(Vec::new());
        };
        let mut relinked = Vec::new();
        for part in parts {
            let Some(at) = af_api::linked_path(old, &part) else {
                // Absolute, or with a scheme: kept as it is.
                continue;
            };
            let Ok(file) = std::fs::canonicalize(&at) else {
                return Err((af_api::SAVE_LINKED_NOT_THERE, part));
            };
            let to = relative_from(&folder, &file)
                .and_then(|segments| af_api::uri_of(&segments))
                .ok_or_else(|| (af_api::SAVE_LINKED_NOT_NAMED, part.clone()))?;
            if to != part {
                relinked.push(af_api::contract::Relinked { from: part, to });
            }
        }
        Ok(relinked)
    }

    /// Whether the file at `path` holds something other than what the
    /// document was read from or last written as: another program has
    /// changed it (S5). What it holds is compared, not its time or length,
    /// so a change of the same length is seen and a file touched but not
    /// changed is not taken as changed. A file that is not there has nothing
    /// to lose; one that cannot be read cannot be written either, and the
    /// write is refused for it.
    ///
    /// A file larger than a case is read is not one the document was read
    /// from or written as (a save is read back under the same limit), so it
    /// has changed; it is not read to find out (SD14).
    fn changed_on_disk(&self, path: &Path) -> bool {
        let now = match read_case(path) {
            Ok(Capped::Bytes(now)) => now,
            Ok(Capped::TooLarge(_)) => return true,
            Err(_) => return false,
        };
        self.file
            .as_ref()
            .filter(|file| same_file(&file.path, path))
            .is_none_or(|file| digest(&now) != file.content)
    }

    /// Opens the recent file with this id. A file that is no longer there is
    /// taken off the list, and the answer is `None`; what is open stays open.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file is there but cannot be read (it is
    /// locked, or on a drive that is not connected): it stays on the list.
    pub fn open_recent(&mut self, id: &str) -> Result<Option<Opened>, String> {
        self.open_recent_watched(id, &mut Unwatched)
    }

    /// [`Desktop::open_recent`] in its phases, each told to `watch`, which
    /// may cancel it (RS8, RS9).
    ///
    /// # Errors
    ///
    /// `file-unreadable`, as [`Desktop::open_recent`].
    pub fn open_recent_watched(
        &mut self,
        id: &str,
        watch: &mut dyn OpenWatch,
    ) -> Result<Option<Opened>, String> {
        if !self.recent.files().iter().any(|file| file.id == id) {
            return Ok(None);
        }
        let path = Path::new(id);
        match read_case(path) {
            Ok(read) => Ok(Some(self.open_read(path, read, watch))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                self.recent.forget(id);
                Ok(None)
            }
            Err(_) => Err("file-unreadable".to_owned()),
        }
    }

    pub fn recent_files(&self) -> &[RecentFile] {
        self.recent.files()
    }

    /// Reads the folders of the pattern library kept in `store` (TP9).
    pub fn load_pattern_folders(&mut self, store: PathBuf) {
        self.patterns = PatternFolders::load(store);
    }

    /// The folders of the pattern library, in the order they were added.
    pub fn pattern_folders(&mut self) -> &mut PatternFolders {
        &mut self.patterns
    }

    /// Opens the file `id` of a folder of the pattern library (TP9), as a
    /// file chosen in the open dialog opens, or answers `None` when it is
    /// no file of a folder kept or is no longer there: nothing else is
    /// opened from the panel.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file is there but cannot be read.
    pub fn open_library_file_watched(
        &mut self,
        id: &str,
        watch: &mut dyn OpenWatch,
    ) -> Result<Option<Opened>, String> {
        let path = Path::new(id);
        if !self.patterns.holds(path) {
            return Ok(None);
        }
        match read_case(path) {
            Ok(read) => Ok(Some(self.open_read(path, read, watch))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err("file-unreadable".to_owned()),
        }
    }

    /// Whether the file named on the command line opened.
    pub fn initial_opened(&self) -> bool {
        matches!(
            self.initial,
            Some(Opened {
                result: OpenResult::Opened { .. },
                ..
            })
        )
    }
}

/// `path` with its links and `..` resolved, or, for a file not there yet,
/// its folder resolved and its name after it: where a write to `path` would
/// land. `None` when neither is there.
fn resolved(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok().or_else(|| {
        let folder = std::fs::canonicalize(path.parent()?).ok()?;
        Some(folder.join(path.file_name()?))
    })
}

/// The names on the way from the folder `folder` to the file `file`, both
/// resolved, `..` to go up (module files plan SF8). `None` when they share
/// no root (another drive) or a name is not text.
fn relative_from(folder: &Path, file: &Path) -> Option<Vec<String>> {
    use std::path::Component;
    let from: Vec<Component<'_>> = folder.components().collect();
    let to: Vec<Component<'_>> = file.components().collect();
    let rooted = |components: &[Component<'_>]| {
        components
            .iter()
            .take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
            .count()
    };
    let roots = rooted(&from);
    if roots == 0 || roots != rooted(&to) || from[..roots] != to[..roots] {
        return None;
    }
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut segments: Vec<String> = vec!["..".to_owned(); from.len() - shared];
    for component in &to[shared..] {
        segments.push(component.as_os_str().to_str()?.to_owned());
    }
    Some(segments)
}

/// Whether `a` and `b` name one file, whichever spelling of its path.
fn same_file(a: &Path, b: &Path) -> bool {
    a == b
        || matches!(
            (std::fs::canonicalize(a), std::fs::canonicalize(b)),
            (Ok(a), Ok(b)) if a == b
        )
}

type Shared<'a> = State<'a, Mutex<Desktop>>;

/// The desktop for a page's command: refused with `core-poisoned` once a
/// panic poisoned the lock, so that no command acts on a core it may have
/// left half changed, nor keeps, discards or removes its recovery copy
/// (#1154).
fn lock(state: &Mutex<Desktop>) -> Result<std::sync::MutexGuard<'_, Desktop>, String> {
    state.lock().map_err(|_| "core-poisoned".to_owned())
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

fn raw(request: &Request<'_>) -> Result<Vec<u8>, String> {
    match request.body() {
        InvokeBody::Raw(bytes) => Ok(bytes.clone()),
        InvokeBody::Json(_) => Err("body-not-bytes".to_owned()),
    }
}

fn header<'a>(request: &'a Request<'_>, name: &str) -> Option<&'a str> {
    request.headers().get(name)?.to_str().ok()
}

/// The page has loaded the fonts: they arrive as one body (see
/// [`unpack_fonts`]), with the interface language in a header.
#[tauri::command]
fn start(request: Request<'_>, state: Shared<'_>) -> Result<(), String> {
    let lengths = header(&request, "af-font-lengths").ok_or("font-lengths")?;
    let fonts = unpack_fonts(&raw(&request)?, lengths)?;
    let mut desktop = lock(&state)?;
    desktop.core.set_fonts(fonts);
    if let Some(language) = header(&request, "af-language") {
        desktop.core.set_language(language);
    }
    Ok(())
}

/// The file named on the command line, once: what the page shows first.
#[tauri::command]
fn initial_file(state: Shared<'_>) -> Result<Option<Opened>, String> {
    Ok(lock(&state)?.initial.take())
}

/// An open the page numbered `ticket`, watched: each phase sent to the
/// page, and the page's Cancel read (RS8, RS9). `name` is the file's.
fn watching<'a>(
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
fn open(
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
fn linked_files(state: Shared<'_>) -> Result<Vec<af_api::contract::LinkedFile>, String> {
    Ok(lock(&state)?.linked_files())
}

/// Reads the file the open case cites as `document` from the case's
/// folder, once the user has chosen to on the page (SF2), and hands its
/// bytes to the core, which holds it read-only.
#[tauri::command]
fn read_linked_file(
    document: String,
    state: Shared<'_>,
) -> Result<af_api::contract::LinkResult, String> {
    Ok(lock(&state)?.read_linked_file(&document))
}

/// Bytes the user picked or dropped on the page as the file the open case
/// cites as `document`: for a case with no folder (SF2, as the browser).
#[tauri::command]
fn link_file(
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
fn link_failed(document: String, code: String, state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?.core.link_failed(&document, &code))
}

/// The header the page names a linked file's document part in.
const LINKED_DOCUMENT_HEADER: &str = "x-linked-document";

/// The page cancels the open it numbered `ticket` (RS8): the open refuses
/// itself at its next phase, with AF-OPEN-004. Run on the main thread
/// (`off_main::ON_MAIN`), not behind the open on the commands' thread.
#[tauri::command]
fn cancel_open(ticket: String, cancels: State<'_, opening::Cancels>) {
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

/// The extensions the open and save dialogs offer for a case (NC6). `sacm`
/// is first: the Windows save dialog adds it to a name typed without one,
/// and it is a new case's. `xmi` and `xml` stay, for the files named so
/// before.
pub const CASE_EXTENSIONS: [&str; 3] = ["sacm", "xmi", "xml"];

/// Shows the system's open dialog and opens the file chosen, or answers
/// `None` when the dialog is cancelled. Not on the main thread: the dialog
/// blocks.
#[tauri::command]
async fn open_dialog(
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
fn recent_files(state: Shared<'_>) -> Result<Vec<RecentFile>, String> {
    Ok(lock(&state)?.recent_files().to_vec())
}

/// Opens a recent file, or answers `None` when it is no longer there: it is
/// then off the list.
#[tauri::command]
fn open_recent(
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

/// The folders of the pattern library, each with the files in it the panel
/// lists (TP9). `async`, and the files read on a blocking thread with the
/// lock let go: a slow or unreachable drive holds neither the core nor the
/// commands queued behind this one (`off_main`).
#[tauri::command]
async fn pattern_library(state: Shared<'_>) -> Result<Vec<LibraryFolder>, String> {
    let folders = lock(&state)?.pattern_folders().folders().to_vec();
    tauri::async_runtime::spawn_blocking(move || {
        folders.iter().map(|id| library::read_folder(id)).collect()
    })
    .await
    .map_err(|_| "core-poisoned".to_owned())
}

/// The text of a file of a library folder (TP9), which the page asks for
/// only when it has not read the file at its stamp: `None` when it is in no
/// folder kept or is gone, empty when it is too large or not UTF-8. Read as
/// `pattern_library` reads, off the commands' thread and with the lock let
/// go.
#[tauri::command]
async fn library_text(id: String, state: Shared<'_>) -> Result<Option<String>, String> {
    let folders = lock(&state)?.pattern_folders().folders().to_vec();
    tauri::async_runtime::spawn_blocking(move || library::text(&folders, &id))
        .await
        .map_err(|_| "core-poisoned".to_owned())
}

/// Patterns ▸ Add Folder… (TP9): the folder chosen in the system's folder
/// dialog kept in the library, or `None` when the dialog is cancelled. Not on
/// the main thread: the dialog blocks.
#[tauri::command]
async fn add_pattern_folder(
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
fn remove_pattern_folder(id: String, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.pattern_folders().remove(&id);
    Ok(())
}

/// Opens a pattern file of a library folder, or answers `None` when it is
/// not one or is no longer there.
#[tauri::command]
fn open_library_file(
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
fn pattern_summary(
    text: String,
    state: Shared<'_>,
) -> Result<af_api::contract::PatternSummaryResult, String> {
    Ok(lock(&state)?.core.pattern_summary(&text))
}

#[tauri::command]
fn forget_recent(id: String, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.recent.forget(&id);
    Ok(())
}

/// The problem list at the revision, or `None` when nothing is open.
#[tauri::command]
fn problems(state: Shared<'_>) -> Result<Option<af_api::contract::Problems>, String> {
    Ok(lock(&state)?.core.problems())
}

/// The legend of GSN's symbols and those the diagram shown draws (#1320).
#[tauri::command]
fn legend(state: Shared<'_>) -> Result<Option<af_api::contract::Legend>, String> {
    Ok(lock(&state)?.core.legend())
}

/// The Assurance Overview's figures (#1488).
#[tauri::command]
fn overview(state: Shared<'_>) -> Result<Option<af_api::contract::Overview>, String> {
    Ok(lock(&state)?.core.assurance_overview())
}

/// The overview's pictures of `ids`, modules' or nodes' (#1488).
#[tauri::command]
fn overview_pictures(
    state: Shared<'_>,
    ids: Vec<String>,
) -> Result<Option<Vec<af_api::contract::OverviewPicture>>, String> {
    Ok(lock(&state)?.core.overview_pictures(&ids))
}

#[tauri::command]
fn outline(state: Shared<'_>) -> Result<Option<af_api::contract::Outline>, String> {
    Ok(lock(&state)?.core.outline())
}

/// What the export dialog offers to split the diagram shown at (X2).
#[tauri::command]
fn export_split_offer(
    state: Shared<'_>,
    file: String,
) -> Result<Option<af_api::contract::ExportSplitOffer>, String> {
    Ok(lock(&state)?.core.export_split_offer(&file))
}

#[tauri::command]
fn packages(state: Shared<'_>) -> Result<Vec<af_api::contract::Package>, String> {
    Ok(lock(&state)?.core.packages())
}

/// File ▸ New case (W51): a case with no file yet, named `name`.
#[tauri::command]
fn new_case(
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
fn new_pattern(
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
fn close(app: tauri::AppHandle, state: Shared<'_>) -> Result<(), String> {
    telling_agents(&app, &state, Desktop::close)
}

/// The system's save dialog, starting at the file Save writes, or with
/// `name` when there is none; `None` when it is cancelled. The window is its
/// parent, so nothing else can be done in the window while it is open. It
/// blocks: not on the main thread.
fn choose_save_path(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    start: Option<PathBuf>,
    name: &str,
) -> Option<PathBuf> {
    choose_path(app, window, start, name, ("SACM", &CASE_EXTENSIONS))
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

/// The name of the open case's review report or its Markdown, by the
/// case's file name `case` (RR7): af-mcp names it the same way.
pub fn review_name(case: &str, extension: &str) -> String {
    af_review::report::name_beside(case, extension)
}

/// The findings exported from the case named `case` (CR9 of the challenge
/// round): its name without its SACM extension, then `.findings.` and
/// `extension`, as the page names them (`ui/src/review/reviewFile.ts`).
pub fn findings_name(case: &str, extension: &str) -> String {
    let beside = review_name(case, extension);
    let stem = beside
        .strip_suffix(&format!(".review.{extension}"))
        .unwrap_or(&beside);
    format!("{stem}.findings.{extension}")
}

/// The Claims and evidence CSV of the case named `case` (#1330): its name
/// without its SACM extension, then `.claims-and-evidence.csv`, as the page
/// names it (`ui/src/review/reviewFile.ts`).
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
async fn save(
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
/// plan): where the review goes asked, when [`Desktop::save_with_review`]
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
async fn save_review(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    revision: u32,
    review_revision: u32,
    at: f64,
    state: Shared<'_>,
) -> Result<SaveResult, String> {
    let known = lock(&state)?.review_path().map(Path::to_owned);
    let path = match known {
        Some(path) => path,
        None => {
            let beside = lock(&state)?.beside("json");
            match choose_path(&app, &window, beside, "review.json", ("Review", &["json"])) {
                Some(path) => path,
                None => return Ok(SaveResult::Cancelled),
            }
        }
    };
    Ok(lock(&state)?.save_review_to(&path, revision, review_revision, at))
}

/// File ▸ Save Review As…: to a report the user names, beside the case by
/// default (RR7).
#[tauri::command]
async fn save_review_as(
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
    Ok(lock(&state)?.save_review_to(&path, revision, review_revision, at))
}

/// File ▸ Open Review…: a report the user chooses, in place of the review
/// (RR6). `None` when the dialog is cancelled.
#[tauri::command]
async fn open_review_dialog(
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
fn open_review_bytes(request: Request<'_>, state: Shared<'_>) -> Result<ReviewOpened, String> {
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
fn review_beside(state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?
        .beside("json")
        .is_some_and(|path| path.is_file()))
}

/// Opens the report beside the open case, in place of the review (RR9).
#[tauri::command]
fn open_review_beside(at: f64, state: Shared<'_>) -> Result<Option<ReviewOpened>, String> {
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
async fn save_findings(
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
async fn save_claims_evidence(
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
async fn save_review_markdown(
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

/// File ▸ Export ▸ Diagram as SVG… (X1 of the diagram export plan): the
/// file `request` asks for, made by the core, to where the user chooses,
/// beside the case by default, whole or not at all (DX17).
#[tauri::command]
async fn export_svg(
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
async fn export_page(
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

/// What File ▸ Import GSN Metamodel File… shows first (GF-2): what refuses
/// the file open read-only, and its choices and away contexts.
#[tauri::command]
fn import_questions(state: Shared<'_>) -> Result<af_api::contract::ImportQuestions, String> {
    Ok(lock(&state)?.core.import_questions())
}

/// File ▸ Import GSN Metamodel File… (GF-2, GM5): the file open read-only
/// imported as a SACM 2.3 case, written to a new file the user names in the
/// save dialog, which starts beside it (`name` when it has no path), and
/// opened in place of it, as [`Desktop::import_to`] says. A refusal found
/// making the case is answered before the dialog opens.
#[tauri::command]
async fn import_gsn_metamodel(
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

/// File ▸ Save As… of the document at `revision`: to a file the user names
/// in the save dialog, and the review beside it as `<case>.review.json`
/// when it holds something (SG5 of the agent save plan), at
/// `review_revision`; `None` saves the case alone.
#[tauri::command]
async fn save_as(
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

/// The page has asked about the changes that are not saved, and the window
/// may close: it closes without asking again.
#[tauri::command]
fn quit(window: tauri::WebviewWindow, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.choose_quit();
    window.destroy().map_err(|_| "window-not-closed".to_owned())
}

/// The event the page hears when the window is to close with changes that
/// are not saved: it says it heard (`close_heard`), asks, and answers with
/// `quit` or not at all.
pub const CLOSE_REQUESTED: &str = "af-close-requested";

/// Whether the page heard the last close of the window that was held for
/// it. A page that has stopped (an error took it down, or it is reloading)
/// hears nothing, and would hold the window open for good: the next close
/// is then not held.
#[derive(Debug, Default)]
pub struct CloseHold {
    unheard: AtomicBool,
}

impl CloseHold {
    /// Whether to hold a close of the window, which has changes that are
    /// not saved when `modified`, for the page to ask about first (S9).
    pub fn hold(&self, modified: bool) -> bool {
        modified && !self.unheard.swap(true, Ordering::SeqCst)
    }

    /// The page heard the close held for it.
    pub fn heard(&self) {
        self.unheard.store(false, Ordering::SeqCst);
    }
}

/// Whether a close of the window is held for the page to decide (S9, RR8):
/// every close, but with the core poisoned. The page asks about changes not
/// saved, to the case or to the review's report, from the history read
/// after the commands on their way (`guardSettled` in `App.tsx`), and closes
/// at once when there are none. Neither the lock nor the case is read here:
/// an edit the main thread has queued may not hold the lock yet (P4), and
/// one the page has sent may not have arrived; the page knows both. The
/// main thread never waits for a command or an agent's call to close.
pub fn close_wants_asking(state: &Mutex<Desktop>) -> bool {
    !state.is_poisoned()
}

/// The window's end: the recovery copy goes if the user chose it (R3).
/// With the core poisoned, nothing is done: the copy kept before the panic
/// stays, offered when the file is next opened (#1154).
pub fn window_destroyed(state: &Mutex<Desktop>) {
    if let Ok(mut desktop) = state.lock() {
        desktop.end();
    }
}

/// The page heard the window's close, and asks about the changes.
#[tauri::command]
fn close_heard(hold: State<'_, CloseHold>) {
    hold.heard();
}

/// The id of the application's own Quit item (macOS).
const QUIT_ITEM: &str = "af-quit";

/// The application's menu on macOS: Tauri's default, but for Quit, which is
/// the application's own item. The system's Quit ends the process with no
/// close of the window, so changes that are not saved would be lost without
/// asking; this one closes the window as its close button does (S9).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn macos_menu<R: tauri::Runtime>(app: &tauri::AppHandle<R>) -> tauri::Result<Menu<R>> {
    let name = app.package_info().name.clone();
    let quit = MenuItem::with_id(
        app,
        QUIT_ITEM,
        format!("Quit {name}"),
        true,
        Some("CmdOrCtrl+Q"),
    )?;
    let application = Submenu::with_items(
        app,
        name,
        true,
        &[
            &PredefinedMenuItem::about(app, None, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[&PredefinedMenuItem::fullscreen(app, None)?],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    Menu::with_items(app, &[&application, &edit, &view, &window])
}

/// The application's own Quit: closes the window, which asks first about
/// changes that are not saved, and the application ends with it.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn on_menu<R: tauri::Runtime>(app: &tauri::AppHandle<R>, event: &MenuEvent) {
    if event.id() == QUIT_ITEM {
        match app.get_webview_window("main") {
            Some(window) => {
                let _ = window.close();
            }
            None => app.exit(0),
        }
    }
}

/// `DiagramAt` as JSON, written from the core's diagram without copying it.
#[tauri::command]
fn diagram(state: Shared<'_>) -> Result<Response, String> {
    let mut desktop = lock(&state)?;
    let json = match desktop.core.diagram_ref() {
        Some(at) => serde_json::to_string(&at),
        None => serde_json::to_string(&None::<()>),
    }
    .map_err(|_| "core-serialize".to_owned())?;
    Ok(Response::new(json))
}

#[tauri::command]
fn element(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ElementDetails>, String> {
    Ok(lock(&state)?.core.element(&id))
}

#[tauri::command]
fn relationship(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::RelationshipDetails>, String> {
    Ok(lock(&state)?.core.relationship(&id))
}

#[tauri::command]
fn add_choices(
    parent: Option<String>,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AddChoices>, String> {
    Ok(lock(&state)?.core.add_choices(parent.as_deref()))
}

#[tauri::command]
fn add(
    parent: Option<String>,
    kind: af_api::contract::ElementKind,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add(parent.as_deref(), kind, revision))
}

#[tauri::command]
fn multiplicity_choices(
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
fn set_multiplicity(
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
fn acp_choices(
    relationship: String,
    from: String,
    to: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AcpChoices>, String> {
    Ok(lock(&state)?.core.acp_choices(&relationship, &from, &to))
}

#[tauri::command]
fn acp_node_refusal(id: String, state: Shared<'_>) -> Result<Option<String>, String> {
    Ok(lock(&state)?.core.acp_node_refusal(&id))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn add_acp(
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
fn show_package(package: Option<String>, state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?.core.show_package(package.as_deref()))
}

#[tauri::command]
fn show_architecture(of: Option<String>, state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?.core.show_architecture(of.as_deref()))
}

#[tauri::command]
fn move_to_line(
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
fn defeat_choice(
    at: String,
    from: Option<String>,
    to: Option<String>,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::DefeatChoice>, String> {
    let line = from.as_deref().zip(to.as_deref());
    Ok(lock(&state)?.core.defeat_choice(&at, line))
}

#[tauri::command]
fn set_defeated(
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

/// How many texts of the case have no language, and, with `language`, how
/// many tagging them with it would tag and leave (#1195); null with
/// nothing open.
#[tauri::command]
fn untagged_texts(
    language: Option<String>,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::UntaggedTexts>, String> {
    Ok(lock(&state)?.core.untagged_texts(language.as_deref()))
}

/// Tags each text of the case that has no language with `language`
/// (#1195, W92), as asked at `revision`.
#[tauri::command]
fn tag_untagged(
    language: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.tag_untagged(&language, revision))
}

#[tauri::command]
fn clear_declaration(
    relationship: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .clear_declaration(&relationship, revision))
}

#[tauri::command]
fn challenge_choices(
    at: String,
    from: Option<String>,
    to: Option<String>,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AddChoices>, String> {
    let line = from.as_deref().zip(to.as_deref());
    Ok(lock(&state)?.core.challenge_choices(&at, line))
}

#[tauri::command]
fn challenge(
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
fn move_targets(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::MoveTargets>, String> {
    Ok(lock(&state)?.core.move_targets(&id))
}

#[tauri::command]
fn move_node(
    id: String,
    to: Option<String>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.move_node(&id, to.as_deref(), revision))
}

/// Which modules the node `id` may be moved into (W105, #1359).
#[tauri::command]
fn module_targets(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ModuleTargets>, String> {
    Ok(lock(&state)?.core.module_targets(&id))
}

/// Moves the node `id`, with what is under it only through it, into the
/// module `module` (W105, #1359).
#[tauri::command]
fn move_to_module(
    id: String,
    module: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.move_to_module(&id, &module, revision))
}

#[tauri::command]
fn connect_targets(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ConnectTargets>, String> {
    Ok(lock(&state)?.core.connect_targets(&id))
}

#[tauri::command]
fn connect_node(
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
fn connect_children(
    parent: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ConnectTargets>, String> {
    Ok(lock(&state)?.core.connect_children(&parent))
}

#[tauri::command]
fn connect_child(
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
fn set_undeveloped(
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
fn set_uninstantiated(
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
fn set_public(
    id: String,
    public: bool,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.set_public(&id, public, revision))
}

/// Clears an away element's own identifier, name and statement (W95,
/// AF-GSN-015's repair; #742).
#[tauri::command]
fn clear_away_text(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.clear_away_text(&id, revision))
}

#[tauri::command]
fn set_supported_by_contract(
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
fn add_term_context(
    node: String,
    term: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_term_context(&node, &term, revision))
}

#[tauri::command]
fn repair_join(
    id: String,
    relationship: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.repair_join(&id, &relationship, revision))
}

#[tauri::command]
fn removal(id: String, state: Shared<'_>) -> Result<Option<af_api::contract::Removal>, String> {
    Ok(lock(&state)?.core.removal(&id))
}

#[tauri::command]
fn remove(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove(&id, revision))
}

#[tauri::command]
fn link_acp(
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
fn evidence(state: Shared<'_>) -> Result<Option<af_api::contract::EvidenceRegister>, String> {
    Ok(lock(&state)?.core.evidence())
}

#[tauri::command]
fn cse(state: Shared<'_>) -> Result<Option<af_api::contract::CseRegister>, String> {
    Ok(lock(&state)?.core.cse())
}

/// The SCCG catalogue built in.
#[tauri::command]
fn guidelines(state: Shared<'_>) -> Result<Option<af_api::contract::Guidelines>, String> {
    Ok(lock(&state)?.core.guidelines())
}

/// af-mcp beside this application, and the bundle and the plugin its
/// package carries (milestone 5, step 4; DI8, DI10, DI11).
#[tauri::command]
fn agents_server(app: tauri::AppHandle) -> Option<AgentServer> {
    this_agent_server(&app)
}

fn this_agent_server(app: &tauri::AppHandle) -> Option<AgentServer> {
    let exe = std::env::current_exe().ok()?;
    let resources = app.path().resource_dir().ok();
    // The AppImage runtime's: the file and its mount (DI10).
    let file = std::env::var_os("APPIMAGE").map(PathBuf::from);
    let mount = std::env::var_os("APPDIR").map(PathBuf::from);
    let appimage = file.as_deref().zip(mount.as_deref());
    agent_server(&exe, resources.as_deref(), appimage)
}

/// Opens the bundle with the program the system has for it (Claude
/// Desktop installs it from there, asking first), the plugin's folder in
/// the file manager (DI11), or VS Code's or Cursor's link that installs
/// af-mcp, built here from af-mcp's path, which the client opens and asks
/// about (#1321). The page names which, never a path or a link.
///
/// On a thread of its own: a file no program is set for has Windows ask
/// the user which, and ShellExecute waits for that answer, which must hold
/// neither the window nor the page's commands. The answer waits a moment
/// for it: Windows' ShellExecute and macOS's `open` say whether a program
/// took the file; on Linux `xdg-open` may run the program in the
/// foreground, so it is started and not waited for. Still asking after
/// that moment is taken as opened: the system is asking the user.
#[tauri::command]
fn open_agent_file(app: tauri::AppHandle, which: AgentFile) -> Result<(), String> {
    let server = this_agent_server(&app).ok_or("agent-file-missing")?;
    let path = agent_setup::agent_file(&server, which)?;
    let (answer, answered) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("open-agent-file".to_owned())
        .spawn(move || {
            let opened = if cfg!(target_os = "macos") {
                open::that(&path)
            } else {
                open::that_detached(&path)
            };
            let _ = answer.send(opened.is_ok());
        })
        .map_err(|_| "agent-file-unopened".to_owned())?;
    match answered.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok(true) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Ok(()),
        Ok(false) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            Err("agent-file-unopened".to_owned())
        }
    }
}

/// Opens a web address in the system's browser (#1038, CS9): only an
/// `http` or `https` address, as the parser writes it, that the open case
/// holds ([`address::checked`]). Never a path or a file.
#[tauri::command]
fn open_address(state: Shared<'_>, address: String) -> Result<(), String> {
    let href = address::checked(&lock(&state)?.core, &address)?;
    address::open(href).map_err(str::to_owned)
}

/// Opens one of the product's own addresses in the system's browser
/// (#1081, CS12): only one on the fixed list the shell holds
/// ([`address::product`]), such as the SCCG catalogue's licence. Never a
/// path, and never an address of the page's choosing.
#[tauri::command]
fn open_product_address(address: String) -> Result<(), String> {
    let href = address::checked_product(&address)?;
    address::open(href).map_err(str::to_owned)
}

/// The agents: the setting, the questions waiting, the clients and their
/// latest requests (milestone 5, step 2, DL5, DL10).
#[tauri::command]
fn agents(state: Shared<'_>) -> Result<af_api::contract::Agents, String> {
    Ok(lock(&state)?.agents())
}

/// Agents (MCP) on or off (DL5), with the clients always allowed to file,
/// as the page keeps them per user. On, the link listens.
#[tauri::command]
fn set_agents(
    app: tauri::AppHandle,
    state: Shared<'_>,
    on: bool,
    always: Vec<String>,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        let handler = link::handler(app.clone());
        // Each connection's end is a security event (SD13).
        let events = desktop.security_log().link_events();
        desktop.set_agents(on, always, || {
            let dir = af_link::instances()
                .ok_or_else(|| std::io::Error::other("no folder for instance records"))?;
            af_link::Server::start_with(
                &dir,
                env!("CARGO_PKG_VERSION"),
                handler,
                af_link::Limits::default(),
                Some(events),
            )
        });
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}

/// The user's active review request and the node selected now (DL16), as
/// the page holds them: what an agent's `review_request` reads.
#[tauri::command]
fn tell_agents(
    state: Shared<'_>,
    asked: Option<af_api::contract::ReviewAsk>,
    selected: Option<String>,
) -> Result<(), String> {
    lock(&state)?.tell_agents(asked.as_ref(), selected);
    Ok(())
}

/// The patterns of the library the page shows, with their texts (TP15,
/// #900): what an agent reads over the link. The page names no folder and
/// no path; nothing is read or written here.
#[tauri::command]
fn tell_agents_patterns(
    state: Shared<'_>,
    patterns: Vec<af_api::contract::LibraryPattern>,
) -> Result<(), String> {
    lock(&state)?.tell_agents_patterns(patterns);
    Ok(())
}

/// The user's answer to the question `id` (DL6, DL7), with `library`
/// whether they included their pattern library (TP15, #900).
#[tauri::command]
fn answer_agent(
    app: tauri::AppHandle,
    state: Shared<'_>,
    id: String,
    answer: af_agent::grants::Answer,
    library: bool,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        desktop
            .answer_ask(&id, answer, library)
            .map_err(|refusal| refusal.code)?;
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}

/// When an agent may challenge (CR11 of the challenge round): `whenAsked`,
/// `whileBuilding` or `never`, as the page keeps it per user beside the
/// Agents (MCP) setting (DL14). Refused with `core-serialize` for another
/// word, and nothing changes.
#[tauri::command]
fn set_agent_challenges(state: Shared<'_>, setting: String) -> Result<(), String> {
    let setting = af_agent::ChallengeSetting::from_word(&setting)
        .ok_or_else(|| "core-serialize".to_owned())?;
    lock(&state)?.set_agent_challenges(setting);
    Ok(())
}

/// How many findings an agent files on the case before the user
/// is asked whether it may file more (ASVS V2.4.1, #1151), as the page keeps
/// it beside the Agents (MCP) setting: kept within 1 to 500.
///
/// A question waiting below a raised cap is answered by it: logged, the
/// page told, and the agents as they are now given back.
#[tauri::command]
fn set_agent_findings_cap(
    app: tauri::AppHandle,
    state: Shared<'_>,
    cap: u32,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        desktop.set_agent_findings_cap(cap);
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}

/// The user stopped sharing their pattern library with `client` (TP15,
/// #900): reading the case stays.
#[tauri::command]
fn withdraw_agent_library(
    app: tauri::AppHandle,
    state: Shared<'_>,
    client: String,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        desktop.withdraw_agent_library(&client);
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}

/// The user withdrew **Always for this client** from `client` (#1280): it
/// is asked at its next filing, whether Agents (MCP) is on or off.
#[tauri::command]
fn withdraw_agent_always(
    app: tauri::AppHandle,
    state: Shared<'_>,
    client: String,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        desktop.withdraw_agent_always(&client);
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}

/// The open case's review: its findings with their states.
#[tauri::command]
fn review(state: Shared<'_>) -> Result<Option<af_api::contract::Review>, String> {
    Ok(lock(&state)?.core.review())
}

/// The next open proposal waiting made again on the case as it is, one a
/// call (RS6).
#[tauri::command]
fn rebase_next(state: Shared<'_>) -> Result<Option<af_api::contract::Rebasing>, String> {
    Ok(lock(&state)?.core.rebase_next())
}

#[tauri::command]
fn file_finding(
    node: String,
    guidelines: Vec<String>,
    problem: String,
    repair: Option<String>,
    reviewer: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.file_finding(
        &node,
        &guidelines,
        &problem,
        repair.as_deref(),
        reviewer.as_deref(),
        at,
    ))
}

#[tauri::command]
fn edit_finding(
    id: String,
    guidelines: Vec<String>,
    problem: String,
    repair: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .edit_finding(&id, &guidelines, &problem, repair.as_deref(), at))
}

#[tauri::command]
fn resolve_finding(
    id: String,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .resolve_finding(&id, by.as_deref(), note.as_deref(), at))
}

#[tauri::command]
fn reopen_finding(id: String, state: Shared<'_>) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.reopen_finding(&id))
}

#[tauri::command]
fn confirm_finding(
    id: String,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.confirm_finding(&id))
}

#[tauri::command]
fn remove_finding(id: String, state: Shared<'_>) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.remove_finding(&id))
}

#[tauri::command]
fn packet(
    node: String,
    intent: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::PacketResult, String> {
    Ok(lock(&state)?.core.packet(&node, intent.as_deref()))
}

#[tauri::command]
fn mark_nothing_found(
    node: String,
    pass: Option<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .mark_nothing_found(&node, pass.as_deref(), by.as_deref(), at))
}

#[tauri::command]
fn remove_mark(
    node: String,
    pass: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.remove_mark(&node, pass.as_deref()))
}

#[tauri::command]
fn ask_review(
    scope: af_api::contract::ReviewScope,
    nodes: Vec<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .ask_review(scope, nodes, by.as_deref(), at))
}

#[tauri::command]
fn ask_challenge(
    scope: af_api::contract::ReviewScope,
    nodes: Vec<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .ask_challenge(scope, nodes, by.as_deref(), at))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn file_challenge(
    node: String,
    guidelines: Vec<String>,
    problem: String,
    repair: Option<String>,
    doubt: af_api::contract::Doubt,
    reviewer: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.file_challenge(
        &node,
        &guidelines,
        &problem,
        repair.as_deref(),
        doubt,
        reviewer.as_deref(),
        at,
    ))
}

#[tauri::command]
fn resolve_challenge(
    id: String,
    ending: af_api::contract::ChallengeEnding,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .resolve_challenge(&id, ending, by.as_deref(), note.as_deref(), at))
}

#[tauri::command]
fn record_challenge(
    id: String,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::RecordResult, String> {
    Ok(lock(&state)?
        .core
        .record_challenge(&id, by.as_deref(), note.as_deref(), at, revision))
}

#[tauri::command]
fn record_refutation(
    id: String,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::RecordResult, String> {
    Ok(lock(&state)?
        .core
        .record_refutation(&id, by.as_deref(), note.as_deref(), at, revision))
}

#[tauri::command]
fn withdraw_review_request(
    id: String,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.withdraw_review_request(&id, at))
}

#[tauri::command]
fn dismiss_review_request(
    id: String,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.dismiss_review_request(&id, at))
}

#[tauri::command]
fn start_proposal(
    answers: Option<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<EditResult, String> {
    Ok(lock(&state)?
        .core
        .start_proposal(answers.as_deref(), by.as_deref(), at))
}

#[tauri::command]
fn open_proposal(id: String, state: Shared<'_>) -> Result<EditResult, String> {
    Ok(lock(&state)?.core.open_proposal(&id))
}

#[tauri::command]
fn close_proposal(at: f64, state: Shared<'_>) -> Result<EditResult, String> {
    Ok(lock(&state)?.core.close_proposal(at))
}

#[tauri::command]
fn accept_proposal(
    id: String,
    resolve: Option<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<EditResult, String> {
    Ok(lock(&state)?
        .core
        .accept_proposal(&id, resolve.as_deref(), by.as_deref(), at))
}

#[tauri::command]
fn accept_chain(
    ids: Vec<String>,
    resolve: Vec<Option<String>>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<EditResult, String> {
    Ok(lock(&state)?
        .core
        .accept_chain(&ids, &resolve, by.as_deref(), at))
}

/// An accept followed by File ▸ Save (SG9 of the agent save plan): what
/// the accept made, and the save's outcome, `None` when the accept was not
/// applied and nothing was saved.
#[derive(serde::Serialize)]
struct AcceptedSaved {
    edit: EditResult,
    save: Option<SaveResult>,
}

/// Accepts the proposal `id`, then saves the case and its review with no
/// dialog, in one call (SG9 of the agent save plan): the page's setting
/// Save when I accept a proposal.
#[tauri::command]
fn accept_proposal_saving(
    id: String,
    resolve: Option<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<AcceptedSaved, String> {
    let mut desktop = lock(&state)?;
    let edit = desktop
        .core
        .accept_proposal(&id, resolve.as_deref(), by.as_deref(), at);
    let save = desktop.save_after_accept(&edit);
    Ok(AcceptedSaved { edit, save })
}

/// Accepts the chain `ids`, then saves as [`accept_proposal_saving`] does.
#[tauri::command]
fn accept_chain_saving(
    ids: Vec<String>,
    resolve: Vec<Option<String>>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<AcceptedSaved, String> {
    let mut desktop = lock(&state)?;
    let edit = desktop.core.accept_chain(&ids, &resolve, by.as_deref(), at);
    let save = desktop.save_after_accept(&edit);
    Ok(AcceptedSaved { edit, save })
}

/// Accepts a new pattern proposed (TP18 b; T8): the case unchanged.
#[tauri::command]
fn accept_pattern_proposal(
    id: String,
    resolve: Option<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .accept_pattern_proposal(&id, resolve.as_deref(), by.as_deref(), at))
}

/// Opens the new pattern an accepted proposal holds, with no file yet,
/// named `name` (TP18 b; T8).
#[tauri::command]
fn open_proposed_pattern(
    app: tauri::AppHandle,
    name: String,
    id: String,
    state: Shared<'_>,
) -> Result<OpenResult, String> {
    telling_agents(&app, &state, |desktop| {
        desktop.open_proposed_pattern(name, &id)
    })
}

#[tauri::command]
fn reject_proposal(
    id: String,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .reject_proposal(&id, by.as_deref(), note.as_deref(), at))
}

#[tauri::command]
fn set_proposal_why(
    id: String,
    why: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.set_proposal_why(&id, why.as_deref()))
}

#[tauri::command]
fn remake_proposal(
    id: String,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.remake_proposal(&id, at))
}

#[tauri::command]
fn remove_proposal(id: String, at: f64, state: Shared<'_>) -> Result<EditResult, String> {
    Ok(lock(&state)?.core.remove_proposal(&id, at))
}

#[tauri::command]
fn proposing(state: Shared<'_>) -> Result<Option<af_api::contract::Proposing>, String> {
    Ok(lock(&state)?.core.proposing())
}

#[tauri::command]
fn glossary(state: Shared<'_>) -> Result<Option<af_api::contract::Glossary>, String> {
    Ok(lock(&state)?.core.glossary())
}

#[tauri::command]
fn term_uses(state: Shared<'_>) -> Result<Option<af_api::contract::TermUses>, String> {
    Ok(lock(&state)?.core.term_uses())
}

#[tauri::command]
fn glossary_uses(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::GlossaryUses>, String> {
    Ok(lock(&state)?.core.glossary_uses(&id))
}

/// Sets an evidence's location in `language`, one of `edit_languages`;
/// without it, in the interface language, as the page writes until it
/// chooses (LG2).
#[tauri::command]
fn set_evidence_location(
    evidence: String,
    resource: Option<String>,
    new_package_name: String,
    text: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    let mut desktop = lock(&state)?;
    Ok(match language {
        Some(language) => desktop.core.set_evidence_location_in(
            &evidence,
            resource.as_deref(),
            &new_package_name,
            &text,
            &language,
        ),
        None => desktop.core.set_evidence_location(
            &evidence,
            resource.as_deref(),
            &new_package_name,
            &text,
        ),
    })
}

/// Sets an evidence's Artifact's name, version or date; a name in
/// `language`, checked as a node's name is (LG6), or without it keeping its
/// own (#1362).
#[tauri::command]
fn set_evidence_artifact(
    evidence: String,
    artifact: Option<String>,
    new_package_name: String,
    field: af_api::contract::ArtifactField,
    text: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.set_evidence_artifact(
        &evidence,
        artifact.as_deref(),
        &new_package_name,
        field,
        &text,
        language.as_deref(),
    ))
}

#[tauri::command]
fn citable_evidence(
    state: Shared<'_>,
) -> Result<Option<af_api::contract::CitableEvidence>, String> {
    Ok(lock(&state)?.core.citable_evidence())
}

#[tauri::command]
fn cite_evidence(
    evidence: String,
    element: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.cite_evidence(&evidence, &element))
}

#[tauri::command]
fn stop_citing(
    evidence: String,
    element: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.stop_citing(&evidence, &element))
}

#[tauri::command]
fn case_inputs(state: Shared<'_>) -> Result<Option<af_api::contract::CaseInputs>, String> {
    Ok(lock(&state)?.core.case_inputs())
}

#[tauri::command]
fn set_covers(
    artifact: String,
    key: String,
    name: Option<String>,
    language: Option<String>,
    version: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.set_covers(
        &artifact,
        &key,
        name.as_deref(),
        language.as_deref(),
        version.as_deref(),
    ))
}

#[tauri::command]
fn remove_resource(
    resource: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_resource(&resource, revision))
}

#[tauri::command]
fn remove_artifact(
    artifact: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_artifact(&artifact, revision))
}

#[tauri::command]
fn add_term(
    package: Option<String>,
    new_package_name: String,
    name: String,
    text: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .add_term(package.as_deref(), &new_package_name, &name, &text))
}

/// Sets a text of a term, a name or a definition in `language`, one of
/// `edit_languages`; without it, in the interface language (LG2).
#[tauri::command]
fn set_term_text(
    id: String,
    field: af_api::contract::TermField,
    text: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    let mut desktop = lock(&state)?;
    Ok(match language {
        Some(language) => desktop.core.set_term_text_in(&id, field, &text, &language),
        None => desktop.core.set_term_text(&id, field, &text),
    })
}

#[tauri::command]
fn set_term_categories(
    id: String,
    categories: Vec<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.set_term_categories(&id, &categories))
}

#[tauri::command]
fn remove_term(id: String, state: Shared<'_>) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_term(&id))
}

#[tauri::command]
fn add_category(
    package: Option<String>,
    new_package_name: String,
    name: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .add_category(package.as_deref(), &new_package_name, &name))
}

/// Renames a category, in `language` when given (LG6); without it, its
/// language kept.
#[tauri::command]
fn set_category_name(
    id: String,
    name: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_category_name_in(&id, &name, language.as_deref()))
}

#[tauri::command]
fn remove_category(id: String, state: Shared<'_>) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_category(&id))
}

#[tauri::command]
fn away_choices(
    parent: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AwayChoices>, String> {
    Ok(lock(&state)?.core.away_choices(&parent))
}

#[tauri::command]
fn add_away(
    parent: String,
    kind: af_api::contract::ElementKind,
    cites: String,
    as_context: bool,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .add_away(&parent, kind, &cites, as_context, revision))
}

#[tauri::command]
fn add_module_reference(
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
fn add_module(
    beside: Option<String>,
    name: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_module(beside.as_deref(), &name))
}

#[tauri::command]
fn add_module_inside(
    inside: String,
    name: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_module_inside(&inside, &name))
}

#[tauri::command]
fn contract_participants(
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ContractParticipants>, String> {
    Ok(lock(&state)?.core.contract_participants())
}

#[tauri::command]
fn contract_table(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::ContractTable>, String> {
    Ok(lock(&state)?.core.contract_table(&id))
}

#[tauri::command]
fn add_contract_module(
    name: String,
    participants: Vec<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_contract_module(&name, &participants))
}

#[tauri::command]
fn rename_module(
    id: String,
    name: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.rename_module(&id, &name))
}

/// Sets the case's own name (W93), in `language` when given (LG6); without
/// it, its language kept.
#[tauri::command]
fn set_case_name(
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
fn set_package_description(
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
fn remove_module(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_module(&id, revision))
}

#[tauri::command]
fn remove_pattern(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_pattern(&id, revision))
}

#[tauri::command]
fn add_choice(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_choice(&id, revision))
}

#[tauri::command]
fn remove_choice(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_choice(&id, revision))
}

#[tauri::command]
fn fold_strategy(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.fold_strategy(&id, revision))
}

#[tauri::command]
fn renumber(
    elements: Vec<String>,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.renumber(&elements, revision))
}

#[tauri::command]
fn line_removal(
    relationship: String,
    from: String,
    to: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::LineRemoval>, String> {
    Ok(lock(&state)?.core.line_removal(&relationship, &from, &to))
}

#[tauri::command]
fn remove_line(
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
fn acp_removal(
    relationship: String,
    claim: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::AcpRemoval>, String> {
    Ok(lock(&state)?.core.acp_removal(&relationship, &claim))
}

#[tauri::command]
fn remove_acp(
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

/// Sets a node's text in `language`, one of `edit_languages` (LG1, LG6,
/// LG7); without it, in the interface language, as the page writes until
/// it offers the two (LG2).
#[tauri::command]
fn set_text(
    id: String,
    field: af_api::contract::TextField,
    text: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    let mut desktop = lock(&state)?;
    Ok(match language {
        Some(language) => desktop.core.set_text_in(&id, field, &text, &language),
        None => desktop.core.set_text(&id, field, &text),
    })
}

/// Says the text of a node's statement in `from` (empty for none) is in
/// `to`, one of `edit_languages`; `when_held` says what happens to a text
/// `to` holds (#1307).
#[tauri::command]
fn set_statement_language(
    id: String,
    from: String,
    to: String,
    when_held: af_api::contract::WhenHeld,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_statement_language(&id, &from, &to, when_held))
}

/// Removes the text of a node's statement in `language` (empty for none),
/// the others kept (#1307).
#[tauri::command]
fn remove_statement_text(
    id: String,
    language: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_statement_text(&id, &language))
}

/// Adds a description to a node after its others, holding `text` in
/// `language`, one of `edit_languages` (W97, #1364).
#[tauri::command]
fn add_description(
    id: String,
    text: String,
    language: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_description(&id, &text, &language))
}

/// Sets the text in `language` of a node's further description `key`, its
/// SACM id (W98, #1364).
#[tauri::command]
fn set_description_text(
    id: String,
    key: String,
    text: String,
    language: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_description_text(&id, &key, &text, &language))
}

/// Removes a node's further description `key`, its SACM id, with every
/// language it holds (W99, #1364).
#[tauri::command]
fn remove_description(
    id: String,
    key: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_description(&id, &key))
}

/// The two languages the open case's texts are written in, and the others
/// it holds (LG2, LG4); null with nothing open.
#[tauri::command]
fn edit_languages(state: Shared<'_>) -> Result<Option<af_api::contract::EditLanguages>, String> {
    Ok(lock(&state)?.core.edit_languages())
}

/// Chooses the open case's second language for the session (#1322):
/// `language`, or with null English alone. Nothing is written to the file.
#[tauri::command]
fn choose_second_language(
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::SecondLanguage, String> {
    Ok(lock(&state)?
        .core
        .choose_second_language(language.as_deref()))
}

/// Takes back the choice of the open case's second language (#1322): LG4
/// then reads it from the file, else from the interface language.
#[tauri::command]
fn clear_second_language(state: Shared<'_>) -> Result<af_api::contract::SecondLanguage, String> {
    Ok(lock(&state)?.core.clear_second_language())
}

/// Sets a topic of the open pattern's description (W77), in `language`,
/// one of `edit_languages`; without it, in the interface language (LG2).
#[tauri::command]
fn set_pattern_text(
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
fn declare_parameter(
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
fn pattern_form(
    text: String,
    state: Shared<'_>,
) -> Result<af_api::contract::PatternFormResult, String> {
    Ok(lock(&state)?.core.pattern_form(&text))
}

/// What Instantiate… on the node `id` asks (pattern templates plan, T10):
/// the Goal the branch hangs from and the form of the pattern it makes.
#[tauri::command]
fn instantiate_form(
    id: String,
    state: Shared<'_>,
) -> Result<af_api::contract::InstantiateFormResult, String> {
    Ok(lock(&state)?.core.instantiate_form(&id))
}

/// What the use of the pattern whose file text is `text` would leave (W80):
/// the dialog's preview. Nothing of the case changes.
#[tauri::command]
fn pattern_preview(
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
async fn pick_pattern_file(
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
struct PickedPattern {
    name: String,
    text: String,
}

/// Uses the pattern whose file text is `text` in the open case (W80, W81).
#[tauri::command]
fn use_pattern(
    text: String,
    ask: af_api::contract::PatternUseAsk,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.use_pattern(&text, &ask, revision))
}

/// The recovery copy found when the open file was opened, if any (R5).
#[tauri::command]
fn recovery_found(state: Shared<'_>) -> Result<Option<FoundRecovery>, String> {
    Ok(lock(&state)?.recovery_found())
}

#[tauri::command]
fn restore_recovery(state: Shared<'_>) -> Result<EditResult, String> {
    Ok(lock(&state)?.restore_recovery())
}

#[tauri::command]
fn discard_recovery(state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.discard_recovery();
    Ok(())
}

/// The next copy an earlier session set aside beside the open file, to
/// offer once the one before it is answered (#1088).
#[tauri::command]
fn recovery_next(state: Shared<'_>) -> Result<Option<FoundRecovery>, String> {
    Ok(lock(&state)?.recovery_next())
}

/// Keeps a recovery copy of the document at `revision`, or removes it (R2).
#[tauri::command]
fn keep_recovery(revision: u32, state: Shared<'_>) -> Result<KeepResult, String> {
    Ok(lock(&state)?.keep_recovery(revision))
}

#[tauri::command]
fn undo(state: Shared<'_>) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.undo())
}

#[tauri::command]
fn redo(state: Shared<'_>) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.redo())
}

#[tauri::command]
fn history(state: Shared<'_>) -> Result<af_api::contract::History, String> {
    Ok(lock(&state)?.core.history())
}

#[tauri::command]
fn set_language(language: String, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.core.set_language(&language);
    Ok(())
}

/// View ▸ Draw shared elements once (#996): a shared leaf drawn once, or
/// under each node that uses it. Answers whether the diagram changes.
#[tauri::command]
fn set_shared_leaves(once: bool, state: Shared<'_>) -> Result<bool, String> {
    Ok(lock(&state)?.core.set_shared_leaves(once))
}

/// The text sizes in CSS px, from DATUM's type tokens as the page resolved them.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TextStyle {
    text_size: f32,
    text_line_height: f32,
    identifier_size: f32,
    identifier_line_height: f32,
}

#[tauri::command]
fn set_style(style: TextStyle, state: Shared<'_>) -> Result<(), String> {
    lock(&state)?.core.set_style(Style {
        text_size: style.text_size,
        text_line_height: style.text_line_height,
        identifier_size: style.identifier_size,
        identifier_line_height: style.identifier_line_height,
    });
    Ok(())
}

/// Builds the main window as the configuration describes it (`create` is
/// off there), its webview kept on the application's own page: a
/// navigation elsewhere and every new window refused and logged, nothing
/// opened (`guard`, #1081, CS11), and no connection made beyond the
/// computer (`network`, #1225).
fn main_window(app: &tauri::App) -> tauri::Result<()> {
    let Some(config) = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .cloned()
    else {
        return Err(tauri::Error::WindowNotFound);
    };
    let development = tauri::is_dev()
        .then(|| app.config().build.dev_url.clone())
        .flatten();
    let own = guard::own_page(development.as_ref(), config.use_https_scheme);
    let mut window = tauri::WebviewWindowBuilder::from_config(app.handle(), &config)?;
    // A build that loads the development server needs its host.
    if cfg!(windows) && !tauri::is_dev() {
        window = window.additional_browser_args(network::WEBVIEW_ARGUMENTS);
        let local_data = app.path().app_local_data_dir()?;
        window = window.data_directory(network::profile(&local_data));
    }
    window
        .on_navigation(move |url| {
            let allowed = own.as_ref().is_some_and(|own| guard::allowed(url, own));
            if !allowed {
                eprintln!("{}", guard::refused_line("navigation", url));
            }
            allowed
        })
        .on_new_window(|url, _| {
            eprintln!("{}", guard::refused_line("window", &url));
            tauri::webview::NewWindowResponse::Deny
        })
        .build()?;
    Ok(())
}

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
        .invoke_handler(off_main::off_main_thread(tauri::generate_handler![
            start,
            agents,
            agents_server,
            open_agent_file,
            open_address,
            open_product_address,
            set_agents,
            tell_agents,
            tell_agents_patterns,
            answer_agent,
            withdraw_agent_library,
            withdraw_agent_always,
            set_agent_challenges,
            set_agent_findings_cap,
            review,
            rebase_next,
            file_finding,
            edit_finding,
            resolve_finding,
            reopen_finding,
            confirm_finding,
            remove_finding,
            packet,
            mark_nothing_found,
            remove_mark,
            ask_review,
            ask_challenge,
            file_challenge,
            resolve_challenge,
            record_challenge,
            record_refutation,
            withdraw_review_request,
            dismiss_review_request,
            start_proposal,
            open_proposal,
            close_proposal,
            accept_proposal,
            accept_pattern_proposal,
            open_proposed_pattern,
            accept_chain,
            accept_proposal_saving,
            accept_chain_saving,
            reject_proposal,
            set_proposal_why,
            remake_proposal,
            remove_proposal,
            proposing,
            initial_file,
            open,
            cancel_open,
            new_case,
            new_pattern,
            open_dialog,
            recent_files,
            open_recent,
            forget_recent,
            pattern_library,
            library_text,
            add_pattern_folder,
            remove_pattern_folder,
            open_library_file,
            pattern_summary,
            import_questions,
            import_gsn_metamodel,
            outline,
            overview,
            overview_pictures,
            legend,
            problems,
            packages,
            export_split_offer,
            close,
            diagram,
            element,
            relationship,
            add_choices,
            add,
            removal,
            remove,
            move_targets,
            move_node,
            module_targets,
            move_to_module,
            save_review,
            save_review_as,
            open_review_dialog,
            open_review_bytes,
            review_beside,
            open_review_beside,
            save_review_markdown,
            save_findings,
            save_claims_evidence,
            export_svg,
            export_page,
            connect_targets,
            connect_node,
            connect_children,
            connect_child,
            set_undeveloped,
            set_uninstantiated,
            set_public,
            clear_away_text,
            set_supported_by_contract,
            add_term_context,
            repair_join,
            challenge_choices,
            challenge,
            defeat_choice,
            set_defeated,
            clear_declaration,
            untagged_texts,
            tag_untagged,
            move_to_line,
            show_package,
            show_architecture,
            acp_choices,
            multiplicity_choices,
            set_multiplicity,
            acp_node_refusal,
            add_acp,
            link_acp,
            acp_removal,
            remove_acp,
            line_removal,
            remove_line,
            renumber,
            fold_strategy,
            add_choice,
            remove_choice,
            glossary,
            evidence,
            set_evidence_location,
            set_evidence_artifact,
            citable_evidence,
            cite_evidence,
            stop_citing,
            case_inputs,
            set_covers,
            remove_resource,
            remove_artifact,
            cse,
            glossary_uses,
            add_term,
            set_term_text,
            set_term_categories,
            remove_term,
            add_category,
            set_category_name,
            remove_category,
            away_choices,
            add_away,
            linked_files,
            read_linked_file,
            link_file,
            link_failed,
            add_module_reference,
            add_module,
            add_module_inside,
            contract_participants,
            contract_table,
            add_contract_module,
            rename_module,
            set_case_name,
            set_package_description,
            remove_module,
            remove_pattern,
            term_uses,
            set_text,
            set_statement_language,
            remove_statement_text,
            add_description,
            set_description_text,
            remove_description,
            edit_languages,
            choose_second_language,
            clear_second_language,
            set_pattern_text,
            declare_parameter,
            pattern_form,
            instantiate_form,
            use_pattern,
            pattern_preview,
            pick_pattern_file,
            undo,
            redo,
            history,
            save,
            save_as,
            recovery_found,
            restore_recovery,
            discard_recovery,
            recovery_next,
            keep_recovery,
            quit,
            close_heard,
            set_language,
            set_shared_leaves,
                guidelines,
                set_style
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
            main_window(app)?;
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
                eprintln!("{}", agent_setup::smoke_line(server.as_ref()));
                app.handle().exit(if window { smoke_code } else { 3 });
            }
            Ok(())
        });
    #[cfg(target_os = "macos")]
    let builder = builder
        .menu(macos_menu)
        .on_menu_event(|app, event| on_menu(app, &event));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn testdata(path: &str) -> PathBuf {
        PathBuf::from(format!(
            "{}/../../testdata/{path}",
            env!("CARGO_MANIFEST_DIR")
        ))
    }

    #[test]
    fn the_first_argument_that_is_not_a_flag_is_the_file() {
        let args = |list: &[&str]| Args::parse(list.iter().map(|arg| (*arg).to_owned()));
        assert_eq!(args(&[]), Args::default());
        assert_eq!(
            args(&["--smoke", "a.xmi", "b.xmi"]),
            Args {
                file: Some(PathBuf::from("a.xmi")),
                smoke: true
            }
        );
        assert_eq!(
            args(&["--unknown", "a.xmi"]),
            Args {
                file: Some(PathBuf::from("a.xmi")),
                smoke: false
            }
        );
    }

    #[test]
    fn a_file_named_at_start_opens_before_the_fonts_and_is_logged() {
        let path = testdata("sacm/sacm_example_core_argument.sacm.xmi");
        let (mut desktop, line) = Desktop::start(&Args {
            file: Some(path.clone()),
            smoke: false,
        });
        assert!(desktop.initial_opened());
        let line = line.unwrap_or_default();
        assert!(line.starts_with("af-desktop opened file="), "{line}");
        assert!(
            line.ends_with("revision=1 nodes=8 edges=7 errors=1 warnings=1"),
            "{line}"
        );
        let initial = desktop.initial.take();
        assert_eq!(
            initial.map(|opened| opened.name),
            Some("sacm_example_core_argument.sacm.xmi".to_owned())
        );
        // Once the list is loaded, the file is its most recent one.
        assert!(desktop.recent_files().is_empty());
        let store = std::env::temp_dir().join(format!(
            "af-desktop-initial-{}/recent.json",
            std::process::id()
        ));
        desktop.load_recent(store.clone());
        let names: Vec<&str> = desktop
            .recent_files()
            .iter()
            .map(|file| file.name.as_str())
            .collect();
        assert_eq!(names, ["sacm_example_core_argument.sacm.xmi"]);
        assert_eq!(desktop.recent_files()[0].nodes, 8);
        if let Some(directory) = store.parent() {
            let _ = std::fs::remove_dir_all(directory);
        }
    }

    #[test]
    fn the_dialogs_offer_sacm_first_and_still_open_the_older_names() {
        // The save dialog's default extension is the first one (NC6).
        assert_eq!(CASE_EXTENSIONS[0], "sacm");
        for older in ["xmi", "xml"] {
            assert!(CASE_EXTENSIONS.contains(&older), "{older}");
        }
    }

    #[test]
    fn a_sacm_file_named_at_start_opens_saves_under_its_name_and_has_its_review_beside() {
        // As the system starts the application for a file associated with it.
        let directory =
            std::env::temp_dir().join(format!("af-desktop-sacm-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        assert!(std::fs::create_dir_all(&directory).is_ok());
        let case = directory.join("brake.sacm");
        assert!(std::fs::copy(testdata("sacm/sacm_example_core_argument.sacm.xmi"), &case).is_ok());
        let args = Args::parse([case.to_string_lossy().into_owned()]);
        assert_eq!(args.file.as_deref(), Some(case.as_path()));
        let (mut desktop, line) = Desktop::start(&args);
        assert!(desktop.initial_opened(), "{line:?}");
        let initial = desktop.initial.take();
        assert_eq!(
            initial.map(|opened| opened.name),
            Some("brake.sacm".to_owned())
        );
        assert_eq!(desktop.save_path(), Some(case.as_path()));
        assert_eq!(
            desktop.beside("json"),
            Some(directory.join("brake.review.json"))
        );
        assert_eq!(
            desktop.beside("md"),
            Some(directory.join("brake.review.md"))
        );
        change(&mut desktop);
        let saved = save(&mut desktop, &case);
        assert!(
            matches!(saved, SaveResult::Saved { ref name, .. } if name == "brake.sacm"),
            "{saved:?}"
        );
        assert!(strict(&std::fs::read(&case).unwrap_or_default()).is_some());
        let left: Vec<_> = std::fs::read_dir(&directory)
            .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
            .unwrap_or_default();
        assert_eq!(left, ["brake.sacm"]);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_recent_file_opens_again_and_one_that_is_gone_leaves_the_list() {
        let directory =
            std::env::temp_dir().join(format!("af-desktop-reopen-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&directory);
        let copy = directory.join("copy.sacm.xmi");
        let sample = testdata("sacm/sacm_example_core_argument.sacm.xmi");
        assert!(std::fs::copy(&sample, &copy).is_ok());

        let (mut desktop, _) = Desktop::start(&Args::default());
        assert_eq!(
            desktop
                .open_path(&directory.join("missing.xmi"))
                .err()
                .as_deref(),
            Some("file-unreadable")
        );
        assert!(desktop.recent_files().is_empty());
        assert!(desktop.open_path(&copy).is_ok());
        let id = desktop.recent_files()[0].id.clone();

        desktop.core.close();
        let again = desktop.open_recent(&id).ok().flatten();
        assert!(
            matches!(
                again,
                Some(Opened {
                    result: OpenResult::Opened { nodes: 8, .. },
                    ..
                })
            ),
            "{again:?}"
        );
        // An id that is not on the list opens nothing, whatever file it names.
        assert_eq!(desktop.open_recent(&sample.display().to_string()), Ok(None));

        assert!(std::fs::remove_file(&copy).is_ok());
        assert_eq!(desktop.open_recent(&id), Ok(None));
        assert!(desktop.recent_files().is_empty());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_library_file_opens_only_from_a_folder_kept() {
        let (directory, _) = scratch("library");
        let folder = directory.join("patterns");
        assert!(std::fs::create_dir_all(&folder).is_ok());
        let pattern = folder.join("pattern-use.sacm");
        assert!(std::fs::copy(testdata("sacm/pattern-use.sacm.xmi"), &pattern).is_ok());
        let id = pattern.display().to_string();

        let (mut desktop, _) = Desktop::start(&Args::default());
        // No folder kept: nothing opens, whatever file the page names.
        assert_eq!(
            desktop.open_library_file_watched(&id, &mut Unwatched),
            Ok(None)
        );
        assert!(desktop.save_path().is_none());
        desktop.pattern_folders().add(&folder);
        let opened = desktop
            .open_library_file_watched(&id, &mut Unwatched)
            .ok()
            .flatten();
        assert!(
            matches!(
                opened,
                Some(Opened {
                    result: OpenResult::Opened {
                        pattern: Some(_),
                        ..
                    },
                    ..
                })
            ),
            "{opened:?}"
        );
        // It opened as a file chosen in the open dialog does: Save writes it.
        assert_eq!(
            desktop.save_path().map(|path| path.file_name()),
            Some(pattern.file_name())
        );
        // A file beside the folder, or gone, opens nothing.
        let case = directory.join("case.sacm.xmi").display().to_string();
        assert_eq!(
            desktop.open_library_file_watched(&case, &mut Unwatched),
            Ok(None)
        );
        assert!(std::fs::remove_file(&pattern).is_ok());
        assert_eq!(
            desktop.open_library_file_watched(&id, &mut Unwatched),
            Ok(None)
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_recent_file_that_is_there_but_cannot_be_read_stays_on_the_list() {
        // A directory is there, and reading it as a file fails, as a locked
        // file or one on a drive that is not connected does.
        let directory =
            std::env::temp_dir().join(format!("af-desktop-unreadable-{}", std::process::id()));
        assert!(std::fs::create_dir_all(&directory).is_ok());
        let (mut desktop, _) = Desktop::start(&Args::default());
        let opened = OpenResult::Opened {
            revision: 1,
            nodes: 1,
            edges: 0,
            view_codes: 0,
            pattern: None,
            read_only: None,
        };
        desktop.recent.record(&directory, &opened, 1);
        let id = desktop.recent_files()[0].id.clone();

        assert_eq!(desktop.open_recent(&id), Err("file-unreadable".to_owned()));
        assert_eq!(desktop.recent_files().len(), 1);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_refused_or_missing_file_is_logged_with_its_code() {
        let refused = OpenResult::Refused(af_api::contract::Refusal {
            code: "SACM-XMI-001".to_owned(),
            template: String::new(),
            arguments: Vec::new(),
            line: Some(3),
            column: None,
        });
        assert_eq!(
            log_line(Path::new("x.xmi"), &refused, DiagnosticCounts::default()),
            "af-desktop refused file=x.xmi code=SACM-XMI-001 line=3 column=-"
        );
        let (desktop, line) = Desktop::start(&Args {
            file: Some(testdata("sacm/no-such-file.xmi")),
            smoke: true,
        });
        assert!(!desktop.initial_opened());
        assert!(
            line.unwrap_or_default()
                .starts_with("af-desktop unreadable file=")
        );
    }

    /// A folder of its own for one test, with a copy of the core sample.
    fn scratch(test: &str) -> (PathBuf, PathBuf) {
        let directory =
            std::env::temp_dir().join(format!("af-desktop-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        assert!(std::fs::create_dir_all(&directory).is_ok());
        let copy = directory.join("case.sacm.xmi");
        assert!(std::fs::copy(testdata("sacm/sacm_example_core_argument.sacm.xmi"), &copy).is_ok());
        (directory, copy)
    }

    /// Adds a top-level Goal: a change to save.
    fn change(desktop: &mut Desktop) {
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop
                .core
                .add(None, af_api::contract::ElementKind::Goal, revision),
            af_api::contract::EditResult::Applied { .. }
        ));
    }

    /// Files a finding on the core sample's top claim: a change to the review.
    fn review_change(desktop: &mut Desktop) {
        let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
        let guideline = catalogue
            .review_profiles
            .iter()
            .find(|profile| profile.id == "claim_review")
            .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
            .unwrap_or_else(|| panic!("setup"));
        assert!(matches!(
            desktop
                .core
                .file_finding("cl_top", &[guideline], "Vague.", None, None, 1.0),
            af_api::contract::ReviewResult::Done { .. }
        ));
    }

    #[test]
    fn a_review_is_saved_beside_the_case_whole_and_opened_again() {
        let (directory, copy) = scratch("review");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let beside = directory.join("case.review.json");
        assert_eq!(desktop.beside("json"), Some(beside.clone()));
        assert_eq!(desktop.review_path(), None, "Save Review asks where first");

        review_change(&mut desktop);
        assert!(desktop.is_review_modified());
        // The case itself has no changes; the review holds the window (RR8),
        // and a copy keeps it until it is saved.
        assert!(!desktop.is_modified());
        let revision = desktop.core.revision();
        assert!(matches!(desktop.keep_recovery(revision), KeepResult::Kept));
        let copy_of = recovery::copy_path(&copy).unwrap_or_default();
        assert!(copy_of.exists(), "setup: a copy is kept");
        // A review asked for at another revision is not saved.
        let revision = desktop.core.revision();
        let review_revision = desktop.core.review_revision().unwrap_or_default();
        assert!(matches!(
            desktop.save_review_to(&beside, revision, review_revision + 1, 2.0),
            SaveResult::Refused { ref code, .. } if code == "AF-REPORT-009"
        ));
        assert!(!beside.exists());
        let saved = desktop.save_review_to(&beside, revision, review_revision, 2.0);
        assert!(
            matches!(saved, SaveResult::Saved { ref name, .. } if name == "case.review.json"),
            "{saved:?}"
        );
        assert!(!desktop.is_review_modified());
        assert_eq!(desktop.review_path(), Some(beside.as_path()));
        // The review is in its report and the case unchanged: the copy goes.
        assert!(!copy_of.exists());
        let on_disk = std::fs::read_to_string(&beside).unwrap_or_default();
        assert!(on_disk.contains("\"format\": \"assurance-forge-review\""));
        // No temporary file is left beside it.
        let mut left: Vec<_> = std::fs::read_dir(&directory)
            .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
            .unwrap_or_default();
        left.sort();
        assert_eq!(left, ["case.review.json", "case.sacm.xmi"]);

        // Opened again on a fresh opening of the case, it is the review.
        assert!(desktop.open_path(&copy).is_ok());
        assert_eq!(desktop.review_path(), None);
        let opened = desktop.open_review_from(&beside, 3.0);
        assert!(
            matches!(opened, Ok(ReviewOpened::Opened { findings: 1, .. })),
            "{opened:?}"
        );
        assert_eq!(desktop.review_path(), Some(beside.as_path()));
        assert!(!desktop.is_review_modified());
        // A file that cannot be read says so.
        assert!(
            desktop
                .open_review_from(&directory.join("none.json"), 4.0)
                .is_err()
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    fn strict(bytes: &[u8]) -> Option<sacm::model::Document> {
        let options = sacm::xmi::ReadOptions::default().with_mode(sacm::xmi::Mode::Strict);
        sacm::xmi::read(bytes, &options)
            .ok()
            .map(|output| output.into_document())
    }

    /// File ▸ Save of the case as it is now to the file it was opened from,
    /// and of the review on screen (SG5 of the agent save plan).
    fn save_both(desktop: &mut Desktop, path: &Path, chosen: bool) -> SavedThenReview {
        let revision = desktop.core.revision();
        let review_revision = desktop.core.review_revision();
        desktop.save_with_review(path, revision, chosen, review_revision)
    }

    /// How the review's save after the case's fared, of a save done.
    fn review_of(then: &SavedThenReview) -> Option<&SaveResult> {
        match then {
            SavedThenReview::Done(SaveResult::Saved { review, .. }) => review.as_deref(),
            _ => None,
        }
    }

    #[test]
    fn one_save_writes_the_case_and_then_its_review_beside_it() {
        let (directory, copy) = scratch("one-save");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let beside = directory.join("case.review.json");
        // The case alone changed: Save writes no report.
        change(&mut desktop);
        let then = save_both(&mut desktop, &copy, false);
        assert!(
            matches!(
                then,
                SavedThenReview::Done(SaveResult::Saved { review: None, .. })
            ),
            "{then:?}"
        );
        assert!(!beside.exists());

        change(&mut desktop);
        review_change(&mut desktop);
        let then = save_both(&mut desktop, &copy, false);
        assert!(
            matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "case.review.json"),
            "{then:?}"
        );
        assert!(!desktop.is_modified());
        assert!(!desktop.is_review_modified());
        assert_eq!(desktop.review_path(), Some(beside.as_path()));
        let on_disk = std::fs::read_to_string(&beside).unwrap_or_default();
        assert!(on_disk.contains("\"format\": \"assurance-forge-review\""));
        assert!(strict(&std::fs::read(&copy).unwrap_or_default()).is_some());
        // What an agent is told (option 4): both saved, each with its time.
        let state = desktop.core.save_state().unwrap_or_else(|| panic!("open"));
        assert!(!state.case_unsaved && !state.review_unsaved, "{state:?}");
        assert!(
            state.case_saved_at.is_some() && state.review_saved_at.is_some(),
            "{state:?}"
        );
        // Nothing to save in the review: its report is not written again.
        let written = std::fs::metadata(&beside).and_then(|m| m.modified()).ok();
        change(&mut desktop);
        let then = save_both(&mut desktop, &copy, false);
        assert!(review_of(&then).is_none(), "{then:?}");
        assert_eq!(
            std::fs::metadata(&beside).and_then(|m| m.modified()).ok(),
            written
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_review_with_nothing_in_it_writes_no_report() {
        let (directory, copy) = scratch("one-save-empty");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        change(&mut desktop);
        let moved = directory.join("moved.sacm");
        for (path, chosen) in [(&copy, false), (&moved, true)] {
            let then = save_both(&mut desktop, path, chosen);
            assert!(
                matches!(
                    then,
                    SavedThenReview::Done(SaveResult::Saved { review: None, .. })
                ),
                "{then:?}"
            );
        }
        assert!(!directory.join("case.review.json").exists());
        assert!(!directory.join("moved.review.json").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_review_emptied_since_it_was_saved_is_written_beside_the_case_emptied() {
        let (directory, copy) = scratch("one-save-emptied");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        // Saved with a finding in it, where no report of it is kept (an
        // agent's save), then emptied: changed, with nothing in it. As the
        // browser does, Save writes it, emptied (RR8), where `path`'s report goes.
        let emptied = |desktop: &mut Desktop| {
            review_change(desktop);
            let saved = desktop.core.review_revision().unwrap_or_default();
            assert!(desktop.core.mark_review_saved(saved, 1.0));
            let finding = desktop
                .core
                .review()
                .and_then(|review| review.findings.first().map(|finding| finding.id.clone()))
                .unwrap_or_default();
            assert!(matches!(
                desktop.core.remove_finding(&finding),
                af_api::contract::ReviewResult::Done { .. }
            ));
            assert!(desktop.is_review_modified(), "setup: changed");
            assert!(!desktop.core.review_holds_something(), "setup: empty");
            change(desktop);
        };
        emptied(&mut desktop);
        assert_eq!(desktop.review_path(), None, "setup: no report");
        let then = save_both(&mut desktop, &copy, false);
        assert!(
            matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "case.review.json"),
            "{then:?}"
        );
        assert!(!desktop.is_review_modified());
        assert!(directory.join("case.review.json").is_file());

        // Save As… to another file: beside it.
        emptied(&mut desktop);
        let moved = directory.join("moved.sacm");
        let then = save_both(&mut desktop, &moved, true);
        assert!(
            matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "moved.review.json"),
            "{then:?}"
        );
        assert!(!desktop.is_review_modified());

        // Another file beside the case it is saved to: asked about.
        emptied(&mut desktop);
        let other = directory.join("other.sacm");
        assert!(std::fs::write(directory.join("other.review.json"), b"another file").is_ok());
        let then = save_both(&mut desktop, &other, true);
        assert!(
            matches!(&then, SavedThenReview::Ask { start, .. } if start == &directory.join("other.review.json")),
            "{then:?}"
        );
        recovery::remove(&copy);
        recovery::remove(&moved);
        recovery::remove(&other);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_report_refused_after_the_case_leaves_the_case_saved_and_the_review_not() {
        let (directory, copy) = scratch("one-save-refused");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let beside = directory.join("case.review.json");
        review_change(&mut desktop);
        assert!(matches!(
            save_both(&mut desktop, &copy, false),
            SavedThenReview::Done(SaveResult::Saved {
                review: Some(_),
                ..
            })
        ));
        let report = std::fs::read(&beside).unwrap_or_default();
        let set_read_only = |read_only: bool| {
            let mut permissions = std::fs::metadata(&beside).map(|m| m.permissions());
            if let Ok(permissions) = &mut permissions {
                permissions.set_readonly(read_only);
                assert!(std::fs::set_permissions(&beside, permissions.clone()).is_ok());
            }
        };
        set_read_only(true);
        change(&mut desktop);
        review_change(&mut desktop);
        let revision = desktop.core.revision();
        assert!(matches!(desktop.keep_recovery(revision), KeepResult::Kept));
        let copy_of = recovery::copy_path(&copy).unwrap_or_default();
        assert!(copy_of.exists(), "setup: a copy is kept");
        let then = save_both(&mut desktop, &copy, false);
        // The case is saved; the report is refused, and says why.
        assert!(
            matches!(review_of(&then), Some(SaveResult::Refused { code, .. }) if code == "AF-SAVE-005"),
            "{then:?}"
        );
        assert!(!desktop.is_modified());
        assert!(desktop.is_review_modified());
        assert_eq!(std::fs::read(&beside).unwrap_or_default(), report);
        let state = desktop.core.save_state().unwrap_or_else(|| panic!("open"));
        assert!(!state.case_unsaved && state.review_unsaved, "{state:?}");
        // The review's findings are still only in the recovery copy: it stays (RR8).
        assert!(copy_of.exists());
        set_read_only(false);
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// #1154: after a page command panicked, the recovery copy kept before
    /// it is neither written over nor removed, by a command or by the
    /// window's close, and opening the file again offers it, with the case
    /// and the review as they were when it was kept.
    #[test]
    fn a_crash_leaves_the_copy_kept_before_it_to_be_offered_again() {
        let (directory, copy) = scratch("crash-keeps-copy");
        let mut desktop = opened(&copy);
        change(&mut desktop);
        review_change(&mut desktop);
        let revision = desktop.core.revision();
        assert!(matches!(desktop.keep_recovery(revision), KeepResult::Kept));
        let kept_case = held(&mut desktop);
        let copy_of = recovery::copy_path(&copy).unwrap_or_default();
        let kept = std::fs::read(&copy_of).unwrap_or_default();
        assert!(!kept.is_empty(), "setup: a copy is kept");
        // A change after the copy, which a crash loses.
        change(&mut desktop);
        let revision = desktop.core.revision();
        let state = std::sync::Arc::new(Mutex::new(desktop));

        // A page command panics while it holds the lock, as one on the
        // commands' thread does (`off_main`): here the closing question's
        // close (`quit`), after the user's choice is recorded, so that the
        // window's end would give the copy up were it not refused.
        let page = std::sync::Arc::clone(&state);
        let panicked = std::thread::spawn(move || {
            let mut desktop = page.lock().unwrap_or_else(|_| panic!("setup"));
            desktop.choose_quit();
            panic!("a page command that fails");
        })
        .join();
        assert!(panicked.is_err());

        // The commands after it that would keep, discard or remove a copy
        // are refused.
        let refused = Some("core-poisoned".to_owned());
        assert_eq!(
            lock(&state)
                .map(|mut desktop| desktop.keep_recovery(revision))
                .err(),
            refused
        );
        assert_eq!(
            lock(&state)
                .map(|mut desktop| desktop.discard_recovery())
                .err(),
            refused
        );
        assert_eq!(
            lock(&state).map(|mut desktop| desktop.close()).err(),
            refused
        );
        // The window's close is not held for a page that cannot answer, and
        // its end leaves the copy.
        assert!(!close_wants_asking(&state));
        window_destroyed(&state);
        assert!(
            std::fs::read(&copy_of).is_ok_and(|now| now == kept),
            "the copy kept before the panic is left as it was"
        );
        drop(state);

        // Opened again: the copy is offered, and restored is the case and
        // the review as kept.
        let mut again = opened(&copy);
        assert!(
            matches!(
                again.recovery_found(),
                Some(FoundRecovery::Found {
                    base_matches: true,
                    findings: 1,
                    ..
                })
            ),
            "{:?}",
            again.recovery_found()
        );
        assert!(matches!(
            again.restore_recovery(),
            EditResult::Applied { .. } | EditResult::Reviewed { .. }
        ));
        assert_eq!(held(&mut again), kept_case);
        let findings = again.core.review().map(|review| review.findings);
        assert_eq!(
            findings
                .iter()
                .flatten()
                .map(|finding| finding.problem.as_str())
                .collect::<Vec<_>>(),
            ["Vague."]
        );
        again.close();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_review_asked_for_before_it_changed_is_not_saved_with_the_case() {
        let (directory, copy) = scratch("one-save-stale");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        change(&mut desktop);
        review_change(&mut desktop);
        let revision = desktop.core.revision();
        let shown = desktop.core.review_revision().map(|at| at - 1);
        let then = desktop.save_with_review(&copy, revision, false, shown);
        assert!(
            matches!(review_of(&then), Some(SaveResult::Refused { code, .. }) if code == "AF-REPORT-009"),
            "{then:?}"
        );
        assert!(!desktop.is_modified());
        assert!(!directory.join("case.review.json").exists());
        // Refused at once, with no dialog, when a file beside it would be
        // asked about.
        assert!(std::fs::write(directory.join("case.review.json"), b"another file").is_ok());
        change(&mut desktop);
        let revision = desktop.core.revision();
        let then = desktop.save_with_review(&copy, revision, false, shown);
        assert!(
            matches!(review_of(&then), Some(SaveResult::Refused { code, .. }) if code == "AF-REPORT-009"),
            "{then:?}"
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_file_beside_the_case_that_is_not_its_report_is_asked_about() {
        let (directory, copy) = scratch("one-save-ask");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let beside = directory.join("case.review.json");
        assert!(std::fs::write(&beside, b"another file").is_ok());
        review_change(&mut desktop);
        let then = save_both(&mut desktop, &copy, false);
        let SavedThenReview::Ask { saved, start, .. } = then else {
            panic!("not asked: {then:?}");
        };
        assert!(matches!(saved, SaveResult::Saved { .. }));
        assert_eq!(start, beside);
        assert_eq!(std::fs::read(&beside).unwrap_or_default(), b"another file");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn save_as_leaves_no_copy_beside_the_old_file() {
        let (directory, copy) = scratch("one-save-as-copy");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let copy_of = recovery::copy_path(&copy).unwrap_or_default();
        let moved = directory.join("moved.sacm");
        let moved_copy = recovery::copy_path(&moved).unwrap_or_default();
        // The case alone, and the case with its review: either way the
        // old file's copy goes, though the review is not saved by the first.
        for review in [false, true] {
            assert!(desktop.open_path(&copy).is_ok());
            change(&mut desktop);
            review_change(&mut desktop);
            let revision = desktop.core.revision();
            assert!(matches!(desktop.keep_recovery(revision), KeepResult::Kept));
            assert!(copy_of.exists(), "setup: a copy is kept");
            // The review's save refused (asked at a revision since moved on), or made.
            let now = desktop.core.review_revision().unwrap_or_default();
            let review_revision = Some(if review { now } else { now + 1 });
            let then = desktop.save_with_review(&moved, revision, true, review_revision);
            assert!(
                matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
                "{then:?}"
            );
            assert_eq!(desktop.is_review_modified(), !review);
            assert!(!copy_of.exists(), "a copy of work saved in moved.sacm");
            // The review not saved: its copy is beside the new file at once.
            assert_eq!(moved_copy.exists(), !review, "review saved: {review}");
            recovery::remove(&moved);
        }
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_save_that_leaves_the_review_unsaved_keeps_a_copy_of_the_case_as_saved() {
        let (directory, copy) = scratch("one-save-fresh-copy");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        change(&mut desktop);
        review_change(&mut desktop);
        assert!(matches!(
            desktop.keep_recovery(desktop.core.revision()),
            KeepResult::Kept
        ));
        // Changed again, and saved before the page's next copy: the case
        // alone, the review left unsaved.
        change(&mut desktop);
        let revision = desktop.core.revision();
        // The review's save refused: asked at a revision since moved on.
        let stale = desktop.core.review_revision().map(|now| now + 1);
        let then = desktop.save_with_review(&copy, revision, false, stale);
        assert!(
            matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
            "{then:?}"
        );
        assert!(desktop.is_review_modified());
        drop(desktop);
        // The copy found is of the file as saved, not of the case before.
        let mut again = opened(&copy);
        assert!(
            matches!(
                again.recovery_found(),
                Some(FoundRecovery::Found {
                    base_matches: true,
                    ..
                })
            ),
            "{:?}",
            again.recovery_found()
        );
        again.give_up_recovery();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_first_save_of_a_new_case_with_its_review_unsaved_keeps_a_copy_beside_it() {
        let (directory, _) = scratch("one-save-new-case-copy");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(matches!(
            desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
            OpenResult::Opened { .. }
        ));
        let revision = desktop.core.revision();
        let goal = match desktop
            .core
            .add(None, af_api::contract::ElementKind::Goal, revision)
        {
            af_api::contract::EditResult::Applied {
                element: Some(goal),
                ..
            } => goal,
            other => panic!("setup: {other:?}"),
        };
        let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
        let guideline = catalogue
            .review_profiles
            .iter()
            .find(|profile| profile.id == "claim_review")
            .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
            .unwrap_or_else(|| panic!("setup"));
        assert!(matches!(
            desktop
                .core
                .file_finding(&goal, &[guideline], "Vague.", None, None, 1.0),
            af_api::contract::ReviewResult::Done { .. }
        ));
        let saved = directory.join("new.sacm");
        let saved_copy = recovery::copy_path(&saved).unwrap_or_default();
        // Saved, the review's save refused: asked at a revision since moved on.
        let revision = desktop.core.revision();
        let stale = desktop.core.review_revision().map(|now| now + 1);
        let then = desktop.save_with_review(&saved, revision, true, stale);
        assert!(
            matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
            "{then:?}"
        );
        assert!(desktop.is_review_modified());
        assert!(saved_copy.exists(), "a copy beside the new file");
        recovery::remove(&saved);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_report_chosen_for_a_new_case_does_not_stay_linked_after_its_first_save() {
        let (directory, _) = scratch("one-save-new-case-report");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(matches!(
            desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
            OpenResult::Opened { .. }
        ));
        let revision = desktop.core.revision();
        let goal = match desktop
            .core
            .add(None, af_api::contract::ElementKind::Goal, revision)
        {
            af_api::contract::EditResult::Applied {
                element: Some(goal),
                ..
            } => goal,
            other => panic!("setup: {other:?}"),
        };
        let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
        let guideline = catalogue
            .review_profiles
            .iter()
            .find(|profile| profile.id == "claim_review")
            .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
            .unwrap_or_else(|| panic!("setup"));
        assert!(matches!(
            desktop
                .core
                .file_finding(&goal, &[guideline], "Vague.", None, None, 1.0),
            af_api::contract::ReviewResult::Done { .. }
        ));
        // Save Review As… before the case has a file.
        let chosen = directory.join("chosen.review.json");
        let revision = desktop.core.revision();
        let shown = desktop.core.review_revision().unwrap_or_default();
        assert!(matches!(
            desktop.save_review_to(&chosen, revision, shown, 1.0),
            SaveResult::Saved { .. }
        ));
        assert_eq!(desktop.review_path(), Some(chosen.as_path()));
        // The first save, where a file beside the new one is not its report:
        // the saved review is not written there, and the report chosen
        // before is not this file's.
        let saved = directory.join("new.sacm");
        assert!(write_whole(&directory.join("new.review.json"), b"{}").is_ok());
        let revision = desktop.core.revision();
        let shown = desktop.core.review_revision();
        assert!(matches!(
            desktop.save_with_review(&saved, revision, true, shown),
            SavedThenReview::Done(SaveResult::Saved { .. })
        ));
        assert_ne!(desktop.review_path(), Some(chosen.as_path()));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_closing_questions_save_of_the_case_alone_keeps_no_copy_of_the_review() {
        let (directory, copy) = scratch("one-save-closing");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let copy_of = recovery::copy_path(&copy).unwrap_or_default();
        change(&mut desktop);
        review_change(&mut desktop);
        assert!(matches!(
            desktop.keep_recovery(desktop.core.revision()),
            KeepResult::Kept
        ));
        // The review given up in the closing question, then Save: the case alone.
        let revision = desktop.core.revision();
        let then = desktop.save_with_review(&copy, revision, false, None);
        assert!(
            matches!(
                then,
                SavedThenReview::Done(SaveResult::Saved { review: None, .. })
            ),
            "{then:?}"
        );
        assert!(!copy_of.exists(), "no copy of a review given up");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_save_whose_new_copy_cannot_be_written_leaves_no_older_copy() {
        let (directory, copy) = scratch("one-save-copy-fails");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let copy_of = recovery::copy_path(&copy).unwrap_or_default();
        change(&mut desktop);
        review_change(&mut desktop);
        assert!(matches!(
            desktop.keep_recovery(desktop.core.revision()),
            KeepResult::Kept
        ));
        // The copy cannot be written again: its temporary name is taken by
        // a folder, so the write is refused.
        let folder = recovery::working_folder(&copy).unwrap_or_default();
        let blocked = folder.join(format!(".recovery.json.af-save-{}", std::process::id()));
        assert!(std::fs::create_dir_all(&blocked).is_ok());
        // Saved with the review refused (asked for at a revision since
        // moved on): the review stays unsaved, and no copy holds it with the
        // case as saved. The copy from before the save, of an older case,
        // goes (I3).
        let revision = desktop.core.revision();
        let stale = desktop.core.review_revision().map(|now| now + 1);
        let then = desktop.save_with_review(&copy, revision, false, stale);
        assert!(
            matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
            "{then:?}"
        );
        assert!(desktop.is_review_modified());
        assert!(!copy_of.exists(), "no copy of an older case");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_closing_questions_save_over_another_file_leaves_that_files_copy() {
        let (directory, file) = scratch("one-save-closing-theirs");
        crash_after_a_change(&file);
        let theirs = recovery::copy_path(&file).unwrap_or_default();
        let before = std::fs::read(&theirs).unwrap_or_default();
        assert!(!before.is_empty());
        // A new case saved over that file from the closing question: the
        // case alone. The copy is that file's own unsaved work.
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(matches!(
            desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
            OpenResult::Opened { .. }
        ));
        change(&mut desktop);
        let revision = desktop.core.revision();
        let then = desktop.save_with_review(&file, revision, true, None);
        assert!(
            matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
            "{then:?}"
        );
        assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn save_as_to_the_file_it_is_in_is_a_save_and_moves_no_report() {
        let (directory, copy) = scratch("one-save-as-same");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        review_change(&mut desktop);
        // The review saved to a report elsewhere, not beside the case.
        let elsewhere = directory.join("elsewhere.review.json");
        let revision = desktop.core.revision();
        let review_revision = desktop.core.review_revision().unwrap_or_default();
        assert!(matches!(
            desktop.save_review_to(&elsewhere, revision, review_revision, 1.0),
            SaveResult::Saved { .. }
        ));
        // Save As… to the same file: a Save, and the saved review stays in
        // its report.
        let then = save_both(&mut desktop, &copy, true);
        assert!(
            matches!(
                then,
                SavedThenReview::Done(SaveResult::Saved { review: None, .. })
            ),
            "{then:?}"
        );
        assert!(!directory.join("case.review.json").exists());
        assert_eq!(desktop.review_path(), Some(elsewhere.as_path()));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn save_as_puts_the_review_beside_the_new_case() {
        let (directory, copy) = scratch("one-save-as");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        review_change(&mut desktop);
        assert!(matches!(
            save_both(&mut desktop, &copy, false),
            SavedThenReview::Done(SaveResult::Saved {
                review: Some(_),
                ..
            })
        ));
        // Saved, and still the report follows the case to its new file.
        assert!(!desktop.is_review_modified());
        let moved = directory.join("moved.sacm");
        let then = save_both(&mut desktop, &moved, true);
        assert!(
            matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "moved.review.json"),
            "{then:?}"
        );
        let report = directory.join("moved.review.json");
        assert!(report.exists());
        assert_eq!(desktop.review_path(), Some(report.as_path()));
        // Saved As… the same file again: nothing more to write.
        let then = save_both(&mut desktop, &moved, true);
        assert!(review_of(&then).is_none(), "{then:?}");
        // A saved review asked for at a revision since moved on (a proposal
        // opened and closed, a rebase) follows as shown or not at all, and
        // is never said not saved.
        let elsewhere = directory.join("elsewhere.sacm");
        let revision = desktop.core.revision();
        let stale = desktop.core.review_revision().map(|now| now + 1);
        let then = desktop.save_with_review(&elsewhere, revision, true, stale);
        assert!(
            matches!(
                then,
                SavedThenReview::Done(SaveResult::Saved { review: None, .. })
            ),
            "{then:?}"
        );
        assert!(!directory.join("elsewhere.review.json").exists());
        assert!(!desktop.is_review_modified());
        // Its old report stays on disk, not elsewhere.sacm's: the link is dropped.
        assert_eq!(desktop.review_path(), None);
        // Saved, with another file beside the new case: left where it is,
        // and nothing asked.
        let other = directory.join("other.sacm");
        assert!(std::fs::write(directory.join("other.review.json"), b"another file").is_ok());
        let then = save_both(&mut desktop, &other, true);
        assert!(
            matches!(
                then,
                SavedThenReview::Done(SaveResult::Saved { review: None, .. })
            ),
            "{then:?}"
        );
        // Its report is moved.sacm's, not other.sacm's: Save writes it there no more.
        assert_eq!(desktop.review_path(), None);
        let other_report = std::fs::read(directory.join("other.review.json")).unwrap_or_default();
        let moved_report = std::fs::read(&report).unwrap_or_default();
        review_change(&mut desktop);
        let then = save_both(&mut desktop, &other, false);
        assert!(
            matches!(&then, SavedThenReview::Ask { start, .. } if start == &directory.join("other.review.json")),
            "{then:?}"
        );
        assert_eq!(
            std::fs::read(&report).unwrap_or_default(),
            moved_report,
            "moved.review.json untouched"
        );
        assert_eq!(
            std::fs::read(directory.join("other.review.json")).unwrap_or_default(),
            other_report
        );

        // A review with changes goes beside the new case, not to its old report.
        review_change(&mut desktop);
        let again = directory.join("again.sacm");
        let then = save_both(&mut desktop, &again, true);
        assert!(
            matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "again.review.json"),
            "{then:?}"
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// File ▸ Save of the document as it is now, to `path`.
    fn save(desktop: &mut Desktop, path: &Path) -> SaveResult {
        let revision = desktop.core.revision();
        desktop.save_to(path, revision, false)
    }

    #[test]
    fn save_writes_the_file_it_was_opened_from_and_it_reads_back() {
        let (directory, copy) = scratch("save");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        assert_eq!(desktop.save_path(), Some(copy.as_path()));
        change(&mut desktop);
        assert!(desktop.is_modified());

        let saved = save(&mut desktop, &copy);
        assert!(
            matches!(saved, SaveResult::Saved { ref name, .. } if name == "case.sacm.xmi"),
            "{saved:?}"
        );
        assert!(!desktop.is_modified());
        let on_disk = std::fs::read(&copy).unwrap_or_default();
        let WriteResult::Written { xmi, .. } = desktop.core.write() else {
            panic!("not written");
        };
        assert_eq!(on_disk, xmi.as_bytes(), "the file is what the core wrote");
        assert!(strict(&on_disk).is_some());
        // No temporary file is left beside it.
        let left: Vec<_> = std::fs::read_dir(&directory)
            .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
            .unwrap_or_default();
        assert_eq!(left, ["case.sacm.xmi"]);

        // Saved again with no change between: the file Save writes is still
        // the one it last wrote, with what it wrote.
        change(&mut desktop);
        assert!(matches!(
            save(&mut desktop, &copy),
            SaveResult::Saved { .. }
        ));

        // A file gone from disk since has nothing to lose: Save writes it again.
        change(&mut desktop);
        assert!(std::fs::remove_file(&copy).is_ok());
        assert!(matches!(
            save(&mut desktop, &copy),
            SaveResult::Saved { .. }
        ));
        assert!(strict(&std::fs::read(&copy).unwrap_or_default()).is_some());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_save_asked_for_before_the_document_changed_is_not_made() {
        let (directory, copy) = scratch("stale");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let before = std::fs::read(&copy).unwrap_or_default();
        change(&mut desktop);
        let asked = desktop.core.revision();
        // While the save dialog was open, the document changed, or another
        // file was opened: what would be written is not what was asked for.
        change(&mut desktop);
        assert_eq!(
            desktop.save_to(&copy, asked, true),
            SaveResult::Refused {
                code: "AF-SAVE-006".to_owned(),
                document: None
            }
        );
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), before);
        assert!(desktop.is_modified());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_file_changed_on_disk_since_it_was_opened_is_not_overwritten() {
        let (directory, copy) = scratch("changed");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        change(&mut desktop);
        // Another program writes the file meanwhile.
        let theirs = b"<changed by another program/>";
        assert!(std::fs::write(&copy, theirs).is_ok());

        assert_eq!(
            save(&mut desktop, &copy),
            SaveResult::Refused {
                code: "AF-SAVE-004".to_owned(),
                document: None
            }
        );
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), theirs);
        assert!(desktop.is_modified(), "nothing was saved");

        // Save As… to another file still saves, and Save then writes there.
        let other = directory.join("other.sacm.xmi");
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&other, revision, true),
            SaveResult::Saved { ref name, .. } if name == "other.sacm.xmi"
        ));
        assert_eq!(desktop.save_path(), Some(other.as_path()));
        assert_eq!(desktop.recent_files()[0].name, "other.sacm.xmi");
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), theirs);

        // Save As… to the changed file itself: the save dialog asked before
        // replacing it, so it is replaced.
        change(&mut desktop);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&copy, revision, true),
            SaveResult::Saved { .. }
        ));
        assert!(strict(&std::fs::read(&copy).unwrap_or_default()).is_some());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_change_on_disk_of_the_same_length_is_seen_and_a_file_touched_is_not_changed() {
        let (directory, copy) = scratch("same-length");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let ours = std::fs::read(&copy).unwrap_or_default();

        // Rewritten with what it held: not a change, and Save writes.
        assert!(std::fs::write(&copy, &ours).is_ok());
        change(&mut desktop);
        assert!(matches!(
            save(&mut desktop, &copy),
            SaveResult::Saved { .. }
        ));

        // One byte changed, the length the same, straight after the save:
        // the time on disk may not tell it, what it holds does.
        let mut theirs = std::fs::read(&copy).unwrap_or_default();
        let last = theirs.len() - 1;
        theirs[last] = if theirs[last] == b' ' { b'\n' } else { b' ' };
        assert!(std::fs::write(&copy, &theirs).is_ok());
        change(&mut desktop);
        assert_eq!(
            save(&mut desktop, &copy),
            SaveResult::Refused {
                code: "AF-SAVE-004".to_owned(),
                document: None
            }
        );
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), theirs);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_read_only_file_is_not_written() {
        let (directory, copy) = scratch("read-only");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let before = std::fs::read(&copy).unwrap_or_default();
        let set_read_only = |read_only: bool| {
            let mut permissions = std::fs::metadata(&copy).map(|m| m.permissions());
            if let Ok(permissions) = &mut permissions {
                permissions.set_readonly(read_only);
                assert!(std::fs::set_permissions(&copy, permissions.clone()).is_ok());
            }
        };
        set_read_only(true);
        change(&mut desktop);
        let revision = desktop.core.revision();
        // Not by Save, and not by Save As… onto it either: the folder may be
        // writable, but the file is not.
        for chosen in [false, true] {
            assert_eq!(
                desktop.save_to(&copy, revision, chosen),
                SaveResult::Refused {
                    code: "AF-SAVE-005".to_owned(),
                    document: None
                }
            );
        }
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), before);
        assert!(desktop.is_modified());
        set_read_only(false);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(unix)]
    #[test]
    fn a_save_through_a_link_writes_the_file_it_names_and_keeps_its_permissions() {
        use std::os::unix::fs::PermissionsExt as _;
        let (directory, copy) = scratch("link");
        assert!(std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o640)).is_ok());
        let link = directory.join("link.sacm.xmi");
        assert!(std::os::unix::fs::symlink(&copy, &link).is_ok());
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&link).is_ok());
        change(&mut desktop);
        assert!(matches!(
            save(&mut desktop, &link),
            SaveResult::Saved { .. }
        ));
        let linked = std::fs::symlink_metadata(&link).map(|m| m.file_type().is_symlink());
        assert!(matches!(linked, Ok(true)), "the link is still a link");
        let WriteResult::Written { xmi, .. } = desktop.core.write() else {
            panic!("not written");
        };
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), xmi.as_bytes());
        let mode = std::fs::metadata(&copy).map(|m| m.permissions().mode() & 0o777);
        assert!(matches!(mode, Ok(0o640)), "{mode:?}");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_close_is_held_for_the_page_until_the_page_stops_hearing_it() {
        let hold = CloseHold::default();
        assert!(!hold.hold(false), "nothing to lose: the window closes");
        // The page hears each close held, asks, and the user cancels.
        assert!(hold.hold(true));
        hold.heard();
        assert!(hold.hold(true));
        hold.heard();
        // The page has stopped: the close held last was not heard, so the
        // next one closes the window rather than leave it stuck open.
        assert!(hold.hold(true));
        assert!(!hold.hold(true));
        // A page that hears again holds again.
        hold.heard();
        assert!(hold.hold(true));
    }

    #[test]
    fn a_close_with_an_edit_queued_and_the_lock_free_is_held_for_the_page() {
        // P4: the main thread has handed an edit to the commands' thread,
        // which is still busy with the command before it: the lock is free
        // and the case still saved, but the edit is on its way. Closed now,
        // the window must wait for the page, which asks once it is made.
        let (directory, copy) = scratch("queued-edit");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        let state = std::sync::Arc::new(Mutex::new(desktop));
        let (open, gate) = std::sync::mpsc::channel::<()>();
        let (done, made) = std::sync::mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let queue =
            off_main::Queue::start("test-commands", move |job: Box<dyn FnOnce() + Send>| {
                job();
            })
            .unwrap();
        // The command before: held until the test lets it go.
        queue
            .push(Box::new(move || {
                let _ = gate.lock().unwrap().recv();
            }))
            .ok()
            .unwrap();
        let editing = std::sync::Arc::clone(&state);
        queue
            .push(Box::new(move || {
                change(&mut editing.lock().unwrap());
                done.send(()).unwrap();
            }))
            .ok()
            .unwrap();
        {
            let now = state.try_lock().expect("the lock is free");
            assert!(!now.is_modified() && !now.is_review_modified());
        }
        assert!(close_wants_asking(&state));
        assert!(CloseHold::default().hold(close_wants_asking(&state)));
        // What the page then reads after the commands on their way: the
        // edit, to ask about.
        open.send(()).unwrap();
        made.recv_timeout(std::time::Duration::from_secs(20))
            .unwrap();
        assert!(state.lock().unwrap().is_modified());
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_save_the_system_refuses_leaves_the_file_as_it_was() {
        let (directory, copy) = scratch("refused");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(&copy).is_ok());
        change(&mut desktop);
        // A folder where the file would go: the rename over it fails.
        let blocked = directory.join("blocked.sacm.xmi");
        assert!(std::fs::create_dir_all(blocked.join("inside")).is_ok());
        let revision = desktop.core.revision();
        assert_eq!(
            desktop.save_to(&blocked, revision, true),
            SaveResult::Refused {
                code: "AF-SAVE-005".to_owned(),
                document: None
            }
        );
        assert!(blocked.join("inside").is_dir(), "what was there is there");
        assert!(desktop.is_modified());
        assert_eq!(desktop.save_path(), Some(copy.as_path()));
        let mut left: Vec<_> = std::fs::read_dir(&directory)
            .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
            .unwrap_or_default();
        left.sort();
        assert_eq!(
            left,
            ["blocked.sacm.xmi", "case.sacm.xmi"],
            "no temporary file"
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_dropped_file_has_no_path_to_save_to_and_close_forgets_the_path() {
        let (directory, copy) = scratch("unplaced");
        let (mut desktop, _) = Desktop::start(&Args::default());
        let bytes = std::fs::read(&copy).unwrap_or_default();
        assert!(matches!(
            desktop.open_unplaced(&bytes),
            OpenResult::Opened { .. }
        ));
        assert_eq!(desktop.save_path(), None, "Save is Save As…");
        assert!(desktop.open_path(&copy).is_ok());
        assert_eq!(desktop.save_path(), Some(copy.as_path()));
        desktop.close();
        assert_eq!(desktop.save_path(), None);
        assert_eq!(
            save(&mut desktop, &copy),
            SaveResult::Refused {
                code: "AF-SAVE-001".to_owned(),
                document: None
            }
        );
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), bytes);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_fonts_arrive_as_one_body_with_their_lengths() {
        let read =
            |name: &str| std::fs::read(testdata(&format!("fonts/{name}"))).unwrap_or_default();
        let faces = [
            read("IBMPlexSans-Regular.ttf"),
            read("IBMPlexSans-SemiBold.ttf"),
            read("AFTestSansJP-Regular.ttf"),
            read("AFTestSansJP-SemiBold.ttf"),
            read("IBMPlexMono-Regular.ttf"),
        ];
        let body = faces.concat();
        let lengths: Vec<String> = faces.iter().map(|face| face.len().to_string()).collect();
        assert!(unpack_fonts(&body, &lengths.join(",")).is_ok());
        assert_eq!(
            unpack_fonts(&body, "1,2,3").err().as_deref(),
            Some("font-lengths")
        );
        // The Mono face replaced by bytes that are not a font: named.
        let mut broken = faces[..4].concat();
        broken.extend_from_slice(b"not a font");
        let mut lengths = lengths[..4].to_vec();
        lengths.push("10".to_owned());
        assert_eq!(
            unpack_fonts(&broken, &lengths.join(",")).err().as_deref(),
            Some("font-unreadable:MonoRegular")
        );
    }

    /// A desktop with the file at `path` opened, as the open dialog or a
    /// recent file opens it.
    fn opened(path: &Path) -> Desktop {
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(desktop.open_path(path).is_ok());
        desktop
    }

    /// #1027 (4): Save As… on a GSN Metamodel file, open read-only, is
    /// refused before its dialog opens, whatever the page has read of the
    /// history; a file that can be edited asks where.
    #[test]
    fn a_read_only_file_is_refused_before_the_save_dialog() {
        let read_only = opened(&testdata("sacm/gsn-metamodel.xmi"));
        assert_eq!(
            read_only.refused_before_asking(),
            Some(SaveResult::Refused {
                code: "AF-SAVE-013".to_owned(),
                document: None,
            })
        );
        let editable = opened(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
        assert_eq!(editable.refused_before_asking(), None);
    }

    /// A finding on `node` under the claim review's first guideline: a
    /// change to the review.
    fn finding_on(desktop: &mut Desktop, node: &str) {
        let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
        let guideline = catalogue
            .review_profiles
            .iter()
            .find(|profile| profile.id == "claim_review")
            .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
            .unwrap_or_else(|| panic!("setup"));
        assert!(matches!(
            desktop
                .core
                .file_finding(node, &[guideline], "Vague.", None, None, 1.0),
            af_api::contract::ReviewResult::Done { .. }
        ));
    }

    fn refusal(written: &af_api::agents::SaveWritten) -> Option<&str> {
        written
            .refused
            .as_ref()
            .map(|refused| refused.code.as_str())
    }

    /// An agent's save (SG6) writes the case only where File ▸ Save does: a
    /// recovery copy restored over a file another program changed is saved
    /// with Save As… alone (R6), so it is refused, and the file is kept.
    #[test]
    fn an_agents_save_never_writes_a_restored_copy_over_a_newer_file() {
        let (directory, file) = scratch("agent-save-restored");
        crash_after_a_change(&file);
        let theirs = std::fs::read(testdata("sacm/sample.sacm.xmi")).unwrap_or_default();
        assert!(write_whole(&file, &theirs).is_ok());
        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(desktop.save_path(), None);
        let written = desktop.agent_save(false);
        assert_eq!(refusal(&written), Some("AF-MCP-033"), "{written:?}");
        assert_eq!(written.case, None);
        assert_eq!(std::fs::read(&file).ok(), Some(theirs));
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// A GSN Metamodel file open read-only is never saved over, but its
    /// review is, as File ▸ Save Review writes it.
    #[test]
    fn an_agent_saves_the_review_of_a_read_only_file() {
        let (directory, _) = scratch("agent-save-read-only");
        let file = directory.join("gsn-metamodel.xmi");
        assert!(std::fs::copy(testdata("sacm/gsn-metamodel.xmi"), &file).is_ok());
        let original = std::fs::read(&file).unwrap_or_default();
        let mut desktop = opened(&file);
        finding_on(&mut desktop, "G1");
        let written = desktop.agent_save(false);
        assert_eq!(refusal(&written), None, "{written:?}");
        assert_eq!(written.case, None);
        assert!(written.review.is_some(), "{written:?}");
        assert!(directory.join("gsn-metamodel.review.json").is_file());
        assert_eq!(std::fs::read(&file).ok(), Some(original));
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// What the import of the GSN Metamodel file open read-only makes, as
    /// XMI (GF-2).
    fn made(desktop: &Desktop) -> String {
        match desktop.core.import_gsn_metamodel() {
            ImportResult::Written { xmi } => xmi,
            ImportResult::Refused { refusals } => panic!("{refusals:?}"),
        }
    }

    fn import_refusal(opened: &Result<ImportOpened, String>) -> Option<&str> {
        match opened {
            Ok(ImportOpened::Refused { refusals }) => Some(refusals[0].code.as_str()),
            _ => None,
        }
    }

    /// GF-2: the save dialog of an import starts beside the file imported,
    /// with its name as `.sacm`, or `-imported.sacm` when that is its own.
    #[test]
    fn an_import_is_offered_beside_the_file_with_another_name() {
        let (directory, _) = scratch("import-name");
        let file = directory.join("argument.xmi");
        assert!(std::fs::copy(testdata("sacm/gsn-metamodel-import.xmi"), &file).is_ok());
        assert_eq!(
            opened(&file).import_start(),
            Some(directory.join("argument.sacm"))
        );
        let own = directory.join("argument.sacm");
        assert!(std::fs::copy(testdata("sacm/gsn-metamodel-import.xmi"), &own).is_ok());
        assert_eq!(
            opened(&own).import_start(),
            Some(directory.join("argument-imported.sacm"))
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// GF-2: the case imported is written to the file chosen and opened in
    /// place of the file read-only, which is left as it was; Save writes
    /// the new file from then on.
    #[test]
    fn an_import_writes_a_new_file_and_opens_it() {
        let (directory, _) = scratch("import-writes");
        let file = directory.join("argument.xmi");
        assert!(std::fs::copy(testdata("sacm/gsn-metamodel-import.xmi"), &file).is_ok());
        let original = std::fs::read(&file).unwrap_or_default();
        let mut desktop = opened(&file);
        let made = made(&desktop);
        let path = directory.join("argument.sacm");
        let imported = desktop.import_to(&path, &made, &mut Unwatched);
        let Ok(ImportOpened::Imported { file: opened }) = imported else {
            panic!("{imported:?}");
        };
        assert_eq!(opened.name, "argument.sacm");
        assert!(matches!(opened.result, OpenResult::Opened { .. }));
        assert_eq!(desktop.core.history().read_only, None);
        assert_eq!(desktop.save_path(), Some(path.as_path()));
        assert_eq!(std::fs::read_to_string(&path).ok(), Some(made));
        assert_eq!(std::fs::read(&file).ok(), Some(original));
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// GF-2, GM5: the import never writes over the file it is read from,
    /// and writes nothing when the file open no longer makes what was
    /// asked to be written.
    #[test]
    fn an_import_over_its_own_file_or_of_another_is_refused() {
        let (directory, _) = scratch("import-refused");
        let file = directory.join("argument.xmi");
        assert!(std::fs::copy(testdata("sacm/gsn-metamodel-import.xmi"), &file).is_ok());
        let original = std::fs::read(&file).unwrap_or_default();
        let mut desktop = opened(&file);
        let made = made(&desktop);
        let over = desktop.import_to(&file, &made, &mut Unwatched);
        assert_eq!(import_refusal(&over), Some("AF-IMPORT-009"), "{over:?}");
        assert_eq!(std::fs::read(&file).ok(), Some(original));
        let path = directory.join("argument.sacm");
        let other = desktop.import_to(&path, "<other/>", &mut Unwatched);
        assert_eq!(import_refusal(&other), Some("AF-SAVE-006"), "{other:?}");
        assert!(!path.exists());
        assert!(desktop.core.history().read_only.is_some());
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// A case with no file whose review was saved to a report: the review
    /// is saved there, and the case refused in the same answer.
    #[test]
    fn an_agent_saves_the_review_of_a_case_with_no_file_to_its_report() {
        let (directory, _) = scratch("agent-save-no-file");
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(matches!(
            desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
            OpenResult::Opened { .. }
        ));
        let revision = desktop.core.revision();
        let goal = match desktop
            .core
            .add(None, af_api::contract::ElementKind::Goal, revision)
        {
            af_api::contract::EditResult::Applied {
                element: Some(goal),
                ..
            } => goal,
            other => panic!("setup: {other:?}"),
        };
        finding_on(&mut desktop, &goal);
        let report = directory.join("chosen.review.json");
        let review_revision = desktop.core.review_revision().unwrap_or_default();
        assert!(matches!(
            desktop.save_review_to(&report, desktop.core.revision(), review_revision, 1.0),
            SaveResult::Saved { .. }
        ));
        let before = std::fs::read(&report).unwrap_or_default();
        finding_on(&mut desktop, &goal);
        let written = desktop.agent_save(false);
        assert_eq!(refusal(&written), Some("AF-MCP-033"), "{written:?}");
        assert_eq!(written.case, None);
        assert_eq!(written.review.as_deref(), Some("chosen.review.json"));
        assert_ne!(std::fs::read(&report).unwrap_or_default(), before);
        assert!(!desktop.is_review_modified());
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// P1, proposed and closed: a top-level Goal added, for the user to accept.
    fn proposed(desktop: &mut Desktop) {
        assert!(matches!(
            desktop.core.start_proposal(None, Some("Claude"), 1.0),
            EditResult::Shown { .. }
        ));
        change(desktop);
        assert!(matches!(
            desktop.core.close_proposal(2.0),
            EditResult::Shown { .. }
        ));
    }

    /// Save on accept (SG9): accepts P1, then saves as the page's setting asks.
    fn accept_saving(desktop: &mut Desktop) -> (EditResult, Option<SaveResult>) {
        let edit = desktop.core.accept_proposal("P1", None, Some("Ana"), 3.0);
        let save = desktop.save_after_accept(&edit);
        (edit, save)
    }

    /// SG9: an accept with the setting on saves the case and its review,
    /// as File ▸ Save does after SG5, with no dialog: both files hold what
    /// was accepted, and nothing is left unsaved.
    #[test]
    fn saving_on_accept_writes_the_case_and_its_review() {
        let (directory, file) = scratch("accept-saving");
        let before = std::fs::read(&file).unwrap_or_default();
        let mut desktop = opened(&file);
        proposed(&mut desktop);
        let (edit, save) = accept_saving(&mut desktop);
        assert!(matches!(edit, EditResult::Applied { .. }), "{edit:?}");
        match save {
            Some(SaveResult::Saved {
                ref name,
                review: Some(ref review),
                ..
            }) => {
                assert_eq!(name, "case.sacm.xmi");
                assert!(
                    matches!(review.as_ref(), SaveResult::Saved { name, .. } if name == "case.review.json"),
                    "{review:?}"
                );
            }
            other => panic!("not saved with its review: {other:?}"),
        }
        assert_ne!(std::fs::read(&file).unwrap_or_default(), before);
        let report =
            std::fs::read_to_string(directory.join("case.review.json")).unwrap_or_default();
        assert!(report.contains("\"accepted\""), "{report}");
        assert!(!desktop.is_modified());
        assert!(!desktop.is_review_modified());
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// SG9: an accept the core refuses saves nothing.
    #[test]
    fn an_accept_refused_saves_nothing() {
        let (directory, file) = scratch("accept-refused");
        let before = std::fs::read(&file).unwrap_or_default();
        let mut desktop = opened(&file);
        let edit = desktop.core.accept_proposal("P9", None, None, 3.0);
        assert!(matches!(edit, EditResult::Refused { .. }), "{edit:?}");
        assert_eq!(desktop.save_after_accept(&edit), None);
        assert_eq!(std::fs::read(&file).unwrap_or_default(), before);
        assert!(!directory.join("case.review.json").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// SG9: a case with no file is not saved, as Save would ask where; the
    /// accept stays made, and the case and review stay unsaved.
    #[test]
    fn saving_on_accept_of_a_case_with_no_file_keeps_the_accept() {
        let (mut desktop, _) = Desktop::start(&Args::default());
        assert!(matches!(
            desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
            OpenResult::Opened { .. }
        ));
        proposed(&mut desktop);
        let revision = desktop.core.revision();
        let (edit, save) = accept_saving(&mut desktop);
        assert!(
            matches!(edit, EditResult::Applied { revision: made, .. } if made > revision),
            "{edit:?}"
        );
        assert_eq!(
            save,
            Some(SaveResult::Refused {
                code: "AF-SAVE-014".to_owned(),
                document: None,
            })
        );
        assert!(desktop.is_modified());
        assert!(desktop.is_review_modified());
    }

    /// SG9: a recovery copy restored over a file another program changed
    /// (R6) is saved only by Save As…: refused as a file changed on disk,
    /// not as a case with no file, and the file is kept.
    #[test]
    fn saving_on_accept_of_a_copy_restored_over_a_newer_file_says_it_changed() {
        let (directory, file) = scratch("accept-restored");
        crash_after_a_change(&file);
        let theirs = std::fs::read(testdata("sacm/sample.sacm.xmi")).unwrap_or_default();
        assert!(write_whole(&file, &theirs).is_ok());
        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(desktop.save_path(), None);
        proposed(&mut desktop);
        let (edit, save) = accept_saving(&mut desktop);
        assert!(matches!(edit, EditResult::Applied { .. }), "{edit:?}");
        assert!(
            matches!(save, Some(SaveResult::Refused { ref code, .. }) if code == "AF-SAVE-004"),
            "{save:?}"
        );
        assert_eq!(std::fs::read(&file).ok(), Some(theirs));
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// SG9: a file changed on disk is not written over, and the accept
    /// stays made: the status says both.
    #[test]
    fn saving_on_accept_never_writes_over_a_file_changed_on_disk() {
        let (directory, file) = scratch("accept-changed");
        let mut desktop = opened(&file);
        proposed(&mut desktop);
        let theirs = std::fs::read(testdata("sacm/sample.sacm.xmi")).unwrap_or_default();
        assert!(write_whole(&file, &theirs).is_ok());
        let (edit, save) = accept_saving(&mut desktop);
        assert!(matches!(edit, EditResult::Applied { .. }), "{edit:?}");
        assert!(
            matches!(save, Some(SaveResult::Refused { ref code, .. }) if code == "AF-SAVE-004"),
            "{save:?}"
        );
        assert_eq!(std::fs::read(&file).ok(), Some(theirs));
        assert!(desktop.is_modified());
        assert!(!directory.join("case.review.json").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// SG9: where Save would ask where the review goes (another file beside
    /// the case), nothing is asked: the case is saved and the review not
    /// (AF-REPORT-015), and the other file is left as it was.
    #[test]
    fn saving_on_accept_asks_nothing_where_the_report_goes() {
        let (directory, file) = scratch("accept-report-taken");
        let other = directory.join("case.review.json");
        assert!(std::fs::write(&other, b"not this review").is_ok());
        let mut desktop = opened(&file);
        proposed(&mut desktop);
        let (_, save) = accept_saving(&mut desktop);
        match save {
            Some(SaveResult::Saved {
                review: Some(ref review),
                ..
            }) => assert!(
                matches!(review.as_ref(), SaveResult::Refused { code, .. } if code == "AF-REPORT-015"),
                "{review:?}"
            ),
            other => panic!("the case not saved alone: {other:?}"),
        }
        assert!(!desktop.is_modified());
        assert!(desktop.is_review_modified());
        assert_eq!(
            std::fs::read(&other).ok(),
            Some(b"not this review".to_vec())
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    fn keep(desktop: &mut Desktop) -> KeepResult {
        let revision = desktop.core.revision();
        desktop.keep_recovery(revision)
    }

    /// Edits the file at `path` and keeps a copy, then ends without a close:
    /// what a crash leaves.
    fn crash_after_a_change(path: &Path) -> String {
        let mut desktop = opened(path);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let WriteResult::Written { xmi, .. } = desktop.core.write() else {
            panic!("not written");
        };
        xmi
    }

    #[test]
    fn a_copy_is_kept_while_changes_are_not_saved_and_goes_with_a_save() {
        let (directory, file) = scratch("recovery-save");
        let folder = directory.join("case.sacm.xmi.af");
        let mut desktop = opened(&file);
        // Nothing to keep for a file as saved.
        assert_eq!(keep(&mut desktop), KeepResult::Removed);
        assert!(!folder.exists());
        change(&mut desktop);
        // A revision that is no longer current is not kept.
        assert_eq!(desktop.keep_recovery(1), KeepResult::Skipped);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert!(folder.join("recovery.json").is_file());
        assert!(matches!(
            save(&mut desktop, &file),
            SaveResult::Saved { .. }
        ));
        assert!(!folder.exists(), "the copy and its folder go with a save");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn undo_back_to_the_saved_state_removes_the_copy() {
        let (directory, file) = scratch("recovery-undo");
        let mut desktop = opened(&file);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert!(matches!(desktop.core.undo(), EditResult::Applied { .. }));
        assert_eq!(keep(&mut desktop), KeepResult::Removed);
        assert!(!directory.join("case.sacm.xmi.af").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_a_crash_left_is_offered_and_restored_as_one_change() {
        let (directory, file) = scratch("recovery-crash");
        let edited = crash_after_a_change(&file);

        let mut desktop = opened(&file);
        let Some(FoundRecovery::Found {
            name, base_matches, ..
        }) = desktop.recovery_found()
        else {
            panic!("no copy offered");
        };
        assert_eq!(name, "case.sacm.xmi");
        assert!(base_matches);
        // Asked again, it is still to decide; nothing is written over it.
        assert!(desktop.recovery_found().is_some());
        assert_eq!(keep(&mut desktop), KeepResult::Skipped);

        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        let WriteResult::Written { xmi, .. } = desktop.core.write() else {
            panic!("not written");
        };
        assert_eq!(xmi, edited, "restored to another document");
        assert!(desktop.is_modified());
        assert_eq!(desktop.recovery_found(), None);
        // The file holds what the changes began from: Save writes it.
        assert_eq!(desktop.save_path(), Some(file.as_path()));
        // The copy is the session's now.
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        // Undo shows the file as saved, and the copy goes.
        assert!(matches!(desktop.core.undo(), EditResult::Applied { .. }));
        assert!(!desktop.is_modified());
        assert_eq!(keep(&mut desktop), KeepResult::Removed);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_closing_questions_save_leaves_a_copy_found_and_not_decided() {
        let (directory, file) = scratch("recovery-closing-found");
        crash_after_a_change(&file);
        let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
        let mut desktop = opened(&file);
        assert!(desktop.recovery_found().is_some());
        change(&mut desktop);
        let revision = desktop.core.revision();
        // The case alone, from the closing question: the copy found is not
        // this session's to remove until it is decided on.
        let then = desktop.save_with_review(&file, revision, false, None);
        assert!(
            matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
            "{then:?}"
        );
        assert!(copy.is_file());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_found_stays_when_the_file_is_closed_and_goes_when_discarded() {
        let (directory, file) = scratch("recovery-discard");
        crash_after_a_change(&file);
        let copy = directory.join("case.sacm.xmi.af").join("recovery.json");

        let mut desktop = opened(&file);
        assert!(desktop.recovery_found().is_some());
        desktop.close();
        assert!(copy.is_file(), "closed before deciding: the copy stays");
        desktop.end();
        assert!(copy.is_file(), "the window's end leaves it too");

        let mut desktop = opened(&file);
        assert!(desktop.recovery_found().is_some());
        desktop.discard_recovery();
        assert_eq!(desktop.recovery_found(), None);
        assert!(!directory.join("case.sacm.xmi.af").exists());
        assert!(!desktop.is_modified());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn changes_given_up_by_close_another_file_or_the_window_take_their_copy() {
        let (directory, file) = scratch("recovery-give-up");
        let folder = directory.join("case.sacm.xmi.af");
        let other = directory.join("other.sacm.xmi");
        assert!(std::fs::copy(&file, &other).is_ok());

        let mut desktop = opened(&file);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        desktop.close();
        assert!(!folder.exists(), "Close after Don't save");

        let mut desktop = opened(&file);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert!(desktop.open_path(&other).is_ok());
        assert!(!folder.exists(), "another file opened after Don't save");

        let mut desktop = opened(&file);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        desktop.choose_quit();
        desktop.end();
        assert!(!folder.exists(), "the window closed after Don't save");
        // A copy asked for after the window's end is not kept.
        assert_eq!(keep(&mut desktop), KeepResult::Skipped);
        assert!(!folder.exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_window_that_ends_without_the_question_answered_keeps_the_copy() {
        let (directory, file) = scratch("recovery-unheard");
        let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
        // The page had stopped: the second close was not held, so nobody
        // chose to lose the changes.
        let mut desktop = opened(&file);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        desktop.end();
        assert!(copy.is_file(), "kept, as a crash keeps it");
        assert_eq!(keep(&mut desktop), KeepResult::Skipped);
        // No changes not saved, though the page had not yet removed their
        // copy: the window's end, unasked, takes it.
        let mut desktop = opened(&file);
        desktop.discard_recovery();
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert!(matches!(desktop.core.undo(), EditResult::Applied { .. }));
        assert!(copy.is_file());
        desktop.end();
        assert!(!copy.exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_window_that_ends_unasked_keeps_a_copy_held_for_findings() {
        // FI12: no changes not saved, but the review has findings, which
        // nothing else keeps.
        let (directory, file) = scratch("recovery-findings");
        let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
        let mut desktop = opened(&file);
        let guideline = desktop
            .core
            .guidelines()
            .and_then(|catalogue| {
                catalogue
                    .profiles
                    .into_iter()
                    .find(|profile| profile.id == "claim_review")
            })
            .and_then(|profile| profile.guideline_ids.into_iter().next())
            .unwrap_or_else(|| panic!("setup: claim_review"));
        assert!(matches!(
            desktop
                .core
                .file_finding("cl_top", &[guideline], "Vague.", None, None, 0.0),
            af_api::contract::ReviewResult::Done { .. }
        ));
        assert!(!desktop.is_modified());
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        desktop.end();
        assert!(copy.is_file(), "the findings' copy is kept");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_window_that_ends_unasked_keeps_a_copy_held_for_a_proposal() {
        // PP11: the case unchanged, a proposal kept and nothing else.
        let (directory, file) = scratch("recovery-proposal");
        let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.core.start_proposal(None, None, 0.0),
            EditResult::Shown { .. }
        ));
        assert!(matches!(
            desktop.core.set_text(
                "cl_top",
                af_api::contract::TextField::Statement,
                "Proposed."
            ),
            EditResult::Applied { .. }
        ));
        assert!(matches!(
            desktop.core.close_proposal(0.0),
            EditResult::Shown { .. }
        ));
        assert!(!desktop.is_modified());
        assert!(desktop.core.has_findings(), "a proposal is held");
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        desktop.end();
        assert!(copy.is_file(), "the proposal's copy is kept");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn save_as_over_another_file_leaves_that_files_copy() {
        let (directory, file) = scratch("recovery-save-as");
        let other = directory.join("other.sacm.xmi");
        assert!(std::fs::copy(&file, &other).is_ok());
        crash_after_a_change(&other);
        let theirs = directory.join("other.sacm.xmi.af").join("recovery.json");
        assert!(theirs.is_file());

        let mut desktop = opened(&file);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&other, revision, true),
            SaveResult::Saved { .. }
        ));
        // This session's copy goes; the other file's unsaved work stays,
        // while nothing of this case is left unsaved.
        assert!(!directory.join("case.sacm.xmi.af").exists());
        assert!(theirs.is_file());
        let before = std::fs::read(&theirs).unwrap_or_default();
        // With the review not saved too: Save As… over the other file keeps
        // no copy over its own. The review stays unsaved and shown, for the
        // closing question; the page's next keep sets it aside first
        // (#1062).
        let mut desktop = opened(&file);
        change(&mut desktop);
        review_change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let revision = desktop.core.revision();
        let stale = desktop.core.review_revision().map(|now| now + 1);
        assert!(matches!(
            desktop.save_with_review(&other, revision, true, stale),
            SavedThenReview::Done(SaveResult::Saved { .. })
        ));
        assert!(desktop.is_review_modified());
        assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
        assert!(!directory.join("case.sacm.xmi.af").exists());
        // Saved again to that file, the review still refused: no copy over its own.
        let revision = desktop.core.revision();
        let stale = desktop.core.review_revision().map(|now| now + 1);
        assert!(matches!(
            desktop.save_with_review(&other, revision, false, stale),
            SavedThenReview::Done(SaveResult::Saved { .. })
        ));
        assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
        // The closing question's Save of the case alone: its copy is not removed.
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_with_review(&other, revision, false, None),
            SavedThenReview::Done(SaveResult::Saved { .. })
        ));
        assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn save_as_with_the_review_over_another_files_copy_leaves_that_copy() {
        let (directory, file) = scratch("recovery-save-as-review");
        let other = directory.join("other.sacm.xmi");
        assert!(std::fs::copy(&file, &other).is_ok());
        crash_after_a_change(&other);
        let theirs = directory.join("other.sacm.xmi.af").join("recovery.json");
        let before = std::fs::read(&theirs).unwrap_or_default();
        assert!(!before.is_empty());

        // The case not changed, its review not saved; Save As… onto the
        // other file, no report beside it: the review is written there,
        // and nothing of this case is left unsaved.
        let mut desktop = opened(&file);
        review_change(&mut desktop);
        let revision = desktop.core.revision();
        let shown = desktop.core.review_revision();
        assert!(matches!(
            desktop.save_with_review(&other, revision, true, shown),
            SavedThenReview::Done(SaveResult::Saved {
                review: Some(_),
                ..
            })
        ));
        assert!(directory.join("other.review.json").is_file());
        assert!(!desktop.is_modified() && !desktop.is_review_modified());
        // The other file's own unsaved work stays, through the review's
        // save, Save Review again, a keep with nothing to keep, and close.
        assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
        review_change(&mut desktop);
        let revision = desktop.core.revision();
        let shown = desktop.core.review_revision().unwrap_or_default();
        let report = directory.join("other.review.json");
        assert!(matches!(
            desktop.save_review_to(&report, revision, shown, 1.0),
            SaveResult::Saved { .. }
        ));
        assert_eq!(keep(&mut desktop), KeepResult::Removed);
        // Saved on to a third file with the review unsaved, and closed.
        change(&mut desktop);
        review_change(&mut desktop);
        let third = directory.join("third.sacm.xmi");
        let revision = desktop.core.revision();
        let shown = desktop.core.review_revision();
        assert!(matches!(
            desktop.save_with_review(&third, revision, true, shown),
            SavedThenReview::Done(SaveResult::Saved { .. })
        ));
        desktop.close();
        assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// The copies set aside in `folder` as another session's earlier work
    /// (#1062), with what each holds.
    fn earlier_copies(folder: &Path) -> Vec<Vec<u8>> {
        std::fs::read_dir(folder)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter(|entry| {
                        entry
                            .file_name()
                            .to_string_lossy()
                            .starts_with("recovery.earlier-")
                    })
                    .map(|entry| std::fs::read(entry.path()).unwrap_or_default())
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn the_keep_after_save_as_over_another_files_copy_sets_that_copy_aside() {
        let (directory, file) = scratch("recovery-save-as-keep");
        let other = directory.join("other.sacm.xmi");
        assert!(std::fs::copy(&file, &other).is_ok());
        crash_after_a_change(&other);
        let folder = directory.join("other.sacm.xmi.af");
        let theirs = folder.join("recovery.json");
        let before = std::fs::read(&theirs).unwrap_or_default();
        assert!(!before.is_empty());

        let mut desktop = opened(&file);
        change(&mut desktop);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&other, revision, true),
            SaveResult::Saved { .. }
        ));
        assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
        // The next change, kept by the page's timer a second later: this
        // session's copy is kept beside the file it saves to, and the other
        // session's unsaved work is set aside whole, not written over.
        // The status says so (#1088).
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::SetAside);
        let ours = std::fs::read(&theirs).unwrap_or_default();
        assert!(ours != before, "this session's copy is kept");
        assert!(earlier_copies(&folder) == vec![before.clone()]);
        // From then on the copy is this session's own: kept again over
        // itself, nothing more set aside, and removed once all is saved,
        // the earlier work staying.
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert!(earlier_copies(&folder) == vec![before.clone()]);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&other, revision, false),
            SaveResult::Saved { .. }
        ));
        assert_eq!(keep(&mut desktop), KeepResult::Removed);
        assert!(!theirs.exists());
        assert!(earlier_copies(&folder) == vec![before]);
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// Edits the file at `path` `changes` times and keeps a copy, ends
    /// without a close, and sets the copy aside as an earlier session's at
    /// `time` (#1062): what a crash and then another session's Save As…
    /// over the file leave. Answers what the copy holds.
    fn set_aside_after(path: &Path, changes: usize, time: u64) -> String {
        let mut desktop = opened(path);
        for _ in 0..changes {
            change(&mut desktop);
        }
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let WriteResult::Written { xmi, .. } = desktop.core.write() else {
            panic!("not written");
        };
        assert!(recovery::set_aside_earlier(path, time).is_some());
        xmi
    }

    /// What the open case holds, as written.
    fn held(desktop: &mut Desktop) -> String {
        let WriteResult::Written { xmi, .. } = desktop.core.write() else {
            panic!("not written");
        };
        xmi
    }

    #[test]
    fn copies_set_aside_are_offered_after_the_files_own_newest_first() {
        let (directory, file) = scratch("recovery-earlier-order");
        let folder = directory.join("case.sacm.xmi.af");
        let oldest = set_aside_after(&file, 1, 100);
        let newest = set_aside_after(&file, 2, 200);
        crash_after_a_change(&file);
        assert!(oldest != newest);

        let mut desktop = opened(&file);
        // The file's own first; nothing more while it is undecided.
        assert!(matches!(
            desktop.recovery_found(),
            Some(FoundRecovery::Found { .. })
        ));
        assert_eq!(desktop.recovery_next(), None);
        desktop.discard_recovery();
        assert!(!folder.join("recovery.json").exists());
        // Then the newest set aside, offered as a copy found is: kept from
        // being written over, and left by a close.
        assert!(matches!(
            desktop.recovery_next(),
            Some(FoundRecovery::Found { .. })
        ));
        // Asked again while it is undecided (a page loaded again), the
        // same one, as one set aside; the file's own question has none.
        assert_eq!(desktop.recovery_next(), desktop.found_said.clone());
        assert_eq!(desktop.recovery_found(), None);
        assert_eq!(keep(&mut desktop), KeepResult::Skipped);
        desktop.close();
        assert!(folder.join("recovery.earlier-200.json").is_file());

        let mut desktop = opened(&file);
        assert_eq!(desktop.recovery_found(), None);
        assert!(desktop.recovery_next().is_some());
        // Discarded, it alone goes; the next is the older one.
        desktop.discard_recovery();
        assert!(!folder.join("recovery.earlier-200.json").exists());
        assert!(folder.join("recovery.earlier-100.json").is_file());
        assert!(desktop.recovery_next().is_some());
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(held(&mut desktop), oldest, "the oldest restored");
        assert!(desktop.is_modified());
        assert_eq!(desktop.recovery_next(), None);
        // Put back as the file's copy, the session's now, as a restored
        // copy is: written over by the next keep, and gone with a save.
        assert!(!folder.join("recovery.earlier-100.json").exists());
        assert!(folder.join("recovery.json").is_file());
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&file, revision, false),
            SaveResult::Saved { .. }
        ));
        assert!(!folder.exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_set_aside_restores_the_case_and_its_review() {
        let (directory, file) = scratch("recovery-earlier-review");
        let mut desktop = opened(&file);
        change(&mut desktop);
        review_change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let edited = held(&mut desktop);
        assert!(recovery::set_aside_earlier(&file, 5).is_some());

        let mut desktop = opened(&file);
        assert_eq!(desktop.recovery_found(), None);
        let Some(FoundRecovery::Found { findings, .. }) = desktop.recovery_next() else {
            panic!("not offered");
        };
        assert_eq!(findings, 1);
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(held(&mut desktop), edited);
        assert!(desktop.is_review_modified(), "its review restored (FI12)");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn restoring_one_leaves_the_others_set_aside_for_the_next_open() {
        let (directory, file) = scratch("recovery-earlier-restore");
        let folder = directory.join("case.sacm.xmi.af");
        set_aside_after(&file, 1, 100);
        let newest = set_aside_after(&file, 2, 200);
        crash_after_a_change(&file);

        let mut desktop = opened(&file);
        // The file's own restored: none set aside is offered over it.
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(desktop.recovery_next(), None);
        assert!(folder.join("recovery.earlier-100.json").is_file());
        assert!(folder.join("recovery.earlier-200.json").is_file());
        // Its changes saved, the file opened again offers them.
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&file, revision, false),
            SaveResult::Saved { .. }
        ));
        desktop.close();
        let mut desktop = opened(&file);
        assert_eq!(desktop.recovery_found(), None);
        assert!(desktop.recovery_next().is_some());
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(held(&mut desktop), newest);
        assert_eq!(desktop.recovery_next(), None);
        assert!(folder.join("recovery.earlier-100.json").is_file());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_set_aside_that_cannot_be_read_is_said_once_and_passed() {
        let (directory, file) = scratch("recovery-earlier-unreadable");
        let folder = directory.join("case.sacm.xmi.af");
        set_aside_after(&file, 1, 100);
        assert!(
            std::fs::write(
                folder.join("recovery.earlier-300.json"),
                b"{\"format\":\"assurance-forge-recovery\",\"version\":99}"
            )
            .is_ok()
        );
        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.recovery_next(),
            Some(FoundRecovery::Unreadable { .. })
        ));
        assert!(!folder.join("recovery.earlier-300.json").exists());
        let unreadable = std::fs::read_dir(&folder)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter(|entry| {
                        entry
                            .file_name()
                            .to_string_lossy()
                            .starts_with("recovery.unreadable-")
                    })
                    .count()
            })
            .unwrap_or_default();
        assert_eq!(unreadable, 1, "set aside as unreadable, kept (R7)");
        assert!(matches!(
            desktop.recovery_next(),
            Some(FoundRecovery::Found { .. })
        ));
        desktop.close();
        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.recovery_next(),
            Some(FoundRecovery::Found { .. })
        ));
        desktop.discard_recovery();
        assert_eq!(desktop.recovery_next(), None, "said once");
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// The entries of `folder` whose names start with `prefix`.
    fn named(folder: &Path, prefix: &str) -> usize {
        std::fs::read_dir(folder)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix))
                    .count()
            })
            .unwrap_or_default()
    }

    /// Holds the file at `path` open as an antivirus scan or a sync client
    /// does: another open to read it fails with a sharing violation for as
    /// long as the answer is kept, while removing or replacing it is still
    /// let through, so that a test sees whether anything tried (#1116).
    #[cfg(windows)]
    fn held_open(path: &Path) -> std::fs::File {
        use std::os::windows::fs::OpenOptionsExt as _;
        const FILE_SHARE_DELETE: u32 = 4;
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_DELETE)
            .open(path);
        assert!(held.is_ok(), "held open");
        held.unwrap_or_else(|_| unreachable!())
    }

    #[test]
    fn a_copy_set_aside_that_cannot_be_read_at_all_is_set_aside_as_unreadable() {
        let (directory, file) = scratch("recovery-earlier-not-readable");
        let folder = directory.join("case.sacm.xmi.af");
        set_aside_after(&file, 1, 100);
        // A copy there that no later read will read: a folder under a
        // copy's name (#1106).
        let lasting = folder.join("recovery.earlier-300.json");
        assert!(std::fs::create_dir(&lasting).is_ok());
        // And one gone since the file opened.
        let gone = folder.join("recovery.earlier-400.json");
        assert!(std::fs::write(&gone, b"gone").is_ok());
        let mut desktop = opened(&file);
        assert!(std::fs::remove_file(&gone).is_ok());
        // The one gone is passed without a word; the one never to be read
        // is said, and set aside as unreadable, not offered again (R7).
        assert_eq!(
            desktop.recovery_next(),
            Some(FoundRecovery::Unreadable {
                code: af_api::RECOVER_NOT_READABLE.to_owned()
            })
        );
        assert!(!lasting.exists(), "set aside");
        assert_eq!(named(&folder, "recovery.unreadable-"), 1);
        // The next is offered after it.
        assert!(matches!(
            desktop.recovery_next(),
            Some(FoundRecovery::Found { .. })
        ));
        desktop.close();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(windows)]
    #[test]
    fn a_copy_set_aside_held_open_is_said_and_left_to_be_offered_again() {
        let (directory, file) = scratch("recovery-earlier-held");
        let folder = directory.join("case.sacm.xmi.af");
        set_aside_after(&file, 1, 100);
        set_aside_after(&file, 2, 300);
        let aside = folder.join("recovery.earlier-300.json");
        let before = std::fs::read(&aside).unwrap_or_default();
        let held = held_open(&aside);
        let mut desktop = opened(&file);
        // Not read just now: said, and left where it is (#1106).
        assert_eq!(
            desktop.recovery_next(),
            Some(FoundRecovery::Unreadable {
                code: af_api::RECOVER_NOT_READ.to_owned()
            })
        );
        assert_eq!(named(&folder, "recovery.unreadable-"), 0);
        assert!(matches!(
            desktop.recovery_next(),
            Some(FoundRecovery::Found { .. })
        ));
        desktop.close();
        drop(held);
        // Offered at the next open, once it can be read.
        assert!(
            std::fs::read(&aside).unwrap_or_default() == before,
            "untouched"
        );
        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.recovery_next(),
            Some(FoundRecovery::Found { .. })
        ));
        desktop.close();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(windows)]
    #[test]
    fn the_files_own_copy_held_open_is_said_and_neither_written_over_nor_removed() {
        let (directory, file) = scratch("recovery-own-held");
        let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
        crash_after_a_change(&file);
        let before = std::fs::read(&copy).unwrap_or_default();
        assert!(!before.is_empty());
        let held = held_open(&copy);
        let mut desktop = opened(&file);
        // Said: there, and not read just now (#1116).
        assert_eq!(
            desktop.recovery_found(),
            Some(FoundRecovery::Unreadable {
                code: af_api::RECOVER_NOT_READ.to_owned()
            })
        );
        // Nothing this session does writes over it or removes it: no keep,
        // which says so, no save, no discard, no close.
        change(&mut desktop);
        let held_said = KeepResult::Refused {
            code: af_api::RECOVER_HELD.to_owned(),
        };
        assert_eq!(keep(&mut desktop), held_said);
        assert_eq!(keep(&mut desktop), held_said);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&file, revision, false),
            SaveResult::Saved { .. }
        ));
        // Saved: nothing to keep, and the copy held is not removed.
        assert_eq!(keep(&mut desktop), KeepResult::Skipped);
        desktop.discard_recovery();
        desktop.close();
        drop(held);
        assert!(
            std::fs::read(&copy).unwrap_or_default() == before,
            "untouched"
        );
        // Offered at the next open.
        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.recovery_found(),
            Some(FoundRecovery::Found { .. })
        ));
        desktop.close();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(windows)]
    #[test]
    fn once_the_copy_held_can_be_read_it_is_set_aside_whole_and_the_session_kept() {
        let (directory, file) = scratch("recovery-own-held-then-read");
        let folder = directory.join("case.sacm.xmi.af");
        let copy = folder.join("recovery.json");
        crash_after_a_change(&file);
        let before = std::fs::read(&copy).unwrap_or_default();
        let held = held_open(&copy);
        let mut desktop = opened(&file);
        assert!(desktop.recovery_found().is_some());
        change(&mut desktop);
        // Still held: not kept, and said (#1116).
        assert_eq!(
            keep(&mut desktop),
            KeepResult::Refused {
                code: af_api::RECOVER_HELD.to_owned()
            }
        );
        drop(held);
        // Read now: set aside whole as an earlier session's copy (#1088),
        // said, and this session's kept from then on.
        assert_eq!(keep(&mut desktop), KeepResult::SetAside);
        let aside = earlier_copies(&folder);
        assert!(aside == vec![before.clone()], "set aside whole");
        let ours = std::fs::read(&copy).unwrap_or_default();
        assert!(!ours.is_empty() && ours != before, "this session's kept");
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert!(
            earlier_copies(&folder) == vec![before],
            "nothing more set aside"
        );
        desktop.close();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(windows)]
    #[test]
    fn a_save_as_to_another_file_keeps_beside_it_and_leaves_the_copy_held() {
        let (directory, file) = scratch("recovery-own-held-save-as");
        let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
        let other = directory.join("other.sacm.xmi");
        let other_copy = directory.join("other.sacm.xmi.af").join("recovery.json");
        crash_after_a_change(&file);
        let before = std::fs::read(&copy).unwrap_or_default();
        let held = held_open(&copy);
        let mut desktop = opened(&file);
        assert!(desktop.recovery_found().is_some());
        change(&mut desktop);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&other, revision, true),
            SaveResult::Saved { .. }
        ));
        // The case is the other file's now: kept beside it as ever.
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert!(other_copy.is_file());
        desktop.close();
        drop(held);
        // The copy held is the first file's, there for its next open.
        assert!(
            std::fs::read(&copy).unwrap_or_default() == before,
            "untouched"
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_files_own_copy_that_cannot_be_read_at_all_is_set_aside() {
        let (directory, file) = scratch("recovery-own-not-readable");
        let folder = directory.join("case.sacm.xmi.af");
        assert!(std::fs::create_dir_all(folder.join("recovery.json")).is_ok());
        let mut desktop = opened(&file);
        assert_eq!(
            desktop.recovery_found(),
            Some(FoundRecovery::Unreadable {
                code: af_api::RECOVER_NOT_READABLE.to_owned()
            })
        );
        assert_eq!(named(&folder, "recovery.unreadable-"), 1);
        // Set aside, the session keeps its own copy there.
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert!(folder.join("recovery.json").is_file());
        desktop.close();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_that_holds_what_the_file_holds_restores_nothing_and_goes() {
        let (directory, file) = scratch("recovery-unchanged");
        let edited = crash_after_a_change(&file);
        // The changes were saved by another program since: the file holds
        // what the copy holds, though not what the copy began from.
        assert!(write_whole(&file, edited.as_bytes()).is_ok());
        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.recovery_found(),
            Some(FoundRecovery::Found {
                base_matches: false,
                ..
            })
        ));
        assert_eq!(desktop.restore_recovery(), EditResult::Unchanged);
        assert_eq!(desktop.save_path(), Some(file.as_path()));
        assert!(!directory.join("case.sacm.xmi.af").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_set_aside_that_holds_what_the_file_holds_goes_and_the_next_is_offered() {
        let (directory, file) = scratch("recovery-earlier-unchanged");
        let folder = directory.join("case.sacm.xmi.af");
        let older = set_aside_after(&file, 2, 100);
        let edited = set_aside_after(&file, 1, 200);
        // The newest's changes were saved since: the file holds them.
        assert!(write_whole(&file, edited.as_bytes()).is_ok());
        let mut desktop = opened(&file);
        assert!(desktop.recovery_next().is_some());
        assert_eq!(desktop.restore_recovery(), EditResult::Unchanged);
        assert!(!folder.join("recovery.earlier-200.json").exists());
        assert!(!folder.join("recovery.json").exists());
        // Nothing was restored: the older one is offered.
        assert!(desktop.recovery_next().is_some());
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(held(&mut desktop), older);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_set_aside_by_a_keep_that_then_fails_is_said_by_the_next_keep() {
        let (directory, file) = scratch("recovery-earlier-unsaid");
        let other = directory.join("other.sacm.xmi");
        assert!(std::fs::copy(&file, &other).is_ok());
        crash_after_a_change(&other);
        let folder = directory.join("other.sacm.xmi.af");
        let mut desktop = opened(&file);
        change(&mut desktop);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&other, revision, true),
            SaveResult::Saved { .. }
        ));
        // Set aside, and then this session's copy cannot be written: its
        // temporary name is taken by a folder.
        let blocked = folder.join(format!(".recovery.json.af-save-{}", std::process::id()));
        assert!(std::fs::create_dir_all(&blocked).is_ok());
        change(&mut desktop);
        assert!(matches!(keep(&mut desktop), KeepResult::Refused { .. }));
        assert_eq!(earlier_copies(&folder).len(), 1);
        // The next keep that writes says it, once.
        assert!(std::fs::remove_dir(&blocked).is_ok());
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::SetAside);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// Saves the open case over `other`, which holds another session's
    /// copy, and keeps a change whose copy cannot be written after that
    /// copy is set aside: the setting aside is still to be said. Answers
    /// the folder beside `other`.
    fn set_aside_unsaid(desktop: &mut Desktop, other: &Path) -> PathBuf {
        let folder = recovery::working_folder(other).unwrap_or_default();
        change(desktop);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(other, revision, true),
            SaveResult::Saved { .. }
        ));
        let blocked = folder.join(format!(".recovery.json.af-save-{}", std::process::id()));
        assert!(std::fs::create_dir_all(&blocked).is_ok());
        change(desktop);
        assert!(matches!(keep(desktop), KeepResult::Refused { .. }));
        assert!(std::fs::remove_dir(&blocked).is_ok());
        folder
    }

    #[test]
    fn a_save_to_the_same_file_leaves_a_setting_aside_to_say() {
        let (directory, file) = scratch("recovery-earlier-unsaid-save");
        let other = directory.join("other.sacm.xmi");
        assert!(std::fs::copy(&file, &other).is_ok());
        crash_after_a_change(&other);
        let mut desktop = opened(&file);
        let folder = set_aside_unsaid(&mut desktop, &other);
        // Saved again to the same file with the review unsaved: the page's
        // next keep writes the review's copy and still says the setting
        // aside.
        review_change(&mut desktop);
        let revision = desktop.core.revision();
        let shown = desktop.core.review_revision().map(|now| now + 1);
        assert!(matches!(
            desktop.save_with_review(&other, revision, false, shown),
            SavedThenReview::Done(SaveResult::Saved { .. })
        ));
        assert!(desktop.is_review_modified());
        assert_eq!(keep(&mut desktop), KeepResult::SetAside);
        assert!(folder.join("recovery.json").is_file());
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_setting_aside_still_to_say_is_not_said_beside_another_file() {
        let (directory, file) = scratch("recovery-earlier-unsaid-moved");
        let other = directory.join("other.sacm.xmi");
        let third = directory.join("third.sacm.xmi");
        assert!(std::fs::copy(&file, &other).is_ok());
        crash_after_a_change(&other);
        let mut desktop = opened(&file);
        let folder = set_aside_unsaid(&mut desktop, &other);
        // Saved on to a third file with the review unsaved: its copy is
        // kept beside it, and nothing is said there of the other file's
        // copy, which that file offers when opened (I5).
        review_change(&mut desktop);
        let revision = desktop.core.revision();
        let shown = desktop.core.review_revision().map(|now| now + 1);
        assert!(matches!(
            desktop.save_with_review(&third, revision, true, shown),
            SavedThenReview::Done(SaveResult::Saved { .. })
        ));
        assert!(desktop.is_review_modified());
        assert!(
            directory
                .join("third.sacm.xmi.af")
                .join("recovery.json")
                .is_file()
        );
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert_eq!(earlier_copies(&folder).len(), 1);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn copies_set_aside_stay_beside_their_file_through_a_save_as() {
        let (directory, file) = scratch("recovery-earlier-save-as");
        let folder = directory.join("case.sacm.xmi.af");
        let other = directory.join("other.sacm.xmi");
        let other_folder = directory.join("other.sacm.xmi.af");
        set_aside_after(&file, 1, 100);
        set_aside_after(&file, 2, 200);

        // Saved to another file while one is offered, then restored: it
        // stays beside its own file, and no more are offered for the other.
        let mut desktop = opened(&file);
        assert!(desktop.recovery_next().is_some());
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&other, revision, true),
            SaveResult::Saved { .. }
        ));
        // The other file's folder is there, so a copy could be moved in.
        assert!(std::fs::create_dir_all(&other_folder).is_ok());
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert!(folder.join("recovery.earlier-200.json").is_file());
        assert!(!other_folder.join("recovery.json").exists());
        assert_eq!(desktop.recovery_next(), None);
        desktop.close();
        assert!(std::fs::remove_file(&other).is_ok());
        let _ = std::fs::remove_dir_all(&other_folder);

        // Saved to another file before any is offered: none is.
        let mut desktop = opened(&file);
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&other, revision, true),
            SaveResult::Saved { .. }
        ));
        assert_eq!(desktop.recovery_next(), None);
        assert!(folder.join("recovery.earlier-200.json").is_file());
        assert!(folder.join("recovery.earlier-100.json").is_file());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_of_other_content_is_flagged_and_save_asks_where() {
        let (directory, file) = scratch("recovery-base");
        crash_after_a_change(&file);
        // Another program saved the file since: it holds other content.
        let theirs = std::fs::read(testdata("sacm/sample.sacm.xmi")).unwrap_or_default();
        assert!(write_whole(&file, &theirs).is_ok());

        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.recovery_found(),
            Some(FoundRecovery::Found {
                base_matches: false,
                ..
            })
        ));
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        // File ▸ Save does not write over the newer file without asking.
        assert_eq!(desktop.save_path(), None);
        assert_eq!(std::fs::read(&file).ok(), Some(theirs));
        // Saved as another file, Save writes that one from then on.
        let saved = directory.join("mine.sacm.xmi");
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&saved, revision, true),
            SaveResult::Saved { .. }
        ));
        assert_eq!(desktop.save_path(), Some(saved.as_path()));
        assert!(!directory.join("case.sacm.xmi.af").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_that_cannot_be_read_is_set_aside_and_said_once() {
        let (directory, file) = scratch("recovery-unreadable");
        let folder = directory.join("case.sacm.xmi.af");
        assert!(
            recovery::keep(
                &file,
                b"{\"format\":\"assurance-forge-recovery\",\"version\":9}"
            )
            .is_ok()
        );

        let mut desktop = opened(&file);
        assert_eq!(
            desktop.recovery_found(),
            Some(FoundRecovery::Unreadable {
                code: "AF-RECOVER-002".to_owned()
            })
        );
        assert_eq!(desktop.recovery_found(), None, "said once");
        assert!(!folder.join("recovery.json").exists());
        let aside: Vec<_> = std::fs::read_dir(&folder)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(aside.len(), 1, "{aside:?}");
        assert!(aside[0].starts_with("recovery.unreadable-"), "{aside:?}");
        // Editing keeps a new copy beside it, and saving leaves it.
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert!(matches!(
            save(&mut desktop, &file),
            SaveResult::Saved { .. }
        ));
        assert!(folder.join(&aside[0]).is_file());
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// Makes `path` `length` bytes long, of zeros, without writing them.
    fn sized(path: &Path, length: u64) {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)
            .unwrap_or_else(|error| panic!("setup: {error}"));
        file.set_len(length)
            .unwrap_or_else(|error| panic!("setup: {error}"));
    }

    /// The refusal of a case of `length` bytes, as libSACM gives it.
    fn too_large(length: u64) -> Option<(String, Vec<af_api::contract::ArgumentValue>)> {
        Some((
            "SACM-SEC-003/input-bytes".to_owned(),
            vec![
                af_api::contract::ArgumentValue::Count(length),
                af_api::contract::ArgumentValue::Count(af_api::case_bytes_max()),
            ],
        ))
    }

    fn refused(result: &OpenResult) -> Option<(String, Vec<af_api::contract::ArgumentValue>)> {
        match result {
            OpenResult::Refused(refusal) => Some((
                refusal.template.clone(),
                refusal
                    .arguments
                    .iter()
                    .map(|argument| argument.value.clone())
                    .collect(),
            )),
            OpenResult::Opened { .. } => None,
        }
    }

    #[test]
    fn a_case_over_the_size_limit_is_refused_by_its_length_and_nothing_is_open() {
        // SD14, GP2: refused as libSACM refuses it, with the file's length,
        // from the dialog, the recent files and the command line; what was
        // open is closed, as by any refused file, and Save has no file.
        let (directory, file) = scratch("case-too-large");
        let huge = directory.join("huge.sacm.xmi");
        let length = af_api::case_bytes_max() + 1024;
        sized(&huge, length);
        let mut desktop = opened(&file);
        let Ok(opened) = desktop.open_path(&huge) else {
            panic!("not read");
        };
        assert_eq!(refused(&opened.result), too_large(length));
        assert!(desktop.core.counts().is_none(), "nothing open");
        assert_eq!(desktop.save_path(), None);
        // A recent file grown past the limit since it was listed.
        let id = desktop.recent_files()[0].id.clone();
        sized(&file, length);
        let Ok(Some(again)) = desktop.open_recent(&id) else {
            panic!("not on the list");
        };
        assert_eq!(refused(&again.result), too_large(length));
        let (desktop, line) = Desktop::start(&Args {
            file: Some(huge),
            smoke: true,
        });
        assert!(!desktop.initial_opened());
        assert!(
            line.unwrap_or_default().contains("code=SACM-SEC-003"),
            "logged with its code"
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_file_grown_past_the_size_limit_on_disk_is_changed_and_not_written_over() {
        // SD14: not read to compare; a file larger than a case is read is
        // not what the document was read from.
        let (directory, file) = scratch("grown-on-disk");
        let mut desktop = opened(&file);
        change(&mut desktop);
        sized(&file, af_api::case_bytes_max() + 1);
        assert_eq!(
            save(&mut desktop, &file),
            SaveResult::Refused {
                code: "AF-SAVE-004".to_owned(),
                document: None
            }
        );
        assert_eq!(
            std::fs::metadata(&file).map(|found| found.len()).ok(),
            Some(af_api::case_bytes_max() + 1)
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_report_over_its_cap_is_refused_unread() {
        // SD14, GP2: AF-REPORT-012, with its length and the cap.
        let (directory, file) = scratch("report-too-large");
        let report = directory.join("case.review.json");
        let length = af_review::report::BYTES_MAX + 1;
        sized(&report, length);
        let mut desktop = opened(&file);
        assert_eq!(
            desktop.open_review_from(&report, 1.0),
            Ok(ReviewOpened::Refused {
                code: "AF-REPORT-012".to_owned(),
                arguments: vec![length.to_string(), af_review::report::BYTES_MAX.to_string()],
            })
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_over_its_cap_is_set_aside_unread_and_said_once() {
        // SD14, GP2: AF-RECOVER-005.
        let (directory, file) = scratch("recovery-too-large");
        let folder = directory.join("case.sacm.xmi.af");
        assert!(recovery::keep(&file, b"{}").is_ok());
        sized(
            &folder.join("recovery.json"),
            af_api::RECOVERY_BYTES_MAX + 1,
        );
        let mut desktop = opened(&file);
        assert_eq!(
            desktop.recovery_found(),
            Some(FoundRecovery::Unreadable {
                code: "AF-RECOVER-005".to_owned()
            })
        );
        assert_eq!(desktop.recovery_found(), None, "said once");
        assert!(!folder.join("recovery.json").exists(), "set aside");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_pattern_chosen_or_listed_over_its_cap_is_no_pattern() {
        // SD14: the library's 4 MiB, the length read first and the read
        // stopped there.
        let (directory, _) = scratch("pattern-too-large");
        let pattern = directory.join("pattern.sacm.xmi");
        sized(&pattern, library::MAX_BYTES + 1);
        let folders = vec![directory.to_string_lossy().into_owned()];
        assert_eq!(
            library::text(&folders, &pattern.to_string_lossy()),
            Some(String::new())
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_pages_caps_are_the_cores() {
        // #910: the page refuses a file it is given by its size before
        // reading it, against these caps, written in `ui/src/shell/fileCaps.ts`
        // as a product of integers.
        let source = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/src/shell/fileCaps.ts"),
        )
        .unwrap_or_default();
        let cap = |name: &str| -> Option<u64> {
            let line = source
                .lines()
                .find(|line| line.starts_with(&format!("export const {name} = ")))?;
            let product = line.split(" = ").nth(1)?.trim_end_matches(';');
            product
                .split(" * ")
                .map(|factor| factor.trim().parse::<u64>().ok())
                .product()
        };
        assert_eq!(cap("CASE_BYTES_MAX"), Some(af_api::case_bytes_max()));
        assert_eq!(cap("REPORT_BYTES_MAX"), Some(af_review::report::BYTES_MAX));
        assert_eq!(cap("PATTERN_BYTES_MAX"), Some(library::MAX_BYTES));
    }

    #[test]
    fn a_list_kept_over_its_cap_is_read_as_none() {
        // SD14: the recent files and the library's folders, as when they
        // cannot be read.
        let (directory, _) = scratch("store-too-large");
        let store = directory.join("recent.json");
        let mut list = b"[]".to_vec();
        list.resize(usize::try_from(STORE_BYTES_MAX).unwrap_or(usize::MAX), b' ');
        assert!(std::fs::write(&store, &list).is_ok());
        assert_eq!(
            read_store(&store).map(|bytes| bytes.len()),
            Some(list.len())
        );
        list.push(b' ');
        assert!(std::fs::write(&store, &list).is_ok());
        assert_eq!(read_store(&store), None);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_file_named_at_start_is_looked_for_a_copy_too() {
        let (directory, file) = scratch("recovery-start");
        crash_after_a_change(&file);
        let (mut desktop, _) = Desktop::start(&Args {
            file: Some(file.clone()),
            smoke: false,
        });
        assert!(matches!(
            desktop.recovery_found(),
            Some(FoundRecovery::Found { .. })
        ));
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// What af-mcp sends over the link for a client named `client`, or for
    /// a call that names none.
    fn link_call(tool: &str, arguments: serde_json::Value, client: Option<&str>) -> af_link::Call {
        af_link::Call {
            tool: tool.to_owned(),
            arguments: Some(arguments),
            client: client.map(str::to_owned),
            title: None,
            session: Some("s1".to_owned()),
            at: 1_764_000_000_000.0,
        }
    }

    /// `tool`'s answer over the link, once the user let the client do what
    /// it asks.
    fn link_answer(
        desktop: &mut Desktop,
        tool: &str,
        arguments: &serde_json::Value,
        client: Option<&str>,
    ) -> serde_json::Value {
        let mut asked = false;
        loop {
            match desktop.link_reply("app-1", link_call(tool, arguments.clone(), client)) {
                af_link::Reply::Answer { answer } => return answer,
                af_link::Reply::Refused { code, arguments }
                    if !asked && (code == "AF-MCP-004" || code == "AF-MCP-009") =>
                {
                    asked = true;
                    assert!(
                        desktop
                            .answer_ask(&arguments[0], af_agent::grants::Answer::Once, false)
                            .is_ok()
                    );
                }
                refused => panic!("{tool}: {refused:?}"),
            }
        }
    }

    #[test]
    fn over_the_link_a_client_with_no_name_files_as_an_agent() {
        // #965: a client with an empty name, and a call naming no client,
        // file a finding, a mark and a proposal as an agent's, and its why
        // stays its own.
        for client in [Some(""), None] {
            let mut desktop = opened(&testdata("sacm/prechecks.sacm.xmi"));
            let packet = link_answer(
                &mut desktop,
                "review_packet",
                &serde_json::json!({ "node": "G3" }),
                client,
            );
            let passes = packet["packet"]["passes"].clone();
            link_answer(
                &mut desktop,
                "file_finding",
                &serde_json::json!({
                    "packet": packet["packet_ref"],
                    "pass": passes[0]["id"],
                    "guideline": passes[0]["guideline_ids"][0],
                    "problem": "Vague."
                }),
                client,
            );
            link_answer(
                &mut desktop,
                "mark_nothing_found",
                &serde_json::json!({ "packet": packet["packet_ref"], "pass": passes[1]["id"] }),
                client,
            );
            let overview = link_answer(
                &mut desktop,
                "case_overview",
                &serde_json::json!({}),
                client,
            );
            link_answer(
                &mut desktop,
                "propose",
                &serde_json::json!({
                    "commands": [{ "command": "setText", "element": "G3", "field": "Statement",
                                   "text": "Changed.", "language": "en" }],
                    "state": overview["of"]["state"],
                    "why": "The agent's reason."
                }),
                client,
            );
            let review = desktop.core.review().unwrap_or_else(|| panic!("review"));
            let unnamed = Some(af_review::UNNAMED_CLIENT.to_owned());
            assert_eq!(review.findings[0].client, unnamed, "{client:?}");
            assert_eq!(review.marks[0].client, unnamed, "{client:?}");
            assert_eq!(review.proposals[0].client, unnamed, "{client:?}");
            let id = review.proposals[0].id.clone();
            assert!(matches!(
                desktop.core.set_proposal_why(&id, Some("Mine.")),
                af_api::contract::ReviewResult::Refused { ref code, .. } if code == "AF-REVIEW-043"
            ));
        }
    }
}

#[cfg(test)]
mod relative_tests {
    use super::relative_from;
    use std::path::Path;

    #[test]
    fn a_file_is_named_from_a_folder_by_the_names_on_the_way() {
        let root = std::env::temp_dir();
        let names = |list: &[&str]| {
            list.iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            relative_from(
                &root.join("dst").join("deeper"),
                &root.join("src").join("x.sacm")
            ),
            Some(names(&["..", "..", "src", "x.sacm"]))
        );
        assert_eq!(
            relative_from(&root.join("src"), &root.join("src").join("x.sacm")),
            Some(names(&["x.sacm"]))
        );
        // Not rooted: no way from one to the other is known.
        assert_eq!(relative_from(Path::new("a"), &root.join("x.sacm")), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_file_on_another_drive_cannot_be_named_relatively() {
        assert_eq!(
            relative_from(
                Path::new(r"\\?\C:\cases"),
                Path::new(r"\\?\D:\modules\x.sacm")
            ),
            None
        );
        assert_eq!(
            relative_from(Path::new(r"C:\cases"), Path::new(r"D:\modules\x.sacm")),
            None
        );
    }
}
