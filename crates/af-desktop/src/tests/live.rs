//! Two windows on one case (#1828): the recovery copy of one still open is
//! neither offered to the other nor taken over by it, and one a crash left is.

use crate::tests::copies::{all_in, held, keep};
use crate::tests::saving::save;
use crate::tests::{change, opened, scratch};
use crate::{Desktop, recovery};
use af_api::contract::{EditResult, FoundRecovery, KeepResult, SaveResult};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn offered(desktop: &mut Desktop) -> Option<FoundRecovery> {
    desktop.recovery_found().or_else(|| desktop.recovery_next())
}

#[test]
fn issue_1828_the_copy_of_a_window_still_open_is_neither_offered_nor_removed() {
    for how in ["undo", "save", "close"] {
        let (directory, file) = scratch("live-window");
        let folder = directory.join("case.sacm.xmi.af");
        let mut first = opened(&file);
        change(&mut first);
        assert_eq!(keep(&mut first), KeepResult::Kept);
        let of_first = all_in(&folder);

        let mut second = opened(&file);
        assert_eq!(offered(&mut second), None, "{how}");
        assert_eq!(
            second.restore_recovery(),
            EditResult::Refused {
                code: "AF-RECOVER-001".to_owned()
            }
        );
        assert!(second.discard_recovery().is_ok());
        for _ in 0..2 {
            change(&mut second);
        }
        assert_eq!(keep(&mut second), KeepResult::SetAside);
        assert_eq!(all_in(&folder).len(), 2);
        match how {
            "undo" => {
                while matches!(second.core.undo(), EditResult::Applied { .. }) {}
                assert_eq!(keep(&mut second), KeepResult::Removed);
            }
            "save" => assert!(matches!(save(&mut second, &file), SaveResult::Saved { .. })),
            _ => second.close(),
        }
        assert_eq!(all_in(&folder), of_first, "{how}");

        // Once the first has ended without a close, its copy is offered.
        let edited = held(&mut first);
        drop(first);
        let mut third = opened(&file);
        assert!(matches!(
            offered(&mut third),
            Some(FoundRecovery::Found { .. })
        ));
        assert!(matches!(
            third.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(held(&mut third), edited);
        third.close();
        second.close();
        assert!(!folder.exists(), "{how}: nothing is left beside the file");
        let _ = std::fs::remove_dir_all(&directory);
    }
}

/// One offered in a window is that window's to answer: another opened
/// meanwhile is not asked about it, and it is offered again once it is left.
#[test]
fn issue_1828_a_copy_offered_in_one_window_is_not_offered_in_another() {
    let (directory, file) = scratch("live-offered");
    crate::tests::copies::crash_after_a_change(&file);
    let mut first = opened(&file);
    assert!(offered(&mut first).is_some());
    let mut second = opened(&file);
    assert_eq!(offered(&mut second), None);
    first.close();
    second.close();
    let mut third = opened(&file);
    assert!(offered(&mut third).is_some());
    drop(third);
    let _ = std::fs::remove_dir_all(&directory);
}

/// C10: a copy of the file's own that cannot be read just now hides none of
/// those beside it.
#[cfg(windows)]
#[test]
fn issue_1828_a_copy_beside_one_not_read_now_is_offered_all_the_same() {
    use std::os::windows::fs::OpenOptionsExt as _;
    let (directory, file) = scratch("live-unread-first");
    let folder = directory.join("case.sacm.xmi.af");
    let mut windows = [opened(&file), opened(&file)];
    for (window, changes) in windows.iter_mut().zip([1, 2]) {
        for _ in 0..changes {
            change(window);
        }
        keep(window);
    }
    let edited = held(&mut windows[1]);
    drop(windows);
    let kept = all_in(&folder);
    let shut = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(folder.join("recovery.json"))
        .unwrap_or_else(|error| panic!("setup: {error}"));
    let mut desktop = opened(&file);
    assert!(
        matches!(desktop.recovery_found(), Some(FoundRecovery::Unreadable { code }) if code == "AF-RECOVER-007")
    );
    assert!(matches!(
        desktop.recovery_next(),
        Some(FoundRecovery::Found { .. })
    ));
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(held(&mut desktop), edited);
    drop(shut);
    // Nothing of this session writes over the one not read, or removes it.
    change(&mut desktop);
    keep(&mut desktop);
    desktop.close();
    let left = all_in(&folder);
    assert_eq!(left.get("recovery.json"), kept.get("recovery.json"));
    assert_eq!(left.len(), 1);
    let _ = std::fs::remove_dir_all(&directory);
}

/// Where nothing tells whether a window is at work on a copy, it is offered,
/// and is taken over by none: restored, it stays, and is offered again until
/// it is discarded. A folder is where the lock would be here, as a system
/// without locks or a folder that cannot be written is.
#[test]
fn issue_1828_where_there_are_no_locks_a_copy_restored_is_left() {
    let (directory, file) = scratch("live-no-locks");
    let folder = directory.join("case.sacm.xmi.af");
    crate::tests::copies::crash_after_a_change(&file);
    assert!(std::fs::create_dir(folder.join("recovery.json.lock")).is_ok());
    let found = all_in(&folder);
    for _ in 0..2 {
        let mut desktop = opened(&file);
        assert!(offered(&mut desktop).is_some());
        assert!(matches!(
            desktop.restore_recovery(),
            EditResult::Applied { .. }
        ));
        assert_eq!(keep(&mut desktop), KeepResult::SetAside);
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert_eq!(all_in(&folder).len(), 2);
        desktop.close();
        assert_eq!(all_in(&folder), found);
    }
    let mut desktop = opened(&file);
    assert!(offered(&mut desktop).is_some());
    assert!(desktop.discard_recovery().is_ok());
    assert!(all_in(&folder).is_empty());
    // One is kept, written over and removed there as it was without locks.
    for _ in 0..2 {
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        assert_eq!(all_in(&folder).len(), 1);
    }
    desktop.close();
    assert!(all_in(&folder).is_empty());
    let _ = std::fs::remove_dir_all(&directory);
}

/// A lock lost under an open window, by a network drive as the computer
/// sleeps or by hand, is taken again by its next keep; where another window
/// has the copy by then, it is that one's, and this one keeps its own beside.
#[test]
fn issue_1828_a_lock_lost_is_taken_again_or_the_copy_left() {
    for taken in [false, true] {
        let (directory, file) = scratch("live-lock-lost");
        let folder = directory.join("case.sacm.xmi.af");
        let mut first = opened(&file);
        change(&mut first);
        assert_eq!(keep(&mut first), KeepResult::Kept);
        let before = all_in(&folder);
        assert!(std::fs::remove_file(folder.join("recovery.json.lock")).is_ok());
        let mut second = taken.then(|| opened(&file));
        if let Some(second) = &mut second {
            assert!(offered(second).is_some());
        }
        change(&mut first);
        let said = keep(&mut first);
        if taken {
            assert_eq!(said, KeepResult::SetAside);
            assert_eq!(all_in(&folder).len(), 2);
            assert_eq!(
                all_in(&folder).get("recovery.json"),
                before.get("recovery.json")
            );
        } else {
            assert_eq!(said, KeepResult::Kept);
            assert_eq!(all_in(&folder).len(), 1);
        }
        assert_eq!(offered(&mut opened(&file)), None, "each has its window");
        let _ = std::fs::remove_dir_all(&directory);
    }
}

/// A lock a crash left without its copy goes as the file is opened.
#[test]
fn issue_1828_a_lock_left_alone_goes_with_its_folder() {
    let (directory, file) = scratch("live-lock-alone");
    let folder = directory.join("case.sacm.xmi.af");
    assert!(std::fs::create_dir(&folder).is_ok());
    for name in ["recovery.json.lock", "recovery.earlier-7.json.lock"] {
        assert!(std::fs::write(folder.join(name), b"left").is_ok());
    }
    let mut desktop = opened(&file);
    assert_eq!(offered(&mut desktop), None);
    assert!(!folder.exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// Opened by two paths to one folder, the case is one, and so is the lock.
#[test]
fn issue_1828_a_window_that_has_the_file_by_another_path_is_seen() {
    let (directory, file) = scratch("live-two-paths");
    let folder = directory.join("case.sacm.xmi.af");
    let link = directory.with_extension("link");
    let _ = std::fs::remove_dir(&link);
    #[cfg(windows)]
    let linked = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([&link, &directory])
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&directory, &link).is_ok();
    assert!(linked, "setup");
    let mut first = opened(&file);
    change(&mut first);
    assert_eq!(keep(&mut first), KeepResult::Kept);
    let of_first = all_in(&folder);
    let mut second = opened(&link.join("case.sacm.xmi"));
    assert_eq!(offered(&mut second), None);
    change(&mut second);
    assert_eq!(keep(&mut second), KeepResult::SetAside);
    second.close();
    assert_eq!(all_in(&folder), of_first);
    drop(first);
    #[cfg(windows)]
    let _ = std::fs::remove_dir(&link);
    #[cfg(unix)]
    let _ = std::fs::remove_file(&link);
    let _ = std::fs::remove_dir_all(&directory);
}

/// In a folder that cannot be written, a copy is offered and restored as it
/// was without locks, and stays.
#[cfg(unix)]
#[test]
fn issue_1828_a_copy_in_a_read_only_folder_is_offered() {
    use std::os::unix::fs::PermissionsExt as _;
    let (directory, file) = scratch("live-read-only");
    let folder = directory.join("case.sacm.xmi.af");
    crate::tests::copies::crash_after_a_change(&file);
    let found = all_in(&folder);
    let allow = |mode| {
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode))
            .unwrap_or_else(|error| panic!("setup: {error}"));
    };
    allow(0o555);
    let mut desktop = opened(&file);
    assert!(offered(&mut desktop).is_some());
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    desktop.close();
    assert_eq!(all_in(&folder), found);
    allow(0o755);
    let _ = std::fs::remove_dir_all(&directory);
}

const WINDOW: &str = "AF_TEST_WINDOW_ON";

/// What the other process does: edits the case, keeps a copy, says so by a
/// file, and stays until it is ended.
fn be_the_other_window(file: &Path) {
    let mut desktop = opened(file);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert!(std::fs::write(file.with_extension("ready"), b"").is_ok());
    std::thread::sleep(Duration::from_secs(60));
}

fn another_process(file: &Path) -> Child {
    let child = std::env::current_exe().and_then(|tests| {
        Command::new(tests)
            .args([
                "--exact",
                "tests::live::issue_1828_a_window_of_another_process_keeps_its_copy_until_it_ends",
            ])
            .env(WINDOW, file)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    });
    let child = child.unwrap_or_else(|error| panic!("setup: {error}"));
    let since = Instant::now();
    while !file.with_extension("ready").exists() {
        assert!(
            since.elapsed() < Duration::from_secs(40),
            "it did not start"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    child
}

#[test]
fn issue_1828_a_window_of_another_process_keeps_its_copy_until_it_ends() {
    if let Some(file) = std::env::var_os(WINDOW) {
        return be_the_other_window(Path::new(&file));
    }
    let (directory, file) = scratch("live-process");
    let folder = directory.join("case.sacm.xmi.af");
    let mut other = another_process(&file);
    let theirs = all_in(&folder);
    assert_eq!(theirs.len(), 1);
    let mut desktop = opened(&file);
    let asked = offered(&mut desktop);
    desktop.close();
    let kept = all_in(&folder);
    // Ended as a crash ends it: nothing of it runs again.
    let _ = other.kill();
    let _ = other.wait();
    assert_eq!(asked, None, "it is at work");
    assert_eq!(kept, theirs);
    let mut desktop = opened(&file);
    assert!(matches!(
        offered(&mut desktop),
        Some(FoundRecovery::Found { .. })
    ));
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    desktop.close();
    assert!(!folder.exists(), "with the lock the crash left");
    assert!(recovery::copy_path(&file).is_some_and(|copy| !copy.exists()));
    let _ = std::fs::remove_dir_all(&directory);
}
