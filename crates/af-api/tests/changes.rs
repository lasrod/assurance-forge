//! A change file held beside the open case (#1489, WC5 to WC7): refused
//! with its reason, followed by edits, and gone with the case.

use af_api::Core;
use af_api::contract::{
    ChangeDecision, ChangeState, ChangeVerdict, ChangesOpened, EditResult, FoundRecovery,
    OpenResult, RecoveryCopy, ReviewResult,
};
use af_layout::Style;

fn repository(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn open(core: &mut Core) {
    let opened = core.open(&repository("sacm/assurance-forge-braking-example.sacm.xmi"));
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
}

fn state(core: &Core, artifact: &str) -> ChangeState {
    core.change_impact()
        .unwrap_or_else(|| panic!("no change file"))
        .reports
        .into_iter()
        .find(|report| report.artifact == artifact)
        .unwrap_or_else(|| panic!("no {artifact}"))
        .state
}

#[test]
fn a_change_file_is_held_followed_by_edits_and_gone_with_the_case() {
    let file = repository("changes/braking-baseline-4.3.changes.json");
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open_changes(&file),
        ChangesOpened::Refused { ref code, .. } if code == "AF-EDIT-007"
    ));
    open(&mut core);
    let before = core.write();
    assert_eq!(core.change_impact(), None);
    assert_eq!(core.open_changes(&file), ChangesOpened::Opened);
    let impact = core.change_impact().unwrap_or_else(|| panic!("held"));
    assert_eq!(impact.name, "Design baseline 4.3");
    assert_eq!(impact.made_at.as_deref(), Some("2027-02-09"));
    assert_eq!(state(&core, "ART_FIT"), ChangeState::LookAgain);
    // The case is as it was.
    assert_eq!(core.write(), before);

    // One refused leaves the one held.
    assert_eq!(
        core.open_changes(br#"{"format":"assurance-forge-changes","version":2}"#),
        ChangesOpened::Refused {
            code: "AF-CHANGE-004".to_owned(),
            arguments: vec!["2".to_owned()],
        }
    );
    assert_eq!(state(&core, "ART_FIT"), ChangeState::LookAgain);

    // WC10: the report made again for the new unit is affected no longer.
    let edited = core.set_covers("ART_FIT", "brake-control-unit", None, None, Some("4.3"));
    assert!(matches!(edited, EditResult::Applied { .. }), "{edited:?}");
    assert_eq!(state(&core, "ART_FIT"), ChangeState::NotAffected);
    assert_eq!(state(&core, "ART_DFA"), ChangeState::LookAgain);
    core.undo();
    assert_eq!(state(&core, "ART_FIT"), ChangeState::LookAgain);

    assert!(core.close_changes());
    assert!(!core.close_changes());
    assert_eq!(core.change_impact(), None);
    core.open_changes(&file);
    open(&mut core);
    assert_eq!(core.change_impact(), None);
}

fn decision(core: &Core, artifact: &str) -> Option<ChangeDecision> {
    core.change_impact()
        .unwrap_or_else(|| panic!("no change file"))
        .reports
        .into_iter()
        .find(|report| report.artifact == artifact)
        .unwrap_or_else(|| panic!("no {artifact}"))
        .decision
}

/// What is asked of `artifact` as it is shown now; empty when nothing is.
fn question(core: &Core, artifact: &str) -> String {
    core.change_impact()
        .and_then(|impact| {
            impact
                .reports
                .into_iter()
                .find(|report| report.artifact == artifact)
        })
        .map(|report| report.question)
        .unwrap_or_default()
}

fn code(result: ReviewResult) -> String {
    match result {
        ReviewResult::Refused { code, .. } => code,
        done => panic!("{done:?}"),
    }
}

fn later(version: &str) -> Vec<u8> {
    let file = String::from_utf8(repository("changes/braking-baseline-4.3.changes.json"))
        .unwrap_or_else(|error| panic!("setup: {error}"));
    let changed = file.replace("\"4.3\"", &format!("\"{version}\""));
    assert_ne!(changed, file, "setup");
    changed.into_bytes()
}

#[test]
fn wc8_a_decision_is_kept_in_the_review_and_another_version_asks_again() {
    let file = repository("changes/braking-baseline-4.3.changes.json");
    let mut core = Core::without_fonts(Style::default(), "en");
    open(&mut core);
    let case = core.write();
    let valid = |core: &mut Core, artifact: &str, reason: Option<&str>| {
        let shown = question(core, artifact);
        core.decide_change(
            artifact,
            &shown,
            ChangeVerdict::StillValid,
            reason,
            Some("Bo"),
            5.0,
        )
    };
    // No change held, a report it does not affect, one not known, no reason.
    assert_eq!(
        code(valid(&mut core, "ART_FIT", Some("Why."))),
        "AF-REVIEW-061"
    );
    core.open_changes(&file);
    for artifact in ["ART_TT", "ART_FR", "none"] {
        assert_eq!(
            code(valid(&mut core, artifact, Some("Why."))),
            "AF-REVIEW-061"
        );
    }
    assert_eq!(code(valid(&mut core, "ART_FIT", None)), "AF-REVIEW-062");
    assert_eq!(
        code({
            let shown = question(&core, "ART_FIT");
            core.undecide_change("ART_FIT", &shown)
        }),
        "AF-REVIEW-063"
    );

    let done = valid(&mut core, "ART_FIT", Some("Logging only."));
    assert!(matches!(done, ReviewResult::Done { .. }), "{done:?}");
    assert_eq!(
        decision(&core, "ART_FIT"),
        Some(ChangeDecision {
            verdict: ChangeVerdict::StillValid,
            reason: Some("Logging only.".to_owned()),
            by: Some("Bo".to_owned()),
            at: 5.0,
            suggested_by: None,
        })
    );
    assert_eq!(state(&core, "ART_FIT"), ChangeState::LookAgain);
    assert_eq!(decision(&core, "ART_DFA"), None);
    // The case is as it was; the review is what holds it, and is to save.
    let review = core.review().unwrap_or_else(|| panic!("open"));
    let kept = review.decisions.unwrap_or_default();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].change, "Design baseline 4.3");
    assert_eq!(kept[0].about[0].examined, ["4.2"]);
    assert_eq!(kept[0].about[0].now, "4.3");
    assert_eq!(core.write(), case);

    // It is there when the file is opened again, and not for another version.
    core.close_changes();
    core.open_changes(&later("4.4"));
    assert_eq!(decision(&core, "ART_FIT"), None);
    // A reason given for the change shown before is not taken for this one.
    let shown = question(&core, "ART_DFA");
    core.open_changes(&file);
    assert_eq!(
        code(core.decide_change(
            "ART_DFA",
            &shown,
            ChangeVerdict::StillValid,
            Some("For 4.4."),
            None,
            7.0
        )),
        "AF-REVIEW-064"
    );
    assert_eq!(decision(&core, "ART_DFA"), None);
    assert!(decision(&core, "ART_FIT").is_some());

    // The recovery copy keeps it.
    let copy = match core.recovery_copy("brake.sacm.xmi", 6.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = Core::without_fonts(Style::default(), "en");
    open(&mut again);
    assert!(matches!(
        again.read_recovery(copy.as_bytes()),
        FoundRecovery::Found { decisions: 1, .. }
    ));
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    again.open_changes(&file);
    assert_eq!(decision(&again, "ART_FIT"), decision(&core, "ART_FIT"));

    let shown = question(&core, "ART_FIT");
    let taken = core.undecide_change("ART_FIT", &shown);
    assert!(matches!(taken, ReviewResult::Done { .. }), "{taken:?}");
    assert_eq!(decision(&core, "ART_FIT"), None);
}
