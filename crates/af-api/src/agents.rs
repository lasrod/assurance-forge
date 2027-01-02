//! The application's side of the link to agents (milestone 5, steps 2 and
//! 3; "Agents over MCP on the desktop" and "The web link" in
//! `ARCHITECTURE.md`, DL2, DL5 to DL17, DL19, WL1).
//!
//! An application answers af-mcp's calls on its own core: the desktop
//! under the same lock as the page's commands, the web page in the core's
//! worker, between the page's calls. Both hand each call to an
//! [`AgentSide`], so the grants, what is refused and what the page is told
//! are one code in both shells. A client reads the case only once the user
//! lets it, and files only once the user allows it (`af_agent::grants`).
//! What is open is the user's: an agent cannot open or list (AF-MCP-013).
//! It saves what the user accepted only once the user allows it, and only
//! in a shell that writes files (SG6 to SG8 of the agent save plan): the
//! desktop writes them ([`AgentSide::reply_or_save`], then
//! [`AgentSide::saved`]); the browser refuses (AF-MCP-035). It reads a
//! file the case cites only once the user allows it, and only in a shell
//! that reaches the user's files (#1025): the desktop gives the case's
//! folder ([`AgentSide::cited`]) and af-mcp reads the file inside its
//! allowed folders; the browser refuses (AF-MCP-037). Pure: the shell
//! gives the case's name and the instance answering, carries the messages
//! and tells the page.

pub use af_agent::Refusal;
use af_agent::grants::{Grants, Need};
pub use af_agent::link::{Call, MALFORMED, Reply};
use af_agent::{Call as Tool, InApplication, OutcomeAnswer, Request, Status, codes, modes};

use crate::contract::{
    AgentAsk, AgentClient, AgentFiled, AgentNeed, AgentRequest, AgentSaved, Agents, FileReading,
    ReviewActivity,
};
use crate::{AgentContext, Core};

/// What the page is to be told, once the call is answered.
#[derive(Clone, Debug, PartialEq)]
pub enum AgentEvent {
    /// The agents changed: a question asked, a request listed (DL10). The
    /// page reads them again.
    Changed,
    /// An agent filed in the review (DL8).
    Filed(AgentFiled),
    /// An agent's `save` wrote the case or its review (SG6).
    Saved(AgentSaved),
}

/// A `save` the user allowed (SG6, SG7), for the shell to write: the
/// desktop, as File ▸ Save does, with no dialog. Answered with
/// [`AgentSide::saved`].
#[derive(Clone, Debug, PartialEq)]
pub struct SaveAsked {
    /// The client as people are shown it: its title, else its name.
    pub client: String,
    /// `save_review` over the link: the review alone (SG8).
    pub review_only: bool,
    call: Call,
    /// The case's name and the instance answering, as `reply_or_save` was
    /// given them: what `save_review`'s answer names the case by (MF13).
    case: Option<String>,
    instance: String,
}

/// What a shell's save of a [`SaveAsked`] wrote, each by its file name,
/// and the refusal that stopped it, if one did: the case may be written
/// and the review refused after it, as File ▸ Save leaves it (SG5).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveWritten {
    pub case: Option<String>,
    pub review: Option<String>,
    pub refused: Option<Refusal>,
}

/// A `cited_file` the user allowed (#1025): the location the case cites,
/// for the shell to give the case's folder with ([`AgentSide::cited`]).
/// af-mcp reads the file, inside the folders it was allowed.
#[derive(Clone, Debug, PartialEq)]
pub struct CitedAsked {
    pub located: af_agent::CitedLocation,
    call: Call,
}

/// [`AgentSide::reply_or_save`]'s answer: the reply, a save to write, or a
/// cited file's location to give the case's folder with.
#[derive(Clone, Debug, PartialEq)]
pub enum Replying {
    Reply(Reply),
    Save(SaveAsked),
    Cited(CitedAsked),
}

/// What the user let agents do, and what they asked: the grants, each
/// client's title, the review request and selection the page told, and the
/// events the page has not been told yet.
#[derive(Default)]
pub struct AgentSide {
    grants: Grants,
    events: Vec<AgentEvent>,
    /// Each client's title, by its name, as it last gave one: what the
    /// page shows it as. Grants are kept by the name.
    titles: std::collections::BTreeMap<String, String>,
    /// The title each session with a question waiting gave, by its client's
    /// name and its own, and the session's that called last: a question is
    /// shown with its own session's, as another of the same name may give
    /// another while it waits (#1815).
    asking: std::collections::BTreeMap<(String, String), String>,
    /// The user's active review request and the node selected, as the page
    /// told them (DL16): what `review_request` answers.
    held: InApplication,
    /// What agents did on that request, once one called for it (step 2 of
    /// `docs/roadmap/review-progress.md`).
    activity: Option<Activity>,
    /// Whether the shell has the user's files: it writes them for an
    /// agent's `save`, and gives the case's folder for `cited_file` (the
    /// desktop); the browser does neither (AF-MCP-035, AF-MCP-037).
    writes_files: bool,
}

/// What agents did on the active review request, as [`ReviewActivity`]
/// gives it, with the request's time: a request asked again has the same
/// id only after a report was opened in place of the review.
struct Activity {
    request: String,
    asked: u64,
    client: String,
    picked_up: f64,
    last: f64,
    node: Option<String>,
    reading: Option<FileReading>,
    /// The request's nodes agents are on, in the order they came to them,
    /// each with the session that is (#2040).
    on: Vec<(String, String)>,
}

impl Activity {
    /// `session` is on `nodes` of the request: it was given their packets,
    /// read a file for them, or filed on them.
    fn came_to(&mut self, session: &str, nodes: Vec<String>) {
        for node in nodes {
            let each = (node, session.to_owned());
            if !self.on.contains(&each) {
                self.on.push(each);
            }
        }
    }

    /// `session` ended, and is on none of them. The last node named goes
    /// with it, unless another session is on that one.
    fn left(&mut self, session: &str) {
        let on = |on: &[(String, String)], node: &Option<String>| {
            on.iter().any(|(each, _)| Some(each) == node.as_ref())
        };
        let was = on(&self.on, &self.node);
        self.on.retain(|(_, each)| each != session);
        if was && !on(&self.on, &self.node) {
            self.node = None;
            self.reading = None;
        }
    }
}

impl AgentSide {
    /// The answer to af-mcp's `call`, the application being the instance
    /// `instance` (MF13), on `core` with the case named `case`. The call is
    /// read strictly, as on a file (MF9), checked against what the user
    /// granted, answered on the case open, and recorded (DL10).
    pub fn reply(
        &mut self,
        core: &mut Core,
        case: Option<&str>,
        instance: &str,
        call: Call,
    ) -> Reply {
        match self.reply_or_save(core, case, instance, call) {
            Replying::Reply(reply) => reply,
            // Handed only to a shell that has files (the browser's call is
            // refused before, AF-MCP-037): one that answers here gives the
            // location back with no folder, so a relative one names nothing
            // and af-mcp still reads only inside its own folders. Never the
            // browser's refusal, recorded in the desktop.
            Replying::Cited(asked) => self.cited(core, asked, None),
            // Only a shell that writes files is handed a save to write.
            Replying::Save(asked) => self.saved(
                core,
                asked,
                SaveWritten {
                    refused: Some(Refusal::new(codes::BROWSER_CANNOT_SAVE, Vec::new())),
                    ..SaveWritten::default()
                },
            ),
        }
    }

    /// The shell has the user's files (the desktop): it writes them for an
    /// agent's `save` (SG6) and gives the case's folder for `cited_file`
    /// (#1025); without, both are refused (AF-MCP-035, AF-MCP-037, the
    /// browser), asking nothing.
    pub fn set_writes_files(&mut self, writes: bool) {
        self.writes_files = writes;
    }

    /// [`AgentSide::reply`], or, for a `save` (or `save_review` over the
    /// link, SG8) the user has allowed, the save for the shell to write and
    /// answer with [`AgentSide::saved`].
    pub fn reply_or_save(
        &mut self,
        core: &mut Core,
        case: Option<&str>,
        instance: &str,
        call: Call,
    ) -> Replying {
        let (client, session) = self.caller(&call);
        let answered = match (session, af_agent::call(&call.tool, call.arguments.as_ref())) {
            (None, _) => Err(Refusal::new(codes::ARGUMENT, vec!["session".to_owned()])),
            (Some(session), Ok(Tool::Save | Tool::SaveReview)) => {
                // The browser cannot save for an agent (question 4), so it
                // asks the user nothing.
                if !self.writes_files {
                    Err(Refusal::new(codes::BROWSER_CANNOT_SAVE, Vec::new()))
                } else {
                    match self.granted_need(core, &client, &session, Need::Save) {
                        Ok(()) => {
                            return Replying::Save(SaveAsked {
                                client: shown(&call),
                                review_only: call.tool == "save_review",
                                call,
                                case: case.map(str::to_owned),
                                instance: instance.to_owned(),
                            });
                        }
                        Err(refusal) => Err(refusal),
                    }
                }
            }
            (Some(session), Ok(Tool::CitedFile(asked))) => {
                // The browser cannot reach the user's files (#1025): it asks
                // the user nothing.
                if !self.writes_files {
                    Err(Refusal::new(codes::BROWSER_CANNOT_READ_FILES, Vec::new()))
                } else {
                    // Read first, then the location, then the files: a node
                    // that cites no file on this computer asks nothing more.
                    match self
                        .granted_need(core, &client, &session, Need::Read)
                        .and_then(|()| {
                            answer_core(core, case, instance, Request::CitedFile(asked), &call)
                        })
                        .and_then(|answered| match answered {
                            af_agent::Answer::Cited(located) => Ok(located),
                            _ => Err(Refusal::new(codes::NO_CASE, Vec::new())),
                        })
                        .and_then(|located| {
                            self.granted_need(core, &client, &session, Need::CitedFiles)
                                .map(|()| located)
                        }) {
                        Ok(located) => return Replying::Cited(CitedAsked { located, call }),
                        Err(refusal) => Err(refusal),
                    }
                }
            }
            (Some(_), Ok(read)) => self.answer(core, case, instance, read, &call),
            (Some(_), Err(refusal)) => Err(refusal),
        };
        Replying::Reply(self.recorded(core, &call, answered))
    }

    /// The answer to the `cited_file` `asked`, with `folder` the folder of
    /// the case's file, where a relative location is read from, if it has
    /// one (#1025): the location for af-mcp to read, inside its allowed
    /// folders.
    pub fn cited(&mut self, core: &Core, asked: CitedAsked, folder: Option<String>) -> Reply {
        let CitedAsked { mut located, call } = asked;
        located.folder = folder;
        self.recorded(core, &call, json(&located))
    }

    /// The answer to the `save` `asked`, once the shell wrote what it
    /// could: what it wrote, with the save state after (SG6), or the
    /// refusal that stopped it; to `save_review`, in the shape it answers
    /// on a file, the case it is of and the report written (#1129). The
    /// page is told what was written, even when a refusal stopped the rest.
    pub fn saved(&mut self, core: &Core, asked: SaveAsked, written: SaveWritten) -> Reply {
        if written.case.is_some() || written.review.is_some() {
            self.events.push(AgentEvent::Saved(AgentSaved {
                client: asked.client.clone(),
                case: written.case.clone(),
                review: written.review.clone(),
            }));
        }
        let answered = match written.refused {
            Some(refusal) => Err(refusal),
            None => match core.save_state() {
                Some(save_state) if asked.review_only => {
                    let context = AgentContext {
                        answerer: &asked.instance,
                        case: asked.case.as_deref().unwrap_or_default(),
                        client: None,
                        session: asked.call.session.as_deref().unwrap_or_default(),
                        at: asked.call.at,
                        mode: modes::APPLICATION,
                    };
                    core.agent_of(&context).and_then(|of| {
                        json(&af_agent::Saved {
                            of,
                            report: written.review,
                            save_state,
                        })
                    })
                }
                Some(save_state) => json(&af_agent::SaveAnswer {
                    case: written.case,
                    review: written.review,
                    save_state,
                }),
                None => Err(Refusal::new(codes::NO_CASE, Vec::new())),
            },
        };
        self.recorded(core, &asked.call, answered)
    }

    /// Who makes `call`: its client, whose title is kept for the questions,
    /// and its session. A grant **Once** is for a session: a call that names
    /// none is not one of af-mcp's.
    fn caller(&mut self, call: &Call) -> (String, Option<String>) {
        let client = call.client.clone().unwrap_or_default();
        let session = call.session.clone().filter(|session| !session.is_empty());
        let title = call.title.clone().filter(|title| !title.is_empty());
        // One not of af-mcp's names no one in a question that waits.
        if let Some((title, session)) = title.zip(session.clone()) {
            let grants = &self.grants;
            self.asking.retain(|(client, session), _| {
                grants
                    .waiting()
                    .any(|ask| ask.client == *client && ask.sessions.contains(session))
            });
            self.asking.insert((client.clone(), session), title.clone());
            self.titles.insert(client.clone(), title);
        }
        (client, session)
    }

    /// `answered` as the reply to `call`, recorded where the user sees a
    /// client's requests (DL10): not its polls of `status`, `outcome` and
    /// `review_changes` (AU7), which would crowd out the rest.
    fn recorded(
        &mut self,
        core: &Core,
        call: &Call,
        answered: Result<serde_json::Value, Refusal>,
    ) -> Reply {
        let client = call.client.clone().unwrap_or_default();
        if !matches!(call.tool.as_str(), "status" | "outcome" | "review_changes") {
            let refused = match &answered {
                Ok(answer) => af_agent::link::none_recorded(answer),
                Err(refusal) => Some(refusal.code.as_str()),
            };
            self.grants.record(&client, &call.tool, call.at, refused);
            let nodes = match &answered {
                Ok(answer) => nodes_answered(call, answer),
                Err(_) => named_node(call).into_iter().collect(),
            };
            self.heard(core, call, &nodes, refused);
            self.events.push(AgentEvent::Changed);
        }
        match answered {
            Ok(answer) => Reply::Answer { answer },
            Err(refusal) => Reply::Refused {
                code: refusal.code,
                arguments: refusal.arguments,
            },
        }
    }

    fn answer(
        &mut self,
        core: &mut Core,
        case: Option<&str>,
        instance: &str,
        read: Tool,
        call: &Call,
    ) -> Result<serde_json::Value, Refusal> {
        let client = call.client.clone().unwrap_or_default();
        let session = call.session.clone().unwrap_or_default();
        match read {
            // Before reading is granted, never the case's name (DL6).
            Tool::Status => {
                let reads = self.grants.reads(&client, &session);
                json(&Status {
                    mode: modes::APPLICATION.to_owned(),
                    case: case.map(str::to_owned).filter(|_| reads),
                    case_open: core.is_open(),
                    sccg_version: af_sccg::built_in()
                        .map(|catalogue| catalogue.sccg_version.clone())
                        .unwrap_or_default(),
                    server_version: env!("CARGO_PKG_VERSION").to_owned(),
                    allowed_folders: 0,
                    applications: 1,
                    waiting: false,
                    web: None,
                    // Of the case, so as its name is (DL6; #1045).
                    save_state: core.save_state().filter(|_| reads),
                })
            }
            Tool::Outcome(asked) => {
                let outcome = self.grants.outcome(&asked.request, &client, &session)?;
                json(&OutcomeAnswer {
                    request: asked.request,
                    outcome,
                })
            }
            // af-mcp's own: never sent over a link, and refused if it is.
            Tool::Cases | Tool::OpenCase(_) | Tool::Pair(_) => {
                Err(Refusal::new(codes::APPLICATION_DECIDES, Vec::new()))
            }
            // Taken before (`reply_or_save`).
            Tool::Save | Tool::SaveReview => {
                Err(Refusal::new(codes::BROWSER_CANNOT_SAVE, Vec::new()))
            }
            Tool::CitedFile(_) => Err(Refusal::new(codes::BROWSER_CANNOT_READ_FILES, Vec::new())),
            // What the user asked to be reviewed, and the selection: of the
            // case, so under the read grant (DL6, DL16).
            Tool::ReviewRequest(which) => {
                self.granted(core, &client, &session, false)?;
                let held = self.held.clone();
                ask_core(
                    core,
                    case,
                    instance,
                    Request::ReviewRequest(held, which),
                    call,
                )
            }
            // A preview is a read: it files nothing, and the page is told
            // nothing.
            Tool::Propose(asked) => {
                let preview = asked.preview == Some(true);
                self.granted(core, &client, &session, !preview)?;
                let answer = ask_core(core, case, instance, Request::Propose(asked), call)?;
                if !preview {
                    self.filed(&shown(call), "proposal", &answer, None);
                }
                Ok(answer)
            }
            Tool::Ask(request) => {
                let filing = match &request {
                    Request::FileFinding(asked) => Some(("finding", packet_node(&asked.packet))),
                    // A challenge that found nothing is a mark of its own (CR6).
                    Request::MarkNothingFound(asked) => Some((
                        if asked.challenge == Some(true) {
                            "challenged"
                        } else {
                            "mark"
                        },
                        packet_node(&asked.packet),
                    )),
                    // Guidelines assessed one by one (D3): filed, as a mark is.
                    Request::Assess(asked) => Some(("assessment", packet_node(&asked.packet))),
                    // Of several nodes: each told on its own below (#1924).
                    Request::RecordReviews(_) => Some(("reviews", None)),
                    // A word on a finding of the review: filed, as a mark is (DL7).
                    Request::CiteFinding(asked) => Some(("citation", packet_node(&asked.packet))),
                    // Its counterpart (#832): a word on a finding, filed.
                    Request::NoLongerApplies(asked) => {
                        Some(("noLongerApplies", packet_node(&asked.packet)))
                    }
                    // A finding of the review corrected or withdrawn by its
                    // reviewer (#997): filed, as the finding was.
                    Request::AmendFinding(_) => Some(("amended", None)),
                    Request::WithdrawFinding(_) => Some(("withdrawn", None)),
                    // What to decide on a report, for the person (WC11).
                    Request::SuggestDecision(_) => Some(("suggestion", None)),
                    _ => None,
                };
                // The catalogue needs no grant (DL6); every case tool does.
                if !matches!(request, Request::Guidelines(_)) {
                    self.granted(core, &client, &session, filing.is_some())?;
                }
                let finding = matches!(request, Request::FileFinding(_));
                // The user's pattern library only when they shared it with
                // this client, beside reading (TP15, #900): not listed, and
                // a key of it refused, before the core is asked.
                let library = self.grants.reads_library(&client, &session);
                if let Request::Pattern(asked) = &request
                    && let Some(key) = asked.library.as_ref().filter(|_| !library)
                {
                    return Err(Refusal::new(codes::LIBRARY_NOT_SHARED, vec![key.clone()]));
                }
                // The review's place, with this client's questions then
                // (AU7).
                let since = match &request {
                    Request::ReviewChanges(asked) => Some(Some(asked.since.clone())),
                    Request::Review(_) => Some(None),
                    _ => None,
                };
                let before = core.review_revision();
                // A finding, a challenge's doubt among them, is counted
                // against the user's cap per client on the case (ASVS
                // V2.4.1, #1151), once the core has checked it and just
                // before it is filed: past a batch the user is asked whether
                // it may file more, and a finding refused anyway asks
                // nothing.
                let asked = self.grants.last_ask();
                let grants = &mut self.grants;
                let mut gate = |count: u32| {
                    if finding {
                        grants.may_file_finding(&client, &session)
                    } else {
                        // The findings of one node of several, filed at once
                        // when let: the next node's are counted after them.
                        grants.may_file_findings(&client, &session, count)?;
                        grants.filed_findings(&client, count);
                        Ok(())
                    }
                };
                let answered = answer_core_gated(core, case, instance, request, call, &mut gate);
                if self.grants.last_ask() != asked {
                    self.events.push(AgentEvent::Changed);
                }
                let mut answered = answered?;
                if let af_agent::Answer::Patterns(listed) = &mut answered
                    && !library
                {
                    listed.library.clear();
                }
                if let af_agent::Answer::Recorded(recorded) = &answered {
                    self.recorded_nodes(&shown(call), recorded);
                }
                let mut answer = answered.to_value();
                // Counted once it is filed: a finding's id is in the answer.
                if finding
                    && answer
                        .get("finding")
                        .is_some_and(serde_json::Value::is_string)
                {
                    self.grants.filed_finding(&client);
                }
                if let Some(since) = since {
                    self.questions(&client, &session, since.as_deref(), &mut answer)?;
                }
                // An amendment that changed nothing is not one (#997).
                let unchanged = core.review_revision() == before;
                if let Some((kind, node)) = filing
                    .filter(|(kind, _)| !(*kind == "amended" && unchanged) && *kind != "reviews")
                {
                    self.filed(&shown(call), kind, &answer, node);
                }
                Ok(answer)
            }
        }
    }

    /// Whether the user lets `call` read the case, and file beside when
    /// `files`: for a tool the application answers itself, as af-mcp does
    /// not know it (MF28). What is not granted yet is asked of the user, and
    /// the call is among the client's requests, as any other is, with
    /// whether it was let: not what the application then answers.
    ///
    /// These are the grants alone. A tool that files a finding goes through
    /// `file_finding`, which also counts them (DL23) and is refused once the
    /// user stopped the review.
    ///
    /// # Errors
    ///
    /// The refusal to answer it with.
    pub fn permit(&mut self, core: &Core, call: &Call, files: bool) -> Result<(), Refusal> {
        let (client, session) = self.caller(call);
        let permitted = match session {
            None => Err(Refusal::new(codes::ARGUMENT, vec!["session".to_owned()])),
            Some(session) => self.granted(core, &client, &session, files),
        };
        let refused = permitted.as_ref().err().map(|each| each.code.as_str());
        self.grants.record(&client, &call.tool, call.at, refused);
        // Waiting on the user is activity on the request the agent took; let
        // through, only the application knows whether it did anything.
        if refused.is_some() {
            let nodes: Vec<String> = named_node(call).into_iter().collect();
            self.heard(core, call, &nodes, refused);
        }
        self.events.push(AgentEvent::Changed);
        permitted
    }

    /// Whether `client`, in `session`, may read the case, and file when
    /// `files`: a question made of what is not granted yet is told to the
    /// page (DL6, DL7).
    fn granted(
        &mut self,
        core: &Core,
        client: &str,
        session: &str,
        files: bool,
    ) -> Result<(), Refusal> {
        if files {
            self.granted_need(core, client, session, Need::File)
        } else {
            self.granted_need(core, client, session, Need::Read)
        }
    }

    /// Whether `client`, in `session`, may read the case, and do what
    /// `need` says beside: a question made of what is not granted yet is
    /// told to the page (DL6, DL7, SG7).
    fn granted_need(
        &mut self,
        core: &Core,
        client: &str,
        session: &str,
        need: Need,
    ) -> Result<(), Refusal> {
        // Nothing open: nothing to ask about.
        if !core.is_open() {
            return Err(Refusal::new(codes::NO_CASE, Vec::new()));
        }
        let asked = self.grants.last_ask();
        let checked = self
            .grants
            .check(client, session, Need::Read)
            .and_then(|()| {
                if need == Need::Read {
                    Ok(())
                } else {
                    self.grants.check(client, session, need)
                }
            });
        if self.grants.last_ask() != asked {
            self.events.push(AgentEvent::Changed);
        }
        checked
    }

    /// Records `call` as activity on the active review request, if it is
    /// for it ([`ReviewActivity`]): made since the request was asked,
    /// answered or waiting on the user's question to read or file, and
    /// `review_request` itself, from a session that took the request, or
    /// of one of its nodes: `nodes`, those it is about, the one the agent is
    /// on first. `refused` is its refusal's code: any other refusal, such as
    /// Not now or stopped, is not activity, nor is `record_reviews` with
    /// each node refused (#1924).
    fn heard(&mut self, core: &Core, call: &Call, nodes: &[String], refused: Option<&str>) {
        let Some(asked) = self.held.asked.as_ref() else {
            return;
        };
        let waits_on_user = refused.is_some_and(codes::asks);
        if (refused.is_some() && !waits_on_user) || call.at < asked.at as f64 {
            return;
        }
        // A report has no meaning until its request and node have been
        // validated. An ordinary pickup still counts while awaiting consent.
        if waits_on_user && call.tool == "review_request" && named_node(call).is_some() {
            return;
        }
        let of_it: Vec<String> = (nodes.iter())
            .filter(|node| asked.nodes.contains(node))
            .cloned()
            .collect();
        let node = of_it.first().cloned();
        let took = call
            .session
            .as_deref()
            .filter(|session| !session.is_empty())
            .and_then(|session| core.request_taken(session))
            == Some(asked.id.as_str());
        // Asked for while the user is asked to let it read: it is on it.
        let asks_for_it =
            call.tool == "review_request" || call.tool == "review_packets" && !names_nodes(call);
        if !took && !asks_for_it && node.is_none() {
            return;
        }
        let client = call.client.clone().unwrap_or_default();
        let reading = match (call.tool.as_str(), node.is_some(), waits_on_user) {
            ("cited_file", true, false) => Some(FileReading::Requested),
            ("review_request", true, false) => Some(FileReading::Reported),
            _ => None,
        };
        // While the user is asked, it has been given nothing.
        let given = if waits_on_user { Vec::new() } else { of_it };
        let session = call.session.as_deref().unwrap_or_default();
        match self.activity.as_mut() {
            Some(activity) if activity.request == asked.id && activity.asked == asked.at => {
                activity.picked_up = activity.picked_up.min(call.at);
                activity.came_to(session, given);
                if call.at < activity.last {
                    return;
                }
                activity.client = client;
                activity.last = call.at;
                activity.reading = reading;
                if node.is_some() {
                    activity.node = node;
                }
            }
            _ => {
                let mut activity = Activity {
                    request: asked.id.clone(),
                    asked: asked.at,
                    client,
                    picked_up: call.at,
                    last: call.at,
                    reading,
                    node,
                    on: Vec::new(),
                };
                activity.came_to(session, given);
                self.activity = Some(activity);
            }
        }
    }

    /// The review's place in `answer`, with `client`'s questions in
    /// `session` then (AU7): `~`, the last question's number, and the
    /// number of each of the client's waiting. For `review_changes`, given
    /// the place `since`, those answered since, which are a change.
    fn questions(
        &self,
        client: &str,
        session: &str,
        since: Option<&str>,
        answer: &mut serde_json::Value,
    ) -> Result<(), Refusal> {
        let number = |id: &str| id.strip_prefix('A').and_then(|n| n.parse::<u32>().ok());
        let then: Option<(u32, Vec<u32>)> =
            since
                .and_then(|since| since.split_once('~'))
                .and_then(|(_, asks)| {
                    let mut numbers = asks.split('.').map(|n| n.parse::<u32>().ok());
                    let last = numbers.next()??;
                    numbers
                        .collect::<Option<Vec<u32>>>()
                        .map(|waiting| (last, waiting))
                });
        // Every place the application gives has its part: one without is
        // not one it gave.
        if since.is_some() && then.is_none() {
            return Err(Refusal::new(codes::CURSOR, vec!["since".to_owned()]));
        }
        let answered: Vec<OutcomeAnswer> = then
            .map(|(last, waiting)| {
                self.grants
                    .asks()
                    .iter()
                    .filter(|ask| {
                        ask.client == client
                            && ask.sessions.iter().any(|given| given == session)
                            && ask.outcome != af_agent::grants::Outcome::Waiting
                            && number(&ask.id).is_some_and(|n| n > last || waiting.contains(&n))
                    })
                    .map(|ask| OutcomeAnswer {
                        request: ask.id.clone(),
                        outcome: ask.outcome,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut place = format!("~{}", self.grants.last_ask());
        for ask in self.grants.waiting().filter(|ask| ask.client == client) {
            if let Some(n) = number(&ask.id) {
                place.push_str(&format!(".{n}"));
            }
        }
        let Some(fields) = answer.as_object_mut() else {
            return Ok(());
        };
        if let Some(serde_json::Value::String(since)) = fields.get_mut("since") {
            since.push_str(&place);
        }
        if since.is_some() && !answered.is_empty() {
            fields.insert("changed".to_owned(), serde_json::Value::Bool(true));
            if let Ok(answered) = serde_json::to_value(&answered) {
                fields.insert("answered".to_owned(), answered);
            }
        }
        Ok(())
    }

    /// Tells the page what `client` recorded of several nodes (#1924), node
    /// by node, as it is told of each finding and assessment filed alone.
    fn recorded_nodes(&mut self, client: &str, recorded: &af_agent::Recorded) {
        for each in recorded
            .reviews
            .iter()
            .filter(|each| each.refused.is_none())
        {
            let filed = |kind: &str, id: Option<String>| {
                AgentEvent::Filed(AgentFiled {
                    client: client.to_owned(),
                    kind: kind.to_owned(),
                    id,
                    node: each.node.clone(),
                })
            };
            let findings = each.findings.iter();
            self.events
                .extend(findings.map(|id| filed("finding", Some(id.clone()))));
            if each.assessed > 0 {
                self.events.push(filed("assessment", None));
            }
        }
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
            // A suggestion is told by the report's name (WC11).
            .or_else(|| answer.get("report").and(answer.get("name")))
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        self.events.push(AgentEvent::Filed(AgentFiled {
            client: client.to_owned(),
            kind: kind.to_owned(),
            id,
            node,
        }));
    }

    /// The case open changed: what was granted for it goes (DL6), and so
    /// do the review request and the selection made on it (DL16).
    pub fn case_changed(&mut self) {
        self.grants.case_changed();
        self.held = InApplication::default();
        self.activity = None;
        self.events.push(AgentEvent::Changed);
    }

    /// The user's active review request and the node selected now, as the
    /// page holds them (DL16): what an agent's `review_request` is
    /// answered from. Each replaces what was told before; what agents did
    /// on the request goes once another is told, or none.
    pub fn tell(&mut self, asked: Option<&crate::contract::ReviewAsk>, selected: Option<String>) {
        self.held = InApplication {
            asked: asked.map(af_agent::AskedReview::from),
            selected,
        };
        let same = |activity: &Activity| {
            self.held
                .asked
                .as_ref()
                .is_some_and(|asked| asked.id == activity.request && asked.at == activity.asked)
        };
        if !self.activity.as_ref().is_some_and(same) {
            self.activity = None;
        }
    }

    /// The agents as the page shows them (DL5, DL10), with the shell's
    /// `on`, `listening` and `failed`.
    pub fn agents(&self, on: bool, listening: bool, failed: Option<String>) -> Agents {
        let grants = &self.grants;
        Agents {
            on,
            listening,
            failed,
            asks: grants
                .waiting()
                .map(|ask| AgentAsk {
                    id: ask.id.clone(),
                    client: ask.client.clone(),
                    title: ask.sessions.iter().find_map(|session| {
                        let asking = (ask.client.clone(), session.clone());
                        self.asking.get(&asking).cloned()
                    }),
                    need: match ask.need {
                        Need::Read => AgentNeed::Read,
                        Need::File => AgentNeed::File,
                        Need::Save => AgentNeed::Save,
                        Need::CitedFiles => AgentNeed::CitedFiles,
                        Need::MoreFindings => AgentNeed::MoreFindings,
                    },
                    filed: ask.filed,
                    batch: ask.batch,
                })
                .collect(),
            clients: grants
                .clients()
                .map(|(name, log)| {
                    let (reads, files) = grants.granted(name);
                    AgentClient {
                        name: name.to_owned(),
                        title: self.titles.get(name).cloned(),
                        reads,
                        files,
                        saves: grants.saves(name),
                        cited_files: grants.reads_cited(name),
                        library: grants.shares_library(name),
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
            activity: self.activity.as_ref().map(|activity| ReviewActivity {
                request: activity.request.clone(),
                asked: activity.asked as f64,
                client: activity.client.clone(),
                title: self.titles.get(&activity.client).cloned(),
                picked_up: activity.picked_up,
                last: activity.last,
                node: activity.node.clone(),
                reading: activity.reading,
                nodes: (activity.on.iter())
                    .map(|(node, _)| node.clone())
                    .collect::<std::collections::BTreeSet<String>>()
                    .into_iter()
                    .collect(),
            }),
        }
    }

    /// The question `id`, while it waits for the user: whose it is, and
    /// for which sessions (the desktop's security log, SD13).
    pub fn waiting(&self, id: &str) -> Option<&af_agent::grants::Ask> {
        self.grants.waiting().find(|ask| ask.id == id)
    }

    /// The user's answer to the question `id` (DL6, DL7), with `library`
    /// whether they included their pattern library in a question to read
    /// (TP15, #900). The questions it answered, for the desktop's security
    /// log (SD13): one that is for the client answers its other sessions'
    /// too (#1735).
    ///
    /// # Errors
    ///
    /// AF-MCP-011 for a question there is not, or answered already.
    pub fn answer_ask(
        &mut self,
        id: &str,
        answer: af_agent::grants::Answer,
        library: bool,
    ) -> Result<Vec<af_agent::grants::Ask>, Refusal> {
        let answered = self.grants.answer_with_library(id, answer, library)?;
        self.events.push(AgentEvent::Changed);
        Ok(answered)
    }

    /// The user stopped sharing their pattern library with `client`
    /// (TP15, #900); reading the case stays. Whether it was shared.
    pub fn withdraw_library(&mut self, client: &str) -> bool {
        let withdrawn = self.grants.withdraw_library(client);
        if withdrawn {
            self.events.push(AgentEvent::Changed);
        }
        withdrawn
    }

    /// The user withdrew **Always** from `client` (#1280): it is no longer
    /// kept, and its grants to file on the case open go, so it is asked at
    /// its next filing; it may be given while Agents (MCP) is off. Whether
    /// it was always allowed; the page keeps `Agents.always` again.
    pub fn withdraw_always(&mut self, client: &str) -> bool {
        let withdrawn = self.grants.withdraw_always(client);
        if withdrawn {
            self.events.push(AgentEvent::Changed);
        }
        withdrawn
    }

    /// How many findings an agent files on the case before the
    /// user is asked whether it may file more (ASVS V2.4.1, #1151), as the
    /// page keeps it with the Agents (MCP) dialog's setting: kept within
    /// `af_agent::grants::FINDINGS_CAP_MIN` and `FINDINGS_CAP_MAX`.
    /// A question it answered, the client's count below the cap raised,
    /// goes from the page, and is given back for the desktop's security
    /// log (SD13).
    pub fn set_findings_cap(&mut self, cap: u32) -> Vec<af_agent::grants::Ask> {
        let answered = self.grants.set_findings_cap(cap);
        if !answered.is_empty() {
            self.events.push(AgentEvent::Changed);
        }
        answered
    }

    /// The cap [`AgentSide::set_findings_cap`] last gave, else the default.
    pub fn findings_cap(&self) -> u32 {
        self.grants.findings_cap()
    }

    /// The clients the user always allows to file, as the page keeps them
    /// (DL7). One no longer among them loses its grants to file on the case
    /// open too (#1761): those, for the desktop's security log (SD13).
    pub fn set_always(&mut self, always: Vec<String>) -> Vec<String> {
        self.grants.set_always(always)
    }

    /// Agents (MCP) turned off: what was granted goes with the link (DL5);
    /// a Not now and the count of findings last as the case does (DL23).
    /// No agent is on a node then, and the end of its session is not heard.
    pub fn turned_off(&mut self) {
        self.grants.turned_off();
        if let Some(activity) = self.activity.as_mut() {
            activity.on.clear();
            activity.node = None;
            activity.reading = None;
        }
    }

    /// af-mcp's session `session` ended (#1761): what it asked and the user
    /// has not answered is withdrawn, what was allowed it alone ends (#1815),
    /// the nodes it was on are no longer being checked by it (#2040), and
    /// the page told.
    pub fn session_ended(&mut self, session: &str) {
        let was_on = self.activity.as_mut().is_some_and(|activity| {
            let was = activity.on.len();
            activity.left(session);
            activity.on.len() != was
        });
        if self.grants.session_ended(session) || was_on {
            self.events.push(AgentEvent::Changed);
        }
    }

    /// Agents (MCP) set on or off: the page reads them again.
    pub fn changed(&mut self) {
        self.events.push(AgentEvent::Changed);
    }

    /// What the page is to be told, taken.
    pub fn take_events(&mut self) -> Vec<AgentEvent> {
        std::mem::take(&mut self.events)
    }
}

/// The answer of the core to `request`, as JSON.
fn ask_core(
    core: &mut Core,
    case: Option<&str>,
    instance: &str,
    request: Request,
    call: &Call,
) -> Result<serde_json::Value, Refusal> {
    answer_core(core, case, instance, request, call).map(|answer| answer.to_value())
}

/// The answer of the core to `request`, as the core gives it.
fn answer_core(
    core: &mut Core,
    case: Option<&str>,
    instance: &str,
    request: Request,
    call: &Call,
) -> Result<af_agent::Answer, Refusal> {
    answer_core_gated(core, case, instance, request, call, &mut |_| Ok(()))
}

/// [`answer_core`], with `gate` asked just before findings are filed, with
/// how many (`Core::answer_gated`, #1151).
fn answer_core_gated(
    core: &mut Core,
    case: Option<&str>,
    instance: &str,
    request: Request,
    call: &Call,
    gate: &mut dyn FnMut(u32) -> Result<(), Refusal>,
) -> Result<af_agent::Answer, Refusal> {
    // What is filed is stamped as people are shown the client: an agent's
    // whatever its name, one with none or no client named at all as
    // `af_review::UNNAMED_CLIENT` (#965).
    let shown = shown(call);
    let context = AgentContext {
        answerer: instance,
        case: case.unwrap_or_default(),
        client: Some(shown.as_str()),
        // Never empty: a call naming no session is refused before (`reply`).
        session: call.session.as_deref().unwrap_or_default(),
        at: call.at,
        mode: modes::APPLICATION,
    };
    core.answer_gated(request, context, gate)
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

/// The nodes `answer` is about, for [`ReviewActivity`]: of `review_packets`
/// those given, and of `record_reviews` those recorded, the last first
/// (#1924), as what was asked for may have been passed over or refused; of
/// any other call the node it names.
fn nodes_answered(call: &Call, answer: &serde_json::Value) -> Vec<String> {
    let of = |list: &str, node: fn(&serde_json::Value) -> Option<&str>| {
        let each = answer.get(list).and_then(serde_json::Value::as_array);
        (each.into_iter().flatten())
            .filter_map(node)
            .map(str::to_owned)
            .collect::<Vec<String>>()
    };
    match call.tool.as_str() {
        "review_packets" => of("nodes", |each| each["element"]["element_id"].as_str()),
        "record_reviews" => {
            let mut nodes = of("reviews", |each| {
                (each["node"].as_str()).filter(|_| each["refused"].is_null())
            });
            nodes.reverse();
            nodes
        }
        _ => named_node(call).into_iter().collect(),
    }
}

/// Whether a `review_packets` names its nodes, rather than ask for the next
/// of the user's request.
fn names_nodes(call: &Call) -> bool {
    (call.arguments.as_ref())
        .and_then(|arguments| arguments.get("nodes"))
        .is_some_and(|nodes| !nodes.is_null())
}

/// The node `call` reads a packet or file for, or files on from a packet: what
/// [`ReviewActivity`] says the agent is on. Read from its arguments, as
/// they were sent, whether or not they are answered. None of a call for
/// several nodes ([`nodes_answered`]).
fn named_node(call: &Call) -> Option<String> {
    let arguments = call.arguments.as_ref()?;
    match call.tool.as_str() {
        "review_request" => arguments.get("reading")?.as_str().map(str::to_owned),
        // A cited file read for a node of the request is work on it (#1025).
        "review_packet" | "cited_file" => arguments.get("node")?.as_str().map(str::to_owned),
        "file_finding" | "mark_nothing_found" | "assess" | "cite_finding" | "no_longer_applies" => {
            packet_node(arguments.get("packet")?.as_str()?)
        }
        _ => None,
    }
}

/// The node a packet reference names (MF7), for what the page says.
fn packet_node(packet: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(packet)
        .ok()?
        .get("node")?
        .as_str()
        .map(str::to_owned)
}
