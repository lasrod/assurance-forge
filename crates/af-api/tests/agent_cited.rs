//! An agent's `cited_file` on the application's side (#1025, MF26 and
//! DL22 in `ARCHITECTURE.md`): refused in the browser with a code of its
//! own and nothing asked; in the desktop the node's location checked first,
//! then asked apart from reading, then handed to the shell with the case's
//! folder, for af-mcp to read inside its allowed folders.

use af_agent::grants::Answer;
use af_api::Core;
use af_api::agents::{AgentSide, Call, Reply, Replying};
use af_api::contract::{AgentNeed, OpenResult};
use af_layout::Style;
use serde_json::{Value, json};

const AT: f64 = 1_764_000_000_000.0;
const CASE: &str = "cited.sacm.xmi";

fn opened() -> Core {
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
    core
}

fn call(session: &str, arguments: Value) -> Call {
    Call {
        tool: "cited_file".to_owned(),
        arguments: Some(arguments),
        client: Some("claude-code".to_owned()),
        title: Some("Claude Code".to_owned()),
        session: Some(session.to_owned()),
        at: AT,
    }
}

fn refused(replying: Replying) -> (String, Vec<String>) {
    match replying {
        Replying::Reply(Reply::Refused { code, arguments }) => (code, arguments),
        other => panic!("not refused: {other:?}"),
    }
}

fn cited(replying: Replying) -> af_api::agents::CitedAsked {
    match replying {
        Replying::Cited(asked) => asked,
        other => panic!("not handed to the shell: {other:?}"),
    }
}

/// The desktop's side, with reading the case allowed for the session `s1`.
fn reading() -> (Core, AgentSide) {
    let mut core = opened();
    let mut side = AgentSide::default();
    side.set_writes_files(true);
    let (code, asked) = refused(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn1" })),
    ));
    assert_eq!(code, "AF-MCP-004");
    side.answer_ask(&asked[0], Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    (core, side)
}

#[test]
fn the_browser_refuses_a_cited_file_and_asks_nothing() {
    let mut core = opened();
    let mut side = AgentSide::default();
    let reply = side.reply(
        &mut core,
        Some(CASE),
        "web-1",
        call("s1", json!({ "node": "Sn1" })),
    );
    assert_eq!(
        reply,
        Reply::Refused {
            code: "AF-MCP-037".to_owned(),
            arguments: Vec::new()
        }
    );
    // Asked nothing, not even to read; listed with the client's requests.
    let agents = side.agents(true, true, None);
    assert!(agents.asks.is_empty(), "{:?}", agents.asks);
    assert!(agents.clients[0].requests.iter().any(|request| {
        request.tool == "cited_file" && request.code.as_deref() == Some("AF-MCP-037")
    }));
}

#[test]
fn the_desktop_asks_once_apart_from_reading_then_hands_the_location_to_the_shell() {
    let (mut core, mut side) = reading();
    let (code, asked) = refused(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn1" })),
    ));
    assert_eq!(code, "AF-MCP-036");
    let agents = side.agents(true, true, None);
    assert_eq!(agents.asks.len(), 1);
    assert_eq!(agents.asks[0].need, AgentNeed::CitedFiles);
    // Asked once: the same question while it waits.
    assert_eq!(
        refused(side.reply_or_save(
            &mut core,
            Some(CASE),
            "app-1",
            call("s1", json!({ "node": "C1" })),
        )),
        ("AF-MCP-036".to_owned(), asked.clone())
    );
    side.answer_ask(&asked[0], Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // Allowed: the location, for the shell to give the case's folder with.
    let handed = cited(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn1" })),
    ));
    assert_eq!(handed.located.node, "Sn1");
    assert_eq!(handed.located.resource, "RES_text");
    assert_eq!(handed.located.location, "evidence/report.txt");
    assert_eq!(handed.located.of.case, CASE);
    let reply = side.cited(&core, handed, Some("C:/cases".to_owned()));
    let Reply::Answer { answer } = reply else {
        panic!("{reply:?}")
    };
    assert_eq!(answer["folder"], "C:/cases", "{answer}");
    assert_eq!(answer["location"], "evidence/report.txt", "{answer}");
    // A Context's file too.
    let context = cited(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "C1" })),
    ));
    assert_eq!(context.located.location, "context/operating.md");
    // For this session: another session is asked again, from reading on.
    assert_eq!(
        refused(side.reply_or_save(
            &mut core,
            Some(CASE),
            "app-1",
            call("s2", json!({ "node": "Sn1" })),
        ))
        .0,
        "AF-MCP-004"
    );
    // Gone with the case.
    side.case_changed();
    let (code, _) = refused(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn1" })),
    ));
    assert_eq!(code, "AF-MCP-004");
}

/// `reply`, the browser's, called by a shell that has files once the user
/// allowed the files: the location handed back with no folder, never the
/// browser's refusal recorded in the desktop.
#[test]
fn reply_with_files_hands_the_location_back_and_records_no_browser_refusal() {
    let (mut core, mut side) = reading();
    let (_, asked) = refused(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn1" })),
    ));
    side.answer_ask(&asked[0], Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let reply = side.reply(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn1" })),
    );
    let Reply::Answer { answer } = reply else {
        panic!("{reply:?}")
    };
    assert_eq!(answer["location"], "evidence/report.txt", "{answer}");
    assert!(answer.get("folder").is_none(), "{answer}");
    let agents = side.agents(true, true, None);
    assert!(
        !agents.clients[0]
            .requests
            .iter()
            .any(|request| request.code.as_deref() == Some("AF-MCP-037")),
        "{:?}",
        agents.clients[0].requests
    );
}

#[test]
fn while_this_case_is_open_and_not_now() {
    let (mut core, mut side) = reading();
    let (_, asked) = refused(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn1" })),
    ));
    side.answer_ask(&asked[0], Answer::WhileOpen, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // Every session of the client that may read the case.
    let (code, read) = refused(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s2", json!({ "node": "Sn1" })),
    ));
    assert_eq!(code, "AF-MCP-004");
    side.answer_ask(&read[0], Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let _ = cited(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s2", json!({ "node": "Sn1" })),
    ));
    // Not now: refused until the case is opened again; reading stays.
    side.case_changed();
    let (_, read) = refused(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn1" })),
    ));
    side.answer_ask(&read[0], Answer::WhileOpen, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let (_, files) = refused(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn1" })),
    ));
    side.answer_ask(&files[0], Answer::NotNow, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        refused(side.reply_or_save(
            &mut core,
            Some(CASE),
            "app-1",
            call("s1", json!({ "node": "Sn1" })),
        ))
        .0,
        "AF-MCP-045"
    );
    let element = side.reply(
        &mut core,
        Some(CASE),
        "app-1",
        Call {
            tool: "element".to_owned(),
            ..call("s1", json!({ "id": "Sn1" }))
        },
    );
    assert!(matches!(element, Reply::Answer { .. }), "{element:?}");
}

#[test]
fn a_node_that_cites_no_file_here_is_refused_before_the_user_is_asked() {
    let (mut core, mut side) = reading();
    for (arguments, code, arguments_back) in [
        (json!({ "node": "G1" }), "AF-MCP-038", vec!["G1"]),
        (json!({ "node": "Sn7" }), "AF-MCP-039", vec!["Sn7"]),
        (
            json!({ "node": "Sn1", "resource": "RES_data" }),
            "AF-MCP-039",
            vec!["Sn1", "RES_data"],
        ),
        (
            json!({ "node": "Sn6" }),
            "AF-MCP-040",
            vec!["Sn6", "RES_text", "RES_data"],
        ),
        (
            json!({ "node": "Sn4" }),
            "AF-MCP-041",
            vec!["Sn4", "RES_web"],
        ),
        (json!({ "node": "Nope" }), "AF-REVIEW-001", vec!["Nope"]),
    ] {
        let (given, back) =
            refused(side.reply_or_save(&mut core, Some(CASE), "app-1", call("s1", arguments)));
        assert_eq!(
            (given.as_str(), back),
            (
                code,
                arguments_back
                    .iter()
                    .map(|each| (*each).to_owned())
                    .collect::<Vec<_>>()
            )
        );
    }
    // None of them asked the user to read files.
    assert!(side.agents(true, true, None).asks.is_empty());
    // A resource named of several is the one read.
    let (code, _) = refused(side.reply_or_save(
        &mut core,
        Some(CASE),
        "app-1",
        call("s1", json!({ "node": "Sn6", "resource": "RES_data" })),
    ));
    assert_eq!(code, "AF-MCP-036");
}

#[test]
fn on_a_file_the_core_gives_the_location_and_refuses_what_is_no_file() {
    let mut core = opened();
    let context = af_api::AgentContext {
        answerer: "file-1-1",
        case: CASE,
        client: Some("scripted"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::FILE,
    };
    let asked = |node: &str| {
        af_agent::Request::CitedFile(af_agent::CitedFileRequest {
            node: node.to_owned(),
            resource: None,
            from_line: None,
            from_byte: None,
            limit: None,
        })
    };
    match core.answer(asked("Sn2"), context) {
        Ok(af_agent::Answer::Cited(located)) => {
            assert_eq!(located.location, "evidence/results.md#run-0412");
            assert_eq!(located.folder, None);
        }
        other => panic!("{other:?}"),
    }
    let refused = core
        .answer(asked("Sn4"), context)
        .err()
        .map(|refusal| refusal.code);
    assert_eq!(refused.as_deref(), Some("AF-MCP-041"));
}

#[test]
fn a_pass_session_reading_a_requested_nodes_file_is_seen_without_taking_the_request() {
    use af_api::contract::{FileReading, ReviewAsk, ReviewScope};
    let (mut core, mut side) = reading();
    side.tell(
        Some(&ReviewAsk {
            id: "R1".to_owned(),
            scope: ReviewScope::Element,
            nodes: vec!["Sn1".to_owned()],
            at: AT,
        }),
        None,
    );
    let read = |core: &mut Core, side: &mut AgentSide| {
        side.reply_or_save(core, Some(CASE), "app-1", call("s1", json!({"node":"Sn1"})))
    };
    let (code, asked) = refused(read(&mut core, &mut side));
    assert_eq!(code, "AF-MCP-036");
    assert_eq!(
        side.agents(true, true, None)
            .activity
            .and_then(|activity| activity.reading),
        None
    );
    side.answer_ask(&asked[0], Answer::Once, false)
        .unwrap_or_else(|error| panic!("{error:?}"));
    let handed = cited(read(&mut core, &mut side));
    let _ = side.cited(&core, handed, Some("C:/cases".to_owned()));
    let activity = side
        .agents(true, true, None)
        .activity
        .unwrap_or_else(|| panic!("no activity"));
    assert_eq!(activity.node.as_deref(), Some("Sn1"));
    assert_eq!(activity.reading, Some(FileReading::Requested));
}
