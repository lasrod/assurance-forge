//! GSN Metamodel files, opened read-only (GSN Metamodel files plan, GF-1;
//! GM2 to GM4): `testdata/sacm/gsn-metamodel.xmi`, written by hand from the
//! GSN Metamodel Specification v2.2, is read with the GSN classes declared,
//! drawn as the classes say with SupportedBy and InContextOf the right way
//! round, and never changed or saved: every edit is refused with
//! AF-EDIT-126, Save with AF-SAVE-013, an agent's proposal with AF-EDIT-126.

use af_api::contract::{EdgeKind, EditResult, NodeKind, OpenResult, TextField, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    let opened = core.open(&testdata("sacm/gsn-metamodel.xmi"));
    let OpenResult::Opened { read_only, .. } = opened else {
        panic!("not opened: {opened:?}");
    };
    assert_eq!(read_only.as_deref(), Some("AF-OPEN-005"));
    core
}

#[test]
fn a_gsn_metamodel_file_is_drawn_as_its_classes_say() {
    let core = opened();
    let kind = |id: &str| core.element(id).map(|details| details.kind);
    // R1 extended (GM3): the class, whatever the declaration v2.2 pins to
    // `asserted` says: A1 is an Assumption, J1 a Justification.
    assert_eq!(kind("G1"), Some(NodeKind::Goal));
    assert_eq!(kind("S1"), Some(NodeKind::Strategy));
    assert_eq!(kind("G2"), Some(NodeKind::Goal));
    assert_eq!(kind("Sn1"), Some(NodeKind::Solution));
    assert_eq!(kind("A1"), Some(NodeKind::Assumption));
    assert_eq!(kind("J1"), Some(NodeKind::Justification));
    for id in ["G1", "S1", "Sn1", "A1", "J1"] {
        let codes = core
            .element(id)
            .map(|details| details.codes)
            .unwrap_or_default();
        assert!(codes.is_empty(), "{id}: {codes:?}");
    }
    // SupportedBy and InContextOf run from the conclusion to the premise in
    // GSN, and are drawn so: G1 is the top, S1 under it, G2 and G3 under S1.
    let outline = core.outline().unwrap_or_else(|| panic!("outline"));
    let rows: Vec<(&str, u32)> = outline
        .rows
        .iter()
        .map(|row| (row.id.as_str(), row.level))
        .collect();
    assert_eq!(
        rows,
        [
            ("G1", 1),
            ("A1", 2),
            ("S1", 2),
            ("J1", 3),
            ("G2", 3),
            ("G3", 3),
            ("Sn1", 4),
        ]
    );
    let edge = |id: &str| core.relationship(id).map(|details| details.kind);
    assert_eq!(edge("r1"), Some(EdgeKind::SupportedBy));
    assert_eq!(edge("r5"), Some(EdgeKind::InContextOf));
}

#[test]
fn a_gsn_metamodel_file_is_never_changed_or_saved() {
    let mut core = opened();
    let revision = core.history().revision;
    assert_eq!(core.history().read_only.as_deref(), Some("AF-OPEN-005"));
    let refused = |result: EditResult| matches!(result, EditResult::Refused { ref code } if code == "AF-EDIT-126");
    assert!(refused(core.set_text(
        "G1",
        TextField::Statement,
        "Changed."
    )));
    assert!(refused(core.add(
        Some("G1"),
        af_api::contract::ElementKind::Goal,
        revision
    )));
    assert!(refused(core.remove("G3", revision)));
    assert!(refused(core.set_undeveloped("G3", true, revision)));
    assert!(refused(core.start_proposal(None, None, 1.0)));
    assert!(refused(core.undo()));
    // The details panel offers no edit: each refusal names the same code.
    let details = core.element("G3").expect("G3 is drawn");
    for refusal in [
        &details.edit_refusal,
        &details.undeveloped_refusal,
        &details.public_refusal,
        &details.participant_refusal,
    ] {
        assert_eq!(refusal.as_deref(), Some("AF-EDIT-126"));
    }
    // Nor in the Case Explorer: the module is neither removed nor added to.
    let module = core
        .packages()
        .into_iter()
        .find(|package| package.id == "m1")
        .expect("m1 listed");
    assert_eq!(module.removal_refusal.as_deref(), Some("AF-EDIT-126"));
    assert_eq!(module.inside_refusal.as_deref(), Some("AF-EDIT-126"));
    let line = core.relationship("r1").expect("r1 is drawn");
    assert_eq!(line.clear_refusal.as_deref(), Some("AF-EDIT-126"));
    assert_eq!(core.history().revision, revision);
    assert!(!core.history().modified);
    assert!(matches!(
        core.write(),
        WriteResult::Refused { ref code } if code == "AF-SAVE-013"
    ));
    // An agent's proposal is refused too (over MCP), with the same code.
    let state = match core.answer(af_agent::Request::CaseOverview, context()) {
        Ok(af_agent::Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let proposed = core.answer(
        af_agent::Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                serde_json::json!({ "command": "setText", "element": "G1", "field": "Statement",
                                    "text": "Changed.", "language": "en" })
                .as_object()
                .cloned()
                .unwrap_or_default(),
            )],
            answers: None,
            state,
            preview: None,
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    assert!(
        matches!(proposed, Err(ref refusal) if refusal.code == "AF-EDIT-126"),
        "{proposed:?}"
    );
    // Each code has its meaning for an agent.
    for code in ["AF-OPEN-005", "AF-EDIT-126", "AF-SAVE-013"] {
        assert!(af_agent::meanings::meaning(code).is_some(), "{code}");
    }
}

#[test]
fn a_sacm_file_is_still_read_strictly_and_can_be_edited() {
    let mut core = Core::without_fonts(Style::default(), "en");
    let OpenResult::Opened { read_only, .. } =
        core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"))
    else {
        panic!("not opened");
    };
    assert_eq!(read_only, None);
    assert_eq!(core.history().read_only, None);
    assert!(matches!(
        core.set_text("cl_top", TextField::Name, "Braking is safe"),
        EditResult::Applied { .. }
    ));
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "gsn-metamodel.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

/// What is checked: the file is a well-formed SACM model, so the only
/// errors are AF-GSN-007, a Strategy at the ends of SupportedBy as v2.2
/// draws one, which the mapping record makes the reasoning of an inference
/// (its fold, W, is an edit, and refused here).
#[test]
fn a_gsn_metamodel_file_is_checked_as_any_case() {
    let mut core = opened();
    let problems = core.problems().expect("problems");
    // None offers a repair: none is made on a read-only file.
    assert!(
        problems
            .problems
            .iter()
            .all(|problem| problem.repairs.is_empty())
    );
    let errors: std::collections::BTreeSet<(String, String)> = problems
        .problems
        .iter()
        .filter(|problem| format!("{:?}", problem.severity) == "Error")
        .map(|problem| {
            let element = problem.elements.first().map(|element| element.id.clone());
            (problem.code.clone(), element.unwrap_or_default())
        })
        .collect();
    assert_eq!(
        errors,
        [("AF-GSN-007".to_owned(), "S1".to_owned())]
            .into_iter()
            .collect()
    );
}

/// A review of a read-only file is kept after a crash (R2, FI12): its
/// recovery copy holds the review alone, since the document is never
/// changed, and Restore gives the findings back.
#[test]
fn a_review_of_a_gsn_metamodel_file_is_recovered() {
    let mut core = opened();
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let Some(guideline) = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
    else {
        panic!("setup: claim_review")
    };
    let filed = core.file_finding("G3", &[guideline], "Vague.", None, None, 1.0);
    assert!(
        matches!(filed, af_api::contract::ReviewResult::Done { .. }),
        "{filed:?}"
    );
    let af_api::contract::RecoveryCopy::Keep { copy, .. } =
        core.recovery_copy("gsn-metamodel.xmi", 2.0)
    else {
        panic!("no copy kept")
    };
    let mut again = opened();
    assert!(matches!(
        again.read_recovery(copy.as_bytes()),
        af_api::contract::FoundRecovery::Found {
            findings: 1,
            base_matches: true,
            ..
        }
    ));
    assert!(matches!(
        again.restore(copy.as_bytes()),
        EditResult::Reviewed { .. }
    ));
    let review = again.review().expect("a review");
    assert_eq!(review.findings.len(), 1);
    assert_eq!(again.history().revision, 1);
}

/// A SupportedBy that cannot be turned round, its ends all elements (here
/// two conclusions, where SACM's target is one): drawn as read it would say
/// the premise supports the conclusion, so the file is not opened as GSN,
/// and the strict read refuses it.
#[test]
fn a_line_that_cannot_be_turned_round_refuses_the_file() {
    let bytes = String::from_utf8(testdata("sacm/gsn-metamodel.xmi")).expect("UTF-8");
    let two = bytes.replace(
        r#"xmi:id="r2" assertionDeclaration="asserted" source="S1""#,
        r#"xmi:id="r2" assertionDeclaration="asserted" source="S1 G1""#,
    );
    assert_ne!(two, bytes, "setup");
    assert!(af_api::gsn_metamodel::read(two.as_bytes()).is_none());
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(core.open(two.as_bytes()), OpenResult::Refused(_)));
}
