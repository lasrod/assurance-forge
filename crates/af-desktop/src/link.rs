//! The desktop's side of the link to af-mcp (milestone 5, step 2; DL2,
//! DL11, DL12 of `docs/roadmap/milestone-5-desktop-link.md`).
//!
//! The application answers af-mcp's calls on its own core, under the same
//! lock as the page's commands, so the user's edits and an agent's are
//! taken one at a time. What is open and saved is the user's: an agent
//! reads the case the application has open, and cannot open, list or save
//! (AF-MCP-013).

use std::sync::{Arc, Mutex, PoisonError};

use af_agent::{Call as Tool, Refusal, Request, Status, codes, modes};
use af_api::AgentContext;
use af_link::{Call, Reply};

use crate::Desktop;

impl Desktop {
    /// The answer to af-mcp's `call` over the link, the application being
    /// the instance `instance` (MF13). The call is read strictly, as on a
    /// file (MF9), and answered on the case open.
    pub fn link_reply(&mut self, instance: &str, call: Call) -> Reply {
        let read = match af_agent::call(&call.tool, call.arguments.as_ref()) {
            Ok(read) => read,
            Err(refusal) => return refused(refusal),
        };
        let case = self.case_name().unwrap_or_default();
        let context = AgentContext {
            answerer: instance,
            case: &case,
            client: call.client.as_deref(),
            at: call.at,
            mode: modes::APPLICATION,
        };
        let answered = match read {
            // Before a grant, never the case's name (DL6): it says only
            // that the application answers.
            Tool::Status => serde_json::to_value(Status {
                mode: modes::APPLICATION.to_owned(),
                case: None,
                sccg_version: af_sccg::built_in()
                    .map(|catalogue| catalogue.sccg_version.clone())
                    .unwrap_or_default(),
                server_version: env!("CARGO_PKG_VERSION").to_owned(),
                allowed_folders: 0,
                applications: 1,
                waiting: false,
            })
            .map_err(|_| Refusal::new(codes::ARGUMENT, Vec::new())),
            Tool::Cases | Tool::OpenCase(_) | Tool::SaveReview => {
                Err(Refusal::new(codes::APPLICATION_DECIDES, Vec::new()))
            }
            Tool::Propose(asked) => self
                .core
                .answer(Request::Propose(asked), context)
                .map(|answer| answer.to_value()),
            Tool::Ask(request) => self
                .core
                .answer(request, context)
                .map(|answer| answer.to_value()),
        };
        match answered {
            Ok(answer) => Reply::Answer { answer },
            Err(refusal) => refused(refusal),
        }
    }

    /// The open case's file name, as an answer names it.
    fn case_name(&self) -> Option<String> {
        self.file
            .as_ref()
            .map(|file| crate::file_name(&file.path))
            .or_else(|| self.initial.as_ref().map(|opened| opened.name.clone()))
    }
}

fn refused(refusal: Refusal) -> Reply {
    Reply::Refused {
        code: refusal.code,
        arguments: refusal.arguments,
    }
}

/// What answers af-mcp's calls in the running application (DL2, DL12): the
/// desktop the window's commands share, under its lock. Started by the
/// Agents (MCP) setting with [`af_link::Server::start`], and stopped by
/// dropping the server.
pub fn handler(app: tauri::AppHandle) -> af_link::Handler {
    use tauri::Manager as _;
    Arc::new(move |instance: &str, call: Call| {
        let state = app.state::<Mutex<Desktop>>();
        state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .link_reply(instance, call)
    })
}
