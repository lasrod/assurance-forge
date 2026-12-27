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
use std::io::Write as _;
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
    /// Code the entry that goes; none where nothing goes, or only what
    /// Connect writes again. Where it is taken by then, [`Done::copy`] is
    /// another.
    pub copy: Option<String>,
    /// What the tool would start once connected, with the arguments an
    /// af-mcp was given before.
    pub runs: String,
    /// The settings and the entry in them now, or that there is none, by a
    /// word that is another once the file is another, any of the entry
    /// changes, or [`connect`] would take it out and not replace it: what
    /// [`connect`] and [`disconnect`] are given back. None where no settings
    /// were read.
    pub entry: Option<String>,
    /// What else the entry holds than what is shown of it, by name alone
    /// (`env`), as its values can be keys: it goes with the entry. Of one
    /// with an address that is all but the host.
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

/// Why it was not done. Nothing was changed, but where it says so. A path
/// is that of the copy really made of what was there, and still there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The tool is not there, or there is nothing of ours to change.
    Nothing,
    /// The settings are not what the user was shown.
    Changed,
    /// The settings could not be read, or are not as expected.
    Unreadable,
    /// The copy or the settings could not be written.
    Unwritten,
    /// Claude Code's own command did not do it: an entry that was there is
    /// there still, or was put back.
    Command,
    /// Connecting, Claude Code's own command took the entry out, and neither
    /// the new one nor it could be put in, or it holds what may be a key and
    /// was not put on a command line (#1742).
    Lost(PathBuf),
    /// It was written, and the settings do not hold it any more: there is no
    /// entry, or the old one is back. What changed them is not known.
    NotKept(Option<PathBuf>),
    /// Another entry than the old and the new one is there after the change.
    /// It was left as it is.
    Other(Option<PathBuf>),
    /// The settings could not be read after the change, or are gone: what
    /// came of it is not known, and nothing more was done.
    Unread(Option<PathBuf>),
    /// Claude Code's own command cannot be seen to have ended: it may still
    /// change the settings, and nothing more was done.
    Running(Option<PathBuf>),
    /// The copy could not be written whole, nor deleted again: it holds a
    /// part of what was there, a key perhaps, and is no copy of it.
    Part(PathBuf),
    /// Any of those above that leaves no copy, with the one made for it
    /// still there: it could not be deleted, and it can hold keys.
    Left(Box<Refused>, PathBuf),
}

impl Refused {
    /// Its code, as the page words it.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Nothing => "agent-tool-nothing",
            Self::Changed => "agent-tool-changed",
            Self::Unreadable => "agent-tool-unreadable",
            Self::Unwritten => "agent-tool-unwritten",
            Self::Command => "agent-tool-command",
            Self::Lost(_) => "agent-tool-lost",
            Self::NotKept(_) => "agent-tool-not-kept",
            Self::Other(_) => "agent-tool-other",
            Self::Unread(_) => "agent-tool-unread",
            Self::Running(_) => "agent-tool-running",
            Self::Part(_) => "agent-tool-part",
            Self::Left(refused, _) => refused.code(),
        }
    }

    /// The copy it left, or the part of one.
    pub fn copy(&self) -> Option<&Path> {
        match self {
            Self::Lost(copy) | Self::Left(_, copy) | Self::Part(copy) => Some(copy),
            Self::NotKept(copy) | Self::Other(copy) | Self::Unread(copy) | Self::Running(copy) => {
                copy.as_deref()
            }
            _ => None,
        }
    }
}

/// A [`Refused`] as the page is given it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Refusal {
    pub code: &'static str,
    /// [`Refused::copy`], where the user finds what was there.
    pub copy: Option<String>,
}

impl From<Refused> for Refusal {
    fn from(refused: Refused) -> Self {
        Self {
            code: refused.code(),
            copy: refused
                .copy()
                .map(|copy| copy.to_string_lossy().into_owned()),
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
        Some(Self::at(tool, places.settings(tool)?))
    }

    fn at(tool: Tool, file: PathBuf) -> Self {
        let text = read(&file).and_then(|text| {
            let entry = entry(tool, &text)?;
            Ok((text, entry))
        });
        Self { file, text }
    }

    fn found(&self, tool: Tool, places: &Places, af_mcp: &Path) -> Found {
        let read = self.text.as_ref().ok();
        let entry = read.and_then(|(_, entry)| entry.as_ref());
        let leaves = if tool == Tool::ClaudeCode {
            entry.is_some()
        } else {
            self.file.exists()
        };
        let state = read.map_or(State::Unreadable, |(text, _)| {
            state(tool, places, &self.file, text, entry, af_mcp)
        });
        // What would only be taken out leaves none where `apply` keeps none.
        let goes = matches!(state, State::Connected { .. } | State::Package { .. });
        let beside = matches!(state, State::Package { .. });
        let leaves = leaves && !(goes && entry.is_some_and(|entry| entry.only_ours(af_mcp)));
        Found {
            tool,
            state,
            settings: Some(self.file.to_string_lossy().into_owned()),
            copy: leaves
                .then(|| next_copy(&self.file))
                .flatten()
                .map(|copy| copy.to_string_lossy().into_owned()),
            runs: line(&af_mcp.to_string_lossy(), &kept(entry)),
            entry: read.map(|_| word(&self.file, entry, beside)),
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
            also: entry.map(Entry::shown),
        };
    }
    if tool == Tool::ClaudeCode && places.claude_code().is_none() {
        return State::NoProgram;
    }
    match entry {
        None => State::NotConnected,
        Some(entry) if entry.starts(af_mcp) => State::Connected {
            args: entry.args().to_vec(),
        },
        Some(entry) => State::Other {
            command: entry.shown(),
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
    let found = settings.found(tool, places, af_mcp);
    let program = match found.state {
        State::Unreadable => return Err(Refused::Unreadable),
        State::NotConnected | State::Other { .. } => Some(af_mcp),
        State::Package { also: Some(_), .. } => None,
        _ => return Err(Refused::Nothing),
    };
    if found.entry.as_deref() != seen {
        return Err(Refused::Changed);
    }
    apply(tool, places, af_mcp, settings, program)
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
    let found = settings.found(tool, places, af_mcp);
    match found.state {
        State::Connected { .. } if found.entry.as_deref() != seen => Err(Refused::Changed),
        State::Connected { .. } => apply(tool, places, af_mcp, settings, None),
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
    let ours = matches!(&settings.text, Ok((_, Some(entry))) if entry.starts(af_mcp));
    if ours {
        apply(tool, places, af_mcp, settings, None).map(drop)
    } else {
        Ok(())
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
) -> Result<Done, Refused> {
    let Settings { file, text } = settings;
    let (before, old) = text?;
    let args = kept(old.as_ref());
    // Disconnect asks nothing where the entry is only ours, which Connect
    // writes again: so it leaves no copy the user was not told of.
    let only_ours = program.is_none() && old.as_ref().is_some_and(|old| old.only_ours(af_mcp));
    // A path that is not text would be written as another.
    let program = program
        .map(|program| program.to_str().ok_or(Refused::Nothing))
        .transpose()?;
    let wanted = program.map(|program| json_entry(program, &args));
    let (copy, filled) = if tool == Tool::ClaudeCode {
        let settings = (file.as_path(), before.as_str());
        let new = program.map(|program| (program, args.as_slice()));
        let copy = claude_code(places, settings, old.as_ref(), new, !only_ours)?;
        (copy, !before.trim().is_empty())
    } else {
        let after = match (tool, program) {
            (Tool::Codex, Some(program)) => codex::set(&before, NAME, program, &args)?,
            (Tool::Codex, None) => codex::remove(&before, NAME)?,
            (_, Some(program)) => json::set(&before, NAME, &json_entry(program, &args))?,
            (_, None) => json::remove(&before, NAME)?,
        };
        let copy = write(&file, &before, &after, !only_ours)?;
        (copy, !after.trim().is_empty())
    };
    // Read back: what is said is what the file holds.
    let now = settled(tool, &file, filled);
    if let Some(other) = otherwise(&now, wanted.as_ref(), old.as_ref()) {
        return Err(other(copy));
    }
    Ok(Done {
        now: now.found(tool, places, af_mcp),
        copy: copy.map(|copy| copy.to_string_lossy().into_owned()),
    })
}

/// Why `now` is not as asked, `wanted` being the entry it was to hold; none
/// where it is.
fn otherwise(
    now: &Settings,
    wanted: Option<&Value>,
    old: Option<&Entry>,
) -> Option<fn(Option<PathBuf>) -> Refused> {
    let Ok((_, entry)) = &now.text else {
        return Some(Refused::Unread);
    };
    match (entry, wanted) {
        (None, None) => None,
        (Some(entry), Some(wanted)) if entry.same(wanted) => None,
        (Some(entry), _) if !old.is_some_and(|old| entry.same(&old.value)) => Some(Refused::Other),
        _ => Some(Refused::NotKept),
    }
}

/// Claude Code's own commands, judged by what its settings then hold, not
/// by what they answer: they are read before the first and after each, and
/// the next runs only once the one before it ended and no entry is there.
/// Where they do not read, or hold an entry that is neither the old nor the
/// new one, nothing more is done. The entry that
/// goes is kept in a file first, which goes again only where that entry is
/// seen to be there; one that may hold a key is not put back
/// ([`Entry::plain`]). `remove` takes a name and no entry, so one that
/// another program writes just before it runs goes with it, unseen.
///
/// `file` held `before`; `new` is the program to start and its arguments.
fn claude_code(
    places: &Places,
    (file, before): (&Path, &str),
    old: Option<&Entry>,
    new: Option<(&str, &[String])>,
    keep: bool,
) -> Result<Option<PathBuf>, Refused> {
    let claude = places.claude_code().ok_or(Refused::Command)?;
    let copy = old
        .filter(|_| keep)
        .map(|old| entry_kept(file, old))
        .transpose()?;
    let settings = || settled(Tool::ClaudeCode, file, !before.trim().is_empty()).text;
    let wanted = new.map(|(program, args)| json_entry(program, args));
    let read = || match settings() {
        Ok((_, entry)) => Ok(entry),
        Err(_) => Err(Refused::Unread(copy.clone())),
    };
    // What came of it at `now`, an entry there where none is to be: the new
    // one, which another session of the application may have written, or why
    // it stops.
    let stopped = |now: &Entry| {
        if wanted.as_ref().is_some_and(|wanted| now.same(wanted)) {
            Ok(copy.clone())
        } else if old.is_some_and(|old| now.same(&old.value)) {
            Err(forgotten(copy.as_deref(), Refused::Command))
        } else {
            Err(Refused::Other(copy.clone()))
        }
    };
    let ended = |ended| over(ended, copy.as_deref());
    // Another may have been written since the user was shown this one, or
    // none.
    let changed = match settings() {
        Ok((_, now)) if now.as_ref() == old => None,
        // The one asked for, by another session of the application.
        Ok((_, Some(now))) if wanted.as_ref().is_some_and(|wanted| now.same(wanted)) => {
            return Ok(copy);
        }
        Ok(_) => Some(Refused::Changed),
        Err(refused) => Some(refused),
    };
    if let Some(refused) = changed {
        return Err(forgotten(copy.as_deref(), refused));
    }
    if old.is_some() {
        ended(run::remove(&claude, places))?;
        if let Some(now) = read()? {
            return stopped(&now);
        }
    }
    let Some((program, args)) = new else {
        return Ok(copy);
    };
    ended(run::add(&claude, places, program, args))?;
    if let Some(now) = read()? {
        return stopped(&now);
    }
    // Connecting, what was there has its copy.
    let (Some(old), Some(kept)) = (old, &copy) else {
        return Err(Refused::Command);
    };
    if let Some(plain) = old.plain() {
        ended(run::add_json(&claude, places, &plain))?;
        if let Some(now) = read()? {
            return stopped(&now);
        }
    }
    Err(Refused::Lost(kept.clone()))
}

/// Goes on where a command `ended`: one that still runs could write over the
/// next.
fn over(ended: bool, copy: Option<&Path>) -> Result<(), Refused> {
    if ended {
        Ok(())
    } else {
        Err(Refused::Running(copy.map(Path::to_owned)))
    }
}

/// The settings, read again for a moment while the file is being written
/// by the tool. Where they were `filled`, an empty file or none is one that
/// does not read, and not one without our entry.
fn settled(tool: Tool, file: &Path, filled: bool) -> Settings {
    let mut tries = 0;
    loop {
        let mut found = Settings::at(tool, file.to_owned());
        if filled && matches!(&found.text, Ok((text, _)) if text.trim().is_empty()) {
            found.text = Err(Refused::Unreadable);
        }
        tries += 1;
        if found.text.is_ok() || tries == 5 {
            return found;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// An entry under our name.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    kind: Kind,
    /// All it holds.
    value: Value,
}

/// What an entry is to all that is done with it: shown, kept, replaced or
/// taken out.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    /// It starts a program. None of the arguments where one is not text: a
    /// part would mean another thing.
    Program { command: String, args: Vec<String> },
    /// It has an address, with a program beside it or without, or is of a
    /// type that starts none: never ours. Its [`host`].
    Address(String),
}

impl Entry {
    /// The program it starts, if it does.
    fn program(&self) -> Option<&str> {
        match &self.kind {
            Kind::Program { command, .. } => Some(command),
            Kind::Address(_) => None,
        }
    }

    /// That program's arguments.
    fn args(&self) -> &[String] {
        match &self.kind {
            Kind::Program { args, .. } => args,
            Kind::Address(_) => &[],
        }
    }

    /// The line shown for it.
    fn shown(&self) -> String {
        match &self.kind {
            Kind::Program { command, args } => line(command, args),
            Kind::Address(host) => host.clone(),
        }
    }

    /// Whether it starts the program at `path`.
    fn starts(&self, path: &Path) -> bool {
        self.program()
            .is_some_and(|program| same_program(program, path))
    }

    /// Whether it is what Connect writes, with nothing of the user's own.
    fn only_ours(&self, af_mcp: &Path) -> bool {
        self.starts(af_mcp) && self.args().is_empty() && self.plain().is_some()
    }

    /// [`Found::more`]: every field that is not [`known`], an empty one too,
    /// and of one with an address its program and arguments, not shown.
    fn more(&self) -> Vec<String> {
        let shown = |key: &str| self.program().is_some() || !matches!(key, "command" | "args");
        self.value
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(key, value)| !(known(key, value) && shown(key)))
            .map(|(key, _)| key.clone())
            .collect()
    }

    /// The entry again, where it is a program and its arguments and nothing
    /// else: what Claude Code puts on a command line itself when it starts
    /// it. None where it has any other field, an `env`, `headers`, an
    /// address, or one not known here, empty or not: it can hold a key.
    fn plain(&self) -> Option<Value> {
        let fields = self.value.as_object()?;
        if !fields.iter().all(|(key, value)| known(key, value)) {
            return None;
        }
        let mut plain = json!({ "command": fields.get("command")?.as_str()? });
        if let Some(args) = fields.get("args") {
            plain["args"] = texts(args)?.into();
        }
        if fields.contains_key("type") {
            plain["type"] = "stdio".into();
        }
        if fields.contains_key("env") {
            plain["env"] = json!({});
        }
        Some(plain)
    }

    /// Whether it is `other`, whole, but for what Claude Code writes where
    /// there was nothing: `claude mcp add` a type of `stdio`, no arguments
    /// and an empty `env`, `add-json` no arguments (seen with 2.1.322).
    fn same(&self, other: &Value) -> bool {
        let told = |entry: &Value| {
            let mut value = entry.clone();
            if let Some(fields) = value.as_object_mut() {
                fields.retain(|key, value| match key.as_str() {
                    "type" => *value != "stdio",
                    "args" => *value != json!([]),
                    "env" => *value != json!({}),
                    _ => true,
                });
            }
            value
        };
        told(&self.value) == told(other)
    }
}

/// [`Found::entry`]: of the settings `file`, of all that `entry` holds, and
/// not what that is, and of whether it is `beside` our bundle or plugin,
/// where it is taken out and not replaced.
fn word(file: &Path, entry: Option<&Entry>, beside: bool) -> String {
    let mut hasher = DefaultHasher::new();
    file.hash(&mut hasher);
    entry.map(|entry| entry.value.to_string()).hash(&mut hasher);
    beside.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Whether a field is one of a program and its arguments, as Claude Code
/// writes them, the empty `env` of `claude mcp add` among them.
fn known(key: &str, value: &Value) -> bool {
    match key {
        "command" => value.is_string(),
        "args" => texts(value).is_some(),
        "type" => *value == "stdio",
        "env" => *value == json!({}),
        _ => false,
    }
}

/// The arguments of `old` that a new entry keeps: an af-mcp's own, so the
/// folders the user allowed it stay allowed. Another program's mean nothing
/// to it, nor do those of an entry with an address, which may start none.
fn kept(old: Option<&Entry>) -> Vec<String> {
    old.filter(|old| old.program().is_some_and(is_af_mcp))
        .map(|old| old.args().to_vec())
        .unwrap_or_default()
}

/// A program and its arguments, to be read and compared, never run: where
/// each begins and ends can be read in one way only ([`word_shown`]).
fn line(program: &str, args: &[String]) -> String {
    std::iter::once(program)
        .chain(args.iter().map(String::as_str))
        .map(word_shown)
        .collect::<Vec<_>>()
        .join(" ")
}

/// `word` in quotes where it has a space or a quotation mark, or nothing. A
/// quotation mark in it is written `\"`, and the backslashes just before one,
/// or before the end, twice, as a Windows program reads its command line: so
/// a path is shown as it is but for a backslash at its end (#1819).
fn word_shown(word: &str) -> String {
    let plain = |c: char| !c.is_whitespace() && c != '"';
    if !word.is_empty() && word.chars().all(plain) {
        return word.to_owned();
    }
    let mut shown = String::from('"');
    let mut backslashes = 0;
    for c in word.chars() {
        if c == '"' {
            shown.extend(std::iter::repeat_n('\\', backslashes + 1));
        }
        backslashes = if c == '\\' { backslashes + 1 } else { 0 };
        shown.push(c);
    }
    shown.extend(std::iter::repeat_n('\\', backslashes));
    shown.push('"');
    shown
}

/// The texts of an array that holds nothing else.
fn texts(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|text| text.as_str().map(str::to_owned))
        .collect()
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
    let command = match value.get("command") {
        Some(command) => Some(command.as_str().ok_or(Unexpected)?),
        None => None,
    };
    // Claude Code's own word for how a server is reached; the others are not
    // known to have one.
    let starts = tool != Tool::ClaudeCode || value.get("type").is_none_or(|kind| *kind == "stdio");
    let kind = match (command, value.get("url")) {
        (Some(command), None) if starts => Kind::Program {
            command: command.to_owned(),
            args: value.get("args").and_then(texts).unwrap_or_default(),
        },
        (None, url) if !url.is_some_and(Value::is_string) => return Err(Unexpected),
        (_, url) => {
            let host = url.and_then(Value::as_str).and_then(host);
            Kind::Address(host.unwrap_or("\u{2026}").to_owned())
        }
    };
    Ok(Some(Entry { kind, value }))
}

/// The host of `address`, with its port: the rest, a user's name and
/// password before it among it, can hold a key. None where any of it is not
/// in a form known here: a part of a key could then be taken for the host.
/// `https://name:1234` alone cannot be told from a host and its port.
fn host(address: &str) -> Option<&str> {
    let (scheme, rest) = address.split_once("://")?;
    let (authority, after) = rest.split_at(rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len()));
    let shown = authority.rsplit('@').next()?;
    let (host, port) = match shown.strip_prefix('[') {
        Some(inner) => {
            let (host, port) = inner.split_once(']')?;
            let known = |c: char| c.is_ascii_hexdigit() || matches!(c, ':' | '.');
            (host.chars().all(known).then_some(host)?, port)
        }
        None => {
            let (host, port) = shown.split_at(shown.find(':').unwrap_or(shown.len()));
            let known = |c: char| c.is_alphanumeric() || matches!(c, '.' | '-' | '_');
            (host.chars().all(known).then_some(host)?, port)
        }
    };
    let schemed = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    let ported = port.is_empty()
        || port.strip_prefix(':').is_some_and(|port| {
            (1..=5).contains(&port.len()) && port.bytes().all(|digit| digit.is_ascii_digit())
        });
    // A password with a slash in it ends the authority before its `@`.
    (schemed && ported && !host.is_empty() && !after.contains('@')).then_some(shown)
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
    let written = match read(file) {
        Err(refused) => Err(refused),
        Ok(now) if now != before => Err(Refused::Changed),
        Ok(_) => af_files::write_whole(file, after.as_bytes()).map_err(|_| Refused::Unwritten),
    };
    match written {
        Ok(()) => Ok(copy),
        Err(refused) => Err(forgotten(copy.as_deref(), refused)),
    }
}

/// `refused`, which leaves no copy: `copy` is deleted, or told of where it
/// cannot be.
fn forgotten(copy: Option<&Path>, refused: Refused) -> Refused {
    match copy {
        Some(copy) if !deleted(copy) => Refused::Left(Box::new(refused), copy.to_owned()),
        _ => refused,
    }
}

/// Whether the file `copy` is gone.
fn deleted(copy: &Path) -> bool {
    match std::fs::remove_file(copy) {
        Ok(()) => true,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}

/// `text` in a new file beside `file`: settings can hold keys, so it is no
/// easier to read than [`made`] has it, whoever may read `file`.
fn copied(file: &Path, text: &str) -> Result<PathBuf, Refused> {
    made(file, |copy| {
        copy.write_all(text.as_bytes())?;
        copy.sync_all()
    })
}

/// The entry `old` in a new file beside `file`, as settings hold it, and
/// the user's alone to read: it can hold keys.
fn entry_kept(file: &Path, old: &Entry) -> Result<PathBuf, Refused> {
    let text = json!({ "mcpServers": { NAME: old.value } });
    made(file, |copy| {
        copy.write_all(format!("{text:#}\n").as_bytes())?;
        copy.sync_all()
    })
}

/// A new file beside `file`, never over an earlier copy nor one made at the
/// same moment, with what `fill` writes, whole or not there, or told of as a
/// part of it. The user's alone to read; on Windows the folder says who may.
fn made(
    file: &Path,
    fill: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>,
) -> Result<PathBuf, Refused> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let (copy, mut open) = copies(file)
        .filter(|copy| !copy.exists())
        .find_map(|copy| match options.open(&copy) {
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => None,
            opened => Some(opened.map(|open| (copy, open))),
        })
        .and_then(Result::ok)
        .ok_or(Refused::Unwritten)?;
    let filled = fill(&mut open);
    drop(open);
    match filled {
        Ok(()) => Ok(copy),
        Err(_) if deleted(&copy) => Err(Refused::Unwritten),
        Err(_) => Err(Refused::Part(copy)),
    }
}

/// The first name beside `file` no earlier copy has.
fn next_copy(file: &Path) -> Option<PathBuf> {
    copies(file).find(|copy| !copy.exists())
}

/// The names a copy beside `file` can have, in the order they are taken.
fn copies(file: &Path) -> impl Iterator<Item = PathBuf> {
    let name = file
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());
    let of = file.to_owned();
    name.into_iter().flat_map(move |name| {
        let of = of.clone();
        (1..1000).map(move |n| of.with_file_name(format!("{name}.before-assurance-forge-{n}")))
    })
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
