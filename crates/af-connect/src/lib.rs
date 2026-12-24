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
//!   `claude mcp remove`, its own commands, make the change.
//!
//! An entry already there is replaced only when it is the one the user was
//! shown ([`Refused::Changed`] otherwise).

mod codex;
mod json;
mod places;
mod run;

pub use places::Places;

use json::Unexpected;
use serde::{Deserialize, Serialize};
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
    /// Claude Desktop has our bundle installed, or Claude Code our plugin,
    /// of `version` where it says one, `older` than this application.
    /// `also` is what an entry of its settings starts beside it: both run.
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
    /// The copy of it that a change leaves; none where there is no file to
    /// copy, and for Claude Code, whose own command makes the change.
    pub copy: Option<String>,
    /// What the tool would start once connected, with the arguments an
    /// af-mcp was given before.
    pub runs: String,
}

/// What was done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Done {
    /// How the tool is set up now.
    pub now: Found,
    /// The copy of the settings as they were, where a file was changed.
    pub copy: Option<String>,
}

/// Why nothing was changed.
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
    /// Claude Code's own command did not do it.
    Command,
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
        }
    }
}

impl From<Unexpected> for Refused {
    fn from(_: Unexpected) -> Self {
        Self::Unreadable
    }
}

/// How `tool` is set up, `af_mcp` being this application's.
pub fn look(tool: Tool, places: &Places, af_mcp: &Path) -> Found {
    let program = af_mcp.to_string_lossy().into_owned();
    let Some(file) = places.settings(tool) else {
        return Found {
            tool,
            state: State::Absent,
            settings: None,
            copy: None,
            runs: line(&program, &[]),
        };
    };
    let read = read(&file).and_then(|text| Ok(entry(tool, &text)?));
    let args = kept(read.as_ref().ok().and_then(Option::as_ref));
    Found {
        tool,
        copy: (tool != Tool::ClaudeCode && file.exists())
            .then(|| next_copy(&file))
            .flatten()
            .map(|copy| copy.to_string_lossy().into_owned()),
        settings: Some(file.to_string_lossy().into_owned()),
        runs: line(&program, &args),
        state: read.map_or(State::Unreadable, |entry| {
            state(tool, places, &file, entry, af_mcp)
        }),
    }
}

/// How `tool` is set up, with `entry` under our name in its settings.
fn state(tool: Tool, places: &Places, file: &Path, entry: Option<Entry>, af_mcp: &Path) -> State {
    let package = match tool {
        Tool::ClaudeDesktop => file.parent().and_then(places::bundle).map(Some),
        Tool::ClaudeCode => places.plugin().then_some(None),
        Tool::Codex => None,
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
        Some(entry) if same_program(&entry.command, af_mcp) => {
            State::Connected { args: entry.args }
        }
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
/// `seen` is its command as [`State`] gave it, none where there was none. With our bundle
/// or plugin installed the entry beside it is taken out instead: one server
/// is left.
///
/// # Errors
///
/// [`Refused`]: nothing was changed.
pub fn connect(
    tool: Tool,
    places: &Places,
    af_mcp: &Path,
    seen: Option<&str>,
) -> Result<Done, Refused> {
    let found = look(tool, places, af_mcp);
    let (there, packaged) = match &found.state {
        State::Absent | State::NoProgram | State::Connected { .. } => return Err(Refused::Nothing),
        State::Unreadable => return Err(Refused::Unreadable),
        State::NotConnected => (None, false),
        State::Other { command } => (Some(command.as_str()), false),
        State::Package { also: None, .. } => return Err(Refused::Nothing),
        State::Package { also, .. } => (also.as_deref(), true),
    };
    if there != seen {
        return Err(Refused::Changed);
    }
    let program = af_mcp.to_string_lossy().into_owned();
    let change = if packaged {
        None
    } else {
        Some(program.as_str())
    };
    apply(tool, places, af_mcp, change)
}

/// Takes this application's af-mcp out of `tool`.
///
/// # Errors
///
/// [`Refused`]: nothing was changed.
pub fn disconnect(tool: Tool, places: &Places, af_mcp: &Path) -> Result<Done, Refused> {
    match look(tool, places, af_mcp).state {
        State::Connected { .. } => apply(tool, places, af_mcp, None),
        State::Unreadable => Err(Refused::Unreadable),
        _ => Err(Refused::Nothing),
    }
}

/// Our entry set to start `program`, or taken out where there is none.
fn apply(
    tool: Tool,
    places: &Places,
    af_mcp: &Path,
    program: Option<&str>,
) -> Result<Done, Refused> {
    let file = places.settings(tool).ok_or(Refused::Nothing)?;
    let before = read(&file)?;
    let old = entry(tool, &before)?;
    let args = kept(old.as_ref());
    let copy = if tool == Tool::ClaudeCode {
        let claude = places.claude_code().ok_or(Refused::Command)?;
        run::claude_code(&claude, places, old.as_ref(), program, &args)?;
        None
    } else {
        let after = match (tool, program) {
            (Tool::Codex, Some(program)) => codex::set(&before, NAME, program, &args)?,
            (Tool::Codex, None) => codex::remove(&before, NAME)?,
            (_, Some(program)) => json::set(&before, NAME, &json_entry(program, &args))?,
            (_, None) => json::remove(&before, NAME)?,
        };
        write(&file, &before, &after)?
    };
    let now = look(tool, places, af_mcp);
    // Read back: what is said is what the file holds.
    let as_asked = match (&now.state, program) {
        (State::Connected { .. }, Some(_)) | (State::NotConnected, None) => true,
        (State::Package { also, .. }, None) => also.is_none(),
        _ => false,
    };
    if !as_asked {
        return Err(if tool == Tool::ClaudeCode {
            Refused::Command
        } else {
            Refused::Changed
        });
    }
    Ok(Done {
        now,
        copy: copy.map(|copy| copy.to_string_lossy().into_owned()),
    })
}

/// An entry under our name.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    command: String,
    args: Vec<String>,
    /// As the file has it, for Claude Code to have it back.
    json: Option<serde_json::Value>,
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

fn json_entry(program: &str, args: &[String]) -> serde_json::Value {
    let mut entry = serde_json::json!({ "command": program });
    if !args.is_empty() {
        entry["args"] = args.into();
    }
    entry
}

fn entry(tool: Tool, text: &str) -> Result<Option<Entry>, Unexpected> {
    if tool == Tool::Codex {
        return Ok(codex::entry(text, NAME)?.map(|(command, args)| Entry {
            command,
            args,
            json: None,
        }));
    }
    let Some(json) = json::entry(text, NAME)? else {
        return Ok(None);
    };
    let command = json
        .get("command")
        .or_else(|| json.get("url"))
        .and_then(serde_json::Value::as_str)
        .ok_or(Unexpected)?
        .to_owned();
    let args = json
        .get("args")
        .and_then(serde_json::Value::as_array)
        .map(|args| {
            args.iter()
                .filter_map(|arg| arg.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    Ok(Some(Entry {
        command,
        args,
        json: Some(json),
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

/// `after` in place of `before`, copied beside it first; the copy's path,
/// none where there was no file. Refused when the file changed meanwhile.
fn write(file: &Path, before: &str, after: &str) -> Result<Option<PathBuf>, Refused> {
    let copy = if file.exists() {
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
