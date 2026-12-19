//! The review through the core (milestone 4, step 1, G2): findings filed,
//! changed and removed by the core's calls, with their states; open findings
//! in the problem list's Review source (FI10); the review apart from the
//! document's revision and history (FI6); and the recovery copy carrying the
//! findings, version 1 copies still read (FI12).

use af_api::contract::{
    ArgumentValue, EditResult, FindingChange, FindingState, FindingStatus, OpenResult, Problem,
    ProblemSeverity, ProblemSource, ReviewResult, TextField,
};
use af_api::{Core, FoundRecovery, RecoveryCopy};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn sample() -> Vec<u8> {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened(bytes: &[u8]) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

/// The first guideline of the claim profile's first pass.
fn claim_guideline() -> String {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
        .unwrap_or_else(|| panic!("setup: claim_review"))
}

fn file(core: &mut Core, node: &str) -> ReviewResult {
    core.file_finding(
        node,
        &[claim_guideline()],
        "Vague.\nMore.",
        None,
        Some("Ana"),
        AT,
    )
}

fn done(result: ReviewResult) -> (u32, Option<String>) {
    match result {
        ReviewResult::Done {
            revision, finding, ..
        } => (revision, finding),
        ReviewResult::Refused { code, arguments } => panic!("refused {code} {arguments:?}"),
    }
}

fn code(result: ReviewResult) -> String {
    match result {
        ReviewResult::Refused { code, .. } => code,
        ReviewResult::Done { .. } => panic!("done"),
    }
}

fn reviewed(core: &mut Core) -> Vec<Problem> {
    core.problems()
        .unwrap_or_else(|| panic!("open"))
        .problems
        .into_iter()
        .filter(|problem| problem.source == ProblemSource::Review)
        .collect()
}

fn state(core: &Core, id: &str) -> FindingState {
    core.review()
        .unwrap_or_else(|| panic!("open"))
        .findings
        .into_iter()
        .find(|finding| finding.id == id)
        .map(|finding| finding.state)
        .unwrap_or_else(|| panic!("no {id}"))
}

#[test]
fn nothing_open_is_refused() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert_eq!(code(file(&mut core, "G1")), "AF-REVIEW-010");
    assert_eq!(core.review(), None);
}

#[test]
fn a_finding_is_filed_and_changed_through_the_core() {
    let mut core = opened(&sample());
    let revision = core.revision();
    assert_eq!(done(file(&mut core, "G3")), (1, Some("F1".to_owned())));
    // The review is not the document (FI6).
    assert_eq!(core.revision(), revision);
    let history = core.history();
    assert!(
        !history.can_undo && !history.modified,
        "filing is not an undo step, nor a change of the document"
    );

    let review = core.review().unwrap_or_else(|| panic!("open"));
    assert_eq!(review.revision, 1);
    let finding = &review.findings[0];
    assert_eq!(finding.node.id, "G3");
    assert_eq!(finding.node.identifier.as_deref(), Some("G3"));
    assert_eq!(finding.guidelines, vec![claim_guideline()]);
    assert_eq!(finding.reviewer.as_deref(), Some("Ana"));
    assert_eq!(
        finding.filed_against.statement[0].text,
        "Unintended braking is mitigated."
    );
    assert_eq!(finding.status, FindingStatus::Open);
    assert_eq!(finding.state, FindingState::Current);

    // A refusal says its code: Sn1 is evidence, not reviewed as a claim.
    assert_eq!(code(file(&mut core, "Sn1")), "AF-REVIEW-005");
    assert_eq!(code(core.reopen_finding("F9")), "AF-REVIEW-009");

    assert_eq!(
        done(core.edit_finding(
            "F1",
            &[claim_guideline()],
            "Vaguer.",
            Some("Say how."),
            AT + 1.0
        )),
        (2, Some("F1".to_owned()))
    );
    assert_eq!(
        done(core.resolve_finding("F1", Some("Bo"), None, AT + 2.0)).0,
        3
    );
    assert!(matches!(
        core.review()
            .map(|review| review.findings[0].status.clone()),
        Some(FindingStatus::Resolved { .. })
    ));
    assert_eq!(done(core.reopen_finding("F1")).0, 4);
    assert_eq!(done(core.confirm_finding("F1")).0, 4, "current: no change");
    assert_eq!(done(core.remove_finding("F1")), (5, None));
    assert!(
        core.review()
            .is_some_and(|review| review.findings.is_empty())
    );
}

#[test]
fn fi10_open_findings_are_warnings_in_the_review_source() {
    let mut core = opened(&sample());
    let before = core.problems().unwrap_or_else(|| panic!("open"));
    assert_eq!(before.review_revision, 0);
    done(file(&mut core, "G3"));

    let problems = core.problems().unwrap_or_else(|| panic!("open"));
    assert_eq!(
        problems.revision, before.revision,
        "the document's revision is as it was"
    );
    assert_eq!(problems.review_revision, 1);
    assert_eq!(problems.counts.warnings, before.counts.warnings + 1);
    let found = reviewed(&mut core);
    assert_eq!(found.len(), 1);
    let problem = &found[0];
    assert_eq!(problem.code, "AF-REVIEW-101");
    assert_eq!(problem.severity, ProblemSeverity::Warning);
    assert_eq!(problem.requirement, Some(claim_guideline()));
    assert_eq!(problem.elements[0].id, "G3");
    let arguments: Vec<(&str, &ArgumentValue)> = problem
        .arguments
        .iter()
        .map(|argument| (argument.name.as_str(), &argument.value))
        .collect();
    assert_eq!(
        arguments,
        vec![
            ("finding", &ArgumentValue::Text("F1".to_owned())),
            ("problem", &ArgumentValue::Text("Vague.".to_owned())),
        ]
    );
    // In the list's order: warnings after errors, before information.
    let list = core.problems().unwrap_or_else(|| panic!("open")).problems;
    let at = list
        .iter()
        .position(|each| each.source == ProblemSource::Review);
    assert!(
        list.iter()
            .take(at.unwrap_or(0))
            .all(|each| each.severity != ProblemSeverity::Info)
    );

    // Its node changes: stale (AF-REVIEW-102).
    assert!(matches!(
        core.set_text(
            "G3",
            TextField::Statement,
            "Unintended braking is detected."
        ),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        state(&core, "F1"),
        FindingState::Stale {
            changes: vec![FindingChange::Statement]
        }
    );
    assert_eq!(reviewed(&mut core)[0].code, "AF-REVIEW-102");
    // Undone: current again.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(state(&core, "F1"), FindingState::Current);
    assert_eq!(reviewed(&mut core)[0].code, "AF-REVIEW-101");

    // Resolved: no problem.
    done(core.resolve_finding("F1", None, None, AT));
    assert!(reviewed(&mut core).is_empty());
}

#[test]
fn fi12_a_copy_is_kept_for_findings_alone_and_restores_them() {
    let bytes = sample();
    let mut core = opened(&bytes);
    // Saved, and no findings: no copy.
    assert!(matches!(
        core.recovery_copy("case.sacm.xmi", AT),
        RecoveryCopy::Remove { .. }
    ));
    done(file(&mut core, "G3"));
    done(file(&mut core, "G2"));
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("case.sacm.xmi", AT) else {
        panic!("no copy for findings");
    };
    assert!(
        copy.contains("\"version\":2"),
        "a copy with findings is version 2"
    );

    // The application ended; the file is opened again.
    let mut again = opened(&bytes);
    assert_eq!(
        again.read_recovery(copy.as_bytes()),
        FoundRecovery::Found {
            name: "case.sacm.xmi".to_owned(),
            written_at: AT,
            base_matches: true,
            findings: 2,
            proposals: 0,
            marks: 0,
            requests: 0,
            review_of_other_file: false,
        }
    );
    let revision = again.revision();
    // The document is the file's: the findings come back alone.
    assert_eq!(
        again.restore(copy.as_bytes()),
        EditResult::Reviewed { review_revision: 1 }
    );
    assert_eq!(again.revision(), revision);
    let review = again.review().unwrap_or_else(|| panic!("open"));
    assert_eq!(review.revision, 1);
    let ids: Vec<&str> = review
        .findings
        .iter()
        .map(|finding| finding.id.as_str())
        .collect();
    assert_eq!(ids, ["F1", "F2"]);
    assert_eq!(reviewed(&mut again).len(), 2, "the problem list has them");
    // No id is given twice.
    assert_eq!(done(file(&mut again, "G1")).1.as_deref(), Some("F3"));
}

#[test]
fn fi12_undoing_a_restore_leaves_the_findings() {
    let bytes = sample();
    let mut core = opened(&bytes);
    assert!(matches!(
        core.set_text(
            "G3",
            TextField::Statement,
            "Unintended braking is detected."
        ),
        EditResult::Applied { .. }
    ));
    done(file(&mut core, "G3"));
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("case.sacm.xmi", AT) else {
        panic!("no copy");
    };

    let mut again = opened(&bytes);
    assert!(matches!(
        again.restore(copy.as_bytes()),
        EditResult::Applied { .. }
    ));
    assert_eq!(state(&again, "F1"), FindingState::Current);
    // Undo takes the document back to the file's; the finding stays, stale
    // against it, as it is.
    assert!(matches!(again.undo(), EditResult::Applied { .. }));
    assert_eq!(
        state(&again, "F1"),
        FindingState::Stale {
            changes: vec![FindingChange::Statement]
        }
    );
}

#[test]
fn fi12_a_copy_without_findings_is_version_1_and_versions_say_what_they_hold() {
    let bytes = sample();
    let mut core = opened(&bytes);
    assert!(matches!(
        core.set_text(
            "G3",
            TextField::Statement,
            "Unintended braking is detected."
        ),
        EditResult::Applied { .. }
    ));
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("case.sacm.xmi", AT) else {
        panic!("no copy");
    };
    assert!(copy.contains("\"version\":1"), "{copy}");
    assert!(!copy.contains("\"review\""), "{copy}");
    let again = opened(&bytes);
    assert!(matches!(
        again.read_recovery(copy.as_bytes()),
        FoundRecovery::Found { findings: 0, .. }
    ));
    // A version 2 copy without findings, or a version 1 copy with them, is
    // not one this build wrote: set aside (R7).
    let odd = copy.replace("\"version\":1", "\"version\":2");
    assert!(matches!(
        again.read_recovery(odd.as_bytes()),
        FoundRecovery::Unreadable { .. }
    ));
    done(file(&mut core, "G3"));
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("case.sacm.xmi", AT) else {
        panic!("no copy");
    };
    let odd = copy.replace("\"version\":2", "\"version\":1");
    assert!(matches!(
        again.read_recovery(odd.as_bytes()),
        FoundRecovery::Unreadable { .. }
    ));
}

#[test]
fn a_finding_carries_its_nodes_profile_now_and_none_once_the_node_is_gone() {
    let mut core = opened(&sample());
    done(file(&mut core, "G3"));
    let profile = |core: &Core| {
        core.review()
            .and_then(|review| review.findings.into_iter().next())
            .and_then(|finding| finding.profile)
    };
    assert_eq!(profile(&core).as_deref(), Some("claim_review"));
    let revision = core.revision();
    assert!(matches!(
        core.remove("G3", revision),
        EditResult::Applied { .. }
    ));
    assert_eq!(state(&core, "F1"), FindingState::Orphaned);
    assert_eq!(profile(&core), None);
}

/// #1307: the statement a finding was filed against is marked as the case
/// is read: a value with an empty `lang`, as one with none, is read as
/// English, so it says no language of its own (null), never "in no
/// language" (an empty one).
#[test]
fn issue_1307_a_statement_filed_against_with_an_empty_lang_is_read_as_english() {
    let text = String::from_utf8(sample()).unwrap_or_else(|error| panic!("setup: {error}"));
    let emptied = text.replacen(
        r#"<value lang="en" content="Unintended braking is mitigated." />"#,
        r#"<value lang="" content="Unintended braking is mitigated." />"#,
        1,
    );
    assert_ne!(emptied, text, "setup: G3's statement");
    let mut core = opened(emptied.as_bytes());
    done(file(&mut core, "G3"));
    let review = core.review().unwrap_or_else(|| panic!("open"));
    let said = &review.findings[0].filed_against.statement;
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].text, "Unintended braking is mitigated.");
    assert_eq!(said[0].lang, None);
}

/// D1 of the SCCG 0.12 plan, through the core the interface calls: a
/// finding filed or edited with two guidelines is refused with
/// AF-REVIEW-060, naming both, and nothing is filed or changed.
#[test]
fn two_guidelines_are_refused_through_the_core() {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let two: Vec<String> = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[..2].to_vec())
        .unwrap_or_else(|| panic!("setup: claim_review"));
    let mut core = opened(&sample());
    let refused = core.file_finding("G3", &two, "Vague.", None, None, AT);
    assert_eq!(
        refused,
        ReviewResult::Refused {
            code: "AF-REVIEW-060".to_owned(),
            arguments: two.clone(),
        }
    );
    assert!(
        core.review()
            .is_none_or(|review| review.findings.is_empty())
    );
    done(file(&mut core, "G3"));
    assert_eq!(
        code(core.edit_finding("F1", &two, "Vague.", None, AT + 1.0)),
        "AF-REVIEW-060"
    );
    let review = core.review().unwrap_or_else(|| panic!("open"));
    assert_eq!(review.findings[0].guidelines, vec![claim_guideline()]);
    assert_eq!(review.revision, 1);
}
