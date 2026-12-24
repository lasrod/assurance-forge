//! A line's description through the core (W111, #1603): read in the line's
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
        answers: None,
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
fn w111_a_lines_description_is_written_in_one_undo_step() {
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
fn w111_an_agent_proposes_a_lines_description_named_by_its_nodes() {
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
