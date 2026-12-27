//! Which recovery copies are of a window at work (#1828): each window holds
//! a lock beside its copy, `<copy>.lock`, for as long as the copy is its own.
//! The system lets go of it however the window ends, so a copy whose lock is
//! free is one a crash left, and is offered; one whose lock is held is
//! another window's, and is let be. Where that cannot be told, on a file
//! system without locks or in a folder that cannot be written, a copy is
//! kept as without one, and one found is offered and not taken over.

use std::fs::{File, OpenOptions, TryLockError};
use std::hash::{BuildHasher as _, Hasher as _};
use std::path::{Path, PathBuf};

/// How often a lock file replaced as it is opened is opened again.
const TRIES: usize = 8;

/// The longest a lock file is made, in bytes: its length is its holder's mark.
const MARKS: u64 = 60_000;

/// What asking for a copy's lock came to.
pub(crate) enum Asked {
    /// It is this window's now, and was no window's before.
    Ours(CopyLock),
    /// Another window holds it.
    Theirs,
    /// Not known: there are no locks here, or not now.
    Unclear,
}

/// A copy's lock, held. Dropped, the lock file goes, and the copy's folder
/// if that is empty then; the copy is to be removed before, or left for
/// another window to find.
pub(crate) struct CopyLock {
    copy: PathBuf,
    path: PathBuf,
    /// `None` once it is let go of.
    file: Option<File>,
    /// The length this window gave the file last.
    mark: u64,
}

/// What a check of a lock says.
#[derive(PartialEq)]
enum Proof {
    /// The file under the name is the one locked, and the lock keeps others out.
    Holds,
    /// Another file is under the name, or none.
    Replaced,
    /// The lock keeps nobody out.
    NoLock,
}

/// Where the lock of the copy at `copy` is.
pub(crate) fn lock_path(copy: &Path) -> PathBuf {
    let mut path = copy.as_os_str().to_owned();
    path.push(".lock");
    PathBuf::from(path)
}

/// Opens the lock file at `path`, made if it is not there: whether it was
/// made now, with it. Never through a link, nor what is no file.
fn open(path: &Path) -> std::io::Result<(File, bool)> {
    let made = OpenOptions::new().write(true).create_new(true).open(path);
    match made {
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            if !std::fs::symlink_metadata(path)?.is_file() {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
            Ok((OpenOptions::new().write(true).open(path)?, false))
        }
        made => Ok((made?, true)),
    }
}

/// A length for a lock file that another window is not known to choose.
fn new_mark() -> u64 {
    let seed = std::collections::hash_map::RandomState::new();
    1 + seed.build_hasher().finish() % MARKS
}

/// Asks for the lock of the copy at `copy`, without waiting for it.
pub(crate) fn ask(copy: &Path) -> Asked {
    let path = lock_path(copy);
    for _ in 0..TRIES {
        let (file, made) = match open(&path) {
            Ok(opened) => opened,
            // Gone between the two looks at it.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Asked::Unclear,
        };
        let locked = file.try_lock();
        let mut lock = CopyLock {
            copy: copy.to_owned(),
            path: path.clone(),
            file: Some(file),
            mark: 0,
        };
        let proof = match locked {
            Err(TryLockError::WouldBlock) => {
                lock.let_go();
                return Asked::Theirs;
            }
            Err(TryLockError::Error(_)) => Ok(Proof::NoLock),
            Ok(()) => lock.prove(),
        };
        match proof {
            Ok(Proof::Holds) => return Asked::Ours(lock),
            // Another window removed it, its own, as this one opened it: the
            // lock is of a file nobody finds any more.
            Ok(Proof::Replaced) => lock.let_go(),
            Ok(Proof::NoLock) | Err(_) => {
                lock.let_go();
                // Nothing is left where it is of no use; one that was there is not this window's to remove.
                if made {
                    let _ = std::fs::remove_file(&path);
                }
                return Asked::Unclear;
            }
        }
    }
    Asked::Unclear
}

impl CopyLock {
    pub(crate) fn is_of(&self, copy: &Path) -> bool {
        self.copy == copy
    }

    /// Lets go of the lock and leaves its file, which may be another's now.
    pub(crate) fn let_go(&mut self) {
        self.file = None;
    }

    /// Whether the file locked is the one under its name, as two windows
    /// could each hold a lock where one had removed the file the other opened:
    /// a length given to the one is seen on the other, twice, as another
    /// window's file could have the first by chance. And whether the lock
    /// keeps out another who asks: some file systems grant every one.
    fn prove(&mut self) -> std::io::Result<Proof> {
        let Some(file) = &self.file else {
            return Ok(Proof::NoLock);
        };
        for _ in 0..2 {
            let before = self.mark;
            self.mark = std::iter::repeat_with(new_mark)
                .find(|mark| *mark != before)
                .unwrap_or(1);
            file.set_len(self.mark)?;
            if !self.marked() {
                return Ok(Proof::Replaced);
            }
        }
        Ok(self.keeps_out())
    }

    /// Whether the file under the name has this window's mark.
    fn marked(&self) -> bool {
        std::fs::symlink_metadata(&self.path)
            .is_ok_and(|there| there.is_file() && there.len() == self.mark)
    }

    fn keeps_out(&self) -> Proof {
        let again = OpenOptions::new().write(true).open(&self.path);
        match again.map(|again| again.try_lock()) {
            Ok(Err(TryLockError::WouldBlock)) => Proof::Holds,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Proof::Replaced,
            _ => Proof::NoLock,
        }
    }

    /// Whether it is held still: a network drive lets go of it as the
    /// computer sleeps, and the file may have been removed by hand.
    pub(crate) fn holds(&self) -> bool {
        self.file.is_some() && self.marked() && self.keeps_out() == Proof::Holds
    }
}

impl Drop for CopyLock {
    fn drop(&mut self) {
        // Removed while it is held, so that whoever finds it gone, or opens a
        // new one, finds it no window's.
        if self.file.is_some() && self.holds() {
            let _ = std::fs::remove_file(&self.path);
            self.let_go();
            crate::recovery::remove_folder(&self.copy);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn scratch(test: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("af-desktop-lock-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        assert!(std::fs::create_dir_all(&folder).is_ok());
        folder
    }

    fn ours(copy: &Path) -> CopyLock {
        match ask(copy) {
            Asked::Ours(lock) => lock,
            Asked::Theirs => panic!("theirs"),
            Asked::Unclear => panic!("unclear"),
        }
    }

    #[test]
    fn a_lock_is_one_windows_and_its_file_and_empty_folder_go_with_it() {
        let folder = scratch("one");
        let copy = folder.join("recovery.json");
        let lock = ours(&copy);
        assert!(lock.holds());
        assert!(matches!(ask(&copy), Asked::Theirs));
        assert!(lock.holds(), "asked for, it is held still");
        drop(lock);
        assert!(!folder.exists());
        // One a crash left is free, and goes with the next that held it.
        assert!(std::fs::create_dir_all(&folder).is_ok());
        assert!(std::fs::write(lock_path(&copy), b"left").is_ok());
        let lock = ours(&copy);
        assert!(std::fs::write(&copy, b"copy").is_ok());
        drop(lock);
        assert!(!lock_path(&copy).exists() && copy.exists());
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// A lock file removed as another opens it leaves that one a lock of a
    /// file nobody finds: it is not taken for the copy's.
    #[test]
    fn a_lock_of_a_file_that_was_replaced_is_no_lock() {
        let folder = scratch("replaced");
        let copy = folder.join("recovery.json");
        let path = lock_path(&copy);
        let (file, made) = open(&path).unwrap_or_else(|error| panic!("setup: {error}"));
        assert!(made && file.try_lock().is_ok());
        let mut late = CopyLock {
            copy: copy.clone(),
            path: path.clone(),
            file: Some(file),
            mark: 0,
        };
        assert!(std::fs::remove_file(&path).is_ok());
        let first = ours(&copy);
        assert!(matches!(late.prove(), Ok(Proof::Replaced)));
        assert!(!late.holds());
        drop(late);
        assert!(first.holds(), "the one that is gone took nothing with it");
        assert!(matches!(ask(&copy), Asked::Theirs));
        drop(first);
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// Asked for and given up by many at once, it is never two's.
    #[test]
    fn a_lock_is_never_two_windows_at_once() {
        let folder = scratch("many");
        let copy = folder.join("recovery.json");
        // Keeps the folder, as the copy of a window would.
        assert!(std::fs::write(folder.join("other"), b"").is_ok());
        let (holders, taken) = (AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|threads| {
            for _ in 0..8 {
                threads.spawn(|| {
                    for _ in 0..150 {
                        if let Asked::Ours(lock) = ask(&copy) {
                            assert_eq!(holders.fetch_add(1, Ordering::SeqCst), 0);
                            taken.fetch_add(1, Ordering::SeqCst);
                            std::thread::yield_now();
                            holders.fetch_sub(1, Ordering::SeqCst);
                            drop(lock);
                        }
                    }
                });
            }
        });
        assert!(taken.into_inner() > 0);
        assert!(!lock_path(&copy).exists());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn where_no_lock_can_be_made_it_is_unclear() {
        let folder = scratch("none");
        let copy = folder.join("recovery.json");
        assert!(std::fs::create_dir_all(lock_path(&copy)).is_ok());
        assert!(matches!(ask(&copy), Asked::Unclear));
        assert!(lock_path(&copy).is_dir());
        assert!(matches!(
            ask(&folder.join("gone").join("recovery.json")),
            Asked::Unclear
        ));
        let _ = std::fs::remove_dir_all(&folder);
    }
}
