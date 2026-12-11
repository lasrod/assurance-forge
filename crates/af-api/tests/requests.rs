//! Review requests in the core (milestone 5, step 2, DL16): asked, withdrawn
//! and dismissed as changes to the review, so they are in its saved state,
//! its report (version 4) and its recovery copy (version 7), and come back
//! with the case, the active one with them, the next id above every one.

use af_api::contract::{
    EditResult, OpenResult, ReviewOpened, ReviewRequestStatus, ReviewResult, ReviewScope,
    ReviewWrite,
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

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&sample()), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|each| (*each).to_owned()).collect()
}

/// The id a change gave, or its refusal's code.
fn done(result: ReviewResult) -> Result<Option<String>, String> {
    match result {
        ReviewResult::Done { finding, .. } => Ok(finding),
        ReviewResult::Refused { code, .. } => Err(code),
    }
}

/// The requests of the review, by id and status word.
fn requests(core: &Core) -> Vec<(String, &'static str)> {
    core.review()
        .map(|review| review.requests)
        .unwrap_or_default()
        .into_iter()
        .map(|request| {
            let word = match request.status {
                ReviewRequestStatus::Active => "active",
                ReviewRequestStatus::Withdrawn { .. } => "withdrawn",
                ReviewRequestStatus::Dismissed { .. } => "dismissed",
                ReviewRequestStatus::Replaced { .. } => "replaced",
            };
            (request.id, word)
        })
        .collect()
}

fn next(core: &Core) -> String {
    core.review()
        .map(|review| review.next_request)
        .unwrap_or_default()
}

#[test]
fn dl16_a_request_is_a_change_to_the_review_the_next_replacing_it() {
    let mut core = opened();
    assert_eq!(next(&core), "R1");
    assert!(!core.history().review_modified);
    let asked = core.ask_review(ReviewScope::Branch, strings(&["G2", "G4"]), Some("Ana"), AT);
    assert_eq!(done(asked), Ok(Some("R1".to_owned())));
    // Not saved to a report yet: the closing question asks.
    assert!(core.history().review_modified);
    let review = core.review().unwrap_or_else(|| panic!("review"));
    let first = &review.requests[0];
    assert_eq!(
        (
            first.scope,
            first.nodes.clone(),
            first.by.as_deref(),
            first.at
        ),
        (ReviewScope::Branch, strings(&["G2", "G4"]), Some("Ana"), AT)
    );
    assert_eq!(
        done(core.ask_review(ReviewScope::Element, strings(&["G3"]), None, AT + 1.0)),
        Ok(Some("R2".to_owned()))
    );
    assert_eq!(
        requests(&core),
        [("R1".to_owned(), "replaced"), ("R2".to_owned(), "active")]
    );
    // A node the case does not have, or none, is refused.
    assert_eq!(
        done(core.ask_review(ReviewScope::Element, strings(&["nowhere"]), None, AT)),
        Err("AF-REVIEW-001".to_owned())
    );
    assert_eq!(
        done(core.ask_review(ReviewScope::Case, Vec::new(), None, AT)),
        Err("AF-REVIEW-037".to_owned())
    );
    // Saved, then withdrawn: a change not saved again, as filing is (RR8).
    let revision = core.review().map_or(0, |review| review.revision);
    assert!(core.mark_review_saved(revision, 0.0));
    assert!(!core.history().review_modified);
    assert_eq!(
        done(core.withdraw_review_request("R2", AT + 2.0)),
        Ok(Some("R2".to_owned()))
    );
    assert!(core.history().review_modified);
    // Ended: not again; R1 ended before.
    assert_eq!(
        done(core.dismiss_review_request("R2", AT + 3.0)),
        Err("AF-REVIEW-036".to_owned())
    );
    assert_eq!(
        done(core.withdraw_review_request("R9", AT + 3.0)),
        Err("AF-REVIEW-035".to_owned())
    );
    let _ = core.ask_review(ReviewScope::Element, strings(&["G3"]), None, AT + 4.0);
    assert_eq!(
        done(core.dismiss_review_request("R3", AT + 5.0)),
        Ok(Some("R3".to_owned()))
    );
    assert_eq!(
        requests(&core),
        [
            ("R1".to_owned(), "replaced"),
            ("R2".to_owned(), "withdrawn"),
            ("R3".to_owned(), "dismissed")
        ]
    );
}

/// Asking and dismissing wait while a proposal is open (PP8); Cancel
/// review does not, as an agent still files then (AU5; RP4 of
/// docs/roadmap/review-progress.md).
#[test]
fn dl16_not_while_a_proposal_is_open_but_a_cancel() {
    let mut core = opened();
    let _ = core.ask_review(ReviewScope::Element, strings(&["G3"]), None, AT);
    assert!(!matches!(
        core.start_proposal(None, None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(
        done(core.ask_review(ReviewScope::Element, strings(&["G3"]), None, AT)),
        Err("AF-REVIEW-018".to_owned())
    );
    assert_eq!(
        done(core.dismiss_review_request("R1", AT)),
        Err("AF-REVIEW-018".to_owned())
    );
    assert_eq!(
        done(core.withdraw_review_request("R1", AT)),
        Ok(Some("R1".to_owned()))
    );
}

#[test]
fn dl16_a_report_keeps_the_requests_and_the_active_one_comes_back() {
    let mut core = opened();
    let _ = core.ask_review(ReviewScope::Branch, strings(&["G2", "G4"]), Some("Ana"), AT);
    let _ = core.ask_review(ReviewScope::Element, strings(&["G3"]), None, AT + 1.0);
    let json = match core.write_review("prechecks.sacm.xmi", AT + 2.0) {
        ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let report: serde_json::Value =
        serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(report["version"], 5);
    assert_eq!(report["requests"][1]["status"]["state"], "active");
    assert_eq!(report["next"]["request"], 3);
    // The case opened again, and its report.
    let mut again = opened();
    assert!(matches!(
        again.open_review(json.as_bytes(), AT + 3.0),
        ReviewOpened::Opened { .. }
    ));
    assert_eq!(
        requests(&again),
        [("R1".to_owned(), "replaced"), ("R2".to_owned(), "active")]
    );
    // Numbering goes on from the report's.
    assert_eq!(next(&again), "R3");
    assert_eq!(
        done(again.ask_review(ReviewScope::Element, strings(&["G2"]), None, AT + 4.0)),
        Ok(Some("R3".to_owned()))
    );
}

#[test]
fn dl16_a_recovery_copy_keeps_the_requests_as_version_7() {
    let mut core = opened();
    let _ = core.ask_review(ReviewScope::Element, strings(&["G3"]), None, AT);
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 1.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let envelope: serde_json::Value =
        serde_json::from_str(&copy).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(envelope["version"], 7);
    // The question before restoring counts them.
    assert!(matches!(
        opened().read_recovery(copy.as_bytes()),
        FoundRecovery::Found { requests: 1, .. }
    ));
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    assert_eq!(requests(&again), [("R1".to_owned(), "active")]);
    assert_eq!(next(&again), "R2");
    // An earlier version holding requests is not read: a build before them
    // would drop them.
    let as_six = copy.replace("\"version\":7", "\"version\":6");
    assert_ne!(as_six, copy, "setup");
    assert!(matches!(
        opened().read_recovery(as_six.as_bytes()),
        FoundRecovery::Unreadable { .. }
    ));
}
