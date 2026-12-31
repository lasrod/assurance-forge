//! A node's further descriptions through the core, as the page and an agent
//! ask (#1364, decided by the maintainer on 17 December 2026): shown in
//! Element Properties in every language each holds, and added, edited and
//! removed, each one SACM edit and one undo step, written in one of the
//! case's two languages (AF-EDIT-127 otherwise), as the statement is.

use af_agent::{Answer, Request};
use af_api::contract::{EditResult, OpenResult, ProposalState, WriteResult};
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

/// The key, its SACM id, of `id`'s further description at `at` (0 for the
/// second description), as the details give it.
fn key(core: &Core, id: &str, at: usize) -> String {
    core.element(id).expect("a node").further_description_keys[at].clone()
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
    let scope = key(&core, "G1", 1);
    applied(core.set_description_text("G1", &scope, "範囲：公道", "ja"));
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
    let second = key(&core, "G1", 0);
    applied(core.set_description_text("G1", &second, "Top-level claim", "en"));
    assert_eq!(further(&core, "G1")[0][0].1, "Top-level claim");
    applied(core.undo());
    assert_eq!(written(&mut core), before);
    applied(core.remove_description("G1", &second));
    assert!(further(&core, "G1").is_empty());
    assert!(!written(&mut core).contains("Top-level safety claim"));
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

/// A third language is refused, as a statement's is (LG7), and so is a key
/// that is no further description of the node: none at all, or another
/// node's; nothing changes.
#[test]
fn issue_1364_a_third_language_and_a_wrong_key_are_refused() {
    let mut core = sample("en");
    let before = written(&mut core);
    refused(
        core.add_description("G1", "Svensk text", "sv"),
        "AF-EDIT-127",
    );
    let second = key(&core, "G1", 0);
    refused(
        core.set_description_text("G1", &second, "Svensk text", "sv"),
        "AF-EDIT-127",
    );
    refused(
        core.set_description_text("G1", "no-such-description", "Over it", "en"),
        "AF-EDIT-136",
    );
    refused(
        core.remove_description("G1", "no-such-description"),
        "AF-EDIT-136",
    );
    // G1's description is none of G2's.
    refused(core.remove_description("G2", &second), "AF-EDIT-136");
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
                answers: Vec::new(),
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

/// The state an agent is told the case is in, as it reads it.
fn state(core: &mut Core) -> String {
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    }
}

/// An agent's proposal of `commands` made from `state`.
fn propose(
    core: &mut Core,
    commands: serde_json::Value,
    state: String,
) -> Result<Answer, af_agent::Refusal> {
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
            answers: Vec::new(),
            state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    )
}

/// G1 with three further descriptions, Description 2 to 4, each in
/// English alone after the file's own.
fn three_further() -> Core {
    let mut core = sample("en");
    applied(core.add_description("G1", "Third", "en"));
    applied(core.add_description("G1", "Fourth", "en"));
    core
}

/// A further description is named by its place: a proposal filed on
/// Description 3, after the user removes Description 2, is not made on
/// Description 4, which has its place now. The case's change touched G1,
/// whose description it sets, so the rebuild after it (AU2) holds the
/// proposal stale with AF-REVIEW-030, made in the change or, as the shells
/// ask, a proposal a call (RS6); its accept is refused as stale and the
/// case keeps its text (reviews of #1376).
#[test]
fn issue_1364_a_proposal_on_a_description_moved_by_a_removal_is_not_made_on_another() {
    for sliced in [false, true] {
        let mut core = three_further();
        core.rebase_in_slices(sliced);
        let from = state(&mut core);
        let answer = propose(
            &mut core,
            serde_json::json!([{ "command": "setDescriptionText", "element": "G1", "index": 2,
                "text": "Changed", "language": "en" }]),
            from,
        );
        let Ok(Answer::Proposed(filed)) = answer else {
            panic!("{answer:?}");
        };
        let id = filed.proposal.expect("filed");
        let second = key(&core, "G1", 0);
        applied(core.remove_description("G1", &second));
        while core
            .rebase_next()
            .is_some_and(|rebasing| rebasing.waiting > 0)
        {}
        let shown = core
            .review()
            .and_then(|review| review.proposals.into_iter().find(|p| p.id == id))
            .expect("filed");
        assert_eq!(
            shown.state,
            ProposalState::Stale,
            "sliced {sliced}: {shown:?}"
        );
        assert_eq!(
            shown.held.as_ref().map(|held| held.code.as_str()),
            Some("AF-REVIEW-030"),
            "sliced {sliced}: {shown:?}"
        );
        let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
        assert!(
            matches!(&accepted, EditResult::Refused { code } if code == "AF-REVIEW-013"),
            "sliced {sliced}: made on another description: {accepted:?}"
        );
        let texts: Vec<String> = further(&core, "G1")
            .into_iter()
            .map(|values| values[0].1.clone())
            .collect();
        assert_eq!(texts, ["Third", "Fourth"], "sliced {sliced}");
    }
}

/// Proposed from the state before the user removed a description, a
/// proposal naming another of the node's by its place is refused as made
/// from a state that changed what it names (AF-MCP-006).
#[test]
fn issue_1364_a_proposal_from_before_a_removal_is_refused() {
    let mut core = three_further();
    let from = state(&mut core);
    let second = key(&core, "G1", 0);
    applied(core.remove_description("G1", &second));
    match propose(
        &mut core,
        serde_json::json!([{ "command": "setDescriptionText", "element": "G1", "index": 2,
            "text": "Changed", "language": "en" }]),
        from,
    ) {
        Err(refusal) => assert_eq!(refusal.code, "AF-MCP-006", "{refusal:?}"),
        other => panic!("made from a changed state: {other:?}"),
    }
    let texts: Vec<String> = further(&core, "G1")
        .into_iter()
        .map(|values| values[0].1.clone())
        .collect();
    assert_eq!(texts, ["Third", "Fourth"]);
}

/// A description is named by its key, wherever the edits made meanwhile
/// have moved it: with Description 2 removed and another added, so that
/// the node has three again, an edit of Fourth is made on Fourth, never on
/// the one added at its old place; the add answers with the new one's key;
/// and a removed one's key names nothing (review of #1376).
#[test]
fn issue_1364_a_description_is_named_by_its_key_whatever_moved_it() {
    let mut core = three_further();
    let [second, _, fourth] = [0, 1, 2].map(|at| key(&core, "G1", at));
    applied(core.remove_description("G1", &second));
    let EditResult::Applied { created, .. } = core.add_description("G1", "X", "en") else {
        panic!("not added");
    };
    let added = key(&core, "G1", 2);
    assert_eq!(created, std::slice::from_ref(&added));
    applied(core.set_description_text("G1", &fourth, "Fourth, changed", "en"));
    let texts: Vec<String> = further(&core, "G1")
        .into_iter()
        .map(|values| values[0].1.clone())
        .collect();
    assert_eq!(texts, ["Third", "Fourth, changed", "X"]);
    refused(core.remove_description("G1", &second), "AF-EDIT-136");
    refused(
        core.set_description_text("G1", &second, "Gone", "en"),
        "AF-EDIT-136",
    );
    applied(core.remove_description("G1", &added));
    assert_eq!(further(&core, "G1").len(), 2);
}

/// Each further description keeps its key, its SACM id, whatever its place:
/// removed, those after it keep theirs at their new places; an undo brings
/// it back with its own; one cleared and brought back by an undo is the
/// same one; an added one has a key none of the others has. Element
/// Properties keys its fields by it, so what is typed in one is never
/// written into another (review of #1376).
#[test]
fn issue_1364_each_further_description_keeps_its_key_wherever_it_moves() {
    let keys = |core: &Core| core.element("G1").expect("a node").further_description_keys;
    let mut core = three_further();
    let three = keys(&core);
    assert_eq!(three.len(), 3, "{three:?}");
    assert!(
        three[0] != three[1] && three[1] != three[2] && three[0] != three[2],
        "{three:?}"
    );
    applied(core.remove_description("G1", &three[0]));
    assert_eq!(keys(&core), three[1..]);
    applied(core.undo());
    assert_eq!(keys(&core), three);
    // Cleared in its one language, the second is removed; undone, it is back.
    applied(core.set_description_text("G1", &three[1], "", "en"));
    assert_eq!(keys(&core), [three[0].clone(), three[2].clone()]);
    applied(core.undo());
    assert_eq!(keys(&core), three);
    applied(core.add_description("G1", "Fifth", "en"));
    let four = keys(&core);
    assert_eq!(four[..3], three[..]);
    assert!(!three.contains(&four[3]), "{four:?}");
}
