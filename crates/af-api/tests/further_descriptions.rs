//! A node's further descriptions through the core, as the page and an agent
//! ask (#1364, decided by the maintainer on 17 December 2026): shown in
//! Element Properties in every language each holds, and added, edited and
//! removed, each one SACM edit and one undo step, written in one of the
//! case's two languages (AF-EDIT-127 otherwise), as the statement is.

use af_agent::{Answer, Request};
use af_api::contract::{EditResult, OpenResult, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

/// `oasc-ja.sacm.xmi`: G1's statement and one further description, each in
/// English and Japanese.
fn sample(language: &str) -> Core {
    let path = format!(
        "{}/../../testdata/sacm/oasc-ja.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), language);
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn written(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    }
}

fn applied(result: EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

fn refused(result: EditResult, code: &str) {
    match result {
        EditResult::Refused { code: given } => assert_eq!(given, code),
        other => panic!("not refused: {other:?}"),
    }
}

/// The `(lang, text)` of each value of each further description of `id`,
/// as the details give them.
fn further(core: &Core, id: &str) -> Vec<Vec<(Option<String>, String)>> {
    core.element(id)
        .expect("a node")
        .further_descriptions
        .into_iter()
        .map(|texts| {
            texts
                .values
                .into_iter()
                .map(|value| (value.lang, value.text))
                .collect()
        })
        .collect()
}

fn pairs(pairs: &[(Option<&str>, &str)]) -> Vec<(Option<String>, String)> {
    pairs
        .iter()
        .map(|(lang, text)| (lang.map(str::to_owned), (*text).to_owned()))
        .collect()
}

/// The details give G1's further description in both its languages, apart
/// from the statement, and say it can be edited.
#[test]
fn issue_1364_the_details_give_the_further_descriptions() {
    let core = sample("ja");
    let details = core.element("G1").expect("G1");
    assert_eq!(details.descriptions_refusal, None);
    assert_eq!(
        further(&core, "G1"),
        vec![pairs(&[
            (
                Some("en"),
                "Top-level safety claim for the autonomous vehicle deployment"
            ),
            (Some("ja"), "自動運転車の導入に関する最上位の安全主張"),
        ])]
    );
    assert!(
        details
            .statement_texts
            .values
            .iter()
            .all(|value| !value.text.contains("Top-level safety claim"))
    );
}

/// Added, its Japanese set, its English edited and then removed: each one
/// edit, and Undo takes each back, to the file as it was.
#[test]
fn issue_1364_add_edit_and_remove_are_each_one_undo_step() {
    let mut core = sample("en");
    let before = written(&mut core);
    applied(core.add_description("G1", "Scope: public roads", "en"));
    let added = written(&mut core);
    applied(core.set_description_text("G1", 2, "範囲：公道", "ja"));
    assert_eq!(
        further(&core, "G1")[1],
        pairs(&[
            (Some("en"), "Scope: public roads"),
            (Some("ja"), "範囲：公道")
        ])
    );
    applied(core.undo());
    assert_eq!(written(&mut core), added);
    applied(core.undo());
    assert_eq!(written(&mut core), before);
    applied(core.set_description_text("G1", 1, "Top-level claim", "en"));
    assert_eq!(further(&core, "G1")[0][0].1, "Top-level claim");
    applied(core.undo());
    assert_eq!(written(&mut core), before);
    applied(core.remove_description("G1", 1));
    assert!(further(&core, "G1").is_empty());
    assert!(!written(&mut core).contains("Top-level safety claim"));
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

/// A third language is refused, as a statement's is (LG7), and so are the
/// statement's own place and a place past the last; nothing changes.
#[test]
fn issue_1364_a_third_language_and_a_wrong_place_are_refused() {
    let mut core = sample("en");
    let before = written(&mut core);
    refused(
        core.add_description("G1", "Svensk text", "sv"),
        "AF-EDIT-127",
    );
    refused(
        core.set_description_text("G1", 1, "Svensk text", "sv"),
        "AF-EDIT-127",
    );
    refused(
        core.set_description_text("G1", 0, "Over it", "en"),
        "AF-EDIT-136",
    );
    refused(core.remove_description("G1", 2), "AF-EDIT-136");
    assert_eq!(written(&mut core), before);
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "case.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

/// An agent reads them with `element` and proposes the same commands;
/// accepted, each is applied as the page's is. A third language is
/// refused as the proposal is made.
#[test]
fn issue_1364_an_agent_reads_and_proposes_them() {
    let mut core = sample("en");
    let state = match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    match core.answer(
        Request::Element(af_agent::ElementRequest {
            id: "G1".to_owned(),
        }),
        context(),
    ) {
        Ok(Answer::Element(element)) => assert_eq!(
            element.further_descriptions,
            vec!["Top-level safety claim for the autonomous vehicle deployment".to_owned()]
        ),
        other => panic!("{other:?}"),
    }
    let proposed = |core: &mut Core, commands: serde_json::Value, state: String| {
        let commands = commands
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|command| command.as_object().cloned())
            .map(af_agent::ProposedCommand)
            .collect();
        core.answer(
            Request::Propose(af_agent::ProposeRequest {
                commands,
                answers: None,
                state,
                preview: Some(false),
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
            context(),
        )
    };
    match proposed(
        &mut core,
        serde_json::json!([{ "command": "addDescription", "element": "G1",
            "text": "Svensk", "language": "sv" }]),
        state.clone(),
    ) {
        Err(refusal) => assert_eq!(refusal.arguments[1], "AF-EDIT-127"),
        other => panic!("not refused: {other:?}"),
    }
    let answer = proposed(
        &mut core,
        serde_json::json!([
            { "command": "addDescription", "element": "G1",
              "text": "Scope: public roads", "language": "en" },
            { "command": "setDescriptionText", "element": "G1", "index": 2,
              "text": "範囲：公道", "language": "ja" },
            { "command": "removeDescription", "element": "G1", "index": 1 }
        ]),
        state,
    );
    let Ok(Answer::Proposed(filed)) = answer else {
        panic!("{answer:?}");
    };
    let id = filed.proposal.expect("filed");
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    assert_eq!(
        further(&core, "G1"),
        vec![pairs(&[
            (Some("en"), "Scope: public roads"),
            (Some("ja"), "範囲：公道")
        ])]
    );
}
