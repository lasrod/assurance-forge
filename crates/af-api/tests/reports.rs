//! Review reports through the core (milestone 4, step 4, G2): the review's
//! saved state and what follows it (RR8), writing a report and marking it
//! saved (RR7), and opening one in place of the review (RR6).

use af_api::contract::{
    EditResult, OpenResult, ReviewOpened, ReviewResult, ReviewWrite, TextField,
};
use af_api::{Core, RecoveryCopy};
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

fn file(core: &mut Core, node: &str) {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let guideline = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
        .unwrap_or_else(|| panic!("setup: claim_review"));
    match core.file_finding(node, &[guideline], "Vague.", None, Some("Ana"), AT) {
        ReviewResult::Done { .. } => {}
        ReviewResult::Refused { code, arguments } => panic!("{code} {arguments:?}"),
    }
}

fn written(core: &Core) -> (u32, String) {
    match core.write_review("prechecks.sacm.xmi", AT) {
        ReviewWrite::Written {
            review_revision,
            json,
        } => (review_revision, json),
        ReviewWrite::Refused { code } => panic!("{code}"),
    }
}

fn review_modified(core: &Core) -> bool {
    core.history().review_modified
}

#[test]
fn rr8_the_review_is_saved_when_written_and_marked_and_changes_after() {
    let mut core = opened();
    // A review that has nothing is saved: nothing would be lost.
    assert!(!review_modified(&core));
    assert!(matches!(
        core.recovery_copy("case.sacm.xmi", AT),
        RecoveryCopy::Remove { .. }
    ));

    file(&mut core, "G3");
    assert!(review_modified(&core));
    // The window's mark is the case's: the case has no changes.
    assert!(!core.history().modified);
    // Not saved to a report: the recovery copy keeps it.
    assert!(matches!(
        core.recovery_copy("case.sacm.xmi", AT),
        RecoveryCopy::Keep { .. }
    ));

    let (review_revision, json) = written(&core);
    assert!(json.contains("\"format\": \"assurance-forge-review\""));
    // Written is not saved: the shell says when it is.
    assert!(review_modified(&core));
    assert!(core.mark_review_saved(review_revision, 0.0));
    assert!(!review_modified(&core));
    // Saved to a report, with the case saved: no copy is kept (RR8).
    assert!(matches!(
        core.recovery_copy("case.sacm.xmi", AT),
        RecoveryCopy::Remove { .. }
    ));

    // A review that changed since what was written is not marked.
    let (stale, _) = written(&core);
    file(&mut core, "G3");
    assert!(review_modified(&core));
    assert!(!core.mark_review_saved(stale, 0.0));
    assert!(review_modified(&core));
}

#[test]
fn rr6_a_report_replaces_the_review_and_is_saved() {
    let mut core = opened();
    file(&mut core, "G3");
    let (_, json) = written(&core);
    // The session's review changes after: a second finding.
    file(&mut core, "G3");
    let ReviewOpened::Opened {
        findings,
        stale,
        orphaned,
        ..
    } = core.open_review(json.as_bytes(), AT)
    else {
        panic!("not opened");
    };
    // The report's one finding, in place of the session's two.
    assert_eq!((findings, stale, orphaned), (1, 0, 0));
    assert_eq!(core.review().map(|review| review.findings.len()), Some(1));
    assert!(!review_modified(&core));
}

#[test]
fn sg5_a_report_brought_back_from_the_browsers_copy_is_not_saved() {
    let mut core = opened();
    file(&mut core, "G3");
    let (_, json) = written(&core);
    let mut core = opened();
    assert!(!review_modified(&core), "setup");
    assert!(matches!(
        core.open_review_unsaved(json.as_bytes(), AT),
        ReviewOpened::Opened { findings: 1, .. }
    ));
    assert_eq!(core.review().map(|review| review.findings.len()), Some(1));
    // Not saved: the status bar, the closing question and the recovery copy keep it.
    assert!(review_modified(&core));
    assert!(matches!(
        core.recovery_copy("case.sacm.xmi", AT),
        RecoveryCopy::Keep { .. }
    ));
    assert_eq!(
        core.save_state().and_then(|state| state.review_saved_at),
        None
    );
}

#[test]
fn rr6_the_next_id_follows_the_reports_not_the_review_it_replaced() {
    let mut core = opened();
    file(&mut core, "G3");
    let (_, json) = written(&core);
    file(&mut core, "G3");
    file(&mut core, "G3");
    assert!(matches!(
        core.open_review(json.as_bytes(), AT),
        ReviewOpened::Opened { .. }
    ));
    file(&mut core, "G3");
    let ids: Vec<String> = core
        .review()
        .map(|review| {
            review
                .findings
                .into_iter()
                .map(|finding| finding.id)
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(ids, ["F1", "F2"]);
}

#[test]
fn rr8_a_review_emptied_since_it_was_saved_keeps_no_copy() {
    let mut core = opened();
    file(&mut core, "G3");
    let (review_revision, _) = written(&core);
    assert!(core.mark_review_saved(review_revision, 0.0));
    assert!(matches!(
        core.remove_finding("F1"),
        ReviewResult::Done { .. }
    ));
    // Changed since it was saved, but nothing a copy could give back.
    assert!(review_modified(&core));
    assert!(matches!(
        core.recovery_copy("case.sacm.xmi", AT),
        RecoveryCopy::Remove { .. }
    ));
}

#[test]
fn rr3_a_report_that_does_not_read_changes_nothing() {
    let mut core = opened();
    file(&mut core, "G3");
    let before = core.review().map(|review| review.findings.len());
    let ReviewOpened::Refused { code, .. } = core.open_review(b"{ not json", AT) else {
        panic!("opened");
    };
    assert_eq!(code, "AF-REPORT-003");
    assert_eq!(core.review().map(|review| review.findings.len()), before);
    assert!(review_modified(&core));

    let mut none = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        none.open_review(b"{}", AT),
        ReviewOpened::Refused { .. }
    ));
    assert!(matches!(
        none.write_review("x", AT),
        ReviewWrite::Refused { .. }
    ));
}

#[test]
fn rr6_a_proposal_open_is_closed_first() {
    let mut core = opened();
    file(&mut core, "G3");
    let (_, json) = written(&core);
    assert!(matches!(
        core.start_proposal(None, Some("Ana"), AT),
        EditResult::Shown { .. }
    ));
    assert!(core.history().proposal.is_some());
    assert!(matches!(
        core.open_review(json.as_bytes(), AT),
        ReviewOpened::Opened { .. }
    ));
    // The case is shown, and the proposal, which changed nothing, is gone.
    assert_eq!(core.history().proposal, None);
    assert_eq!(core.review().map(|review| review.proposals.len()), Some(0));
}

#[test]
fn rt9_previewing_a_proposal_unchanged_is_not_a_change_to_save() {
    let mut core = opened();
    file(&mut core, "G3");
    assert!(matches!(
        core.start_proposal(Some("F1"), Some("Ana"), AT),
        EditResult::Shown { .. }
    ));
    assert!(matches!(
        core.set_text(
            "G3",
            TextField::Statement,
            "Unintended braking is detected."
        ),
        EditResult::Applied { .. }
    ));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    let (review_revision, _) = written(&core);
    assert!(core.mark_review_saved(review_revision, 0.0));
    assert!(!review_modified(&core));

    // Choosing it in the Review tab previews it; choosing something else
    // closes it. Neither changes what a report holds (RT9).
    let before = core.review_revision();
    assert!(matches!(core.open_proposal("P1"), EditResult::Shown { .. }));
    assert!(!review_modified(&core));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    assert!(!review_modified(&core));
    // The revision still goes up, for the interface to read the review again.
    assert_ne!(core.review_revision(), before);

    // An edit made while it is shown is a change.
    assert!(matches!(core.open_proposal("P1"), EditResult::Shown { .. }));
    assert!(matches!(
        core.set_text(
            "G3",
            TextField::Statement,
            "Unintended braking is detected within 50 ms."
        ),
        EditResult::Applied { .. }
    ));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    assert!(review_modified(&core));
}
