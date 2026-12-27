//! Agents on the page's side of the web link: a call answered, and what the user
//! lets them do.

use crate::{WasmCore, json};
use af_api::agents::AgentEvent;
use af_api::contract::{AgentFiled, ReviewAsk};
use serde::Serialize;
use wasm_bindgen::prelude::*;

/// An agent's call answered (WL9): the reply for af-mcp, and what the page
/// is to be told: that the agents changed, and what an agent filed.
#[derive(Serialize)]
struct Replied {
    reply: af_api::agents::Reply,
    changed: bool,
    filed: Vec<AgentFiled>,
}

/// AF-MCP-011: a call or an answer that does not read.
fn af_agent_malformed() -> &'static str {
    af_api::agents::MALFORMED
}

#[wasm_bindgen]
impl WasmCore {
    /// af-mcp's call `call` (`af_agent::link::Call` as JSON), over the web
    /// link, the page being the instance `instance` (MF13): answered as
    /// the desktop answers it (`af_api::agents`). `Replied` as JSON. A call
    /// that does not read is refused as af-link refuses one.
    #[wasm_bindgen(js_name = agentReply)]
    pub fn agent_reply(&mut self, instance: &str, call: &str) -> Result<String, JsError> {
        // Off, nothing is answered: the page ends the connection (DL5).
        if !self.agents_on {
            return Err(JsError::new("agents-off"));
        }
        let reply = match serde_json::from_str::<af_api::agents::Call>(call) {
            Ok(call) => self
                .agents
                .reply(&mut self.core, self.case.as_deref(), instance, call),
            Err(_) => af_api::agents::Reply::Refused {
                code: af_agent_malformed().to_owned(),
                arguments: Vec::new(),
            },
        };
        self.replied(reply)
    }

    /// Whether the user lets `call`, of a tool the page answers itself
    /// (MF28), read the case, and file beside when `files`: as `agentReply`
    /// answers, a refusal, or an answer of nothing where it may.
    #[wasm_bindgen(js_name = agentPermit)]
    pub fn agent_permit(&mut self, call: &str, files: bool) -> Result<String, JsError> {
        if !self.agents_on {
            return Err(JsError::new("agents-off"));
        }
        let permitted = match serde_json::from_str::<af_api::agents::Call>(call) {
            Ok(call) => self.agents.permit(&self.core, &call, files),
            Err(_) => Err(af_api::agents::Refusal::new(
                af_agent_malformed(),
                Vec::new(),
            )),
        };
        let reply = match permitted {
            Ok(()) => af_api::agents::Reply::Answer {
                answer: serde_json::Value::Null,
            },
            Err(refusal) => af_api::agents::Reply::Refused {
                code: refusal.code,
                arguments: refusal.arguments,
            },
        };
        self.replied(reply)
    }
}

impl WasmCore {
    /// `reply`, with what the page is to be told.
    fn replied(&mut self, reply: af_api::agents::Reply) -> Result<String, JsError> {
        let mut replied = Replied {
            reply,
            changed: false,
            filed: Vec::new(),
        };
        for event in self.agents.take_events() {
            match event {
                AgentEvent::Changed => replied.changed = true,
                AgentEvent::Filed(filed) => replied.filed.push(filed),
                // The browser saves nothing for an agent (AF-MCP-035).
                AgentEvent::Saved(_) => {}
            }
        }
        json(&replied)
    }
}

#[wasm_bindgen]
impl WasmCore {
    /// The agents as the page shows them (DL10), with the page's own `on`,
    /// `listening` and `failed`: `Agents` as JSON.
    #[wasm_bindgen(js_name = agentsState)]
    pub fn agents_state(
        &mut self,
        on: bool,
        listening: bool,
        failed: Option<String>,
    ) -> Result<String, JsError> {
        self.agents.take_events();
        json(&self.agents.agents(on, listening, failed))
    }

    /// Agents (MCP) set on or off, with the clients always allowed to file
    /// (a JSON list), as the page keeps them (DL5, DL7). Off, what was
    /// granted goes.
    #[wasm_bindgen(js_name = setAgents)]
    pub fn set_agents(&mut self, on: bool, always: &str) -> Result<(), JsError> {
        let always: Vec<String> =
            serde_json::from_str(always).map_err(|_| JsError::new("core-serialize"))?;
        self.agents.set_always(always);
        self.agents_on = on;
        if !on {
            self.agents.turned_off();
        }
        Ok(())
    }

    /// The user's answer to the question `id` (DL6, DL7): `once`,
    /// `whileOpen`, `always` or `notNow`, with `library` whether they
    /// included their pattern library (TP15, #900).
    ///
    /// # Errors
    ///
    /// The refusal's code: AF-MCP-011 for a question there is not.
    #[wasm_bindgen(js_name = answerAgent)]
    pub fn answer_agent(&mut self, id: &str, answer: &str, library: bool) -> Result<(), JsError> {
        let answer = serde_json::from_value(serde_json::Value::String(answer.to_owned()))
            .map_err(|_| JsError::new(af_agent_malformed()))?;
        self.agents
            .answer_ask(id, answer, library)
            .map(drop)
            .map_err(|refusal| JsError::new(&refusal.code))
    }

    /// When an agent may challenge (CR11 of the challenge round):
    /// `whenAsked`, `whileBuilding` or `never`, as the page keeps it per user
    /// beside the Agents (MCP) setting (DL14), held by the core.
    ///
    /// # Errors
    ///
    /// `core-serialize` for another word; nothing changes.
    #[wasm_bindgen(js_name = setAgentChallenges)]
    pub fn set_agent_challenges(&mut self, setting: &str) -> Result<(), JsError> {
        let setting = af_api::ChallengeSetting::from_word(setting)
            .ok_or_else(|| JsError::new("core-serialize"))?;
        self.core.set_agent_challenges(setting);
        Ok(())
    }

    /// How many findings an agent files on the case before the
    /// user is asked whether it may file more (ASVS V2.4.1, #1151), as the
    /// page keeps it beside the Agents (MCP) setting: kept within 1 to 500.
    /// A question waiting below a raised cap is answered by it; the page
    /// reads the agents again (`agentsState`).
    #[wasm_bindgen(js_name = setAgentFindingsCap)]
    pub fn set_agent_findings_cap(&mut self, cap: u32) {
        self.agents.set_findings_cap(cap);
    }

    /// The user stopped sharing their pattern library with `client` (TP15,
    /// #900): reading the case stays.
    #[wasm_bindgen(js_name = withdrawAgentLibrary)]
    pub fn withdraw_agent_library(&mut self, client: &str) {
        self.agents.withdraw_library(client);
    }

    /// The user withdrew **Always for this client** from `client` (#1280):
    /// it is asked at its next filing; the page reads the agents again
    /// (`agentsState`) and keeps their `always`.
    #[wasm_bindgen(js_name = withdrawAgentAlways)]
    pub fn withdraw_agent_always(&mut self, client: &str) {
        self.agents.withdraw_always(client);
    }

    /// af-mcp's session `session` ended (#1761): what it asked and the user
    /// has not answered is withdrawn, and what was allowed it alone ends
    /// (#1815); the page reads the agents again
    /// (`agentsState`).
    #[wasm_bindgen(js_name = agentSessionEnded)]
    pub fn agent_session_ended(&mut self, session: &str) {
        self.agents.session_ended(session);
    }

    /// The user's active review request (`ReviewAsk` as JSON, or none), the
    /// node selected and the case's name as the page shows it (DL16): what
    /// an agent's `review_request` reads, and its answers name.
    #[wasm_bindgen(js_name = tellAgents)]
    pub fn tell_agents(
        &mut self,
        asked: Option<String>,
        selected: Option<String>,
        case: Option<String>,
    ) -> Result<(), JsError> {
        let asked: Option<ReviewAsk> = asked
            .map(|asked| serde_json::from_str(&asked))
            .transpose()
            .map_err(|_| JsError::new("core-serialize"))?;
        self.agents.tell(asked.as_ref(), selected);
        self.case = case;
        Ok(())
    }

    /// The patterns of the library the page shows (`LibraryPattern`s as a
    /// JSON list), with their texts as it read them (TP15, #900): what an
    /// agent's `patterns` and `pattern` read over the web link. Each
    /// replaces what was told before.
    #[wasm_bindgen(js_name = tellAgentsPatterns)]
    pub fn tell_agents_patterns(&mut self, patterns: &str) -> Result<(), JsError> {
        let patterns: Vec<af_api::contract::LibraryPattern> =
            serde_json::from_str(patterns).map_err(|_| JsError::new("core-serialize"))?;
        self.core.set_pattern_library(patterns);
        Ok(())
    }
}
