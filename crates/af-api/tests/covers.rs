//! What a report covers, each at a version (V37, W106, #1489): read by the
//! evidence register, set as one undo step for one report, refused with its
//! code, and proposed by an agent.

use af_agent::{Answer, ProposeRequest, ProposedCommand, Request};
use af_api::contract::{CoveredInput, EditResult, OpenResult, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

fn opened() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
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
    assert!(
        matches!(result, EditResult::Refused { code: ref got } if got == code),
        "{result:?}"
    );
}

/// What the evidence register says the report `artifact` covers.
fn covers(core: &Core, artifact: &str) -> Vec<CoveredInput> {
    core.evidence()
        .unwrap_or_else(|| panic!("evidence"))
        .rows
        .into_iter()
        .flat_map(|row| row.artifacts)
        .find(|each| each.artifact == artifact)
        .unwrap_or_else(|| panic!("no evidence cites {artifact}"))
        .covers
}

/// Each key and version `artifact` covers.
fn at(core: &Core, artifact: &str) -> Vec<(String, String)> {
    covers(core, artifact)
        .into_iter()
        .map(|each| {
            (
                each.key.unwrap_or_default(),
                each.version.unwrap_or_default(),
            )
        })
        .collect()
}

const BCU: &str = "brake-control-unit";

fn new_unit(core: &mut Core, artifact: &str) -> EditResult {
    core.set_covers(
        artifact,
        BCU,
        Some("Brake control unit"),
        Some("en"),
        Some("4.2"),
    )
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "evidence.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

fn proposed(command: serde_json::Value, state: String) -> Request {
    Request::Propose(ProposeRequest {
        commands: vec![ProposedCommand(
            command.as_object().cloned().unwrap_or_default(),
        )],
        answers: None,
        state,
        preview: Some(false),
        reviewer: None,
        after: None,
        new_pattern: None,
        why: None,
    })
}

#[test]
fn nothing_open_has_no_inputs() {
    let core = Core::without_fonts(Style::default(), "en");
    assert_eq!(core.case_inputs(), None);
}

#[test]
fn w106_what_a_report_covers_is_read_back_and_one_undo_step() {
    let mut core = opened();
    let before = written(&mut core);
    let revision = core.revision();
    applied(new_unit(&mut core, "ART_report"));
    assert_eq!(core.revision(), revision + 1);
    let read = covers(&core, "ART_report");
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].name.as_deref(), Some("Brake control unit"));
    assert_eq!(read[0].name_language.as_deref(), Some("en"));
    assert_eq!(at(&core, "ART_report"), [(BCU.into(), "4.2".into())]);
    assert_eq!(at(&core, "ART_audit"), []);
    let known = core.case_inputs().unwrap_or_else(|| panic!("inputs"));
    assert_eq!(known.inputs.len(), 1);
    assert_eq!(known.inputs[0].versions, ["4.2"]);
    // What a report is about is not evidence to cite.
    let citable = core.citable_evidence().unwrap_or_else(|| panic!("list"));
    assert!(!citable.rows.iter().any(|row| row.id == read[0].input));
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn w106_a_report_moves_to_another_version_alone_and_stops() {
    let mut core = opened();
    applied(new_unit(&mut core, "ART_report"));
    applied(core.set_covers("ART_audit", BCU, None, None, Some("4.2")));
    applied(core.set_covers("ART_report", BCU, None, None, Some("4.3")));
    assert_eq!(at(&core, "ART_report"), [(BCU.into(), "4.3".into())]);
    assert_eq!(at(&core, "ART_audit"), [(BCU.into(), "4.2".into())]);
    assert!(matches!(
        core.set_covers("ART_report", BCU, None, None, Some("4.3")),
        EditResult::Unchanged
    ));
    applied(core.set_covers("ART_report", BCU, None, None, None));
    assert_eq!(at(&core, "ART_report"), []);
}

#[test]
fn w106_refusals_change_nothing() {
    let mut core = opened();
    let before = written(&mut core);
    refused(new_unit(&mut core, "G1"), "AF-EVID-019");
    let known = core.set_covers("ART_report", BCU, None, None, Some("4.2"));
    refused(known, "AF-EVID-021");
    let language = core.set_covers("ART_report", BCU, Some("Bremse"), Some("de"), Some("4.2"));
    refused(language, "AF-EDIT-127");
    assert_eq!(written(&mut core), before);
}

#[test]
fn w106_an_agent_proposes_what_a_report_covers_and_the_user_accepts_it() {
    let mut core = opened();
    let before = written(&mut core);
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let command = serde_json::json!({
        "command": "setCovers", "artifact": "ART_report", "key": BCU,
        "name": "Brake control unit", "language": "en", "version": "4.2"
    });
    let filed = core
        .answer(proposed(command, overview.of.state), context())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let Answer::Proposed(filed) = filed else {
        panic!("not proposed");
    };
    let id = filed.proposal.unwrap_or_else(|| panic!("no proposal"));
    // What the user is shown of it: the report, what it covers, the version.
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let change = &review
        .proposals
        .iter()
        .find(|each| each.id == id)
        .unwrap_or_else(|| panic!("listed"))
        .changes[0];
    assert_eq!(change.command, "setCovers");
    assert_eq!(change.texts, ["Brake control unit", "4.2"]);
    assert_eq!(change.text_languages, [Some("en".to_owned()), None]);
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    assert_eq!(at(&core, "ART_report"), [(BCU.into(), "4.2".into())]);
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}
