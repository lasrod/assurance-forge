//! The security event log (SD13): what the user can audit later of the
//! agents (SR5).
//!
//! Each event is one JSON line appended to [`FILE`] in the application's
//! data folder: its UTC time, a code ([`codes`]), the client's name and
//! session when there is one, and what the event names (the need and the
//! answer of a grant, the tool and the refusal of a filing, the command
//! and the place of a panic), never a case's text. When a line would take the file past [`BYTES_MAX`], the file
//! becomes [`OLDER`], replacing the one before, and a new one is begun: the
//! oldest events are dropped, and the two together hold at most twice the
//! cap. The user reads the file in any text editor; the application shows
//! it nowhere (agent data is for the user's own audit, not a panel).
//!
//! A log with no folder records nothing: a smoke run, and the tests that
//! give it none. A line that cannot be written is let go; the event itself
//! is not held up.

use std::cell::Cell;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

/// The log, in the application's data folder.
pub const FILE: &str = "security-events.jsonl";

/// The log before [`FILE`], kept until [`FILE`] is full in its turn.
pub const OLDER: &str = "security-events.1.jsonl";

/// The most a log file holds: 512 KiB, a few thousand events.
pub const BYTES_MAX: u64 = 512 * 1024;

/// The longest a name in a line is kept: a client's, a session's, a tool's,
/// a command's; and a panic's place and message.
pub const NAME_MAX: usize = 256;

/// af-mcp connects once per call: a connection let in is logged once in
/// this long, so that polls do not crowd grants and filings out of the
/// log. Each refusal is logged.
pub const ACCEPTED_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// What each line says happened.
pub mod codes {
    /// Agents (MCP) turned on: the link listens.
    pub const AGENTS_ON: &str = "AF-SEC-001";
    /// Agents (MCP) turned off: the link stops.
    pub const AGENTS_OFF: &str = "AF-SEC-002";
    /// A connection to the link greeted with its token: let in.
    pub const LINK_ACCEPTED: &str = "AF-SEC-003";
    /// A connection greeted with another token, or with no greeting.
    pub const LINK_WRONG_TOKEN: &str = "AF-SEC-004";
    /// A connection refused: as many were open as the link keeps.
    pub const LINK_TOO_MANY: &str = "AF-SEC-005";
    /// A connection closed: it sent no greeting in time.
    pub const LINK_NO_GREETING: &str = "AF-SEC-006";
    /// The user let a client read or file.
    pub const GRANT_GIVEN: &str = "AF-SEC-007";
    /// The user refused a client (**Not now**).
    pub const GRANT_REFUSED: &str = "AF-SEC-008";
    /// A client filed in the review: a finding, a mark, a word on a
    /// finding, or a proposal.
    pub const FILING_ALLOWED: &str = "AF-SEC-009";
    /// A client's filing was refused, with the refusal's code.
    pub const FILING_REFUSED: &str = "AF-SEC-010";
    /// The user stopped sharing their pattern library with a client
    /// (TP15, #900).
    pub const LIBRARY_WITHDRAWN: &str = "AF-SEC-011";
    /// A client's `save` (or `save_review`) wrote the case, its review or
    /// both (`wrote`) to the user's files, with the refusal that stopped
    /// the rest if one did (SG6 of the agent save plan).
    pub const SAVE_ALLOWED: &str = "AF-SEC-012";
    /// A client's `save` was refused before it wrote anything, with the
    /// refusal's code.
    pub const SAVE_REFUSED: &str = "AF-SEC-013";
    /// A client's `cited_file` was answered: the application gave af-mcp
    /// the location of a file the case cites, which af-mcp reads inside its
    /// allowed folders (#1025). Never the location.
    pub const CITED_GIVEN: &str = "AF-SEC-014";
    /// A client's `cited_file` was refused by the application, with the
    /// refusal's code.
    pub const CITED_REFUSED: &str = "AF-SEC-015";
    /// A command of the page, or a client's call over the link, panicked:
    /// refused, and the application went on (ASVS V16.3.4, #920). With
    /// the command or the tool, where in the source the panic began, and
    /// its message when it is fixed text (`af_link::panics`).
    pub const PANICKED: &str = "AF-SEC-016";
}

/// One line of the log.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// UTC, to the second: `2026-12-08T21:04:05Z`.
    pub time: String,
    pub code: String,
    /// The client, by its MCP name, when the event is a client's.
    pub client: Option<String>,
    /// Its session.
    pub session: Option<String>,
    /// A grant's need: `read`, `file`, `save`, `citedFiles` or
    /// `moreFindings` (another batch of an agent's findings, #1151).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need: Option<String>,
    /// A grant's answer: `once`, `whileOpen`, `always` or `notNow`; or
    /// `capRaised`, another batch of findings let through by the user
    /// raising the cap past what the client filed (#1151).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    /// A grant to read that included the user's pattern library: `true`
    /// (TP15, #900).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library: Option<bool>,
    /// A filing's tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// A filing's or a save's refusal, by its code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,
    /// What an agent's save wrote: `case`, `review` or both, never a name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrote: Option<Vec<String>>,
    /// The page's command that panicked, by its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Where in the source a panic began: file, line and column.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// A panic's message, when Rust hands it over as fixed text
    /// (`af_link::panics`): one formatted as the program ran may quote the
    /// case, and is not kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panic: Option<String>,
}

impl Entry {
    /// An event of `code`, of no client.
    #[must_use]
    pub fn new(code: &str) -> Self {
        Self {
            code: code.to_owned(),
            ..Self::default()
        }
    }

    /// The event of a connection to the link (af-link tells which).
    #[must_use]
    pub fn link(event: af_link::Event) -> Self {
        Self::new(match event {
            af_link::Event::Accepted => codes::LINK_ACCEPTED,
            af_link::Event::WrongToken => codes::LINK_WRONG_TOKEN,
            af_link::Event::TooMany => codes::LINK_TOO_MANY,
            af_link::Event::NoGreeting => codes::LINK_NO_GREETING,
        })
    }

    /// The user's answer `answer` to the question `ask`, with `library`
    /// whether they included their pattern library: a line for each
    /// session it was handed to, as each is answered with it
    /// (`af_agent::grants`).
    #[must_use]
    pub fn grant(
        ask: &af_agent::grants::Ask,
        answer: af_agent::grants::Answer,
        library: bool,
    ) -> Vec<Self> {
        let refused = answer == af_agent::grants::Answer::NotNow;
        let code = if refused {
            codes::GRANT_REFUSED
        } else {
            codes::GRANT_GIVEN
        };
        // As the grants take it: only a reading allowed shares the library.
        let library =
            (library && !refused && ask.need == af_agent::grants::Need::Read).then_some(true);
        ask.sessions
            .iter()
            .map(|session| Self {
                client: Some(ask.client.clone()),
                session: Some(session.clone()),
                need: word(&ask.need),
                answer: word(&answer),
                library,
                ..Self::new(code)
            })
            .collect()
    }

    /// The question `ask`, whether a client may file more findings, answered
    /// by the user raising the cap past what it filed (#1151): a grant given,
    /// a line for each session it was handed to.
    #[must_use]
    pub fn grant_by_cap(ask: &af_agent::grants::Ask) -> Vec<Self> {
        ask.sessions
            .iter()
            .map(|session| Self {
                client: Some(ask.client.clone()),
                session: Some(session.clone()),
                need: word(&ask.need),
                answer: Some("capRaised".to_owned()),
                ..Self::new(codes::GRANT_GIVEN)
            })
            .collect()
    }

    /// The user stopped sharing their pattern library with `client`.
    #[must_use]
    pub fn library_withdrawn(client: &str) -> Self {
        Self {
            client: Some(client.to_owned()),
            ..Self::new(codes::LIBRARY_WITHDRAWN)
        }
    }

    /// What became of `call`, a save: what the desktop `wrote`, once the
    /// user allowed it, with the refusal that stopped the rest; or, refused
    /// before anything was written, `reply`'s refusal. `None` for a save
    /// that had nothing to write.
    #[must_use]
    pub fn saving(
        call: &af_link::Call,
        wrote: Option<&af_api::agents::SaveWritten>,
        reply: &af_link::Reply,
    ) -> Option<Self> {
        let (code, written, refusal) = match wrote {
            Some(wrote) => {
                let written: Vec<String> = [("case", &wrote.case), ("review", &wrote.review)]
                    .into_iter()
                    .filter(|(_, name)| name.is_some())
                    .map(|(what, _)| what.to_owned())
                    .collect();
                let refusal = wrote.refused.as_ref().map(|refused| refused.code.clone());
                match (written.is_empty(), refusal) {
                    (true, None) => return None,
                    (true, refusal) => (codes::SAVE_REFUSED, None, refusal),
                    (false, refusal) => (codes::SAVE_ALLOWED, Some(written), refusal),
                }
            }
            None => match reply {
                af_link::Reply::Answer { .. } => return None,
                af_link::Reply::Refused { code, .. } => {
                    (codes::SAVE_REFUSED, None, Some(code.clone()))
                }
            },
        };
        Some(Self {
            client: call.client.clone(),
            session: call.session.clone(),
            tool: Some(call.tool.clone()),
            wrote: written,
            refusal,
            ..Self::new(code)
        })
    }

    /// What became of `call`, a filing, answered with `reply`.
    #[must_use]
    pub fn filing(call: &af_link::Call, reply: &af_link::Reply) -> Self {
        let (code, refusal) = match reply {
            af_link::Reply::Answer { .. } => (codes::FILING_ALLOWED, None),
            af_link::Reply::Refused { code, .. } => (codes::FILING_REFUSED, Some(code.clone())),
        };
        Self {
            client: call.client.clone(),
            session: call.session.clone(),
            tool: Some(call.tool.clone()),
            refusal,
            ..Self::new(code)
        }
    }

    /// The page's command `command` panicked, as `caught` tells.
    #[must_use]
    pub fn command_panicked(command: &str, caught: &af_link::panics::Caught) -> Self {
        Self {
            command: Some(command.to_owned()),
            at: caught.at.clone(),
            panic: caught.message.clone(),
            ..Self::new(codes::PANICKED)
        }
    }

    /// A client's call of `tool` over the link panicked, as `caught`
    /// tells.
    #[must_use]
    pub fn call_panicked(
        client: Option<String>,
        session: Option<String>,
        tool: String,
        caught: &af_link::panics::Caught,
    ) -> Self {
        Self {
            client,
            session,
            tool: Some(tool),
            at: caught.at.clone(),
            panic: caught.message.clone(),
            ..Self::new(codes::PANICKED)
        }
    }

    /// The event of the `cited_file` `call` answered with `reply` (#1025):
    /// the location given to af-mcp, or refused with its code. Never the
    /// location or the node's text.
    #[must_use]
    pub fn cited(call: &af_link::Call, reply: &af_link::Reply) -> Self {
        let (code, refusal) = match reply {
            af_link::Reply::Answer { .. } => (codes::CITED_GIVEN, None),
            af_link::Reply::Refused { code, .. } => (codes::CITED_REFUSED, Some(code.clone())),
        };
        Self {
            client: call.client.clone(),
            session: call.session.clone(),
            tool: Some(call.tool.clone()),
            refusal,
            ..Self::new(code)
        }
    }
}

/// Whether `call` reads a file the case cites (#1025).
#[must_use]
pub fn reads_cited(call: &af_link::Call) -> bool {
    call.tool == "cited_file"
}

/// Whether `call` saves the user's files (SG6 of the agent save plan):
/// `save`, and `save_review` over the link (SG8).
#[must_use]
pub fn saves(call: &af_link::Call) -> bool {
    matches!(call.tool.as_str(), "save" | "save_review")
}

/// Whether `call` files in the review: a finding, a mark, a word on a
/// finding, or a proposal that is not a preview (`af_api::agents`).
#[must_use]
pub fn files(call: &af_link::Call) -> bool {
    match call.tool.as_str() {
        "file_finding" | "mark_nothing_found" | "cite_finding" | "no_longer_applies"
        | "amend_finding" | "withdraw_finding" => true,
        "propose" => !call
            .arguments
            .as_ref()
            .and_then(|arguments| arguments.get("preview"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        _ => false,
    }
}

/// `name` cut to [`NAME_MAX`] bytes, at a character's end: a client
/// names itself, and a name of megabytes would break the log's cap.
fn short(name: Option<String>) -> Option<String> {
    name.map(|mut name| {
        if name.len() > NAME_MAX {
            let mut end = NAME_MAX;
            while !name.is_char_boundary(end) {
                end -= 1;
            }
            name.truncate(end);
        }
        name
    })
}

/// `value` as its serde name.
fn word(value: &impl Serialize) -> Option<String> {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
}

thread_local! {
    /// Whether this thread is writing the log, its lock held.
    static WRITING: Cell<bool> = const { Cell::new(false) };
}

/// This thread writing the log, until it is dropped, panic or not.
struct Writing;

impl Writing {
    fn here() -> Self {
        let _ = WRITING.try_with(|writing| writing.set(true));
        Self
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        let _ = WRITING.try_with(|writing| writing.set(false));
    }
}

/// The security event log: where it is kept, shared by the window's
/// commands and the link's threads, one line written at a time.
#[derive(Clone, Default)]
pub struct SecurityLog {
    folder: Arc<Mutex<Option<PathBuf>>>,
    /// When a connection let in was last logged ([`ACCEPTED_EVERY`]).
    accepted: Arc<Mutex<Option<std::time::Instant>>>,
}

impl SecurityLog {
    /// Keeps the log in `folder` from now on.
    pub fn keep_in(&self, folder: PathBuf) {
        *self.folder.lock().unwrap_or_else(PoisonError::into_inner) = Some(folder);
    }

    /// Where the log is kept, once it is.
    #[must_use]
    pub fn file(&self) -> Option<PathBuf> {
        self.folder
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|folder| folder.join(FILE))
    }

    /// Appends `entry`, stamped now.
    pub fn record(&self, entry: Entry) {
        self.record_at(entry, SystemTime::now());
    }

    /// Appends `entry`, stamped `now`.
    pub fn record_at(&self, entry: Entry, now: SystemTime) {
        let _writing = Writing::here();
        let folder = self.folder.lock().unwrap_or_else(PoisonError::into_inner);
        Self::write(folder.as_deref(), entry, now);
    }

    /// Appends `entry`, stamped now, and answers whether it was written:
    /// what a panic hook calls (`af_link::panics::set_uncaught`). It waits
    /// for another thread writing the log, but not on this thread's own
    /// write, which the panic may have stopped holding the lock: then, as
    /// when the log is not kept or cannot be written, it answers `false`.
    pub fn try_record(&self, entry: Entry) -> bool {
        if WRITING.try_with(Cell::get).unwrap_or(true) {
            return false;
        }
        let _writing = Writing::here();
        let folder = self.folder.lock().unwrap_or_else(PoisonError::into_inner);
        Self::write(folder.as_deref(), entry, SystemTime::now())
    }

    /// From now on, a panic outside the commands' and the link's catch (an
    /// `async` command on Tauri's runtime, a thread of its own) is written
    /// to this log too, with no command: where it began and its message
    /// when it is fixed text (AF-SEC-016, V16.3.4).
    pub fn hear_uncaught_panics(&self) {
        let log = self.clone();
        af_link::panics::set_uncaught(move |caught| {
            log.try_record(Entry {
                at: caught.at.clone(),
                panic: caught.message.clone(),
                ..Entry::new(codes::PANICKED)
            })
        });
    }

    /// Appends `entry`, stamped `now`, to the log in `folder`, if it is
    /// kept: whether it was written.
    fn write(folder: Option<&Path>, mut entry: Entry, now: SystemTime) -> bool {
        let Some(folder) = folder else {
            return false;
        };
        entry.time = utc(now);
        entry.client = short(entry.client);
        entry.session = short(entry.session);
        entry.tool = short(entry.tool);
        entry.command = short(entry.command);
        entry.at = short(entry.at);
        entry.panic = short(entry.panic);
        let Ok(mut line) = serde_json::to_vec(&entry) else {
            return false;
        };
        line.push(b'\n');
        append(folder, &line).is_ok()
    }

    /// What hears the link's connections (af-link's [`af_link::Events`]).
    #[must_use]
    pub fn link_events(&self) -> af_link::Events {
        let log = self.clone();
        Arc::new(move |event| {
            if event == af_link::Event::Accepted {
                let mut last = log.accepted.lock().unwrap_or_else(PoisonError::into_inner);
                if last.is_some_and(|last| last.elapsed() < ACCEPTED_EVERY) {
                    return;
                }
                *last = Some(std::time::Instant::now());
            }
            log.record(Entry::link(event));
        })
    }
}

/// Appends `line` to the log in `folder`, the file made [`OLDER`] first if
/// `line` would take it past [`BYTES_MAX`].
fn append(folder: &Path, line: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let path = folder.join(FILE);
    let length = std::fs::metadata(&path).map_or(0, |metadata| metadata.len());
    let adding = u64::try_from(line.len()).unwrap_or(u64::MAX);
    if length > 0 && length.saturating_add(adding) > BYTES_MAX {
        // One that cannot be moved (another program holds the older file
        // open, say) is written to past its cap rather than the event
        // lost; the next line tries again.
        let _ = std::fs::rename(&path, folder.join(OLDER));
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?
        .write_all(line)
}

/// `time` in UTC, to the second, as ISO 8601: `2026-12-08T21:04:05Z`.
#[must_use]
pub fn utc(time: SystemTime) -> String {
    let seconds = time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0);
    let of_day = seconds % 86_400;
    // Howard Hinnant's days-to-civil: the proleptic Gregorian calendar.
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        of_day / 3600,
        of_day % 3600 / 60,
        of_day % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    #[test]
    fn times_are_utc_to_the_second() {
        assert_eq!(utc(at(0)), "1970-01-01T00:00:00Z");
        // 2000-02-29, a leap day of a year divisible by 400.
        assert_eq!(utc(at(951_782_400)), "2000-02-29T00:00:00Z");
        assert_eq!(utc(at(1_796_763_845)), "2026-12-08T21:04:05Z");
        assert_eq!(utc(at(1_798_761_599)), "2026-12-31T23:59:59Z");
        assert_eq!(utc(at(1_798_761_600)), "2027-01-01T00:00:00Z");
    }

    #[test]
    fn the_cap_holds_its_value() {
        assert_eq!(BYTES_MAX, 512 * 1024);
        assert_eq!(NAME_MAX, 256);
        assert_eq!(ACCEPTED_EVERY, Duration::from_secs(60));
    }

    #[test]
    fn a_panic_waits_for_another_threads_write_but_not_its_own() {
        // V16.3.4 (#920): the hook's entry is not dropped because a link
        // thread is writing a filing at the time; on the thread that holds
        // the lock it answers at once that it could not.
        let dir =
            std::env::temp_dir().join(format!("af-desktop-log-panic-held-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let log = SecurityLog::default();
        log.keep_in(dir.clone());
        let (held, holding) = std::sync::mpsc::channel();
        let other = log.clone();
        let writer = std::thread::spawn(move || {
            let _folder = other.folder.lock().unwrap_or_else(PoisonError::into_inner);
            held.send(()).unwrap_or_default();
            std::thread::sleep(Duration::from_millis(300));
        });
        holding.recv().unwrap_or_default();
        assert!(log.try_record(Entry::new(codes::PANICKED)));
        writer.join().unwrap_or_default();
        {
            let _writing = Writing::here();
            assert!(!log.try_record(Entry::new(codes::PANICKED)));
        }
        let text = std::fs::read_to_string(dir.join(FILE)).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(text.lines().count(), 1, "{text}");
        // Not kept: nothing written, and said so.
        assert!(!SecurityLog::default().try_record(Entry::new(codes::PANICKED)));
    }

    #[test]
    fn a_name_is_kept_to_its_cap_at_a_characters_end() {
        let long = format!("a{}", "é".repeat(200));
        let kept = short(Some(long)).unwrap_or_default();
        assert_eq!(kept.len(), NAME_MAX - 1);
        assert!(kept.ends_with('é'));
        assert_eq!(short(Some("codex".to_owned())).as_deref(), Some("codex"));
    }
}
