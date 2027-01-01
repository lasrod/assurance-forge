//! The review saved beside its case, and opened again.

use crate::saving::SavedThenReview;
use crate::tests::copies::{crash_after_a_change, held};
use crate::tests::{change, opened, review_change, review_of, save_both, scratch, strict};
use crate::window::{close_wants_asking, window_destroyed};
use crate::{Args, Desktop, lock, recovery};
use af_api::contract::{
    EditResult, FoundRecovery, KeepResult, OpenResult, ReviewOpened, SaveResult,
};
use af_files::write_whole;
use std::sync::Mutex;

#[test]
fn a_review_is_saved_beside_the_case_whole_and_opened_again() {
    let (directory, copy) = scratch("review");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let beside = directory.join("case.review.json");
    assert_eq!(desktop.beside("json"), Some(beside.clone()));
    assert_eq!(desktop.review_path(), None, "Save Review asks where first");

    review_change(&mut desktop);
    assert!(desktop.is_review_modified());
    // The case itself has no changes; the review holds the window (RR8),
    // and a copy keeps it until it is saved.
    assert!(!desktop.is_modified());
    let revision = desktop.core.revision();
    assert!(matches!(desktop.keep_recovery(revision), KeepResult::Kept));
    let copy_of = recovery::copy_path(&copy).unwrap_or_default();
    assert!(copy_of.exists(), "setup: a copy is kept");
    // A review asked for at another revision is not saved.
    let revision = desktop.core.revision();
    let review_revision = desktop.core.review_revision().unwrap_or_default();
    assert!(matches!(
        desktop.save_review_to(&beside, revision, review_revision + 1, 2.0, false),
        SaveResult::Refused { ref code, .. } if code == "AF-REPORT-009"
    ));
    assert!(!beside.exists());
    let saved = desktop.save_review_to(&beside, revision, review_revision, 2.0, false);
    assert!(
        matches!(saved, SaveResult::Saved { ref name, .. } if name == "case.review.json"),
        "{saved:?}"
    );
    assert!(!desktop.is_review_modified());
    assert_eq!(desktop.review_path(), Some(beside.as_path()));
    // The review is in its report and the case unchanged: the copy goes.
    assert!(!copy_of.exists());
    let on_disk = std::fs::read_to_string(&beside).unwrap_or_default();
    assert!(on_disk.contains("\"format\": \"assurance-forge-review\""));
    // No temporary file is left beside it.
    let mut left: Vec<_> = std::fs::read_dir(&directory)
        .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
        .unwrap_or_default();
    left.sort();
    assert_eq!(left, ["case.review.json", "case.sacm.xmi"]);

    // Opened again on a fresh opening of the case, it is the review.
    assert!(desktop.open_path(&copy).is_ok());
    assert_eq!(desktop.review_path(), None);
    let opened = desktop.open_review_from(&beside, 3.0);
    assert!(
        matches!(opened, Ok(ReviewOpened::Opened { findings: 1, .. })),
        "{opened:?}"
    );
    assert_eq!(desktop.review_path(), Some(beside.as_path()));
    assert!(!desktop.is_review_modified());
    // A file that cannot be read says so.
    assert!(
        desktop
            .open_review_from(&directory.join("none.json"), 4.0)
            .is_err()
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn one_save_writes_the_case_and_then_its_review_beside_it() {
    let (directory, copy) = scratch("one-save");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let beside = directory.join("case.review.json");
    // The case alone changed: Save writes no report.
    change(&mut desktop);
    let then = save_both(&mut desktop, &copy, false);
    assert!(
        matches!(
            then,
            SavedThenReview::Done(SaveResult::Saved { review: None, .. })
        ),
        "{then:?}"
    );
    assert!(!beside.exists());

    change(&mut desktop);
    review_change(&mut desktop);
    let then = save_both(&mut desktop, &copy, false);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "case.review.json"),
        "{then:?}"
    );
    assert!(!desktop.is_modified());
    assert!(!desktop.is_review_modified());
    assert_eq!(desktop.review_path(), Some(beside.as_path()));
    let on_disk = std::fs::read_to_string(&beside).unwrap_or_default();
    assert!(on_disk.contains("\"format\": \"assurance-forge-review\""));
    assert!(strict(&std::fs::read(&copy).unwrap_or_default()).is_some());
    // What an agent is told (option 4): both saved, each with its time.
    let state = desktop.core.save_state().unwrap_or_else(|| panic!("open"));
    assert!(!state.case_unsaved && !state.review_unsaved, "{state:?}");
    assert!(
        state.case_saved_at.is_some() && state.review_saved_at.is_some(),
        "{state:?}"
    );
    // Nothing to save in the review: its report is not written again.
    let written = std::fs::metadata(&beside).and_then(|m| m.modified()).ok();
    change(&mut desktop);
    let then = save_both(&mut desktop, &copy, false);
    assert!(review_of(&then).is_none(), "{then:?}");
    assert_eq!(
        std::fs::metadata(&beside).and_then(|m| m.modified()).ok(),
        written
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_review_with_nothing_in_it_writes_no_report() {
    let (directory, copy) = scratch("one-save-empty");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    change(&mut desktop);
    let moved = directory.join("moved.sacm");
    for (path, chosen) in [(&copy, false), (&moved, true)] {
        let then = save_both(&mut desktop, path, chosen);
        assert!(
            matches!(
                then,
                SavedThenReview::Done(SaveResult::Saved { review: None, .. })
            ),
            "{then:?}"
        );
    }
    assert!(!directory.join("case.review.json").exists());
    assert!(!directory.join("moved.review.json").exists());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_review_emptied_since_it_was_saved_is_written_beside_the_case_emptied() {
    let (directory, copy) = scratch("one-save-emptied");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    // Saved with a finding in it, where no report of it is kept (an
    // agent's save), then emptied: changed, with nothing in it. As the
    // browser does, Save writes it, emptied (RR8), where `path`'s report goes.
    let emptied = |desktop: &mut Desktop| {
        review_change(desktop);
        let saved = desktop.core.review_revision().unwrap_or_default();
        assert!(desktop.core.mark_review_saved(saved, 1.0));
        let finding = desktop
            .core
            .review()
            .and_then(|review| review.findings.first().map(|finding| finding.id.clone()))
            .unwrap_or_default();
        assert!(matches!(
            desktop.core.remove_finding(&finding),
            af_api::contract::ReviewResult::Done { .. }
        ));
        assert!(desktop.is_review_modified(), "setup: changed");
        assert!(!desktop.core.review_holds_something(), "setup: empty");
        change(desktop);
    };
    emptied(&mut desktop);
    assert_eq!(desktop.review_path(), None, "setup: no report");
    let then = save_both(&mut desktop, &copy, false);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "case.review.json"),
        "{then:?}"
    );
    assert!(!desktop.is_review_modified());
    assert!(directory.join("case.review.json").is_file());

    // Save As… to another file: beside it.
    emptied(&mut desktop);
    let moved = directory.join("moved.sacm");
    let then = save_both(&mut desktop, &moved, true);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "moved.review.json"),
        "{then:?}"
    );
    assert!(!desktop.is_review_modified());

    // Another file beside the case it is saved to: asked about.
    emptied(&mut desktop);
    let other = directory.join("other.sacm");
    assert!(std::fs::write(directory.join("other.review.json"), b"another file").is_ok());
    let then = save_both(&mut desktop, &other, true);
    assert!(
        matches!(&then, SavedThenReview::Ask { start, .. } if start == &Some(directory.join("other.review.json"))),
        "{then:?}"
    );
    remove_copy_of(&copy);
    remove_copy_of(&moved);
    remove_copy_of(&other);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_report_refused_after_the_case_leaves_the_case_saved_and_the_review_not() {
    let (directory, copy) = scratch("one-save-refused");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let beside = directory.join("case.review.json");
    review_change(&mut desktop);
    assert!(matches!(
        save_both(&mut desktop, &copy, false),
        SavedThenReview::Done(SaveResult::Saved {
            review: Some(_),
            ..
        })
    ));
    let report = std::fs::read(&beside).unwrap_or_default();
    let set_read_only = |read_only: bool| {
        let mut permissions = std::fs::metadata(&beside).map(|m| m.permissions());
        if let Ok(permissions) = &mut permissions {
            permissions.set_readonly(read_only);
            assert!(std::fs::set_permissions(&beside, permissions.clone()).is_ok());
        }
    };
    set_read_only(true);
    change(&mut desktop);
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    assert!(matches!(desktop.keep_recovery(revision), KeepResult::Kept));
    let copy_of = recovery::copy_path(&copy).unwrap_or_default();
    assert!(copy_of.exists(), "setup: a copy is kept");
    let then = save_both(&mut desktop, &copy, false);
    // The case is saved; the report is refused, and says why.
    assert!(
        matches!(review_of(&then), Some(SaveResult::Refused { code, .. }) if code == "AF-SAVE-005"),
        "{then:?}"
    );
    assert!(!desktop.is_modified());
    assert!(desktop.is_review_modified());
    assert_eq!(std::fs::read(&beside).unwrap_or_default(), report);
    let state = desktop.core.save_state().unwrap_or_else(|| panic!("open"));
    assert!(!state.case_unsaved && state.review_unsaved, "{state:?}");
    // The review's findings are still only in the recovery copy: it stays (RR8).
    assert!(copy_of.exists());
    set_read_only(false);
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1154: after a page command panicked, the recovery copy kept before
/// it is neither written over nor removed, by a command or by the
/// window's close, and opening the file again offers it, with the case
/// and the review as they were when it was kept.
#[test]
fn a_crash_leaves_the_copy_kept_before_it_to_be_offered_again() {
    let (directory, copy) = scratch("crash-keeps-copy");
    let mut desktop = opened(&copy);
    change(&mut desktop);
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    assert!(matches!(desktop.keep_recovery(revision), KeepResult::Kept));
    let kept_case = held(&mut desktop);
    let copy_of = recovery::copy_path(&copy).unwrap_or_default();
    let kept = std::fs::read(&copy_of).unwrap_or_default();
    assert!(!kept.is_empty(), "setup: a copy is kept");
    // A change after the copy, which a crash loses.
    change(&mut desktop);
    let revision = desktop.core.revision();
    let state = std::sync::Arc::new(Mutex::new(desktop));

    // A page command panics while it holds the lock, as one on the
    // commands' thread does (`off_main`): here the closing question's
    // close (`quit`), after the user's choice is recorded, so that the
    // window's end would give the copy up were it not refused.
    let page = std::sync::Arc::clone(&state);
    let panicked = std::thread::spawn(move || {
        let mut desktop = page.lock().unwrap_or_else(|_| panic!("setup"));
        desktop.choose_quit();
        panic!("a page command that fails");
    })
    .join();
    assert!(panicked.is_err());

    // The commands after it that would keep, discard or remove a copy
    // are refused.
    let refused = Some("core-poisoned".to_owned());
    assert_eq!(
        lock(&state)
            .map(|mut desktop| desktop.keep_recovery(revision))
            .err(),
        refused
    );
    assert_eq!(
        lock(&state)
            .map(|mut desktop| desktop.discard_recovery())
            .err(),
        refused
    );
    assert_eq!(
        lock(&state).map(|mut desktop| desktop.close()).err(),
        refused
    );
    // The window's close is not held for a page that cannot answer, and
    // its end leaves the copy.
    assert!(!close_wants_asking(&state));
    window_destroyed(&state);
    assert!(
        std::fs::read(&copy_of).is_ok_and(|now| now == kept),
        "the copy kept before the panic is left as it was"
    );
    drop(state);

    // Opened again: the copy is offered, and restored is the case and
    // the review as kept.
    let mut again = opened(&copy);
    assert!(
        matches!(
            again.recovery_found(),
            Some(FoundRecovery::Found {
                base_matches: true,
                findings: 1,
                ..
            })
        ),
        "{:?}",
        again.recovery_found()
    );
    assert!(matches!(
        again.restore_recovery(),
        EditResult::Applied { .. } | EditResult::Reviewed { .. }
    ));
    assert_eq!(held(&mut again), kept_case);
    let findings = again.core.review().map(|review| review.findings);
    assert_eq!(
        findings
            .iter()
            .flatten()
            .map(|finding| finding.problem.as_str())
            .collect::<Vec<_>>(),
        ["Vague."]
    );
    again.close();
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_review_asked_for_before_it_changed_is_not_saved_with_the_case() {
    let (directory, copy) = scratch("one-save-stale");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    change(&mut desktop);
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().map(|at| at - 1);
    let then = desktop.save_with_review(&copy, revision, false, shown);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Refused { code, .. }) if code == "AF-REPORT-009"),
        "{then:?}"
    );
    assert!(!desktop.is_modified());
    assert!(!directory.join("case.review.json").exists());
    // Refused at once, with no dialog, when a file beside it would be
    // asked about.
    assert!(std::fs::write(directory.join("case.review.json"), b"another file").is_ok());
    change(&mut desktop);
    let revision = desktop.core.revision();
    let then = desktop.save_with_review(&copy, revision, false, shown);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Refused { code, .. }) if code == "AF-REPORT-009"),
        "{then:?}"
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_file_beside_the_case_that_is_not_its_report_is_asked_about() {
    let (directory, copy) = scratch("one-save-ask");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let beside = directory.join("case.review.json");
    assert!(std::fs::write(&beside, b"another file").is_ok());
    review_change(&mut desktop);
    let then = save_both(&mut desktop, &copy, false);
    let SavedThenReview::Ask { saved, start, .. } = then else {
        panic!("not asked: {then:?}");
    };
    assert!(matches!(saved, SaveResult::Saved { .. }));
    assert_eq!(start, Some(beside.clone()));
    assert_eq!(std::fs::read(&beside).unwrap_or_default(), b"another file");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn save_as_leaves_no_copy_beside_the_old_file() {
    let (directory, copy) = scratch("one-save-as-copy");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let copy_of = recovery::copy_path(&copy).unwrap_or_default();
    let moved = directory.join("moved.sacm");
    let moved_copy = recovery::copy_path(&moved).unwrap_or_default();
    // The case alone, and the case with its review: either way the
    // old file's copy goes, though the review is not saved by the first.
    for review in [false, true] {
        assert!(desktop.open_path(&copy).is_ok());
        change(&mut desktop);
        review_change(&mut desktop);
        let revision = desktop.core.revision();
        assert!(matches!(desktop.keep_recovery(revision), KeepResult::Kept));
        assert!(copy_of.exists(), "setup: a copy is kept");
        // The review's save refused (asked at a revision since moved on), or made.
        let now = desktop.core.review_revision().unwrap_or_default();
        let review_revision = Some(if review { now } else { now + 1 });
        let then = desktop.save_with_review(&moved, revision, true, review_revision);
        assert!(
            matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
            "{then:?}"
        );
        assert_eq!(desktop.is_review_modified(), !review);
        assert!(!copy_of.exists(), "a copy of work saved in moved.sacm");
        // The review not saved: its copy is beside the new file at once.
        assert_eq!(moved_copy.exists(), !review, "review saved: {review}");
        remove_copy_of(&moved);
    }
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_save_that_leaves_the_review_unsaved_keeps_a_copy_of_the_case_as_saved() {
    let (directory, copy) = scratch("one-save-fresh-copy");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    change(&mut desktop);
    review_change(&mut desktop);
    assert!(matches!(
        desktop.keep_recovery(desktop.core.revision()),
        KeepResult::Kept
    ));
    // Changed again, and saved before the page's next copy: the case
    // alone, the review left unsaved.
    change(&mut desktop);
    let revision = desktop.core.revision();
    // The review's save refused: asked at a revision since moved on.
    let stale = desktop.core.review_revision().map(|now| now + 1);
    let then = desktop.save_with_review(&copy, revision, false, stale);
    assert!(
        matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
        "{then:?}"
    );
    assert!(desktop.is_review_modified());
    drop(desktop);
    // The copy found is of the file as saved, not of the case before.
    let mut again = opened(&copy);
    assert!(
        matches!(
            again.recovery_found(),
            Some(FoundRecovery::Found {
                base_matches: true,
                ..
            })
        ),
        "{:?}",
        again.recovery_found()
    );
    again.give_up_recovery();
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_first_save_of_a_new_case_with_its_review_unsaved_keeps_a_copy_beside_it() {
    let (directory, _) = scratch("one-save-new-case-copy");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(matches!(
        desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
        OpenResult::Opened { .. }
    ));
    let revision = desktop.core.revision();
    let goal = match desktop
        .core
        .add(None, af_api::contract::ElementKind::Goal, revision)
    {
        af_api::contract::EditResult::Applied {
            element: Some(goal),
            ..
        } => goal,
        other => panic!("setup: {other:?}"),
    };
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let guideline = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
        .unwrap_or_else(|| panic!("setup"));
    assert!(matches!(
        desktop
            .core
            .file_finding(&goal, &[guideline], "Vague.", None, None, 1.0),
        af_api::contract::ReviewResult::Done { .. }
    ));
    let saved = directory.join("new.sacm");
    let saved_copy = recovery::copy_path(&saved).unwrap_or_default();
    // Saved, the review's save refused: asked at a revision since moved on.
    let revision = desktop.core.revision();
    let stale = desktop.core.review_revision().map(|now| now + 1);
    let then = desktop.save_with_review(&saved, revision, true, stale);
    assert!(
        matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
        "{then:?}"
    );
    assert!(desktop.is_review_modified());
    assert!(saved_copy.exists(), "a copy beside the new file");
    remove_copy_of(&saved);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_report_chosen_for_a_new_case_does_not_stay_linked_after_its_first_save() {
    let (directory, _) = scratch("one-save-new-case-report");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(matches!(
        desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
        OpenResult::Opened { .. }
    ));
    let revision = desktop.core.revision();
    let goal = match desktop
        .core
        .add(None, af_api::contract::ElementKind::Goal, revision)
    {
        af_api::contract::EditResult::Applied {
            element: Some(goal),
            ..
        } => goal,
        other => panic!("setup: {other:?}"),
    };
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let guideline = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
        .unwrap_or_else(|| panic!("setup"));
    assert!(matches!(
        desktop
            .core
            .file_finding(&goal, &[guideline], "Vague.", None, None, 1.0),
        af_api::contract::ReviewResult::Done { .. }
    ));
    // Save Review As… before the case has a file.
    let chosen = directory.join("chosen.review.json");
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().unwrap_or_default();
    assert!(matches!(
        desktop.save_review_to(&chosen, revision, shown, 1.0, false),
        SaveResult::Saved { .. }
    ));
    assert_eq!(desktop.review_path(), Some(chosen.as_path()));
    // The first save, where a file beside the new one is not its report:
    // the saved review is not written there, and the report chosen
    // before is not this file's.
    let saved = directory.join("new.sacm");
    assert!(write_whole(&directory.join("new.review.json"), b"{}").is_ok());
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision();
    assert!(matches!(
        desktop.save_with_review(&saved, revision, true, shown),
        SavedThenReview::Done(SaveResult::Saved { .. })
    ));
    assert_ne!(desktop.review_path(), Some(chosen.as_path()));
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_closing_questions_save_of_the_case_alone_keeps_no_copy_of_the_review() {
    let (directory, copy) = scratch("one-save-closing");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let copy_of = recovery::copy_path(&copy).unwrap_or_default();
    change(&mut desktop);
    review_change(&mut desktop);
    assert!(matches!(
        desktop.keep_recovery(desktop.core.revision()),
        KeepResult::Kept
    ));
    // The review given up in the closing question, then Save: the case alone.
    let revision = desktop.core.revision();
    let then = desktop.save_with_review(&copy, revision, false, None);
    assert!(
        matches!(
            then,
            SavedThenReview::Done(SaveResult::Saved { review: None, .. })
        ),
        "{then:?}"
    );
    assert!(!copy_of.exists(), "no copy of a review given up");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_save_whose_new_copy_cannot_be_written_leaves_the_one_that_holds_the_review() {
    let (directory, copy) = scratch("one-save-copy-fails");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let copy_of = recovery::copy_path(&copy).unwrap_or_default();
    change(&mut desktop);
    review_change(&mut desktop);
    assert!(matches!(
        desktop.keep_recovery(desktop.core.revision()),
        KeepResult::Kept
    ));
    // The copy cannot be written again: it is read-only, so the write is
    // refused.
    let set_read_only = |read_only: bool| {
        let Ok(mut permissions) = std::fs::metadata(&copy_of).map(|file| file.permissions()) else {
            panic!("the copy is not there");
        };
        permissions.set_readonly(read_only);
        assert!(std::fs::set_permissions(&copy_of, permissions).is_ok());
    };
    set_read_only(true);
    let before = std::fs::read(&copy_of).ok();
    // Saved with the review refused (asked for at a revision since
    // moved on): the review stays unsaved, and no copy holds it with the
    // case as saved. The copy from before the save holds it alone, and
    // stays (I3, #1795).
    let revision = desktop.core.revision();
    let stale = desktop.core.review_revision().map(|now| now + 1);
    let then = desktop.save_with_review(&copy, revision, false, stale);
    assert!(
        matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
        "{then:?}"
    );
    assert!(desktop.is_review_modified());
    assert!(before.is_some(), "setup: a copy is kept");
    assert_eq!(
        std::fs::read(&copy_of).ok(),
        before,
        "it is in no other place"
    );
    // Restored after a crash, it is said to be of another case than the
    // file holds (R5), and Save asks where (R6).
    desktop.locks.clear();
    let (mut after, _) = Desktop::start(&Args::default());
    assert!(after.open_path(&copy).is_ok());
    assert!(matches!(
        after.recovery_found(),
        Some(FoundRecovery::Found { base_matches: false, findings, .. }) if findings > 0
    ));
    drop(after);
    // Written over by the next that can be, and gone once nothing is unsaved.
    set_read_only(false);
    assert!(matches!(
        desktop.keep_recovery(desktop.core.revision()),
        KeepResult::Kept
    ));
    let revision = desktop.core.revision();
    let now = desktop.core.review_revision();
    let _ = desktop.save_with_review(&copy, revision, false, now);
    assert!(!desktop.is_review_modified());
    assert!(!copy_of.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1795: Save As… to another file, whose review is not saved and whose copy
/// cannot be written: the one beside the file before stays until one is.
#[test]
fn a_save_elsewhere_keeps_the_copy_that_holds_the_review_until_another_does() {
    let (directory, copy) = scratch("one-save-elsewhere-copy-fails");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let copy_of = recovery::copy_path(&copy).unwrap_or_default();
    change(&mut desktop);
    review_change(&mut desktop);
    assert!(matches!(
        desktop.keep_recovery(desktop.core.revision()),
        KeepResult::Kept
    ));
    let other = directory.join("other.sacm.xmi");
    // A file where the folder of its copy goes.
    let blocked = recovery::working_folder(&other).unwrap_or_default();
    assert!(std::fs::write(&blocked, b"in the way").is_ok());
    let revision = desktop.core.revision();
    let stale = desktop.core.review_revision().map(|now| now + 1);
    let then = desktop.save_with_review(&other, revision, true, stale);
    assert!(
        matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
        "{then:?}"
    );
    assert!(desktop.is_review_modified());
    assert!(copy_of.is_file(), "the review is in no other place");
    assert!(std::fs::remove_file(&blocked).is_ok());
    assert!(matches!(
        desktop.keep_recovery(desktop.core.revision()),
        KeepResult::Kept
    ));
    assert!(!copy_of.exists(), "held beside the new file now");
    // As a crash leaves it: restored beside the new file, it has the review.
    let findings = |desktop: &Desktop| {
        desktop
            .core
            .review()
            .map(|review| format!("{:?}", review.findings))
    };
    desktop.locks.clear();
    let (mut after, _) = Desktop::start(&Args::default());
    assert!(after.open_path(&other).is_ok());
    assert!(matches!(
        after.recovery_found(),
        Some(FoundRecovery::Found { base_matches: true, findings, .. }) if findings > 0
    ));
    assert!(findings(&desktop).is_some_and(|all| all != "[]"));
    assert_ne!(findings(&after), findings(&desktop));
    assert!(!matches!(
        after.restore_recovery(),
        EditResult::Refused { .. }
    ));
    assert_eq!(findings(&after), findings(&desktop));
    drop(after);
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_closing_questions_save_over_another_file_leaves_that_files_copy() {
    let (directory, file) = scratch("one-save-closing-theirs");
    crash_after_a_change(&file);
    let theirs = recovery::copy_path(&file).unwrap_or_default();
    let before = std::fs::read(&theirs).unwrap_or_default();
    assert!(!before.is_empty());
    // A new case saved over that file from the closing question: the
    // case alone. The copy is that file's own unsaved work.
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(matches!(
        desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
        OpenResult::Opened { .. }
    ));
    change(&mut desktop);
    let revision = desktop.core.revision();
    let then = desktop.save_with_review(&file, revision, true, None);
    assert!(
        matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
        "{then:?}"
    );
    assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn issue_1871_saving_the_case_never_overwrites_its_review_report() {
    let (directory, copy) = scratch("case-over-report");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    review_change(&mut desktop);
    let report = directory.join("elsewhere.review.json");
    let revision = desktop.core.revision();
    let review_revision = desktop.core.review_revision().unwrap_or_default();
    assert!(matches!(
        desktop.save_review_to(&report, revision, review_revision, 1.0, true),
        SaveResult::Saved { .. }
    ));
    let before = std::fs::read(&report).unwrap_or_else(|error| panic!("{error}"));
    change(&mut desktop);
    std::fs::create_dir(directory.join("src")).unwrap_or_else(|error| panic!("{error}"));
    for target in [&report, &directory.join("src/../elsewhere.review.json")] {
        let then = save_both(&mut desktop, target, true);
        assert!(
            matches!(&then, SavedThenReview::Done(SaveResult::Refused { code, .. }) if code == "AF-REPORT-018"),
            "{then:?}"
        );
        assert_eq!(std::fs::read(&report).unwrap_or_default(), before);
        assert_eq!(desktop.review_path(), Some(report.as_path()));
    }
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn save_as_to_the_file_it_is_in_is_a_save_and_moves_no_report() {
    let (directory, copy) = scratch("one-save-as-same");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    review_change(&mut desktop);
    // The review saved to a report elsewhere, not beside the case.
    let elsewhere = directory.join("elsewhere.review.json");
    let revision = desktop.core.revision();
    let review_revision = desktop.core.review_revision().unwrap_or_default();
    assert!(matches!(
        desktop.save_review_to(&elsewhere, revision, review_revision, 1.0, true),
        SaveResult::Saved { .. }
    ));
    // Save As… to the same file: a Save, and the saved review stays in
    // its report.
    let then = save_both(&mut desktop, &copy, true);
    assert!(
        matches!(
            then,
            SavedThenReview::Done(SaveResult::Saved { review: None, .. })
        ),
        "{then:?}"
    );
    assert!(!directory.join("case.review.json").exists());
    assert_eq!(desktop.review_path(), Some(elsewhere.as_path()));
    std::fs::create_dir(directory.join("src")).unwrap_or_else(|error| panic!("{error}"));
    let alias = directory.join("src/../case.sacm.xmi");
    let then = save_both(&mut desktop, &alias, true);
    assert!(
        matches!(
            then,
            SavedThenReview::Done(SaveResult::Saved { review: None, .. })
        ),
        "{then:?}"
    );
    assert_eq!(desktop.review_path(), Some(elsewhere.as_path()));
    assert!(!directory.join("case.review.json").exists());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn save_as_puts_the_review_beside_the_new_case() {
    let (directory, copy) = scratch("one-save-as");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    review_change(&mut desktop);
    assert!(matches!(
        save_both(&mut desktop, &copy, false),
        SavedThenReview::Done(SaveResult::Saved {
            review: Some(_),
            ..
        })
    ));
    // Saved, and still the report follows the case to its new file.
    assert!(!desktop.is_review_modified());
    let moved = directory.join("moved.sacm");
    let then = save_both(&mut desktop, &moved, true);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "moved.review.json"),
        "{then:?}"
    );
    let report = directory.join("moved.review.json");
    assert!(report.exists());
    assert_eq!(desktop.review_path(), Some(report.as_path()));
    // Saved As… the same file again: nothing more to write.
    let then = save_both(&mut desktop, &moved, true);
    assert!(review_of(&then).is_none(), "{then:?}");
    // A saved review asked for at a revision since moved on (a proposal
    // opened and closed, a rebase) follows as shown or not at all, and
    // is never said not saved.
    let elsewhere = directory.join("elsewhere.sacm");
    let revision = desktop.core.revision();
    let stale = desktop.core.review_revision().map(|now| now + 1);
    let then = desktop.save_with_review(&elsewhere, revision, true, stale);
    assert!(
        matches!(
            then,
            SavedThenReview::Done(SaveResult::Saved { review: None, .. })
        ),
        "{then:?}"
    );
    assert!(!directory.join("elsewhere.review.json").exists());
    assert!(!desktop.is_review_modified());
    // Its old report stays on disk, not elsewhere.sacm's: the link is dropped.
    assert_eq!(desktop.review_path(), None);
    // Saved, with another file beside the new case: left where it is,
    // and nothing asked.
    let other = directory.join("other.sacm");
    assert!(std::fs::write(directory.join("other.review.json"), b"another file").is_ok());
    let then = save_both(&mut desktop, &other, true);
    assert!(
        matches!(
            then,
            SavedThenReview::Done(SaveResult::Saved { review: None, .. })
        ),
        "{then:?}"
    );
    // Its report is moved.sacm's, not other.sacm's: Save writes it there no more.
    assert_eq!(desktop.review_path(), None);
    let other_report = std::fs::read(directory.join("other.review.json")).unwrap_or_default();
    let moved_report = std::fs::read(&report).unwrap_or_default();
    review_change(&mut desktop);
    let then = save_both(&mut desktop, &other, false);
    assert!(
        matches!(&then, SavedThenReview::Ask { start, .. } if start == &Some(directory.join("other.review.json"))),
        "{then:?}"
    );
    assert_eq!(
        std::fs::read(&report).unwrap_or_default(),
        moved_report,
        "moved.review.json untouched"
    );
    assert_eq!(
        std::fs::read(directory.join("other.review.json")).unwrap_or_default(),
        other_report
    );

    // A review with changes goes beside the new case, not to its old report.
    review_change(&mut desktop);
    let again = directory.join("again.sacm");
    let then = save_both(&mut desktop, &again, true);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "again.review.json"),
        "{then:?}"
    );
    let _ = std::fs::remove_dir_all(&directory);
}

/// Another program's change to the review's report.
const THEIRS: &[u8] = b"{\"changed\": \"elsewhere\"}";

fn code_of(result: Option<&SaveResult>) -> Option<&str> {
    match result {
        Some(SaveResult::Refused { code, .. }) => Some(code),
        _ => None,
    }
}

/// A case whose report was opened (RR6) and then changed by another
/// program, with a change of both not saved: the case's file, the report's.
fn report_changed_elsewhere(test: &str) -> (Desktop, std::path::PathBuf, std::path::PathBuf) {
    let (directory, case) = scratch(test);
    let report = directory.join("case.review.json");
    let mut before = opened(&case);
    review_change(&mut before);
    save_both(&mut before, &case, false);
    let mut desktop = opened(&case);
    assert!(matches!(
        desktop.open_review_from(&report, 1.0),
        Ok(ReviewOpened::Opened { .. })
    ));
    change(&mut desktop);
    review_change(&mut desktop);
    assert!(std::fs::write(&report, THEIRS).is_ok());
    (desktop, case, report)
}

/// #1746: File ▸ Save saves the case, and leaves a report another program
/// changed as it is; Save Review does too. A copy keeps the review meanwhile,
/// and the report chosen in Save Review As… is replaced, and saved to since.
#[test]
fn issue_1746_a_report_changed_on_disk_is_not_overwritten_by_a_save() {
    let (mut desktop, case, report) = report_changed_elsewhere("report-changed");
    let then = save_both(&mut desktop, &case, false);
    assert_eq!(code_of(review_of(&then)), Some("AF-REPORT-016"), "{then:?}");
    assert_eq!(std::fs::read(&report).ok().as_deref(), Some(THEIRS));
    assert!(!desktop.is_modified(), "the case is saved");
    assert!(desktop.is_review_modified());
    assert!(recovery::copy_path(&case).is_some_and(|copy| copy.exists()));

    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().unwrap_or_default();
    let saved = desktop.save_review_to(&report, revision, shown, 2.0, false);
    assert_eq!(code_of(Some(&saved)), Some("AF-REPORT-016"), "{saved:?}");
    assert_eq!(std::fs::read(&report).ok().as_deref(), Some(THEIRS));
    assert_eq!(desktop.review_path(), Some(report.as_path()));

    let saved = desktop.save_review_to(&report, revision, shown, 3.0, true);
    assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
    assert!(!desktop.is_review_modified());
    review_change(&mut desktop);
    let then = save_both(&mut desktop, &case, false);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Saved { .. })),
        "its own report is no other's change: {then:?}"
    );
    let _ = std::fs::remove_dir_all(case.parent().unwrap_or(&case));
}

/// #1746: nor is it by an agent's save, or by saving on accept.
#[test]
fn issue_1746_a_report_changed_on_disk_is_not_overwritten_without_a_dialog() {
    let (mut desktop, case, report) = report_changed_elsewhere("report-changed-agent");
    let written = desktop.agent_save(false);
    assert_eq!(written.case.as_deref(), Some("case.sacm.xmi"));
    assert_eq!(written.review, None);
    assert_eq!(
        crate::tests::agents::refusal(&written),
        Some("AF-REPORT-016")
    );
    assert_eq!(std::fs::read(&report).ok().as_deref(), Some(THEIRS));

    crate::tests::agents::proposed(&mut desktop);
    let (edit, save) = crate::tests::agents::accept_saving(&mut desktop);
    assert!(matches!(edit, EditResult::Applied { .. }), "{edit:?}");
    let Some(SaveResult::Saved { review, .. }) = save else {
        panic!("the case not saved: {save:?}")
    };
    assert_eq!(code_of(review.as_deref()), Some("AF-REPORT-016"));
    assert_eq!(std::fs::read(&report).ok().as_deref(), Some(THEIRS));
    let _ = std::fs::remove_dir_all(case.parent().unwrap_or(&case));
}

/// #1746: a report the review was never read from is not written over
/// unasked, whoever wrote it since the target was judged; one gone has
/// nothing to lose, and is written again, as the case is.
#[test]
fn issue_1746_a_report_never_read_stays_and_one_gone_is_written() {
    let (directory, case) = scratch("report-gone");
    let mut desktop = opened(&case);
    review_change(&mut desktop);
    let report = directory.join("case.review.json");
    assert!(std::fs::write(&report, THEIRS).is_ok());
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().unwrap_or_default();
    let saved = desktop.save_review_to(&report, revision, shown, 1.0, false);
    assert_eq!(code_of(Some(&saved)), Some("AF-REPORT-016"), "{saved:?}");
    assert_eq!(std::fs::read(&report).ok().as_deref(), Some(THEIRS));

    let elsewhere = directory.join("other.review.json");
    let saved = desktop.save_review_to(&elsewhere, revision, shown, 2.0, true);
    assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
    review_change(&mut desktop);
    assert!(std::fs::remove_file(&elsewhere).is_ok());
    let then = save_both(&mut desktop, &case, false);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Saved { name, .. }) if name == "other.review.json"),
        "{then:?}"
    );
    assert!(elsewhere.exists());
    assert_eq!(std::fs::read(&report).ok().as_deref(), Some(THEIRS));
    let _ = std::fs::remove_dir_all(&directory);
}

/// The recovery copy of the file at `path`, removed.
fn remove_copy_of(path: &std::path::Path) {
    let copy = recovery::copy_path(path);
    assert!(
        copy.is_some_and(|copy| recovery::remove_copy(&af_files::paths::System, &copy).is_ok())
    );
}

/// #1901: an agent's save writes the case and not its review: a copy with the
/// case as saved and the findings is there at once, as after the page's save,
/// and not the one from before, which would take the saved edit back.
#[test]
fn issue_1901_an_agents_save_leaves_a_new_copy_of_a_review_not_saved() {
    let (mut desktop, case, report) = report_changed_elsewhere("agent-save-copy");
    change(&mut desktop);
    assert!(matches!(
        desktop.keep_recovery(desktop.core.revision()),
        KeepResult::Kept
    ));
    // Neither is in the copy yet.
    change(&mut desktop);
    review_change(&mut desktop);
    let written = desktop.agent_save(false);
    assert_eq!(written.case.as_deref(), Some("case.sacm.xmi"));
    assert_eq!(written.review, None);
    assert!(desktop.is_review_modified());

    // The application crashes, and the file is opened again.
    desktop.locks.clear();
    let mut after = opened(&case);
    let found = after.recovery_found();
    let Some(FoundRecovery::Found {
        base_matches,
        findings: kept,
        ..
    }) = found
    else {
        panic!("no copy: {found:?}")
    };
    assert!(base_matches, "of the case as it was saved");
    assert_eq!(kept, 3, "the last one filed too");
    let restored = after.restore_recovery();
    assert!(
        matches!(restored, EditResult::Reviewed { .. }),
        "{restored:?}"
    );
    let text = |desktop: &mut Desktop| match desktop.core.write() {
        af_api::contract::WriteResult::Written { xmi, .. } => xmi,
        refused @ af_api::contract::WriteResult::Refused { .. } => panic!("{refused:?}"),
    };
    assert_eq!(text(&mut after), text(&mut desktop), "the case as saved");
    let findings = |desktop: &Desktop| {
        let review = desktop.core.review().map(|review| review.findings);
        serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"))
    };
    assert!(after.is_review_modified() && !after.is_modified());
    assert_eq!(findings(&after), findings(&desktop));
    assert_eq!(std::fs::read(&report).ok().as_deref(), Some(THEIRS));
    drop(after);
    let _ = std::fs::remove_dir_all(case.parent().unwrap_or(&case));
}
