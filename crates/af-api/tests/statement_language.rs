//! A statement's language changed and one of its texts removed, through the
//! core as the page and an agent ask (#1307, option A, decided by the
//! maintainer on 15 December 2026): each one SACM edit and one undo step,
//! the language moved to checked to be one of the case's two (AF-EDIT-127),
//! a text there refused unless swapped or replaced, and a field cleared
//! leaving no empty value in the file written.

use af_agent::{Answer, Request};
use af_api::contract::{EditResult, OpenResult, TextField, WhenHeld, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

fn sample(language: &str) -> Core {
    let path = format!(
        "{}/../../testdata/sacm/languages.sacm.xmi",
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

/// The `(lang, text)` of each value of `id`'s statement, as the details give them.
fn statement(core: &Core, id: &str) -> Vec<(Option<String>, String)> {
    core.element(id)
        .expect("a node")
        .statement_texts
        .values
        .into_iter()
        .map(|value| (value.lang, value.text))
        .collect()
}

fn of(pairs: &[(Option<&str>, &str)]) -> Vec<(Option<String>, String)> {
    pairs
        .iter()
        .map(|(lang, text)| (lang.map(str::to_owned), (*text).to_owned()))
        .collect()
}

/// G3's German moved to English, where it has none: the diagram then shows
/// it as the English text.
#[test]
fn issue_1307_a_text_moves_to_a_language_with_none_in_one_undo_step() {
    let mut core = sample("en");
    let before = written(&mut core);
    applied(core.set_statement_language("G3", "de", "en", WhenHeld::Refuse));
    assert_eq!(
        statement(&core, "G3"),
        of(&[(
            Some("en"),
            "Auf nasser Straße wird der Anhalteweg eingehalten."
        )])
    );
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

/// G1 in English and German: moved onto the German, refused unasked;
/// swapped or replaced when asked, each one undo step.
#[test]
fn issue_1307_a_move_onto_a_text_is_refused_swapped_or_replaced() {
    let mut core = sample("en");
    let before = written(&mut core);
    refused(
        core.set_statement_language("G1", "en", "de", WhenHeld::Refuse),
        "AF-EDIT-135",
    );
    assert_eq!(written(&mut core), before);
    applied(core.set_statement_language("G1", "en", "de", WhenHeld::Swap));
    assert_eq!(
        statement(&core, "G1"),
        of(&[
            (
                Some("de"),
                "The braking system stops the vehicle within the stated distance."
            ),
            (
                Some("en"),
                "Die Bremsanlage hält das Fahrzeug innerhalb der angegebenen Strecke an."
            ),
        ])
    );
    applied(core.undo());
    assert_eq!(written(&mut core), before);
    applied(core.set_statement_language("G1", "en", "de", WhenHeld::Replace));
    assert_eq!(
        statement(&core, "G1"),
        of(&[(
            Some("de"),
            "The braking system stops the vehicle within the stated distance."
        )])
    );
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

/// G2's rows: the French made the English text, replacing it; the one in no
/// language removed. A third language is refused as a target (LG7).
#[test]
fn issue_1307_a_row_is_made_english_and_another_removed() {
    let mut core = sample("en");
    refused(
        core.set_statement_language("G2", "de", "fr", WhenHeld::Replace),
        "AF-EDIT-127",
    );
    applied(core.set_statement_language("G2", "fr", "en", WhenHeld::Replace));
    applied(core.remove_statement_text("G2", ""));
    assert_eq!(
        statement(&core, "G2"),
        of(&[
            (
                Some("en"),
                "La distance d'arrêt est respectée sur route sèche et plane."
            ),
            (
                Some("de"),
                "Der Anhalteweg wird auf trockener, ebener Straße eingehalten."
            ),
        ])
    );
    refused(core.remove_statement_text("G2", "fr"), "AF-EDIT-134");
    refused(core.remove_statement_text("G2", "sv"), "AF-EDIT-134");
    // What is no node: a relationship.
    refused(core.remove_statement_text("I1", "en"), "AF-EDIT-011");
}

/// Clearing a field deletes its value, as Remove does: the file written has
/// no empty value, and a description emptied goes.
#[test]
fn issue_1307_a_field_cleared_leaves_no_empty_value_in_the_file() {
    let mut core = sample("en");
    applied(core.set_text_in("G1", TextField::Statement, "", "en"));
    applied(core.set_text_in("G3", TextField::Statement, "", "de"));
    applied(core.remove_statement_text("S1", "en"));
    let xmi = written(&mut core);
    assert!(!xmi.contains(r#"content="""#), "{xmi}");
    assert!(!xmi.contains("d_G3"), "{xmi}");
    assert!(!xmi.contains("d_S1"), "{xmi}");
    assert!(xmi.contains("Die Bremsanlage hält das Fahrzeug"), "{xmi}");
    assert!(!xmi.contains("The braking system stops"), "{xmi}");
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

/// An agent proposes the same commands; accepted, each is applied as the
/// page's is. A move to a third language is refused as the proposal is made.
#[test]
fn issue_1307_an_agent_proposes_the_same_commands() {
    let mut core = sample("en");
    let state = match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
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
        serde_json::json!([{ "command": "setStatementLanguage", "element": "G2",
            "from": "fr", "to": "sv", "whenHeld": "refuse" }]),
        state.clone(),
    ) {
        Err(refusal) => assert_eq!(refusal.arguments[1], "AF-EDIT-127"),
        other => panic!("not refused: {other:?}"),
    }
    let answer = proposed(
        &mut core,
        serde_json::json!([
            { "command": "setStatementLanguage", "element": "G1",
              "from": "en", "to": "de", "whenHeld": "swap" },
            { "command": "removeStatementText", "element": "G2", "language": "fr" }
        ]),
        state,
    );
    let Ok(Answer::Proposed(filed)) = answer else {
        panic!("{answer:?}");
    };
    let id = filed.proposal.expect("filed");
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    assert_eq!(statement(&core, "G1")[0].0.as_deref(), Some("de"));
    assert!(
        statement(&core, "G2")
            .iter()
            .all(|(lang, _)| lang.as_deref() != Some("fr"))
    );
}
