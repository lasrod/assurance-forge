//! af-mcp: the MCP server the user's own agent launches (milestone 5, step
//! 1; "Agents over MCP on a file" in `ARCHITECTURE.md`, MF1 to MF16).
//!
//! [`Server`] is what af-mcp does, with no protocol: the folders it was
//! allowed (MF3), the case open on a file and the report beside it (MF4,
//! MF7), and every other tool handed to the core (`Core::answer`). [`Mcp`]
//! speaks MCP over stdio through `rmcp` and hands each call to it.
//!
//! The web page's link is [`web`] (step 3): af-mcp listens for the page
//! once its agent has paired them.
//!
//! The case file is never written. The report is written only beside the
//! case, in an allowed folder, whole, and never over a report that changed
//! since it was read.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use af_agent::{Call, Cases, Of, Opened, Refusal, Request, Saved, Status, codes};
use af_api::contract::{self as contract, LinkedState, OpenResult, ReviewOpened, ReviewWrite};
use af_api::{AgentContext, Core};
use af_files::paths;
use af_layout::Style;
use rmcp::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, CustomRequest,
    CustomResult, ErrorCode, GetPromptRequestParams, GetPromptResponse, GetPromptResult,
    Implementation, ListPromptsResult, ListResourceTemplatesResult, ListResourcesResult,
    ListToolsResult, PaginatedRequestParams, Prompt, PromptArgument, PromptMessage,
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, RequestId, Resource,
    ResourceContents, ResourceTemplate, Role, ServerCapabilities, ServerConfig, Tool,
    ToolAnnotations,
};
use rmcp::service::{MaybeSendFuture, RequestContext, RoleServer};
use serde_json::Value;

mod cited;
pub mod log;
mod output;
pub mod run;
pub mod web;

/// AF-SAVE-005: the system refused to write the file (the desktop's code
/// for the same).
const NOT_WRITABLE: &str = "AF-SAVE-005";

/// The English pattern of a libSACM template, such as
/// `SACM-MULT-001/too-many`, from the catalogue libSACM publishes.
pub fn sacm_template(id: &str) -> Option<&'static str> {
    static TEMPLATES: std::sync::OnceLock<BTreeMap<String, String>> = std::sync::OnceLock::new();
    TEMPLATES
        .get_or_init(|| {
            let catalog: Value =
                serde_json::from_str(sacm::diagnostic::CATALOG_JSON).unwrap_or(Value::Null);
            catalog["templates"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|template| {
                    Some((
                        template["id"].as_str()?.to_owned(),
                        template["english"].as_str()?.to_owned(),
                    ))
                })
                .collect()
        })
        .get(id)
        .map(String::as_str)
}

/// How deep `cases` looks into an allowed folder (MF4).
const CASES_DEPTH: usize = 4;
/// At most this many case files are listed.
const CASES_MAX: usize = 500;

/// The largest file read as a pattern (TP15; T8): a pattern is a small
/// argument; a case file larger than this is not read to find out.
const PATTERN_BYTES_MAX: u64 = 4 * 1024 * 1024;

/// libSACM's code for a file over its size limit (SD14), which af-mcp gives
/// for a case it found larger before reading it whole, as for one the core
/// refused.
const CASE_TOO_LARGE: &str = "SACM-SEC-003";

/// The case file names `cases` lists: SACM's.
const CASE_SUFFIXES: [&str; 4] = [".sacm.xmi", ".sacm.xml", ".sacm", ".xmi"];

/// What an entry of a folder is, as the folder lists it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Entry {
    File,
    Folder,
    Link,
}

/// The case open on a file, and the report beside it.
struct OnFile {
    /// Resolved: inside an allowed folder.
    path: PathBuf,
    /// Its file name: what every answer names (MF13).
    name: String,
    /// `file-{instance}-{opening}`: who answered and which opening.
    answerer: String,
    /// Where the report goes (RR7).
    report: PathBuf,
    /// What the report held when it was read or last saved; `None` when
    /// there was none. A report that holds other bytes now is not written
    /// over (AF-MCP-010).
    seen: Option<Vec<u8>>,
}

/// What af-mcp does, with no protocol: on a file, or over the link to the
/// open application (DL3).
pub struct Server {
    /// The allowed folders, resolved.
    allowed: Vec<PathBuf>,
    /// The folder of the applications' instance records; `None` for no
    /// link, on a file only.
    instances: Option<PathBuf>,
    /// This process, as `state` names it: a restart is another answerer.
    instance: String,
    openings: u32,
    core: Core,
    open: Option<OnFile>,
    /// The web page's link (step 3): it listens once paired.
    web: web::Web,
    /// The connection to the application that the call under way was given
    /// or made ([`Server::call_over`]); none between calls.
    link: Option<af_link::Link>,
    /// The connection the application's last question was asked on, kept
    /// open and called on no more ([`af_link::Stays`], #1761): this
    /// process gone, it closes, and the application withdraws the question.
    asked: Option<af_link::Link>,
    /// What paths are found on in a test; in the program, the system.
    #[cfg(test)]
    disk: &'static (dyn paths::Disk + Sync),
}

impl Server {
    /// A server allowed `folders`, which are resolved now; one that does
    /// not resolve to a folder is left out. `instance` tells this process
    /// from another (MF13).
    pub fn new(folders: &[PathBuf], instance: &str) -> Self {
        let allowed = folders
            .iter()
            .filter_map(|folder| std::fs::canonicalize(folder).ok())
            .filter(|folder| folder.is_dir())
            .collect();
        Self {
            allowed,
            instances: None,
            instance: instance.to_owned(),
            openings: 0,
            core: Core::without_fonts(Style::default(), "en"),
            open: None,
            web: web::Web::new(web::DEFAULT_PORT, &[], instance),
            link: None,
            asked: None,
            #[cfg(test)]
            disk: &paths::System,
        }
    }

    /// What paths are found on: the system's own files, in the program always.
    #[cfg(not(test))]
    fn disk(&self) -> &'static dyn paths::Disk {
        &paths::System
    }

    #[cfg(test)]
    fn disk(&self) -> &'static dyn paths::Disk {
        self.disk
    }

    /// The server listening for the web page on `port` once paired, and
    /// letting in `origins` beside the built-in ones (WL3, WL4).
    #[must_use]
    pub fn with_web(mut self, port: u16, origins: &[String]) -> Self {
        self.web = web::Web::new(port, origins, &self.instance);
        self
    }

    /// The server looking for the application in `dir`, the folder of
    /// instance records, at each call (DL3).
    #[must_use]
    pub fn with_instances(mut self, dir: Option<PathBuf>) -> Self {
        self.instances = dir;
        self
    }

    /// How many allowed folders were found.
    pub fn allowed_folders(&self) -> usize {
        self.allowed.len()
    }

    /// [`Server::call`] over `link`, the connection to the application an
    /// earlier ask of the same wait left there, which is left there again:
    /// `review_changes` asks each `POLL` as it waits, and the desktop logs
    /// every connection (SD13), so one for each ask would push the grants
    /// out of that log. With none there, or one that closed, the application
    /// is found as at any call (DL3).
    fn call_over(
        &mut self,
        link: &mut Option<af_link::Link>,
        name: &str,
        arguments: Option<&Value>,
        client: Option<&Client>,
        at: f64,
    ) -> Result<Value, Refusal> {
        self.link = link.take();
        let answer = self.call_once(name, arguments, client, at);
        *link = self.link.take();
        answer
    }

    /// Answers the tool `name` with `arguments`, for `client` at `at`
    /// (milliseconds since the epoch): the answer's JSON, or a refusal.
    ///
    /// # Errors
    ///
    /// A [`Refusal`]: a code and its arguments.
    pub fn call(
        &mut self,
        name: &str,
        arguments: Option<&Value>,
        client: Option<&Client>,
        at: f64,
    ) -> Result<Value, Refusal> {
        self.call_over(&mut None, name, arguments, client, at)
    }

    /// What [`Server::call_over`] answers, over [`Server::link`].
    fn call_once(
        &mut self,
        name: &str,
        arguments: Option<&Value>,
        client: Option<&Client>,
        at: f64,
    ) -> Result<Value, Refusal> {
        // The save state the agent was told, carried in `since` (#1057), is
        // af-mcp's: the application and the core are given the place alone.
        let placed = arguments.and_then(without_save_mark);
        let mut answer = self.answer(name, placed.as_ref().or(arguments), client, at)?;
        with_save_mark(&mut answer);
        // An agent has no interface to word a code: each is sent with what
        // it means, and a libSACM problem with its template's words (MF15).
        af_agent::explain_with(&mut answer, &|id| sacm_template(id).map(str::to_owned));
        Ok(answer)
    }

    /// Answers a call, read strictly first (MF9), by the application
    /// found at this call, or on a file (DL3). A review of a file not saved
    /// keeps af-mcp on the file, each answer saying an application waits.
    fn answer(
        &mut self,
        name: &str,
        arguments: Option<&Value>,
        client: Option<&Client>,
        at: f64,
    ) -> Result<Value, Refusal> {
        let call = af_agent::call(name, arguments)?;
        // af-mcp's own, in any mode: the web page's code (WL5).
        if let Call::Pair(asked) = &call {
            return to_value(&self.web.pair(&asked.code)?);
        }
        // The file a Solution or a Context cites (#1025): its location from
        // whoever answers for the case, the application once its user
        // allowed it; the file read here, inside the allowed folders (MF3).
        if let Call::CitedFile(asked) = &call {
            // Allowed no folder, af-mcp reads no cited file: refused before
            // the application is called, so its user is asked nothing for
            // a read that could not be made. A page paired refuses it with
            // its own code (AF-MCP-037), whatever the folders: no folder
            // added would let the browser read one.
            if self.allowed.is_empty() && !self.web.connected() {
                return Err(Refusal::new(codes::NOT_ALLOWED, vec![asked.node.clone()]));
            }
            let asked = asked.clone();
            let located = self.dispatch(name, arguments, call, client, at)?;
            let located: af_agent::CitedLocation = serde_json::from_value(located)
                .map_err(|_| Refusal::new(codes::NO_CASE, Vec::new()))?;
            return to_value(&cited::read(self.disk(), &self.allowed, located, &asked)?);
        }
        // A pattern file in an allowed folder is af-mcp's to read, in any
        // mode (MF3; TP15): the application is allowed no folder.
        if let Call::Ask(Request::Pattern(asked)) = &call
            && let Some(path) = &asked.path
        {
            if asked.copy.is_some() {
                return Err(Refusal::new(codes::ARGUMENT, vec!["copy".to_owned()]));
            }
            if asked.library.is_some() {
                return Err(Refusal::new(codes::ARGUMENT, vec!["library".to_owned()]));
            }
            return to_value(&self.pattern_file(path)?);
        }
        // The patterns used in the case and the application's library, by
        // whichever answers for it, and the pattern files of the allowed
        // folders, af-mcp's (TP15, #900). A pattern of the library is read
        // by whichever answers too: on a file, none is known.
        if matches!(call, Call::Ask(Request::Patterns)) {
            let in_case = match self.dispatch(name, arguments, call, client, at) {
                Ok(answer) => answer,
                Err(refusal) if refusal.code == codes::NO_CASE => to_value(&af_agent::Patterns {
                    of: None,
                    in_case: Vec::new(),
                    library: Vec::new(),
                    files: Vec::new(),
                    more: false,
                })?,
                Err(refusal) => return Err(refusal),
            };
            let (files, more) = self.pattern_files();
            let mut answer = in_case;
            if let Some(fields) = answer.as_object_mut() {
                fields.insert("files".to_owned(), to_value(&files)?);
                fields.insert("more".to_owned(), Value::Bool(more));
            }
            return Ok(answer);
        }
        self.dispatch(name, arguments, call, client, at)
    }

    /// Answers a call read, by the application found at this call, or on a
    /// file (DL3).
    fn dispatch(
        &mut self,
        name: &str,
        arguments: Option<&Value>,
        call: Call,
        client: Option<&Client>,
        at: f64,
    ) -> Result<Value, Refusal> {
        let holding = self.open.is_some() && self.core.history().review_modified;
        // A page paired and connected is the one the user chose: it is
        // answered before any desktop application (WL7).
        if !holding && self.web.connected() {
            return self.over_web(name, arguments, call, client, at);
        }
        let found = match self.link.take() {
            Some(link) => af_link::Found::One(link),
            None => self
                .instances
                .as_deref()
                .map_or(af_link::Found::None, af_link::find),
        };
        let applications = match &found {
            af_link::Found::None => 0,
            af_link::Found::One(_) => 1,
            af_link::Found::Several(count) => *count,
        };
        if !holding {
            match found {
                af_link::Found::One(link) => {
                    return self.over_link(link, name, arguments, call, client, at);
                }
                af_link::Found::Several(count) => {
                    return match call {
                        Call::Status => to_value(&self.status(count)),
                        _ => Err(Refusal::new(codes::SEVERAL, vec![count.to_string()])),
                    };
                }
                af_link::Found::None => {}
            }
        }
        let waiting = holding && (applications > 0 || self.web.connected());
        let mut answer = self.on_file(
            call,
            Some(client.map_or("", Client::shown)),
            at,
            applications,
        )?;
        if waiting {
            if let Some(of) = answer.get_mut("of").and_then(Value::as_object_mut) {
                of.insert("waiting".to_owned(), Value::Bool(true));
            } else if let Some(status) = answer.as_object_mut()
                && status.contains_key("applications")
            {
                status.insert("waiting".to_owned(), Value::Bool(true));
            }
        }
        Ok(answer)
    }

    /// A call answered by the application at the other end of `link`
    /// (DL2, DL11). A read the link closed during is tried once more after
    /// finding the application again; a change is never sent twice
    /// (AF-MCP-014). An application gone by then leaves the file mode.
    fn over_link(
        &mut self,
        mut link: af_link::Link,
        name: &str,
        arguments: Option<&Value>,
        call: Call,
        client: Option<&Client>,
        at: f64,
    ) -> Result<Value, Refusal> {
        // Saving is the application's, under its own grant (SG8): `save`
        // and `save_review` are sent to it.
        if matches!(call, Call::Cases | Call::OpenCase(_)) {
            return Err(Refusal::new(codes::APPLICATION_DECIDES, Vec::new()));
        }
        let status = matches!(call, Call::Status);
        let message = self.message(name, arguments, client, at);
        let reads = af_agent::tool(name).is_some_and(|tool| tool.read_only);
        let answer = match link.call(&message) {
            Ok(reply) => {
                self.leave(link, &reply);
                replied(reply)
            }
            Err(_) if !reads => Err(Refusal::new(codes::LINK_CLOSED, Vec::new())),
            Err(_) => match self.instances.as_deref().map(af_link::find) {
                Some(af_link::Found::One(mut again)) => match again.call(&message) {
                    Ok(reply) => {
                        self.leave(again, &reply);
                        replied(reply)
                    }
                    Err(_) => Err(Refusal::new(codes::LINK_CLOSED, Vec::new())),
                },
                Some(af_link::Found::Several(count)) => {
                    Err(Refusal::new(codes::SEVERAL, vec![count.to_string()]))
                }
                _ => self.on_file(call, Some(client.map_or("", Client::shown)), at, 0),
            },
        };
        // The application's status, which names the case once it lets this
        // client read it (DL6), with af-mcp's own folders.
        answer.map(|answer| self.with_own_status(status, answer))
    }

    /// Leaves `link`, which `reply` came over: to the call under way, or,
    /// when the application asked its user something, kept open until it asks
    /// again, in the place of the one kept before, or this process ends
    /// (#1761). An application of an earlier version keeps no account of it.
    fn leave(&mut self, mut link: af_link::Link, reply: &af_link::Reply) {
        if !reply.asks() {
            self.link = Some(link);
        } else if link.stay(&self.instance).is_ok_and(|stays| stays) {
            self.asked = Some(link);
        }
    }

    /// A call answered by the web page connected (WL7), as the desktop's
    /// over the link: a read the connection closed during is tried once
    /// more if the page dials again within a few seconds (WL8); a change
    /// never is (AF-MCP-014). A page gone for good leaves af-mcp as it
    /// would be without it.
    fn over_web(
        &mut self,
        name: &str,
        arguments: Option<&Value>,
        call: Call,
        client: Option<&Client>,
        at: f64,
    ) -> Result<Value, Refusal> {
        // The page refuses `save` and `save_review` itself (AF-MCP-035).
        if matches!(call, Call::Cases | Call::OpenCase(_)) {
            return Err(Refusal::new(codes::APPLICATION_DECIDES, Vec::new()));
        }
        let status = matches!(call, Call::Status);
        let cited = matches!(call, Call::CitedFile(_));
        let message = self.message(name, arguments, client, at);
        let reads = af_agent::tool(name).is_some_and(|tool| tool.read_only);
        let answer = match self.web.call(&message) {
            Ok(reply) => replied(reply),
            // Never sent: the page went first. Answered as without it.
            Err(error) if error.kind() == std::io::ErrorKind::NotConnected => {
                return self.dispatch(name, arguments, call, client, at);
            }
            Err(_) if !reads => Err(Refusal::new(codes::LINK_CLOSED, Vec::new())),
            Err(_) if self.web.redialled() => self
                .web
                .call(&message)
                .map_err(|_| Refusal::new(codes::LINK_CLOSED, Vec::new()))
                .and_then(replied),
            Err(_) => return self.dispatch(name, arguments, call, client, at),
        };
        // The page is asked, so that it lists the request as refused (DL10),
        // but names no file: a location it gave would be read here, on the
        // word of a page that cannot have asked its user (DL22).
        if cited && answer.is_ok() {
            return Err(Refusal::new(codes::BROWSER_CANNOT_READ_FILES, Vec::new()));
        }
        answer.map(|answer| self.with_own_status(status, answer))
    }

    /// The answer to `name`, a tool of the build and not of af-mcp's own
    /// (MF28), by the web page connected, or else the one application found:
    /// as it is, for no file is behind it. Sent once: only the application
    /// knows what it does, whatever the build's hint says (AF-MCP-014).
    ///
    /// # Errors
    ///
    /// A [`Refusal`]: the application's, that there is none to ask, or that
    /// af-mcp holds a review of a file, which the application does not have.
    pub fn pass(
        &mut self,
        name: &str,
        arguments: Option<&Value>,
        client: Option<&Client>,
        at: f64,
    ) -> Result<Value, Refusal> {
        // af-mcp's own have checks of their own before the application's.
        if af_agent::tool(name).is_some() {
            return Err(Refusal::new(codes::ARGUMENT, vec!["name".to_owned()]));
        }
        let only_open = || Refusal::new(codes::ONLY_OPEN, Vec::new());
        // As for af-mcp's own (DL3): the case the agent works on is then the
        // file, and the application's could be another.
        if self.open.is_some() && self.core.history().review_modified {
            return Err(only_open());
        }
        let message = self.message(name, arguments, client, at);
        let closed = |_| Refusal::new(codes::LINK_CLOSED, Vec::new());
        if self.web.connected() {
            match self.web.call(&message) {
                // Never sent: the page went first.
                Err(error) if error.kind() == std::io::ErrorKind::NotConnected => {}
                answered => return answered.map_err(closed).and_then(replied),
            }
        }
        let found = self
            .instances
            .as_deref()
            .map_or(af_link::Found::None, af_link::find);
        match found {
            af_link::Found::None => Err(only_open()),
            af_link::Found::Several(count) => {
                Err(Refusal::new(codes::SEVERAL, vec![count.to_string()]))
            }
            af_link::Found::One(mut link) => {
                let reply = link.call(&message).map_err(closed)?;
                self.leave(link, &reply);
                // One for this call alone: only a question keeps it.
                self.link = None;
                replied(reply)
            }
        }
    }

    /// The call `name` as an application is sent it, from this session.
    fn message(
        &self,
        name: &str,
        arguments: Option<&Value>,
        client: Option<&Client>,
        at: f64,
    ) -> af_link::Call {
        af_link::Call {
            tool: name.to_owned(),
            arguments: arguments.cloned(),
            client: client.map(|client| client.name.clone()),
            title: client.and_then(|client| client.title.clone()),
            session: Some(self.instance.clone()),
            at,
        }
    }

    /// An application's `status` with af-mcp's own: its folders and the
    /// web link.
    fn with_own_status(&self, status: bool, mut answer: Value) -> Value {
        if status && let Some(fields) = answer.as_object_mut() {
            fields.insert(
                "allowed_folders".to_owned(),
                Value::from(u32::try_from(self.allowed.len()).unwrap_or(u32::MAX)),
            );
            if let Some(web) = self.web.status() {
                fields.insert("web".to_owned(), Value::String(web));
            }
        }
        answer
    }

    /// A call answered on a file (step 1), `client` named as people are
    /// shown it: what a finding is stamped with, blank for a client with no
    /// name, which the review stamps as `af_review::UNNAMED_CLIENT` (#965).
    fn on_file(
        &mut self,
        call: Call,
        client: Option<&str>,
        at: f64,
        applications: usize,
    ) -> Result<Value, Refusal> {
        match call {
            Call::Status => to_value(&self.status(applications)),
            Call::Cases => to_value(&self.cases()?),
            Call::OpenCase(open) => to_value(&self.open_case(&open, client, at)?),
            Call::SaveReview => to_value(&self.save_review(client, at)?),
            // On a file `save` is `save_review`: the case file is never
            // written (SG8). Answered as `save` is, with the save state.
            // Only a review with changes not saved is written, as the
            // description says: a report rewritten for nothing would end the
            // review it holds (MF17).
            Call::Save => {
                let unsaved = self
                    .core
                    .save_state()
                    .ok_or_else(|| Refusal::new(codes::NO_CASE, Vec::new()))?
                    .review_unsaved;
                let review = if unsaved {
                    self.save_review(client, at)?.report
                } else {
                    None
                };
                to_value(&af_agent::SaveAnswer {
                    case: None,
                    review,
                    save_state: self
                        .core
                        .save_state()
                        .ok_or_else(|| Refusal::new(codes::NO_CASE, Vec::new()))?,
                })
            }
            Call::Propose(_) => Err(Refusal::new(codes::NEEDS_APPLICATION, Vec::new())),
            // The location the case cites, with the case's folder, for
            // `answer` to read (#1025). Nothing is asked on a file: the
            // folders the user allowed are the consent (MF3, RA8).
            Call::CitedFile(asked) => {
                let context = AgentContext {
                    answerer: self.open.as_ref().map_or("", |open| &open.answerer),
                    case: self.open.as_ref().map_or("", |open| &open.name),
                    client,
                    session: &self.instance,
                    at,
                    mode: af_agent::modes::FILE,
                };
                let folder = self
                    .open
                    .as_ref()
                    .and_then(|open| open.path.parent())
                    // Without `\\?\`, under which `/` and `..` in the
                    // location would not be read as a path's parts.
                    .map(shown);
                match self.core.answer(Request::CitedFile(asked), context)? {
                    af_agent::Answer::Cited(mut located) => {
                        located.folder = folder;
                        to_value(&located)
                    }
                    _ => Err(Refusal::new(codes::NO_CASE, Vec::new())),
                }
            }
            // Answered before any mode is chosen (`answer`).
            Call::Pair(_) => Err(Refusal::new(codes::ARGUMENT, vec!["name".to_owned()])),
            // Nothing is asked on a file: no ask has an outcome here.
            Call::Outcome(_) => Err(Refusal::new(codes::ARGUMENT, vec!["request".to_owned()])),
            // A selection and the user's review requests are the
            // application's: a file has none (DL16).
            Call::ReviewRequest(_) => Err(Refusal::new(codes::ONLY_IN_APPLICATION, Vec::new())),
            // So is the change file the user holds beside the case (WC11).
            Call::Ask(Request::ChangeImpact(_) | Request::SuggestDecision(_)) => {
                Err(Refusal::new(codes::ONLY_IN_APPLICATION, Vec::new()))
            }
            Call::Ask(request) => {
                let context = AgentContext {
                    answerer: self.open.as_ref().map_or("", |open| &open.answerer),
                    case: self.open.as_ref().map_or("", |open| &open.name),
                    client,
                    session: &self.instance,
                    at,
                    mode: af_agent::modes::FILE,
                };
                self.core
                    .answer(request, context)
                    .map(|answer| answer.to_value())
            }
        }
    }

    fn status(&self, applications: usize) -> Status {
        Status {
            mode: if self.open.is_some() {
                af_agent::modes::FILE
            } else {
                "none"
            }
            .to_owned(),
            case: self.open.as_ref().map(|open| open.name.clone()),
            case_open: self.open.is_some(),
            sccg_version: af_sccg::built_in()
                .map(|catalogue| catalogue.sccg_version.clone())
                .unwrap_or_default(),
            server_version: env!("CARGO_PKG_VERSION").to_owned(),
            allowed_folders: u32::try_from(self.allowed.len()).unwrap_or(u32::MAX),
            applications: u32::try_from(applications).unwrap_or(u32::MAX),
            waiting: false,
            web: self.web.status(),
            // On a file the case is never changed: only the review can be
            // unsaved (#1045).
            save_state: self.open.as_ref().and(self.core.save_state()),
        }
    }

    /// The path `given` names, if it is inside an allowed folder, as given
    /// and resolved: links followed and `..` taken out first, so neither
    /// leads out (MF3), and a link to another computer refused before it is
    /// followed (`paths`, MC16). A relative path is of an allowed folder.
    ///
    /// # Errors
    ///
    /// [`codes::NOT_A_CASE`] for a path inside an allowed folder with no
    /// file there; [`codes::NOT_ALLOWED`] for any other.
    fn resolve(&self, given: &Path, argument: &str) -> Result<(PathBuf, PathBuf), Refusal> {
        let candidates: Vec<PathBuf> = if given.is_absolute() {
            vec![given.to_owned()]
        } else {
            self.allowed
                .iter()
                .map(|folder| folder.join(given))
                .collect()
        };
        let mut missing = false;
        for candidate in candidates {
            match paths::resolve_on(self.disk(), &candidate, &self.allowed) {
                paths::Resolved::Found(resolved) if self.allowed_holds(&resolved) => {
                    return Ok((candidate, resolved));
                }
                // Outside, or on the way to another computer: not followed.
                paths::Resolved::Found(_)
                | paths::Resolved::Unreachable(_)
                | paths::Resolved::TooManyLinks => {}
                // Nothing there: inside a folder allowed, it is a path
                // that cannot be read, not one outside.
                // Told by the nearest folder there on its way, links
                // followed, as for a cited file: a link inside to a file
                // outside is outside whether or not that file is there, so
                // nothing is said of what lies outside (MF3).
                paths::Resolved::Missing(nearest, ..) | paths::Resolved::Unresolved(nearest) => {
                    missing |= paths::canonical_on(self.disk(), &nearest, &self.allowed)
                        .is_some_and(|folder| self.allowed_holds(&folder));
                }
            }
        }
        let code = if missing {
            codes::NOT_A_CASE
        } else {
            codes::NOT_ALLOWED
        };
        Err(Refusal::new(code, vec![argument.to_owned()]))
    }

    /// Hands `core` each file the case at `path` cites by `href`, found
    /// from the case's folder (modular-files plan SF2): read only when,
    /// resolved, it is inside an allowed folder, never through a link out
    /// of one (MF3, SF6). The user allowed those folders; a file anywhere
    /// else is recorded as not read, with the code of why, and nothing of
    /// it is read.
    fn link_files(&self, core: &mut Core, path: &Path) {
        let Some(folder) = path.parent() else {
            return;
        };
        for file in core.linked_files() {
            if file.state != LinkedState::Unread {
                continue;
            }
            let Some(target) = af_api::linked_path(folder, &file.document) else {
                continue;
            };
            let code = match paths::resolve_on(self.disk(), &target, &self.allowed) {
                // The case's own file is never read beside it as another
                // (#970).
                paths::Resolved::Found(resolved)
                    if paths::canonical_on(self.disk(), path, &self.allowed)
                        .is_some_and(|own| own == resolved) =>
                {
                    contract::LINKED_OWN_FILE
                }
                paths::Resolved::Found(resolved) if self.allowed_holds(&resolved) => {
                    match read_resolved(&resolved, af_api::case_bytes_max()) {
                        Read::Bytes(bytes) => {
                            core.link_file(&file.document, &bytes);
                            continue;
                        }
                        // A link put there since it was resolved: not
                        // followed (MC16).
                        Read::Link => contract::LINKED_NOT_ALLOWED,
                        Read::TooLarge | Read::Unreadable => contract::LINKED_UNREADABLE,
                    }
                }
                // Outside, or on the way to another computer, not followed
                // (MC16).
                paths::Resolved::Found(_)
                | paths::Resolved::Unreachable(_)
                | paths::Resolved::TooManyLinks => contract::LINKED_NOT_ALLOWED,
                // Nothing there: missing only when where it would be is
                // inside an allowed folder, by the nearest folder on its way
                // that is there; anywhere else is not allowed.
                paths::Resolved::Missing(nearest, ..) | paths::Resolved::Unresolved(nearest) => {
                    let inside = paths::canonical_on(self.disk(), &nearest, &self.allowed)
                        .is_some_and(|folder| self.allowed_holds(&folder));
                    if inside {
                        contract::LINKED_MISSING
                    } else {
                        contract::LINKED_NOT_ALLOWED
                    }
                }
            };
            core.link_failed(&file.document, code);
        }
    }

    fn allowed_holds(&self, resolved: &Path) -> bool {
        paths::inside(resolved, &self.allowed)
    }

    /// Where the report named `report` is read and written: in its folder
    /// resolved now, which must be inside an allowed folder, and never
    /// through a link of its own (MF3, MF7). A case opened by a link from
    /// outside has its report outside: refused. Asked again before each
    /// read and write, and the answer used for it, so a link or junction
    /// put on the way since leads nowhere outside (#693), and one to
    /// another computer is not followed (`paths::beside`, MC16).
    ///
    /// # Errors
    ///
    /// [`codes::NOT_ALLOWED`], naming the report, for a folder outside, or
    /// reached through a link to another computer, or a report that is a
    /// link; [`NOT_WRITABLE`], naming it as `save_review` does, for a
    /// folder no longer there.
    fn report_at(&self, report: &Path) -> Result<PathBuf, Refusal> {
        match paths::beside_on(self.disk(), report, &self.allowed) {
            paths::Beside::At(at) => Ok(at),
            paths::Beside::Outside | paths::Beside::Link => {
                Err(Refusal::new(codes::NOT_ALLOWED, vec![shown(report)]))
            }
            paths::Beside::Missing => Err(Refusal::new(NOT_WRITABLE, vec![report_name(report)])),
        }
    }

    /// The pattern files of the allowed folders (TP15; T8), as `cases`
    /// finds case files, each read as a file is opened: what is no pattern
    /// file, or larger than [`PATTERN_BYTES_MAX`], is not listed. Only the
    /// case files `cases` would list are looked at; `true` when there are
    /// more.
    fn pattern_files(&self) -> (Vec<af_agent::PatternListed>, bool) {
        let mut found = self.listed();
        let more = found.len() > CASES_MAX;
        found.truncate(CASES_MAX);
        let files = found
            .iter()
            .filter_map(|path| {
                let text = self.pattern_text(path).ok()?;
                // A pattern's packages are abstract (TP1): a file that says
                // nothing of it is not parsed to find out.
                if !text.contains("isAbstract") {
                    return None;
                }
                af_api::agent_pattern_listed(&text, path, self.core.language())
            })
            .collect();
        (files, more)
    }

    /// The text of the file at `given`, inside an allowed folder (MF3), if
    /// it can be a pattern.
    fn pattern_text(&self, given: &str) -> Result<String, Refusal> {
        if self.allowed.is_empty() {
            return Err(Refusal::new(codes::NOT_ALLOWED, vec![given.to_owned()]));
        }
        let (_, resolved) = self.resolve(Path::new(given), given)?;
        let not_one = || Refusal::new(codes::NOT_A_CASE, vec![given.to_owned()]);
        // Its length first, then at most the cap and one byte (SD14),
        // where it was resolved.
        match read_resolved(&resolved, PATTERN_BYTES_MAX) {
            Read::Bytes(bytes) => String::from_utf8(bytes).map_err(|_| not_one()),
            Read::Link => Err(Refusal::new(codes::NOT_ALLOWED, vec![given.to_owned()])),
            Read::TooLarge | Read::Unreadable => Err(not_one()),
        }
    }

    /// `pattern` of a file in an allowed folder (TP15; T8): what a use
    /// asks, and its text, which `usePattern` carries.
    fn pattern_file(&self, given: &str) -> Result<af_agent::PatternRead, Refusal> {
        let text = self.pattern_text(given)?;
        af_api::agent_pattern_file(&text, given, self.core.language())
    }

    fn cases(&self) -> Result<Cases, Refusal> {
        if self.allowed.is_empty() {
            return Err(Refusal::new(codes::NOT_ALLOWED, Vec::new()));
        }
        let mut cases = self.listed();
        let more = cases.len() > CASES_MAX;
        cases.truncate(CASES_MAX);
        Ok(Cases { cases, more })
    }

    /// The case files in the allowed folders, each once, as [`Server::walk`]
    /// finds them. Each folder is resolved again (`paths`, MC16): one that,
    /// since it was allowed, leads out of the folders allowed or to another
    /// computer, or is on such a way, is not listed.
    fn listed(&self) -> Vec<String> {
        let mut cases = Vec::new();
        for folder in &self.allowed {
            if let paths::Resolved::Found(resolved) =
                paths::resolve_on(self.disk(), folder, &self.allowed)
                && self.allowed_holds(&resolved)
            {
                self.walk(folder, &resolved, 0, &mut cases);
            }
        }
        cases.sort();
        cases.dedup();
        cases
    }

    /// The case files under `folder`, in the order of their names, so a
    /// list cut at [`CASES_MAX`] is the same each time; one more than that
    /// says there are more. `resolved` is `folder` resolved, inside an
    /// allowed folder: an entry in it that is no link is resolved as it
    /// lies, and a link is resolved a part at a time (`paths`, MC16).
    fn walk(&self, folder: &Path, resolved: &Path, depth: usize, cases: &mut Vec<String>) {
        let Ok(entries) = self.disk().read_dir(resolved) else {
            return;
        };
        // Each entry's name and what it is, as the folder lists it: never
        // followed to find out, and not asked for one by one, which took
        // most of the time in a large folder (#1736).
        let mut entries: Vec<(std::ffi::OsString, Entry)> = entries
            .filter_map(Result::ok)
            .map(|entry| {
                let is = match entry.file_type() {
                    Ok(kind) if kind.is_dir() => Entry::Folder,
                    Ok(kind) if !kind.is_symlink() => Entry::File,
                    // What cannot be told is taken for a link, and checked.
                    _ => Entry::Link,
                };
                (entry.file_name(), is)
            })
            .collect();
        entries.sort();
        for (entry, is) in entries {
            let path = folder.join(&entry);
            if cases.len() > CASES_MAX {
                return;
            }
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if name.starts_with('.') {
                continue;
            }
            // A link out of an allowed folder, or to another computer, is
            // not followed.
            let (here, folder) = if is == Entry::Link {
                let Ok((_, here)) = self.resolve(&path, "") else {
                    continue;
                };
                let folder = here.is_dir();
                (here, folder)
            } else {
                (resolved.join(&entry), is == Entry::Folder)
            };
            if folder {
                if depth + 1 < CASES_DEPTH {
                    self.walk(&path, &here, depth + 1, cases);
                }
            } else if CASE_SUFFIXES.iter().any(|suffix| name.ends_with(suffix)) {
                // Listed as it is named, a link by its own name, as
                // `open_case` takes it.
                cases.push(shown(&path));
            }
        }
    }

    fn open_case(
        &mut self,
        asked: &af_agent::OpenCase,
        client: Option<&str>,
        at: f64,
    ) -> Result<Opened, Refusal> {
        let given = asked.path.as_str();
        if self.allowed.is_empty() {
            return Err(Refusal::new(codes::NOT_ALLOWED, vec![given.to_owned()]));
        }
        // Findings not saved are not dropped unasked.
        if self.open.is_some()
            && self.core.history().review_modified
            && asked.discard_review != Some(true)
        {
            return Err(Refusal::new(codes::REVIEW_NOT_SAVED, Vec::new()));
        }
        let (path, resolved) = self.resolve(Path::new(given), given)?;
        let not_a_case = |more: Vec<String>| {
            let mut arguments = vec![given.to_owned()];
            arguments.extend(more);
            Refusal::new(codes::NOT_A_CASE, arguments)
        };
        // At most libSACM's cap and one byte, its length read first (SD14):
        // a case larger is refused as libSACM refuses it, by its code. Read
        // where it was resolved: a link put there since is not followed.
        let bytes = match read_resolved(&resolved, af_api::case_bytes_max()) {
            Read::Bytes(bytes) => bytes,
            Read::TooLarge => {
                return Err(not_a_case(vec![CASE_TOO_LARGE.to_owned()]));
            }
            Read::Link => return Err(Refusal::new(codes::NOT_ALLOWED, vec![given.to_owned()])),
            Read::Unreadable => return Err(not_a_case(Vec::new())),
        };
        // A new core: one that refuses leaves the case open as it was. Its
        // language is the case's, set once the case is read.
        let mut core = Core::without_fonts(Style::default(), af_terms::text::DEFAULT_LANGUAGE);
        let nodes = match core.open(&bytes) {
            OpenResult::Opened { nodes, .. } => nodes,
            // The reader's code alone: its arguments quote the file, such as
            // a value it does not know, and a refusal carries ids and codes,
            // never a case's text (MF10). AF-OPEN-006's are an id and a
            // code: the line that cannot be turned round, and libSACM's
            // code of why (#1027), which follow it. So do the two
            // counts of AF-OPEN-008 and AF-OPEN-009: what the file has, and
            // the most there may be.
            OpenResult::Refused(refusal) => {
                let mut why = Vec::new();
                let turned = refusal.code == af_api::gsn_metamodel::LINE_NOT_TURNED;
                let counted = [
                    af_api::contract::TOO_MANY_LINES,
                    af_api::contract::TOO_MUCH_REPEATED,
                ]
                .contains(&refusal.code.as_str());
                why.extend(refusal.arguments.into_iter().filter_map(
                    |argument| match argument.value {
                        af_api::contract::ArgumentValue::Text(text) => turned.then_some(text),
                        af_api::contract::ArgumentValue::Count(count) => {
                            counted.then(|| count.to_string())
                        }
                    },
                ));
                why.insert(0, refusal.code);
                return Err(not_a_case(why));
            }
        };
        // Read in the language asked, one the case holds, or in its own
        // (#806): never a language fixed here.
        let languages = core.case_languages();
        let language = match asked.language.as_deref() {
            Some(asked) if !af_terms::text::is_tag(asked) => {
                return Err(Refusal::new(
                    codes::ARGUMENT,
                    vec!["language".to_owned(), asked.to_owned()],
                ));
            }
            Some(asked) => Some(
                af_terms::text::held_language(&languages, asked)
                    .ok_or_else(|| {
                        let mut arguments = vec![asked.to_owned()];
                        arguments.extend(languages.iter().cloned());
                        Refusal::new(codes::LANGUAGE_NOT_HELD, arguments)
                    })?
                    .to_owned(),
            ),
            None => core.own_language(),
        };
        let reads = language
            .as_deref()
            .unwrap_or(af_terms::text::DEFAULT_LANGUAGE);
        core.set_language(reads);
        core.read_in(reads);
        // The files it cites by `href`, beside it (modular-files plan SF2):
        // read only inside a folder this server is allowed (SF6).
        self.link_files(&mut core, &path);
        // Named and placed by the path given, as the desktop names and
        // places it: a link's report is beside the link (RR7).
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let report = path.with_file_name(af_review::report::name_beside(&name, "json"));
        // The review so far (RR6): the report beside the case, whose folder
        // must be allowed too, as it is where `save_review` writes. One that
        // does not open refuses the case, so it is never written over unread.
        let beside = self.report_at(&report)?;
        let seen = match read_report(&beside, &report)? {
            // Larger than a report is read (SD14): refused unread, by the
            // reader's code, as a report that does not read is.
            Err(error) if error.kind() == std::io::ErrorKind::FileTooLarge => {
                return Err(Refusal::new(
                    codes::NOT_A_CASE,
                    vec![shown(&report), af_review::report::TOO_LARGE.to_owned()],
                ));
            }
            Err(_) => return Err(Refusal::new(codes::NOT_A_CASE, vec![shown(&report)])),
            Ok(None) => None,
            Ok(Some(bytes)) => {
                // A report that does not read is refused as the case's: by
                // its name and the reader's code, never what the reader
                // quotes of it (MF10). Another reason is the core's own.
                if let ReviewOpened::Refused { code, .. } = core.open_review(&bytes, at) {
                    return Err(if code.starts_with("AF-REPORT-") {
                        Refusal::new(codes::NOT_A_CASE, vec![shown(&report), code])
                    } else {
                        Refusal::new(&code, Vec::new())
                    });
                }
                Some(bytes)
            }
        };
        self.openings += 1;
        self.core = core;
        self.open = Some(OnFile {
            path,
            name,
            answerer: format!("file-{}-{}", self.instance, self.openings),
            report,
            seen: seen.clone(),
        });
        Ok(Opened {
            of: self.of(client, at)?,
            nodes,
            review: seen.and(self.open.as_ref().map(|open| report_name(&open.report))),
            language,
            languages,
        })
    }

    fn save_review(&mut self, client: Option<&str>, at: f64) -> Result<Saved, Refusal> {
        let Some(open) = self.open.as_ref() else {
            return Err(Refusal::new(codes::NO_CASE, Vec::new()));
        };
        let name = report_name(&open.report);
        let case_name = open.name.clone();
        let report = open.report.clone();
        let seen = open.seen.clone();
        self.core.settle_proposals();
        let (revision, json) = match self.core.write_review(&case_name, at) {
            ReviewWrite::Written {
                review_revision,
                json,
            } => (review_revision, json),
            ReviewWrite::Refused { code } => return Err(Refusal::new(&code, Vec::new())),
        };
        // Checked last, just before the write, and written into the folder
        // as resolved then: a link or junction put on the way since leads
        // nowhere outside (MF3), and a report changed since it was read is
        // not written over (MF7).
        // One that cannot be read now, or is larger than is read (SD14),
        // is not what was read: it is not written over either.
        let beside = self.report_at(&report)?;
        match read_report(&beside, &report)? {
            Ok(found) if found == seen => {}
            _ => return Err(Refusal::new(codes::REPORT_CHANGED, vec![name])),
        }
        // At the path checked: a link put there since is replaced, not
        // followed.
        af_files::replace_whole(&beside, json.as_bytes())
            .map_err(|_| Refusal::new(NOT_WRITABLE, vec![name.clone()]))?;
        self.core.mark_review_saved(revision, at);
        // Saved, the review ends: a review after it, in this session too,
        // reads what it filed as prior findings (MF17).
        self.core.review_saved_by_agent();
        if let Some(open) = self.open.as_mut() {
            open.seen = Some(json.into_bytes());
        }
        Ok(Saved {
            of: self.of(client, at)?,
            report: Some(name),
            save_state: self
                .core
                .save_state()
                .ok_or_else(|| Refusal::new(codes::NO_CASE, Vec::new()))?,
        })
    }

    /// Which case an answer is of, as the core says it (MF13).
    fn of(&mut self, client: Option<&str>, at: f64) -> Result<Of, Refusal> {
        let Some(open) = self.open.as_ref() else {
            return Err(Refusal::new(codes::NO_CASE, Vec::new()));
        };
        let context = AgentContext {
            answerer: &open.answerer,
            case: &open.name,
            client,
            session: &self.instance,
            at,
            mode: af_agent::modes::FILE,
        };
        match self.core.answer(Request::CaseOverview, context)? {
            af_agent::Answer::Overview(overview) => Ok(overview.of),
            _ => Err(Refusal::new(codes::NO_CASE, Vec::new())),
        }
    }

    /// The case file open, if any.
    pub fn case_path(&self) -> Option<&Path> {
        self.open.as_ref().map(|open| open.path.as_path())
    }
}

fn to_value<T: serde::Serialize>(answer: &T) -> Result<Value, Refusal> {
    Ok(serde_json::to_value(answer).unwrap_or(Value::Null))
}

/// The report at `at`, the path `report_at` gave for `report`, read where it
/// is and never through a link, even one put there since it was checked
/// (`af_files::read_here`, MF3): `None` for nothing there, or what the system
/// refused, `FileTooLarge` for a report larger than
/// [`af_review::report::BYTES_MAX`], not read past it (SD14).
///
/// # Errors
///
/// [`codes::NOT_ALLOWED`], naming the report, for a link.
fn read_report(at: &Path, report: &Path) -> Result<std::io::Result<Option<Vec<u8>>>, Refusal> {
    Ok(
        match af_files::read_here(at, af_review::report::BYTES_MAX) {
            Ok(af_files::Here::TooLarge(_)) => Err(std::io::ErrorKind::FileTooLarge.into()),
            Ok(af_files::Here::Link) => {
                return Err(Refusal::new(codes::NOT_ALLOWED, vec![shown(report)]));
            }
            Ok(af_files::Here::Nothing) => Ok(None),
            Ok(af_files::Here::File(bytes)) => Ok(Some(bytes)),
            Err(error) => Err(error),
        },
    )
}

/// What [`read_resolved`] found.
#[derive(Debug, PartialEq, Eq)]
enum Read {
    /// All of it, at most the cap.
    Bytes(Vec<u8>),
    /// More than the cap: not read past it (SD14).
    TooLarge,
    /// A link (on Windows also a junction) where `paths` resolved a file,
    /// put there since: not followed (MC16).
    Link,
    /// Nothing there, no regular file, or what the system refused.
    Unreadable,
}

/// The file at `resolved`, a path `paths` resolved just now, read where it
/// is and never through a link put there since, at most `cap` bytes and its
/// length first (`af_files::read_here`, SD14): the case, the files it cites
/// by `href`, and pattern files.
fn read_resolved(resolved: &Path, cap: u64) -> Read {
    match af_files::read_here(resolved, cap) {
        Ok(af_files::Here::File(bytes)) => Read::Bytes(bytes),
        Ok(af_files::Here::TooLarge(_)) => Read::TooLarge,
        Ok(af_files::Here::Link) => Read::Link,
        Ok(af_files::Here::Nothing) | Err(_) => Read::Unreadable,
    }
}

fn report_name(report: &Path) -> String {
    report
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A resolved path as an agent is shown it: on Windows without the `\\?\`
/// that resolving adds, which `open_case` takes back.
fn shown(path: &Path) -> String {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => rest.to_owned(),
        _ => text.into_owned(),
    }
}

// ===== MCP =====

/// What a build of af-mcp is called, and the tools it has beside
/// [`af_agent::TOOLS`], which the application at the other end of the link
/// answers (MF28).
#[derive(Clone, Debug)]
pub struct Build {
    /// As MCP's `serverInfo` and `--version` give it.
    pub name: String,
    pub version: String,
    /// One by the name of one of af-mcp's own, or of one before it, is left
    /// out ([`Mcp::of_build`]).
    pub tools: Vec<BuildTool>,
    /// What each code its tools are refused with means, beside
    /// [`af_agent::meanings`].
    pub meanings: Vec<(String, String)>,
    /// Said to the agent after [`af_agent::INSTRUCTIONS`]; empty for none.
    pub instructions: String,
}

/// A tool of a [`Build`]. Its arguments go to the application as they came:
/// the application checks them, and says in its answer which case it is of,
/// as the user may have opened another since.
#[derive(Clone, Debug)]
pub struct BuildTool {
    pub name: String,
    pub title: String,
    pub description: String,
    /// Its arguments, as a JSON Schema object.
    pub input: serde_json::Map<String, Value>,
    /// Whether it changes nothing, as the agent is told.
    pub reads: bool,
}

impl BuildTool {
    fn listed(&self) -> Tool {
        let hints = if self.reads {
            ToolAnnotations::new().read_only(true)
        } else {
            ToolAnnotations::new().read_only(false)
        };
        Tool::new(
            self.name.clone(),
            self.description.clone(),
            Arc::new(self.input.clone()),
        )
        .with_title(self.title.clone())
        .with_annotations(hints)
    }
}

impl Default for Build {
    fn default() -> Self {
        Self {
            name: "af-mcp".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            tools: Vec::new(),
            meanings: Vec::new(),
            instructions: String::new(),
        }
    }
}

impl Build {
    /// Its own tool `name`.
    fn tool(&self, name: &str) -> Option<&BuildTool> {
        self.tools.iter().find(|tool| tool.name == name)
    }
}

/// af-mcp's MCP side: each call handed to the [`Server`] (MF2). Its log
/// goes to stderr, a line of JSON for each call with its client, tool,
/// code and time, never a case's text ([`log`], MF12).
#[derive(Clone)]
pub struct Mcp {
    server: Arc<Mutex<Server>>,
    /// af-mcp's session, as its log lines name it.
    session: String,
    build: Arc<Build>,
}

impl Mcp {
    pub fn new(server: Server) -> Self {
        Self {
            session: server.instance.clone(),
            server: Arc::new(Mutex::new(server)),
            build: Arc::default(),
        }
    }

    /// Of the build `build` (MF28).
    #[must_use]
    pub fn of_build(mut self, mut build: Build) -> Self {
        let mut named = std::collections::HashSet::new();
        build
            .tools
            .retain(|tool| af_agent::tool(&tool.name).is_none() && named.insert(tool.name.clone()));
        self.build = Arc::new(build);
        self
    }
}

/// The tools as MCP lists them, from [`af_agent::TOOLS`].
pub fn tools() -> Vec<Tool> {
    af_agent::TOOLS
        .iter()
        .map(|tool| {
            Tool::new(tool.name, tool.description, object(&(tool.input)()))
                .with_raw_output_schema(Arc::new(object(&(tool.output)())))
                .with_annotations(ToolAnnotations::new().read_only(tool.read_only))
        })
        .collect()
}

fn object(schema: &af_agent::Schema) -> serde_json::Map<String, Value> {
    match serde_json::to_value(schema) {
        Ok(Value::Object(mut object)) => {
            object.values_mut().for_each(without_integer_formats);
            object
        }
        _ => serde_json::Map::new(),
    }
}

/// `schema` without schemars' integer formats (`uint32`, `int64` and the
/// like): they are not JSON Schema's, and clients that validate warn of
/// each (Claude Code did, once per field). `minimum` still says a count is
/// not negative.
fn without_integer_formats(schema: &mut Value) {
    match schema {
        Value::Object(object) => {
            // Only where the schema is of an integer: a `format` in a
            // value (`const`, `default`, `examples`) is data, not schema.
            let of_integer = match object.get("type") {
                Some(Value::String(kind)) => kind == "integer",
                Some(Value::Array(kinds)) => kinds.iter().any(|kind| kind == "integer"),
                _ => false,
            };
            let integer = of_integer
                && object
                    .get("format")
                    .and_then(Value::as_str)
                    .is_some_and(|format| format.starts_with("int") || format.starts_with("uint"));
            if integer {
                object.remove("format");
            }
            object.values_mut().for_each(without_integer_formats);
        }
        Value::Array(items) => items.iter_mut().for_each(without_integer_formats),
        _ => {}
    }
}

/// The application's reply as the tool's answer or refusal.
fn replied(reply: af_link::Reply) -> Result<Value, Refusal> {
    match reply {
        af_link::Reply::Answer { answer } => Ok(answer),
        af_link::Reply::Refused { code, arguments } => Err(Refusal::new(&code, arguments)),
    }
}

/// How many bytes `value` is as JSON, counted without holding them.
fn json_bytes(value: &impl serde::Serialize) -> usize {
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 = self.0.saturating_add(bytes.len());
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut count = Count(0);
    // What cannot be written as JSON is never sent: too large, to be safe.
    serde_json::to_writer(&mut count, value).map_or(usize::MAX, |()| count.0)
}

/// The size and the limit of the message that answers the request `id` with
/// `result`, when it is larger than [`af_agent::ANSWER_BYTES_MAX`] (MC7): the
/// whole line, so what the text and the structured content repeat is counted
/// twice, as it is sent.
fn too_large(result: &impl serde::Serialize, id: &RequestId) -> Option<Vec<String>> {
    const AROUND: usize = "{\"jsonrpc\":\"2.0\",\"id\":,\"result\":}\n".len();
    let size = json_bytes(result)
        .saturating_add(json_bytes(id))
        .saturating_add(AROUND);
    (size > af_agent::ANSWER_BYTES_MAX)
        .then(|| vec![size.to_string(), af_agent::ANSWER_BYTES_MAX.to_string()])
}

/// `result`, the answer of a resource or a prompt, where it is no larger than
/// what is sent (MC7).
fn fits<T: serde::Serialize>(result: T, id: &RequestId) -> Result<T, Refusal> {
    match too_large(&result, id) {
        None => Ok(result),
        Some(sizes) => Err(Refusal::new(codes::ANSWER_TOO_LARGE, sizes)),
    }
}

/// Whether the call of `name` with `arguments` changes nothing: a tool that
/// only reads, or a preview of `propose`, which files nothing.
fn only_reads(name: &str, arguments: Option<&Value>) -> bool {
    af_agent::tool(name).is_some_and(|tool| tool.read_only)
        || matches!(
            af_agent::call(name, arguments),
            Ok(Call::Propose(asked)) if asked.preview == Some(true)
        )
}

/// The result of a call that `answer` answers, and what is logged of it: of
/// an answer too large to send (MC7), that alone. `reads` says that the call
/// changed nothing: one that may have is said to be done (AF-MCP-056), never
/// refused, as the agent would then make it again. `say` words a refusal.
fn sent(
    answer: Result<Value, Refusal>,
    reads: bool,
    id: &RequestId,
    say: impl Fn(&Refusal) -> Value,
) -> (CallToolResult, Result<Value, Refusal>) {
    let refused = |refusal: &Refusal| refused_result(&held(say(refusal)));
    let result = match &answer {
        Ok(value) if value.is_object() => CallToolResult::structured(value.clone()),
        // Structured content is an object: a build's tool may answer with
        // anything.
        Ok(value) => CallToolResult::success(vec![ContentBlock::text(value.to_string())]),
        // A refusal is not the tool's answer, so it is not structured
        // content, which the tool's output schema describes: its code and
        // arguments are the text.
        Err(refusal) => refused(refusal),
    };
    let Some(sizes) = too_large(&result, id) else {
        return (result, answer);
    };
    let instead = match &answer {
        Ok(_) if reads => Refusal::new(codes::ANSWER_TOO_LARGE, sizes),
        Ok(_) => Refusal::new(codes::DONE_NOT_SENT, sizes),
        // Held to its size above: it is the request's own id that is long.
        Err(_) => return (result, answer),
    };
    (refused(&instead), Err(instead))
}

/// What a refusal says, with what a build adds to it: a meaning that makes it
/// very long is left out, and it says so; then its arguments, where they still
/// make it so. Its code is kept. One as long, which no build has a use for, is
/// cut and said to be.
fn held(mut said: Value) -> Value {
    const MOST: usize = af_agent::ANSWER_BYTES_MAX / 4;
    if json_bytes(&said) > MOST
        && let Some(object) = said.as_object_mut()
        && object.remove("meaning").is_some()
    {
        said["meaning_left_out"] = Value::Bool(true);
    }
    if json_bytes(&said) > MOST
        && let Some(arguments) = said["arguments"].as_array_mut()
        && !arguments.is_empty()
    {
        arguments.clear();
        said["arguments_left_out"] = Value::Bool(true);
    }
    // Long still, and nothing else is left that can be: its code is.
    if json_bytes(&said) > MOST
        && let Some(code) = said["code"].as_str()
        && let short = log::cut(code, 64)
        && short != code
    {
        said["code"] = Value::String(short);
        said["code_cut"] = Value::Bool(true);
    }
    said
}

fn refused_result(said: &Value) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(said.to_string())])
}

/// A refusal as it is sent: its code and arguments, and what they mean
/// (MF15). Arguments that would make it very long, such as a name as the
/// agent gave it, are left out whole and it says so (MC7); its code, which
/// tells the agent what to do, is always sent. As text in a message it is at
/// most twice as long, so it is held to a quarter of an answer's limit.
fn refusal_value(refusal: &Refusal) -> Value {
    let said = refusal_said(refusal);
    if refusal.arguments.is_empty() || json_bytes(&said) <= af_agent::ANSWER_BYTES_MAX / 4 {
        return said;
    }
    let mut said = refusal_said(&Refusal::new(&refusal.code, Vec::new()));
    said["arguments_left_out"] = Value::Bool(true);
    said
}

fn refusal_said(refusal: &Refusal) -> Value {
    let mut value = serde_json::json!({ "code": refusal.code, "arguments": refusal.arguments });
    if let Some(meaning) = af_agent::refusal_meaning(refusal) {
        value["meaning"] = Value::String(meaning);
    }
    value
}

/// One ask of `server`, `ask`: its answer. Should it panic, the call is
/// refused with AF-MCP-046, and what the panic tells is given for the log
/// line (ASVS V16.3.4, #920). The lock is taken inside the catch, so that
/// the panic poisons it: from then on `server` is not asked again, as the
/// panic may have left its open case or review half changed, and every
/// call is refused with AF-MCP-047, a read or `save_review` alike, until
/// af-mcp is started again (#1144).
fn ask_once(
    server: &Mutex<Server>,
    ask: impl FnOnce(&mut Server) -> Result<Value, Refusal>,
) -> (Result<Value, Refusal>, Option<af_link::panics::Caught>) {
    match af_link::panics::catch(|| match server.lock() {
        Ok(mut server) => ask(&mut server),
        Err(_) => Err(Refusal::new(
            codes::STOPPED,
            vec![af_agent::stopped::AF_MCP.to_owned()],
        )),
    }) {
        Ok(answer) => (answer, None),
        Err(caught) => (Err(Refusal::new(codes::FAILED, Vec::new())), Some(caught)),
    }
}

/// The line af-mcp logs of the call of the tool `name`, answered with
/// `answer` in `elapsed` milliseconds: answered, or refused with the
/// refusal's code; when it panicked, where the panic began and its message
/// when it is fixed text (`af_link::panics`), never a case's text. Its
/// client and session are the caller's to add.
#[must_use]
pub fn outcome_line(
    name: &str,
    answer: &Result<Value, Refusal>,
    panicked: Option<&af_link::panics::Caught>,
    elapsed: u128,
) -> log::Line {
    let code = match (answer, panicked) {
        (_, Some(_)) => log::codes::PANICKED,
        // Done, and only its answer not sent (MC7): not a refusal.
        (Err(refusal), None) if refusal.code == codes::DONE_NOT_SENT => log::codes::CALL_ANSWERED,
        (Ok(_), None) => log::codes::CALL_ANSWERED,
        (Err(_), None) => log::codes::CALL_REFUSED,
    };
    log::Line {
        tool: Some(name.to_owned()),
        refusal: answer.as_ref().err().map(|refusal| refusal.code.clone()),
        ms: Some(u64::try_from(elapsed).unwrap_or(u64::MAX)),
        at: panicked.and_then(|caught| caught.at.clone()),
        panic: panicked.and_then(|caught| caught.message.clone()),
        ..log::Line::new(code)
    }
}

/// The line af-mcp logs of a panic outside a tool call (one of the other
/// handlers, a thread of its own): where it began and its message when
/// it is fixed text (`af_link::panics`), never a case's text (V16.3.4).
#[must_use]
pub fn panic_line(caught: &af_link::panics::Caught) -> log::Line {
    log::Line {
        at: caught.at.clone(),
        panic: caught.message.clone(),
        ..log::Line::new(log::codes::PANICKED)
    }
}

/// How often `review_changes` asks the application again while it waits
/// (AU7).
const POLL: std::time::Duration = std::time::Duration::from_secs(1);

/// How long the call `name` with `arguments` may wait: `review_changes`'s
/// `wait`, read strictly before (at most [`af_agent::MAX_WAIT`]); no other
/// call waits.
fn waits(name: &str, arguments: Option<&Value>) -> std::time::Duration {
    let seconds = match af_agent::call(name, arguments) {
        Ok(Call::Ask(Request::ReviewChanges(asked))) => asked.wait.unwrap_or(0),
        _ => 0,
    };
    std::time::Duration::from_secs(u64::from(seconds.min(af_agent::MAX_WAIT)))
}

/// The save state `state` as `since` carries it (#1057): after a `!`, the
/// case's flag and save time, then the review's. What the agent was last
/// told, so a wait that begins after a save the agent has not heard of
/// answers at once.
fn save_mark(state: &Value) -> String {
    let flag = |name: &str| {
        if state.get(name) == Some(&Value::Bool(true)) {
            "1"
        } else {
            "0"
        }
    };
    let at = |name: &str| {
        state
            .get(name)
            .and_then(Value::as_u64)
            .map(|at| at.to_string())
            .unwrap_or_default()
    };
    format!(
        "!{}.{}.{}.{}",
        flag("case_unsaved"),
        at("case_saved_at"),
        flag("review_unsaved"),
        at("review_saved_at")
    )
}

/// The save state a `since` carries, as `save_state` gives it; `None` for
/// a place with none, or one af-mcp did not make.
fn told_save_state(since: &str) -> Option<Value> {
    let (_, mark) = since.rsplit_once('!')?;
    let parts: Vec<&str> = mark.split('.').collect();
    let [case, case_at, review, review_at] = parts.as_slice() else {
        return None;
    };
    let flag = |part: &str| match part {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    };
    let at = |part: &str| -> Option<Option<u64>> {
        if part.is_empty() {
            Some(None)
        } else {
            part.parse().ok().map(Some)
        }
    };
    let mut state = serde_json::Map::new();
    state.insert("case_unsaved".to_owned(), Value::Bool(flag(case)?));
    state.insert("review_unsaved".to_owned(), Value::Bool(flag(review)?));
    if let Some(at) = at(case_at)? {
        state.insert("case_saved_at".to_owned(), Value::from(at));
    }
    if let Some(at) = at(review_at)? {
        state.insert("review_saved_at".to_owned(), Value::from(at));
    }
    Some(Value::Object(state))
}

/// `arguments` with the save state taken off their `since` (#1057), when
/// it carries one: what the application and the core read.
fn without_save_mark(arguments: &Value) -> Option<Value> {
    let since = arguments.get("since")?.as_str()?;
    let (place, _) = since.rsplit_once('!')?;
    let mut arguments = arguments.clone();
    arguments["since"] = Value::String(place.to_owned());
    Some(arguments)
}

/// `answer`'s `since` with the save state it gives (#1057), so the next
/// `review_changes` knows what the agent was told.
fn with_save_mark(answer: &mut Value) {
    let Some(mark) = answer.get("save_state").map(save_mark) else {
        return;
    };
    if let Some(Value::String(since)) = answer.get_mut("since") {
        since.push_str(&mark);
    }
}

/// Whether something was saved between the save states `began` and `now`
/// (#1045): a flag from unsaved to saved, or a save time that moved. A
/// change the other way, the user's first edit, is no news to wait for.
fn saved_since(began: Option<&Value>, now: Option<&Value>) -> bool {
    let (Some(began), Some(now)) = (began, now) else {
        return false;
    };
    let flag = |state: &Value, name: &str| state.get(name) == Some(&Value::Bool(true));
    ["case", "review"].iter().any(|what| {
        let unsaved = format!("{what}_unsaved");
        let at = format!("{what}_saved_at");
        (flag(began, &unsaved) && !flag(now, &unsaved)) || began.get(&at) != now.get(&at)
    })
}

fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64() * 1000.0)
}

impl ServerHandler for Mcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
        .with_server_info(Implementation::new(
            self.build.name.clone(),
            self.build.version.clone(),
        ))
        .with_instructions(
            format!("{}\n{}", af_agent::INSTRUCTIONS, self.build.instructions)
                .trim_end()
                .to_owned(),
        )
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, rmcp::ErrorData>> + MaybeSendFuture + '_ {
        let mut all = tools();
        all.extend(self.build.tools.iter().map(BuildTool::listed));
        std::future::ready(Ok(ListToolsResult::with_all_items(all)))
    }

    fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<CallToolResponse, rmcp::ErrorData>> + MaybeSendFuture + '_
    {
        let started = Instant::now();
        let name = request.name.to_string();
        let client = context.client_info().map(Client::from);
        let arguments = request.arguments.map(Value::Object);
        async move {
            let of_build = self.build.tool(&name);
            if af_agent::tool(&name).is_none() && of_build.is_none() {
                // A tool there is not is the protocol's error, not the tool's.
                let refusal = Refusal::new(codes::ARGUMENT, vec!["name".to_owned()]);
                // The name is the agent's text, not a tool's: cut, and
                // escaped as the line is written (#921).
                log::Line {
                    client: client.as_ref().map(|client| client.name.clone()),
                    tool: Some(log::cut(&name, log::TOOL_CHARACTERS)),
                    refusal: Some(refusal.code.clone()),
                    ..log::Line::new(log::codes::CALL_REFUSED).in_session(&self.session)
                }
                .write();
                return Err(rmcp::ErrorData::invalid_params(
                    codes::ARGUMENT,
                    Some(refusal_value(&refusal)),
                ));
            }
            // `review_changes` waits here, not in the application (AU7): it is
            // asked again each POLL, the lock taken for each ask alone, until
            // something changed, the save state too (#1045), or the time is
            // up. On a file it answers at once: nothing changes there but by
            // the agent.
            let until = started + waits(&name, arguments.as_ref());
            // The save state the wait began with: the one the agent was last
            // told, which its `since` carries, so a save made before the
            // wait reached af-mcp answers at once (#1057); else the first
            // poll's.
            let mut began: Option<Option<Value>> = arguments
                .as_ref()
                .and_then(|arguments| arguments.get("since"))
                .and_then(Value::as_str)
                .and_then(told_save_state)
                .map(Some);
            let mut panicked = None;
            // The connection to the application, one for the whole wait.
            let mut link = None;
            let answer = loop {
                let (answer, caught) = ask_once(&self.server, |server| match of_build {
                    Some(_) => server.pass(&name, arguments.as_ref(), client.as_ref(), now()),
                    None => server.call_over(
                        &mut link,
                        &name,
                        arguments.as_ref(),
                        client.as_ref(),
                        now(),
                    ),
                });
                if caught.is_some() {
                    panicked = caught;
                    break answer;
                }
                let state = answer
                    .as_ref()
                    .ok()
                    .and_then(|value| value.get("save_state"))
                    .cloned();
                let began = began.get_or_insert_with(|| state.clone());
                let saved = saved_since(began.as_ref(), state.as_ref());
                let unchanged = !saved
                    && answer.as_ref().is_ok_and(|value| {
                        value.get("changed") == Some(&Value::Bool(false))
                            && value.pointer("/of/mode").and_then(Value::as_str)
                                == Some(af_agent::modes::APPLICATION)
                    });
                let left = until.saturating_duration_since(Instant::now());
                if !unchanged || left.is_zero() {
                    break answer;
                }
                tokio::time::sleep(left.min(POLL)).await;
            };
            // A build's tool is never taken to only read, whatever its hint
            // says: only the application knows what it does (`Server::pass`).
            let reads = of_build.is_none() && only_reads(&name, arguments.as_ref());
            let (result, answer) = sent(answer, reads, &context.id, |refusal| {
                let mut said = refusal_value(refusal);
                let mut own = self.build.meanings.iter();
                if of_build.is_some()
                    && said.get("meaning").is_none()
                    && let Some((_, meaning)) = own.find(|(code, _)| *code == refusal.code)
                {
                    said["meaning"] = Value::String(meaning.clone());
                }
                said
            });
            let elapsed = started.elapsed().as_millis();
            log::Line {
                client: client.as_ref().map(|client| client.name.clone()),
                ..outcome_line(&name, &answer, panicked.as_ref(), elapsed).in_session(&self.session)
            }
            .write();
            Ok(result.into())
        }
    }

    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourcesResult, rmcp::ErrorData>> + MaybeSendFuture + '_
    {
        let resources = af_agent::RESOURCES
            .iter()
            .map(|(uri, description)| {
                Resource::new(*uri, *uri)
                    .with_description(*description)
                    .with_mime_type("application/json")
            })
            .collect();
        std::future::ready(Ok(ListResourcesResult::with_all_items(resources)))
    }

    fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourceTemplatesResult, rmcp::ErrorData>> + MaybeSendFuture + '_
    {
        let templates = af_agent::RESOURCE_TEMPLATES
            .iter()
            .map(|(uri, description)| {
                ResourceTemplate::new(*uri, *uri)
                    .with_description(*description)
                    .with_mime_type("application/json")
            })
            .collect();
        std::future::ready(Ok(ListResourceTemplatesResult::with_all_items(templates)))
    }

    fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ReadResourceResponse, rmcp::ErrorData>> + MaybeSendFuture + '_
    {
        let client = context.client_info().map(Client::from);
        let read = af_api::agent_resource(&request.uri).and_then(|text| {
            let read = ReadResourceResult::new(vec![
                ResourceContents::text(text, request.uri).with_mime_type("application/json"),
            ]);
            fits(read, &context.id)
        });
        std::future::ready(match read {
            Ok(read) => Ok(read.into()),
            Err(refusal) => {
                log::Line {
                    client: client.map(|client| client.name),
                    tool: Some("resources/read".to_owned()),
                    refusal: Some(refusal.code.clone()),
                    ..log::Line::new(log::codes::CALL_REFUSED).in_session(&self.session)
                }
                .write();
                Err(rmcp::ErrorData::resource_not_found(
                    refusal.code.clone(),
                    Some(refusal_value(&refusal)),
                ))
            }
        })
    }

    fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListPromptsResult, rmcp::ErrorData>> + MaybeSendFuture + '_
    {
        let prompts = af_agent::PROMPTS
            .iter()
            .map(|prompt| {
                let arguments: Vec<PromptArgument> = prompt
                    .arguments
                    .iter()
                    .map(|(name, description)| {
                        PromptArgument::new(*name)
                            .with_description(*description)
                            .with_required(true)
                    })
                    .collect();
                Prompt::new(
                    prompt.name,
                    Some(prompt.description),
                    (!arguments.is_empty()).then_some(arguments),
                )
            })
            .collect();
        std::future::ready(Ok(ListPromptsResult::with_all_items(prompts)))
    }

    /// A method there is not: said in words of af-mcp's own, not with the
    /// method's name, which may be of any length (MC7).
    fn on_custom_request(
        &self,
        _request: CustomRequest,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<CustomResult, rmcp::ErrorData>> + MaybeSendFuture + '_ {
        std::future::ready(Err(rmcp::ErrorData::new(
            ErrorCode::METHOD_NOT_FOUND,
            "af-mcp has no such method",
            None,
        )))
    }

    fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<GetPromptResponse, rmcp::ErrorData>> + MaybeSendFuture + '_
    {
        let mut arguments = BTreeMap::new();
        for (name, value) in request.arguments.unwrap_or_default() {
            let Value::String(value) = value else {
                let refusal = Refusal::new(codes::ARGUMENT, vec![name]);
                return std::future::ready(Err(rmcp::ErrorData::invalid_params(
                    codes::ARGUMENT,
                    Some(refusal_value(&refusal)),
                )));
            };
            arguments.insert(name, value);
        }
        let prompt = af_agent::prompt(&request.name, &arguments).and_then(|text| {
            let description = af_agent::PROMPTS
                .iter()
                .find(|prompt| prompt.name == request.name)
                .map(|prompt| prompt.description)
                .unwrap_or_default();
            let prompt = GetPromptResult::new(vec![PromptMessage::new_text(Role::User, text)])
                .with_description(description);
            fits(prompt, &context.id)
        });
        std::future::ready(match prompt {
            Ok(prompt) => Ok(prompt.into()),
            Err(refusal) => Err(rmcp::ErrorData::invalid_params(
                refusal.code.clone(),
                Some(refusal_value(&refusal)),
            )),
        })
    }
}

/// The client a call came from, as MCP's `clientInfo` gives it: nothing
/// proves either name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Client {
    /// Its `name` ("claude-code"): what grants are kept by.
    pub name: String,
    /// Its `title` ("Claude Code"), meant for people, when it gives one:
    /// trimmed, and at most [`TITLE_MAX`] characters.
    pub title: Option<String>,
}

/// The longest title kept of a client, in characters.
pub const TITLE_MAX: usize = 100;

impl Client {
    /// The name people are shown: its title, else its name.
    pub fn shown(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.name)
    }
}

impl From<rmcp::model::Implementation> for Client {
    fn from(client: rmcp::model::Implementation) -> Self {
        let title = client
            .title
            .map(|title| title.trim().chars().take(TITLE_MAX).collect::<String>())
            .filter(|title| !title.is_empty());
        Self {
            name: client.name,
            title,
        }
    }
}

#[cfg(test)]
#[path = "../tests/folder/mod.rs"]
mod folder;
#[cfg(all(test, windows))]
#[path = "../../af-files/tests/common/real_links.rs"]
mod real_links;
#[cfg(test)]
#[path = "../../af-files/tests/common/tried.rs"]
mod tried;
#[cfg(test)]
mod tests {
    use super::{
        Read, Refusal, RequestId, Server, ask_once, codes, json_bytes, log, outcome_line,
        read_report, read_resolved, refusal_value, sent,
    };
    use crate::tried::tried;
    use af_api::contract::LinkedState;

    mod away;

    #[test]
    fn a_linked_file_is_read_only_inside_an_allowed_folder() {
        // Modular-files plan SF2, SF6: beside the case, inside the folder
        // allowed, it is read; outside it, or missing, it is not, and the
        // core says why.
        let root = crate::folder::Folder::new("linked");
        let allowed = root.join("allowed");
        let outside = root.join("outside");
        assert!(std::fs::create_dir_all(&allowed).is_ok());
        assert!(std::fs::create_dir_all(&outside).is_ok());
        let samples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/sacm");
        let case =
            std::fs::read_to_string(samples.join("linked-case.sacm.xmi")).unwrap_or_default();
        let steering = std::fs::read(samples.join("linked-steering.sacm.xmi")).unwrap_or_default();
        // The same module beside the case, and outside the folder allowed.
        assert!(std::fs::write(allowed.join("linked-steering.sacm.xmi"), &steering).is_ok());
        assert!(std::fs::write(outside.join("linked-absent.sacm.xmi"), &steering).is_ok());
        let case = case.replace(
            "linked-absent.sacm.xmi#",
            "../outside/linked-absent.sacm.xmi#",
        );
        let case = case.replacen(
            "<citedElement href=\"linked-steering.sacm.xmi#SG9\" />",
            "<citedElement href=\"modules/missing.sacm.xmi#SG9\" />",
            1,
        );
        assert!(std::fs::write(allowed.join("linked-case.sacm.xmi"), case).is_ok());

        let mut server = Server::new(std::slice::from_ref(&allowed), "test");
        let asked = af_agent::OpenCase {
            path: "linked-case.sacm.xmi".to_owned(),
            discard_review: None,
            language: None,
        };
        assert!(server.open_case(&asked, None, 0.0).is_ok());
        let states: Vec<(String, LinkedState, Option<String>)> = server
            .core
            .linked_files()
            .into_iter()
            .map(|file| (file.document, file.state, file.code))
            .collect();
        assert_eq!(
            states,
            [
                (
                    "linked-steering.sacm.xmi".to_owned(),
                    LinkedState::Read,
                    None
                ),
                (
                    "modules/missing.sacm.xmi".to_owned(),
                    LinkedState::Failed,
                    Some("AF-LINKED-001".to_owned())
                ),
                (
                    "../outside/linked-absent.sacm.xmi".to_owned(),
                    LinkedState::Failed,
                    Some("AF-LINKED-002".to_owned())
                ),
            ]
        );
    }

    #[test]
    fn a_call_that_panics_is_refused_and_leaves_one_line_with_its_place() {
        // ASVS V16.3.4 (#920): what a panic tells is in the call's line,
        // the one line af-mcp writes of it, in the security event log's
        // form (AF-SEC-016, as the desktop's).
        let server = std::sync::Mutex::new(Server::new(&[], "test"));
        let (answer, panicked) = ask_once(&server, |_| panic!("a command that fails"));
        let refused = answer.clone().unwrap_err();
        assert_eq!(refused.code, af_agent::codes::FAILED);
        let line = outcome_line("review_packet", &answer, panicked.as_ref(), 3);
        assert_eq!(line.code, log::codes::PANICKED);
        assert_eq!(line.tool.as_deref(), Some("review_packet"));
        assert_eq!(line.refusal.as_deref(), Some("AF-MCP-046"));
        assert_eq!(line.ms, Some(3));
        let at = line.at.clone().unwrap_or_default();
        assert!(at.starts_with("crates") && at.contains("lib.rs:"), "{at}");
        assert_eq!(line.panic.as_deref(), Some("a command that fails"));
        let text = line.text_at(std::time::SystemTime::now());
        assert_eq!(text.lines().count(), 1, "{text}");
        // A message formatted as it ran may quote the case: not kept.
        let server = std::sync::Mutex::new(Server::new(&[], "test"));
        let said = "what the case says";
        let (answer, panicked) = ask_once(&server, |_| panic!("{said}"));
        let line = outcome_line("element", &answer, panicked.as_ref(), 0);
        assert_eq!(line.panic, None);
        assert!(!line.text_at(std::time::SystemTime::now()).contains(said));
        // One outside a tool call, in the same form.
        let line = super::panic_line(&panicked.unwrap_or_default());
        assert_eq!(line.code, log::codes::PANICKED);
        assert!(line.at.is_some_and(|at| at.starts_with("crates")));
        assert_eq!((line.tool, line.panic), (None, None));
        // A call that does not panic is answered.
        let server = std::sync::Mutex::new(Server::new(&[], "test"));
        let (answer, panicked) = ask_once(&server, |_| Ok(serde_json::json!(1)));
        assert_eq!(answer.as_ref().ok(), Some(&serde_json::json!(1)));
        assert!(panicked.is_none());
        assert_eq!(
            outcome_line("status", &answer, None, 5),
            log::Line {
                tool: Some("status".to_owned()),
                ms: Some(5),
                ..log::Line::new(log::codes::CALL_ANSWERED)
            }
        );
    }

    #[test]
    fn a_tool_that_may_change_something_is_never_refused_for_its_answers_size() {
        // MC7, of every tool: told that a change was refused, an agent makes
        // it again.
        let long = serde_json::json!({ "text": "a".repeat(af_agent::ANSWER_BYTES_MAX) });
        let mut changing = 0;
        for tool in af_agent::TOOLS {
            let (result, logged) = sent(
                Ok(long.clone()),
                tool.read_only,
                &RequestId::Number(1),
                refusal_value,
            );
            let code = if tool.read_only {
                codes::ANSWER_TOO_LARGE
            } else {
                changing += 1;
                codes::DONE_NOT_SENT
            };
            assert_eq!(logged.err().map(|r| r.code), Some(code.to_owned()));
            assert_eq!(result.is_error, Some(true), "{}", tool.name);
            assert!(result.structured_content.is_none(), "{}", tool.name);
            assert!(json_bytes(&result) < 4_096, "{}", tool.name);
        }
        assert!(changing > 5, "{changing}");
    }

    #[test]
    fn a_refusal_keeps_its_code_whatever_the_length_of_the_requests_id_or_its_meaning() {
        let long = "a".repeat(2 * af_agent::ANSWER_BYTES_MAX);
        let id = RequestId::String(long.as_str().into());
        let refused = || Err(Refusal::new(codes::NO_CASE, Vec::new()));
        let told = |result: &rmcp::model::CallToolResult| {
            let content = serde_json::to_value(result).unwrap_or_default();
            let text = content["content"][0]["text"].as_str().unwrap_or_default();
            serde_json::from_str::<serde_json::Value>(text).unwrap_or_default()
        };
        // What the client gave as the id is the client's, and beside this.
        let (result, logged) = sent(refused(), true, &id, refusal_value);
        assert_eq!(told(&result)["code"], codes::NO_CASE);
        assert_eq!(
            logged.err().map(|r| r.code),
            Some(codes::NO_CASE.to_owned())
        );
        assert!(json_bytes(&result) < 4_096);
        let (result, _) = sent(Ok(serde_json::json!({})), false, &id, refusal_value);
        assert_eq!(told(&result)["code"], codes::DONE_NOT_SENT);
        assert!(json_bytes(&result) < 4_096);
        // A code no build has a use for is cut, and nothing else made of it.
        let (result, _) = sent(
            Err(Refusal::new(&long, Vec::new())),
            true,
            &RequestId::Number(1),
            refusal_value,
        );
        assert_eq!(
            told(&result),
            serde_json::json!({
                "code": format!("{}...", "a".repeat(64)), "arguments": [], "code_cut": true
            })
        );
        assert_eq!(result.is_error, Some(true));
        // The refusal made in place of an answer is held to its size as well.
        let worded = |refusal: &Refusal| {
            let mut said = refusal_value(refusal);
            said["meaning"] = serde_json::Value::String(long.clone());
            said
        };
        for (reads, code) in [
            (true, codes::ANSWER_TOO_LARGE),
            (false, codes::DONE_NOT_SENT),
        ] {
            let answer = Ok(serde_json::json!({ "text": long }));
            let (result, _) = sent(answer, reads, &RequestId::Number(1), worded);
            assert_eq!(told(&result)["code"], code);
            assert_eq!(told(&result)["meaning_left_out"], true);
            assert!(json_bytes(&result) < 4_096, "{code}");
        }
        // Just at its size without the meaning, so that the word of its being
        // left out is too much: the arguments go, and a code of 80 stays whole.
        let code = "b".repeat(80);
        let most = af_agent::ANSWER_BYTES_MAX / 4;
        let bare = json_bytes(&serde_json::json!({ "code": code, "arguments": [""] }));
        let argument = "c".repeat(most - bare);
        let refusal = Refusal::new(&code, vec![argument]);
        assert_eq!(json_bytes(&refusal_value(&refusal)), most, "setup");
        let (result, _) = sent(Err(refusal), true, &RequestId::Number(1), worded);
        assert_eq!(
            told(&result),
            serde_json::json!({
                "code": code, "arguments": [], "meaning_left_out": true, "arguments_left_out": true
            })
        );
        // A short code is never said to be cut, whatever else is long.
        let more = |refusal: &Refusal| {
            let mut said = refusal_value(refusal);
            said["more"] = serde_json::Value::String(long.clone());
            said
        };
        let refusal = Refusal::new(codes::NO_CASE, Vec::new());
        let (result, _) = sent(Err(refusal), true, &RequestId::Number(1), more);
        assert_eq!(told(&result)["code"], codes::NO_CASE);
        assert!(told(&result)["code_cut"].is_null());
    }

    #[test]
    fn after_a_call_panicked_every_call_is_refused_and_none_runs() {
        // #1144: the panic may have left the open case or review half
        // changed, so nothing acts on the server after it, a read or a
        // save, and it is not asked at all.
        let server = std::sync::Mutex::new(Server::new(&[], "test"));
        let (answer, _) = ask_once(&server, |_| panic!("a command that fails"));
        assert_eq!(answer.unwrap_err().code, af_agent::codes::FAILED);
        for tool in ["save_review", "case_overview", "status"] {
            let ran = std::cell::Cell::new(false);
            let (answer, panicked) = ask_once(&server, |_| {
                ran.set(true);
                Ok(serde_json::json!({}))
            });
            assert!(!ran.get(), "{tool} ran on the server the panic left");
            assert!(panicked.is_none(), "refused, not a panic of its own");
            let refused = answer.clone().unwrap_err();
            assert_eq!(refused.code, af_agent::codes::STOPPED);
            assert_eq!(refused.arguments, [af_agent::stopped::AF_MCP]);
            assert_eq!(
                outcome_line(tool, &answer, None, 0),
                log::Line {
                    tool: Some(tool.to_owned()),
                    refusal: Some("AF-MCP-047".to_owned()),
                    ms: Some(0),
                    ..log::Line::new(log::codes::CALL_REFUSED)
                }
            );
        }
    }

    /// The report's folder, resolved before each read and write, made a
    /// link to another computer's share, or a junction to a link to one:
    /// refused before it is followed, within 2 s (MC16, #1123). 192.0.2.0/24
    /// is kept for documentation, so a folder followed there waits for its
    /// connection to time out. In CI alone (`real_links`); `tests/away.rs` tries it
    /// everywhere.
    #[cfg(windows)]
    #[test]
    fn a_reports_folder_linked_to_another_computer_is_refused_before_it_is_followed() {
        if !crate::real_links::made_here(
            "a_reports_folder_linked_to_another_computer_is_refused_before_it_is_followed",
        ) {
            return;
        }
        let root = crate::folder::Folder::new("report-share");
        let allowed = root.join("allowed");
        let hop = root.join("hop");
        assert!(std::fs::create_dir_all(&allowed).is_ok());
        assert!(std::fs::create_dir_all(&hop).is_ok());
        let server = Server::new(std::slice::from_ref(&allowed), "test");
        // A host of its own for each way, as `tests/paths.rs` explains.
        let share = |host: u8| std::path::PathBuf::from(format!(r"\\192.0.2.{host}\share"));
        let folder = allowed.join("brake");
        let report = folder.join("prechecks.review.json");
        // What is wrong, if anything, each way told apart.
        let not_refused_at_once = || {
            let started = std::time::Instant::now();
            let refused = server.report_at(&report).err().map(|refusal| refusal.code);
            let took = started.elapsed();
            if took >= std::time::Duration::from_secs(2) {
                Some(format!("followed, {took:?}"))
            } else if refused.as_deref() == Some("AF-MCP-002") {
                None
            } else {
                Some(format!("{refused:?}"))
            }
        };
        let mut ways = Vec::new();
        if tried(
            std::os::windows::fs::symlink_dir(share(51), &folder).is_ok(),
            "a link",
        ) {
            ways.push(("a link", not_refused_at_once()));
            let _ = std::fs::remove_dir(&folder);
        }
        // The junction made to a folder first, which then becomes the
        // link: `mklink /J` looks at its target, and would connect.
        let onward = hop.join("share");
        let junction = std::fs::create_dir_all(&onward).is_ok()
            && std::process::Command::new("cmd")
                .arg("/C")
                .arg("mklink")
                .arg("/J")
                .arg(&folder)
                .arg(&onward)
                .output()
                .is_ok_and(|made| made.status.success())
            && std::fs::remove_dir(&onward).is_ok()
            && tried(
                std::os::windows::fs::symlink_dir(share(52), &onward).is_ok(),
                "a link",
            );
        if tried(junction, "a junction to a link") {
            ways.push(("a junction to a link", not_refused_at_once()));
        }
        let wrong: Vec<_> = ways.iter().filter(|(_, wrong)| wrong.is_some()).collect();
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// The case, the files it cites and pattern files are read where they
    /// were resolved: a link put there since is refused, not followed
    /// (MC16, #1123).
    #[test]
    fn a_file_resolved_is_read_where_it_is_never_through_a_link() {
        let folder = crate::folder::Folder::new("read-resolved");
        assert!(std::fs::create_dir_all(&folder).is_ok());
        let case = folder.join("brake.sacm.xmi");
        assert!(std::fs::write(&case, b"<case/>").is_ok());
        assert_eq!(read_resolved(&case, 64), Read::Bytes(b"<case/>".to_vec()));
        assert_eq!(read_resolved(&case, 3), Read::TooLarge);
        assert_eq!(
            read_resolved(&folder.join("gone.sacm.xmi"), 64),
            Read::Unreadable
        );
        let linked = folder.join("linked.sacm.xmi");
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(&case, &linked).is_ok();
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_file(&case, &linked).is_ok();
        if tried(made, "a link") {
            assert_eq!(read_resolved(&linked, 64), Read::Link);
        }
    }

    #[test]
    fn a_report_that_is_a_link_when_it_is_read_is_refused() {
        // Checked by `report_at` just before, then swapped for a link: the
        // read itself refuses it, and reads nothing through it (#693).
        let folder = crate::folder::Folder::new("read-report");
        assert!(std::fs::create_dir_all(&folder).is_ok());
        let report = folder.join("prechecks.review.json");
        assert!(matches!(read_report(&report, &report), Ok(Ok(None))));
        let elsewhere = folder.join("elsewhere.review.json");
        assert!(std::fs::write(&elsewhere, b"{}").is_ok());
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(&elsewhere, &report).is_ok();
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_file(&elsewhere, &report).is_ok();
        if tried(linked, "a link") {
            let refused = read_report(&report, &report)
                .err()
                .map(|refusal| refusal.code);
            assert_eq!(refused.as_deref(), Some("AF-MCP-002"));
        }
    }
}
