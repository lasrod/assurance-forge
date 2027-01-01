//! The recovery copy: kept, offered, restored, set aside and let go.

use crate::saving::SavedThenReview;
use crate::tests::saving::save;
use crate::tests::{change, opened, review_change, save_both, scratch, testdata};
use crate::{Args, Desktop, recovery};
use af_api::contract::{EditResult, FoundRecovery, KeepResult, SaveResult, WriteResult};
use af_files::write_whole;
use std::path::Path;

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

/// Its path is another in words and the copy is the same file: an unsaved
/// review keeps it, and saving the review takes it (#1871).
#[test]
fn a_save_under_another_spelling_leaves_no_copy_once_the_review_is_saved() {
    let (directory, file) = scratch("recovery-respelled");
    let folder = directory.join("case.sacm.xmi.af");
    let mut desktop = opened(&file);
    change(&mut desktop);
    review_change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(std::fs::create_dir(directory.join("src")).is_ok());
    let alias = directory.join("src/../case.sacm.xmi");
    assert!(matches!(
        save_both(&mut desktop, &alias, true),
        SavedThenReview::Done(SaveResult::Saved { .. })
    ));
    assert!(!desktop.is_modified() && !desktop.is_review_modified());
    desktop.close();
    assert!(!folder.join("recovery.json").exists(), "nothing is unsaved");
    let mut desktop = opened(&file);
    assert_eq!(desktop.recovery_found(), None);
    desktop.close();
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
    // With the review not saved too: its copy is kept beside the other
    // file's own at once (#1828), and the one beside the file before goes.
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
    assert!(!directory.join("case.sacm.xmi.af").exists());
    let folder = directory.join("other.sacm.xmi.af");
    assert_eq!(earlier_copies(&folder).len(), 1);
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
    assert_eq!(earlier_copies(&folder).len(), 0, "the review was answered");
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
    let then = desktop.save_with_review(&other, revision, true, shown);
    assert!(
        matches!(
            then,
            SavedThenReview::Done(SaveResult::Saved {
                review: Some(_),
                ..
            })
        ),
        "{then:?}"
    );
    assert!(directory.join("other.review.json").is_file());
    assert!(!desktop.is_modified() && !desktop.is_review_modified());
    // The other file's own unsaved work stays, through the review's
    // save, Save Review again, a keep with nothing to keep, and close.
    assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().unwrap_or_default();
    let report = directory.join("other.review.json");
    let saved = desktop.save_review_to(&report, revision, shown, 1.0, false);
    assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    // Saved on to a third file with the review unsaved, and closed.
    change(&mut desktop);
    review_change(&mut desktop);
    let third = directory.join("third.sacm.xmi");
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision();
    let then = desktop.save_with_review(&third, revision, true, shown);
    assert!(
        matches!(then, SavedThenReview::Done(SaveResult::Saved { .. })),
        "{then:?}"
    );
    desktop.close();
    assert_eq!(std::fs::read(&theirs).unwrap_or_default(), before);
    let _ = std::fs::remove_dir_all(&directory);
}

/// The copies in `folder` under a time, with what each holds.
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
                        && !is_lock(entry)
                })
                .map(|entry| std::fs::read(entry.path()).unwrap_or_default())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_keep_after_save_as_over_another_files_copy_leaves_that_copy() {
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
    // The next change, kept by the page's timer a second later: beside the
    // other session's unsaved work, which the status says (#1062, #1828).
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    let ours = earlier_copies(&folder);
    assert_eq!(ours.len(), 1);
    assert!(std::fs::read(&theirs).unwrap_or_default() == before);
    // Kept again over itself, and removed once all is saved.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert_eq!(earlier_copies(&folder).len(), 1);
    assert!(earlier_copies(&folder) != ours);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, false),
        SaveResult::Saved { .. }
    ));
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(earlier_copies(&folder).is_empty());
    assert!(std::fs::read(&theirs).unwrap_or_default() == before);
    // Said once for this file, though a copy is kept anew.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

/// Edits the file at `path` `changes` times and keeps a copy, ends
/// without a close, and gives the copy the name of one kept at `time`
/// beside another's (#1828). Answers what the copy holds.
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
    // The session's now where it is, as a restored copy is: written over
    // by the next keep, and gone with a save.
    let aside = folder.join("recovery.earlier-100.json");
    let restored = std::fs::read(&aside).unwrap_or_default();
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(std::fs::read(&aside).unwrap_or_default() != restored);
    assert!(!folder.join("recovery.json").exists());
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
    // which is made beside it (#1828), no save, no discard, no close.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let folder = directory.join("case.sacm.xmi.af");
    assert_eq!(earlier_copies(&folder).len(), 1);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&file, revision, false),
        SaveResult::Saved { .. }
    ));
    // Saved: its own goes, and the copy held is not removed.
    assert!(earlier_copies(&folder).is_empty());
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

/// A copy the core refuses, held so that it cannot be moved, is not said to
/// have been set aside, and this session is kept beside it (#1748, #1828).
#[cfg(windows)]
#[test]
fn an_unreadable_copy_that_cannot_be_moved_is_left_and_the_session_kept() {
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
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    assert_eq!(earlier_copies(&folder).len(), 1);
    drop(held);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert_eq!(std::fs::read(&copy).unwrap_or_default(), b"no copy");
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

/// The copy a save itself keeps beside another's is told by the page's next
/// keep, and only beside the file it is of (I5).
#[test]
fn another_copy_beside_the_file_saved_to_is_said_by_the_next_keep_there() {
    for moves in [false, true] {
        let (directory, file) = scratch("recovery-other-unsaid");
        let other = directory.join("other.sacm.xmi");
        let third = directory.join("third.sacm.xmi");
        assert!(std::fs::copy(&file, &other).is_ok());
        crash_after_a_change(&other);
        let mut desktop = opened(&file);
        review_change(&mut desktop);
        let mut save_over = |path: &Path| {
            let revision = desktop.core.revision();
            let stale = desktop.core.review_revision().map(|now| now + 1);
            assert!(matches!(
                desktop.save_with_review(path, revision, true, stale),
                SavedThenReview::Done(SaveResult::Saved { .. })
            ));
        };
        save_over(&other);
        if moves {
            save_over(&third);
        }
        assert!(desktop.is_review_modified());
        let said = keep(&mut desktop);
        if moves {
            assert_eq!(said, KeepResult::Kept);
        } else {
            assert_eq!(said, KeepResult::SetAside);
        }
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert_eq!(
            all_in(&directory.join("other.sacm.xmi.af")).len(),
            2 - usize::from(moves)
        );
        let _ = std::fs::remove_dir_all(&directory);
    }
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
        recovery::keep_new(
            &af_files::paths::System,
            &file,
            b"{\"format\":\"assurance-forge-recovery\",\"version\":9}",
            0,
            |_| true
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
            // Another session's, of other changes, once this one's lock is
            // lost, as a network drive's is while the computer sleeps.
            desktop.locks.clear();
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
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    drop(held);
    desktop.close();
    assert_eq!(
        std::fs::read_to_string(&copy).ok().as_deref(),
        Some("another session's")
    );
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

fn is_lock(entry: &std::fs::DirEntry) -> bool {
    entry.file_name().to_string_lossy().ends_with(".lock")
}

/// The files in `folder` but for the locks of windows at work, by name, with
/// what each holds.
pub(crate) fn all_in(folder: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| !is_lock(entry))
                .map(|entry| {
                    (
                        entry.file_name().to_string_lossy().into_owned(),
                        std::fs::read(entry.path()).unwrap_or_default(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// #1828: two windows on one case keep a copy each. Neither writes over the
/// other's or removes it, and what both leave as they crash is offered, one
/// after another, when the file is opened again.
#[test]
fn issue_1828_two_windows_on_one_case_keep_a_copy_each() {
    let (directory, file) = scratch("recovery-two-windows");
    let folder = directory.join("case.sacm.xmi.af");
    let mut first = opened(&file);
    let mut second = opened(&file);
    change(&mut first);
    assert_eq!(keep(&mut first), KeepResult::Kept);
    let of_first = all_in(&folder);
    for _ in 0..2 {
        change(&mut second);
    }
    assert_eq!(keep(&mut second), KeepResult::SetAside, "said once");
    change(&mut second);
    assert_eq!(keep(&mut second), KeepResult::Kept);
    let both = all_in(&folder);
    assert_eq!(both.len(), 2);
    assert_eq!(both.get("recovery.json"), of_first.get("recovery.json"));
    // Each goes on writing over its own.
    for _ in 0..4 {
        change(&mut first);
    }
    assert_eq!(keep(&mut first), KeepResult::Kept);
    let now = all_in(&folder);
    assert_eq!(now.len(), 2);
    let changed: Vec<_> = both
        .keys()
        .filter(|name| now[*name] != both[*name])
        .collect();
    assert_eq!(changed, ["recovery.json"]);
    let edits = [held(&mut first), held(&mut second)];
    // Both crash: each copy is offered, and each goes only when discarded.
    drop((first, second));
    let mut offered = Vec::new();
    for discarded in 0..2 {
        let mut desktop = opened(&file);
        let found = desktop.recovery_found().or_else(|| desktop.recovery_next());
        assert!(matches!(found, Some(FoundRecovery::Found { .. })));
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        offered.push(held(&mut desktop));
        drop(desktop);
        assert_eq!(all_in(&folder).len(), 2 - discarded, "restored, kept still");
        let mut desktop = opened(&file);
        assert!(
            desktop
                .recovery_found()
                .or_else(|| desktop.recovery_next())
                .is_some()
        );
        assert!(desktop.discard_recovery().is_ok());
        drop(desktop);
    }
    assert_eq!(offered, edits);
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1828, I5: of the copies two windows left, one opening offers the second
/// once the first is discarded; and once the first is restored it offers no
/// other, which stays for the next.
#[test]
fn issue_1828_one_opening_offers_the_second_copy_after_the_first_is_discarded() {
    for discards in [true, false] {
        let (directory, file) = scratch("recovery-two-in-one-opening");
        let folder = directory.join("case.sacm.xmi.af");
        let mut windows = [opened(&file), opened(&file)];
        for (window, changes) in windows.iter_mut().zip([1, 2]) {
            for _ in 0..changes {
                change(window);
            }
            keep(window);
        }
        let edits = windows.each_mut().map(held);
        drop(windows);
        let both = all_in(&folder);
        assert_eq!(both.len(), 2);
        let mut desktop = opened(&file);
        assert!(matches!(
            desktop.recovery_found(),
            Some(FoundRecovery::Found { .. })
        ));
        assert_eq!(desktop.recovery_next(), None, "the first is undecided");
        if discards {
            assert!(desktop.discard_recovery().is_ok());
            assert!(matches!(
                desktop.recovery_next(),
                Some(FoundRecovery::Found { .. })
            ));
        }
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(held(&mut desktop), edits[usize::from(discards)]);
        assert_eq!(desktop.recovery_next(), None);
        drop(desktop);
        let left = all_in(&folder);
        assert_eq!(left.len(), if discards { 1 } else { 2 });
        assert!(left.iter().all(|(name, copy)| both.get(name) == Some(copy)));
        let _ = std::fs::remove_dir_all(&directory);
    }
}

/// #1828: a window whose copy another has restored and written over since
/// keeps the next beside it: what it finds there is not what it wrote.
#[test]
fn issue_1828_a_copy_another_window_restored_and_kept_is_not_written_over() {
    let (directory, file) = scratch("recovery-restored-by-another");
    let folder = directory.join("case.sacm.xmi.af");
    let mut first = opened(&file);
    change(&mut first);
    assert_eq!(keep(&mut first), KeepResult::Kept);
    // Its lock is lost, as a network drive's is while the computer sleeps.
    first.locks.clear();
    let mut second = opened(&file);
    assert!(second.recovery_found().is_some());
    assert!(matches!(
        second.restore_recovery(),
        EditResult::Applied { .. }
    ));
    for _ in 0..2 {
        change(&mut second);
    }
    keep(&mut second);
    let of_second = all_in(&folder);
    change(&mut first);
    keep(&mut first);
    let both = all_in(&folder);
    assert_eq!(both.len(), of_second.len() + 1);
    assert!(
        of_second
            .iter()
            .all(|(name, copy)| both.get(name) == Some(copy))
    );
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1828: another copy is said to be there only while one is. This session's
/// is beside the file's own name still, restored there, and is alone.
#[test]
fn issue_1828_no_other_copy_is_said_where_there_is_none() {
    let (directory, file) = scratch("recovery-no-other");
    let folder = directory.join("case.sacm.xmi.af");
    crash_after_a_change(&file);
    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    // Not this session's any more, and gone by the time it keeps one.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Skipped);
    let mut other = opened(&file);
    assert!(desktop.discard_recovery().is_ok());
    crash_after_a_change(&file);
    let revision = desktop.core.revision();
    assert_eq!(desktop.keep_copy(revision), KeepResult::Kept);
    assert_eq!(all_in(&folder).len(), 2);
    assert!(std::fs::remove_file(folder.join("recovery.json")).is_ok());
    assert_eq!(keep(&mut desktop), KeepResult::Kept, "no other is there");
    // Once one is, it is said, once.
    change(&mut other);
    crash_after_a_change(&file);
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1828: a save, an undo and a close of one window remove its copy alone,
/// whichever of the two has the file's own name.
#[test]
fn issue_1828_each_window_removes_its_own_copy_alone() {
    for by in 0..2 {
        for how in ["save", "undo", "close"] {
            let (directory, file) = scratch("recovery-two-windows-end");
            let folder = directory.join("case.sacm.xmi.af");
            let mut windows = [opened(&file), opened(&file)];
            for (window, changes) in windows.iter_mut().zip([1, 2]) {
                for _ in 0..changes {
                    change(window);
                }
                assert!(matches!(
                    keep(window),
                    KeepResult::Kept | KeepResult::SetAside
                ));
            }
            let before = all_in(&folder);
            assert_eq!(before.len(), 2);
            let window = &mut windows[by];
            match how {
                "save" => {
                    assert!(matches!(save(window, &file), SaveResult::Saved { .. }));
                }
                "undo" => {
                    while matches!(window.core.undo(), EditResult::Applied { .. }) {}
                    assert_eq!(keep(window), KeepResult::Removed);
                }
                _ => window.close(),
            }
            let after = all_in(&folder);
            assert_eq!(after.len(), 1, "{how} by {by}");
            for (name, copy) in &after {
                assert_eq!(before.get(name), Some(copy));
                assert_eq!(name == "recovery.json", by == 1);
            }
            let _ = std::fs::remove_dir_all(&directory);
        }
    }
}

/// #1828, as the issue has it: the copy a window left as it crashed is not
/// written over by the one still open.
#[test]
fn issue_1828_a_window_open_still_leaves_the_copy_of_one_that_crashed() {
    let (directory, file) = scratch("recovery-window-crashed");
    let folder = directory.join("case.sacm.xmi.af");
    let mut desktop = opened(&file);
    let theirs = crash_after_a_change(&file);
    let before = all_in(&folder);
    for _ in 0..2 {
        change(&mut desktop);
        assert!(matches!(
            keep(&mut desktop),
            KeepResult::Kept | KeepResult::SetAside
        ));
    }
    assert_eq!(
        all_in(&folder).get("recovery.json"),
        before.get("recovery.json")
    );
    // Saved, its own goes, and the other is offered as the file opens next.
    assert!(matches!(
        save(&mut desktop, &file),
        SaveResult::Saved { .. }
    ));
    assert_eq!(all_in(&folder), before);
    desktop.close();
    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(held(&mut desktop), theirs);
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1828: this session's own copy, held so that it cannot be read, is not
/// known to be its own: the next is kept beside it, and it goes once it can.
#[cfg(windows)]
#[test]
fn issue_1828_an_own_copy_not_read_goes_once_it_can_be() {
    let (directory, file) = scratch("recovery-own-not-read-now");
    let folder = directory.join("case.sacm.xmi.af");
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    let held = held_open(&folder.join("recovery.json"));
    change(&mut desktop);
    assert_eq!(
        keep(&mut desktop),
        KeepResult::Kept,
        "its own is no other's"
    );
    drop(held);
    assert_eq!(all_in(&folder).len(), 2);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert_eq!(all_in(&folder).len(), 1);
    desktop.close();
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1783: a copy that this version cannot read, the file's own or one beside
/// it, is told and set aside, and goes when the user discards it and not
/// before: the one told last, and no other.
#[test]
fn issue_1783_a_copy_not_read_goes_only_when_it_is_discarded() {
    let (directory, file) = scratch("recovery-unread-discard");
    let folder = directory.join("case.sacm.xmi.af");
    let later = |version: u32| {
        format!("{{\"format\":\"assurance-forge-recovery\",\"version\":{version}}}").into_bytes()
    };
    set_aside_after(&file, 1, 100);
    assert!(recovery::keep_new(&af_files::paths::System, &file, &later(98), 0, |_| true).is_ok());
    assert!(recovery::keep_new(&af_files::paths::System, &file, &later(99), 200, |_| true).is_ok());
    let unread = |desktop: &mut Desktop, first: bool| {
        let said = if first {
            desktop.recovery_found()
        } else {
            desktop.recovery_next()
        };
        assert!(
            matches!(said, Some(FoundRecovery::Unreadable { ref code }) if code == "AF-RECOVER-002"),
            "{said:?}"
        );
    };
    let holds = |copy: &[u8]| all_in(&folder).values().any(|there| there == copy);

    let mut desktop = opened(&file);
    unread(&mut desktop, true);
    // Kept, and the next asked for: a Discard then is of that one.
    unread(&mut desktop, false);
    assert!(desktop.discard_recovery().is_ok());
    assert!(holds(&later(98)) && !holds(&later(99)));
    assert!(desktop.discard_recovery().is_ok());
    assert_eq!(all_in(&folder).len(), 2, "one Discard, one copy");
    // Answered, none of them is discarded with the one offered after them.
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Found { .. })
    ));
    assert!(desktop.discard_recovery().is_ok());
    assert_eq!(all_in(&folder).len(), 1);
    assert!(holds(&later(98)));
    // Nor by a keep, a save or a close.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(matches!(
        save(&mut desktop, &file),
        SaveResult::Saved { .. }
    ));
    desktop.close();
    assert!(holds(&later(98)));

    // The file's own, discarded at once; one larger than is read, too.
    assert!(recovery::keep_new(&af_files::paths::System, &file, &later(97), 0, |_| true).is_ok());
    let mut desktop = opened(&file);
    unread(&mut desktop, true);
    assert!(desktop.discard_recovery().is_ok());
    assert!(!holds(&later(97)) && holds(&later(98)));
    desktop.close();
    assert!(recovery::keep_new(&af_files::paths::System, &file, b"{}", 0, |_| true).is_ok());
    let large = std::fs::OpenOptions::new()
        .write(true)
        .open(folder.join("recovery.json"))
        .and_then(|copy| copy.set_len(af_api::RECOVERY_BYTES_MAX + 1));
    assert!(large.is_ok());
    let mut desktop = opened(&file);
    assert!(
        matches!(desktop.recovery_found(), Some(FoundRecovery::Unreadable { code }) if code == "AF-RECOVER-005")
    );
    assert!(desktop.discard_recovery().is_ok());
    assert_eq!(all_in(&folder).len(), 1);
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1783: one kept, and the next one offered, a Discard is of that one.
#[test]
fn issue_1783_a_copy_not_read_and_kept_stays_when_the_next_is_discarded() {
    let (directory, file) = scratch("recovery-unread-kept");
    let folder = directory.join("case.sacm.xmi.af");
    set_aside_after(&file, 1, 100);
    assert!(recovery::keep_new(&af_files::paths::System, &file, b"no copy", 0, |_| true).is_ok());
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_found(),
        Some(FoundRecovery::Unreadable { .. })
    ));
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Found { .. })
    ));
    assert!(desktop.discard_recovery().is_ok());
    let left: Vec<_> = all_in(&folder).into_values().collect();
    assert_eq!(left, [b"no copy"]);
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1783: one whose Discard failed is not written over with new work, which
/// nothing would look for under its name.
#[cfg(windows)]
#[test]
fn issue_1783_new_work_is_not_kept_where_a_copy_not_read_is_left() {
    let (directory, file) = scratch("recovery-unread-not-reused");
    let folder = directory.join("case.sacm.xmi.af");
    assert!(recovery::keep_new(&af_files::paths::System, &file, b"no copy", 0, |_| true).is_ok());
    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    let name = all_in(&folder).into_keys().next().unwrap_or_default();
    let held = held_from_removal(&folder.join(&name));
    assert!(desktop.discard_recovery().is_err());
    drop(held);
    change(&mut desktop);
    // A save's own keep, which tries no removal again first.
    let revision = desktop.core.revision();
    assert_eq!(desktop.keep_copy(revision), KeepResult::Kept);
    assert_eq!(
        all_in(&folder).get(&name).map(Vec::as_slice),
        Some(&b"no copy"[..])
    );
    drop(desktop);
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_found(),
        Some(FoundRecovery::Found { .. })
    ));
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1783: one that could not be deleted is said, by the answer to Discard,
/// and goes with a later keep.
#[cfg(windows)]
#[test]
fn issue_1783_a_copy_not_read_whose_discard_fails_says_so() {
    let (directory, file) = scratch("recovery-unread-discard-fails");
    let folder = directory.join("case.sacm.xmi.af");
    assert!(recovery::keep_new(&af_files::paths::System, &file, b"no copy", 0, |_| true).is_ok());
    let mut desktop = opened(&file);
    assert!(desktop.recovery_found().is_some());
    let name = all_in(&folder).into_keys().next().unwrap_or_default();
    let held = held_from_removal(&folder.join(name));
    assert!(desktop.discard_recovery().is_err());
    drop(held);
    assert_eq!(keep(&mut desktop), KeepResult::Removed);
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}
