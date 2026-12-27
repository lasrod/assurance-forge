//! What is kept beside a file, its recovery copies and its review's report,
//! behind a link someone put there: one on this computer is followed and works
//! as before, one to another computer is not, in no read, write, move or
//! removal. Every link made here leads to a folder of the test's own; that one
//! leads to another computer is said by a stand-in, and nothing is asked of any.

#[cfg(windows)]
use crate::Desktop;
use crate::recovery;
use crate::tests::copies::{crash_after_a_change, held, keep};
use crate::tests::named::link_folder;
use crate::tests::{change, opened, review_change, review_of, save_both, scratch};
use af_api::contract::{EditResult, FoundRecovery, KeepResult, ReviewOpened, SaveResult};
use std::path::{Path, PathBuf};

const CASE: &str = "case.sacm.xmi";

/// The working folder of the case in `directory` moved to `there`, beside it,
/// and a link in its place; `false` where no link can be made.
fn link_copies(directory: &Path) -> bool {
    let (there, folder) = places(directory);
    if folder.exists() {
        assert!(std::fs::rename(&folder, &there).is_ok(), "setup");
    } else {
        assert!(std::fs::create_dir(&there).is_ok(), "setup");
    }
    link_folder(&there, &folder)
}

fn places(directory: &Path) -> (PathBuf, PathBuf) {
    (directory.join("there"), directory.join("case.sacm.xmi.af"))
}

/// The names in `folder`.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(folder)
        .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
        .unwrap_or_default();
    names.sort();
    names
        .iter()
        .map(|name: &std::ffi::OsString| name.to_string_lossy().into_owned())
        .collect()
}

/// Copies through a link on this computer are offered, restored, kept and
/// removed; the link stays.
#[test]
fn copies_through_a_link_on_this_computer_work_as_before() {
    let (directory, file) = scratch("beside-here");
    let edited = crash_after_a_change(&file);
    if !link_copies(&directory) {
        return;
    }
    let (there, folder) = places(&directory);
    assert_eq!(names(&there), ["recovery.json"], "setup");
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.recovery_found(),
        Some(FoundRecovery::Found { .. })
    ));
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(held(&mut desktop), edited);
    assert_eq!(desktop.recovery_next(), None);
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert_eq!(names(&there), ["recovery.json"]);
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&file, revision, false),
        SaveResult::Saved { .. }
    ));
    assert_eq!(names(&there), Vec::<String>::new(), "removed with a save");
    assert!(
        std::fs::symlink_metadata(&folder).is_ok(),
        "the user's link stays"
    );
    // A copy is kept through it again, though the folder is empty.
    change(&mut desktop);
    assert_eq!(keep(&mut desktop), KeepResult::Kept);
    assert_eq!(names(&there), ["recovery.json"]);
    desktop.close();
    let _ = std::fs::remove_dir(&folder).or_else(|_| std::fs::remove_file(&folder));
    let _ = std::fs::remove_dir_all(&directory);
}

/// A stand-in for the system by which each link named here leads to another
/// computer: `*.sacm.xmi.af`, `*.review.json` and `recovery.json`, where the
/// test put a link.
#[cfg(windows)]
mod away {
    use af_files::paths::{Disk, Resolved, System, resolve_on};
    use std::cell::Cell;
    use std::path::{Path, PathBuf};

    thread_local! {
        static LINKS: Cell<usize> = const { Cell::new(0) };
        static BEYOND: Cell<usize> = const { Cell::new(0) };
        /// The end of the path that is the link.
        static LINK: Cell<&'static str> = const { Cell::new("") };
    }

    /// Has the path that ends so be a link to another computer.
    pub fn link(end: &'static str) {
        LINK.set(end);
    }

    struct StandIn;

    fn is_the_link(path: &Path) -> bool {
        path.to_string_lossy().ends_with(LINK.get())
    }

    /// Counts what is asked past the link.
    fn beyond(path: &Path) -> std::io::Result<()> {
        let text = path.to_string_lossy();
        if text.contains("host") || text.contains(&format!("{}\\", LINK.get())) {
            BEYOND.set(BEYOND.get() + 1);
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }

    impl Disk for StandIn {
        fn is_link(&self, path: &Path) -> std::io::Result<bool> {
            beyond(path)?;
            Ok(is_the_link(path) || System.is_link(path)?)
        }

        fn read_link(&self, path: &Path) -> std::io::Result<PathBuf> {
            beyond(path)?;
            if is_the_link(path) {
                LINKS.set(LINKS.get() + 1);
                return Ok(PathBuf::from(r"\\host\share"));
            }
            System.read_link(path)
        }

        fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
            beyond(path)?;
            System.canonicalize(path)
        }
    }

    pub fn look(path: &Path, folders: &[PathBuf]) -> Resolved {
        resolve_on(&StandIn, path, folders)
    }

    /// How often the link was read since this was last asked, and that nothing
    /// was asked past it.
    #[track_caller]
    pub fn asked() -> usize {
        assert_eq!(BEYOND.take(), 0, "asked past the link");
        LINKS.take()
    }
}

/// The file at `path` opened where the path that ends with `link` leads to
/// another computer.
#[cfg(windows)]
fn opened_away(path: &Path, link: &'static str) -> Desktop {
    away::link(link);
    let (mut desktop, _) = Desktop::start(&crate::Args::default());
    desktop.look = away::look;
    assert!(desktop.open_path(path).is_ok());
    desktop
}

#[cfg(windows)]
fn unreadable(code: &str) -> Option<FoundRecovery> {
    Some(FoundRecovery::Unreadable {
        code: code.to_owned(),
    })
}

/// The working folder is a link to another computer. What the stand-in says
/// leads there is in truth a folder here with copies in it, so that anything
/// done through the link would show.
#[cfg(windows)]
#[test]
fn copies_behind_a_link_to_another_computer_are_not_used() {
    let (directory, file) = scratch("beside-away");
    crash_after_a_change(&file);
    let (there, folder) = places(&directory);
    let earlier = folder.join("recovery.earlier-100.json");
    assert!(
        std::fs::copy(folder.join("recovery.json"), earlier).is_ok(),
        "setup"
    );
    if !link_copies(&directory) {
        return;
    }
    let was = names(&there);
    assert_eq!(was.len(), 2, "setup");
    let mut desktop = opened_away(&file, "case.sacm.xmi.af");
    assert_eq!(desktop.recovery_found(), None);
    assert_eq!(desktop.recovery_next(), unreadable("AF-RECOVER-011"));
    assert_eq!(desktop.recovery_next(), None, "said once");
    change(&mut desktop);
    assert_eq!(
        keep(&mut desktop),
        KeepResult::Refused {
            code: "AF-RECOVER-011".to_owned()
        }
    );
    // Saving works as before.
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop.save_to(&file, revision, false),
        SaveResult::Saved { .. }
    ));
    desktop.close();
    assert!(away::asked() > 0);
    assert_eq!(names(&there), was, "nothing kept, moved or removed there");
    assert!(std::fs::symlink_metadata(&folder).is_ok());
    let _ = std::fs::remove_dir(&folder);
    let _ = std::fs::remove_dir_all(&directory);
}

/// One copy is such a link: it is left, and this session keeps its own beside
/// it.
#[cfg(windows)]
#[test]
fn a_copy_that_is_a_link_to_another_computer_is_left() {
    for link in ["recovery.json", "recovery.earlier-100.json"] {
        let (directory, file) = scratch("beside-away-copy");
        crash_after_a_change(&file);
        let (_, folder) = places(&directory);
        let copy = folder.join(link);
        if !copy.exists() {
            assert!(
                std::fs::rename(folder.join("recovery.json"), &copy).is_ok(),
                "setup"
            );
        }
        let bytes = std::fs::read(&copy).unwrap_or_default();
        let mut desktop = opened_away(&file, link);
        assert_eq!(desktop.recovery_found(), None, "{link}");
        assert_eq!(desktop.recovery_next(), unreadable("AF-RECOVER-011"));
        assert_eq!(desktop.recovery_next(), None, "said once");
        change(&mut desktop);
        assert!(
            !matches!(keep(&mut desktop), KeepResult::Refused { .. }),
            "{link}"
        );
        assert_eq!(names(&folder).len(), 2, "{link}: its own beside it");
        desktop.close();
        assert!(away::asked() > 0, "{link}");
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), bytes, "{link}");
        let _ = std::fs::remove_dir_all(&directory);
    }
}

/// The report beside the case, with one finding.
fn with_report(file: &Path) -> PathBuf {
    let mut desktop = opened(file);
    review_change(&mut desktop);
    let then = save_both(&mut desktop, file, false);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Saved { .. })),
        "{then:?}"
    );
    file.with_file_name("case.review.json")
}

/// A report behind a link to another computer is not offered, read or written;
/// the case is saved, and the report where the user chooses.
#[cfg(windows)]
#[test]
fn a_report_behind_a_link_to_another_computer_is_not_used() {
    let (directory, file) = scratch("beside-away-report");
    let report = with_report(&file);
    let bytes = std::fs::read(&report).unwrap_or_default();
    let mut desktop = opened_away(&file, "case.review.json");
    assert!(!desktop.has_report_beside());
    assert_eq!(desktop.recovery_found(), None);
    assert_eq!(desktop.recovery_next(), unreadable("AF-REPORT-020"));
    assert_eq!(desktop.recovery_next(), None, "said once");
    assert!(matches!(
        desktop.open_report_beside(1.0),
        Ok(Some(ReviewOpened::Refused { ref code, .. })) if code == "AF-REPORT-020"
    ));
    review_change(&mut desktop);
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().unwrap_or_default();
    assert!(matches!(
        desktop.save_review_to(&report, revision, shown, 1.0, false),
        SaveResult::Refused { ref code, .. } if code == "AF-REPORT-020"
    ));
    let then = save_both(&mut desktop, &file, false);
    assert!(
        !matches!(review_of(&then), Some(SaveResult::Saved { .. })),
        "{then:?}"
    );
    assert!(desktop.is_review_modified());
    assert_eq!(std::fs::read(&report).unwrap_or_default(), bytes);
    let other = directory.join("chosen.json");
    let saved = desktop.save_review_to(&other, revision, shown, 1.0, true);
    assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
    // The path itself, chosen in the dialog, is the user's own word.
    let saved = desktop.save_review_to(&report, revision, shown, 1.0, true);
    assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
    assert!(away::asked() > 0);
    let _ = std::fs::remove_dir_all(&directory);
}

/// A report that is a link on this computer is offered, opened and saved
/// through it. Windows makes a link to a file for few users.
#[test]
fn a_report_through_a_link_on_this_computer_works_as_before() {
    let (directory, file) = scratch("beside-here-report");
    let report = with_report(&file);
    let there = directory.join("there.json");
    assert!(std::fs::rename(&report, &there).is_ok(), "setup");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&there, &report).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(&there, &report).is_ok();
    if !crate::tests::tried::tried(linked, "a link to a file") {
        return;
    }
    let mut desktop = opened(&file);
    assert!(desktop.has_report_beside());
    assert_eq!(desktop.recovery_next(), None);
    assert!(matches!(
        desktop.open_report_beside(1.0),
        Ok(Some(ReviewOpened::Opened { findings: 1, .. }))
    ));
    assert_eq!(desktop.review_path(), Some(report.as_path()));
    review_change(&mut desktop);
    let then = save_both(&mut desktop, &file, false);
    assert!(
        matches!(review_of(&then), Some(SaveResult::Saved { .. })),
        "{then:?}"
    );
    assert!(std::fs::symlink_metadata(&report).is_ok_and(|at| at.is_symlink()));
    assert!(
        !std::fs::symlink_metadata(&there).is_ok_and(|at| at.is_symlink()),
        "written through the link"
    );
    assert!(
        std::fs::read_to_string(&there)
            .unwrap_or_default()
            .matches("Vague.")
            .count()
            >= 2
    );
    let _ = std::fs::remove_dir_all(&directory);
}

/// The names of the test's own files are those the application keeps.
#[test]
fn the_folder_and_the_copy_are_named_as_the_application_names_them() {
    let (_, folder) = places(Path::new(""));
    assert_eq!(recovery::working_folder(Path::new(CASE)), Some(folder));
}
