//! Which recovery copies are of a window at work (#1828): each window holds
//! a lock beside its copy, `<copy>.lock`, for as long as the copy is its own.
//! The system lets go of it however the window ends, so a copy whose lock is
//! free is one a crash left, and is offered; one whose lock is held is
//! another window's, and is let be. Where that cannot be told, on a file
//! system without locks or in a folder that cannot be written, a copy is
//! kept as without one, and one found is offered and not taken over.
//!
//! A lock file is empty, and nothing is ever written to one: what is found
//! under its name may be the user's, a second name of the case among them. It
//! is locked only where it is a regular file that holds nothing, opened to
//! read alone. What is left: an empty file of the user's under that name is
//! taken for one a crash left, and that name of it removed; and a lock file
//! replaced by hand between the last look at it and its removal, two steps
//! next to each other, is removed as this window's. No window replaces one:
//! it is removed only while it is held.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

/// How often a lock file replaced as it is opened is opened again.
const TRIES: usize = 8;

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
}

/// What a check of a lock says.
#[derive(Debug, PartialEq)]
enum Proof {
    /// The file under the name is the one locked, and the lock keeps others out.
    Holds,
    /// Another file is under the name, or none.
    Replaced,
    /// The lock keeps nobody out, or that cannot be told.
    NoLock,
}

/// Where the lock of the copy at `copy` is.
pub(crate) fn lock_path(copy: &Path) -> PathBuf {
    let mut path = copy.as_os_str().to_owned();
    path.push(".lock");
    PathBuf::from(path)
}

/// Opens the lock file at `path`, made if nothing is there: whether it was
/// made now, with it.
fn open(path: &Path) -> std::io::Result<(File, bool)> {
    let made = OpenOptions::new().write(true).create_new(true).open(path);
    match made {
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            Ok((af_files::open_empty(path)?, false))
        }
        made => Ok((made?, true)),
    }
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
        };
        let proof = match &locked {
            Err(TryLockError::WouldBlock) => {
                lock.let_go();
                return Asked::Theirs;
            }
            Err(TryLockError::Error(_)) => Proof::NoLock,
            Ok(()) => lock.proof(),
        };
        match proof {
            Proof::Holds => {
                // One a crash left is made anew, so that no window whose lock
                // of it was lost, as a network drive may lose one, takes this
                // window's for its own. Where it cannot be removed it is used.
                if made || std::fs::remove_file(&path).is_err() {
                    return Asked::Ours(lock);
                }
                lock.let_go();
            }
            // Another window removed it, its own, as this one opened it: the
            // lock is of a file nobody finds any more.
            Proof::Replaced => lock.let_go(),
            Proof::NoLock => {
                // Nothing is left where it is of no use: this window's own,
                // which no other can hold where there are no locks. Any other
                // is left for the next opening.
                let none = matches!(&locked, Err(TryLockError::Error(error))
                    if error.kind() == std::io::ErrorKind::Unsupported);
                if made && (locked.is_ok() || none) {
                    lock.remove_unused();
                }
                lock.let_go();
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

    /// Removes the file made here, of no use as a lock, unless it is
    /// another's by now or something was written to it.
    fn remove_unused(&self) {
        if self.is_named() && af_files::open_empty(&self.path).is_ok() {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    /// Whether the file locked is the one under its name.
    fn is_named(&self) -> bool {
        let named = self.file.as_ref();
        named.is_some_and(|file| af_files::is_at(file, &self.path).unwrap_or(false))
    }

    /// Whether the file locked is the one under its name, as two windows
    /// could each hold a lock where one had removed the file the other opened;
    /// and whether the lock keeps out another who asks: some file systems
    /// grant every one.
    fn proof(&self) -> Proof {
        let Some(file) = &self.file else {
            return Proof::NoLock;
        };
        match af_files::is_at(file, &self.path) {
            Ok(true) => {}
            Ok(false) => return Proof::Replaced,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Proof::Replaced,
            Err(_) => return Proof::NoLock,
        }
        match af_files::open_empty(&self.path).map(|again| again.try_lock()) {
            Ok(Err(TryLockError::WouldBlock)) => Proof::Holds,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Proof::Replaced,
            _ => Proof::NoLock,
        }
    }

    /// Whether it is held still: a network drive lets go of it as the
    /// computer sleeps, and the file may have been removed by hand.
    pub(crate) fn holds(&self) -> bool {
        self.proof() == Proof::Holds
    }
}

impl Drop for CopyLock {
    fn drop(&mut self) {
        // Removed while it is held, so that whoever finds it gone, or opens a
        // new one, finds it no window's.
        if self.holds() && self.is_named() {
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
        assert!(std::fs::write(lock_path(&copy), b"").is_ok());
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
        let late = CopyLock {
            copy: copy.clone(),
            path: path.clone(),
            file: Some(file),
        };
        assert!(std::fs::remove_file(&path).is_ok());
        let first = ours(&copy);
        assert!(late.proof() == Proof::Replaced);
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

    /// A lock that was lost and is another window's by now, on the file this
    /// window had, is not taken for this one's (Codex, #1828).
    #[test]
    fn a_lock_lost_and_taken_by_another_is_not_held() {
        let folder = scratch("lost");
        let copy = folder.join("recovery.json");
        let first = ours(&copy);
        // As a network drive loses it: the file there, and still open.
        assert!(
            first
                .file
                .as_ref()
                .is_some_and(|file| file.unlock().is_ok())
        );
        let second = ours(&copy);
        assert!(second.holds());
        assert!(!first.holds(), "it is the other's");
        drop(first);
        assert!(second.holds(), "nor does it take the other's with it");
        assert!(matches!(ask(&copy), Asked::Theirs));
        drop(second);
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// A file made here, and written to by another program before it was of
    /// use, is that program's (Codex, #1828).
    #[test]
    fn a_file_made_here_and_written_to_since_is_left() {
        let folder = scratch("written-to");
        let copy = folder.join("recovery.json");
        let path = lock_path(&copy);
        let (file, made) = open(&path).unwrap_or_else(|error| panic!("setup: {error}"));
        assert!(made);
        let lock = CopyLock {
            copy: copy.clone(),
            path: path.clone(),
            file: Some(file),
        };
        assert!(std::fs::write(&path, b"theirs").is_ok());
        lock.remove_unused();
        drop(lock);
        assert_eq!(std::fs::read(&path).ok().as_deref(), Some(&b"theirs"[..]));
        assert!(std::fs::write(&path, b"").is_ok());
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// What has a lock's name and holds anything is not a lock: it is the
    /// user's, a second name of the case among them, and stays as it is.
    #[test]
    fn a_file_that_holds_anything_is_no_lock_and_is_left_as_it_is() {
        let folder = scratch("theirs");
        let copy = folder.join("recovery.json");
        let users = folder.join("case.sacm.xmi");
        assert!(std::fs::write(&users, b"the case").is_ok());
        assert!(std::fs::hard_link(&users, lock_path(&copy)).is_ok());
        let kept = std::fs::File::open(&users);
        assert!(matches!(ask(&copy), Asked::Unclear));
        drop(kept);
        for path in [users, lock_path(&copy)] {
            assert_eq!(std::fs::read(path).ok().as_deref(), Some(&b"the case"[..]));
        }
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
