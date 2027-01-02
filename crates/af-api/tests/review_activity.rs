//! Where the agent is (step 2 of `docs/roadmap/review-progress.md`): the
//! application measures what agents do on the user's active review request
//! from the calls it answers, and gives it to the page with the agents:
//! the request, the client, when it was picked up, the last call's time,
//! and the node of the last `review_packet` or filing. Ids and times only
//! (DL10). The desktop's link and the web page's worker both answer through
//! [`AgentSide`], so this is what each shell gives its page.

use af_api::Core;
use af_api::agents::{AgentSide, Call, Reply};
use af_api::contract::{OpenResult, ReviewActivity, ReviewAsk, ReviewResult, ReviewScope};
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

/// The user asks for a review of `nodes` at `at`, and the page tells the
/// link, as it does on every request: the request as told.
fn ask(core: &mut Core, side: &mut AgentSide, nodes: &[&str], at: f64) -> ReviewAsk {
    let nodes: Vec<String> = nodes.iter().map(|node| (*node).to_owned()).collect();
    let id = match core.ask_review(ReviewScope::Element, nodes.clone(), None, at) {
        ReviewResult::Done {
            finding: Some(id), ..
        } => id,
        other => panic!("{other:?}"),
    };
    let asked = ReviewAsk {
        id,
        scope: ReviewScope::Element,
        nodes,
        at,
    };
    side.tell(Some(&asked), None);
    asked
}

/// A client's call at `at`, as af-mcp sends it over the link, as it is
/// answered: nothing asked of the user is answered.
fn send(
    core: &mut Core,
    side: &mut AgentSide,
    session: &str,
    tool: &str,
    arguments: Value,
    at: f64,
) -> Reply {
    side.reply(
        core,
        Some(CASE),
        "app-1",
        Call {
            tool: tool.to_owned(),
            arguments: Some(arguments),
            client: Some("claude-code".to_owned()),
            title: Some("Claude Code".to_owned()),
            session: Some(session.to_owned()),
            at,
        },
    )
}

/// The code `reply` was refused with.
fn refused(reply: Reply) -> (String, Vec<String>) {
    match reply {
        Reply::Refused { code, arguments } => (code, arguments),
        Reply::Answer { answer } => panic!("answered: {answer}"),
    }
}

/// A client's call at `at`, as af-mcp sends it over the link; the core's
/// questions to read and to file answered as the user would (Once).
fn call(
    core: &mut Core,
    side: &mut AgentSide,
    session: &str,
    tool: &str,
    arguments: Value,
    at: f64,
) -> Result<Value, String> {
    let send = |core: &mut Core, side: &mut AgentSide| {
        side.reply(
            core,
            Some(CASE),
            "app-1",
            Call {
                tool: tool.to_owned(),
                arguments: Some(arguments.clone()),
                client: Some("claude-code".to_owned()),
                title: Some("Claude Code".to_owned()),
                session: Some(session.to_owned()),
                at,
            },
        )
    };
    for _ in 0..3 {
        match send(core, side) {
            Reply::Answer { answer } => return Ok(answer),
            Reply::Refused { code, arguments } if code == "AF-MCP-004" || code == "AF-MCP-009" => {
                side.answer_ask(&arguments[0], af_agent::grants::Answer::Once, false)
                    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
            }
            Reply::Refused { code, .. } => return Err(code),
        }
    }
    panic!("{tool}: still asking");
}

fn activity(side: &AgentSide) -> Option<ReviewActivity> {
    side.agents(true, true, None).activity
}

/// A packet of `node`: its reference and its first pass, with that pass's
/// first guideline.
fn packet(
    core: &mut Core,
    side: &mut AgentSide,
    session: &str,
    node: &str,
    at: f64,
) -> (Value, Value, Value) {
    let answer = call(
        core,
        side,
        session,
        "review_packet",
        json!({ "node": node }),
        at,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let pass = &answer["packet"]["passes"][0];
    (
        answer["packet_ref"].clone(),
        pass["id"].clone(),
        pass["guideline_ids"][0].clone(),
    )
}

#[test]
fn nothing_is_said_before_an_agent_calls_for_the_request() {
    let mut core = opened();
    let mut side = AgentSide::default();
    // Reads before any request: nothing to be active on.
    call(
        &mut core,
        &mut side,
        "s1",
        "element",
        json!({ "id": "G3" }),
        AT - 10.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(activity(&side), None);
    ask(&mut core, &mut side, &["G3"], AT);
    assert_eq!(activity(&side), None, "asked, not picked up");
    // A poll, a read by a session that never took the request, and a
    // packet of a node it does not cover are not for it.
    call(&mut core, &mut side, "s1", "status", json!({}), AT + 1.0)
        .unwrap_or_else(|code| panic!("{code}"));
    call(
        &mut core,
        &mut side,
        "s1",
        "argument_tree",
        json!({}),
        AT + 2.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    packet(&mut core, &mut side, "s1", "G2", AT + 3.0);
    // Nor a call made before the request was, arriving after.
    packet(&mut core, &mut side, "s1", "G3", AT - 5.0);
    assert_eq!(activity(&side), None);
}

#[test]
fn a_session_that_takes_the_request_picks_it_up_and_its_calls_are_activity() {
    let mut core = opened();
    let mut side = AgentSide::default();
    let asked = ask(&mut core, &mut side, &["G3", "G5"], AT);
    call(
        &mut core,
        &mut side,
        "s1",
        "review_request",
        json!({}),
        AT + 100.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(
        activity(&side),
        Some(ReviewActivity {
            request: asked.id.clone(),
            asked: AT,
            client: "claude-code".to_owned(),
            title: Some("Claude Code".to_owned()),
            picked_up: AT + 100.0,
            last: AT + 100.0,
            node: None,
            reading: None,
            nodes: Vec::new(),
        })
    );
    // Any call of the session that took it: a read of the tree too.
    call(
        &mut core,
        &mut side,
        "s1",
        "argument_tree",
        json!({}),
        AT + 200.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let read = activity(&side).unwrap_or_else(|| panic!("activity"));
    assert_eq!(
        (read.picked_up, read.last, read.node),
        (AT + 100.0, AT + 200.0, None)
    );
    // A packet names the node it is on, even of a node outside the request
    // by the session on it; the node said is only ever one of the request's.
    packet(&mut core, &mut side, "s1", "G5", AT + 300.0);
    assert_eq!(
        activity(&side).and_then(|read| read.node),
        Some("G5".to_owned())
    );
    packet(&mut core, &mut side, "s1", "G2", AT + 400.0);
    let read = activity(&side).unwrap_or_else(|| panic!("activity"));
    assert_eq!((read.last, read.node.as_deref()), (AT + 400.0, Some("G5")));
}

#[test]
fn a_pass_reviewer_that_never_took_the_request_is_heard_on_its_nodes() {
    let mut core = opened();
    let mut side = AgentSide::default();
    let asked = ask(&mut core, &mut side, &["G3", "G5"], AT);
    // In a process of its own: a packet of the request's node, then a
    // finding filed from it.
    let (reference, pass, guideline) = packet(&mut core, &mut side, "pass-1", "G3", AT + 50.0);
    let read = activity(&side).unwrap_or_else(|| panic!("activity"));
    assert_eq!(
        (read.request.as_str(), read.picked_up, read.node.as_deref()),
        (asked.id.as_str(), AT + 50.0, Some("G3"))
    );
    let (g5, g5_pass, _) = packet(&mut core, &mut side, "pass-2", "G5", AT + 60.0);
    assert_eq!(
        activity(&side).and_then(|read| read.node),
        Some("G5".to_owned())
    );
    call(
        &mut core,
        &mut side,
        "pass-1",
        "file_finding",
        json!({ "packet": reference, "pass": pass, "guideline": guideline, "problem": "Vague." }),
        AT + 70.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let read = activity(&side).unwrap_or_else(|| panic!("activity"));
    assert_eq!((read.last, read.node.as_deref()), (AT + 70.0, Some("G3")));
    // A mark too.
    call(
        &mut core,
        &mut side,
        "pass-2",
        "mark_nothing_found",
        json!({ "packet": g5, "pass": g5_pass }),
        AT + 80.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let read = activity(&side).unwrap_or_else(|| panic!("activity"));
    assert_eq!((read.last, read.node.as_deref()), (AT + 80.0, Some("G5")));
    assert_eq!(read.picked_up, AT + 50.0, "picked up once");
}

#[test]
fn a_new_request_starts_anew_and_a_stopped_session_is_not_heard() {
    let mut core = opened();
    let mut side = AgentSide::default();
    ask(&mut core, &mut side, &["G3"], AT);
    call(
        &mut core,
        &mut side,
        "s1",
        "review_request",
        json!({}),
        AT + 10.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert!(activity(&side).is_some());
    // Told the same request again, as the page does as the selection
    // changes: kept.
    let again = ReviewAsk {
        id: activity(&side).map(|read| read.request).unwrap_or_default(),
        scope: ReviewScope::Element,
        nodes: vec!["G3".to_owned()],
        at: AT,
    };
    side.tell(Some(&again), Some("G2".to_owned()));
    assert!(activity(&side).is_some(), "the same request told again");
    // The user asks again: nothing is said of the new one yet.
    let second = ask(&mut core, &mut side, &["G3"], AT + 1_000.0);
    assert_eq!(activity(&side), None);
    // The session on the request replaced is refused (RP8), and not heard.
    assert_eq!(
        call(
            &mut core,
            &mut side,
            "s1",
            "review_packet",
            json!({ "node": "G3" }),
            AT + 1_100.0,
        ),
        Err("AF-MCP-024".to_owned())
    );
    assert_eq!(activity(&side), None);
    // It takes the new one, and is.
    call(
        &mut core,
        &mut side,
        "s1",
        "review_request",
        json!({}),
        AT + 1_200.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(
        activity(&side).map(|read| (read.request, read.picked_up)),
        Some((second.id, AT + 1_200.0))
    );
    // No request: nothing.
    side.tell(None, None);
    assert_eq!(activity(&side), None);
}

#[test]
fn a_call_waiting_on_the_users_question_is_heard_and_one_refused_otherwise_is_not() {
    let mut core = opened();
    let mut side = AgentSide::default();
    ask(&mut core, &mut side, &["G3"], AT);
    // Refused for bad arguments, naming the request's node: not activity.
    let (code, _) = refused(send(
        &mut core,
        &mut side,
        "s1",
        "review_packet",
        json!({ "node": "G3", "unknown": 1 }),
        AT + 5.0,
    ));
    assert_eq!(code, "AF-MCP-011");
    assert_eq!(activity(&side), None);
    // `review_request` while the user is asked to let it read: picked up.
    let (code, asked) = refused(send(
        &mut core,
        &mut side,
        "s1",
        "review_request",
        json!({}),
        AT + 10.0,
    ));
    assert_eq!(code, "AF-MCP-004");
    let read = activity(&side).unwrap_or_else(|| panic!("activity"));
    assert_eq!(
        (read.picked_up, read.last, read.node),
        (AT + 10.0, AT + 10.0, None)
    );
    // The user says Not now: what the agent tries next is not activity.
    side.answer_ask(&asked[0], af_agent::grants::Answer::NotNow, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let (code, _) = refused(send(
        &mut core,
        &mut side,
        "s1",
        "review_packet",
        json!({ "node": "G3" }),
        AT + 20.0,
    ));
    assert_eq!(code, "AF-MCP-005");
    let read = activity(&side).unwrap_or_else(|| panic!("activity"));
    assert_eq!((read.last, read.node), (AT + 10.0, None));
}

#[test]
fn the_activity_goes_with_the_case() {
    let mut core = opened();
    let mut side = AgentSide::default();
    ask(&mut core, &mut side, &["G3"], AT);
    packet(&mut core, &mut side, "s1", "G3", AT + 10.0);
    assert!(activity(&side).is_some());
    side.case_changed();
    assert_eq!(activity(&side), None);
}

#[test]
fn the_activity_is_ids_times_and_reading_kind_only() {
    let mut core = opened();
    let mut side = AgentSide::default();
    ask(&mut core, &mut side, &["G3"], AT);
    packet(&mut core, &mut side, "s1", "G3", AT + 10.0);
    let agents = serde_json::to_value(side.agents(true, true, None))
        .unwrap_or_else(|error| panic!("{error}"));
    let read = &agents["activity"];
    let mut fields: Vec<&str> = read
        .as_object()
        .unwrap_or_else(|| panic!("{agents}"))
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        [
            "asked", "client", "last", "node", "nodes", "pickedUp", "reading", "request", "title"
        ]
    );
    assert_eq!(read["node"], "G3");
    assert!(!read.to_string().contains("Unintended braking"), "{read}");
}

#[test]
fn an_agents_report_of_reading_is_scoped_to_the_request_and_is_transient() {
    let mut core = opened();
    let mut side = AgentSide::default();
    let asked = ask(&mut core, &mut side, &["Sn1"], AT);
    for args in [
        json!({"reading":"Sn1"}),
        json!({"request":"R99","reading":"Sn1"}),
        json!({"request":asked.id,"reading":"G3"}),
    ] {
        assert!(
            call(
                &mut core,
                &mut side,
                "pass",
                "review_request",
                args,
                AT + 10.0
            )
            .is_err()
        );
    }
    assert_eq!(activity(&side), None);
    call(
        &mut core,
        &mut side,
        "pass",
        "review_request",
        json!({"request":asked.id,"reading":"Sn1"}),
        AT + 20.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    let read = serde_json::to_value(activity(&side)).unwrap_or_default();
    assert_eq!(read["reading"], "reported");
    assert_eq!(read["node"], "Sn1");
    call(
        &mut core,
        &mut side,
        "pass",
        "argument_tree",
        json!({}),
        AT + 30.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert!(serde_json::to_value(activity(&side)).unwrap_or_default()["reading"].is_null());
}

/// The nodes agents are on.
fn on(side: &AgentSide) -> Vec<String> {
    activity(side).map(|read| read.nodes).unwrap_or_default()
}

/// Every node whose packet was given is said at once, before anything is
/// filed on it (#2040): of one packet, of several in one answer, and of two
/// agents. One outside the request is not.
#[test]
fn each_node_whose_packet_was_given_is_worked_on_before_anything_is_filed() {
    let mut core = opened();
    let mut side = AgentSide::default();
    ask(&mut core, &mut side, &["G3", "G5", "Sn1"], AT);
    // Asked of the user, and not answered: given nothing yet.
    let (code, _) = refused(send(
        &mut core,
        &mut side,
        "s1",
        "review_packet",
        json!({ "node": "G3" }),
        AT + 5.0,
    ));
    assert_eq!(code, "AF-MCP-004");
    assert_eq!(on(&side), Vec::<String>::new());
    call(
        &mut core,
        &mut side,
        "s1",
        "review_packets",
        json!({ "nodes": ["G5", "G3", "G2"] }),
        AT + 10.0,
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(on(&side), ["G3", "G5"]);
    packet(&mut core, &mut side, "s2", "Sn1", AT + 20.0);
    assert_eq!(on(&side), ["G3", "G5", "Sn1"]);
    // One heard late is on its node all the same.
    packet(&mut core, &mut side, "s3", "G5", AT + 15.0);
    assert_eq!(
        activity(&side).and_then(|read| read.node).as_deref(),
        Some("Sn1")
    );
    side.session_ended("s1");
    assert_eq!(on(&side), ["G5", "Sn1"], "G5 is still s3's");
}

/// A session that ended works on nothing, and the page is told.
#[test]
fn a_session_that_ended_is_on_no_node() {
    let mut core = opened();
    let mut side = AgentSide::default();
    ask(&mut core, &mut side, &["G3", "G5"], AT);
    packet(&mut core, &mut side, "s1", "G3", AT + 10.0);
    packet(&mut core, &mut side, "s2", "G5", AT + 20.0);
    side.take_events();
    side.session_ended("s2");
    assert!(!side.take_events().is_empty(), "the page is told");
    let read = activity(&side).unwrap_or_else(|| panic!("activity"));
    assert_eq!(
        (read.nodes, read.node, read.last),
        (vec!["G3".to_owned()], None, AT + 20.0)
    );
    // Asked again, nobody is on it yet.
    ask(&mut core, &mut side, &["G3"], AT + 1_000.0);
    assert_eq!(on(&side), Vec::<String>::new());
}

/// Agents (MCP) turned off: none is on a node, also once it is on again.
#[test]
fn no_agent_is_on_a_node_once_agents_are_turned_off() {
    let mut core = opened();
    let mut side = AgentSide::default();
    ask(&mut core, &mut side, &["G3"], AT);
    packet(&mut core, &mut side, "s1", "G3", AT + 10.0);
    assert_eq!(on(&side), ["G3"]);
    side.turned_off();
    let read = activity(&side).unwrap_or_else(|| panic!("activity"));
    assert_eq!((read.nodes, read.node), (Vec::new(), None));
    packet(&mut core, &mut side, "s1", "G3", AT + 20.0);
    assert_eq!(on(&side), ["G3"], "on it again");
}
