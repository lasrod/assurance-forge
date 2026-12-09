//! A piece of evidence's `Artifact` given a version and a date (W53; issue
//! #671): the register reads them back, SCCG's pre-checks EV.7 and EV.8
//! clear once a version is given, undo takes each back, the file writes
//! strictly, and an agent proposes it.

use af_agent::{Answer, ProposeRequest, ProposedCommand, Request};
use af_api::contract::{ArtifactField, EditResult, EvidenceArtifact, OpenResult, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;
use sacm::xmi::{self, Mode, ReadOptions};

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

/// Each pre-check candidate about `element`, by its check.
fn candidates(core: &mut Core, element: &str) -> Vec<String> {
    core.problems()
        .unwrap_or_else(|| panic!("problems"))
        .problems
        .into_iter()
        .filter(|problem| problem.code.starts_with("check-"))
        .filter(|problem| problem.elements.iter().any(|named| named.id == element))
        .map(|problem| problem.code)
        .collect()
}

fn artifacts(core: &Core, evidence: &str) -> Vec<EvidenceArtifact> {
    core.evidence()
        .unwrap_or_else(|| panic!("evidence"))
        .rows
        .into_iter()
        .find(|row| row.id == evidence)
        .unwrap_or_else(|| panic!("no row {evidence}"))
        .artifacts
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

#[test]
fn ev7_clears_once_the_artifact_cited_has_a_version_and_undo_brings_it_back() {
    let mut core = opened();
    let before = written(&mut core);
    // Sn2 cites ART_plain, with no version, date or location.
    assert!(candidates(&mut core, "Sn2").contains(&"check-evidence-control-attributes".to_owned()));
    applied(core.set_evidence_artifact("Sn2", None, "Evidence", ArtifactField::Version, "rev C"));
    assert_eq!(
        artifacts(&core, "Sn2"),
        [EvidenceArtifact {
            artifact: "ART_plain".to_owned(),
            version: Some("rev C".to_owned()),
            date: None,
        }]
    );
    assert!(
        !candidates(&mut core, "Sn2").contains(&"check-evidence-control-attributes".to_owned()),
        "EV.7 still fires"
    );
    // The same again: nothing to do.
    assert!(matches!(
        core.set_evidence_artifact("Sn2", None, "Evidence", ArtifactField::Version, "rev C"),
        EditResult::Unchanged
    ));
    applied(core.set_evidence_artifact(
        "Sn2",
        Some("ART_plain"),
        "Evidence",
        ArtifactField::Date,
        "2026-12-03",
    ));
    // The file writes strictly and reads back with both.
    let xmi = written(&mut core);
    let back = xmi::read(
        xmi.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("{error:?}"))
    .into_document();
    let plain = back.get("ART_plain").unwrap_or_else(|| panic!("ART_plain"));
    assert_eq!(
        (plain.version(), plain.date()),
        (Some("rev C"), Some("2026-12-03"))
    );
    // Each is one undo step.
    applied(core.undo());
    assert_eq!(artifacts(&core, "Sn2")[0].date, None);
    applied(core.undo());
    assert_eq!(written(&mut core), before);
    assert!(candidates(&mut core, "Sn2").contains(&"check-evidence-control-attributes".to_owned()));
}

#[test]
fn ev8_clears_once_a_mutable_source_is_given_a_version_in_a_new_artifact() {
    let mut core = opened();
    // Sn3 cites only a wiki page: no Artifact, so a new one is made.
    assert!(candidates(&mut core, "Sn3").contains(&"check-evidence-state-fixed".to_owned()));
    let EditResult::Applied { created, .. } =
        core.set_evidence_artifact("Sn3", None, "Evidence", ArtifactField::Version, "page v42")
    else {
        panic!("not applied");
    };
    assert_eq!(created.len(), 1, "{created:?}");
    assert_eq!(artifacts(&core, "Sn3")[0].artifact, created[0]);
    assert!(
        !candidates(&mut core, "Sn3").contains(&"check-evidence-state-fixed".to_owned()),
        "EV.8 still fires"
    );
}

#[test]
fn the_refusals_are_codes() {
    let mut core = opened();
    let code = |result: EditResult| match result {
        EditResult::Refused { code } => code,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        code(core.set_evidence_artifact("G1", None, "Evidence", ArtifactField::Date, "x")),
        "AF-EVID-001"
    );
    assert_eq!(
        code(core.set_evidence_artifact(
            "Sn2",
            Some("ART_vr"),
            "Evidence",
            ArtifactField::Date,
            "x"
        )),
        "AF-EVID-008"
    );
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

#[test]
fn w53_an_agent_proposes_a_version_and_a_date_and_the_user_accepts_them() {
    let mut core = opened();
    let before = written(&mut core);
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let command = |field: &str, text: &str| {
        ProposedCommand(
            serde_json::json!({
                "command": "setEvidenceArtifact", "evidence": "Sn3", "artifact": null,
                "newPackageName": "Evidence", "field": field, "text": text
            })
            .as_object()
            .cloned()
            .unwrap_or_default(),
        )
    };
    let filed = core
        .answer(
            Request::Propose(ProposeRequest {
                commands: vec![
                    command("Version", "page v42"),
                    command("Date", "2026-12-01"),
                ],
                answers: None,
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
    // The first makes the Artifact; the second sets it, the only one cited.
    assert_eq!(filed.created[0].len(), 1);
    assert!(filed.created[1].is_empty());
    let id = filed.proposal.unwrap_or_else(|| panic!("no proposal"));
    assert_eq!(written(&mut core), before, "applied before it was accepted");
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    let dates = &artifacts(&core, "Sn3")[0];
    assert_eq!(
        (dates.version.as_deref(), dates.date.as_deref()),
        (Some("page v42"), Some("2026-12-01"))
    );
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn an_agent_reads_the_ids_a_solution_cites_to_name_one() {
    // AF-EVID-004 and AF-EVID-009 ask the agent to name a Resource or an
    // Artifact: `element` gives it their ids, with what each holds.
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(core.open(&bytes), OpenResult::Opened { .. }));
    let mut element = |id: &str| match core.answer(
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
        context(),
    ) {
        Ok(Answer::Element(element)) => element.evidence,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        element("Sn1"),
        Some(af_agent::Cites {
            resources: vec![af_agent::CitedResource {
                id: "RES_report".to_owned(),
                location: "https://example.org/reports/brake-0412.pdf".to_owned(),
            }],
            artifacts: vec![af_agent::CitedArtifact {
                id: "ART_report".to_owned(),
                version: None,
                date: None,
            }],
        })
    );
    assert_eq!(
        element("Sn7"),
        Some(af_agent::Cites {
            resources: Vec::new(),
            artifacts: Vec::new(),
        })
    );
    // No other node has it.
    assert_eq!(element("G1"), None);
}
