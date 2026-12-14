//! The MCP reference page, `docs/reference/mcp.md`: what af-mcp lets an
//! agent do, in one place a person can review, made from the code that
//! decides it. The tools, their descriptions and schemas, the commands
//! `propose` takes, the prompts, the resources, the codes and their
//! meanings and the server's instructions are `af_agent`'s, as af-mcp
//! serves them; what each tool needs and where it is answered is
//! `af_agent::access`, which af-api's and af-mcp's tests hold to what they
//! do. Only the opening section, what af-mcp is, is written here, from
//! `ARCHITECTURE.md` and the plans, citing their decisions.
//!
//! `cargo xtask mcp-reference` writes the page; with `--check` it writes
//! nothing and fails when the page is not the one the code makes, as CI
//! runs it. A field, a type or a command with no description in the code
//! is a gap: the page says so where it is, the task lists each and fails,
//! and a test here fails too (#592).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use af_agent::access::{Access, Grant, Mode, RETIRED, TO_THE_PAGE};
use serde_json::{Map, Value};

/// The page, from the root of the repository.
pub const OUTPUT: &str = "docs/reference/mcp.md";

/// What a field, type or command with no description in the code shows.
const NO_DESCRIPTION: &str = "*No description in the code.*";

/// The page made, and the gaps found making it: each a field, a type or a
/// command the code does not describe.
pub struct Page {
    pub text: String,
    pub gaps: Vec<String>,
}

/// The page, as the code describes af-mcp now.
pub fn render() -> Page {
    let mut page = Writer::default();
    let schemas = Schemas::read();
    page.line(HEADER);
    page.line(INTRO);
    summary(&mut page);
    tools(&mut page, &schemas);
    commands(&mut page, &schemas);
    prompts_and_resources(&mut page);
    codes(&mut page);
    instructions(&mut page);
    let mut text = page.text.trim_end().to_owned();
    text.push('\n');
    Page {
        text,
        gaps: page.gaps,
    }
}

const HEADER: &str = "# What af-mcp lets an agent do

**Authority: reference.** Made from the code by `cargo xtask mcp-reference`
(`crates/xtask/src/mcp_reference.rs`); CI fails when this page is not what
the code makes, so edit the code, not the page. The tools, their schemas,
the commands, the prompts, the resources, the codes and the instructions
are `af_agent`'s (`crates/af-agent`), as af-mcp serves them to an agent.
What each tool needs and where it is answered is `af_agent::access`, which
tests in af-api and af-mcp hold to what those crates do. Only the first
section is written by hand, from [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and [the plan for review and agents](../roadmap/review-and-agents.md), and
cites the decisions it rests on.
";

const INTRO: &str = "## 1. What af-mcp is

af-mcp is a stdio MCP server that the user's own MCP client (Claude Code,
Claude Desktop, VS Code or another) launches. It reaches a model only
through that client: Assurance Forge calls no AI provider and holds no
API key (RA1, RA8). It speaks MCP revision 2026-07-28 and answers
2025-11-25 clients, through `rmcp`, with no sampling, no roots and no
logging capability (MF2). An answer about a case names it and carries an
opaque `state`: who answered, which opening of the case, its revision
(MF13). af-mcp finds where it is at each call (DL3), in one of three
modes:

- **On a file.** The user names the folders af-mcp may read in the
  client's setup: `af-mcp --allow <folder>`, once or more. A path is opened
  only when, resolved, it is inside one of them (MF3). `cases` lists the
  SACM files there and `open_case` opens one, read-only, with the review
  report beside it if there is one (MF4). Findings and marks go into
  af-mcp's own review of the case (MF7), and `save_review` writes that
  review as a report beside the case; `save` is `save_review` here (SG8).
  The case file is never written.
  Nothing is asked of the user in this mode: the folders given are what
  af-mcp may read (MF3). `propose` and `review_request` are refused here
  (AF-MCP-008, AF-MCP-017). While that review holds findings or marks not
  saved, af-mcp stays on the file even when an application is found, its
  answers saying one waits, until `save_review` (DL3, WL7).
- **Over the desktop link.** While the desktop application runs with
  **View ▸ Agents (MCP)** on (off until the user turns it on, DL5), it
  writes an instance record readable by the user alone, and af-mcp
  connects to it over a named pipe or Unix socket for the current user
  only, with a 256-bit token (DL1, DL2, DL13). The application answers on
  the case it has open: it decides which case that is, so `cases` and
  `open_case` are refused (AF-MCP-013, DL11). `save` writes what the user
  accepted, the case to its file and the review to its report, as File ▸
  Save does with no dialog, once the user allows it; `save_review` is its
  review alone (SG6 to SG8). With several applications running with the
  setting on, af-mcp chooses none (AF-MCP-007, DL4).
- **Over the web link.** Assurance Forge in a browser shows a pairing code
  under **View ▸ Agents (MCP)**; the user gives it to the agent, which
  calls `pair` (WL5). Only then does af-mcp listen, on 127.0.0.1 alone,
  port 47613 unless `--web-port` names another (WL4); the page dials it
  over a WebSocket, only while Agents (MCP) is on there (WL2). af-mcp
  refuses an `Origin`, `Host` or path not allowed (WL3), proves the code
  without sending it and lets in one page at a time (WL5, WL6). A page
  paired is answered before a desktop application and before af-mcp's own
  file (WL7). The application's side is the same code as the desktop's
  (WL1), so the same tools are refused and the same grants asked, but for
  `save` and `save_review`: the browser cannot save for an agent, and
  refuses them with AF-MCP-035 before asking anything; the agent asks the
  user to save (question 4 of the agent save plan); and for `cited_file`,
  refused with AF-MCP-037, as the browser cannot reach the user's files
  (#1025).

**What the user grants, and when.** Over either link, the application
asks its user the first time a client needs it (DL6, DL7, DL14):

- **Reading** the case open, per client and per case: **For this session** (this af-mcp
  session), **While this case is open** (every session of the client) or
  **Not now**. Every tool that reads the case needs it; `status`,
  `guidelines`, `outcome`, the resources and the prompts do not (DL6,
  MF11, MF14). Until the user answers, the call is refused with AF-MCP-004
  and the question's id, which `outcome` follows.
- **Filing** findings, marks, citations and proposals in the review, per
  client: **For this session**, **Always for this client** (kept per user) or **Not
  now**; refused with AF-MCP-009 until answered (DL7). A `propose` with
  `preview` files nothing and needs reading only.
- **Saving** the case and its review (`save`, and `save_review` over the
  link), per client and per case, asked apart from reading and filing at
  the first save: **For this session**, **While this case is open** or
  **Not now**, never kept past the case; refused with AF-MCP-032 until
  answered (SG7). In the desktop only.
- **Reading cited files** (`cited_file`): the files the case's Solutions
  and Contexts cite, per client and per case, asked apart at the first
  read: **For this session**, **While this case is open** or **Not now**,
  never kept past the case; refused with AF-MCP-036 until answered, and
  **Not now** with AF-MCP-045, which stops no review (#1025). af-mcp
  reads the file itself, only inside its allowed folders, links followed.
  In the desktop only; on a file the allowed folders are the consent, as
  for `save_review`.
- **The pattern library**: shown to a client only when the user ticks
  **Include my pattern library** in the question to read, for as long as
  that reading lasts, and stopped apart from it (TP15, #900).

**Not now** refuses (AF-MCP-005; AF-MCP-045 for the cited files) until
the case is opened again; a new case takes every grant for the case away,
but **Always** for filing stays (DL6, DL7). A grant is to the name the client gives itself in MCP's
`clientInfo`, which nothing proves (DL7, DL19).

**Nothing changes the case without the user's accept.** A finding, a mark
or a citation is a change to the review, not to the case, stamped with the
client that filed it (MF8, DL8). `propose` files a group of the editor's
commands as a proposal, which the user accepts or rejects in the
application; with `preview` it only says what the group would change
(DL9, RA5). An agent builds a case as many such proposals (AU1), may build
one on another not yet accepted (AU4), says why it proposes it (AU8), and
learns what the user decided with `review_changes` (AU7). On a file there
are no proposals (AF-MCP-008), and af-mcp never writes the case file.

**What else holds.** Every tool's arguments are a closed schema: an
argument unknown, of the wrong type or missing is refused, never ignored
(AF-MCP-011, MF9), as is a limit over its cap (MF6). Text read from a case
comes back only in the fields of an answer, never in a tool's
description, a prompt or the instructions, and the instructions tell the
agent it is data (MF10, RA15). af-mcp logs to stderr a line of JSON for
each call, with its UTC time, the client, the tool, the code and the time
taken, never a case's text, a token or a pairing code (MF12). Every code it
sends carries its
meaning in English (MF15).
";

/// The page as it is written, and the gaps met.
#[derive(Default)]
struct Writer {
    text: String,
    gaps: Vec<String>,
}

impl Writer {
    fn line(&mut self, line: &str) {
        self.text.push_str(line);
        self.text.push('\n');
    }

    /// A description from the code, or the gap, recorded as `what`.
    fn described(&mut self, description: Option<&str>, what: String) -> String {
        match description.map(clean).filter(|said| !said.is_empty()) {
            Some(said) => said,
            None => {
                self.gaps.push(what);
                NO_DESCRIPTION.to_owned()
            }
        }
    }
}

/// The tools' schemas, as af-mcp lists them, with the definitions they
/// share: those the commands of `propose` use apart.
struct Schemas {
    inputs: BTreeMap<&'static str, Value>,
    outputs: BTreeMap<&'static str, Value>,
    /// Each definition by name, of every tool.
    definitions: BTreeMap<String, Value>,
    /// Those `propose`'s commands reach and no answer does.
    of_commands: BTreeSet<String>,
}

impl Schemas {
    fn read() -> Self {
        let mut inputs = BTreeMap::new();
        let mut outputs = BTreeMap::new();
        let mut definitions = BTreeMap::new();
        for tool in af_agent::TOOLS {
            for (schema, into) in [
                ((tool.input)().to_value(), &mut inputs),
                ((tool.output)().to_value(), &mut outputs),
            ] {
                if let Some(Value::Object(found)) = schema.get("$defs") {
                    for (name, definition) in found {
                        let earlier = definitions.insert(name.clone(), definition.clone());
                        assert!(
                            earlier.is_none_or(|earlier| earlier == *definition),
                            "two definitions named {name}"
                        );
                    }
                }
                into.insert(tool.name, schema);
            }
        }
        let mut of_answers = BTreeSet::new();
        for schema in inputs.values().chain(outputs.values()) {
            let mut skipping = schema.clone();
            if let Some(object) = skipping.as_object_mut() {
                object.remove("$defs");
                if let Some(Value::Object(properties)) = object.get_mut("properties") {
                    properties.remove("commands");
                }
            }
            reach(&skipping, &definitions, &mut of_answers);
        }
        let mut of_commands = BTreeSet::new();
        if let Some(command) = definitions.get("ProposedCommand") {
            reach(command, &definitions, &mut of_commands);
        }
        of_commands.retain(|name| !of_answers.contains(name) && name != "ProposedCommand");
        Self {
            inputs,
            outputs,
            definitions,
            of_commands,
        }
    }
}

/// Every definition `schema` names, and those they name, into `found`.
fn reach(schema: &Value, definitions: &BTreeMap<String, Value>, found: &mut BTreeSet<String>) {
    match schema {
        Value::Object(object) => {
            if let Some(name) = object
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(ref_name)
            {
                if found.insert(name.to_owned())
                    && let Some(definition) = definitions.get(name)
                {
                    reach(definition, definitions, found);
                }
            }
            object
                .values()
                .for_each(|value| reach(value, definitions, found));
        }
        Value::Array(values) => values
            .iter()
            .for_each(|value| reach(value, definitions, found)),
        _ => {}
    }
}

fn ref_name(reference: &str) -> Option<&str> {
    reference.strip_prefix("#/$defs/")
}

/// A doc comment as one paragraph: its lines joined, and rustdoc's links
/// to items written as the items' names.
fn clean(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.replace("[`", "`").replace("`]", "`")
}

/// Text the code gives as it is, for Markdown to show as it is.
fn verbatim(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(
            character,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|' | '#'
        ) {
            shown.push('\\');
        }
        shown.push(character);
    }
    shown
}

/// A cell of a table: the code's Markdown, with its pipes escaped.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

/// The anchor of a definition's heading, as MkDocs and GitHub make it:
/// a command's, the heading of the commands.
fn anchor(name: &str) -> String {
    if name == "ProposedCommand" {
        return COMMANDS_ANCHOR.to_owned();
    }
    format!("{}-type", name.to_lowercase())
}

/// The heading of the commands, and its anchor.
const COMMANDS_HEADING: &str = "## 4. The commands `propose` takes";
const COMMANDS_ANCHOR: &str = "4-the-commands-propose-takes";

fn grant_word(access: &Access) -> &'static str {
    match access.grant {
        Grant::None => "none",
        Grant::Read => "read",
        Grant::File => "read, then file",
        Grant::FileUnlessPreview => "read, then file (read for a preview)",
        Grant::Save => "read, then save",
        Grant::CitedFiles => "read, then read cited files",
    }
}

fn mode_word(mode: Mode) -> String {
    match mode {
        Mode::Answered => "yes".to_owned(),
        Mode::Refused(code) => format!("no, {code}"),
    }
}

fn access_of(name: &str) -> &'static Access {
    af_agent::access::access(name).unwrap_or_else(|| panic!("{name}: not in af_agent::access"))
}

/// The web link's column: the desktop link's, `link`, but for the tools
/// under save's grant, which the browser refuses (AF-MCP-035, question 4
/// of the agent save plan), and `cited_file`, which it refuses as it
/// cannot reach the user's files (AF-MCP-037, #1025).
fn web_word(access: &Access, link: &str) -> String {
    match access.grant {
        Grant::Save => format!("no, {}", af_agent::codes::BROWSER_CANNOT_SAVE),
        Grant::CitedFiles => format!("no, {}", af_agent::codes::BROWSER_CANNOT_READ_FILES),
        _ => link.to_owned(),
    }
}

fn summary(page: &mut Writer) {
    page.line("## 2. The tools at a glance\n");
    page.line(&format!(
        "af-mcp offers {} tools, in this order. *Reads only* is the MCP annotation \
each tool carries (`readOnlyHint`). *Grant* is what the user must allow in the \
application before the tool is answered over a link (DL6, DL7); on a file \
nothing is asked (MF3). The three mode columns say whether the tool is \
answered there, or the code it is refused with.\n",
        af_agent::TOOLS.len()
    ));
    page.line("| Tool | Reads only | Grant over a link | On a file | Desktop link | Web link |");
    page.line("|---|---|---|---|---|---|");
    for tool in af_agent::TOOLS {
        let access = access_of(tool.name);
        let link = if access.own {
            "yes, af-mcp's own".to_owned()
        } else {
            mode_word(access.link)
        };
        let web = web_word(access, &link);
        let library = if access.library {
            "; library apart"
        } else {
            ""
        };
        page.line(&format!(
            "| [`{name}`](#{name}) | {reads} | {grant}{library} | {file} | {link} | {web} |",
            name = tool.name,
            reads = if tool.read_only { "yes" } else { "no" },
            grant = grant_word(access),
            file = mode_word(access.file),
        ));
    }
    page.line("");
    page.line(
        "Notes on the table:

- The three columns are read from `af_agent::access`: `file` gives the first,
  and `link` the two others. The desktop link and the web link are one field
  because both are answered by the same code, `af_api::agents::AgentSide`
  (WL1), and af-mcp refuses the same tools before sending a call over either
  (`Server::over_link` and `Server::over_web` in `crates/af-mcp/src/lib.rs`).
  The differences are saving and cited files: the browser cannot save for
  an agent, so `AgentSide` refuses the tools under save's grant there with
  AF-MCP-035 before asking anything (question 4 of the agent save plan);
  nor can it reach the user's files, so it refuses `cited_file` with
  AF-MCP-037 before asking anything (#1025).
  af-api's `tests/access.rs` holds the link column and the grants to what
  `AgentSide` does, and its `tests/agent_save.rs` the browser's refusal;
  af-mcp's `tests/access.rs` holds the file column.
- *Library apart*: the user's pattern library is read only when the user
  also shared it (TP15, #900); a key of it is refused with AF-MCP-026 until
  then, and `patterns` lists none.
- *af-mcp's own*: `pair` is answered by af-mcp itself, in every mode, and
  never sent over a link. So is `pattern` with `path`: af-mcp reads a pattern
  file from an allowed folder itself, with no grant and no case open (MF3),
  as `Server::answer` in `crates/af-mcp/src/lib.rs` does. With no case open,
  af-mcp answers `patterns` with the pattern files of its folders alone.
- A tool answered on a file and needing a case open is refused with
  AF-MCP-001 until `open_case` opens one; over a link, until the user opens
  one in the application.
",
    );
}

fn tools(page: &mut Writer, schemas: &Schemas) {
    page.line("## 3. The tools\n");
    page.line(
        "Each tool as an agent is given it: its description, word for word, its \
arguments and its answer, from the JSON schemas af-mcp lists (made by `schemars` \
from the Rust types in `crates/af-agent/src/lib.rs`, with integer formats left \
out, DL20). *Refused with* lists the codes af-mcp and the application's side \
refuse the tool with; a refusal of the core, such as a node that is not there or \
a command the editor refuses, is passed on with the core's own code (MF9), and \
[section 6](#6-every-code-an-agent-can-meet) lists every code an agent can meet. \
Every refusal comes with its code's meaning (MF15). The codes a tool meets for \
its grant, the case it needs and its mode are held to the code by tests; those \
particular to a tool are recorded in `af_agent::access` from reading the code, \
and no test makes each of them happen.\n",
    );
    for tool in af_agent::TOOLS {
        let access = access_of(tool.name);
        page.line(&format!("### `{}`\n", tool.name));
        let link = if access.own {
            "answered by af-mcp itself in every mode".to_owned()
        } else {
            let link = mode_word(access.link);
            let web = web_word(access, &link);
            if web == link {
                format!("on a file: {}; over a link: {link}", mode_word(access.file))
            } else {
                format!(
                    "on a file: {}; over the desktop link: {link}; over the web link: {web}",
                    mode_word(access.file)
                )
            }
        };
        page.line(&format!(
            "{}. Grant over a link: {}{}. Case needed: {}. Modes: {link}.\n",
            if tool.read_only {
                "Reads only"
            } else {
                "Changes something"
            },
            grant_word(access),
            if access.library {
                ", the pattern library apart"
            } else {
                ""
            },
            if access.case { "yes" } else { "no" },
        ));
        if let Some(form) = access.own_form {
            let codes: Vec<&str> = std::iter::once(af_agent::codes::ARGUMENT)
                .chain(form.refusals.iter().copied())
                .collect();
            page.line(&format!(
                "With `{}`, af-mcp answers it itself, in every mode, with no grant and \
no case open (MF3), and refuses it only with {}. The grant and the case above, \
and the codes below other than these, are those of its other forms.\n",
                form.argument,
                codes.join(", ")
            ));
        }
        page.line(&format!("> {}\n", verbatim(tool.description)));
        let input = &schemas.inputs[tool.name];
        page.line("**Arguments**\n");
        fields(
            page,
            input,
            &format!("`{}` argument", tool.name),
            &[],
            Side::Given,
        );
        let output = &schemas.outputs[tool.name];
        page.line("**Answer**\n");
        if let Some(description) = output.get("description").and_then(Value::as_str) {
            page.line(&format!("{}\n", clean(description)));
        }
        fields(
            page,
            output,
            &format!("`{}` answer field", tool.name),
            &[],
            Side::Answered,
        );
        page.line("**Refused with**\n");
        for code in access.refusals() {
            let meaning = af_agent::meaning(code).unwrap_or_default();
            page.line(&format!("- {code}: {}", verbatim(meaning)));
        }
        page.line("");
    }
    page.line("### Types the answers use\n");
    page.line("Each type an answer or an argument above names, by the Rust type's name.\n");
    for (name, definition) in &schemas.definitions {
        if schemas.of_commands.contains(name) || name == "ProposedCommand" {
            continue;
        }
        definition_section(page, name, definition, Side::Answered);
    }
}

/// A definition's heading, description and fields or values.
fn definition_section(page: &mut Writer, name: &str, definition: &Value, side: Side) {
    page.line(&format!("#### `{name}` (type)\n"));
    let description = definition.get("description").and_then(Value::as_str);
    let said = page.described(description, format!("type `{name}`"));
    page.line(&format!("{said}\n"));
    if definition.get("properties").is_some() {
        fields(page, definition, &format!("`{name}` field"), &[], side);
    } else if let Some(values) = values(definition) {
        for (value, description) in values {
            match description {
                Some(description) => {
                    page.line(&format!("- `{value}`: {}", clean(&description)));
                }
                None => page.line(&format!("- `{value}`")),
            }
        }
        page.line("");
    } else if let Some(Value::Array(variants)) = definition.get("oneOf") {
        page.line("One of:\n");
        for variant in variants {
            if let Some(description) = variant.get("description").and_then(Value::as_str) {
                page.line(&format!("- {}\n", clean(description)));
            } else {
                page.line("- A form with these fields:\n");
            }
            // The definition's description names fields of each form too.
            let mut form = variant.clone();
            if let (Some(above), Some(object)) = (description, form.as_object_mut()) {
                let own = object
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                object.insert(
                    "description".to_owned(),
                    Value::from(format!("{above} {own}")),
                );
            }
            let mut inner = Writer::default();
            fields(&mut inner, &form, &format!("`{name}` field"), &[], side);
            for line in inner.text.lines() {
                if line.is_empty() {
                    page.line("");
                } else {
                    page.line(&format!("    {line}"));
                }
            }
            page.gaps.extend(inner.gaps);
        }
    }
}

/// The values of an enumeration, each with its description: `None` for a
/// definition that is not one.
fn values(definition: &Value) -> Option<Vec<(String, Option<String>)>> {
    let word = |value: &Value| value.as_str().map(str::to_owned);
    if let Some(Value::Array(listed)) = definition.get("enum") {
        return Some(listed.iter().filter_map(word).map(|v| (v, None)).collect());
    }
    let Some(Value::Array(variants)) = definition.get("oneOf") else {
        return None;
    };
    let mut found = Vec::new();
    for variant in variants {
        if let Some(value) = variant.get("const").and_then(word) {
            let description = variant
                .get("description")
                .and_then(Value::as_str)
                .map(str::to_owned);
            found.push((value, description));
        } else if let Some(Value::Array(listed)) = variant.get("enum") {
            found.extend(listed.iter().filter_map(word).map(|v| (v, None)));
        } else {
            return None;
        }
    }
    Some(found)
}

/// Whether fields are given to a tool, given in a command of `propose`, or
/// given by a tool.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Given,
    Command,
    Answered,
}

/// An object's fields, one item each: name, type, whether required (or,
/// in an answer, always there), its limits and description. `skip` names
/// fields said elsewhere. In a command, whose description is written of
/// its fields, a field with no description of its own and of no type the
/// page describes that the command's description names, in backticks, is
/// said to be named there, and is not a gap; anywhere else it is a gap.
fn fields(page: &mut Writer, object: &Value, what: &str, skip: &[&str], side: Side) {
    let empty = Map::new();
    let properties = object
        .get("properties")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let required: BTreeSet<&str> = object
        .get("required")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let shown: Vec<(&String, &Value)> = properties
        .iter()
        .filter(|(name, _)| !skip.contains(&name.as_str()))
        .collect();
    if shown.is_empty() {
        page.line("None.\n");
        return;
    }
    for (name, schema) in shown {
        let (kind, nullable) = type_of(schema);
        let mut said = vec![kind];
        let listed = required.contains(name.as_str());
        said.push(
            match (side, listed, nullable) {
                (Side::Given | Side::Command, true, false) => "required",
                (Side::Given | Side::Command, true, true) => "required, may be null",
                (Side::Given | Side::Command, false, _) => "optional",
                (Side::Answered, true, false) => "always",
                (Side::Answered, true, true) => "always, may be null",
                (Side::Answered, false, _) => "may be absent",
            }
            .to_owned(),
        );
        said.extend(limits(schema));
        let description = schema.get("description").and_then(Value::as_str);
        let named_above = side == Side::Command
            && object
                .get("description")
                .and_then(Value::as_str)
                .is_some_and(|above| above.contains(&format!("`{name}`")));
        // A field whose type is one value (a form's tag) or a type the page
        // describes is said by its type.
        let text =
            if description.is_none() && (schema.get("const").is_some() || described_type(schema)) {
                String::new()
            } else if description.is_none() && named_above {
                ": named in the description above.".to_owned()
            } else {
                format!(
                    ": {}",
                    page.described(description, format!("{what} `{name}`"))
                )
            };
        page.line(&format!("- `{name}` ({}){text}", said.join(", ")));
    }
    page.line("");
}

/// Whether a field with no description of its own names a type that the
/// page describes: an object, or a list of them.
fn described_type(schema: &Value) -> bool {
    let mut names = BTreeSet::new();
    reach(schema, &BTreeMap::new(), &mut names);
    !names.is_empty()
}

/// A schema's type in words, and whether it may be null.
fn type_of(schema: &Value) -> (String, bool) {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let name = ref_name(reference).unwrap_or(reference);
        return (format!("[`{name}`](#{})", anchor(name)), false);
    }
    if let Some(Value::Array(options)) = schema.get("anyOf") {
        let nullable = options
            .iter()
            .any(|option| option.get("type") == Some(&Value::from("null")));
        let kinds: Vec<String> = options
            .iter()
            .filter(|option| option.get("type") != Some(&Value::from("null")))
            .map(|option| type_of(option).0)
            .collect();
        return (kinds.join(" or "), nullable);
    }
    if let Some(value) = schema.get("const") {
        return (format!("`{value}`"), false);
    }
    if let Some(Value::Array(listed)) = schema.get("enum") {
        let words: Vec<String> = listed.iter().map(|value| format!("`{value}`")).collect();
        return (format!("one of {}", words.join(", ")), false);
    }
    let (kinds, nullable): (Vec<&str>, bool) = match schema.get("type") {
        Some(Value::String(kind)) => (vec![kind.as_str()], false),
        Some(Value::Array(kinds)) => {
            let kinds: Vec<&str> = kinds.iter().filter_map(Value::as_str).collect();
            let nullable = kinds.contains(&"null");
            (
                kinds.into_iter().filter(|kind| *kind != "null").collect(),
                nullable,
            )
        }
        _ => (Vec::new(), false),
    };
    let words: Vec<String> = kinds
        .iter()
        .map(|kind| match *kind {
            "array" => match (schema.get("prefixItems"), schema.get("items")) {
                (Some(Value::Array(items)), _) => {
                    let each: Vec<String> = items.iter().map(|item| type_of(item).0).collect();
                    format!("array of exactly [{}]", each.join(", "))
                }
                (_, Some(items)) => format!("array of {}", type_of(items).0),
                _ => "array".to_owned(),
            },
            "integer" if schema.get("minimum") == Some(&Value::from(0)) => {
                "integer, not negative".to_owned()
            }
            other => other.to_owned(),
        })
        .collect();
    if words.is_empty() {
        return ("any JSON value".to_owned(), nullable);
    }
    (words.join(" or "), nullable)
}

/// The limits a schema sets, in words, but for a count's minimum of 0,
/// which its type says.
fn limits(schema: &Value) -> Vec<String> {
    let mut said = Vec::new();
    for (key, word) in [
        ("minimum", "at least"),
        ("maximum", "at most"),
        ("minItems", "at least this many items:"),
        ("maxItems", "at most this many items:"),
        ("default", "default"),
    ] {
        if let Some(value) = schema.get(key) {
            if key == "minimum" && value == &Value::from(0) {
                continue;
            }
            said.push(format!("{word} {value}"));
        }
    }
    said
}

fn commands(page: &mut Writer, schemas: &Schemas) {
    let Some(command) = schemas.definitions.get("ProposedCommand") else {
        panic!("propose takes no commands");
    };
    let Some(Value::Array(variants)) = command.get("oneOf") else {
        panic!("ProposedCommand is not one of the commands");
    };
    page.line(&format!("{COMMANDS_HEADING}\n"));
    let created = variants
        .first()
        .and_then(|variant| variant.pointer("/properties/created/description"))
        .and_then(Value::as_str)
        .map(clean)
        .unwrap_or_default();
    let described = page.described(
        command.get("description").and_then(Value::as_str),
        "type `ProposedCommand`".to_owned(),
    );
    page.line(&format!(
        "`propose` takes {} commands: the editor's own (`af_session::Command`), \
described from their Rust types (DL9), less Undo, Redo, Restore and Accept, which a \
proposal does not hold (PP1). Each is an object with `command`, its name, and \
exactly the fields listed; a field may be null only where it says so. {described}\n",
        variants.len(),
    ));
    page.line(&format!(
        "Every command also takes `created` (array of string, optional): {created}\n"
    ));
    for variant in variants {
        let Some(name) = variant
            .pointer("/properties/command/const")
            .and_then(Value::as_str)
        else {
            panic!("a command with no name");
        };
        page.line(&format!("### `{name}`\n"));
        let said = page.described(
            variant.get("description").and_then(Value::as_str),
            format!("command `{name}`"),
        );
        page.line(&format!("{said}\n"));
        fields(
            page,
            variant,
            &format!("`{name}` field"),
            &["command", "created"],
            Side::Command,
        );
    }
    page.line("### Types the commands use\n");
    for name in &schemas.of_commands {
        if let Some(definition) = schemas.definitions.get(name) {
            definition_section(page, name, definition, Side::Command);
        }
    }
}

fn prompts_and_resources(page: &mut Writer) {
    page.line("## 5. Prompts and resources\n");
    page.line(
        "The prompts give SCCG's review method, the challenge round's method and \
GSN's method for building an argument, and name the tools to use; the \
resources serve the Safety Case Core Guidelines catalogue built in. Neither holds \
anything of a case, and both are readable before anything is open or granted \
(MF11, RA14).\n",
    );
    page.line("### Prompts\n");
    for prompt in af_agent::PROMPTS {
        page.line(&format!("#### `{}` (prompt)\n", prompt.name));
        page.line(&format!("{}\n", verbatim(prompt.description)));
        if prompt.arguments.is_empty() {
            page.line("Arguments: none.\n");
        } else {
            page.line("Arguments, each required:\n");
            for (name, description) in prompt.arguments {
                page.line(&format!("- `{name}`: {}", verbatim(description)));
            }
            page.line("");
        }
        page.line("Its text, each `{argument}` replaced by the one given:\n");
        page.line(&format!("> {}\n", verbatim(prompt.text)));
        if !prompt.guidance.is_empty() {
            page.line("Then, after a blank line, its part of the writing guidance:\n");
            page.line(&format!("> {}\n", verbatim(prompt.guidance)));
        }
    }
    page.line("### Resources\n");
    page.line("| URI | What it is |");
    page.line("|---|---|");
    for (uri, description) in af_agent::RESOURCES {
        page.line(&format!("| `{uri}` | {} |", cell(description)));
    }
    page.line("");
    page.line("Resource templates, read by id:\n");
    page.line("| URI template | What it is |");
    page.line("|---|---|");
    for (uri, description) in af_agent::RESOURCE_TEMPLATES {
        page.line(&format!("| `{uri}` | {} |", cell(description)));
    }
    page.line("");
}

fn codes(page: &mut Writer) {
    let meanings = af_agent::meanings::MEANINGS;
    page.line("## 6. Every code an agent can meet\n");
    page.line(&format!(
        "The {} codes of `af_agent::meanings`, each with the meaning af-mcp sends beside \
it (MF15): af-mcp's own, the review's, the problems' and the editor's that `propose` \
can meet, by family. The core sends codes only; af-mcp adds the meaning, and a \
libSACM problem's meaning goes on with its template's words. {} are said between \
af-mcp and the web page as it connects, and refuse no tool (WL5, WL6). {} {} no \
longer sent, kept with {} meaning for an answer of an earlier build.\n",
        meanings.len(),
        TO_THE_PAGE.join(", "),
        RETIRED.join(", "),
        if RETIRED.len() == 1 { "is" } else { "are" },
        if RETIRED.len() == 1 { "its" } else { "their" },
    ));
    let mut families: Vec<(String, Vec<(&str, &str)>)> = Vec::new();
    for (code, meaning) in meanings {
        // A code is its family and a number; the rest are the ids of SCCG's
        // pre-checks (PK4), which a packet's results carry.
        let family = match code.rsplit_once('-') {
            Some((family, number)) if number.chars().all(|c| c.is_ascii_digit()) => family,
            _ => "SCCG pre-checks",
        };
        match families.iter_mut().find(|(known, _)| known == family) {
            Some((_, codes)) => codes.push((code, meaning)),
            None => families.push((family.to_owned(), vec![(code, meaning)])),
        }
    }
    for (family, codes) in families {
        page.line(&format!("### {family} ({})\n", codes.len()));
        page.line("| Code | Meaning |");
        page.line("|---|---|");
        for (code, meaning) in codes {
            page.line(&format!("| {code} | {} |", verbatim(meaning)));
        }
        page.line("");
    }
}

fn instructions(page: &mut Writer) {
    page.line("## 7. The server's instructions\n");
    page.line(
        "What af-mcp gives the client as the server's instructions when it connects \
(MF2, MF10), word for word:\n",
    );
    page.line(&format!("> {}", verbatim(af_agent::INSTRUCTIONS)));
}

/// The gaps, one line each, for the task to print.
pub fn gap_lines(gaps: &[String]) -> String {
    let mut said = String::new();
    for gap in gaps {
        let _ = writeln!(said, "no description: {gap}");
    }
    said
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{gap_lines, render};

    /// Each tool, argument, command field and answer field an agent sees
    /// says what it means (#592): a new one with no description in the
    /// code fails here, as `cargo xtask mcp-reference` does.
    #[test]
    fn the_code_describes_everything_an_agent_sees() {
        let gaps = render().gaps;
        assert!(
            gaps.is_empty(),
            "{} gap(s) in the code's descriptions:\n{}",
            gaps.len(),
            gap_lines(&gaps)
        );
    }

    /// A heading's anchor as MkDocs (Python-Markdown's `toc`) makes it, and
    /// GitHub too for these: the text without its marks, lower case, each
    /// run of spaces and hyphens one hyphen.
    fn slug(heading: &str) -> String {
        let kept: String = heading
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-' || c.is_whitespace())
            .collect::<String>()
            .trim()
            .to_lowercase();
        kept.split(|c: char| c.is_whitespace() || c == '-')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    }

    #[test]
    fn every_link_within_the_page_names_one_of_its_headings() {
        let page = render().text;
        let mut anchors = BTreeSet::new();
        for line in page.lines() {
            if let Some(heading) = line.strip_prefix('#') {
                let text = heading.trim_start_matches('#').trim();
                assert!(
                    anchors.insert(slug(text)),
                    "two headings make {}",
                    slug(text)
                );
            }
        }
        for (at, _) in page.match_indices("](#") {
            let rest = &page[at + 3..];
            let anchor = &rest[..rest.find(')').unwrap_or(rest.len())];
            assert!(anchors.contains(anchor), "no heading makes #{anchor}");
        }
    }

    #[test]
    fn the_page_holds_every_tool_command_prompt_and_code() {
        let page = render().text;
        for tool in af_agent::TOOLS {
            assert!(
                page.contains(&format!("\n### `{}`\n", tool.name)),
                "{}",
                tool.name
            );
        }
        for prompt in af_agent::PROMPTS {
            assert!(page.contains(&format!("\n#### `{}` (prompt)\n", prompt.name)));
        }
        for (code, _) in af_agent::meanings::MEANINGS {
            assert!(page.contains(&format!("\n| {code} |")), "{code}");
        }
        let command = (af_agent::tool("propose").map(|tool| (tool.input)()))
            .map(|schema| schema.to_value())
            .unwrap_or_default();
        let variants = command
            .pointer("/$defs/ProposedCommand/oneOf")
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default();
        assert!(variants.len() > 40, "{}", variants.len());
        for variant in variants {
            let name = variant
                .pointer("/properties/command/const")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            assert!(page.contains(&format!("\n### `{name}`\n")), "{name}");
        }
    }
}
