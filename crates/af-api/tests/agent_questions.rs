//! The page is told of each question an agent's call asks (DL6), also when
//! as many wait already as one client may have (#1761).

use af_agent::grants::WAITING_PER_CLIENT;
use af_api::Core;
use af_api::agents::{AgentEvent, AgentSide, Call, Reply};
use af_api::contract::OpenResult;
use af_layout::Style;

#[test]
fn a_question_that_takes_the_place_of_another_is_told_to_the_page() {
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
    let mut side = AgentSide::default();
    // `review_changes` is not listed among a client's requests (DL10), so
    // the question alone has the page told.
    let mut asked = |side: &mut AgentSide, session: usize| {
        let call = Call {
            tool: "review_changes".to_owned(),
            arguments: Some(serde_json::json!({ "since": "x" })),
            client: Some("claude-code".to_owned()),
            title: None,
            session: Some(format!("s{session}")),
            at: 1_764_000_000_000.0,
        };
        let reply = side.reply(&mut core, Some("prechecks.sacm.xmi"), "app-1", call);
        assert!(
            matches!(&reply, Reply::Refused { code, .. } if code == "AF-MCP-004"),
            "{reply:?}"
        );
        side.take_events()
            .iter()
            .any(|event| matches!(event, AgentEvent::Changed))
    };
    for session in 0..=WAITING_PER_CLIENT {
        assert!(asked(&mut side, session), "{session}");
    }
    // Asked again, the same question: nothing new to tell.
    assert!(!asked(&mut side, WAITING_PER_CLIENT));
    let waiting = side.agents(true, true, None).asks;
    assert_eq!(waiting.len(), WAITING_PER_CLIENT);
    assert_eq!(waiting[0].id, "A2");
}

/// A question is shown with the title of the session that asks it, whatever
/// another session of a client of the same name calls itself later (#1815).
#[test]
fn a_question_keeps_the_title_of_the_session_that_asked() {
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
    let mut side = AgentSide::default();
    let mut call = |side: &mut AgentSide, tool: &str, session: &str, title: Option<&str>| {
        let call = Call {
            tool: tool.to_owned(),
            arguments: Some(serde_json::json!({})),
            client: Some("c".to_owned()),
            title: title.map(str::to_owned),
            session: Some(session.to_owned()),
            at: 1_764_000_000_000.0,
        };
        let _ = side.reply(&mut core, Some("prechecks.sacm.xmi"), "app-1", call);
    };
    let titles = |side: &AgentSide| -> Vec<Option<String>> {
        let asks = side.agents(true, true, None).asks;
        asks.into_iter().map(|ask| ask.title).collect()
    };
    call(&mut side, "review", "s1", Some("Agent A"));
    call(&mut side, "status", "s2", Some("Agent B"));
    assert_eq!(titles(&side), [Some("Agent A".to_owned())]);
    // One that gives no title is not shown under another's.
    call(&mut side, "review", "s3", None);
    call(&mut side, "review", "s2", Some("Agent B"));
    assert_eq!(
        titles(&side),
        [Some("Agent A".to_owned()), None, Some("Agent B".to_owned())]
    );
}
