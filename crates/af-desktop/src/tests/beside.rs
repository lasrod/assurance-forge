//! What is kept beside a file, its recovery copies and its review's report,
//! behind a link someone put there: one on this computer is followed and works
//! as before, one to another computer is not, in no read, write, move or
//! removal. Every link made here leads to a folder of the test's own; that one
//! leads to another computer is said by a stand-in, and nothing is asked of any.

#[cfg(windows)]
use crate::Desktop;
use crate::recovery;
#[cfg(windows)]
use crate::saving::SavedThenReview;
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
    assert_eq!(names(&there), ["recovery.json", "recovery.json.lock"]);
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
    assert_eq!(names(&there), ["recovery.json", "recovery.json.lock"]);
    desktop.close();
    let _ = std::fs::remove_dir(&folder).or_else(|_| std::fs::remove_file(&folder));
    let _ = std::fs::remove_dir_all(&directory);
}

/// A stand-in for the system by which each link named here leads to another
/// computer: `*.sacm.xmi.af`, `*.review.json` and `recovery.json`, where the
/// test put a link.
#[cfg(windows)]
mod away {
    use af_files::paths::{Disk, System};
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

    pub struct StandIn;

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

        fn read_dir(&self, path: &Path) -> std::io::Result<std::fs::ReadDir> {
            // The link itself is followed by this one.
            beyond(&path.join(""))?;
            System.read_dir(path)
        }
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
    desktop.look = &away::StandIn;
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
    assert_eq!(desktop.recovery_next(), unreadable("AF-RECOVER-013"));
    assert_eq!(desktop.recovery_next(), None, "said once");
    change(&mut desktop);
    assert_eq!(
        keep(&mut desktop),
        KeepResult::Refused {
            code: "AF-RECOVER-013".to_owned()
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
        assert_eq!(desktop.recovery_next(), unreadable("AF-RECOVER-013"));
        assert_eq!(desktop.recovery_next(), None, "said once");
        change(&mut desktop);
        assert!(
            !matches!(keep(&mut desktop), KeepResult::Refused { .. }),
            "{link}"
        );
        assert_eq!(names(&folder).len(), 3, "{link}: its own and its lock");
        desktop.close();
        assert!(away::asked() > 0, "{link}");
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), bytes, "{link}");
        let _ = std::fs::remove_dir_all(&directory);
    }
}

/// A copy behind a link to another computer has no lock: none is made, taken
/// or removed there, where its folder is the link and where the copy is.
#[cfg(windows)]
#[test]
fn no_lock_is_made_behind_a_link_to_another_computer() {
    use crate::copy_lock::{Asked, ask};
    for link in ["case.sacm.xmi.af", "recovery.json"] {
        let (directory, file) = scratch("beside-away-lock");
        crash_after_a_change(&file);
        let (_, folder) = places(&directory);
        let copy = folder.join("recovery.json");
        away::link(link);
        let asked = ask(&away::StandIn, &copy);
        assert!(matches!(asked, Asked::Unclear), "{link}");
        assert_eq!(names(&folder), ["recovery.json"], "{link}");
        drop(asked);
        // One that a crash left, of a copy there or gone, is not touched
        // either, though a window takes such a one, or removes it, here.
        let left = folder.join("recovery.json.lock");
        assert!(std::fs::write(&left, b"").is_ok(), "setup");
        let alone = folder.join("recovery.earlier-7.json.lock");
        let is_folder = link.ends_with(".af");
        assert!(!is_folder || std::fs::write(&alone, b"").is_ok(), "setup");
        let was = names(&folder);
        let mut desktop = opened_away(&file, link);
        change(&mut desktop);
        assert_eq!(
            matches!(keep(&mut desktop), KeepResult::Refused { .. }),
            is_folder,
            "{link}"
        );
        desktop.close();
        assert!(away::asked() > 0, "{link}");
        assert_eq!(names(&folder), was, "{link}");
        let _ = std::fs::remove_dir_all(&directory);
    }
}

/// Through a link on this computer the copy of a window at work is that
/// window's, by a lock where the link leads.
#[test]
fn a_lock_through_a_link_on_this_computer_works() {
    let (directory, file) = scratch("beside-here-lock");
    if !link_copies(&directory) {
        return;
    }
    let (there, folder) = places(&directory);
    let mut first = opened(&file);
    change(&mut first);
    assert_eq!(keep(&mut first), KeepResult::Kept);
    assert_eq!(names(&there), ["recovery.json", "recovery.json.lock"]);
    let mut second = opened(&file);
    assert_eq!(second.recovery_found(), None);
    assert!(matches!(
        second.recovery_next(),
        Some(FoundRecovery::Unreadable { code }) if code == "AF-RECOVER-011"
    ));
    second.close();
    first.close();
    assert_eq!(names(&there), Vec::<String>::new(), "the lock goes too");
    assert!(std::fs::symlink_metadata(&folder).is_ok(), "the link stays");
    let _ = std::fs::remove_dir(&folder).or_else(|_| std::fs::remove_file(&folder));
    let _ = std::fs::remove_dir_all(&directory);
}

/// Holds the file at `path`, so that it is not replaced, until the second look
/// at it; from then on the path that ends with `link` leads to another
/// computer.
#[cfg(windows)]
fn away_between_tries(path: &Path, link: &'static str) {
    use std::os::windows::fs::OpenOptionsExt as _;
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(3)
        .open(path);
    assert!(held.is_ok(), "setup");
    let (mut held, mut looks) = (held.ok(), 0);
    crate::saving::between::between_tries(move |_| {
        looks += 1;
        if looks == 2 {
            drop(held.take());
            away::link(link);
        }
    });
}

/// A copy or a report that is replaced by such a link while a write of it is
/// tried again is found again before the next try, and not written.
#[cfg(windows)]
#[test]
fn a_link_put_there_between_two_tries_is_not_written_through() {
    for link in ["case.sacm.xmi.af", "recovery.json"] {
        let (directory, file) = scratch("beside-away-again");
        let mut desktop = opened_away(&file, "no such name");
        change(&mut desktop);
        assert_eq!(keep(&mut desktop), KeepResult::Kept);
        let copy = places(&directory).1.join("recovery.json");
        let bytes = std::fs::read(&copy).unwrap_or_default();
        change(&mut desktop);
        away_between_tries(&copy, link);
        assert_eq!(
            keep(&mut desktop),
            KeepResult::Refused {
                code: "AF-RECOVER-004".to_owned()
            },
            "{link}"
        );
        crate::saving::between::between_tries(|_| ());
        assert!(away::asked() > 0, "{link}");
        assert_eq!(std::fs::read(&copy).unwrap_or_default(), bytes, "{link}");
        drop(desktop);
        let _ = std::fs::remove_dir_all(&directory);
    }
    let (directory, file) = scratch("beside-away-again-report");
    let report = with_report(&file);
    let bytes = std::fs::read(&report).unwrap_or_default();
    let mut desktop = opened_away(&file, "no such name");
    assert!(desktop.open_report_beside(1.0).is_ok());
    review_change(&mut desktop);
    away_between_tries(&report, "case.review.json");
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().unwrap_or_default();
    let saved = desktop.save_review_to(&report, revision, shown, 1.0, false);
    crate::saving::between::between_tries(|_| ());
    assert!(
        matches!(&saved, SaveResult::Refused { code, .. } if code == "AF-REPORT-016"),
        "{saved:?}"
    );
    assert!(away::asked() > 0);
    assert_eq!(std::fs::read(&report).unwrap_or_default(), bytes);
    drop(desktop);
    let _ = std::fs::remove_dir_all(&directory);
}

/// A file of a pattern library's folder that is such a link by now, or that is
/// named by a path on another computer, is not read or opened.
#[cfg(windows)]
#[test]
fn a_librarys_file_behind_a_link_to_another_computer_is_not_read() {
    let (directory, file) = scratch("beside-away-library");
    let linked = directory.join("linked.sacm");
    assert!(std::fs::copy(&file, &linked).is_ok(), "setup");
    let mut desktop = opened_away(&file, "linked.sacm");
    let id = desktop.pattern_folders().add(&directory);
    let text = |path: &Path| {
        let path = path.display().to_string();
        crate::library::text(std::slice::from_ref(&id), &path, &away::StandIn)
    };
    assert!(text(&file).is_some(), "setup");
    away::asked();
    assert_eq!(text(&linked), None);
    assert!(away::asked() > 0);
    let mut opens = |path: &str| {
        let opened = desktop.open_library_file_watched(path, &mut af_api::Unwatched);
        opened.map(|opened| opened.is_some())
    };
    assert_eq!(opens(&linked.display().to_string()), Ok(false));
    assert!(away::asked() > 0);
    let there = r"\\host\share\pattern.sacm";
    assert_eq!(text(Path::new(there)), None);
    assert_eq!(opens(there), Ok(false));
    away::asked();
    assert_eq!(opens(&file.display().to_string()), Ok(true));
    let _ = std::fs::remove_dir_all(&directory);
}

/// A pattern library's folder that is such a link by now, or that is behind
/// one, is not listed, and no file of it is read or opened; once it is a folder
/// again, it is as before.
#[cfg(windows)]
#[test]
fn a_library_folder_behind_a_link_to_another_computer_is_not_looked_in() {
    let (directory, file) = scratch("beside-away-folders");
    let folder = directory.join("way-to-it").join("patterns-kept");
    assert!(std::fs::create_dir_all(&folder).is_ok(), "setup");
    let pattern = folder.join("pattern.sacm");
    assert!(std::fs::copy(&file, &pattern).is_ok(), "setup");
    let mut desktop = opened_away(&file, "nothing-is-this");
    let id = desktop.pattern_folders().add(&folder);
    let pattern = Path::new(&id).join("pattern.sacm").display().to_string();
    let look = desktop.look;
    let list = || crate::library::read_folder(&id, look);
    let text = || crate::library::text(std::slice::from_ref(&id), &pattern, look);
    let listed = list();
    assert!(listed.found, "setup");
    assert_eq!(listed.files.len(), 1, "setup");
    assert_eq!(listed.files[0].id, pattern);
    assert!(text().is_some(), "setup");
    for link in ["patterns-kept", "way-to-it"] {
        away::link(link);
        let listed = list();
        assert!(away::asked() > 0, "{link}: the list");
        assert!(!listed.found, "{link}");
        assert!(listed.files.is_empty(), "{link}");
        assert_eq!(text(), None, "{link}");
        assert!(away::asked() > 0, "{link}: the text");
        let opened = desktop.open_library_file_watched(&pattern, &mut af_api::Unwatched);
        assert!(matches!(opened, Ok(None)), "{link}: {opened:?}");
        assert!(away::asked() > 0, "{link}: opening it");
    }
    away::link("nothing-is-this");
    assert_eq!(list(), listed);
    let opened = desktop.open_library_file_watched(&pattern, &mut af_api::Unwatched);
    assert!(matches!(opened, Ok(Some(_))), "{opened:?}");
    let _ = std::fs::remove_dir_all(&directory);
}

/// A library folder on a share, or on a mapped drive, is found there; a file on
/// another share is not asked of.
#[cfg(windows)]
#[test]
fn a_library_folder_on_a_share_is_found_there() {
    use crate::named::from_the_root;
    use af_files::paths::Disk;
    /// A share with no link on it, which the drive `Z:` is mapped to.
    struct Share;
    fn asked(path: &Path) -> String {
        let text = path.display().to_string();
        let known = [r"\\?\UNC\files\cases\", r"\\?\Z:\"];
        assert!(known.iter().any(|on| text.starts_with(on)), "{text}");
        text
    }
    impl Disk for Share {
        fn is_link(&self, path: &Path) -> std::io::Result<bool> {
            asked(path);
            Ok(false)
        }
        fn read_link(&self, _: &Path) -> std::io::Result<PathBuf> {
            Err(std::io::ErrorKind::InvalidInput.into())
        }
        fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
            Ok(asked(path).replace(r"Z:", r"UNC\files\cases").into())
        }
    }
    let on = Path::new(r"\\?\UNC\files\cases\patterns");
    for id in [r"\\files\cases\patterns", r"Z:\patterns"] {
        let found = |path: &Path| from_the_root(path, id, &Share);
        assert_eq!(found(Path::new(id)).as_deref(), Some(on), "{id}");
        let file = found(&Path::new(id).join("a.sacm"));
        assert_eq!(file, Some(on.join("a.sacm")), "{id}");
        assert_eq!(found(Path::new(r"\\host\share\a.sacm")), None, "{id}");
    }
}

/// A library folder added through a link on this computer, and one a link on
/// this computer is put on the way to later, are listed and read.
#[test]
fn a_library_folder_through_a_link_on_this_computer_works_as_before() {
    let (directory, file) = scratch("beside-here-folders");
    let there = directory.join("there");
    assert!(std::fs::create_dir_all(there.join("inner")).is_ok());
    for name in ["pattern.sacm", "inner/pattern.sacm"] {
        assert!(std::fs::copy(&file, there.join(name)).is_ok(), "setup");
    }
    let mut desktop = opened(&file);
    let moved = desktop.pattern_folders().add(&there.join("inner"));
    let link = directory.join("link");
    if !link_folder(&there, &link) {
        return;
    }
    let added = desktop.pattern_folders().add(&link);
    let elsewhere = directory.join("elsewhere");
    let look = desktop.look;
    let reads = |id: &String| {
        let listed = crate::library::read_folder(id, look);
        listed.found
            && listed.files.len() == 1
            && crate::library::text(std::slice::from_ref(id), &listed.files[0].id, look).is_some()
    };
    assert!(reads(&added), "added through a link");
    assert!(std::fs::rename(&there, &elsewhere).is_ok(), "setup");
    assert!(link_folder(&elsewhere, &there), "setup");
    assert!(reads(&moved), "a link on the way since");
    assert!(reads(&added), "a link in its place since");
    for link in [&link, &there] {
        let _ = std::fs::remove_dir(link).or_else(|_| std::fs::remove_file(link));
    }
    let _ = std::fs::remove_dir_all(&directory);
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
    // Asked where, at a name that is not refused and that nothing has.
    let offered = |name: &str| Some(directory.join(name));
    assert!(
        matches!(&then, SavedThenReview::Ask { start, .. } if *start == offered("case.review-2.json")),
        "{then:?}"
    );
    assert_eq!(desktop.report_start(), offered("case.review-2.json"));
    assert!(std::fs::write(directory.join("case.review-2.json"), b"another").is_ok());
    assert_eq!(desktop.report_start(), offered("case.review-3.json"));
    assert!(desktop.is_review_modified());
    // An agent is told why, and not that another file is there.
    let written = desktop.agent_save(true);
    assert_eq!(
        written.refused.map(|refused| refused.code).as_deref(),
        Some("AF-REPORT-020")
    );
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

/// #1843: an export looks for the report found beside the case as a save of it
/// does: replaced by a link to another computer, it is not followed, and still
/// not written over by its own name. The link leads in truth to a file here,
/// so that following it would show.
#[cfg(windows)]
#[test]
fn an_export_does_not_follow_a_report_that_became_a_link_to_another_computer() {
    let (directory, file) = scratch("beside-away-export");
    let report = with_report(&file);
    let mut desktop = opened_away(&file, "nothing-is-this");
    assert!(matches!(
        desktop.open_report_beside(1.0),
        Ok(Some(ReviewOpened::Opened { .. }))
    ));
    let other = directory.join("other.md");
    assert!(std::fs::write(&other, b"other").is_ok(), "setup");
    assert!(std::fs::remove_file(&report).is_ok(), "setup");
    let linked = std::os::windows::fs::symlink_file(&other, &report).is_ok();
    if crate::tests::tried::tried(linked, "a link") {
        away::link("case.review.json");
        let revision = desktop.core.revision();
        let over = desktop.export_to(&report, revision, b"x");
        assert!(
            matches!(over, SaveResult::Refused { ref code, .. } if code == "AF-REPORT-018"),
            "{over:?}"
        );
        let saved = desktop.export_to(&other, revision, b"x");
        assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
        assert!(away::asked() > 0);
    }
    let _ = std::fs::remove_dir_all(&directory);
}

/// Every other name a save dialog is started with that the user did not choose
/// is a free one too, where the first is such a link.
#[cfg(windows)]
#[test]
fn a_name_offered_for_what_is_made_of_a_case_is_no_link_to_another_computer() {
    let (directory, file) = scratch("beside-away-offers");
    let desktop = opened_away(&file, "nothing-is-this");
    let starts = || {
        [
            desktop.findings_beside("md"),
            desktop.findings_beside("csv"),
            desktop.claims_evidence_beside(),
            desktop.review_markdown_start(),
            desktop.import_start(),
            desktop.export_start("diagram.svg"),
        ]
        .map(|start| start.map(|start| start.display().to_string()))
    };
    for (at, (link, free)) in [
        ("case.findings.md", "case.findings-2.md"),
        ("case.findings.csv", "case.findings-2.csv"),
        (
            "case.claims-and-evidence.csv",
            "case.claims-and-evidence-2.csv",
        ),
        ("case.review.md", "case.review-2.md"),
        ("case.sacm.sacm", "case.sacm-2.sacm"),
        ("diagram.svg", "diagram-2.svg"),
    ]
    .into_iter()
    .enumerate()
    {
        away::link("nothing-is-this");
        let before = starts();
        assert!(
            before[at].as_ref().is_some_and(|name| name.ends_with(link)),
            "{before:?}"
        );
        away::link(link);
        let after = starts();
        assert!(away::asked() > 0, "{link}");
        assert!(
            after[at].as_ref().is_some_and(|name| name.ends_with(free)),
            "{after:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&directory);
}

/// Where the case's folder is behind such a link too, no name is offered.
#[cfg(windows)]
#[test]
fn no_name_is_offered_for_a_report_in_a_folder_that_is_not_followed() {
    use af_files::paths::Disk;
    struct AllAway;
    impl Disk for AllAway {
        fn is_link(&self, _: &Path) -> std::io::Result<bool> {
            Ok(true)
        }
        fn read_link(&self, _: &Path) -> std::io::Result<PathBuf> {
            Ok(PathBuf::from(r"\\host\share"))
        }
        fn canonicalize(&self, _: &Path) -> std::io::Result<PathBuf> {
            Err(std::io::ErrorKind::PermissionDenied.into())
        }
    }
    let (directory, file) = scratch("beside-away-folder");
    let mut desktop = opened(&file);
    assert_eq!(
        desktop.report_start(),
        Some(directory.join("case.review.json"))
    );
    desktop.look = &AllAway;
    assert_eq!(desktop.report_start(), None);
    assert_eq!(desktop.findings_beside("md"), None);
    desktop.close();
    let _ = std::fs::remove_dir_all(&directory);
}

/// What is not there is made where the walk came to, its links followed, and
/// never by the path as given; a name on the way that ends in a dot is itself.
#[cfg(windows)]
#[test]
fn what_is_not_there_is_where_the_walk_came_to() {
    use crate::named::{Beside, beside};
    use af_files::paths::Disk;
    /// Links by their path as it is asked for; every other is there but `gone`.
    struct Links(&'static [(&'static str, &'static str)], bool);
    impl Disk for Links {
        fn is_link(&self, path: &Path) -> std::io::Result<bool> {
            let text = path.to_string_lossy();
            assert!(
                text.starts_with(r"\\?\") && !text.contains("host"),
                "{text}"
            );
            if text.ends_with("gone") || text.ends_with("recovery.json") {
                return Err(std::io::ErrorKind::NotFound.into());
            }
            Ok(self.0.iter().any(|(at, _)| *at == text))
        }
        fn read_link(&self, path: &Path) -> std::io::Result<PathBuf> {
            let text = path.to_string_lossy();
            let link = self.0.iter().find(|(at, _)| *at == text);
            link.map(|(_, to)| PathBuf::from(to))
                .ok_or_else(|| std::io::ErrorKind::InvalidInput.into())
        }
        fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
            if self.1 && path.ends_with("cases") {
                return Err(std::io::ErrorKind::PermissionDenied.into());
            }
            Ok(path.to_owned())
        }
    }
    static HERE: Links = Links(&[(r"\\?\C:\cases\case.af", r"D:\kept\gone")], false);
    static AWAY: [Links; 2] = {
        const LINKS: &[(&str, &str)] = &[
            (r"\\?\C:\cases\case.af", r"D:\cases\a"),
            (r"\\?\D:\cases\a", r"hop.\hop."),
            (r"\\?\D:\cases\hop.", r"\\host\share"),
        ];
        [Links(LINKS, false), Links(LINKS, true)]
    };
    let folder = Path::new(r"C:\cases");
    let copy = Path::new(r"C:\cases\case.af\recovery.json");
    let at = beside(copy, folder, &HERE);
    let there = Path::new(r"\\?\D:\kept\gone\recovery.json");
    assert!(matches!(&at, Beside::At(at) if at == there), "{at:?}");
    for away in &AWAY {
        for path in [copy, Path::new(r"C:\cases\case.af")] {
            let at = beside(path, folder, away);
            assert!(matches!(at, Beside::Elsewhere), "{path:?}: {at:?}");
        }
    }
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
