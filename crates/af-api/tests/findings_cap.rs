//! An agent is stopped after a batch of findings and the user asked whether
//! it may file more (ASVS V2.4.1, #1151): counted per client on the case
//! open, across its sessions, a challenge's doubts among them, not its marks, citations or
//! proposals. `af_api::agents` is the code the desktop's link and the web
//! page's worker both answer with, so the cap is one code in both shells.

use af_api::Core;
use af_api::agents::{AgentEvent, AgentSide, Call, Reply};
use af_api::contract::{AgentNeed, OpenResult};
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

/// The application's side, with the case open.
struct Side {
    core: Core,
    side: AgentSide,
}

impl Side {
    fn new() -> Self {
        Self {
            core: opened(),
            side: AgentSide::default(),
        }
    }

    fn call(&mut self, session: &str, tool: &str, arguments: &Value) -> Reply {
        let call = Call {
            tool: tool.to_owned(),
            arguments: Some(arguments.clone()),
            client: Some("Claude Code".to_owned()),
            title: None,
            session: Some(session.to_owned()),
            at: AT,
        };
        self.side
            .reply(&mut self.core, Some("prechecks.sacm.xmi"), "app-1", call)
    }

    /// `tool`'s reply, once the user let the client read and file: the
    /// questions to read and file answered **Once**, never another.
    fn granted(&mut self, session: &str, tool: &str, arguments: &Value) -> Reply {
        for _ in 0..3 {
            match self.call(session, tool, arguments) {
                Reply::Refused { code, arguments }
                    if code == "AF-MCP-004" || code == "AF-MCP-009" =>
                {
                    self.side
                        .answer_ask(&arguments[0], af_agent::grants::Answer::Once, false)
                        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
                }
                reply => return reply,
            }
        }
        panic!("{tool}: still asked")
    }

    /// `tool`'s answer, once the user let the client read and file.
    fn answered(&mut self, session: &str, tool: &str, arguments: &Value) -> Value {
        match self.granted(session, tool, arguments) {
            Reply::Answer { answer } => answer,
            refused => panic!("{tool}: {refused:?}"),
        }
    }

    /// G3's packet, its passes' ids and the first guideline of each.
    fn packet(&mut self, session: &str) -> (Value, Vec<(Value, Value)>) {
        let packet = self.answered(session, "review_packet", &json!({ "node": "G3" }));
        let passes = packet["packet"]["passes"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|pass| (pass["id"].clone(), pass["guideline_ids"][0].clone()))
            .collect();
        (packet["packet_ref"].clone(), passes)
    }

    /// A finding on G3 numbered `n`, by `session`: the reply as it came.
    fn file(&mut self, session: &str, n: u32) -> Reply {
        let (packet, passes) = self.packet(session);
        let (pass, guideline) = &passes[0];
        self.granted(
            session,
            "file_finding",
            &json!({
                "packet": packet,
                "pass": pass,
                "guidelines": [guideline],
                "problem": format!("Problem {n}.")
            }),
        )
    }

    fn findings(&self) -> usize {
        self.core.review().map_or(0, |review| review.findings.len())
    }
}

fn refused(reply: Reply) -> (String, Vec<String>) {
    match reply {
        Reply::Refused { code, arguments } => (code, arguments),
        answered => panic!("answered: {answered:?}"),
    }
}

fn answered(reply: &Reply) -> bool {
    matches!(reply, Reply::Answer { answer } if answer["finding"].is_string())
}

#[test]
fn after_a_batch_the_next_finding_is_refused_and_the_user_asked() {
    let mut side = Side::new();
    side.side.set_findings_cap(3);
    // Granted to read and file first, which is not counted.
    side.answered("s1", "review_packet", &json!({ "node": "G3" }));
    for n in 1..=3 {
        let reply = side.file("s1", n);
        assert!(answered(&reply), "{n}: {reply:?}");
    }
    side.side.take_events();
    let (code, arguments) = refused(side.file("s1", 4));
    assert_eq!(code, "AF-MCP-048");
    assert_eq!(arguments[1], "3");
    assert_eq!(side.findings(), 3, "the fourth was not filed");
    // The page is told, and shows the question with the number filed.
    assert!(side.side.take_events().contains(&AgentEvent::Changed));
    let agents = side.side.agents(true, true, None);
    assert_eq!(agents.asks.len(), 1);
    assert_eq!(agents.asks[0].id, arguments[0]);
    assert_eq!(agents.asks[0].need, AgentNeed::MoreFindings);
    assert_eq!(agents.asks[0].filed, Some(3));
    assert_eq!(agents.asks[0].batch, Some(3));
    // Marks are not counted: still taken while the user is asked.
    let (packet, passes) = side.packet("s1");
    side.answered(
        "s1",
        "mark_nothing_found",
        &json!({ "packet": packet, "pass": passes[1].0 }),
    );
    // Another session of the same client goes on with its count: a
    // reconnect or a new af-mcp is refused too, handed the same question.
    let (code, other) = refused(side.file("s2", 5));
    assert_eq!(code, "AF-MCP-048");
    assert_eq!(other, arguments);
    assert_eq!(side.findings(), 3);
    // review_changes tells the session the user answered.
    let review = side.answered("s1", "review", &json!({}));
    let since = review["since"].as_str().unwrap_or_default().to_owned();
    side.side
        .answer_ask(&arguments[0], af_agent::grants::Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let changes = side.answered("s1", "review_changes", &json!({ "since": since }));
    assert_eq!(
        changes["answered"][0]["request"].as_str(),
        Some(arguments[0].as_str()),
        "{changes}"
    );
    assert_eq!(changes["answered"][0]["outcome"], "allowed");
    // Go on: one more batch of the same size, then asked again.
    for n in 6..=8 {
        let reply = side.file("s1", n);
        assert!(answered(&reply), "{n}: {reply:?}");
    }
    let (code, again) = refused(side.file("s1", 9));
    assert_eq!(code, "AF-MCP-048");
    assert_eq!(again[1], "6");
    // Not now: its later findings refused, in a new session too, and what
    // it filed kept.
    side.side
        .answer_ask(&again[0], af_agent::grants::Answer::NotNow, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(refused(side.file("s1", 10)).0, "AF-MCP-049");
    assert_eq!(refused(side.file("s3", 11)).0, "AF-MCP-049");
    assert_eq!(side.findings(), 6);
    assert!(side.side.agents(true, true, None).asks.is_empty());
}

#[test]
fn a_challenges_doubts_are_counted_as_findings() {
    let mut side = Side::new();
    side.core
        .set_agent_challenges(af_agent::ChallengeSetting::WhileBuilding);
    side.side.set_findings_cap(1);
    let challenge = |side: &mut Side, n: u32| {
        let (packet, passes) = side.packet("s1");
        // SU.1 is cited in the pass that has it.
        let pass = passes
            .iter()
            .map(|(pass, _)| pass.clone())
            .find(|pass| {
                side.answered(
                    "s1",
                    "review_packet",
                    &json!({ "node": "G3", "pass": pass }),
                )["packet"]["passes"][0]["guideline_ids"]
                    .as_array()
                    .is_some_and(|ids| ids.iter().any(|id| id == "SU.1"))
            })
            .unwrap_or_else(|| panic!("no pass has SU.1"));
        side.granted(
            "s1",
            "file_finding",
            &json!({
                "packet": packet,
                "pass": pass,
                "guidelines": ["SU.1"],
                "problem": format!("Doubt {n}."),
                "doubt": "undermining"
            }),
        )
    };
    let reply = challenge(&mut side, 1);
    assert!(answered(&reply), "{reply:?}");
    assert_eq!(refused(challenge(&mut side, 2)).0, "AF-MCP-048");
}

#[test]
fn a_finding_refused_anyway_at_the_cap_asks_nothing() {
    let mut side = Side::new();
    side.side.set_findings_cap(1);
    assert!(answered(&side.file("s1", 1)));
    // At the cap, a finding the core refuses of itself (a guideline its pass
    // does not check) is refused for that, and the user is not asked.
    let (packet, passes) = side.packet("s1");
    let (code, _) = refused(side.granted(
        "s1",
        "file_finding",
        &json!({
            "packet": packet,
            "pass": passes[0].0,
            "guidelines": ["NO.SUCH.GUIDELINE"],
            "problem": "Problem 2."
        }),
    ));
    assert_ne!(code, "AF-MCP-048");
    assert!(side.side.agents(true, true, None).asks.is_empty());
    // A finding the core would take is what asks.
    assert_eq!(refused(side.file("s1", 3)).0, "AF-MCP-048");
}
