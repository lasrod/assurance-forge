//! The recovery copy on disk: the working folder beside the file (plan
//! decision R4), `<file name>.af/`, and the copy in it, `recovery.json`.
//!
//! The copy's bytes are the core's (`Core::recovery_copy`); this only puts
//! them on disk whole or not at all, finds them again, removes them, and
//! sets aside a copy the core cannot read (R7) or one another session left
//! beside a file this one saved over (#1062), and lists, puts back and
//! removes those earlier copies when the file is opened again (#1088). The
//! folder is made with the first copy and removed when it is empty again,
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

/// Whether a copy is beside the file at `path`, or may be: only where the
/// system says that none is there may one be written or removed without a look.
pub fn copy_there(path: &Path) -> bool {
    copy_path(path).is_some_and(|copy| {
        !std::fs::symlink_metadata(copy).is_err_and(|error| crate::saving::gone(&error))
    })
}

/// Writes the copy of the file at `path`, whole or not at all, making the
/// working folder if it is not there.
///
/// # Errors
///
/// What the system refused: making the folder, or writing the copy.
pub fn keep(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let folder = working_folder(path).ok_or(std::io::ErrorKind::InvalidInput)?;
    std::fs::create_dir_all(&folder)?;
    crate::write_whole(&folder.join(COPY), bytes)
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
    set_aside_as(path, "unreadable", now)
}

/// Sets aside the copy of the file at `path` that another session left,
/// the file's own unsaved work, before this session keeps its copy there
/// (#1062): kept whole, under a name no copy is looked for by. Answers
/// where it now is; `None` when it could not be moved, and then nothing
/// may be written over it.
pub fn set_aside_earlier(path: &Path, now: u64) -> Option<PathBuf> {
    set_aside_as(path, "earlier", now)
}

fn set_aside_as(path: &Path, why: &str, now: u64) -> Option<PathBuf> {
    let folder = working_folder(path)?;
    move_aside(&folder.join(COPY), &folder, why, now)
}

/// Moves `from` to `recovery.<why>-<now>.json` in `folder`.
fn move_aside(from: &Path, folder: &Path, why: &str, now: u64) -> Option<PathBuf> {
    let aside = folder.join(format!("recovery.{why}-{now}.json"));
    // Never over one set aside before at the same time (`now`, by
    // `recent::now`); the check and the move are not one step.
    if aside.exists() {
        return None;
    }
    std::fs::rename(from, &aside).ok()?;
    Some(aside)
}

/// The copies set aside beside the file at `path` by `set_aside_earlier`,
/// each another session's unsaved work for it (#1062), newest first by the
/// time in its name (#1088). A name not of that form is not one.
pub fn earlier_copies(path: &Path) -> Vec<PathBuf> {
    let Some(folder) = working_folder(path) else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return Vec::new();
    };
    let mut found: Vec<(u64, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let time = name
                .to_str()?
                .strip_prefix("recovery.earlier-")?
                .strip_suffix(".json")?;
            if time.is_empty() || !time.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            Some((time.parse().ok()?, entry.path()))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    found.into_iter().map(|(_, path)| path).collect()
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
/// Named for the first free time from `now`: the file's own may have been
/// set aside as unreadable in the same millisecond.
pub fn set_aside_unreadable(path: &Path, aside: &Path, now: u64) -> Option<PathBuf> {
    let folder = working_folder(path)?;
    (now..now.saturating_add(64)).find_map(|time| move_aside(aside, &folder, "unreadable", time))
}

/// Puts the earlier copy at `aside` back as the copy of the file at
/// `path`, once it is restored (#1088): the session's own from then on, as
/// a restored copy is, so the next keep writes over it. Never over a copy
/// that is there: `false`, and both stay.
pub fn put_back(path: &Path, aside: &Path) -> bool {
    let Some(copy) = copy_path(path) else {
        return false;
    };
    // The check and the move are not one step; nothing else writes there
    // while a copy is offered.
    if copy.exists() {
        return false;
    }
    std::fs::rename(aside, copy).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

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
        // Another in the same second is not moved over it, and stays.
        assert!(keep(&file, b"second").is_ok());
        assert_eq!(set_aside_earlier(&file, 7), None);
        assert_eq!(
            find(&file),
            Reading::Read(af_files::Capped::Bytes(b"second".to_vec()))
        );
        assert!(aside.is_some_and(|aside| std::fs::read(aside).is_ok_and(|b| b == b"theirs")));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn earlier_copies_are_listed_newest_first_and_nothing_else() {
        let directory = scratch("listed");
        let file = directory.join("case.sacm.xmi");
        assert_eq!(earlier_copies(&file), Vec::<PathBuf>::new());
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
            earlier_copies(&file),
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

    #[test]
    fn an_earlier_copy_is_put_back_never_over_a_copy_and_removed_alone() {
        let directory = scratch("put-back");
        let file = directory.join("case.sacm.xmi");
        assert!(keep(&file, b"earlier").is_ok());
        let Some(aside) = set_aside_earlier(&file, 3) else {
            panic!("not set aside");
        };
        assert!(keep(&file, b"mine").is_ok());
        // A copy is there: neither moves.
        assert!(!put_back(&file, &aside));
        assert_eq!(
            find(&file),
            Reading::Read(af_files::Capped::Bytes(b"mine".to_vec()))
        );
        assert_eq!(
            read_earlier(&aside),
            Reading::Read(af_files::Capped::Bytes(b"earlier".to_vec()))
        );
        remove(&file);
        assert!(put_back(&file, &aside));
        assert_eq!(
            find(&file),
            Reading::Read(af_files::Capped::Bytes(b"earlier".to_vec()))
        );
        assert!(!aside.exists());
        // Removed, the folder goes once nothing else is in it.
        assert!(keep(&file, b"other").is_ok());
        let Some(aside) = set_aside_earlier(&file, 4) else {
            panic!("not set aside");
        };
        assert!(keep(&file, b"mine").is_ok());
        assert!(remove_copy(&aside).is_ok());
        assert!(!aside.exists());
        assert!(matches!(find(&file), Reading::Read(_)));
        remove(&file);
        assert!(!directory.join("case.sacm.xmi.af").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }
}
