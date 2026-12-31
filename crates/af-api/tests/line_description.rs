//! A line's description through the core (W109, #1603): read in the line's
//! details, set by a person in one undo step and by an agent's proposal,
//! which names the line by its nodes, and refused in a pattern's copy and
//! in a language that is not one of the case's.

use af_agent::{Answer, Refusal, Request};
use af_api::contract::{EditResult, OpenResult, ReviewProposal, TextField, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

const DESCRIBED: &[u8] = include_bytes!("../../../testdata/sacm/removal-described.sacm.xmi");

fn opened(bytes: &[u8]) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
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

fn applied(result: &EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

fn refused(result: &EditResult, code: &str) {
    assert!(
        matches!(result, EditResult::Refused { code: given } if given == code),
        "{code}: {result:?}"
    );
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

fn propose(core: &mut Core, command: &serde_json::Value) -> Result<af_agent::Proposed, Refusal> {
    propose_all(core, std::slice::from_ref(command))
}

fn propose_all(
    core: &mut Core,
    commands: &[serde_json::Value],
) -> Result<af_agent::Proposed, Refusal> {
    let state = match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let asked = af_agent::ProposeRequest {
        commands: commands
            .iter()
            .map(|command| {
                af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default())
            })
            .collect(),
        answers: Vec::new(),
        state,
        preview: Some(false),
        reviewer: None,
        after: None,
        new_pattern: None,
        why: None,
    };
    match core.answer(Request::Propose(asked), context())? {
        Answer::Proposed(proposed) => Ok(proposed),
        other => panic!("{other:?}"),
    }
}

fn proposal(core: &Core) -> ReviewProposal {
    core.review().expect("a review").proposals.remove(0)
}

/// The line `id`'s description: each value's language and text.
fn description(core: &Core, id: &str) -> Vec<(Option<String>, String)> {
    let line = core.relationship(id).unwrap_or_else(|| panic!("no {id}"));
    assert_eq!(line.description_refusal, None);
    line.description_texts
        .values
        .into_iter()
        .map(|value| (value.lang, value.text))
        .collect()
}

#[test]
fn w109_a_lines_description_is_written_in_one_undo_step() {
    let mut core = opened(DESCRIBED);
    let before = written(&mut core);
    assert!(description(&core, "I2").is_empty());
    applied(&core.set_text_in("I2", TextField::Statement, "Two parts are the whole.", "en"));
    assert_eq!(
        description(&core, "I2"),
        [(Some("en".to_owned()), "Two parts are the whole.".to_owned())]
    );
    refused(
        &core.set_text_in("I2", TextField::Statement, "Tout.", "fr"),
        "AF-EDIT-127",
    );
    applied(&core.undo());
    assert_eq!(written(&mut core), before);
    assert!(!core.history().can_undo, "one step");
}

#[test]
fn w109_an_agent_proposes_a_lines_description_named_by_its_nodes() {
    let mut core = opened(DESCRIBED);
    let before = written(&mut core);
    let command = serde_json::json!({
        "command": "setText", "element": "I2", "field": "Statement",
        "text": "Two parts are the whole.", "language": "en"
    });
    propose(&mut core, &command).expect("filed");
    assert_eq!(written(&mut core), before, "a proposal changes nothing");
    let filed = proposal(&core);
    let named: Vec<&str> = filed.changes[0]
        .elements
        .iter()
        .map(|element| element.id.as_str())
        .collect();
    assert_eq!(named, ["I2", "G4", "G5", "G6"]);
    applied(&core.accept_proposal(&filed.id, None, None, 2.0));
    assert_eq!(description(&core, "I2").len(), 1);
    applied(&core.undo());
    assert_eq!(written(&mut core), before);
}

/// What an agent reads of the line `id` below the node `node`.
fn read_by_agent(core: &mut Core, node: &str, id: &str) -> Option<String> {
    let asked = serde_json::from_value(serde_json::json!({ "id": node })).expect("asked");
    let Ok(Answer::Element(element)) = core.answer(Request::Element(asked), context()) else {
        panic!("not read");
    };
    let line = element.below.iter().find(|line| line.relationship == id);
    line.unwrap_or_else(|| panic!("no {id}"))
        .description
        .clone()
}

#[test]
fn w109_the_text_a_proposal_replaces_or_removes_is_read_and_said() {
    let had = "Hardware and software faults together are all the faults.";
    for text in ["Every fault is one of the two.", ""] {
        let mut core = opened(DESCRIBED);
        assert_eq!(read_by_agent(&mut core, "G1", "I1").as_deref(), Some(had));
        assert_eq!(read_by_agent(&mut core, "G4", "I2"), None);
        let command = serde_json::json!({
            "command": "setText", "element": "I1", "field": "Statement",
            "text": text, "language": "en"
        });
        propose(&mut core, &command).expect("filed");
        let change = &proposal(&core).changes[0];
        assert_eq!(change.replaced.as_deref(), Some(had));
        assert_eq!(change.texts, [text]);
    }
}

#[test]
fn w109_a_description_is_held_when_a_premise_was_taken_away_since() {
    let mut core = opened(DESCRIBED);
    let command = serde_json::json!({
        "command": "setText", "element": "I1", "field": "Statement",
        "text": "Every fault is one of the two.", "language": "en"
    });
    propose(&mut core, &command).expect("filed");
    let filed = proposal(&core);
    applied(&core.remove("G2", core.revision()));
    let accepted = core.accept_proposal(&filed.id, None, None, 2.0);
    refused(&accepted, "AF-REVIEW-013");
    let held = proposal(&core).held.expect("held");
    assert_eq!(held.code, "AF-REVIEW-030");
}

#[test]
fn w109_a_line_of_a_file_open_read_only_is_not_written() {
    let mut core = opened(include_bytes!("../../../testdata/sacm/gsn-metamodel.xmi"));
    let line = "r1";
    let details = core.relationship(line).expect("a line");
    assert_eq!(details.description_refusal.as_deref(), Some("AF-EDIT-126"));
    refused(
        &core.set_text_in(line, TextField::Statement, "Text.", "en"),
        "AF-EDIT-126",
    );
}

/// The text a proposal says it replaces is the one the edit takes, the one
/// shown, though an empty value of the language stands before it (#1772).
#[test]
fn issue_1772_what_a_proposal_replaces_is_the_text_shown() {
    let had = "Hardware and software faults together are all the faults.";
    let text = String::from_utf8(DESCRIBED.to_vec()).expect("setup");
    let at = text.find(had).expect("setup: the description");
    let start = text[..at].rfind("<value").expect("setup: its value");
    let end = at + text[at..].find("/>").expect("setup: its end") + 2;
    let text = format!(
        r#"{}<value lang="en" content=""/><value lang="en-GB" content="{had}"/>{}"#,
        &text[..start],
        &text[end..]
    );
    for said in ["Every fault is one of the two.", ""] {
        let mut core = opened(text.as_bytes());
        let command = serde_json::json!({
            "command": "setText", "element": "I1", "field": "Statement",
            "text": said, "language": "en"
        });
        propose(&mut core, &command).expect("filed");
        let filed = proposal(&core);
        assert_eq!(filed.changes[0].replaced.as_deref(), Some(had), "{said:?}");
        assert_eq!(
            filed.changes[0].text_languages,
            [Some("en-GB".to_owned())],
            "{said:?}"
        );
        applied(&core.accept_proposal(&filed.id, None, None, 2.0));
        assert!(!written(&mut core).contains(had), "{said:?}");
    }
}
