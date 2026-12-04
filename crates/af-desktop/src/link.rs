//! The desktop's side of the link to af-mcp (milestone 5, step 2; "Agents
//! over MCP on the desktop" in `ARCHITECTURE.md`, DL2, DL5 to DL17, DL19).
//!
//! The application answers af-mcp's calls on its own core, under the same
//! lock as the page's commands, so the user's edits and an agent's are
//! taken one at a time. A client reads the case only once the user lets it,
//! and files only once the user allows it (`af_agent::grants`). What is
//! open and saved is the user's: an agent cannot open, list or save
//! (AF-MCP-013). What changed is queued as events for the page.

use std::sync::{Arc, Mutex, PoisonError};

use af_agent::grants::{Grants, Need};
use af_agent::{
    Call as Tool, InApplication, OutcomeAnswer, Refusal, Request, Status, codes, modes,
};
use af_api::AgentContext;
use af_api::contract::{AgentAsk, AgentClient, AgentFiled, AgentNeed, AgentRequest, Agents};
use af_link::{Call, Reply};

use crate::Desktop;

/// The event that says the agents changed: a question asked, a request
/// answered (DL10). The page asks for them again.
pub const AGENTS_CHANGED: &str = "af-agents-changed";
/// The event that says an agent filed in the review (DL8), with what.
pub const REVIEW_CHANGED: &str = "af-review-changed";

/// What the page is to be told, once the lock is let go.
#[derive(Clone, Debug, PartialEq)]
pub enum AgentEvent {
    Changed,
    Filed(AgentFiled),
}

/// The agents' side of the desktop: the setting, the link, the grants.
#[derive(Default)]
pub struct AgentLink {
    on: bool,
    server: Option<af_link::Server>,
    failed: Option<String>,
    grants: Grants,
    events: Vec<AgentEvent>,
    /// Each client's title, by its name, as it last gave one: what the
    /// page shows it as. Grants are kept by the name.
    titles: std::collections::BTreeMap<String, String>,
    /// The user's active review request and the node selected, as the page
    /// told them (DL16): what `review_request` answers.
    held: InApplication,
}

impl Desktop {
    /// The answer to af-mcp's `call` over the link, the application being
    /// the instance `instance` (MF13). The call is read strictly, as on a
    /// file (MF9), checked against what the user granted, answered on the
    /// case open, and recorded (DL10).
    pub fn link_reply(&mut self, instance: &str, call: Call) -> Reply {
        let client = call.client.clone().unwrap_or_default();
        if let Some(title) = call.title.clone().filter(|title| !title.is_empty()) {
            self.agents.titles.insert(client.clone(), title);
        }
        // A grant **Once** is for a session: a call that names none is not
        // one of af-mcp's.
        let answered = match (
            call.session
                .as_deref()
                .filter(|session| !session.is_empty()),
            af_agent::call(&call.tool, call.arguments.as_ref()),
        ) {
            (None, _) => Err(Refusal::new(codes::ARGUMENT, vec!["session".to_owned()])),
            (Some(_), Ok(read)) => self.answer_agent(instance, read, &call),
            (Some(_), Err(refusal)) => Err(refusal),
        };
        // What the user is shown of a client's requests (DL10): not its
        // polls of `status` and `outcome`, which would crowd out the rest.
        if !matches!(call.tool.as_str(), "status" | "outcome") {
            self.agents.grants.record(
                &client,
                &call.tool,
                call.at,
                answered.as_ref().err().map(|refusal| refusal.code.as_str()),
            );
            self.agents.events.push(AgentEvent::Changed);
        }
        match answered {
            Ok(answer) => Reply::Answer { answer },
            Err(refusal) => refused(refusal),
        }
    }

    fn answer_agent(
        &mut self,
        instance: &str,
        read: Tool,
        call: &Call,
    ) -> Result<serde_json::Value, Refusal> {
        let client = call.client.clone().unwrap_or_default();
        let session = call.session.clone().unwrap_or_default();
        match read {
            // Before reading is granted, never the case's name (DL6).
            Tool::Status => {
                let reads = self.agents.grants.reads(&client, &session);
                json(&Status {
                    mode: modes::APPLICATION.to_owned(),
                    case: self.case_name().filter(|_| reads),
                    case_open: self.core.is_open(),
                    sccg_version: af_sccg::built_in()
                        .map(|catalogue| catalogue.sccg_version.clone())
                        .unwrap_or_default(),
                    server_version: env!("CARGO_PKG_VERSION").to_owned(),
                    allowed_folders: 0,
                    applications: 1,
                    waiting: false,
                })
            }
            Tool::Outcome(asked) => {
                let outcome = self
                    .agents
                    .grants
                    .outcome(&asked.request, &client, &session)?;
                json(&OutcomeAnswer {
                    request: asked.request,
                    outcome,
                })
            }
            Tool::Cases | Tool::OpenCase(_) | Tool::SaveReview => {
                Err(Refusal::new(codes::APPLICATION_DECIDES, Vec::new()))
            }
            // What the user asked to be reviewed, and the selection: of the
            // case, so under the read grant (DL6, DL16).
            Tool::ReviewRequest(which) => {
                self.granted(&client, &session, false)?;
                let held = self.agents.held.clone();
                self.ask_core(instance, Request::ReviewRequest(held, which), call)
            }
            // A preview is a read: it files nothing, and the page is told
            // nothing.
            Tool::Propose(asked) => {
                let preview = asked.preview == Some(true);
                self.granted(&client, &session, !preview)?;
                let answer = self.ask_core(instance, Request::Propose(asked), call)?;
                if !preview {
                    self.filed(&shown(call), "proposal", &answer, None);
                }
                Ok(answer)
            }
            Tool::Ask(request) => {
                let filing = match &request {
                    Request::FileFinding(asked) => Some(("finding", packet_node(&asked.packet))),
                    Request::MarkNothingFound(asked) => Some(("mark", packet_node(&asked.packet))),
                    _ => None,
                };
                // The catalogue needs no grant (DL6); every case tool does.
                if !matches!(request, Request::Guidelines(_)) {
                    self.granted(&client, &session, filing.is_some())?;
                }
                let answer = self.ask_core(instance, request, call)?;
                if let Some((kind, node)) = filing {
                    self.filed(&shown(call), kind, &answer, node);
                }
                Ok(answer)
            }
        }
    }

    /// Whether `client`, in `session`, may read the case, and file when
    /// `files`: a question made of what is not granted yet is told to the
    /// page (DL6, DL7).
    fn granted(&mut self, client: &str, session: &str, files: bool) -> Result<(), Refusal> {
        // Nothing open: nothing to ask about.
        if !self.core.is_open() {
            return Err(Refusal::new(codes::NO_CASE, Vec::new()));
        }
        let asked = self.agents.grants.waiting().count();
        let checked = self
            .agents
            .grants
            .check(client, session, Need::Read)
            .and_then(|()| {
                if files {
                    self.agents.grants.check(client, session, Need::File)
                } else {
                    Ok(())
                }
            });
        if self.agents.grants.waiting().count() != asked {
            self.agents.events.push(AgentEvent::Changed);
        }
        checked
    }

    fn ask_core(
        &mut self,
        instance: &str,
        request: Request,
        call: &Call,
    ) -> Result<serde_json::Value, Refusal> {
        let case = self.case_name().unwrap_or_default();
        // What is filed is stamped as people are shown the client.
        let shown = shown(call);
        let context = AgentContext {
            answerer: instance,
            case: &case,
            client: call.client.is_some().then_some(shown.as_str()),
            at: call.at,
            mode: modes::APPLICATION,
        };
        self.core
            .answer(request, context)
            .map(|answer| answer.to_value())
    }

    /// Tells the page what `client` filed (DL8).
    fn filed(
        &mut self,
        client: &str,
        kind: &str,
        answer: &serde_json::Value,
        node: Option<String>,
    ) {
        let id = answer
            .get("finding")
            .or_else(|| answer.get("proposal"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        self.agents.events.push(AgentEvent::Filed(AgentFiled {
            client: client.to_owned(),
            kind: kind.to_owned(),
            id,
            node,
        }));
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
        self.agents.grants.case_changed();
        self.agents.held = InApplication::default();
        self.agents.events.push(AgentEvent::Changed);
    }

    /// The user's active review request and the node selected now, as the
    /// page holds them (DL16): what an agent's `review_request` is
    /// answered from. Each replaces what was told before.
    pub fn tell_agents(
        &mut self,
        asked: Option<&af_api::contract::ReviewAsk>,
        selected: Option<String>,
    ) {
        self.agents.held = InApplication {
            asked: asked.map(af_agent::AskedReview::from),
            selected,
        };
    }

    /// The agents as the page shows them (DL5, DL10).
    pub fn agents(&self) -> Agents {
        let grants = &self.agents.grants;
        Agents {
            on: self.agents.on,
            listening: self.agents.server.is_some(),
            failed: self.agents.failed.clone(),
            asks: grants
                .waiting()
                .map(|ask| AgentAsk {
                    id: ask.id.clone(),
                    client: ask.client.clone(),
                    title: self.agents.titles.get(&ask.client).cloned(),
                    need: match ask.need {
                        Need::Read => AgentNeed::Read,
                        Need::File => AgentNeed::File,
                    },
                })
                .collect(),
            clients: grants
                .clients()
                .map(|(name, log)| {
                    let (reads, files) = grants.granted(name);
                    AgentClient {
                        name: name.to_owned(),
                        title: self.agents.titles.get(name).cloned(),
                        reads,
                        files,
                        requests: log
                            .iter()
                            .map(|logged| AgentRequest {
                                tool: logged.tool.clone(),
                                at: logged.at,
                                code: logged.code.clone(),
                            })
                            .collect(),
                    }
                })
                .collect(),
            always: grants.always().map(str::to_owned).collect(),
        }
    }

    /// The user's answer to the question `id` (DL6, DL7).
    ///
    /// # Errors
    ///
    /// AF-MCP-011 for a question there is not, or answered already.
    pub fn answer_ask(
        &mut self,
        id: &str,
        answer: af_agent::grants::Answer,
    ) -> Result<(), Refusal> {
        self.agents.grants.answer(id, answer)?;
        self.agents.events.push(AgentEvent::Changed);
        Ok(())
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
        self.agents.grants.set_always(always);
        self.agents.on = on;
        if on {
            if self.agents.server.is_none() {
                match start() {
                    Ok(server) => {
                        self.agents.server = Some(server);
                        self.agents.failed = None;
                    }
                    Err(_) => self.agents.failed = Some("link-failed".to_owned()),
                }
            }
        } else {
            self.agents.server = None;
            self.agents.failed = None;
            self.agents.grants.case_changed();
        }
        self.agents.events.push(AgentEvent::Changed);
    }

    /// What the page is to be told, taken.
    pub fn take_agent_events(&mut self) -> Vec<AgentEvent> {
        std::mem::take(&mut self.agents.events)
    }
}

/// The client of `call` as people are shown it: its title, else its name.
fn shown(call: &Call) -> String {
    call.title
        .clone()
        .filter(|title| !title.is_empty())
        .or_else(|| call.client.clone())
        .unwrap_or_default()
}

/// `value` as an answer's JSON.
fn json(value: &impl serde::Serialize) -> Result<serde_json::Value, Refusal> {
    serde_json::to_value(value).map_err(|_| Refusal::new(codes::ARGUMENT, Vec::new()))
}

/// The node a packet reference names (MF7), for what the page says.
fn packet_node(packet: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(packet)
        .ok()?
        .get("node")?
        .as_str()
        .map(str::to_owned)
}

fn refused(refusal: Refusal) -> Reply {
    Reply::Refused {
        code: refusal.code,
        arguments: refusal.arguments,
    }
}

/// What answers af-mcp's calls in the running application (DL2, DL12): the
/// desktop the window's commands share, under its lock; then the page is
/// told what changed. Started by the Agents (MCP) setting, and stopped by
/// dropping the server.
pub fn handler(app: tauri::AppHandle) -> af_link::Handler {
    use tauri::Manager as _;
    Arc::new(move |instance: &str, call: Call| {
        let (reply, events) = {
            let state = app.state::<Mutex<Desktop>>();
            let mut desktop = state.lock().unwrap_or_else(PoisonError::into_inner);
            let reply = desktop.link_reply(instance, call);
            (reply, desktop.take_agent_events())
        };
        emit(&app, events);
        reply
    })
}

/// Tells the page what changed: once that the agents did, and each filing.
pub fn emit(app: &tauri::AppHandle, events: Vec<AgentEvent>) {
    use tauri::Emitter as _;
    if events.contains(&AgentEvent::Changed) {
        let _ = app.emit(AGENTS_CHANGED, ());
    }
    for event in events {
        if let AgentEvent::Filed(filed) = event {
            let _ = app.emit(REVIEW_CHANGED, filed);
        }
    }
}
