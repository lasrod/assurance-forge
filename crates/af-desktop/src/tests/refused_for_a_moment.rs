//! A replacement Windows refuses while something holds the file, as a virus
//! scanner does one just written (#1828): tried again for a short time, and
//! never over what another program wrote meanwhile. The refusals are the
//! system's own: the file is held open in a way that does not let it be
//! replaced, and let go of between two tries, not after a time.

use crate::saving::between::between_tries;
use crate::tests::copies::{all_in, keep};
use crate::tests::saving::save;
use crate::tests::{change, opened, review_change, scratch};
use crate::{Desktop, SavedThenReview};
use af_api::contract::{KeepResult, SaveResult};
use std::cell::Cell;
use std::fs::File;
use std::path::Path;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

/// Holds the file at `path` so that it can be read and written, not replaced.
fn held(path: &Path) -> Option<File> {
    use std::os::windows::fs::OpenOptionsExt as _;
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(3)
        .open(path);
    assert!(held.is_ok(), "setup");
    held.ok()
}

/// Holds the file at `path` until the second look at it, then does `then`.
/// How often it was looked at: more where a scanner holds it too.
fn held_for_two_looks(path: &Path, mut then: impl FnMut(&Path) + 'static) -> Rc<Cell<u32>> {
    let looks = Rc::new(Cell::new(0));
    let (mut holds, seen) = (held(path), Rc::clone(&looks));
    between_tries(move |path| {
        seen.set(seen.get() + 1);
        if seen.get() == 2 {
            drop(holds.take());
            then(path);
        }
    });
    looks
}

fn refused(code: &str) -> SaveResult {
    SaveResult::Refused {
        code: code.to_owned(),
        document: None,
    }
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("setup: {error}"))
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_save_refused_for_a_moment_is_made() {
    let (directory, file) = scratch("moment-saved");
    for chosen in [false, true] {
        let mut desktop = opened(&file);
        change(&mut desktop);
        let looks = held_for_two_looks(&file, |_| ());
        let revision = desktop.core.revision();
        let saved = desktop.save_to(&file, revision, chosen);
        assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
        assert!(looks.get() >= 2);
        assert!(!desktop.is_modified());
        let written = desktop.core.write();
        let af_api::contract::WriteResult::Written { xmi, .. } = written else {
            panic!("{written:?}");
        };
        assert_eq!(std::fs::read(&file).ok(), Some(xmi.into_bytes()));
    }
    assert_eq!(names(&directory), ["case.sacm.xmi"]);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_save_refused_to_the_end_is_said_and_leaves_the_file_as_it_was() {
    let (directory, file) = scratch("moment-refused");
    let before = std::fs::read(&file).ok();
    let mut desktop = opened(&file);
    change(&mut desktop);
    let holds = held(&file);
    let looks = Rc::new(Cell::new(0));
    let seen = Rc::clone(&looks);
    between_tries(move |_| seen.set(seen.get() + 1));
    assert_eq!(save(&mut desktop, &file), refused("AF-SAVE-005"));
    // More than the machine's pace: 2 s hold eleven pauses at the most.
    assert!((1..=11).contains(&looks.get()), "{}", looks.get());
    assert!(desktop.is_modified());
    drop(holds);
    assert_eq!(std::fs::read(&file).ok(), before);
    assert_eq!(names(&directory), ["case.sacm.xmi"], "no temporary file");
    let _ = std::fs::remove_dir_all(&directory);
}

/// What another program wrote while a save waited is never replaced: neither
/// by Save nor where the user chose the file, which held something else then.
#[test]
fn a_file_changed_between_two_tries_of_a_save_is_left_and_said() {
    let (directory, file) = scratch("moment-changed");
    let first = std::fs::read(&file).unwrap_or_default();
    for chosen in [false, true] {
        assert!(std::fs::write(&file, &first).is_ok());
        let mut desktop = opened(&file);
        change(&mut desktop);
        let looks = held_for_two_looks(&file, |path| {
            assert!(std::fs::write(path, b"theirs").is_ok());
        });
        let revision = desktop.core.revision();
        assert_eq!(
            desktop.save_to(&file, revision, chosen),
            refused("AF-SAVE-004")
        );
        assert!(looks.get() >= 2);
        assert_eq!(std::fs::read(&file).ok(), Some(b"theirs".to_vec()));
        assert!(desktop.is_modified());
    }
    assert_eq!(names(&directory), ["case.sacm.xmi"]);
    let _ = std::fs::remove_dir_all(&directory);
}

/// The review's report as the case, the two of one Save sharing its time.
#[test]
fn a_report_refused_for_a_moment_is_made_and_one_changed_meanwhile_left() {
    let (directory, file) = scratch("moment-report");
    let report = directory.join("case.review.json");
    let mut desktop = opened(&file);
    for changed in [false, true] {
        review_change(&mut desktop);
        let save = |desktop: &mut Desktop| {
            let (revision, review) = (desktop.core.revision(), desktop.core.review_revision());
            match desktop.save_with_review(&file, revision, false, review) {
                SavedThenReview::Done(SaveResult::Saved {
                    review: Some(review),
                    ..
                }) => *review,
                other => panic!("{other:?}"),
            }
        };
        assert!(matches!(save(&mut desktop), SaveResult::Saved { .. }));
        review_change(&mut desktop);
        let looks = held_for_two_looks(&report, move |path| {
            if changed {
                assert!(std::fs::write(path, b"theirs").is_ok());
            }
        });
        let saved = save(&mut desktop);
        assert!(looks.get() >= 2);
        assert_eq!(desktop.save_waits, None, "the next save has its own time");
        if changed {
            assert_eq!(saved, refused("AF-REPORT-016"));
            assert_eq!(std::fs::read(&report).ok(), Some(b"theirs".to_vec()));
        } else {
            assert!(matches!(saved, SaveResult::Saved { .. }));
        }
    }
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_keep_refused_for_a_moment_is_made_and_a_copy_changed_meanwhile_left() {
    let (directory, file) = scratch("moment-kept");
    let folder = directory.join("case.sacm.xmi.af");
    let copy = folder.join("recovery.json");
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    change(&mut desktop);
    let before = all_in(&folder);
    let looks = held_for_two_looks(&copy, |_| ());
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(looks.get() >= 2);
    assert_ne!(all_in(&folder), before);
    // Another's by the second look: left, and the next keep is beside it,
    // which the one after says.
    change(&mut desktop);
    held_for_two_looks(&copy, |path| {
        assert!(std::fs::write(path, b"theirs").is_ok());
    });
    let not_kept = KeepResult::Refused {
        code: "AF-RECOVER-004".to_owned(),
    };
    assert_eq!(keep(&mut desktop), not_kept);
    assert_eq!(std::fs::read(&copy).ok(), Some(b"theirs".to_vec()));
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert_eq!(keep(&mut desktop), KeepResult::SetAside);
    assert_eq!(std::fs::read(&copy).ok(), Some(b"theirs".to_vec()));
    // Refused to the end: what was kept before is there still.
    let own = all_in(&folder)
        .into_keys()
        .find(|name| name.starts_with("recovery.earlier-"));
    let holds = own.as_ref().and_then(|own| held(&folder.join(own)));
    between_tries(|_| ());
    change(&mut desktop);
    let before = all_in(&folder);
    assert_eq!(keep(&mut desktop), not_kept);
    assert_eq!(all_in(&folder), before);
    drop(holds);
    let _ = std::fs::remove_dir_all(&directory);
}

/// With the time the application ships with, and not that of the other tests:
/// held to the end, as a keep made within it could meet a scanner here.
#[test]
fn a_keep_refused_for_as_long_as_the_application_waits_is_said() {
    let (directory, file) = scratch("moment-shipped");
    let copy = directory.join("case.sacm.xmi.af").join("recovery.json");
    let mut desktop = opened(&file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    change(&mut desktop);
    let before = std::fs::read(&copy).ok();
    crate::saving::between::keep_as_shipped();
    let holds = held(&copy);
    let looks = Rc::new(Cell::new(0));
    let seen = Rc::clone(&looks);
    between_tries(move |_| seen.set(seen.get() + 1));
    assert_eq!(
        keep(&mut desktop),
        KeepResult::Refused {
            code: "AF-RECOVER-004".to_owned()
        }
    );
    // 0.3 s hold the pauses of 20, 40, 80 and 160 ms, and 2 s hold more.
    assert!((1..=4).contains(&looks.get()), "{}", looks.get());
    drop(holds);
    assert_eq!(std::fs::read(&copy).ok(), before);
    let _ = std::fs::remove_dir_all(&directory);
}

/// The case is the save's until it is answered: no other save, keep or close
/// writes or removes anything between two tries, as each takes the lock.
#[test]
fn no_other_call_runs_between_two_tries_of_a_save() {
    let (directory, file) = scratch("moment-alone");
    let mut desktop = opened(&file);
    change(&mut desktop);
    let state = Arc::new(Mutex::new(desktop));
    let other = Arc::clone(&state);
    let looks = held_for_two_looks(&file, move |_| assert!(other.try_lock().is_err()));
    let saved = state.lock().map(|mut desktop| save(&mut desktop, &file));
    assert!(matches!(saved, Ok(SaveResult::Saved { .. })));
    assert!(looks.get() >= 2);
    between_tries(|_| ());
    let _ = std::fs::remove_dir_all(&directory);
}
