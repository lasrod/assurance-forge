//! The case saved, a file changed meanwhile, and the window held while it is not.

use crate::tests::{change, review_change, scratch, strict};
use crate::window::{CloseHold, close_wants_asking};
use crate::{Args, Desktop, off_main};
use af_api::contract::{SaveResult, WriteResult};
use std::path::Path;
use std::sync::Mutex;

/// File ▸ Save of the document as it is now, to `path`.
pub(crate) fn save(desktop: &mut Desktop, path: &Path) -> SaveResult {
    let revision = desktop.core.revision();
    desktop.save_to(path, revision, false)
}

#[test]
fn save_writes_the_file_it_was_opened_from_and_it_reads_back() {
    let (directory, copy) = scratch("save");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    assert_eq!(desktop.save_path(), Some(copy.as_path()));
    change(&mut desktop);
    assert!(desktop.is_modified());

    let saved = save(&mut desktop, &copy);
    assert!(
        matches!(saved, SaveResult::Saved { ref name, .. } if name == "case.sacm.xmi"),
        "{saved:?}"
    );
    assert!(!desktop.is_modified());
    let on_disk = std::fs::read(&copy).unwrap_or_default();
    let WriteResult::Written { xmi, .. } = desktop.core.write() else {
        panic!("not written");
    };
    assert_eq!(on_disk, xmi.as_bytes(), "the file is what the core wrote");
    assert!(strict(&on_disk).is_some());
    // No temporary file is left beside it.
    let left: Vec<_> = std::fs::read_dir(&directory)
        .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
        .unwrap_or_default();
    assert_eq!(left, ["case.sacm.xmi"]);

    // Saved again with no change between: the file Save writes is still
    // the one it last wrote, with what it wrote.
    change(&mut desktop);
    assert!(matches!(
        save(&mut desktop, &copy),
        SaveResult::Saved { .. }
    ));

    // A file gone from disk since has nothing to lose: Save writes it again.
    change(&mut desktop);
    assert!(std::fs::remove_file(&copy).is_ok());
    assert!(matches!(
        save(&mut desktop, &copy),
        SaveResult::Saved { .. }
    ));
    assert!(strict(&std::fs::read(&copy).unwrap_or_default()).is_some());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_save_asked_for_before_the_document_changed_is_not_made() {
    let (directory, copy) = scratch("stale");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let before = std::fs::read(&copy).unwrap_or_default();
    change(&mut desktop);
    let asked = desktop.core.revision();
    // While the save dialog was open, the document changed, or another
    // file was opened: what would be written is not what was asked for.
    change(&mut desktop);
    assert_eq!(
        desktop.save_to(&copy, asked, true),
        SaveResult::Refused {
            code: "AF-SAVE-006".to_owned(),
            document: None
        }
    );
    assert_eq!(std::fs::read(&copy).unwrap_or_default(), before);
    assert!(desktop.is_modified());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_file_changed_on_disk_since_it_was_opened_is_not_overwritten() {
    let (directory, copy) = scratch("changed");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    change(&mut desktop);
    // Another program writes the file meanwhile.
    let theirs = b"<changed by another program/>";
    assert!(std::fs::write(&copy, theirs).is_ok());

    assert_eq!(
        save(&mut desktop, &copy),
        SaveResult::Refused {
            code: "AF-SAVE-004".to_owned(),
            document: None
        }
    );
    assert_eq!(std::fs::read(&copy).unwrap_or_default(), theirs);
    assert!(desktop.is_modified(), "nothing was saved");

    // Save As… to another file still saves, and Save then writes there.
    let other = directory.join("other.sacm.xmi");
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&other, revision, true),
        SaveResult::Saved { ref name, .. } if name == "other.sacm.xmi"
    ));
    assert_eq!(desktop.save_path(), Some(other.as_path()));
    assert_eq!(desktop.recent_files()[0].name, "other.sacm.xmi");
    assert_eq!(std::fs::read(&copy).unwrap_or_default(), theirs);

    // Save As… to the changed file itself: the save dialog asked before
    // replacing it, so it is replaced.
    change(&mut desktop);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&copy, revision, true),
        SaveResult::Saved { .. }
    ));
    assert!(strict(&std::fs::read(&copy).unwrap_or_default()).is_some());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_change_on_disk_of_the_same_length_is_seen_and_a_file_touched_is_not_changed() {
    let (directory, copy) = scratch("same-length");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let ours = std::fs::read(&copy).unwrap_or_default();

    // Rewritten with what it held: not a change, and Save writes.
    assert!(std::fs::write(&copy, &ours).is_ok());
    change(&mut desktop);
    assert!(matches!(
        save(&mut desktop, &copy),
        SaveResult::Saved { .. }
    ));

    // One byte changed, the length the same, straight after the save:
    // the time on disk may not tell it, what it holds does.
    let mut theirs = std::fs::read(&copy).unwrap_or_default();
    let last = theirs.len() - 1;
    theirs[last] = if theirs[last] == b' ' { b'\n' } else { b' ' };
    assert!(std::fs::write(&copy, &theirs).is_ok());
    change(&mut desktop);
    assert_eq!(
        save(&mut desktop, &copy),
        SaveResult::Refused {
            code: "AF-SAVE-004".to_owned(),
            document: None
        }
    );
    assert_eq!(std::fs::read(&copy).unwrap_or_default(), theirs);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_read_only_file_is_not_written() {
    let (directory, copy) = scratch("read-only");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let before = std::fs::read(&copy).unwrap_or_default();
    let set_read_only = |read_only: bool| {
        let mut permissions = std::fs::metadata(&copy).map(|m| m.permissions());
        if let Ok(permissions) = &mut permissions {
            permissions.set_readonly(read_only);
            assert!(std::fs::set_permissions(&copy, permissions.clone()).is_ok());
        }
    };
    set_read_only(true);
    change(&mut desktop);
    let revision = desktop.core.revision();
    // Not by Save, and not by Save As… onto it either: the folder may be
    // writable, but the file is not.
    for chosen in [false, true] {
        assert_eq!(
            desktop.save_to(&copy, revision, chosen),
            SaveResult::Refused {
                code: "AF-SAVE-005".to_owned(),
                document: None
            }
        );
    }
    assert_eq!(std::fs::read(&copy).unwrap_or_default(), before);
    assert!(desktop.is_modified());
    set_read_only(false);
    let _ = std::fs::remove_dir_all(&directory);
}

#[cfg(unix)]
#[test]
fn a_save_through_a_link_writes_the_file_it_names_and_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt as _;
    let (directory, copy) = scratch("link");
    assert!(std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o640)).is_ok());
    let link = directory.join("link.sacm.xmi");
    assert!(std::os::unix::fs::symlink(&copy, &link).is_ok());
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&link).is_ok());
    change(&mut desktop);
    assert!(matches!(
        save(&mut desktop, &link),
        SaveResult::Saved { .. }
    ));
    let linked = std::fs::symlink_metadata(&link).map(|m| m.file_type().is_symlink());
    assert!(matches!(linked, Ok(true)), "the link is still a link");
    let WriteResult::Written { xmi, .. } = desktop.core.write() else {
        panic!("not written");
    };
    assert_eq!(std::fs::read(&copy).unwrap_or_default(), xmi.as_bytes());
    let mode = std::fs::metadata(&copy).map(|m| m.permissions().mode() & 0o777);
    assert!(matches!(mode, Ok(0o640)), "{mode:?}");
    let _ = std::fs::remove_dir_all(&directory);
}

/// The linked sample and the files it cites in `folder`, made if it is not
/// there: the case's path.
fn linked_case(folder: &Path) -> std::path::PathBuf {
    assert!(std::fs::create_dir_all(folder).is_ok(), "setup");
    for (from, to) in [
        ("linked-case.sacm.xmi", "linked-case.sacm.xmi"),
        ("linked-steering.sacm.xmi", "linked-steering.sacm.xmi"),
        ("linked-steering.sacm.xmi", "linked-absent.sacm.xmi"),
    ] {
        let from = crate::tests::testdata(&format!("sacm/{from}"));
        assert!(std::fs::copy(from, folder.join(to)).is_ok(), "setup");
    }
    folder.join("linked-case.sacm.xmi")
}

/// A link at `link` to the file `target`: false where Windows gives this
/// user no right to make one.
pub(crate) fn link_file(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(target, link).is_ok();
    // Not skipped in CI. Looked at as the test is compiled: the shells'
    // sources read no variable but the platform's (TM3).
    assert!(linked || option_env!("CI").is_none(), "a link");
    if !linked {
        eprintln!("no link could be made here: this test is skipped");
    }
    linked
}

/// #1795: the case is not saved through a link to a file in another folder,
/// where its references would name other files; the file itself may be
/// chosen, and so may a link beside the file it leads to, or a link by a case
/// with no reference.
#[test]
fn issue_1795_a_case_with_references_is_not_saved_through_a_link_to_another_folder() {
    let (directory, plain) = scratch("save-as-link");
    let case = linked_case(&directory.join("src"));
    let real = directory.join("real");
    assert!(std::fs::create_dir_all(&real).is_ok());
    let file = real.join("target.sacm.xmi");
    assert!(std::fs::write(&file, b"another case").is_ok());
    // One in a third folder, one in the case's own, and one beside the file.
    let links = directory.join("links");
    assert!(std::fs::create_dir_all(&links).is_ok());
    let there = links.join("link.sacm.xmi");
    let own = directory.join("src").join("link.sacm.xmi");
    let beside = real.join("link.sacm.xmi");
    if ![&there, &own, &beside]
        .iter()
        .all(|link| link_file(&file, link))
    {
        let _ = std::fs::remove_dir_all(&directory);
        return;
    }
    let leads_to_file = |link: &Path| {
        assert_eq!(std::fs::read_link(link).ok(), Some(file.clone()));
    };
    let mut desktop = crate::tests::opened(&case);
    let revision = desktop.core.revision();
    for link in [&there, &own] {
        assert_eq!(
            desktop.save_to(link, revision, true),
            SaveResult::Refused {
                code: "AF-SAVE-016".to_owned(),
                document: Some("linked-steering.sacm.xmi".to_owned()),
            }
        );
        assert_eq!(std::fs::read(&file).ok(), Some(b"another case".to_vec()));
        leads_to_file(link);
    }
    // Nor the first save of a dropped case (#1843).
    let bytes = std::fs::read(&case).unwrap_or_default();
    let (mut dropped, _) = Desktop::start(&crate::Args::default());
    let _ = dropped.open_unplaced(&bytes);
    let first = dropped.core.revision();
    assert!(matches!(
        dropped.save_to(&there, first, true),
        SaveResult::Refused { ref code, .. } if code == "AF-SAVE-016"
    ));
    assert_eq!(std::fs::read(&file).ok(), Some(b"another case".to_vec()));
    // Nor over a file that the dropped case's own name leads to there.
    let _ = dropped.open_unplaced_named(&bytes, Some("linked-steering.sacm.xmi".to_owned()));
    let first = dropped.core.revision();
    let named = real.join("linked-steering.sacm.xmi");
    assert!(link_file(&file, &named), "setup");
    assert!(matches!(
        dropped.save_to(&file, first, true),
        SaveResult::Refused { ref code, .. } if code == "AF-SAVE-010"
    ));
    assert_eq!(std::fs::read(&file).ok(), Some(b"another case".to_vec()));
    assert_eq!(desktop.save_path(), Some(case.as_path()));
    assert!(matches!(
        desktop.save_to(&beside, revision, true),
        SaveResult::Saved { .. }
    ));
    let written = std::fs::read_to_string(&file).unwrap_or_default();
    assert_eq!(
        af_api::href_documents(&written),
        [
            "../src/linked-steering.sacm.xmi",
            "../src/linked-absent.sacm.xmi"
        ]
    );
    let mut desktop = crate::tests::opened(&plain);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&there, revision, true),
        SaveResult::Saved { .. }
    ));
    leads_to_file(&there);
    // Nor one whose only reference is not read as a path: it names another
    // file from another folder too.
    let text = std::fs::read_to_string(&case).unwrap_or_default();
    let odd = text
        .replace("linked-steering.sacm.xmi", "a%3Ab.sacm")
        .replace("linked-absent.sacm.xmi", "a%3Ab.sacm");
    let unread = directory.join("src").join("unread.sacm.xmi");
    assert!(std::fs::write(&unread, odd).is_ok(), "setup");
    let mut desktop = crate::tests::opened(&unread);
    let revision = desktop.core.revision();
    assert_eq!(
        desktop.save_to(&own, revision, true),
        SaveResult::Refused {
            code: "AF-SAVE-016".to_owned(),
            document: Some("a%3Ab.sacm".to_owned()),
        }
    );
    // Opened through the link, a case is saved through it as before, one with
    // references too.
    for from in [&plain, &case] {
        assert!(std::fs::copy(from, &file).is_ok(), "setup");
        let mut desktop = crate::tests::opened(&there);
        change(&mut desktop);
        assert!(matches!(
            save(&mut desktop, &there),
            SaveResult::Saved { .. }
        ));
        leads_to_file(&there);
        let WriteResult::Written { xmi, .. } = desktop.core.write() else {
            panic!("not written");
        };
        assert_eq!(std::fs::read_to_string(&file).ok(), Some(xmi));
    }
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_close_is_held_for_the_page_until_the_page_stops_hearing_it() {
    let hold = CloseHold::default();
    assert!(!hold.hold(false), "nothing to lose: the window closes");
    // The page hears each close held, asks, and the user cancels.
    assert!(hold.hold(true));
    hold.heard();
    assert!(hold.hold(true));
    hold.heard();
    // The page has stopped: the close held last was not heard, so the
    // next one closes the window rather than leave it stuck open.
    assert!(hold.hold(true));
    assert!(!hold.hold(true));
    // A page that hears again holds again.
    hold.heard();
    assert!(hold.hold(true));
}

#[test]
fn a_close_with_an_edit_queued_and_the_lock_free_is_held_for_the_page() {
    // P4: the main thread has handed an edit to the commands' thread,
    // which is still busy with the command before it: the lock is free
    // and the case still saved, but the edit is on its way. Closed now,
    // the window must wait for the page, which asks once it is made.
    let (directory, copy) = scratch("queued-edit");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    let state = std::sync::Arc::new(Mutex::new(desktop));
    let (open, gate) = std::sync::mpsc::channel::<()>();
    let (done, made) = std::sync::mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let queue = off_main::Queue::start("test-commands", move |job: Box<dyn FnOnce() + Send>| {
        job();
    })
    .unwrap();
    // The command before: held until the test lets it go.
    queue
        .push(Box::new(move || {
            let _ = gate.lock().unwrap().recv();
        }))
        .ok()
        .unwrap();
    let editing = std::sync::Arc::clone(&state);
    queue
        .push(Box::new(move || {
            change(&mut editing.lock().unwrap());
            done.send(()).unwrap();
        }))
        .ok()
        .unwrap();
    {
        let now = state.try_lock().expect("the lock is free");
        assert!(!now.is_modified() && !now.is_review_modified());
    }
    assert!(close_wants_asking(&state));
    assert!(CloseHold::default().hold(close_wants_asking(&state)));
    // What the page then reads after the commands on their way: the
    // edit, to ask about.
    open.send(()).unwrap();
    made.recv_timeout(std::time::Duration::from_secs(20))
        .unwrap();
    assert!(state.lock().unwrap().is_modified());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn a_save_the_system_refuses_leaves_the_file_as_it_was() {
    let (directory, copy) = scratch("refused");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    change(&mut desktop);
    // A folder where the file would go: the rename over it fails.
    let blocked = directory.join("blocked.sacm.xmi");
    assert!(std::fs::create_dir_all(blocked.join("inside")).is_ok());
    let revision = desktop.core.revision();
    assert_eq!(
        desktop.save_to(&blocked, revision, true),
        SaveResult::Refused {
            code: "AF-SAVE-005".to_owned(),
            document: None
        }
    );
    assert!(blocked.join("inside").is_dir(), "what was there is there");
    assert!(desktop.is_modified());
    assert_eq!(desktop.save_path(), Some(copy.as_path()));
    let mut left: Vec<_> = std::fs::read_dir(&directory)
        .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
        .unwrap_or_default();
    left.sort();
    assert_eq!(
        left,
        ["blocked.sacm.xmi", "case.sacm.xmi"],
        "no temporary file"
    );
    let _ = std::fs::remove_dir_all(&directory);
}

/// Takes the user's leave to read the file at `path`, and gives it back:
/// its folder still lets it be replaced, as a save does. False where it can
/// be read all the same (an administrator's test run on Unix).
fn unreadable(path: &Path, denied: bool) -> bool {
    #[cfg(windows)]
    {
        // Everyone's right to read its data (*S-1-1-0), in any language.
        let rule: &[&str] = if denied {
            &["/deny", "*S-1-1-0:(RD)"]
        } else {
            &["/remove:d", "*S-1-1-0"]
        };
        let run = std::process::Command::new("icacls")
            .arg(path)
            .args(rule)
            .output();
        assert!(run.is_ok_and(|run| run.status.success()), "icacls");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = if denied { 0o200 } else { 0o600 };
        assert!(std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).is_ok());
    }
    std::fs::read(path).is_err()
}

const THEIRS: &[u8] = b"written by another program";

/// #1746: a file that is there and cannot be read may have been changed, and
/// a rename would replace it all the same: File ▸ Save refuses, for the case
/// and for its report, and the file chosen in the save dialog is replaced.
#[test]
fn issue_1746_a_file_that_cannot_be_read_is_not_overwritten_unasked() {
    let (directory, copy) = scratch("not-read");
    let report = directory.join("case.review.json");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    change(&mut desktop);
    review_change(&mut desktop);
    let (revision, shown) = (
        desktop.core.revision(),
        desktop.core.review_revision().unwrap_or_default(),
    );
    assert!(matches!(
        desktop.save_review_to(&report, revision, shown, 1.0, true),
        SaveResult::Saved { .. }
    ));
    review_change(&mut desktop);
    let shown = desktop.core.review_revision().unwrap_or_default();
    for file in [&copy, &report] {
        assert!(std::fs::write(file, THEIRS).is_ok());
        if !unreadable(file, true) {
            unreadable(file, false);
            let _ = std::fs::remove_dir_all(&directory);
            return;
        }
    }

    let refused = |code: &str| SaveResult::Refused {
        code: code.to_owned(),
        document: None,
    };
    let case_saved = desktop.save_to(&copy, revision, false);
    let report_saved = desktop.save_review_to(&report, revision, shown, 2.0, false);
    unreadable(&copy, false);
    unreadable(&report, false);
    assert_eq!(case_saved, refused("AF-SAVE-015"));
    assert_eq!(report_saved, refused("AF-REPORT-017"));
    assert_eq!(std::fs::read(&copy).ok().as_deref(), Some(THEIRS));
    assert_eq!(std::fs::read(&report).ok().as_deref(), Some(THEIRS));
    assert!(desktop.is_modified() && desktop.is_review_modified());

    // The way out: the same files, chosen in the dialog.
    unreadable(&copy, true);
    unreadable(&report, true);
    let report_saved = desktop.save_review_to(&report, revision, shown, 3.0, true);
    let case_saved = desktop.save_to(&copy, revision, true);
    unreadable(&copy, false);
    unreadable(&report, false);
    assert!(
        matches!(report_saved, SaveResult::Saved { .. }),
        "{report_saved:?}"
    );
    assert!(
        matches!(case_saved, SaveResult::Saved { .. }),
        "{case_saved:?}"
    );
    assert!(strict(&std::fs::read(&copy).unwrap_or_default()).is_some());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1746: held open by a program that lets it be replaced and not read, a
/// file may have been changed too; held for a moment, as by a virus scanner
/// or a sync client, it is read again and the save is made.
#[cfg(windows)]
#[test]
fn issue_1746_a_file_held_open_is_read_again_and_then_not_overwritten() {
    let (directory, copy) = scratch("held-open");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    change(&mut desktop);
    let before = std::fs::read(&copy).unwrap_or_default();
    let held = crate::tests::copies::held_open(&copy);
    assert_eq!(
        save(&mut desktop, &copy),
        SaveResult::Refused {
            code: "AF-SAVE-015".to_owned(),
            document: None
        }
    );
    drop(held);
    assert_eq!(std::fs::read(&copy).unwrap_or_default(), before);

    let held = crate::tests::copies::held_open(&copy);
    let let_go = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        drop(held);
    });
    let saved = save(&mut desktop, &copy);
    assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
    assert!(let_go.join().is_ok());
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1901: what another program puts at a chosen place during the save, while
/// the case is written out (`at` 0) or just before a new file is made (`at` 1),
/// is left as it is and said to have changed: at a free name and, while the case
/// is written out, over the file the dialog asked about; for the case and for
/// its review.
#[test]
fn issue_1901_a_file_put_at_a_chosen_place_during_the_save_is_kept() {
    const THEIRS: &[u8] = b"made by another program";
    let (directory, case) = scratch("save-as-made-since");
    let mut desktop = crate::tests::opened(&case);
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().unwrap_or_default();
    for (at, asked) in [(0, false), (1, false), (0, true)] {
        let new_case = directory.join(format!("new-{at}-{asked}.sacm.xmi"));
        let new_report = directory.join(format!("new-{at}-{asked}.review.json"));
        for (file, refused) in [(&new_case, "AF-SAVE-004"), (&new_report, "AF-REPORT-016")] {
            if asked {
                assert!(std::fs::write(file, b"what was there").is_ok());
            }
            let (written, mut looks) = (file.clone(), 0);
            crate::saving::between::between_tries(move |path| {
                if path == written {
                    if looks == at {
                        assert!(std::fs::write(path, THEIRS).is_ok());
                    }
                    looks += 1;
                }
            });
            let saved = if refused == "AF-SAVE-004" {
                desktop.save_to(file, revision, true)
            } else {
                desktop.save_review_to(file, revision, shown, 1.0, true)
            };
            crate::saving::between::between_tries(|_| ());
            assert!(
                matches!(saved, SaveResult::Refused { ref code, .. } if code == refused),
                "{at} {asked} {saved:?}"
            );
            assert_eq!(std::fs::read(file).ok().as_deref(), Some(THEIRS));
        }
        assert_eq!(desktop.save_path(), Some(case.as_path()));
        assert!(desktop.is_review_modified());
    }
    // Chosen again, now that it is there to be asked about, it is replaced.
    assert!(matches!(
        desktop.save_to(&directory.join("new-0-false.sacm.xmi"), revision, true),
        SaveResult::Saved { .. }
    ));
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1901: a case with relative references, opened through a link into another
/// folder, is said to be so, once; not one opened itself, through a link
/// beside it, or with no such reference.
#[test]
fn issue_1901_a_case_opened_through_a_link_into_another_folder_is_said_to_be() {
    let (directory, plain) = scratch("open-by-link");
    let case = linked_case(&directory.join("src"));
    let links = directory.join("links");
    assert!(std::fs::create_dir_all(&links).is_ok());
    let away = links.join("away.sacm.xmi");
    let beside = directory.join("src").join("beside.sacm.xmi");
    let unlinked = links.join("plain.sacm.xmi");
    if !(link_file(&case, &away) && link_file(&case, &beside) && link_file(&plain, &unlinked)) {
        let _ = std::fs::remove_dir_all(&directory);
        return;
    }
    let said = |desktop: &mut Desktop| {
        assert_eq!(desktop.recovery_found(), None);
        std::iter::from_fn(|| desktop.recovery_next()).collect::<Vec<_>>()
    };
    let warned = [af_api::contract::FoundRecovery::Unreadable {
        code: "AF-OPEN-007".to_owned(),
    }];
    let mut desktop = crate::tests::opened(&away);
    assert_eq!(said(&mut desktop), warned);
    // Named on the command line too.
    let (mut started, _) = Desktop::start(&Args {
        file: Some(away),
        smoke: false,
    });
    assert_eq!(said(&mut started), warned);
    for quiet in [&case, &beside, &unlinked] {
        assert!(desktop.open_path(quiet).is_ok());
        assert_eq!(said(&mut desktop), [], "{}", quiet.display());
    }
    let _ = std::fs::remove_dir_all(&directory);
}
