//! An agent reads what a change affects, and suggests a decision (WC11,
//! #1489): it needs the user's change file and grants, it decides nothing,
//! and the person accepts it, decides otherwise or dismisses it.

use af_api::Core;
use af_api::agents::{AgentSide, Call, Reply};
use af_api::contract::{
    ChangeReport, ChangeVerdict, ChangesOpened, EditResult, OpenResult, RecoveryCopy, ReviewResult,
};
use af_layout::Style;
use serde_json::{Value, json};

fn repository(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    let case = repository("sacm/assurance-forge-braking-example.sacm.xmi");
    assert!(matches!(core.open(&case), OpenResult::Opened { .. }));
    core
}

struct Side {
    core: Core,
    side: AgentSide,
}

impl Side {
    fn new() -> Side {
        Side {
            core: opened(),
            side: AgentSide::default(),
        }
    }

    fn change(&mut self) {
        let file = repository("changes/braking-baseline-4.3.changes.json");
        assert_eq!(self.core.open_changes(&file), ChangesOpened::Opened);
    }

    /// `tool` answered, or its refusal's code, once the user let the client
    /// do what it asks.
    fn call(&mut self, tool: &str, arguments: &Value) -> Result<Value, String> {
        loop {
            let call = Call {
                tool: tool.to_owned(),
                arguments: Some(arguments.clone()),
                client: Some("Claude Code".to_owned()),
                title: None,
                session: Some("s1".to_owned()),
                at: 4.0,
            };
            match self
                .side
                .reply(&mut self.core, Some("brake.sacm.xmi"), "app-1", call)
            {
                Reply::Answer { answer } => return Ok(answer),
                Reply::Refused { code, arguments }
                    if code == "AF-MCP-004" || code == "AF-MCP-009" =>
                {
                    self.side
                        .answer_ask(&arguments[0], af_agent::grants::Answer::Once, false)
                        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
                }
                Reply::Refused { code, .. } => return Err(code),
            }
        }
    }

    fn read(&mut self, report: &str) -> Value {
        let impact = self
            .call("change_impact", &json!({}))
            .unwrap_or_else(|code| panic!("{code}"));
        impact["reports"]
            .as_array()
            .and_then(|all| all.iter().find(|each| each["report"] == report))
            .unwrap_or_else(|| panic!("no {report}: {impact}"))
            .clone()
    }

    fn suggest(&mut self, report: &str, question: &Value, reason: &str) -> Result<Value, String> {
        self.call(
            "suggest_decision",
            &json!({ "report": report, "question": question, "verdict": "still_valid", "reason": reason }),
        )
    }

    fn shown(&self, report: &str) -> ChangeReport {
        self.core
            .change_impact()
            .and_then(|impact| {
                impact
                    .reports
                    .into_iter()
                    .find(|each| each.artifact == report)
            })
            .unwrap_or_else(|| panic!("no {report}"))
    }
}

#[test]
fn an_agent_reads_what_a_change_affects_and_suggests_and_the_person_decides() {
    let mut side = Side::new();
    assert_eq!(
        side.call("change_impact", &json!({})),
        Err("AF-MCP-050".to_owned())
    );
    assert_eq!(
        side.suggest("ART_FIT", &json!("x"), "Why."),
        Err("AF-MCP-050".to_owned())
    );
    side.change();
    let case = side.core.write();

    let read = side.read("ART_FIT");
    assert_eq!(read["state"], "look_again", "{read}");
    assert_eq!(read["covers"][0]["examined"], json!(["4.2"]), "{read}");
    assert_eq!(read["covers"][0]["now"], "4.3", "{read}");
    assert!(read["cited_by"][0]["identifier"].is_string(), "{read}");
    assert!(read["cited_for"][0]["identifier"].is_string(), "{read}");
    assert!(read["rests"].as_u64() > Some(0), "{read}");
    // What is not known is said to be, and has nothing to decide.
    let unknown = side.read("ART_FR");
    assert_eq!(unknown["state"], "not_known", "{unknown}");
    assert!(unknown.get("question").is_none(), "{unknown}");

    let question = read["question"].clone();
    for (report, question, reason, code) in [
        ("ART_FR", &question, "Why.", "AF-REVIEW-061"),
        ("ART_FIT", &json!("else"), "Why.", "AF-REVIEW-064"),
        ("ART_FIT", &question, " ", "AF-REVIEW-066"),
    ] {
        assert_eq!(side.suggest(report, question, reason), Err(code.to_owned()));
    }
    assert_eq!(side.shown("ART_FIT").suggestion, None);
    let filed = side
        .suggest("ART_FIT", &question, "Logging only.")
        .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(filed["report"], "ART_FIT");

    // It waits: nothing is decided, and neither the case is changed.
    let shown = side.shown("ART_FIT");
    assert_eq!(shown.decision, None);
    let suggestion = shown.suggestion.unwrap_or_else(|| panic!("waits"));
    assert_eq!(suggestion.client, "Claude Code");
    assert_eq!(suggestion.reason, "Logging only.");
    assert_eq!(side.core.write(), case);
    assert_eq!(side.read("ART_FIT")["suggestion"]["verdict"], "still_valid");
    assert_eq!(
        side.core.review().and_then(|review| review.suggestions),
        Some(1)
    );

    // Accepted, the decision is the person's, and says whose words it has.
    let decided = side.core.decide_change(
        "ART_FIT",
        &shown.question,
        ChangeVerdict::StillValid,
        Some("Logging only."),
        Some("Bo"),
        5.0,
    );
    assert!(matches!(decided, ReviewResult::Done { .. }), "{decided:?}");
    let shown = side.shown("ART_FIT");
    assert_eq!(shown.suggestion, None);
    let decision = shown.decision.unwrap_or_else(|| panic!("decided"));
    assert_eq!(decision.by.as_deref(), Some("Bo"));
    assert_eq!(decision.suggested_by.as_deref(), Some("Claude Code"));
    assert_eq!(side.read("ART_FIT")["decision"]["by"], "Bo");
    assert_eq!(
        side.suggest("ART_FIT", &question, "Else."),
        Err("AF-REVIEW-065".to_owned())
    );
}

#[test]
fn a_suggestion_is_dismissed_and_kept_by_the_recovery_copy() {
    let mut side = Side::new();
    side.change();
    let question = side.read("ART_DFA")["question"].clone();
    side.suggest("ART_DFA", &question, "Why.")
        .unwrap_or_else(|code| panic!("{code}"));

    let copy = match side.core.recovery_copy("brake.sacm.xmi", 6.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = Side::new();
    assert!(!matches!(
        again.core.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    again.change();
    let shown = again.shown("ART_DFA");
    assert!(shown.suggestion.is_some());

    let gone = again.core.dismiss_suggestion("ART_DFA", &shown.question);
    assert!(matches!(gone, ReviewResult::Done { .. }), "{gone:?}");
    let shown = again.shown("ART_DFA");
    assert_eq!((shown.suggestion, shown.decision), (None, None));
    assert!(matches!(
        again.core.dismiss_suggestion("ART_DFA", &shown.question),
        ReviewResult::Refused { ref code, .. } if code == "AF-REVIEW-067"
    ));
}

#[test]
fn the_reports_are_paged_and_a_page_is_of_one_change() {
    let mut side = Side::new();
    side.change();
    let mut seen = Vec::new();
    let mut cursor = Value::Null;
    loop {
        let page = side
            .call("change_impact", &json!({ "limit": 4, "cursor": cursor }))
            .unwrap_or_else(|code| panic!("{code}"));
        let reports = page["reports"].as_array().cloned().unwrap_or_default();
        assert!(reports.len() <= 4);
        seen.extend(reports.iter().map(|each| each["report"].clone()));
        match page.get("next") {
            Some(next) => cursor = next.clone(),
            None => break,
        }
    }
    let all = side
        .core
        .change_impact()
        .map_or(0, |impact| impact.reports.len());
    assert_eq!(seen.len(), all);
    assert!(all > 4, "setup");

    let other = String::from_utf8(repository("changes/braking-baseline-4.3.changes.json"))
        .unwrap_or_else(|error| panic!("setup: {error}"))
        .replace("Design baseline 4.3", "Design baseline 4.4");
    side.core.open_changes(other.as_bytes());
    assert_eq!(
        side.call("change_impact", &json!({ "limit": 4, "cursor": cursor })),
        Err("AF-MCP-012".to_owned())
    );
}
