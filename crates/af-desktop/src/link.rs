//! The desktop's side of the link to af-mcp (milestone 5, step 2; "Agents
//! over MCP on the desktop" in `ARCHITECTURE.md`, DL2, DL5 to DL17, DL19).
//!
//! The application answers af-mcp's calls on its own core, under the same
//! lock as the page's commands, so the user's edits and an agent's are
//! taken one at a time. A client reads the case only once the user lets it,
//! and files only once the user allows it (`af_agent::grants`). What is
//! open is the user's: an agent cannot open or list (AF-MCP-013). It saves
//! what the user accepted, as File ▸ Save does with no dialog, once the user
//! allows it (SG6, SG7 of the agent save plan; [`Desktop::agent_save`]).
//! It gives af-mcp the folder of the case's file for a file the case cites,
//! once the user allows reading those (#1025): af-mcp reads it, only inside
//! the folders it was allowed. What changed is queued as events for the
//! page.

use std::sync::{Arc, Mutex};

pub use af_api::agents::AgentEvent;
use af_api::agents::{AgentSide, Replying};
use af_api::contract::Agents;
use af_link::{Call, Reply};

use crate::Desktop;
use crate::security_log::{self, Entry, SecurityLog};

/// The event that says the agents changed: a question asked, a request
/// answered (DL10). The page asks for them again.
pub const AGENTS_CHANGED: &str = "af-agents-changed";
/// The event that says an agent filed in the review (DL8), with what.
pub const REVIEW_CHANGED: &str = "af-review-changed";
/// The event that says an agent's `save` wrote the case or its review
/// (SG6), with what: the page reads the save state again and says so.
pub const AGENT_SAVED: &str = "af-agent-saved";

/// The agents' side of the desktop: the setting, the link, and what the
/// user let agents do (`af_api::agents`, as the web page's).
#[derive(Default)]
pub struct AgentLink {
    on: bool,
    server: Option<af_link::Server>,
    failed: Option<String>,
    side: AgentSide,
}

impl AgentLink {
    /// Agents off, nothing granted; the desktop writes the files of an
    /// agent's `save` (SG6).
    #[must_use]
    pub fn new() -> Self {
        let mut side = AgentSide::default();
        side.set_writes_files(true);
        Self {
            side,
            ..Self::default()
        }
    }

    /// Whether the link that listens now is the one of `instance`, and not
    /// one stopped since.
    fn listens_as(&self, instance: &str) -> bool {
        self.server
            .as_ref()
            .is_some_and(|server| server.record().instance == instance)
    }
}

impl Desktop {
    /// The answer to af-mcp's `call` over the link, the application being
    /// the instance `instance` (MF13): `af_api::agents` answers it on the
    /// case open, as the web page does.
    pub fn link_reply(&mut self, instance: &str, call: Call) -> Reply {
        let case = self.case_name();
        // A filing or a save, allowed or refused, is a security event (SD13).
        let filing = security_log::files(&call).then(|| call.clone());
        let saving = security_log::saves(&call).then(|| call.clone());
        // So is a cited file's location given to af-mcp, or refused (#1025).
        let citing = security_log::reads_cited(&call).then(|| call.clone());
        let mut wrote = None;
        // Off, nothing is answered or asked, as in the browser (DL5): a
        // call that waited for the application's lock as the user turned
        // Agents (MCP) off, and perhaps on again. Its link has stopped, and
        // closes on it (#1737).
        let reply = if self.agents.listens_as(instance) {
            match self
                .agents
                .side
                .reply_or_save(&mut self.core, case.as_deref(), instance, call)
            {
                Replying::Reply(reply) => reply,
                // Allowed (#1025): the location, with the folder of the
                // case's file, which af-mcp reads inside its own allowed
                // folders. A case with no file has none.
                Replying::Cited(asked) => {
                    let folder = self
                        .file
                        .as_ref()
                        .and_then(|file| file.path.parent())
                        // Absolute: af-mcp is another process, in another
                        // working folder, so a path as typed on the command
                        // line would name another folder there.
                        .and_then(|folder| {
                            let folder = if folder.as_os_str().is_empty() {
                                std::path::Path::new(".")
                            } else {
                                folder
                            };
                            std::path::absolute(folder).ok()
                        })
                        .map(|folder| folder.to_string_lossy().into_owned());
                    self.agents.side.cited(&self.core, asked, folder)
                }
                // Allowed: written here, under the page's lock (DL12).
                Replying::Save(asked) => {
                    let written = self.agent_save(asked.review_only);
                    wrote = Some(written.clone());
                    self.agents.side.saved(&self.core, asked, written)
                }
            }
        } else {
            Reply::Refused {
                code: af_agent::codes::LINK_CLOSED.to_owned(),
                arguments: Vec::new(),
            }
        };
        if let Some(call) = filing {
            self.security.record(Entry::filing(&call, &reply));
        }
        if let Some(entry) = saving.and_then(|call| Entry::saving(&call, wrote.as_ref(), &reply)) {
            self.security.record(entry);
        }
        if let Some(call) = citing {
            self.security.record(Entry::cited(&call, &reply));
        }
        reply
    }

    /// The security event log (SD13): kept in `folder` from now on.
    pub fn keep_security_log_in(&self, folder: std::path::PathBuf) {
        self.security.keep_in(folder);
    }

    /// The security event log, as the link's threads share it.
    #[must_use]
    pub fn security_log(&self) -> SecurityLog {
        self.security.clone()
    }

    /// The open case's file name, as an answer names it.
    pub(crate) fn case_name(&self) -> Option<String> {
        self.file
            .as_ref()
            .map(|file| crate::file_name(&file.path))
            .or_else(|| self.unplaced_name.clone())
            .or_else(|| self.initial.as_ref().map(|opened| opened.name.clone()))
    }

    /// The case open changed: what was granted for it goes (DL6), and so
    /// do the review request and the selection made on it (DL16).
    pub(crate) fn agents_case_changed(&mut self) {
        self.agents.side.case_changed();
    }

    /// The user's active review request and the node selected now, as the
    /// page holds them (DL16): what an agent's `review_request` is
    /// answered from. Each replaces what was told before.
    pub fn tell_agents(
        &mut self,
        asked: Option<&af_api::contract::ReviewAsk>,
        selected: Option<String>,
    ) {
        self.agents.side.tell(asked, selected);
    }

    /// The patterns of the library the page shows, with their texts, as it
    /// read them (TP15, #900): what an agent's `patterns` and `pattern`
    /// read over the link. Each replaces what was told before. No path:
    /// the core keys them by where they come from and their names.
    pub fn tell_agents_patterns(&mut self, patterns: Vec<af_api::contract::LibraryPattern>) {
        self.core.set_pattern_library(patterns);
    }

    /// The agents as the page shows them (DL5, DL10).
    pub fn agents(&self) -> Agents {
        self.agents.side.agents(
            self.agents.on,
            self.agents.server.is_some(),
            self.agents.failed.clone(),
        )
    }

    /// The user's answer to the question `id` (DL6, DL7), with `library`
    /// whether they included their pattern library (TP15, #900).
    ///
    /// # Errors
    ///
    /// AF-MCP-011 for a question there is not, or answered already.
    pub fn answer_ask(
        &mut self,
        id: &str,
        answer: af_agent::grants::Answer,
        library: bool,
    ) -> Result<(), af_agent::Refusal> {
        for ask in self.agents.side.answer_ask(id, answer, library)? {
            for entry in Entry::grant(&ask, answer, library) {
                self.security.record(entry);
            }
        }
        Ok(())
    }

    /// When an agent may challenge (CR11 of the challenge round), as the
    /// page keeps it per user with the Agents (MCP) dialog's setting (DL14):
    /// held by the core that answers af-mcp.
    pub fn set_agent_challenges(&mut self, setting: af_agent::ChallengeSetting) {
        self.core.set_agent_challenges(setting);
    }

    /// How many findings an agent files on the case before the
    /// user is asked whether it may file more (ASVS V2.4.1, #1151), as the
    /// page keeps it with the Agents (MCP) dialog's setting.
    /// A question it answered, a client's count below the cap raised, is
    /// logged as a grant (SD13), and the page told (`take_agent_events`).
    pub fn set_agent_findings_cap(&mut self, cap: u32) {
        for ask in self.agents.side.set_findings_cap(cap) {
            for entry in Entry::grant_by_cap(&ask) {
                self.security.record(entry);
            }
        }
    }

    /// The user stopped sharing their pattern library with `client`
    /// (TP15, #900): reading the case stays.
    pub fn withdraw_agent_library(&mut self, client: &str) {
        if self.agents.side.withdraw_library(client) {
            self.security.record(Entry::library_withdrawn(client));
        }
    }

    /// The user withdrew **Always for this client** from `client` (#1280),
    /// on or off: it is asked at its next filing.
    pub fn withdraw_agent_always(&mut self, client: &str) {
        if self.agents.side.withdraw_always(client) {
            self.security.record(Entry::always_withdrawn(client));
        }
    }

    /// Agents (MCP) set on or off (DL5), with `always` the clients the
    /// user always allows to file, as the page keeps them. On, the link is
    /// started with `start` if it is not listening; off, it stops, its
    /// record goes, and what was granted goes with it.
    pub fn set_agents(
        &mut self,
        on: bool,
        always: Vec<String>,
        start: impl FnOnce() -> std::io::Result<af_link::Server>,
    ) {
        for client in self.agents.side.set_always(always) {
            self.security.record(Entry::always_withdrawn(&client));
        }
        self.agents.on = on;
        if on {
            if self.agents.server.is_none() {
                match start() {
                    Ok(server) => {
                        self.agents.server = Some(server);
                        self.agents.failed = None;
                        // Logged once the link listens (SD13).
                        self.security
                            .record(Entry::new(security_log::codes::AGENTS_ON));
                    }
                    // Why, as a code the page turns into a sentence:
                    // no place for the socket has its own (#1204).
                    Err(error) => {
                        self.agents.failed = Some(af_link::failure_code(&error).to_owned());
                    }
                }
            }
        } else {
            if self.agents.server.is_some() {
                self.security
                    .record(Entry::new(security_log::codes::AGENTS_OFF));
            }
            self.agents.server = None;
            self.agents.failed = None;
            self.agents.side.turned_off();
        }
        self.agents.side.changed();
    }

    /// af-mcp's session `session` ended, as the link of `instance` heard
    /// (#1761): what it asked and the user has not answered is withdrawn, and
    /// what was allowed it alone ends (#1815), unless that link was stopped since, as the session may have asked over
    /// the one that listens now.
    pub fn agent_session_ended(&mut self, instance: &str, session: &str) {
        if self.agents.listens_as(instance) {
            self.agents.side.session_ended(session);
        }
    }

    /// What the page is to be told, taken.
    pub fn take_agent_events(&mut self) -> Vec<AgentEvent> {
        self.agents.side.take_events()
    }
}

/// What answers af-mcp's calls in the running application (DL2, DL12): the
/// desktop the window's commands share, under its lock; then the page is
/// told what changed. Started by the Agents (MCP) setting, and stopped by
/// dropping the server.
pub fn handler(app: tauri::AppHandle) -> af_link::Handler {
    use tauri::Manager as _;
    Arc::new(move |instance: &str, call: Call| {
        let (reply, events) = reply(&app.state::<Mutex<Desktop>>(), instance, call);
        emit(&app, events);
        reply
    })
}

/// What hears that af-mcp's session ended, in the running application
/// (#1761): its questions are withdrawn, and the page told. Once the lock
/// is poisoned nothing is asked any more, and nothing is done.
pub fn ended(app: tauri::AppHandle) -> af_link::Ended {
    use tauri::Manager as _;
    Arc::new(move |instance: &str, session: &str| {
        let events = match app.state::<Mutex<Desktop>>().lock() {
            Ok(mut desktop) => {
                desktop.agent_session_ended(instance, session);
                desktop.take_agent_events()
            }
            Err(_) => return,
        };
        emit(&app, events);
    })
}

/// af-mcp's `call` answered by the desktop under `state`, the lock the
/// page's commands take, and what the page is to be told of it. Once a
/// panic has poisoned the lock, in a page command or an agent's call, the
/// core may be half changed: the page refuses its commands
/// (`core-poisoned`), and every agent's call is refused with AF-MCP-047,
/// reads as well as `save`, so that nothing acts on that core or reads it
/// as if it were sound, until the application is started again (#1144).
/// The log is the desktop's own, which a panic leaves whole.
pub fn reply(state: &Mutex<Desktop>, instance: &str, call: Call) -> (Reply, Vec<AgentEvent>) {
    reply_with(state, call, |desktop, call| {
        desktop.link_reply(instance, call)
    })
}

/// [`reply`] with `answer` in place of [`Desktop::link_reply`], for the
/// tests to make a call panic.
pub fn reply_with(
    state: &Mutex<Desktop>,
    call: Call,
    answer: impl FnOnce(&mut Desktop, Call) -> Reply,
) -> (Reply, Vec<AgentEvent>) {
    let log = match state.lock() {
        Ok(desktop) => desktop.security_log(),
        Err(poisoned) => {
            let log = poisoned.into_inner().security_log();
            return (stopped(&log, &call), Vec::new());
        }
    };
    // The lock is taken inside the catch, so that a panic poisons it.
    answered(&log, call, |call| match state.lock() {
        Ok(mut desktop) => {
            let reply = answer(&mut desktop, call);
            (reply, desktop.take_agent_events())
        }
        Err(_) => (stopped(&log, &call), Vec::new()),
    })
}

/// `call` refused with AF-MCP-047 on a core a panic may have left half
/// changed (#1144), and, as when the core refuses it, a filing, a save or a
/// cited file's location refused is written to `log` (SD13, #1025).
fn stopped(log: &SecurityLog, call: &Call) -> Reply {
    let reply = Reply::Refused {
        code: af_agent::codes::STOPPED.to_owned(),
        arguments: vec![af_agent::stopped::APPLICATION.to_owned()],
    };
    if security_log::files(call) {
        log.record(Entry::filing(call, &reply));
    }
    if security_log::saves(call)
        && let Some(entry) = Entry::saving(call, None, &reply)
    {
        log.record(entry);
    }
    if security_log::reads_cited(call) {
        log.record(Entry::cited(call, &reply));
    }
    reply
}

/// What `answer` makes of `call`. Should it panic, the call is refused with
/// AF-MCP-046 and written to `log` by its client, session and tool, where
/// the panic began and its message when it is fixed text (AF-SEC-016,
/// V16.3.4), and the connection's thread, which a panic used to end, goes
/// on to the next call. What events the call queued before it panicked
/// stay with the desktop, which is told nothing more: the panic poisoned
/// its lock, and `reply` refuses every call after it (#1144).
pub fn answered(
    log: &SecurityLog,
    call: Call,
    answer: impl FnOnce(Call) -> (Reply, Vec<AgentEvent>),
) -> (Reply, Vec<AgentEvent>) {
    let (client, session, tool) = (call.client.clone(), call.session.clone(), call.tool.clone());
    match af_link::panics::catch(|| answer(call)) {
        Ok(answered) => answered,
        Err(caught) => {
            log.record(Entry::call_panicked(client, session, tool, &caught));
            let reply = Reply::Refused {
                code: af_agent::codes::FAILED.to_owned(),
                arguments: Vec::new(),
            };
            (reply, Vec::new())
        }
    }
}

/// Tells the page what changed: once that the agents did, and each filing.
pub fn emit(app: &tauri::AppHandle, events: Vec<AgentEvent>) {
    use tauri::Emitter as _;
    if events.contains(&AgentEvent::Changed) {
        let _ = app.emit(AGENTS_CHANGED, ());
    }
    for event in events {
        match event {
            AgentEvent::Filed(filed) => {
                let _ = app.emit(REVIEW_CHANGED, filed);
            }
            AgentEvent::Saved(saved) => {
                let _ = app.emit(AGENT_SAVED, saved);
            }
            AgentEvent::Changed => {}
        }
    }
}
