//! A piece of evidence citing an `Artifact` or a `Resource` the file holds
//! already (W101, issue #1380): the list of what may be cited, the citation
//! read back by the register, one undo step, the refusals, and an agent's
//! proposal of it; and a piece of evidence that stops citing one (W104).

use af_agent::{Answer, ProposeRequest, ProposedCommand, Request};
use af_api::contract::{CitableRow, EditResult, EvidenceNode, OpenResult, WriteResult};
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

fn row(core: &Core, id: &str) -> CitableRow {
    core.citable_evidence()
        .unwrap_or_else(|| panic!("nothing open"))
        .rows
        .into_iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("{id} is not listed"))
}

fn node(id: &str) -> EvidenceNode {
    EvidenceNode {
        id: id.to_owned(),
        identifier: id.to_owned(),
    }
}

/// What the evidence register says `evidence` cites, by id.
fn cites(core: &Core, evidence: &str) -> Vec<String> {
    core.evidence()
        .unwrap_or_else(|| panic!("evidence"))
        .rows
        .into_iter()
        .find(|row| row.id == evidence)
        .unwrap_or_else(|| panic!("no row {evidence}"))
        .cites
        .into_iter()
        .map(|cited| cited.id)
        .collect()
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

#[test]
fn w101_nothing_open_lists_nothing() {
    let core = Core::without_fonts(Style::default(), "en");
    assert_eq!(core.citable_evidence(), None);
}

#[test]
fn w101_the_list_names_each_element_and_who_cites_it() {
    let core = opened();
    let listed = core.citable_evidence().unwrap_or_else(|| panic!("list"));
    assert_eq!(listed.rows.len(), 10);
    let report = row(&core, "ART_report");
    assert_eq!(report.class, "Artifact");
    assert_eq!(report.name.as_deref(), Some("Brake test report, issue 3"));
    assert_eq!(report.cited_by, [node("Sn1")]);
    let shared = row(&core, "RES_shared");
    assert_eq!(shared.class, "Resource");
    assert_eq!(
        shared.location.as_deref(),
        Some("field/2026/braking-events.csv")
    );
    assert_eq!(shared.cited_by, [node("Sn4"), node("Sn5")]);
}

#[test]
fn w101_a_citation_is_read_back_and_one_undo_step() {
    let mut core = opened();
    let before = written(&mut core);
    applied(core.cite_evidence("Sn2", "ART_report"));
    assert_eq!(cites(&core, "Sn2"), ["RES_relative", "ART_report"]);
    assert_eq!(
        row(&core, "ART_report").cited_by,
        [node("Sn1"), node("Sn2")]
    );
    // Shared, an edit of it from Sn2 changes it for Sn1 too (EV8).
    applied(core.set_evidence_artifact(
        "Sn2",
        Some("ART_report"),
        "Evidence",
        af_api::contract::ArtifactField::Version,
        "4",
        None,
    ));
    assert_eq!(row(&core, "ART_report").version.as_deref(), Some("4"));
    applied(core.undo());
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn w101_refusals_change_nothing() {
    let mut core = opened();
    let before = written(&mut core);
    refused(core.cite_evidence("G1", "ART_report"), "AF-EVID-001");
    refused(core.cite_evidence("Sn2", "term_rig"), "AF-EVID-011");
    refused(core.cite_evidence("Sn2", "nothing"), "AF-EVID-011");
    refused(core.cite_evidence("Sn1", "ART_report"), "AF-EVID-012");
    assert_eq!(written(&mut core), before);
}

#[test]
fn w101_an_agent_proposes_a_citation_and_the_user_accepts_it() {
    let mut core = opened();
    let before = written(&mut core);
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let command = ProposedCommand(
        serde_json::json!({
            "command": "citeEvidence", "evidence": "Sn4", "element": "ART_audit"
        })
        .as_object()
        .cloned()
        .unwrap_or_default(),
    );
    let filed = core
        .answer(
            Request::Propose(ProposeRequest {
                commands: vec![command],
                answers: Vec::new(),
                state: overview.of.state,
                preview: Some(false),
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
            context(),
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let Answer::Proposed(filed) = filed else {
        panic!("not proposed");
    };
    assert!(filed.created[0].is_empty());
    let id = filed.proposal.unwrap_or_else(|| panic!("no proposal"));
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    assert_eq!(cites(&core, "Sn4"), ["RES_shared", "ART_audit"]);
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn w104_a_stopped_citation_keeps_the_element_and_the_other_citer_and_is_one_undo_step() {
    let mut core = opened();
    let before = written(&mut core);
    let at = core.revision();
    applied(core.stop_citing("Sn4", "RES_shared"));
    assert_eq!(core.revision(), at + 1);
    assert_eq!(cites(&core, "Sn4"), Vec::<String>::new());
    assert_eq!(cites(&core, "Sn5"), ["RES_shared"]);
    // Kept, with its location, and still listed to cite again.
    let shared = row(&core, "RES_shared");
    assert_eq!(
        shared.location.as_deref(),
        Some("field/2026/braking-events.csv")
    );
    assert_eq!(shared.cited_by, [node("Sn5")]);
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn w104_refusals_change_nothing() {
    let mut core = opened();
    let before = written(&mut core);
    refused(core.stop_citing("G1", "ART_report"), "AF-EVID-001");
    refused(core.stop_citing("Sn1", "RES_shared"), "AF-EVID-017");
    refused(core.stop_citing("Sn1", "nothing"), "AF-EVID-017");
    assert_eq!(written(&mut core), before);
}

#[test]
fn w104_an_agent_proposes_a_stopped_citation_and_the_user_accepts_it() {
    let mut core = opened();
    let before = written(&mut core);
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let command = ProposedCommand(
        serde_json::json!({
            "command": "stopCiting", "evidence": "Sn1", "element": "RES_report"
        })
        .as_object()
        .cloned()
        .unwrap_or_default(),
    );
    let filed = core
        .answer(
            Request::Propose(ProposeRequest {
                commands: vec![command],
                answers: Vec::new(),
                state: overview.of.state,
                preview: Some(false),
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
            context(),
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let Answer::Proposed(filed) = filed else {
        panic!("not proposed");
    };
    let id = filed.proposal.unwrap_or_else(|| panic!("no proposal"));
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    assert_eq!(cites(&core, "Sn1"), ["ART_report"]);
    assert_eq!(row(&core, "RES_report").cited_by, []);
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}
