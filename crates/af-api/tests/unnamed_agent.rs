//! What an MCP client with no name files is an agent's (#965): a finding,
//! a mark and a proposal reach the review stamped with
//! `af_review::UNNAMED_CLIENT`, not as a person's, whether the client gave
//! an empty name or the call named no client at all. `af_api::agents` is
//! the code the desktop's link and the web page's worker both answer with;
//! each shell's own path is held in its tests (`af-desktop`, and af-mcp's
//! `tests/web.rs`).

use af_api::Core;
use af_api::agents::{AgentSide, Call, Reply};
use af_api::contract::{OpenResult, ReviewResult};
use af_layout::Style;
use serde_json::{Value, json};

const AT: f64 = 1_764_000_000_000.0;

fn opened() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

/// The application's side, with the case open and the client's calls.
struct Side {
    core: Core,
    side: AgentSide,
    client: Option<&'static str>,
}

impl Side {
    fn call(&mut self, tool: &str, arguments: Value) -> Reply {
        let call = Call {
            tool: tool.to_owned(),
            arguments: Some(arguments),
            client: self.client.map(str::to_owned),
            title: None,
            session: Some("s1".to_owned()),
            at: AT,
        };
        self.side
            .reply(&mut self.core, Some("prechecks.sacm.xmi"), "app-1", call)
    }

    /// `tool`'s answer, once the user let the client do what it asks.
    fn answered(&mut self, tool: &str, arguments: &Value) -> Value {
        match self.call(tool, arguments.clone()) {
            Reply::Answer { answer } => answer,
            Reply::Refused {
                code,
                arguments: asked,
            } if code == "AF-MCP-004" || code == "AF-MCP-009" => {
                self.side
                    .answer_ask(&asked[0], af_agent::grants::Answer::Once, false)
                    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
                match self.call(tool, arguments.clone()) {
                    Reply::Answer { answer } => answer,
                    refused => panic!("{tool}: {refused:?}"),
                }
            }
            refused => panic!("{tool}: {refused:?}"),
        }
    }
}

/// A finding, a mark and a proposal filed by `client`, and the review.
fn filed_by(client: Option<&'static str>) -> Side {
    let mut side = Side {
        core: opened(),
        side: AgentSide::default(),
        client,
    };
    let packet = side.answered("review_packet", &json!({ "node": "G3" }));
    let passes = packet["packet"]["passes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(passes.len() >= 2, "{packet}");
    side.answered(
        "file_finding",
        &json!({
            "packet": packet["packet_ref"],
            "pass": passes[0]["id"],
            "guidelines": [passes[0]["guideline_ids"][0]],
            "problem": "Vague."
        }),
    );
    side.answered(
        "mark_nothing_found",
        &json!({ "packet": packet["packet_ref"], "pass": passes[1]["id"] }),
    );
    let overview = side.answered("case_overview", &json!({}));
    let proposed = side.answered(
        "propose",
        &json!({
            "commands": [{ "command": "setText", "element": "G3", "field": "Statement",
                           "text": "Changed.", "language": "en" }],
            "state": overview["of"]["state"],
            "why": "The agent's reason."
        }),
    );
    assert!(proposed["proposal"].is_string(), "{proposed}");
    side
}

fn stamped_as_an_agents(mut side: Side) {
    let review = side.core.review().unwrap_or_else(|| panic!("review"));
    let unnamed = Some(af_review::UNNAMED_CLIENT.to_owned());
    assert_eq!(review.findings.len(), 1);
    assert_eq!(review.findings[0].client, unnamed);
    assert_eq!(review.marks.len(), 1);
    assert_eq!(review.marks[0].client, unnamed);
    assert_eq!(review.proposals.len(), 1);
    assert_eq!(review.proposals[0].client, unnamed);
    // Its why is the agent's: the user cannot write over it (AU8).
    let id = review.proposals[0].id.clone();
    assert!(matches!(
        side.core.set_proposal_why(&id, Some("Mine.")),
        ReviewResult::Refused { ref code, .. } if code == "AF-REVIEW-043"
    ));
    let review = side.core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(
        review.proposals[0].why.as_deref(),
        Some("The agent's reason.")
    );
}

#[test]
fn a_client_with_an_empty_name_files_as_an_agent() {
    stamped_as_an_agents(filed_by(Some("")));
}

#[test]
fn a_client_with_a_blank_name_files_as_an_agent() {
    stamped_as_an_agents(filed_by(Some("   ")));
}

#[test]
fn a_call_that_names_no_client_files_as_an_agent() {
    stamped_as_an_agents(filed_by(None));
}

#[test]
fn a_named_client_is_stamped_with_its_name() {
    let side = filed_by(Some("claude-code"));
    let review = side.core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(review.findings[0].client.as_deref(), Some("claude-code"));
    assert_eq!(review.marks[0].client.as_deref(), Some("claude-code"));
    assert_eq!(review.proposals[0].client.as_deref(), Some("claude-code"));
}
