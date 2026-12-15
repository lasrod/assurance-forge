//! **Always for this client** withdrawn (#1280): the client is no longer
//! kept, its next filing is asked again in every session, reading stays,
//! and the page is told. `af_api::agents` is the code the desktop's link and
//! the web page's worker both answer with, so the withdrawal is one code in
//! both shells.

use af_agent::grants::Answer;
use af_api::Core;
use af_api::agents::{AgentEvent, AgentSide, Call, Reply};
use af_api::contract::OpenResult;
use af_layout::Style;
use serde_json::{Value, json};

const AT: f64 = 1_764_000_000_000.0;
const CLIENT: &str = "Claude Code";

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

fn call(
    core: &mut Core,
    side: &mut AgentSide,
    session: &str,
    tool: &str,
    arguments: &Value,
) -> Reply {
    let call = Call {
        tool: tool.to_owned(),
        arguments: Some(arguments.clone()),
        client: Some(CLIENT.to_owned()),
        title: None,
        session: Some(session.to_owned()),
        at: AT,
    };
    side.reply(core, Some("prechecks.sacm.xmi"), "app-1", call)
}

fn refused(reply: Reply) -> (String, Vec<String>) {
    match reply {
        Reply::Refused { code, arguments } => (code, arguments),
        answered => panic!("answered: {answered:?}"),
    }
}

/// A finding on G3's first pass, as `session` files it.
fn finding(core: &mut Core, side: &mut AgentSide, session: &str) -> Value {
    let packet = match call(
        core,
        side,
        session,
        "review_packet",
        &json!({ "node": "G3" }),
    ) {
        Reply::Answer { answer } => answer,
        refused => panic!("review_packet: {refused:?}"),
    };
    let pass = &packet["packet"]["passes"][0];
    json!({
        "packet": packet["packet_ref"],
        "pass": pass["id"],
        "guidelines": [pass["guideline_ids"][0]],
        "problem": "Vague."
    })
}

#[test]
fn always_withdrawn_is_asked_again_at_the_next_filing_and_the_page_told() {
    let mut core = opened();
    let mut side = AgentSide::default();
    let (_, asked) = refused(call(
        &mut core,
        &mut side,
        "s1",
        "case_overview",
        &json!({}),
    ));
    side.answer_ask(&asked[0], Answer::WhileOpen, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let filed = finding(&mut core, &mut side, "s1");
    let (code, asked) = refused(call(&mut core, &mut side, "s1", "file_finding", &filed));
    assert_eq!(code, "AF-MCP-009");
    side.answer_ask(&asked[0], Answer::Always, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(matches!(
        call(&mut core, &mut side, "s2", "file_finding", &filed),
        Reply::Answer { .. }
    ));
    let agents = side.agents(true, true, None);
    assert_eq!(agents.always, [CLIENT]);
    assert!(agents.clients[0].files);
    side.take_events();

    assert!(side.withdraw_always(CLIENT));
    assert!(matches!(
        side.take_events().as_slice(),
        [AgentEvent::Changed]
    ));
    let agents = side.agents(true, true, None);
    assert!(agents.always.is_empty());
    assert!(agents.clients[0].reads);
    assert!(!agents.clients[0].files);
    // Every session is asked again, and nothing is filed meanwhile.
    let findings = core.review().map_or(0, |review| review.findings.len());
    for session in ["s1", "s2", "s3"] {
        let (code, _) = refused(call(&mut core, &mut side, session, "file_finding", &filed));
        assert_eq!(code, "AF-MCP-009", "{session}");
    }
    assert_eq!(
        core.review().map_or(0, |review| review.findings.len()),
        findings
    );

    // Nothing to withdraw: nothing told.
    side.take_events();
    assert!(!side.withdraw_always(CLIENT));
    assert!(side.take_events().is_empty());
}

#[test]
fn always_kept_from_an_earlier_run_is_withdrawn_with_agents_off() {
    let mut side = AgentSide::default();
    side.set_always(vec![CLIENT.to_owned(), "Codex".to_owned()]);
    side.turned_off();
    side.take_events();
    assert!(side.withdraw_always(CLIENT));
    assert!(matches!(
        side.take_events().as_slice(),
        [AgentEvent::Changed]
    ));
    assert_eq!(side.agents(false, false, None).always, ["Codex"]);
}
