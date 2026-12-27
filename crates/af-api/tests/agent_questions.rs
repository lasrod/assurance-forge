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

/// The dialog lists each client with a permission, with all it may do
/// (DL10): one whose first call is not among the requests listed too, and
/// no longer once what it was allowed ended.
#[test]
fn a_client_with_a_permission_is_listed_with_all_it_may_do() {
    use af_agent::grants::{Answer, Need};
    let path = format!(
        "{}/../../testdata/cited/cited.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    let mut side = AgentSide::default();
    side.set_writes_files(true);
    let mut call = |side: &mut AgentSide, tool: &str, arguments: serde_json::Value| {
        let call = Call {
            tool: tool.to_owned(),
            arguments: Some(arguments),
            client: Some("c".to_owned()),
            title: Some("Agent C".to_owned()),
            session: Some("s1".to_owned()),
            at: 1_764_000_000_000.0,
        };
        let _ = side.reply_or_save(&mut core, Some("cited.sacm.xmi"), "app-1", call);
    };
    let allowed = |side: &mut AgentSide, need: Need| {
        let ask = side.agents(true, true, None).asks[0].id.clone();
        assert_eq!(side.waiting(&ask).map(|ask| ask.need), Some(need));
        assert!(side.answer_ask(&ask, Answer::Once, false).is_ok());
    };
    let listed = |side: &AgentSide| -> Vec<(String, Option<String>, [bool; 4], usize)> {
        let clients = side.agents(true, true, None).clients;
        clients
            .into_iter()
            .map(|each| {
                let may = [each.reads, each.files, each.saves, each.cited_files];
                (each.name, each.title, may, each.requests.len())
            })
            .collect()
    };
    let row = |may: [bool; 4], requests: usize| {
        vec![("c".to_owned(), Some("Agent C".to_owned()), may, requests)]
    };
    call(
        &mut side,
        "review_changes",
        serde_json::json!({ "since": "x" }),
    );
    assert!(listed(&side).is_empty(), "it may do nothing yet");
    allowed(&mut side, Need::Read);
    assert_eq!(listed(&side), row([true, false, false, false], 0));
    side.session_ended("s1");
    assert!(listed(&side).is_empty());

    call(&mut side, "review", serde_json::json!({}));
    allowed(&mut side, Need::Read);
    call(&mut side, "save", serde_json::json!({}));
    allowed(&mut side, Need::Save);
    assert_eq!(listed(&side), row([true, false, true, false], 2));
    call(
        &mut side,
        "cited_file",
        serde_json::json!({ "node": "Sn1" }),
    );
    allowed(&mut side, Need::CitedFiles);
    assert_eq!(listed(&side), row([true, false, true, true], 3));
    side.session_ended("s1");
    assert_eq!(listed(&side), row([false; 4], 3));
}

/// A row says what is enforced (DL10): reading refused in one session, the
/// calls of the session allowed before are refused too, and the row says so;
/// a client with no request listed and nothing it may do has none.
#[test]
fn a_client_refused_reading_in_one_session_is_shown_as_it_is_refused() {
    use af_agent::grants::Answer;
    let path = format!(
        "{}/../../testdata/cited/cited.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    let mut call = |side: &mut AgentSide, session: &str, tool: &str| {
        let arguments = match tool {
            "review_changes" => serde_json::json!({ "since": "x" }),
            "cited_file" => serde_json::json!({ "node": "Sn1" }),
            "mark_nothing_found" => serde_json::json!({ "packet": "x" }),
            _ => serde_json::json!({}),
        };
        let call = Call {
            tool: tool.to_owned(),
            arguments: Some(arguments),
            client: Some("c".to_owned()),
            title: None,
            session: Some(session.to_owned()),
            at: 1_764_000_000_000.0,
        };
        match side.reply_or_save(&mut core, Some("cited.sacm.xmi"), "app-1", call) {
            af_api::agents::Replying::Reply(Reply::Refused { code, arguments }) => {
                (code, arguments)
            }
            _ => (String::new(), Vec::new()),
        }
    };
    let rows = |side: &AgentSide| -> Vec<[bool; 5]> {
        let clients = side.agents(true, true, None).clients;
        let may = clients.iter().map(|each| {
            [
                each.reads,
                each.files,
                each.saves,
                each.cited_files,
                each.library,
            ]
        });
        may.collect()
    };
    let answered = |side: &mut AgentSide, asked: &(String, Vec<String>), answer: Answer| {
        assert!(
            side.answer_ask(&asked.1[0], answer, true).is_ok(),
            "{asked:?}"
        );
    };

    // Nothing listed: polls alone.
    let mut side = AgentSide::default();
    let first = call(&mut side, "s1", "review_changes");
    let second = call(&mut side, "s2", "review_changes");
    answered(&mut side, &first, Answer::Once);
    assert_eq!(rows(&side), [[true, false, false, false, true]]);
    answered(&mut side, &second, Answer::NotNow);
    assert_eq!(call(&mut side, "s1", "review_changes").0, "AF-MCP-005");
    assert_eq!(rows(&side), <[[bool; 5]; 0]>::default());

    // Saving, cited files and filing allowed the first session.
    let mut side = AgentSide::default();
    side.set_writes_files(true);
    let first = call(&mut side, "s1", "review");
    let second = call(&mut side, "s2", "review");
    answered(&mut side, &first, Answer::Once);
    let filing = "mark_nothing_found";
    for tool in ["save", "cited_file", filing] {
        let asked = call(&mut side, "s1", tool);
        answered(&mut side, &asked, Answer::Once);
    }
    assert_eq!(rows(&side), [[true; 5]]);
    answered(&mut side, &second, Answer::NotNow);
    for tool in ["save", "cited_file", filing] {
        assert_eq!(call(&mut side, "s1", tool).0, "AF-MCP-005", "{tool}");
    }
    assert_eq!(rows(&side), [[false; 5]]);
}
