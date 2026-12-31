//! An agent's `save` on the application's side (#1045, option 2 of
//! the agent save plan, SG6 to SG8, in `ARCHITECTURE.md`): refused in the browser with a
//! code of its own and nothing asked; in the desktop asked apart from
//! reading, then handed to the shell to write, and answered with what it
//! wrote and the save state after.

use af_agent::grants::Answer;
use af_api::Core;
use af_api::agents::{AgentEvent, AgentSide, Call, Replying, SaveWritten};
use af_api::contract::{AgentNeed, EditResult, OpenResult, TextField};
use af_layout::Style;
use serde_json::{Value, json};

const AT: f64 = 1_764_000_000_000.0;
const CASE: &str = "prechecks.sacm.xmi";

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

fn call(tool: &str, session: &str) -> Call {
    Call {
        tool: tool.to_owned(),
        arguments: Some(json!({})),
        client: Some("claude-code".to_owned()),
        title: Some("Claude Code".to_owned()),
        session: Some(session.to_owned()),
        at: AT,
    }
}

fn refused(replying: Replying) -> (String, Vec<String>) {
    match replying {
        Replying::Reply(af_api::agents::Reply::Refused { code, arguments }) => (code, arguments),
        other => panic!("not refused: {other:?}"),
    }
}

fn answer(reply: af_api::agents::Reply) -> Value {
    match reply {
        af_api::agents::Reply::Answer { answer } => answer,
        af_api::agents::Reply::Refused { code, arguments } => {
            panic!("refused: {code} {arguments:?}")
        }
    }
}

/// The desktop's side, with reading allowed for the session `s1`.
fn reading() -> (Core, AgentSide) {
    let mut core = opened();
    let mut side = AgentSide::default();
    side.set_writes_files(true);
    let (code, asked) =
        refused(side.reply_or_save(&mut core, Some(CASE), "app-1", call("save", "s1")));
    assert_eq!(code, "AF-MCP-004");
    side.answer_ask(&asked[0], Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    (core, side)
}

#[test]
fn the_browser_refuses_an_agents_save_and_asks_nothing() {
    let mut core = opened();
    let mut side = AgentSide::default();
    for tool in ["save", "save_review"] {
        let reply = side.reply(&mut core, Some(CASE), "app-1", call(tool, "s1"));
        assert_eq!(
            reply,
            af_api::agents::Reply::Refused {
                code: "AF-MCP-035".to_owned(),
                arguments: Vec::new()
            },
            "{tool}"
        );
    }
    // Asked nothing, not even to read; listed as the user's other requests.
    let agents = side.agents(true, true, None);
    assert!(agents.asks.is_empty(), "{:?}", agents.asks);
    assert!(
        agents.clients[0]
            .requests
            .iter()
            .any(|request| request.tool == "save" && request.code.as_deref() == Some("AF-MCP-035"))
    );
}

#[test]
fn the_desktop_asks_to_save_apart_and_then_hands_the_save_to_the_shell() {
    let (mut core, mut side) = reading();
    let (code, asked) =
        refused(side.reply_or_save(&mut core, Some(CASE), "app-1", call("save", "s1")));
    assert_eq!(code, "AF-MCP-032");
    let agents = side.agents(true, true, None);
    assert_eq!(agents.asks.len(), 1);
    assert_eq!(agents.asks[0].need, AgentNeed::Save);
    side.answer_ask(&asked[0], Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // Allowed: the shell writes, the review alone for save_review (SG8).
    for (tool, review_only) in [("save", false), ("save_review", true)] {
        match side.reply_or_save(&mut core, Some(CASE), "app-1", call(tool, "s1")) {
            Replying::Save(asked) => {
                assert_eq!(asked.client, "Claude Code");
                assert_eq!(asked.review_only, review_only, "{tool}");
            }
            other => panic!("{tool}: {other:?}"),
        }
    }
    // Another session is asked again.
    assert_eq!(
        refused(side.reply_or_save(&mut core, Some(CASE), "app-1", call("save", "s2"))).0,
        "AF-MCP-004"
    );
}

#[test]
fn a_save_is_answered_with_what_was_written_and_the_page_is_told() {
    let (mut core, mut side) = reading();
    let (_, asked) =
        refused(side.reply_or_save(&mut core, Some(CASE), "app-1", call("save", "s1")));
    side.answer_ask(&asked[0], Answer::WhileOpen, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let _ = side.take_events();
    let save = |side: &mut AgentSide, core: &mut Core| match side.reply_or_save(
        core,
        Some(CASE),
        "app-1",
        call("save", "s1"),
    ) {
        Replying::Save(asked) => asked,
        other => panic!("{other:?}"),
    };

    // Nothing written: answered, and nothing to tell.
    let asked = save(&mut side, &mut core);
    let nothing = answer(side.saved(&core, asked, SaveWritten::default()));
    assert_eq!(
        nothing,
        json!({ "save_state": { "case_unsaved": false, "review_unsaved": false, "saved_by": "file" } })
    );
    assert!(
        !side
            .take_events()
            .iter()
            .any(|event| matches!(event, AgentEvent::Saved(_)))
    );

    // Both written.
    let asked = save(&mut side, &mut core);
    let written = SaveWritten {
        case: Some(CASE.to_owned()),
        review: Some("prechecks.review.json".to_owned()),
        refused: None,
    };
    let both = answer(side.saved(&core, asked, written));
    assert_eq!(both["case"], CASE);
    assert_eq!(both["review"], "prechecks.review.json");
    assert!(both["save_state"].is_object(), "{both}");
    let told = side.take_events();
    assert!(
        told.iter().any(|event| matches!(
            event,
            AgentEvent::Saved(saved)
                if saved.client == "Claude Code"
                    && saved.case.as_deref() == Some(CASE)
                    && saved.review.as_deref() == Some("prechecks.review.json")
        )),
        "{told:?}"
    );

    // The case written, the review refused after it: the agent hears the
    // refusal, the page what was written.
    assert!(matches!(
        core.set_text("G3", TextField::Statement, "Detected within 50 ms."),
        EditResult::Applied { .. }
    ));
    let asked = save(&mut side, &mut core);
    let written = SaveWritten {
        case: Some(CASE.to_owned()),
        review: None,
        refused: Some(af_agent::Refusal::new("AF-MCP-034", Vec::new())),
    };
    assert_eq!(
        side.saved(&core, asked, written),
        af_api::agents::Reply::Refused {
            code: "AF-MCP-034".to_owned(),
            arguments: Vec::new()
        }
    );
    assert!(side.take_events().iter().any(|event| matches!(
        event,
        AgentEvent::Saved(saved) if saved.case.as_deref() == Some(CASE) && saved.review.is_none()
    )));
    // Each save listed with the user's other requests (DL10).
    let agents = side.agents(true, true, None);
    let saves: Vec<Option<&str>> = agents.clients[0]
        .requests
        .iter()
        .filter(|request| request.tool == "save")
        .map(|request| request.code.as_deref())
        .collect();
    assert_eq!(saves.last().copied(), Some(Some("AF-MCP-034")), "{saves:?}");
}

/// Over the link a save ends no review, unlike `save_review` on a file (MF17,
/// #1945): what the session filed before it is still of the review it is
/// doing, and not an earlier review's.
#[test]
fn a_save_over_the_link_does_not_end_the_sessions_review() {
    let (mut core, mut side) = reading();
    // What the user is asked for on the way is allowed.
    let mut ask = |core: &mut Core, tool: &str, arguments: Value| -> Value {
        for _ in 0..3 {
            let call = Call {
                arguments: Some(arguments.clone()),
                ..call(tool, "s1")
            };
            match side.reply_or_save(core, Some(CASE), "app-1", call) {
                Replying::Save(asked) => {
                    let written = SaveWritten {
                        case: None,
                        review: Some("prechecks.review.json".to_owned()),
                        refused: None,
                    };
                    return answer(side.saved(core, asked, written));
                }
                Replying::Reply(af_api::agents::Reply::Refused { code, arguments })
                    if ["AF-MCP-004", "AF-MCP-009", "AF-MCP-032"].contains(&code.as_str()) =>
                {
                    side.answer_ask(&arguments[0], Answer::WhileOpen, false)
                        .unwrap_or_else(|refusal| panic!("{tool}: {code}: {refusal:?}"));
                }
                Replying::Reply(reply) => return answer(reply),
                Replying::Cited(asked) => panic!("{tool}: {asked:?}"),
            }
        }
        panic!("{tool}: still asked for");
    };
    let packet = ask(&mut core, "review_packet", json!({ "node": "G3" }));
    let pass = &packet["packet"]["passes"][0];
    let filed = ask(
        &mut core,
        "file_finding",
        json!({
            "packet": packet["packet_ref"],
            "pass": pass["id"],
            "guideline": pass["guideline_ids"][0],
            "problem": "Found first.",
        }),
    );
    assert!(filed["finding"].is_string(), "{filed}");
    let listed = |element: &Value| {
        element["findings"]
            .as_array()
            .is_some_and(|findings| findings.iter().any(|one| one["id"] == filed["finding"]))
    };
    let g3 = json!({ "id": "G3" });
    let before = ask(&mut core, "element", g3.clone());
    assert!(!listed(&before), "the session's own: {before}");
    for tool in ["save_review", "save"] {
        let saved = ask(&mut core, tool, json!({}));
        assert!(saved["save_state"].is_object(), "{tool}: {saved}");
        let after = ask(&mut core, "element", g3.clone());
        assert!(!listed(&after), "{tool} ended the review: {after}");
    }
    // On a file `save_review` ends it, and the finding is then listed.
    core.review_saved_by_agent();
    let ended = ask(&mut core, "element", g3);
    assert!(listed(&ended), "{ended}");
}

/// Each answer of `save` and `save_review` over the link is what the tool's
/// output schema says (#1129): the shape af-mcp lists, which a client may
/// validate the answer against. Asked of a shell that writes the files, and
/// of one that had nothing to write.
#[test]
fn save_and_save_review_answer_what_their_output_schemas_say() {
    let (mut core, mut side) = reading();
    let (_, asked) =
        refused(side.reply_or_save(&mut core, Some(CASE), "app-1", call("save", "s1")));
    side.answer_ask(&asked[0], Answer::WhileOpen, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    for tool in ["save", "save_review"] {
        let written = [
            SaveWritten::default(),
            SaveWritten {
                case: (tool == "save").then(|| CASE.to_owned()),
                review: Some("prechecks.review.json".to_owned()),
                refused: None,
            },
        ];
        for written in written {
            let asked = match side.reply_or_save(&mut core, Some(CASE), "app-1", call(tool, "s1")) {
                Replying::Save(asked) => asked,
                other => panic!("{tool}: {other:?}"),
            };
            let answered = answer(side.saved(&core, asked, written.clone()));
            if let Err(wrong) = af_agent::conforms::answer(tool, &answered) {
                panic!("{tool} answered {answered}, not its output schema: {wrong:?}");
            }
            let name = if tool == "save" { "review" } else { "report" };
            assert_eq!(
                answered.get(name).and_then(Value::as_str),
                written.review.as_deref(),
                "{tool}: {answered}"
            );
        }
    }
    // Of the case, as every answer is, not of a proposal the user has open
    // and types in (DL11).
    assert!(!matches!(
        core.start_proposal(None, None, AT),
        EditResult::Refused { .. }
    ));
    assert!(matches!(
        core.set_text("G3", TextField::Statement, "Typed in the proposal."),
        EditResult::Applied { .. }
    ));
    let overview = answer(side.reply(&mut core, Some(CASE), "app-1", call("case_overview", "s1")));
    let asked = match side.reply_or_save(&mut core, Some(CASE), "app-1", call("save_review", "s1"))
    {
        Replying::Save(asked) => asked,
        other => panic!("{other:?}"),
    };
    let saved = answer(side.saved(&core, asked, SaveWritten::default()));
    assert_eq!(saved["of"], overview["of"], "{saved}");
}

/// A tool of the application's own, which af-mcp passes on (MF28).
#[test]
fn a_tool_the_application_answers_itself_is_under_the_same_grants() {
    let core = opened();
    let mut side = AgentSide::default();
    let mut permit = |files| side.permit(&core, &call("notes", "s1"), files);
    let refusal = permit(false).expect_err("nothing is granted yet");
    assert_eq!(refusal.code, "AF-MCP-004");
    let asked = side.agents(true, true, None);
    assert_eq!(asked.asks.len(), 1);
    assert_eq!(asked.asks[0].need, AgentNeed::Read);
    let request = &asked.clients[0].requests[0];
    assert_eq!(request.tool, "notes");
    assert_eq!(request.code.as_deref(), Some("AF-MCP-004"));
    let allow = |side: &mut AgentSide, asked: &str| {
        side.answer_ask(asked, Answer::Once, false)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    };
    allow(&mut side, &refusal.arguments[0]);
    assert!(side.permit(&core, &call("notes", "s1"), false).is_ok());
    // To file is asked apart, and another session is asked again.
    let filing = side
        .permit(&core, &call("notes", "s1"), true)
        .expect_err("it may not file");
    assert_eq!(side.agents(true, true, None).asks[0].need, AgentNeed::File);
    allow(&mut side, &filing.arguments[0]);
    assert!(side.permit(&core, &call("notes", "s1"), true).is_ok());
    let other = side
        .permit(&core, &call("notes", "s2"), false)
        .expect_err("another session");
    assert_eq!(other.code, "AF-MCP-004");
    assert_eq!(side.agents(true, true, None).asks[0].id, other.arguments[0]);
}

/// A grant is for a session, and the question says who asks.
#[test]
fn a_tool_of_the_applications_own_needs_a_session_and_is_asked_by_its_title() {
    let core = opened();
    let mut side = AgentSide::default();
    for session in [None, Some(String::new())] {
        let unnamed = Call {
            session,
            ..call("notes", "s1")
        };
        let refusal = side
            .permit(&core, &unnamed, false)
            .expect_err("it names no session");
        assert_eq!(refusal.code, "AF-MCP-011");
        assert_eq!(refusal.arguments, ["session"]);
    }
    assert!(side.agents(true, true, None).asks.is_empty());
    let titled = Call {
        title: Some("Scripted agent".to_owned()),
        ..call("notes", "s1")
    };
    let _ = side.permit(&core, &titled, false);
    // One that names no session does not rename who asks.
    let other = Call {
        title: Some("Another".to_owned()),
        session: None,
        ..titled
    };
    let _ = side.permit(&core, &other, false);
    assert_eq!(
        side.agents(true, true, None).asks[0].title.as_deref(),
        Some("Scripted agent")
    );
}
