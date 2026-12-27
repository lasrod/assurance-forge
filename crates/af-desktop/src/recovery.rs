//! The recovery copy on disk: the working folder beside the file (plan
//! decision R4), `<file name>.af/`, and the copy in it, `recovery.json`.
//!
//! The copy's bytes are the core's (`Core::recovery_copy`); this only puts
//! them on disk whole or not at all, finds them again, removes them, and
//! sets aside a copy the core cannot read (R7). A window whose file has
//! another's copy keeps its own beside that (#1828), and each is listed when
//! the file is opened again (#1088); a lock beside each tells whether its
//! window is at work (`copy_lock.rs`). The folder is made with the first copy and removed when it is empty again,
//! so ordinary use leaves nothing beside the file; a copy set aside stays
//! in it.

use std::path::{Path, PathBuf};

/// The copy's name in the working folder.
const COPY: &str = "recovery.json";

/// The working folder of the file at `path`: `<file name>.af` beside it.
pub fn working_folder(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?;
    let mut folder = name.to_os_string();
    folder.push(".af");
    Some(match path.parent() {
        Some(parent) => parent.join(folder),
        None => PathBuf::from(folder),
    })
}

/// Where the copy of the file at `path` is kept.
pub fn copy_path(path: &Path) -> Option<PathBuf> {
    working_folder(path).map(|folder| folder.join(COPY))
}

/// Writes a new copy of the file at `path`, whole or not at all, making the
/// working folder if it is not there: as `recovery.json`, or, where another
/// window's or an earlier session's is there, under the first free time from
/// `now`, as [`earlier_copies`] lists it. No copy there is written over
/// (#1828). `takes` is asked of each name before it is used, and says whether
/// it is free: no other window is about to write there. Answers where it is.
///
/// # Errors
///
/// What the system refused: making the folder, or writing the copy.
pub fn keep_new(
    path: &Path,
    bytes: &[u8],
    now: u64,
    mut takes: impl FnMut(&Path) -> bool,
) -> std::io::Result<PathBuf> {
    let folder = working_folder(path).ok_or(std::io::ErrorKind::InvalidInput)?;
    std::fs::create_dir_all(&folder)?;
    let timed = (now..now.saturating_add(64)).map(|time| format!("recovery.earlier-{time}.json"));
    for name in std::iter::once(COPY.to_owned()).chain(timed) {
        let copy = folder.join(name);
        if std::fs::symlink_metadata(&copy).is_ok() || !takes(&copy) {
            continue;
        }
        match af_files::create_whole(&copy, bytes) {
            Ok(()) => return Ok(copy),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(std::io::ErrorKind::AlreadyExists.into())
}

/// What is kept for the file at `path`, if there is a copy that can be
/// read: refused unread, by its length, when it is larger than the core
/// reads a copy (SD14).
pub fn find(path: &Path) -> Reading {
    copy_path(path).map_or(Reading::Gone, |copy| read(&copy))
}

/// Removes the copy at `copy`, the one kept for a file ([`copy_path`]) or one
/// set aside, and the working folder it is in if that is empty then. A copy
/// that is not there is removed already.
///
/// # Errors
///
/// What the system refused: the copy may be there still (#1795).
pub fn remove_copy(copy: &Path) -> std::io::Result<()> {
    let removed = std::fs::remove_file(copy);
    remove_folder(copy);
    match removed {
        Err(error) if !crate::saving::gone(&error) => Err(error),
        _ => Ok(()),
    }
}

/// Removes the working folder the copy at `copy` is or was in, if it is empty.
pub fn remove_folder(copy: &Path) {
    if let Some(folder) = copy.parent() {
        // Fails, and leaves it, when anything else is in it.
        let _ = std::fs::remove_dir(folder);
    }
}

/// Sets the copy of the file at `path` aside, under a name no copy is
/// looked for by, so it is neither offered again nor written over (R7).
/// Answers where it now is.
pub fn set_aside(path: &Path, now: u64) -> Option<PathBuf> {
    let folder = working_folder(path)?;
    set_aside_as(&folder.join(COPY), &folder, "unreadable", now)
}

/// Gives the copy of the file at `path` the name of an earlier one
/// ([`earlier_copies`]). Answers where it now is; `None` when it could not be
/// moved. What a version before #1828 did to one it found: only the tests do.
#[cfg(test)]
pub fn set_aside_earlier(path: &Path, now: u64) -> Option<PathBuf> {
    let folder = working_folder(path)?;
    set_aside_as(&folder.join(COPY), &folder, "earlier", now)
}

/// Moves `from` to `recovery.<why>-<time>.json` in `folder`, for the first
/// free time from `now`: never over one set aside in the same millisecond,
/// by another window either (#1828).
fn set_aside_as(from: &Path, folder: &Path, why: &str, now: u64) -> Option<PathBuf> {
    for time in now..now.saturating_add(64) {
        let aside = folder.join(format!("recovery.{why}-{time}.json"));
        match af_files::move_new(from, &aside) {
            Ok(()) => return Some(aside),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return None,
        }
    }
    None
}

/// The copies beside the file at `path` under a time ([`keep_new`]), each
/// another window's or an earlier session's unsaved work for it, newest first
/// by the time in its name (#1088). A name not of that form is not one.
/// With them, whether they are all: a folder that is there and could not be
/// listed may hold more.
pub fn earlier_copies(path: &Path) -> (Vec<PathBuf>, bool) {
    let (entries, all) = entries(path);
    let mut found: Vec<(u64, PathBuf)> = entries
        .into_iter()
        .filter_map(|entry| Some((time_in(&entry.file_name())?, entry.path())))
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    (found.into_iter().map(|(_, path)| path).collect(), all)
}

/// What the working folder of the file at `path` holds, nothing where there
/// is none, and whether that is all.
fn entries(path: &Path) -> (Vec<std::fs::DirEntry>, bool) {
    use std::io::ErrorKind;
    let Some(folder) = working_folder(path) else {
        return (Vec::new(), true);
    };
    match std::fs::read_dir(&folder) {
        Ok(entries) => {
            let mut all = true;
            let known = entries
                .filter_map(|entry| entry.inspect_err(|_| all = false).ok())
                .collect();
            (known, all)
        }
        Err(error) => {
            let none = matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
            (Vec::new(), none)
        }
    }
}

/// The copies of the file at `path` that have a lock and are not there: what
/// a crash between the two leaves, or a copy removed by hand.
pub fn locks_alone(path: &Path) -> Vec<PathBuf> {
    entries(path)
        .0
        .into_iter()
        .filter_map(|entry| {
            let name = entry.file_name();
            let copy = entry
                .path()
                .with_file_name(name.to_str()?.strip_suffix(".lock")?);
            let alone = is_looked_for(&copy) && std::fs::symlink_metadata(&copy).is_err();
            alone.then_some(copy)
        })
        .collect()
}

/// The time in `name`, where that is the name of a copy beside the file's own.
fn time_in(name: &std::ffi::OsStr) -> Option<u64> {
    let time = name
        .to_str()?
        .strip_prefix("recovery.earlier-")?
        .strip_suffix(".json")?;
    let digits = !time.is_empty() && time.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| time.parse().ok()).flatten()
}

/// Whether the copy at `copy` has a name that is looked for as the file
/// opens; one set aside as unreadable has not.
pub fn is_looked_for(copy: &Path) -> bool {
    copy.file_name()
        .is_some_and(|name| name == COPY || time_in(name).is_some())
}

/// What reading a copy came to (#1106, #1116).
#[derive(Debug, PartialEq, Eq)]
pub enum Reading {
    /// What it holds, or its length when it is larger than the core reads a
    /// copy (SD14), refused unread.
    Read(af_files::Capped),
    /// Not there.
    Gone,
    /// There, but not read just now, as one held open by another program (an
    /// antivirus scan, a sync client), or not known to be lasting: left
    /// where it is, untouched, to be read when the file is next opened.
    NotRead,
    /// There, but proven never to be read (a folder under its name, data
    /// not to be read): set aside as one the core cannot read is (R7).
    Unreadable,
}

/// What the copy at `copy` holds, if it can be read, and whether it is
/// gone, not read just now, or not to be read when it cannot.
fn read(copy: &Path) -> Reading {
    match af_files::read_capped(copy, af_api::RECOVERY_BYTES_MAX) {
        Ok(read) => Reading::Read(read),
        Err(error) if crate::saving::gone(&error) => Reading::Gone,
        Err(error) if lasting(copy, &error) => Reading::Unreadable,
        Err(_) => Reading::NotRead,
    }
}

/// Whether a read of the copy at `copy` failed for good, so that the copy
/// may be set aside (R7): only when that is proven, a folder under its name
/// or anything else that is no regular file, as the system says of the path
/// and not of the error, or data not to be read. Anything else may pass, a
/// denied access too (5 on Windows, which a file being deleted or held a
/// moment gives), and leaves the copy where it is (#1116).
pub fn lasting(copy: &Path, error: &std::io::Error) -> bool {
    use std::io::ErrorKind;
    matches!(
        error.kind(),
        ErrorKind::IsADirectory | ErrorKind::InvalidData
    ) || std::fs::metadata(copy).is_ok_and(|meta| !meta.is_file())
}

/// What the earlier copy at `aside` holds, if it can be read, and whether it
/// is gone, not read just now, or not to be read when it cannot (#1106).
pub fn read_earlier(aside: &Path) -> Reading {
    read(aside)
}

/// Sets aside an earlier copy beside the file at `path` that the core
/// cannot read, as `set_aside` does the copy (R7): it is not offered again.
pub fn set_aside_unreadable(path: &Path, aside: &Path, now: u64) -> Option<PathBuf> {
    let folder = working_folder(path)?;
    set_aside_as(aside, &folder, "unreadable", now)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keeps `bytes` as the copy of the file at `path`, over the one there.
    fn keep(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        if let Some(copy) = copy_path(path) {
            let _ = std::fs::remove_file(copy);
        }
        keep_new(path, bytes, 0, |_| true).map(drop)
    }

    /// The copy of the file at `path`, removed.
    fn remove(path: &Path) {
        assert!(copy_path(path).is_some_and(|copy| remove_copy(&copy).is_ok()));
    }

    fn scratch(test: &str) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("af-desktop-recovery-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        assert!(std::fs::create_dir_all(&directory).is_ok());
        directory
    }

    #[test]
    fn the_working_folder_is_beside_the_file_and_named_after_it() {
        let path = Path::new("cases").join("brake-system.sacm");
        assert_eq!(
            working_folder(&path),
            Some(Path::new("cases").join("brake-system.sacm.af"))
        );
        assert_eq!(
            copy_path(&path),
            Some(
                Path::new("cases")
                    .join("brake-system.sacm.af")
                    .join("recovery.json")
            )
        );
    }

    #[test]
    fn a_copy_is_kept_found_and_removed_with_its_folder() {
        let directory = scratch("keep");
        let file = directory.join("case.sacm.xmi");
        assert!(keep(&file, b"first").is_ok());
        assert!(keep(&file, b"second").is_ok());
        assert_eq!(
            find(&file),
            Reading::Read(af_files::Capped::Bytes(b"second".to_vec()))
        );
        // Nothing else is left in the folder by writing it whole.
        let entries = std::fs::read_dir(directory.join("case.sacm.xmi.af"))
            .map(|entries| entries.count())
            .unwrap_or_default();
        assert_eq!(entries, 1);
        remove(&file);
        assert_eq!(find(&file), Reading::Gone);
        assert!(!directory.join("case.sacm.xmi.af").exists());
        // Removing what is not there is nothing.
        remove(&file);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_new_copy_takes_the_first_free_name_and_the_place_of_none() {
        let directory = scratch("keep-new");
        let file = directory.join("case.sacm.xmi");
        let folder = directory.join("case.sacm.xmi.af");
        let expected = [
            "recovery.json",
            "recovery.earlier-7.json",
            "recovery.earlier-8.json",
        ];
        for (n, name) in expected.iter().enumerate() {
            let kept = keep_new(&file, &[n as u8], 7, |_| true);
            assert_eq!(kept.ok(), Some(folder.join(name)));
        }
        for (n, name) in expected.iter().enumerate() {
            assert_eq!(std::fs::read(folder.join(name)).ok(), Some(vec![n as u8]));
        }
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_folder_that_holds_more_than_the_copy_stays() {
        let directory = scratch("stays");
        let file = directory.join("case.sacm.xmi");
        assert!(keep(&file, b"copy").is_ok());
        let other = directory.join("case.sacm.xmi.af").join("draft.sacm");
        assert!(std::fs::write(&other, b"draft").is_ok());
        remove(&file);
        assert_eq!(find(&file), Reading::Gone);
        assert!(other.exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_set_aside_is_kept_and_not_found_again() {
        let directory = scratch("aside");
        let file = directory.join("case.sacm.xmi");
        assert!(keep(&file, b"unreadable").is_ok());
        let aside = set_aside(&file, 42);
        assert_eq!(
            aside,
            Some(
                directory
                    .join("case.sacm.xmi.af")
                    .join("recovery.unreadable-42.json")
            )
        );
        assert_eq!(find(&file), Reading::Gone);
        // Removing the copy leaves the one set aside, and so the folder.
        remove(&file);
        assert!(aside.is_some_and(|aside| std::fs::read(aside).is_ok_and(|b| b == b"unreadable")));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn an_earlier_copy_set_aside_is_never_written_over() {
        let directory = scratch("earlier");
        let file = directory.join("case.sacm.xmi");
        assert!(keep(&file, b"theirs").is_ok());
        let aside = set_aside_earlier(&file, 7);
        assert_eq!(
            aside,
            Some(
                directory
                    .join("case.sacm.xmi.af")
                    .join("recovery.earlier-7.json")
            )
        );
        assert_eq!(find(&file), Reading::Gone);
        // Another in the same millisecond is not moved over it: it has the
        // next time.
        assert!(keep(&file, b"second").is_ok());
        let second = set_aside_earlier(&file, 7);
        assert!(
            second
                .as_ref()
                .is_some_and(|at| at.ends_with("recovery.earlier-8.json"))
        );
        assert_eq!(
            second.map(|at| read(&at)),
            Some(Reading::Read(af_files::Capped::Bytes(b"second".to_vec())))
        );
        assert!(aside.is_some_and(|aside| std::fs::read(aside).is_ok_and(|b| b == b"theirs")));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn earlier_copies_are_listed_newest_first_and_nothing_else() {
        let directory = scratch("listed");
        let file = directory.join("case.sacm.xmi");
        assert_eq!(earlier_copies(&file), (Vec::new(), true));
        let folder = directory.join("case.sacm.xmi.af");
        assert!(std::fs::create_dir_all(&folder).is_ok());
        for name in [
            "recovery.earlier-9.json",
            "recovery.earlier-100.json",
            "recovery.earlier-20.json",
            "recovery.json",
            "recovery.unreadable-500.json",
            "recovery.earlier-.json",
            "recovery.earlier-7x.json",
            "draft.sacm",
        ] {
            assert!(std::fs::write(folder.join(name), b"x").is_ok());
        }
        assert_eq!(
            earlier_copies(&file).0,
            vec![
                folder.join("recovery.earlier-100.json"),
                folder.join("recovery.earlier-20.json"),
                folder.join("recovery.earlier-9.json"),
            ]
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn an_unreadable_earlier_copy_is_set_aside_beside_one_of_the_same_time() {
        let directory = scratch("unreadable-same-time");
        let file = directory.join("case.sacm.xmi");
        assert!(keep(&file, b"own").is_ok());
        assert!(set_aside(&file, 9).is_some());
        assert!(keep(&file, b"earlier").is_ok());
        let Some(aside) = set_aside_earlier(&file, 1) else {
            panic!("not set aside");
        };
        let folder = directory.join("case.sacm.xmi.af");
        assert_eq!(
            set_aside_unreadable(&file, &aside, 9),
            Some(folder.join("recovery.unreadable-10.json"))
        );
        assert!(!aside.exists());
        assert!(
            std::fs::read(folder.join("recovery.unreadable-9.json")).is_ok_and(|b| b == b"own")
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_copy_is_set_aside_only_when_its_read_failed_for_good() {
        use std::io::{Error, ErrorKind};
        let directory = scratch("lasting");
        let file = directory.join("recovery.json");
        assert!(std::fs::write(&file, b"{}").is_ok());
        // Proven: a folder under its name, data not to be read (R7).
        assert!(lasting(
            &directory,
            &Error::from(ErrorKind::PermissionDenied)
        ));
        assert!(lasting(&file, &Error::from(ErrorKind::IsADirectory)));
        assert!(lasting(&file, &Error::from(ErrorKind::InvalidData)));
        // What is no regular file is known by the path: an error of that
        // kind, which a driver may give too, proves nothing of a file.
        assert!(lasting(&directory, &Error::from(ErrorKind::InvalidInput)));
        assert!(!lasting(&file, &Error::from(ErrorKind::InvalidInput)));
        // Anything else may pass, and leaves it where it is (#1116): held,
        // locked, busy, or a denied access, as a file being deleted gives.
        assert!(!lasting(&file, &Error::from(ErrorKind::PermissionDenied)));
        assert!(!lasting(&file, &Error::from(ErrorKind::WouldBlock)));
        assert!(!lasting(&file, &Error::from(ErrorKind::ResourceBusy)));
        assert!(!lasting(&file, &Error::from(ErrorKind::Other)));
        if cfg!(windows) {
            assert!(
                !lasting(&file, &Error::from_raw_os_error(32)),
                "sharing violation"
            );
            assert!(
                !lasting(&file, &Error::from_raw_os_error(33)),
                "lock violation"
            );
            assert!(
                !lasting(&file, &Error::from_raw_os_error(5)),
                "access denied"
            );
        }
        let _ = std::fs::remove_dir_all(&directory);
    }
}
