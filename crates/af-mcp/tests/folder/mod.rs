//! A folder of a test's own in the temporary folder, removed as the test
//! ends, passed or failed (#1845).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long a folder is tried again: Windows holds a program's file for a
/// moment after the program has ended, as a virus scanner does a new one.
const PATIENCE: Duration = Duration::from_secs(10);

/// The folder, removed when this is dropped. Declare it before what is
/// started from it or writes in it: a test's variables are dropped last
/// first, and Windows removes no folder a program runs from. One that
/// cannot be removed fails the test, so that none is left unseen.
pub struct Folder(PathBuf);

impl Folder {
    /// `af-mcp-<test>-<process>`, not made yet: what an earlier process of
    /// the same number left there is removed.
    pub fn new(test: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("af-mcp-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        Self(folder)
    }
}

impl std::ops::Deref for Folder {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Folder {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let started = Instant::now();
        loop {
            match std::fs::remove_dir_all(&self.0) {
                Ok(()) => return,
                Err(error) if error.kind() == ErrorKind::NotFound => return,
                Err(_) if started.elapsed() < PATIENCE => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                // The test has failed already, and says why.
                Err(_) if std::thread::panicking() => return,
                Err(error) => panic!("{} is left behind: {error}", self.0.display()),
            }
        }
    }
}
