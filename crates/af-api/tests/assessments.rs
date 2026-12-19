//! Per-guideline assessments in the core (D3 of the SCCG 0.12 plan, L6c):
//! the review state lists them and how each pass of a node stands, and the
//! recovery copy keeps them as version 17, which earlier versions do not
//! read.

use af_api::contract::{AssessGuideline, AssessmentCode, OpenResult, ReviewResult};
use af_api::{Core, FoundRecovery, RecoveryCopy};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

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

/// The evidence profile's guidelines: it has no passes.
fn evidence() -> Vec<String> {
    af_sccg::built_in()
        .ok()
        .and_then(|catalogue| {
            catalogue
                .review_profiles
                .iter()
                .find(|each| each.id == "evidence_review")
                .map(|profile| profile.guideline_ids.clone())
        })
        .unwrap_or_default()
}

fn asked(guideline: &str, code: &str) -> AssessGuideline {
    AssessGuideline {
        guideline: guideline.to_owned(),
        code: code.to_owned(),
        package: None,
        package_state: None,
        reason: None,
    }
}

fn done(result: ReviewResult) -> Result<(), (String, Vec<String>)> {
    match result {
        ReviewResult::Done { .. } => Ok(()),
        ReviewResult::Refused { code, arguments } => Err((code, arguments)),
    }
}

#[test]
fn d3_the_review_lists_assessments_and_how_each_pass_stands() {
    let mut core = opened();
    let ids = evidence();
    let mut stopped = asked(&ids[1], "cannot_judge");
    stopped.package = Some("EVIDENCE_ITEM".to_owned());
    stopped.package_state = Some("not_implemented".to_owned());
    assert_eq!(
        done(core.assess(
            "Sn1",
            &[asked(&ids[0], "no_finding"), stopped],
            Some("Ana"),
            AT
        )),
        Ok(())
    );
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let assessments = review.assessments.unwrap_or_default();
    assert_eq!(assessments.len(), 2);
    assert_eq!(assessments[0].code, AssessmentCode::NoFinding);
    assert_eq!(assessments[1].code, AssessmentCode::CannotJudge);
    assert_eq!(assessments[1].package.as_deref(), Some("EVIDENCE_ITEM"));
    assert_eq!(
        assessments[1].package_state.as_deref(),
        Some("not_implemented")
    );
    assert_eq!(assessments[0].node.id, "Sn1");
    let coverage = review.coverage.unwrap_or_default();
    let sn1 = coverage
        .iter()
        .find(|each| each.node == "Sn1")
        .unwrap_or_else(|| panic!("Sn1 in {coverage:?}"));
    assert_eq!(sn1.profile, "evidence_review");
    assert_eq!(sn1.passes.len(), 1);
    let pass = &sn1.passes[0];
    assert_eq!(pass.pass, None);
    assert_eq!(pass.guidelines.len(), ids.len());
    assert_eq!(pass.guidelines[0].assessed, Some(AssessmentCode::NoFinding));
    assert_eq!(
        pass.guidelines[1].assessed,
        Some(AssessmentCode::CannotJudge)
    );
    assert!(!pass.completed);
    assert!(!pass.clean);
    // Marked as having found nothing: completed, and not clean, as one
    // guideline could not be judged.
    assert_eq!(
        done(core.mark_nothing_found("Sn1", None, None, AT + 1.0)),
        Ok(())
    );
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let pass = &review.coverage.unwrap_or_default()[0].passes[0];
    assert!(pass.completed);
    assert!(!pass.clean);
    // A refusal is the core's code, and nothing changes.
    let revision = core.review().map(|review| review.revision);
    assert_eq!(
        done(core.assess("Sn1", &[asked(&ids[2], "finding")], None, AT)),
        Err(("AF-REVIEW-061".to_owned(), vec!["finding".to_owned()]))
    );
    assert_eq!(core.review().map(|review| review.revision), revision);
    // Removed.
    assert_eq!(done(core.remove_assessment("Sn1", &ids[1])), Ok(()));
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    assert_eq!(review.assessments.unwrap_or_default().len(), 1);
    let pass = &review.coverage.unwrap_or_default()[0].passes[0];
    assert!(pass.completed);
    assert!(pass.clean);
}

#[test]
fn d3_the_recovery_copy_keeps_assessments_as_version_17() {
    let mut core = opened();
    let ids = evidence();
    // A review with none is written as before.
    assert_eq!(done(core.mark_nothing_found("Sn2", None, None, AT)), Ok(()));
    let copy = |core: &mut Core| match core.recovery_copy("prechecks.sacm.xmi", AT + 2.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let before: serde_json::Value =
        serde_json::from_str(&copy(&mut core)).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(before["version"], 4);
    assert_eq!(
        done(core.assess("Sn1", &[asked(&ids[0], "not_applicable")], None, AT)),
        Ok(())
    );
    let kept = copy(&mut core);
    let envelope: serde_json::Value =
        serde_json::from_str(&kept).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(envelope["version"], 17);
    let mut again = opened();
    assert!(!matches!(
        again.restore(kept.as_bytes()),
        af_api::contract::EditResult::Refused { .. }
    ));
    let restored = again.review().and_then(|review| review.assessments);
    assert_eq!(
        restored.map(|each| each
            .into_iter()
            .map(|each| (each.guideline, each.code))
            .collect::<Vec<_>>()),
        Some(vec![(ids[0].clone(), AssessmentCode::NotApplicable)])
    );
    // An earlier version holding it is not read: a build before it would
    // drop the assessments.
    for version in 2..17 {
        let older = kept.replace("\"version\":17", &format!("\"version\":{version}"));
        assert_ne!(older, kept, "setup");
        assert!(
            matches!(
                opened().read_recovery(older.as_bytes()),
                FoundRecovery::Unreadable { .. }
            ),
            "version {version}"
        );
    }
}
