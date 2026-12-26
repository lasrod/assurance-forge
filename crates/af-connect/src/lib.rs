//! Sets up the user's own AI tools to start af-mcp (#1619): finds each on
//! this computer, says how it is set up, and connects or disconnects it,
//! as the user asked and confirmed.
//!
//! What it may change is one entry, under the name [`NAME`], of the tool's
//! own settings, and nothing else:
//!
//! - **Claude Desktop**: `claude_desktop_config.json`, and **Codex**:
//!   `config.toml`. The file is copied beside itself first, and written
//!   whole or not at all. One that does not read as expected is left alone.
//! - **Claude Code** keeps its settings in a file its running sessions
//!   write all the time, so that file is only read: `claude mcp add` and
//!   `claude mcp remove`, its own commands, make the change. The entry
//!   that goes is kept in a file beside it first. Where the change fails
//!   it is put back by a command too, unless it holds more than a program
//!   and its arguments: that can be a key, which other programs could read
//!   on the command line, so the user is told where the file is instead.
//!   Arguments are on a command line whenever Claude Code starts the server.
//!
//! An entry already there is replaced only when it is the one the user was
//! shown ([`Refused::Changed`] otherwise).

mod codex;
mod json;
mod places;
mod run;
pub mod setup;
pub mod shell;

pub use places::Places;

use crate::json::Unexpected;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::{Path, PathBuf};

/// The name af-mcp is registered under in every tool.
pub const NAME: &str = "assurance-forge";

/// The most of a settings file that is read. Claude Code's holds its
/// projects' history too.
const LARGEST: u64 = 64 * 1024 * 1024;

/// An AI tool that can be connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tool {
    ClaudeDesktop,
    ClaudeCode,
    Codex,
}

/// The tools, in the order they are shown.
pub const TOOLS: [Tool; 3] = [Tool::ClaudeDesktop, Tool::ClaudeCode, Tool::Codex];

/// How a tool is set up now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum State {
    /// Not found on this computer.
    Absent,
    /// Found, with no Assurance Forge server.
    NotConnected,
    /// It starts this application's af-mcp, with `args` of the user's own.
    Connected { args: Vec<String> },
    /// Our name starts another program: `command` is it and its arguments,
    /// an older server's or an af-mcp elsewhere.
    Other { command: String },
    /// Claude Desktop has our bundle installed, or Claude Code or Codex our
    /// plugin, of `version` where it says one, `older` than this
    /// application. `also` is what an entry of its settings starts beside
    /// it: both run. Codex runs the entry alone, and is then not in this
    /// state.
    Package {
        version: Option<String>,
        older: bool,
        also: Option<String>,
    },
    /// Its settings could not be read, or are not as expected.
    Unreadable,
    /// Claude Code's settings are there, and the program is not found.
    NoProgram,
}

/// A tool, how it is set up, and what connecting it would do: what the
/// user is shown before they confirm.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub tool: Tool,
    #[serde(flatten)]
    pub state: State,
    /// The settings file, where the tool was found.
    pub settings: Option<String>,
    /// What a change leaves beside it: a copy of the file, or for Claude
    /// Code the entry that goes; none where nothing goes.
    pub copy: Option<String>,
    /// What the tool would start once connected, with the arguments an
    /// af-mcp was given before.
    pub runs: String,
    /// The entry there now, by a word that is another once any of it
    /// changes: what [`connect`] and [`disconnect`] are given back. None
    /// where there is none.
    pub entry: Option<String>,
    /// What else the entry holds than its program and arguments, by name
    /// alone (`env`), as its values can be keys: it goes with the entry.
    pub more: Vec<String>,
}

/// What was done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Done {
    /// How the tool is set up now.
    pub now: Found,
    /// The copy left, where there is one.
    pub copy: Option<String>,
}

/// Why it was not done. Nothing was changed, but where it says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The tool is not there, or there is nothing of ours to change.
    Nothing,
    /// The settings are not what the user was shown.
    Changed,
    /// The settings could not be read, or are not as expected.
    Unreadable,
    /// The copy or the settings could not be written.
    Unwritten,
    /// Claude Code's own command did not do it; an entry it took out was
    /// put back.
    Command,
    /// Connecting, Claude Code's own command took the entry out, and neither the new
    /// one nor it could be put in, or it holds what may be a key and was not
    /// put on a command line (#1742): what it held is in the copy.
    Lost,
    /// It was written, and the settings are something else again: the tool
    /// wrote its own over it.
    NotKept,
    /// Claude Code's settings could not be read after its commands ran: what
    /// came of them is not known. `kept`: an entry that was there is in the
    /// copy.
    Unread { kept: bool },
}

impl Refused {
    /// Its code, as the page words it.
    pub fn code(self) -> &'static str {
        match self {
            Self::Nothing => "agent-tool-nothing",
            Self::Changed => "agent-tool-changed",
            Self::Unreadable => "agent-tool-unreadable",
            Self::Unwritten => "agent-tool-unwritten",
            Self::Command => "agent-tool-command",
            Self::Lost => "agent-tool-lost",
            Self::NotKept => "agent-tool-not-kept",
            Self::Unread { kept: true } => "agent-tool-unread-kept",
            Self::Unread { kept: false } => "agent-tool-unread",
        }
    }
}

impl From<Unexpected> for Refused {
    fn from(_: Unexpected) -> Self {
        Self::Unreadable
    }
}

/// A tool's settings, read once: what a change is decided on and made from.
struct Settings {
    file: PathBuf,
    text: Result<(String, Option<Entry>), Refused>,
}

impl Settings {
    fn of(tool: Tool, places: &Places) -> Option<Self> {
        let file = places.settings(tool)?;
        let text = read(&file).and_then(|text| {
            let entry = entry(tool, &text)?;
            Ok((text, entry))
        });
        Some(Self { file, text })
    }

    fn found(&self, tool: Tool, places: &Places, af_mcp: &Path) -> Found {
        let read = self.text.as_ref().ok();
        let entry = read.and_then(|(_, entry)| entry.as_ref());
        let leaves = if tool == Tool::ClaudeCode {
            entry.is_some()
        } else {
            self.file.exists()
        };
        Found {
            tool,
            state: read.map_or(State::Unreadable, |(text, _)| {
                state(tool, places, &self.file, text, entry, af_mcp)
            }),
            settings: Some(self.file.to_string_lossy().into_owned()),
            copy: leaves
                .then(|| next_copy(&self.file))
                .flatten()
                .map(|copy| copy.to_string_lossy().into_owned()),
            runs: line(&af_mcp.to_string_lossy(), &kept(entry)),
            entry: entry.map(Entry::word),
            more: entry.map(Entry::more).unwrap_or_default(),
        }
    }
}

/// How `tool` is set up, `af_mcp` being this application's.
pub fn look(tool: Tool, places: &Places, af_mcp: &Path) -> Found {
    Settings::of(tool, places).map_or_else(
        || Found {
            tool,
            state: State::Absent,
            settings: None,
            copy: None,
            runs: line(&af_mcp.to_string_lossy(), &[]),
            entry: None,
            more: Vec::new(),
        },
        |settings| settings.found(tool, places, af_mcp),
    )
}

/// How `tool` is set up, with `entry` under our name in its settings, the
/// `text` of `file`.
fn state(
    tool: Tool,
    places: &Places,
    file: &Path,
    text: &str,
    entry: Option<&Entry>,
    af_mcp: &Path,
) -> State {
    let package = match tool {
        Tool::ClaudeDesktop => file.parent().and_then(places::bundle).map(Some),
        Tool::ClaudeCode => places.plugin().then_some(None),
        // An entry under the plugin's name takes its server's place (seen
        // in Codex 0.180 on 24 December 2026, not documented).
        Tool::Codex => (entry.is_none() && codex::plugin(text, NAME)).then_some(None),
    };
    if let Some(version) = package {
        return State::Package {
            older: version.as_deref().is_some_and(older),
            version,
            also: entry.map(|entry| line(&entry.command, &entry.args)),
        };
    }
    if tool == Tool::ClaudeCode && places.claude_code().is_none() {
        return State::NoProgram;
    }
    match entry {
        None => State::NotConnected,
        Some(entry) if same_program(&entry.command, af_mcp) => State::Connected {
            args: entry.args.clone(),
        },
        Some(entry) => State::Other {
            command: line(&entry.command, &entry.args),
        },
    }
}

/// Whether `version` is before this application's: by its numbers alone,
/// so a test version of the same release is not called older.
fn older(version: &str) -> bool {
    let numbers = |text: &str| {
        text.split(['-', '+'])
            .next()
            .unwrap_or_default()
            .split('.')
            .map(|number| number.parse().ok())
            .collect::<Option<Vec<u32>>>()
    };
    match (numbers(version), numbers(env!("CARGO_PKG_VERSION"))) {
        (Some(theirs), Some(ours)) => theirs < ours,
        _ => false,
    }
}

/// Has `tool` start `af_mcp`, in place of the entry the user was shown:
/// `seen` is [`Found::entry`] as it was then. With our bundle or plugin
/// installed the entry beside it is taken out instead: one server is left.
///
/// # Errors
///
/// [`Refused`], which says whether anything was changed.
pub fn connect(
    tool: Tool,
    places: &Places,
    af_mcp: &Path,
    seen: Option<&str>,
) -> Result<Done, Refused> {
    let settings = Settings::of(tool, places).ok_or(Refused::Nothing)?;
    let program = match settings.found(tool, places, af_mcp).state {
        State::Unreadable => return Err(Refused::Unreadable),
        State::NotConnected | State::Other { .. } => Some(af_mcp),
        State::Package { also: Some(_), .. } => None,
        _ => return Err(Refused::Nothing),
    };
    apply(tool, places, af_mcp, settings, program, seen)
}

/// Takes this application's af-mcp out of `tool`, `seen` as for
/// [`connect`].
///
/// # Errors
///
/// [`Refused`], which says whether anything was changed.
pub fn disconnect(
    tool: Tool,
    places: &Places,
    af_mcp: &Path,
    seen: Option<&str>,
) -> Result<Done, Refused> {
    let settings = Settings::of(tool, places).ok_or(Refused::Nothing)?;
    match settings.found(tool, places, af_mcp).state {
        State::Connected { .. } => apply(tool, places, af_mcp, settings, None, seen),
        State::Unreadable => Err(Refused::Unreadable),
        _ => Err(Refused::Nothing),
    }
}

/// Takes `af_mcp` out of `tool` as its program goes: also from beside our
/// bundle or plugin, where [`disconnect`] has nothing to offer. An entry
/// that starts another program stays, as does a file that does not read.
///
/// # Errors
///
/// [`Refused`], when the entry is there and could not be taken out.
pub fn leave(tool: Tool, places: &Places, af_mcp: &Path) -> Result<(), Refused> {
    let Some(settings) = Settings::of(tool, places) else {
        return Ok(());
    };
    let ours = settings
        .text
        .as_ref()
        .ok()
        .and_then(|(_, entry)| entry.as_ref())
        .filter(|entry| same_program(&entry.command, af_mcp))
        .map(Entry::word);
    match ours {
        Some(seen) => apply(tool, places, af_mcp, settings, None, Some(&seen)).map(drop),
        None => Ok(()),
    }
}

/// Our entry set to start `program`, or taken out where there is none, in
/// the settings it was decided on.
fn apply(
    tool: Tool,
    places: &Places,
    af_mcp: &Path,
    settings: Settings,
    program: Option<&Path>,
    seen: Option<&str>,
) -> Result<Done, Refused> {
    let Settings { file, text } = settings;
    let (before, old) = text?;
    if old.as_ref().map(Entry::word).as_deref() != seen {
        return Err(Refused::Changed);
    }
    let args = kept(old.as_ref());
    // Disconnect asks nothing where the entry is only ours, which Connect
    // writes again: so it leaves no copy the user was not told of.
    let only_ours = program.is_none()
        && old.as_ref().is_some_and(|old| {
            same_program(&old.command, af_mcp) && old.args.is_empty() && old.plain()
        });
    // A path that is not text would be written as another.
    let program = program
        .map(|program| program.to_str().ok_or(Refused::Nothing))
        .transpose()?;
    let copy = if tool == Tool::ClaudeCode {
        claude_code(places, &file, old.as_ref(), program, &args, !only_ours)?
    } else {
        let after = match (tool, program) {
            (Tool::Codex, Some(program)) => codex::set(&before, NAME, program, &args)?,
            (Tool::Codex, None) => codex::remove(&before, NAME)?,
            (_, Some(program)) => json::set(&before, NAME, &json_entry(program, &args))?,
            (_, None) => json::remove(&before, NAME)?,
        };
        write(&file, &before, &after, !only_ours)?
    };
    // Read back: what is said is what the file holds.
    let now = look(tool, places, af_mcp);
    let as_asked = match (&now.state, program) {
        (State::Connected { .. }, Some(_)) | (State::NotConnected, None) => true,
        (State::Package { also, .. }, None) => also.is_none(),
        _ => false,
    };
    if !as_asked {
        return Err(Refused::NotKept);
    }
    Ok(Done {
        now,
        copy: copy.map(|copy| copy.to_string_lossy().into_owned()),
    })
}

/// Claude Code's own commands, judged by what its settings then hold, not
/// by what they answer. The entry that goes is kept in a file first; where
/// the change did not come about it is put back, and that file goes; one
/// that may hold a key is not put back, and its file stays
/// ([`Entry::plain`]). The file stays too where the settings do not read
/// afterwards: nothing more is done to what cannot be seen.
fn claude_code(
    places: &Places,
    file: &Path,
    old: Option<&Entry>,
    program: Option<&str>,
    args: &[String],
    keep: bool,
) -> Result<Option<PathBuf>, Refused> {
    let claude = places.claude_code().ok_or(Refused::Command)?;
    let copy = old
        .filter(|_| keep)
        .map(|old| entry_kept(file, old))
        .transpose()?;
    if old.is_some() {
        run::remove(&claude, places);
    }
    if let Some(program) = program {
        run::add(&claude, places, program, args);
    }
    let unread = |_| Refused::Unread {
        kept: copy.is_some(),
    };
    let now = settled(file).map_err(unread)?;
    let done = match (&now, program) {
        (None, None) => true,
        (Some(now), Some(program)) => now.command == program && now.args == args,
        _ => false,
    };
    if done {
        return Ok(copy);
    }
    let Some(old) = old else {
        return Err(Refused::Command);
    };
    let is_back = |now: &Option<Entry>| now.as_ref().is_some_and(|now| now.holds(old));
    if !is_back(&now) {
        // Disconnecting, the old one went as asked, and another is there.
        if program.is_none() {
            return Err(Refused::NotKept);
        }
        if !old.plain() {
            return Err(Refused::Lost);
        }
        if now.is_some() {
            run::remove(&claude, places);
        }
        run::add_json(&claude, places, &old.value);
        if !is_back(&settled(file).map_err(unread)?) {
            return Err(Refused::Lost);
        }
    }
    if let Some(copy) = copy {
        let _ = std::fs::remove_file(copy);
    }
    Err(Refused::Command)
}

/// Claude Code's entry, read again for a moment while the file is being
/// written by one of its sessions.
fn settled(file: &Path) -> Result<Option<Entry>, Refused> {
    let mut found = Err(Refused::Unreadable);
    for _ in 0..5 {
        found = read(file).and_then(|text| Ok(entry(Tool::ClaudeCode, &text)?));
        if found.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    found
}

/// An entry under our name.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    command: String,
    args: Vec<String>,
    /// All it holds.
    value: Value,
}

impl Entry {
    /// [`Found::entry`]: of all it holds, and not what that is.
    fn word(&self) -> String {
        let mut hasher = DefaultHasher::new();
        self.value.to_string().hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }

    /// [`Found::more`]: also what the entry's line does not show of its
    /// program, arguments, address and type.
    fn more(&self) -> Vec<String> {
        let empty = |value: &Value| match value {
            Value::Null => true,
            Value::Array(values) => values.is_empty(),
            Value::Object(values) => values.is_empty(),
            _ => false,
        };
        self.value
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(key, value)| {
                let shown = match key.as_str() {
                    "command" => true,
                    "url" => self.value.get("command").is_none(),
                    "args" => value
                        .as_array()
                        .is_some_and(|args| args.iter().all(Value::is_string)),
                    "type" => *value == "stdio",
                    _ => false,
                };
                !shown && !empty(value)
            })
            .map(|(key, _)| key.clone())
            .collect()
    }

    /// Whether it is a program and its arguments and nothing else, in the
    /// form Claude Code writes: what its tool puts on a command line itself
    /// when it starts it. Anything else, an `env`, `headers`, an address or
    /// a field not known here, can be a key.
    fn plain(&self) -> bool {
        self.value.get("command").is_some() && self.more().is_empty()
    }

    /// Whether it has all that `other` has; Claude Code may add to it.
    fn holds(&self, other: &Self) -> bool {
        other.value.as_object().is_some_and(|other| {
            other
                .iter()
                .all(|(key, value)| self.value.get(key) == Some(value))
        })
    }
}

/// The arguments of `old` that a new entry keeps: an af-mcp's own, so the
/// folders the user allowed it stay allowed. Another program's mean nothing
/// to it.
fn kept(old: Option<&Entry>) -> Vec<String> {
    old.filter(|old| is_af_mcp(&old.command))
        .map(|old| old.args.clone())
        .unwrap_or_default()
}

/// A program and its arguments, to be read and compared, never run: a word
/// with a space in quotes.
fn line(program: &str, args: &[String]) -> String {
    std::iter::once(program)
        .chain(args.iter().map(String::as_str))
        .map(|word| {
            if word.is_empty() || word.contains(char::is_whitespace) {
                format!("\"{word}\"")
            } else {
                word.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn json_entry(program: &str, args: &[String]) -> Value {
    let mut entry = json!({ "command": program });
    if !args.is_empty() {
        entry["args"] = args.into();
    }
    entry
}

fn entry(tool: Tool, text: &str) -> Result<Option<Entry>, Unexpected> {
    let value = if tool == Tool::Codex {
        codex::entry(text, NAME)?
    } else {
        json::entry(text, NAME)?
    };
    let Some(value) = value else {
        return Ok(None);
    };
    // A server reached by an address has no command: named, not ours.
    let command = value
        .get("command")
        .or_else(|| value.get("url"))
        .and_then(Value::as_str)
        .ok_or(Unexpected)?
        .to_owned();
    let args = value
        .get("args")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|arg| arg.as_str().map(str::to_owned))
        .collect();
    Ok(Some(Entry {
        command,
        args,
        value,
    }))
}

/// The settings' text; empty where there is no file yet.
fn read(file: &Path) -> Result<String, Refused> {
    match std::fs::metadata(file) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
        Ok(metadata) if metadata.is_file() && metadata.len() <= LARGEST => {}
        _ => return Err(Refused::Unreadable),
    }
    std::fs::read_to_string(file).map_err(|_| Refused::Unreadable)
}

/// `after` in place of `before`, copied beside it first where it is to be
/// kept; the copy's path, none where there was no file. Refused when the file changed meanwhile.
fn write(file: &Path, before: &str, after: &str, keep: bool) -> Result<Option<PathBuf>, Refused> {
    let copy = if keep && file.exists() {
        Some(copied(file, before)?)
    } else {
        None
    };
    let undo = |refused| {
        if let Some(copy) = &copy {
            let _ = std::fs::remove_file(copy);
        }
        refused
    };
    if read(file)? != before {
        return Err(undo(Refused::Changed));
    }
    af_files::write_whole(file, after.as_bytes()).map_err(|_| undo(Refused::Unwritten))?;
    Ok(copy)
}

/// `text` in a new file beside `file`, never over an earlier copy, readable
/// by whom `file` is: settings can hold keys.
fn copied(file: &Path, text: &str) -> Result<PathBuf, Refused> {
    let copy = next_copy(file).ok_or(Refused::Unwritten)?;
    // The system's copy takes the permissions along.
    std::fs::copy(file, &copy).map_err(|_| Refused::Unwritten)?;
    if std::fs::read_to_string(&copy).ok().as_deref() == Some(text) {
        Ok(copy)
    } else {
        let _ = std::fs::remove_file(&copy);
        Err(Refused::Changed)
    }
}

/// The entry `old` in a new file beside `file`, as settings hold it, and
/// the user's alone to read: it can hold keys.
fn entry_kept(file: &Path, old: &Entry) -> Result<PathBuf, Refused> {
    use std::io::Write as _;
    let copy = next_copy(file).ok_or(Refused::Unwritten)?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let text = json!({ "mcpServers": { NAME: old.value } });
    options
        .open(&copy)
        .and_then(|mut file| {
            file.write_all(format!("{text:#}\n").as_bytes())?;
            file.sync_all()
        })
        .map_err(|_| Refused::Unwritten)?;
    Ok(copy)
}

/// The first name beside `file` no earlier copy has.
fn next_copy(file: &Path) -> Option<PathBuf> {
    let name = file.file_name()?.to_string_lossy();
    (1..1000)
        .map(|n| file.with_file_name(format!("{name}.before-assurance-forge-{n}")))
        .find(|copy| !copy.exists())
}

/// Whether `command` is an af-mcp, by its name.
fn is_af_mcp(command: &str) -> bool {
    let name = command.rsplit(['/', '\\']).next().unwrap_or(command);
    let name = name.to_ascii_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name) == "af-mcp"
}

/// Whether `command` names the program at `path`: Windows takes either
/// slash, and letters of either case.
fn same_program(command: &str, path: &Path) -> bool {
    let spelled = |text: &str| {
        if cfg!(windows) {
            text.replace('/', "\\").to_lowercase()
        } else {
            text.to_owned()
        }
    };
    spelled(command) == spelled(&path.to_string_lossy())
}

#[cfg(test)]
mod tests;
