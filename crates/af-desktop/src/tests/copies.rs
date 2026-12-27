//! The recovery copy: kept, offered, restored, set aside and let go.

use crate::saving::SavedThenReview;
use crate::tests::saving::save;
use crate::tests::{change, opened, review_change, scratch, testdata};
use crate::{Args, Desktop, recovery};
use af_api::contract::{EditResult, FoundRecovery, KeepResult, SaveResult, WriteResult};
use af_files::write_whole;
use std::path::{Path, PathBuf};

pub(crate) fn keep(desktop: &mut Desktop) -> KeepResult {
    let revision = desktop.core.revision();
    desktop.keep_recovery(revision)
}

/// Edits the file at `path` and keeps a copy, then ends without a close:
/// what a crash leaves.
pub(crate) fn crash_after_a_change(path: &Path) -> String {
    let mut desktop = opened(path);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let WriteResult::Written { xmi, .. } = desktop.core.write() else {
        panic!("not written");
    };
    xmi
}

#[test]
fn a_copy_is_kept_while_changes_are_not_saved_and_goes_with_a_save() {
    let (directory, file) = scratch("recovery-save");
    let folder = directory.join("case.sacm.xmi.af");
    let mut desktop = opened(&file);
    // Nothing to keep for a file as saved.
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(!folder.exists());
    change(&mut desktop);
    // A revision that is no longer current is not kept.
    assert_eq!(desktop.keep_recovery(1), KeepResult::Skipped);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(folder.join("recovery.json").is_file());
    assert!(matches!(
        save(&mut desktop, &file),
        SaveResult::Saved { .. }
    ));
    assert!(!folder.exists(), "the copy and its folder go with a save");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn undo_back_to_the_saved_state_removes_the_copy() {
    let (directory, file) = scratch("recovery-undo");
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(matches!(desktop.core.undo(), EditResult::Applied { .. }));
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(!directory.join("case.sacm.xmi.af").exists());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_a_crash_left_is_offered_and_restored_as_one_change() {
    let (directory, file) = scratch("recovery-crash");
    let edited = crash_after_a_change(&file);

    let mut desktop = opened(&file);
    let Some(FoundRecovery::Found {
        name, base_matches, ..
    }) = desktop.recovery_found()
    else {
        panic!("no copy offered");
    };
    assert_eq!(name, "case.sacm.xmi");
    assert!(base_matches);
    // Asked again, it is still to decide; nothing is written over it.
    assert!(desktop.recovery_found().is_some());
    assert_eq!(keep(&mut desktop), KeepResult::Skipped);

    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    let WriteResult::Written { xmi, .. } = desktop.core.write() else {
        panic!("not written");
    };
    assert_eq!(xmi, edited, "restored to another document");
    assert!(desktop.is_modified());
    assert_eq!(desktop.recovery_found(), None);
    // The file holds what the changes began from: Save writes it.
    assert_eq!(desktop.save_path(), Some(file.as_path()));
    // The copy is the session's now.
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    // Undo shows the file as saved, and the copy goes.
    assert!(matches!(desktop.core.undo(), EditResult::Applied { .. }));
    assert!(!desktop.is_modified());
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_closing_questions_save_leaves_a_copy_found_and_not_decided() {
    let (directory, file) = scratch("recovery-closing-found");
    crash_after_a_change(&file);
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    change(&mut desktop);
    let revision = desktop.core.revision();
    // The case alone, from the closing question: the copy found is not
    // this session's to remove until it is decided on.
    let then = desktop.save_with_review(&file, revision, false, None);
    assert!(
        matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
        "{then:?}"
    );
    assert!(copy.is_file());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_found_stays_when_the_file_is_closed_and_goes_when_discarded() {
    let (directory, file) = scratch("recovery-discard");
    crash_after_a_change(&file);
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");

    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    desktop.close();
    assert!(copy.is_file(), "closed before deciding: the copy stays");
    desktop.end();
    assert!(copy.is_file(), "the window's end leaves it too");

    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    assert!(desktop.discard_recovery().is_ok());
    assert_eq!(desktop.recovery_found(), None);
    assert!(!directory.join("case.sacm.xmi.af").exists());
    assert!(!desktop.is_modified());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn changes_given_up_by_close_another_file_or_the_window_take_their_copy() {
    let (directory, file) = scratch("recovery-give-up");
    let folder = directory.join("case.sacm.xmi.af");
    let other = directory.join("other.sacm.xmi");
    assert!(std::fs::copy(&file, &other).is_ok());

    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    desktop.close();
    assert!(!folder.exists(), "Close after Don't save");

    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(desktop.open_path(&other).is_ok());
    assert!(!folder.exists(), "another file opened after Don't save");

    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    desktop.choose_quit();
    desktop.end();
    assert!(!folder.exists(), "the window closed after Don't save");
    // A copy asked for after the window's end is not kept.
    assert_eq!(keep(&mut desktop), KeepResult::Skipped);
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_window_that_ends_without_the_question_answered_keeps_the_copy() {
    let (directory, file) = scratch("recovery-unheard");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    // The page had stopped: the second close was not held, so nobody
    // chose to lose the changes.
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    desktop.end();
    assert!(copy.is_file(), "kept, as a crash keeps it");
    assert_eq!(keep(&mut desktop), KeepResult::Skipped);
    // No changes not saved, though the page had not yet removed their
    // copy: the window's end, unasked, takes it.
    let mut desktop = opened(&file);
    assert!(desktop.discard_recovery().is_ok());
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(matches!(desktop.core.undo(), EditResult::Applied { .. }));
    assert!(copy.is_file());
    desktop.end();
    assert!(!copy.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_window_that_ends_unasked_keeps_a_copy_held_for_findings() {
    // FI12: no changes not saved, but the review has findings, which
    // nothing else keeps.
    let (directory, file) = scratch("recovery-findings");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    let mut desktop = opened(&file);
    let guideline = desktop
        .core
        .guidelines()
        .and_then(|catalogue| {
            catalogue
                .profiles
                .into_iter()
                .find(|profile| profile.id == "claim_review")
        })
        .and_then(|profile| profile.guideline_ids.into_iter().next())
        .unwrap_or_else(|| panic!("setup: claim_review"));
    assert!(matches!(
        desktop
            .core
            .file_finding("cl_top", &[guideline], "Vague.", None, None, 0.0),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert!(!desktop.is_modified());
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    desktop.end();
    assert!(copy.is_file(), "the findings' copy is kept");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_window_that_ends_unasked_keeps_a_copy_held_for_a_proposal() {
    // PP11: the case unchanged, a proposal kept and nothing else.
    let (directory, file) = scratch("recovery-proposal");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.core.start_proposal(None, None, 0.0),
        EditResult::Shown { .. }
    ));
    assert!(matches!(
        desktop.core.set_text(
            "cl_top",
            af_api::contract::TextField::Statement,
            "Proposed."
        ),
        EditResult::Applied { .. }
    ));
    assert!(matches!(
        desktop.core.close_proposal(0.0),
        EditResult::Shown { .. }
    ));
    assert!(!desktop.is_modified());
    assert!(desktop.core.has_findings(), "a proposal is held");
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    desktop.end();
    assert!(copy.is_file(), "the proposal's copy is kept");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn save_as_over_another_file_leaves_that_files_copy() {
    let (directory, file) = scratch("recovery-save-as");
    let other = directory.join("other.sacm.xmi");
    assert!(std::fs::copy(&file, &other).is_ok());
    crash_after_a_change(&other);
    let theirs = directory.join("other.sacm.xmi.af").join("recovery.json");
    assert!(theirs.is_file());

    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, true),
        SaveResult::Saved { .. }
    ));
    // This session's copy goes; the other file's unsaved work stays,
    // while nothing of this case is left unsaved.
    assert!(!directory.join("case.sacm.xmi.af").exists());
    assert!(theirs.is_file());
    let before = std::fs::read(&theirs).unwrap_or_default();
    // With the review not saved too: Save As… over the other file keeps
    // no copy over its own. The review stays unsaved and shown, for the
    // closing question; the page's next keep sets it aside first
    // (#1062).
    let mut desktop = opened(&file);
    change(&mut desktop);
    review_change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let revision = desktop.core.revision();
    let stale = desktop.core.review_revision().map(|now| now + 1);
    assert!(matches!(
        desktop.save_with_review(&other, revision, true, stale),
        SavedThenReview::Done(SaveResult::Saved { .. })
    ));
    assert!(desktop.is_review_modified());
    assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
    // The review is in the copy beside the file before alone, until then (#1795).
    let superseded = directory.join("case.sacm.xmi.af");
    assert!(superseded.exists());
    // Saved again to that file, the review still refused: no copy over its own.
    let revision = desktop.core.revision();
    let stale = desktop.core.review_revision().map(|now| now + 1);
    assert!(matches!(
        desktop.save_with_review(&other, revision, false, stale),
        SavedThenReview::Done(SaveResult::Saved { .. })
    ));
    assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
    // The closing question's Save of the case alone: its copy is not removed.
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_with_review(&other, revision, false, None),
        SavedThenReview::Done(SaveResult::Saved { .. })
    ));
    assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
    assert!(!superseded.exists(), "the review was answered");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn save_as_with_the_review_over_another_files_copy_leaves_that_copy() {
    let (directory, file) = scratch("recovery-save-as-review");
    let other = directory.join("other.sacm.xmi");
    assert!(std::fs::copy(&file, &other).is_ok());
    crash_after_a_change(&other);
    let theirs = directory.join("other.sacm.xmi.af").join("recovery.json");
    let before = std::fs::read(&theirs).unwrap_or_default();
    assert!(!before.is_empty());

    // The case not changed, its review not saved; Save As… onto the
    // other file, no report beside it: the review is written there,
    // and nothing of this case is left unsaved.
    let mut desktop = opened(&file);
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision();
    assert!(matches!(
        desktop.save_with_review(&other, revision, true, shown),
        SavedThenReview::Done(SaveResult::Saved {
            review: Some(_),
            ..
        })
    ));
    assert!(directory.join("other.review.json").is_file());
    assert!(!desktop.is_modified() && !desktop.is_review_modified());
    // The other file's own unsaved work stays, through the review's
    // save, Save Review again, a keep with nothing to keep, and close.
    assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().unwrap_or_default();
    let report = directory.join("other.review.json");
    assert!(matches!(
        desktop.save_review_to(&report, revision, shown, 1.0, false),
        SaveResult::Saved { .. }
    ));
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    // Saved on to a third file with the review unsaved, and closed.
    change(&mut desktop);
    review_change(&mut desktop);
    let third = directory.join("third.sacm.xmi");
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision();
    assert!(matches!(
        desktop.save_with_review(&third, revision, true, shown),
        SavedThenReview::Done(SaveResult::Saved { .. })
    ));
    desktop.close();
    assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
    let _ = std::fs::remove_dir_all(&directory);
}

/// The copies set aside in `folder` as another session's earlier work
/// (#1062), with what each holds.
fn earlier_copies(folder: &Path) -> Vec<Vec<u8>> {
    std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("recovery.earlier-")
                })
                .map(|entry| std::fs::read(entry.path()).unwrap_or_default())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_keep_after_save_as_over_another_files_copy_sets_that_copy_aside() {
    let (directory, file) = scratch("recovery-save-as-keep");
    let other = directory.join("other.sacm.xmi");
    assert!(std::fs::copy(&file, &other).is_ok());
    crash_after_a_change(&other);
    let folder = directory.join("other.sacm.xmi.af");
    let theirs = folder.join("recovery.json");
    let before = std::fs::read(&theirs).unwrap_or_default();
    assert!(!before.is_empty());

    let mut desktop = opened(&file);
    change(&mut desktop);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, true),
        SaveResult::Saved { .. }
    ));
    assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
    // The next change, kept by the page's timer a second later: this
    // session's copy is kept beside the file it saves to, and the other
    // session's unsaved work is set aside whole, not written over.
    // The status says so (#1088).
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    let ours = std::fs::read(&theirs).unwrap_or_default();
    assert!(ours != before, "this session's copy is kept");
    assert!(earlier_copies(&folder) == vec![before.clone()]);
    // From then on the copy is this session's own: kept again over
    // itself, nothing more set aside, and removed once all is saved,
    // the earlier work staying.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(earlier_copies(&folder) == vec![before.clone()]);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, false),
        SaveResult::Saved { .. }
    ));
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(!theirs.exists());
    assert!(earlier_copies(&folder) == vec![before]);
    let _ = std::fs::remove_dir_all(&directory);
}

/// Edits the file at `path` `changes` times and keeps a copy, ends
/// without a close, and sets the copy aside as an earlier session's at
/// `time` (#1062): what a crash and then another session's Save As…
/// over the file leave. Answers what the copy holds.
fn set_aside_after(path: &Path, changes: usize, time: u64) -> String {
    let mut desktop = opened(path);
    for _ in 0..changes {
        change(&mut desktop);
    }
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let WriteResult::Written { xmi, .. } = desktop.core.write() else {
        panic!("not written");
    };
    assert!(recovery::set_aside_earlier(path, time).is_some());
    xmi
}

/// What the open case holds, as written.
pub(crate) fn held(desktop: &mut Desktop) -> String {
    let WriteResult::Written { xmi, .. } = desktop.core.write() else {
        panic!("not written");
    };
    xmi
}

#[test]
fn copies_set_aside_are_offered_after_the_files_own_newest_first() {
    let (directory, file) = scratch("recovery-earlier-order");
    let folder = directory.join("case.sacm.xmi.af");
    let oldest = set_aside_after(&file, 1, 100);
    let newest = set_aside_after(&file, 2, 200);
    crash_after_a_change(&file);
    assert!(oldest != newest);

    let mut desktop = opened(&file);
    // The file's own first; nothing more while it is undecided.
    assert!(matches!(
        desktop.recovery_found(),
        Some(FoundRecovery::Found { .. })
    ));
    assert_eq!(desktop.recovery_next(), None);
    assert!(desktop.discard_recovery().is_ok());
    assert!(!folder.join("recovery.json").exists());
    // Then the newest set aside, offered as a copy found is: kept from
    // being written over, and left by a close.
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Found { .. })
    ));
    // Asked again while it is undecided (a page loaded again), the
    // same one, as one set aside; the file's own question has none.
    assert_eq!(desktop.recovery_next(), desktop.found_said.clone());
    assert_eq!(desktop.recovery_found(), None);
    assert_eq!(keep(&mut desktop), KeepResult::Skipped);
    desktop.close();
    assert!(folder.join("recovery.earlier-200.json").is_file());

    let mut desktop = opened(&file);
    assert_eq!(desktop.recovery_found(), None);
    assert!(desktop.recovery_next().is_some());
    // Discarded, it alone goes; the next is the older one.
    assert!(desktop.discard_recovery().is_ok());
    assert!(!folder.join("recovery.earlier-200.json").exists());
    assert!(folder.join("recovery.earlier-100.json").is_file());
    assert!(desktop.recovery_next().is_some());
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(held(&mut desktop), oldest, "the oldest restored");
    assert!(desktop.is_modified());
    assert_eq!(desktop.recovery_next(), None);
    // Put back as the file's copy, the session's now, as a restored
    // copy is: written over by the next keep, and gone with a save.
    assert!(!folder.join("recovery.earlier-100.json").exists());
    assert!(folder.join("recovery.json").is_file());
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&file, revision, false),
        SaveResult::Saved { .. }
    ));
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_set_aside_restores_the_case_and_its_review() {
    let (directory, file) = scratch("recovery-earlier-review");
    let mut desktop = opened(&file);
    change(&mut desktop);
    review_change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let edited = held(&mut desktop);
    assert!(recovery::set_aside_earlier(&file, 5).is_some());

    let mut desktop = opened(&file);
    assert_eq!(desktop.recovery_found(), None);
    let Some(FoundRecovery::Found { findings, .. }) = desktop.recovery_next() else {
        panic!("not offered");
    };
    assert_eq!(findings, 1);
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(held(&mut desktop), edited);
    assert!(desktop.is_review_modified(), "its review restored (FI12)");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn restoring_one_leaves_the_others_set_aside_for_the_next_open() {
    let (directory, file) = scratch("recovery-earlier-restore");
    let folder = directory.join("case.sacm.xmi.af");
    set_aside_after(&file, 1, 100);
    let newest = set_aside_after(&file, 2, 200);
    crash_after_a_change(&file);

    let mut desktop = opened(&file);
    // The file's own restored: none set aside is offered over it.
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(desktop.recovery_next(), None);
    assert!(folder.join("recovery.earlier-100.json").is_file());
    assert!(folder.join("recovery.earlier-200.json").is_file());
    // Its changes saved, the file opened again offers them.
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&file, revision, false),
        SaveResult::Saved { .. }
    ));
    desktop.close();
    let mut desktop = opened(&file);
    assert_eq!(desktop.recovery_found(), None);
    assert!(desktop.recovery_next().is_some());
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(held(&mut desktop), newest);
    assert_eq!(desktop.recovery_next(), None);
    assert!(folder.join("recovery.earlier-100.json").is_file());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_set_aside_that_cannot_be_read_is_said_once_and_passed() {
    let (directory, file) = scratch("recovery-earlier-unreadable");
    let folder = directory.join("case.sacm.xmi.af");
    set_aside_after(&file, 1, 100);
    assert!(
        std::fs::write(
            folder.join("recovery.earlier-300.json"),
            b"{\"format\":\"assurance-forge-recovery\",\"version\":99}"
        )
        .is_ok()
    );
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Unreadable { .. })
    ));
    assert!(!folder.join("recovery.earlier-300.json").exists());
    let unreadable = std::fs::read_dir(&folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("recovery.unreadable-")
                })
                .count()
        })
        .unwrap_or_default();
    assert_eq!(unreadable, 1, "set aside as unreadable, kept (R7)");
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Found { .. })
    ));
    desktop.close();
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Found { .. })
    ));
    assert!(desktop.discard_recovery().is_ok());
    assert_eq!(desktop.recovery_next(), None, "said once");
    let _ = std::fs::remove_dir_all(&directory);
}

/// The entries of `folder` whose names start with `prefix`.
fn named(folder: &Path, prefix: &str) -> usize {
    std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix))
                .count()
        })
        .unwrap_or_default()
}

/// Holds the file at `path` open as an antivirus scan or a sync client
/// does: another open to read it fails with a sharing violation for as
/// long as the answer is kept, while removing or replacing it is still
/// let through, so that a test sees whether anything tried (#1116).
#[cfg(windows)]
pub(crate) fn held_open(path: &Path) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt as _;
    const FILE_SHARE_DELETE: u32 = 4;
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_DELETE)
        .open(path);
    assert!(held.is_ok(), "held open");
    held.unwrap_or_else(|_| unreachable!())
}

#[test]
fn a_copy_set_aside_that_cannot_be_read_at_all_is_set_aside_as_unreadable() {
    let (directory, file) = scratch("recovery-earlier-not-readable");
    let folder = directory.join("case.sacm.xmi.af");
    set_aside_after(&file, 1, 100);
    // A copy there that no later read will read: a folder under a
    // copy's name (#1106).
    let lasting = folder.join("recovery.earlier-300.json");
    assert!(std::fs::create_dir(&lasting).is_ok());
    // And one gone since the file opened.
    let gone = folder.join("recovery.earlier-400.json");
    assert!(std::fs::write(&gone, b"gone").is_ok());
    let mut desktop = opened(&file);
    assert!(std::fs::remove_file(&gone).is_ok());
    // The one gone is passed without a word; the one never to be read
    // is said, and set aside as unreadable, not offered again (R7).
    assert_eq!(
        desktop.recovery_next(),
        Some(FoundRecovery::Unreadable {
            code: af_api::RECOVER_NOT_READABLE.to_owned()
        })
    );
    assert!(!lasting.exists(), "set aside");
    assert_eq!(named(&folder, "recovery.unreadable-"), 1);
    // The next is offered after it.
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Found { .. })
    ));
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

#[cfg(windows)]
#[test]
fn a_copy_set_aside_held_open_is_said_and_left_to_be_offered_again() {
    let (directory, file) = scratch("recovery-earlier-held");
    let folder = directory.join("case.sacm.xmi.af");
    set_aside_after(&file, 1, 100);
    set_aside_after(&file, 2, 300);
    let aside = folder.join("recovery.earlier-300.json");
    let before = std::fs::read(&aside).unwrap_or_default();
    let held = held_open(&aside);
    let mut desktop = opened(&file);
    // Not read just now: said, and left where it is (#1106).
    assert_eq!(
        desktop.recovery_next(),
        Some(FoundRecovery::Unreadable {
            code: af_api::RECOVER_NOT_READ.to_owned()
        })
    );
    assert_eq!(named(&folder, "recovery.unreadable-"), 0);
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Found { .. })
    ));
    desktop.close();
    drop(held);
    // Offered at the next open, once it can be read.
    assert!(
        std::fs::read(&aside).unwrap_or_default() == before,
        "untouched"
    );
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Found { .. })
    ));
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

#[cfg(windows)]
#[test]
fn the_files_own_copy_held_open_is_said_and_neither_written_over_nor_removed() {
    let (directory, file) = scratch("recovery-own-held");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    crash_after_a_change(&file);
    let before = std::fs::read(&copy).unwrap_or_default();
    assert!(!before.is_empty());
    let held = held_open(&copy);
    let mut desktop = opened(&file);
    // Said: there, and not read just now (#1116).
    assert_eq!(
        desktop.recovery_found(),
        Some(FoundRecovery::Unreadable {
            code: af_api::RECOVER_NOT_READ.to_owned()
        })
    );
    // Nothing this session does writes over it or removes it: no keep,
    // which says so, no save, no discard, no close.
    change(&mut desktop);
    let held_said = KeepResult::Refused {
        code: af_api::RECOVER_HELD.to_owned(),
    };
    assert_eq!(keep(&mut desktop), held_said);
    assert_eq!(keep(&mut desktop), held_said);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&file, revision, false),
        SaveResult::Saved { .. }
    ));
    // Saved: nothing to keep, and the copy held is not removed.
    assert_eq!(keep(&mut desktop), KeepResult::Skipped);
    assert!(desktop.discard_recovery().is_ok());
    desktop.close();
    drop(held);
    assert!(
        std::fs::read(&copy).unwrap_or_default() == before,
        "untouched"
    );
    // Offered at the next open.
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_found(),
        Some(FoundRecovery::Found { .. })
    ));
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

#[cfg(windows)]
#[test]
fn once_the_copy_held_can_be_read_it_is_set_aside_whole_and_the_session_kept() {
    let (directory, file) = scratch("recovery-own-held-then-read");
    let folder = directory.join("case.sacm.xmi.af");
    let copy = folder.join("recovery.json");
    crash_after_a_change(&file);
    let before = std::fs::read(&copy).unwrap_or_default();
    let held = held_open(&copy);
    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    change(&mut desktop);
    // Still held: not kept, and said (#1116).
    assert_eq!(
        keep(&mut desktop),
        KeepResult::Refused {
            code: af_api::RECOVER_HELD.to_owned()
        }
    );
    drop(held);
    // Read now: set aside whole as an earlier session's copy (#1088),
    // said, and this session's kept from then on.
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    let aside = earlier_copies(&folder);
    assert!(aside == vec![before.clone()], "set aside whole");
    let ours = std::fs::read(&copy).unwrap_or_default();
    assert!(!ours.is_empty() && ours != before, "this session's kept");
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(
        earlier_copies(&folder) == vec![before],
        "nothing more set aside"
    );
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

/// A copy the core refuses, held so that it cannot be moved, is not said to
/// have been set aside, and this session is kept once it can be (#1748).
#[cfg(windows)]
#[test]
fn an_unreadable_copy_that_cannot_be_moved_is_left_and_the_session_kept_later() {
    use std::os::windows::fs::OpenOptionsExt as _;
    const FILE_SHARE_READ: u32 = 1;
    let (directory, file) = scratch("recovery-own-not-moved");
    let folder = directory.join("case.sacm.xmi.af");
    let copy = folder.join("recovery.json");
    assert!(std::fs::create_dir_all(&folder).is_ok());
    assert!(std::fs::write(&copy, b"no copy").is_ok());
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&copy)
        .unwrap_or_else(|error| panic!("setup: {error}"));
    let mut desktop = opened(&file);
    assert_eq!(
        desktop.recovery_found(),
        Some(FoundRecovery::Unreadable {
            code: af_api::RECOVER_NOT_READ.to_owned()
        }),
        "left where it is"
    );
    change(&mut desktop);
    assert_eq!(
        keep(&mut desktop),
        KeepResult::Refused {
            code: crate::copies::RECOVER_NOT_WRITTEN.to_owned()
        },
        "not kept, and said"
    );
    drop(held);
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    assert!(earlier_copies(&folder) == vec![b"no copy".to_vec()]);
    let ours = std::fs::read(&copy).unwrap_or_default();
    assert!(!ours.is_empty() && ours != b"no copy", "this session's");
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

/// A copy found beside one file and discarded after a Save As over another is
/// the first file's, never the copy the other has of its own.
#[test]
fn discarding_after_a_save_as_takes_the_copy_of_the_file_it_was_found_beside() {
    let (directory, file) = scratch("recovery-discard-after-save-as");
    let other = directory.join("other.sacm.xmi");
    assert!(std::fs::copy(&file, &other).is_ok());
    let copy_of = |name: &str| directory.join(format!("{name}.af")).join("recovery.json");
    crash_after_a_change(&file);
    crash_after_a_change(&other);
    let theirs = std::fs::read(copy_of("other.sacm.xmi")).unwrap_or_default();
    assert!(!theirs.is_empty(), "setup");
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_found(),
        Some(FoundRecovery::Found { .. })
    ));
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, true),
        SaveResult::Saved { .. }
    ));
    assert!(desktop.discard_recovery().is_ok());
    assert!(!copy_of("case.sacm.xmi").exists(), "the one shown goes");
    assert!(
        std::fs::read(copy_of("other.sacm.xmi")).unwrap_or_default() == theirs,
        "the other file's stays"
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[cfg(windows)]
#[test]
fn a_save_as_to_another_file_keeps_beside_it_and_leaves_the_copy_held() {
    let (directory, file) = scratch("recovery-own-held-save-as");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    let other = directory.join("other.sacm.xmi");
    let other_copy = directory.join("other.sacm.xmi.af").join("recovery.json");
    crash_after_a_change(&file);
    let before = std::fs::read(&copy).unwrap_or_default();
    let held = held_open(&copy);
    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    change(&mut desktop);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, true),
        SaveResult::Saved { .. }
    ));
    // The case is the other file's now: kept beside it as ever.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(other_copy.is_file());
    desktop.close();
    drop(held);
    // The copy held is the first file's, there for its next open.
    assert!(
        std::fs::read(&copy).unwrap_or_default() == before,
        "untouched"
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_files_own_copy_that_cannot_be_read_at_all_is_set_aside() {
    let (directory, file) = scratch("recovery-own-not-readable");
    let folder = directory.join("case.sacm.xmi.af");
    assert!(std::fs::create_dir_all(folder.join("recovery.json")).is_ok());
    let mut desktop = opened(&file);
    assert_eq!(
        desktop.recovery_found(),
        Some(FoundRecovery::Unreadable {
            code: af_api::RECOVER_NOT_READABLE.to_owned()
        })
    );
    assert_eq!(named(&folder, "recovery.unreadable-"), 1);
    // Set aside, the session keeps its own copy there.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(folder.join("recovery.json").is_file());
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_that_holds_what_the_file_holds_restores_nothing_and_goes() {
    let (directory, file) = scratch("recovery-unchanged");
    let edited = crash_after_a_change(&file);
    // The changes were saved by another program since: the file holds
    // what the copy holds, though not what the copy began from.
    assert!(write_whole(&file, edited.as_bytes()).is_ok());
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_found(),
        Some(FoundRecovery::Found {
            base_matches: false,
            ..
        })
    ));
    assert_eq!(desktop.restore_recovery(), EditResult::Unchanged);
    assert_eq!(desktop.save_path(), Some(file.as_path()));
    assert!(!directory.join("case.sacm.xmi.af").exists());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_set_aside_that_holds_what_the_file_holds_goes_and_the_next_is_offered() {
    let (directory, file) = scratch("recovery-earlier-unchanged");
    let folder = directory.join("case.sacm.xmi.af");
    let older = set_aside_after(&file, 2, 100);
    let edited = set_aside_after(&file, 1, 200);
    // The newest's changes were saved since: the file holds them.
    assert!(write_whole(&file, edited.as_bytes()).is_ok());
    let mut desktop = opened(&file);
    assert!(desktop.recovery_next().is_some());
    assert_eq!(desktop.restore_recovery(), EditResult::Unchanged);
    assert!(!folder.join("recovery.earlier-200.json").exists());
    assert!(!folder.join("recovery.json").exists());
    // Nothing was restored: the older one is offered.
    assert!(desktop.recovery_next().is_some());
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(held(&mut desktop), older);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_set_aside_by_a_keep_that_then_fails_is_said_by_the_next_keep() {
    let (directory, file) = scratch("recovery-earlier-unsaid");
    let other = directory.join("other.sacm.xmi");
    assert!(std::fs::copy(&file, &other).is_ok());
    crash_after_a_change(&other);
    let folder = directory.join("other.sacm.xmi.af");
    let mut desktop = opened(&file);
    change(&mut desktop);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, true),
        SaveResult::Saved { .. }
    ));
    // Set aside, and then this session's copy cannot be written: its
    // temporary name is taken by a folder.
    let blocked = folder.join(format!(".recovery.json.af-save-{}", std::process::id()));
    assert!(std::fs::create_dir_all(&blocked).is_ok());
    change(&mut desktop);
    assert!(matches!(keep(&mut desktop), KeepResult::Refused { .. }));
    assert_eq!(earlier_copies(&folder).len(), 1);
    // The next keep that writes says it, once.
    assert!(std::fs::remove_dir(&blocked).is_ok());
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let _ = std::fs::remove_dir_all(&directory);
}

/// Saves the open case over `other`, which holds another session's
/// copy, and keeps a change whose copy cannot be written after that
/// copy is set aside: the setting aside is still to be said. Answers
/// the folder beside `other`.
fn set_aside_unsaid(desktop: &mut Desktop, other: &Path) -> PathBuf {
    let folder = recovery::working_folder(other).unwrap_or_default();
    change(desktop);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(other, revision, true),
        SaveResult::Saved { .. }
    ));
    let blocked = folder.join(format!(".recovery.json.af-save-{}", std::process::id()));
    assert!(std::fs::create_dir_all(&blocked).is_ok());
    change(desktop);
    assert!(matches!(keep(desktop), KeepResult::Refused { .. }));
    assert!(std::fs::remove_dir(&blocked).is_ok());
    folder
}

#[test]
fn a_save_to_the_same_file_leaves_a_setting_aside_to_say() {
    let (directory, file) = scratch("recovery-earlier-unsaid-save");
    let other = directory.join("other.sacm.xmi");
    assert!(std::fs::copy(&file, &other).is_ok());
    crash_after_a_change(&other);
    let mut desktop = opened(&file);
    let folder = set_aside_unsaid(&mut desktop, &other);
    // Saved again to the same file with the review unsaved: the page's
    // next keep writes the review's copy and still says the setting
    // aside.
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().map(|now| now + 1);
    assert!(matches!(
        desktop.save_with_review(&other, revision, false, shown),
        SavedThenReview::Done(SaveResult::Saved { .. })
    ));
    assert!(desktop.is_review_modified());
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    assert!(folder.join("recovery.json").is_file());
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_setting_aside_still_to_say_is_not_said_beside_another_file() {
    let (directory, file) = scratch("recovery-earlier-unsaid-moved");
    let other = directory.join("other.sacm.xmi");
    let third = directory.join("third.sacm.xmi");
    assert!(std::fs::copy(&file, &other).is_ok());
    crash_after_a_change(&other);
    let mut desktop = opened(&file);
    let folder = set_aside_unsaid(&mut desktop, &other);
    // Saved on to a third file with the review unsaved: its copy is
    // kept beside it, and nothing is said there of the other file's
    // copy, which that file offers when opened (I5).
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().map(|now| now + 1);
    assert!(matches!(
        desktop.save_with_review(&third, revision, true, shown),
        SavedThenReview::Done(SaveResult::Saved { .. })
    ));
    assert!(desktop.is_review_modified());
    assert!(
        directory
            .join("third.sacm.xmi.af")
            .join("recovery.json")
            .is_file()
    );
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert_eq!(earlier_copies(&folder).len(), 1);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn copies_set_aside_stay_beside_their_file_through_a_save_as() {
    let (directory, file) = scratch("recovery-earlier-save-as");
    let folder = directory.join("case.sacm.xmi.af");
    let other = directory.join("other.sacm.xmi");
    let other_folder = directory.join("other.sacm.xmi.af");
    set_aside_after(&file, 1, 100);
    set_aside_after(&file, 2, 200);

    // Saved to another file while one is offered, then restored: it
    // stays beside its own file, and no more are offered for the other.
    let mut desktop = opened(&file);
    assert!(desktop.recovery_next().is_some());
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, true),
        SaveResult::Saved { .. }
    ));
    // The other file's folder is there, so a copy could be moved in.
    assert!(std::fs::create_dir_all(&other_folder).is_ok());
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert!(folder.join("recovery.earlier-200.json").is_file());
    assert!(!other_folder.join("recovery.json").exists());
    assert_eq!(desktop.recovery_next(), None);
    desktop.close();
    assert!(std::fs::remove_file(&other).is_ok());
    let _ = std::fs::remove_dir_all(&other_folder);

    // Saved to another file before any is offered: none is.
    let mut desktop = opened(&file);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, true),
        SaveResult::Saved { .. }
    ));
    assert_eq!(desktop.recovery_next(), None);
    assert!(folder.join("recovery.earlier-200.json").is_file());
    assert!(folder.join("recovery.earlier-100.json").is_file());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_of_other_content_is_flagged_and_save_asks_where() {
    let (directory, file) = scratch("recovery-base");
    crash_after_a_change(&file);
    // Another program saved the file since: it holds other content.
    let theirs = std::fs::read(testdata("sacm/sample.sacm.xmi")).unwrap_or_default();
    assert!(write_whole(&file, &theirs).is_ok());

    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_found(),
        Some(FoundRecovery::Found {
            base_matches: false,
            ..
        })
    ));
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    // File ▸ Save does not write over the newer file without asking.
    assert_eq!(desktop.save_path(), None);
    assert_eq!(std::fs::read(&file).ok(), Some(theirs));
    // Saved as another file, Save writes that one from then on.
    let saved = directory.join("mine.sacm.xmi");
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&saved, revision, true),
        SaveResult::Saved { .. }
    ));
    assert_eq!(desktop.save_path(), Some(saved.as_path()));
    assert!(!directory.join("case.sacm.xmi.af").exists());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_that_cannot_be_read_is_set_aside_and_said_once() {
    let (directory, file) = scratch("recovery-unreadable");
    let folder = directory.join("case.sacm.xmi.af");
    assert!(
        recovery::keep(
            &file,
            b"{\"format\":\"assurance-forge-recovery\",\"version\":9}"
        )
        .is_ok()
    );

    let mut desktop = opened(&file);
    assert_eq!(
        desktop.recovery_found(),
        Some(FoundRecovery::Unreadable {
            code: "AF-RECOVER-002".to_owned()
        })
    );
    assert_eq!(desktop.recovery_found(), None, "said once");
    assert!(!folder.join("recovery.json").exists());
    let aside: Vec<_> = std::fs::read_dir(&folder)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert!(aside[0].starts_with("recovery.unreadable-"), "{aside:?}");
    // Editing keeps a new copy beside it, and saving leaves it.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(matches!(
        save(&mut desktop, &file),
        SaveResult::Saved { .. }
    ));
    assert!(folder.join(&aside[0]).is_file());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_file_named_at_start_is_looked_for_a_copy_too() {
    let (directory, file) = scratch("recovery-start");
    crash_after_a_change(&file);
    let (mut desktop, _) = Desktop::start(&Args {
        file: Some(file.clone()),
        smoke: false,
    });
    assert!(matches!(
        desktop.recovery_found(),
        Some(FoundRecovery::Found { .. })
    ));
    let _ = std::fs::remove_dir_all(&directory);
}

/// Holds the file at `path` so that it is read and not removed, as Windows
/// lets a program do.
#[cfg(windows)]
fn held_from_removal(path: &Path) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt as _;
    const FILE_SHARE_READ: u32 = 1;
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(path)
        .unwrap_or_else(|error| panic!("setup: {error}"))
}

#[cfg(windows)]
fn not_removed(name: &str) -> KeepResult {
    KeepResult::NotRemoved {
        name: name.to_owned(),
    }
}

/// #1795: a copy of a change undone, which could not be deleted, is said
/// once, and deleted by a later keep.
#[cfg(windows)]
#[test]
fn issue_1795_a_copy_that_cannot_be_deleted_is_said_and_tried_again() {
    let (directory, file) = scratch("recovery-not-removed");
    let folder = directory.join("case.sacm.xmi.af");
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let held = held_from_removal(&folder.join("recovery.json"));
    assert!(matches!(desktop.core.undo(), EditResult::Applied { .. }));
    assert_eq!(keep(&mut desktop), not_removed("case.sacm.xmi"));
    assert_eq!(keep(&mut desktop), KeepResult::Removed, "said once");
    assert!(folder.exists());
    drop(held);
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1795: the same of the copy of changes given up as the file is closed: it
/// is not offered when the file is opened again, and said then.
#[cfg(windows)]
#[test]
fn issue_1795_a_change_given_up_is_not_offered_again_when_its_copy_stays() {
    let (directory, file) = scratch("recovery-given-up-stays");
    let folder = directory.join("case.sacm.xmi.af");
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let held = held_from_removal(&folder.join("recovery.json"));
    desktop.close();
    assert!(desktop.open_path(&file).is_ok());
    assert_eq!(desktop.recovery_found(), None, "given up");
    assert_eq!(keep(&mut desktop), not_removed("case.sacm.xmi"));
    drop(held);
    // Its own once more: written over, and gone with a save.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(matches!(
        save(&mut desktop, &file),
        SaveResult::Saved { .. }
    ));
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1795: the copy of the file left by a Save As is deleted by a later keep
/// beside the new file, but only as long as it is this session's: one that
/// another session has written there since is that session's.
#[cfg(windows)]
#[test]
fn issue_1795_a_copy_left_behind_goes_later_and_never_another_sessions() {
    for theirs in [false, true] {
        let (directory, file) = scratch("recovery-left-behind");
        let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
        let mut desktop = opened(&file);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let held = held_from_removal(&copy);
        let other = directory.join("other.sacm.xmi");
        let revision = desktop.core.revision();
        assert!(matches!(
            desktop.save_to(&other, revision, true),
            SaveResult::Saved { .. }
        ));
        assert_eq!(keep(&mut desktop), not_removed("case.sacm.xmi"));
        assert!(copy.is_file());
        drop(held);
        if theirs {
            // Another session's, of other changes.
            let mut other = opened(&file);
            assert!(other.discard_recovery().is_ok());
            for _ in 0..2 {
                change(&mut other);
            }
            assert_eq!(keep(&mut other), KeepResult::Kept);
        }
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert_eq!(copy.exists(), theirs);
        assert!(directory.join("other.sacm.xmi.af").exists(), "its own");
        desktop.close();
        let _ = std::fs::remove_dir_all(&directory);
    }
}

/// #1795: the retry itself deletes the copy: the keep that follows is beside
/// another file, and has nothing of its own there.
#[cfg(windows)]
#[test]
fn issue_1795_a_copy_not_deleted_goes_by_a_keep_beside_another_file() {
    let (directory, file) = scratch("recovery-retried-elsewhere");
    let folder = directory.join("case.sacm.xmi.af");
    let other = directory.join("other.sacm.xmi");
    assert!(std::fs::copy(&file, &other).is_ok());
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let held = held_from_removal(&folder.join("recovery.json"));
    desktop.close();
    assert!(desktop.open_path(&other).is_ok());
    assert_eq!(keep(&mut desktop), not_removed("case.sacm.xmi"));
    drop(held);
    assert!(folder.exists());
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1795: a copy discarded and not deleted is another than the one this
/// session had there before: nothing done with that one ends the retry.
#[cfg(windows)]
#[test]
fn issue_1795_a_copy_of_before_does_not_end_the_retry_for_another() {
    let (directory, file) = scratch("recovery-own-of-before");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(matches!(
        save(&mut desktop, &file),
        SaveResult::Saved { .. }
    ));
    desktop.close();
    crash_after_a_change(&file);
    assert!(desktop.open_path(&file).is_ok());
    assert!(desktop.recovery_found().is_some());
    let held = held_from_removal(&copy);
    assert!(desktop.discard_recovery().is_err());
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    desktop.close();
    assert!(desktop.open_path(&file).is_ok());
    assert_eq!(desktop.recovery_found(), None, "discarded");
    drop(held);
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(!copy.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1116, #1795: a copy that could not be deleted and cannot be read as the
/// file opens again may be another session's by now: it is held as one not
/// read, and nothing is written over it.
#[cfg(windows)]
#[test]
fn issue_1795_a_copy_not_deleted_and_not_read_is_held_as_any_is() {
    use std::os::windows::fs::OpenOptionsExt as _;
    let (directory, file) = scratch("recovery-not-deleted-not-read");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let held = held_from_removal(&copy);
    desktop.close();
    drop(held);
    assert!(std::fs::write(&copy, "another session's").is_ok());
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&copy)
        .unwrap_or_else(|error| panic!("setup: {error}"));
    assert!(desktop.open_path(&file).is_ok());
    assert!(
        matches!(desktop.recovery_found(), Some(FoundRecovery::Unreadable { code }) if code == "AF-RECOVER-007")
    );
    change(&mut desktop);
    assert!(matches!(keep(&mut desktop), KeepResult::Refused { code } if code == "AF-RECOVER-009"));
    drop(held);
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    let aside = recovery::earlier_copies(&file);
    assert_eq!(aside.len(), 1);
    assert_eq!(
        std::fs::read_to_string(&aside[0]).ok().as_deref(),
        Some("another session's")
    );
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1795: a Discard that fails answers so, for the file's own copy and for
/// one set aside, and the copy goes with a later keep.
#[cfg(windows)]
#[test]
fn issue_1795_a_discard_that_fails_says_so() {
    let (directory, file) = scratch("recovery-not-discarded");
    let folder = directory.join("case.sacm.xmi.af");
    set_aside_after(&file, 1, 100);
    let mut desktop = opened(&file);
    let Some(FoundRecovery::Found { .. }) = desktop.recovery_next() else {
        panic!("setup: one set aside");
    };
    let held = held_from_removal(&folder.join("recovery.earlier-100.json"));
    assert!(desktop.discard_recovery().is_err());
    assert_eq!(desktop.recovery_next(), None, "answered");
    assert_eq!(keep(&mut desktop), KeepResult::Removed, "said already");
    desktop.close();
    assert!(desktop.open_path(&file).is_ok());
    assert_eq!(desktop.recovery_next(), None, "not offered again");
    drop(held);
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(!folder.exists());
    desktop.close();

    crash_after_a_change(&file);
    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    let held = held_from_removal(&folder.join("recovery.json"));
    assert!(desktop.discard_recovery().is_err());
    assert_eq!(desktop.recovery_found(), None, "answered");
    drop(held);
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1795, on any system: a folder under the copy's name is not deleted as a
/// file is.
#[test]
fn issue_1795_a_copy_that_is_no_file_is_said_not_to_be_removed() {
    let (directory, file) = scratch("recovery-not-removed-folder");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(std::fs::remove_file(&copy).is_ok());
    assert!(std::fs::create_dir_all(&copy).is_ok());
    assert!(matches!(desktop.core.undo(), EditResult::Applied { .. }));
    assert_eq!(
        keep(&mut desktop),
        KeepResult::NotRemoved {
            name: "case.sacm.xmi".to_owned()
        }
    );
    assert_eq!(keep(&mut desktop), KeepResult::Removed, "said once");
    let _ = std::fs::remove_dir_all(&directory);
}

/// A copy another session wrote beside the same file is its own unsaved work:
/// no undo, save or close of this one deletes it (#1062, #1795).
#[test]
fn a_copy_another_session_wrote_since_is_not_deleted() {
    let (directory, file) = scratch("recovery-theirs-since");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    let mut desktop = opened(&file);
    crash_after_a_change(&file);
    assert_eq!(
        keep(&mut desktop),
        KeepResult::Removed,
        "nothing of its own"
    );
    assert!(copy.is_file());
    desktop.close();
    assert!(copy.is_file());

    // Written over this session's own, too.
    assert!(std::fs::remove_file(&copy).is_ok());
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(std::fs::write(&copy, "another session's").is_ok());
    assert!(matches!(desktop.core.undo(), EditResult::Applied { .. }));
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    desktop.close();
    assert_eq!(
        std::fs::read_to_string(&copy).ok().as_deref(),
        Some("another session's")
    );
    let _ = std::fs::remove_dir_all(&directory);
}
