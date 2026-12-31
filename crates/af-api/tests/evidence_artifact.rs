//! A piece of evidence's `Artifact` given a name, a version and a date (W53;
//! issues #671 and #1362): the register reads them back, SCCG's pre-checks EV.7 and EV.8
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
    applied(core.set_evidence_artifact(
        "Sn2",
        None,
        "Evidence",
        ArtifactField::Version,
        "rev C",
        None,
    ));
    assert_eq!(
        artifacts(&core, "Sn2"),
        [EvidenceArtifact {
            artifact: "ART_plain".to_owned(),
            name: Some("Validation report".to_owned()),
            name_language: None,
            version: Some("rev C".to_owned()),
            date: None,
            owner: None,
            status: None,
            covers: Vec::new(),
        }]
    );
    assert!(
        !candidates(&mut core, "Sn2").contains(&"check-evidence-control-attributes".to_owned()),
        "EV.7 still fires"
    );
    // The same again: nothing to do.
    assert!(matches!(
        core.set_evidence_artifact(
            "Sn2",
            None,
            "Evidence",
            ArtifactField::Version,
            "rev C",
            None
        ),
        EditResult::Unchanged
    ));
    applied(core.set_evidence_artifact(
        "Sn2",
        Some("ART_plain"),
        "Evidence",
        ArtifactField::Date,
        "2026-12-03",
        None,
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
    let EditResult::Applied { created, .. } = core.set_evidence_artifact(
        "Sn3",
        None,
        "Evidence",
        ArtifactField::Version,
        "page v42",
        None,
    ) else {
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
        code(core.set_evidence_artifact("G1", None, "Evidence", ArtifactField::Date, "x", None)),
        "AF-EVID-001"
    );
    assert_eq!(
        code(core.set_evidence_artifact(
            "Sn2",
            Some("ART_vr"),
            "Evidence",
            ArtifactField::Date,
            "x",
            None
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
                name: Some("Brake test report, issue 3".to_owned()),
                version: None,
                date: None,
                owner: None,
                status: None,
                covers: Vec::new(),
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

#[test]
fn issue_1362_a_name_makes_the_artifact_and_reads_back_as_cited() {
    let mut core = opened();
    let before = written(&mut core);
    // Sn3 cites only a wiki page: the name makes the Artifact, holding it
    // alone, in the language asked.
    let EditResult::Applied { created, .. } = core.set_evidence_artifact(
        "Sn3",
        None,
        "Evidence",
        ArtifactField::Name,
        "Independent Assessment 13",
        Some("en"),
    ) else {
        panic!("not applied");
    };
    assert_eq!(created.len(), 1, "{created:?}");
    assert_eq!(
        artifacts(&core, "Sn3"),
        [EvidenceArtifact {
            artifact: created[0].clone(),
            name: Some("Independent Assessment 13".to_owned()),
            name_language: Some("en".to_owned()),
            version: None,
            date: None,
            owner: None,
            status: None,
            covers: Vec::new(),
        }]
    );
    // What it cites reads back with the name (Cites Artifact "...").
    let row = core
        .evidence()
        .unwrap_or_else(|| panic!("evidence"))
        .rows
        .into_iter()
        .find(|row| row.id == "Sn3")
        .unwrap_or_else(|| panic!("no row"));
    assert!(
        row.cites
            .iter()
            .any(|cited| cited.class.as_deref() == Some("Artifact")
                && cited.name.as_deref() == Some("Independent Assessment 13")),
        "{:?}",
        row.cites
    );
    // The same again: nothing to do. Cleared: the Artifact stays.
    assert!(matches!(
        core.set_evidence_artifact(
            "Sn3",
            None,
            "Evidence",
            ArtifactField::Name,
            "Independent Assessment 13",
            Some("en")
        ),
        EditResult::Unchanged
    ));
    applied(core.set_evidence_artifact(
        "Sn3",
        None,
        "Evidence",
        ArtifactField::Name,
        "",
        Some("en"),
    ));
    assert_eq!(artifacts(&core, "Sn3")[0].artifact, created[0]);
    assert_eq!(artifacts(&core, "Sn3")[0].name, None);
    // Each is one undo step.
    applied(core.undo());
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn issue_1362_a_name_in_a_third_language_is_refused() {
    let mut core = opened();
    let before = written(&mut core);
    // Neither English nor the case's second language, nor the name's own.
    assert!(matches!(
        core.set_evidence_artifact("Sn3", None, "Evidence", ArtifactField::Name, "Bericht", Some("de")),
        EditResult::Refused { ref code } if code == "AF-EDIT-127"
    ));
    // A version takes no language: one given is not checked.
    applied(core.set_evidence_artifact(
        "Sn2",
        None,
        "Evidence",
        ArtifactField::Version,
        "1",
        Some("de"),
    ));
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn issue_1362_an_agent_proposes_an_artifact_name_and_the_user_accepts_it() {
    let mut core = opened();
    let before = written(&mut core);
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let command = |field: &str, text: &str| {
        ProposedCommand(
            serde_json::json!({
                "command": "setEvidenceArtifact", "evidence": "Sn3", "artifact": null,
                "newPackageName": "Evidence", "field": field, "text": text, "language": "en"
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
                    command("Name", "Wiki export"),
                    command("Version", "page v42"),
                ],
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
    assert_eq!(filed.created[0].len(), 1);
    assert!(filed.created[1].is_empty());
    let id = filed.proposal.unwrap_or_else(|| panic!("no proposal"));
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    let made = &artifacts(&core, "Sn3")[0];
    assert_eq!(
        (
            made.name.as_deref(),
            made.name_language.as_deref(),
            made.version.as_deref()
        ),
        (Some("Wiki export"), Some("en"), Some("page v42"))
    );
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

/// #1362 review: a name written where there was none needs its language,
/// or it would be tagged English whatever it is in (AF-EVID-010); the
/// version and date need none, and a name that has text keeps its own.
#[test]
fn issue_1362_a_new_artifact_name_with_no_language_is_refused() {
    let mut core = opened();
    let before = written(&mut core);
    // Sn3 cites no Artifact: a name with no language would make one.
    assert!(matches!(
        core.set_evidence_artifact("Sn3", None, "Evidence", ArtifactField::Name, "報告書", None),
        EditResult::Refused { ref code } if code == "AF-EVID-010"
    ));
    assert_eq!(written(&mut core), before);
    // So is an agent's proposal of it, which files nothing.
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let refused = core
        .answer(
            Request::Propose(ProposeRequest {
                commands: vec![ProposedCommand(
                    serde_json::json!({
                        "command": "setEvidenceArtifact", "evidence": "Sn3", "artifact": null,
                        "newPackageName": "Evidence", "field": "Name", "text": "報告書"
                    })
                    .as_object()
                    .cloned()
                    .unwrap_or_default(),
                )],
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
        .err()
        .unwrap_or_else(|| panic!("proposed"));
    assert_eq!(refused.code, "AF-REVIEW-028");
    assert_eq!(refused.arguments[..2], ["1", "AF-EVID-010"]);
    // An empty language is no way past it: a new Artifact has no name
    // whose language it could be, and the name would have none.
    assert!(matches!(
        core.set_evidence_artifact("Sn3", None, "Evidence", ArtifactField::Name, "報告書", Some("")),
        EditResult::Refused { ref code } if code == "AF-EVID-010"
    ));
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let refused = core
        .answer(
            Request::Propose(ProposeRequest {
                commands: vec![ProposedCommand(
                    serde_json::json!({
                        "command": "setEvidenceArtifact", "evidence": "Sn3", "artifact": null,
                        "newPackageName": "Evidence", "field": "Name", "text": "報告書", "language": ""
                    })
                    .as_object()
                    .cloned()
                    .unwrap_or_default(),
                )],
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
        .err()
        .unwrap_or_else(|| panic!("proposed"));
    assert_eq!(refused.code, "AF-REVIEW-028");
    assert_eq!(refused.arguments[..2], ["1", "AF-EVID-010"]);
    assert_eq!(written(&mut core), before);
    // A version needs none, and the Artifact it makes has no name to tag.
    applied(core.set_evidence_artifact("Sn3", None, "Evidence", ArtifactField::Version, "1", None));
    // Its name, still without text, is refused without a language too.
    assert!(matches!(
        core.set_evidence_artifact("Sn3", None, "Evidence", ArtifactField::Name, "報告書", None),
        EditResult::Refused { ref code } if code == "AF-EVID-010"
    ));
    // With one, it is written in it; renamed after with none, it keeps it.
    applied(core.set_evidence_artifact(
        "Sn3",
        None,
        "Evidence",
        ArtifactField::Name,
        "報告書",
        Some("ja"),
    ));
    applied(core.set_evidence_artifact(
        "Sn3",
        None,
        "Evidence",
        ArtifactField::Name,
        "報告書 第2版",
        None,
    ));
    let made = &artifacts(&core, "Sn3")[0];
    assert_eq!(
        (made.name.as_deref(), made.name_language.as_deref()),
        (Some("報告書 第2版"), Some("ja"))
    );
    for _ in 0..3 {
        applied(core.undo());
    }
    assert_eq!(written(&mut core), before);
}

#[test]
fn issue_1416_an_owner_and_a_status_clear_ev7_and_an_agent_reads_them() {
    let mut core = opened();
    let before = written(&mut core);
    let ev7 = "check-evidence-control-attributes".to_owned();
    assert!(candidates(&mut core, "Sn2").contains(&ev7));
    for (field, text) in [
        (ArtifactField::Owner, "Brake test team"),
        (ArtifactField::Status, "Approved"),
    ] {
        applied(core.set_evidence_artifact("Sn2", None, "Evidence", field, text, None));
    }
    let held = artifacts(&core, "Sn2").swap_remove(0);
    assert_eq!(held.owner.as_deref(), Some("Brake test team"));
    assert_eq!(held.status.as_deref(), Some("Approved"));
    assert!(!candidates(&mut core, "Sn2").contains(&ev7));
    let element = match core.answer(
        Request::Element(af_agent::ElementRequest {
            id: "Sn2".to_owned(),
        }),
        context(),
    ) {
        Ok(Answer::Element(element)) => element,
        other => panic!("{other:?}"),
    };
    let cited = element
        .evidence
        .unwrap_or_else(|| panic!("no evidence"))
        .artifacts
        .swap_remove(0);
    assert_eq!(cited.owner.as_deref(), Some("Brake test team"));
    assert_eq!(cited.status.as_deref(), Some("Approved"));
    // Each is one undo step, and undone the file is as it was.
    for _ in 0..2 {
        applied(core.undo());
    }
    assert_eq!(written(&mut core), before);
}

#[test]
fn issue_1416_a_proposed_owner_says_a_new_artifact_only_when_it_makes_one() {
    let mut core = opened();
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    // Sn2 cites an Artifact already; Sn3 cites none.
    let commands = ["Sn2", "Sn3"]
        .into_iter()
        .map(|evidence| {
            ProposedCommand(
                serde_json::json!({
                    "command": "setEvidenceArtifact", "evidence": evidence, "artifact": null,
                    "newPackageName": "Evidence", "field": "Owner", "text": "Test team"
                })
                .as_object()
                .cloned()
                .unwrap_or_default(),
            )
        })
        .collect();
    let filed = core.answer(
        Request::Propose(ProposeRequest {
            commands,
            answers: Vec::new(),
            state: overview.of.state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    assert!(matches!(filed, Ok(Answer::Proposed(_))), "{filed:?}");
    let review = core.review().unwrap_or_else(|| panic!("review"));
    let changes = &review.proposals[0].changes;
    // A first owner is a label of the Artifact cited: nothing made to say.
    assert_eq!(changes[0].created, Vec::<String>::new());
    assert_eq!(changes[0].artifact_field, Some(ArtifactField::Owner));
    assert!(!changes[1].created.is_empty());
}
