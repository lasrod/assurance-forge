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
use std::time::SystemTime;

use af_link::log::short;

use serde::Serialize;

/// The log, in the application's data folder.
pub const FILE: &str = "security-events.jsonl";

/// The log before [`FILE`], kept until [`FILE`] is full in its turn.
pub const OLDER: &str = "security-events.1.jsonl";

/// The most a log file holds: 512 KiB, a few thousand events.
pub const BYTES_MAX: u64 = 512 * 1024;

/// The longest a name in a line is kept, and what each line says happened:
/// the security event log's form, which af-mcp's standard error shares
/// (`af_link::log`).
pub use af_link::log::{NAME_MAX, codes, utc};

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

    /// The user withdrew **Always for this client** from `client` (#1280).
    #[must_use]
    pub fn always_withdrawn(client: &str) -> Self {
        Self {
            client: Some(client.to_owned()),
            ..Self::new(codes::ALWAYS_WITHDRAWN)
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

    /// What became of `call`, a filing, answered with `reply`: refused too
    /// when each node of several was (#1924), by the first one's code.
    #[must_use]
    pub fn filing(call: &af_link::Call, reply: &af_link::Reply) -> Self {
        let (code, refusal) = match reply {
            af_link::Reply::Answer { answer } => match none_recorded(answer) {
                Some(refusal) => (codes::FILING_REFUSED, Some(refusal)),
                None => (codes::FILING_ALLOWED, None),
            },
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
        "record_reviews" | "file_finding" | "mark_nothing_found" | "assess" | "cite_finding"
        | "no_longer_applies" | "amend_finding" | "withdraw_finding" | "suggest_decision" => true,
        "propose" => !call
            .arguments
            .as_ref()
            .and_then(|arguments| arguments.get("preview"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        _ => false,
    }
}

/// The code the first node of a `record_reviews` answer was refused with,
/// when every node was.
fn none_recorded(answer: &serde_json::Value) -> Option<String> {
    let reviews = answer.get("reviews")?.as_array()?;
    let mut refused = reviews.iter().map(|each| each["refused"]["code"].as_str());
    let first = refused.next()??;
    refused.all(|code| code.is_some()).then(|| first.to_owned())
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
        let Some(mut line) = af_link::log::line(&entry) else {
            return false;
        };
        line.push('\n');
        append(folder, line.as_bytes()).is_ok()
    }

    /// What hears the link's connections (af-link's [`af_link::Events`]):
    /// each one, let in or refused (SD13, changed on 14 December 2026: af-mcp
    /// connects once per call, a wait for the user's decision included, and
    /// each is an authentication, ASVS V16.3.1).
    #[must_use]
    pub fn link_events(&self) -> af_link::Events {
        let log = self.clone();
        Arc::new(move |event| log.record(Entry::link(event)))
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_cap_holds_its_value() {
        assert_eq!(BYTES_MAX, 512 * 1024);
        assert_eq!(NAME_MAX, 256);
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
}
