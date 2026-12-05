//! Files for the shells that have a file system: the desktop application
//! and af-mcp. The pure crates do no I/O; this one is only I/O.

use std::io::Write as _;
use std::path::Path;

/// Writes `bytes` to `path` whole or not at all: to a temporary file in the
/// same folder, flushed to disk, then renamed over `path`. On failure the
/// temporary file is removed and `path` is as it was.
///
/// A link is followed: the file it names is the one written, and the link
/// stays. A read-only file is not written. The new file has the old one's
/// permissions.
///
/// # Errors
///
/// What the system refused: creating, writing or renaming the file;
/// `PermissionDenied` for a read-only file.
pub fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let target = match std::fs::canonicalize(path) {
        Ok(target) => target,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => path.to_owned(),
        Err(error) => return Err(error),
    };
    replace_whole(&target, bytes)
}

/// Writes `bytes` to `path` whole or not at all, as [`write_whole`] does,
/// but at `path` itself: a link there is not followed, and is replaced by
/// the file. For a path checked just before it is written, such as af-mcp's
/// report in an allowed folder (MF3), so that a link put there since leads
/// nowhere else.
///
/// The temporary file is always made new: a link waiting at its name is
/// removed, not written through.
///
/// # Errors
///
/// What the system refused: creating, writing or renaming the file;
/// `PermissionDenied` for a read-only file.
pub fn replace_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let existing = std::fs::symlink_metadata(path)
        .ok()
        .filter(std::fs::Metadata::is_file);
    if existing
        .as_ref()
        .is_some_and(|metadata| metadata.permissions().readonly())
    {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    let name = path
        .file_name()
        .ok_or(std::io::ErrorKind::InvalidInput)?
        .to_string_lossy();
    let folder = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let temporary = folder.join(format!(".{name}.af-save-{}", std::process::id()));
    // One left by an earlier save of this process id, or a link put there.
    let _ = std::fs::remove_file(&temporary);
    let written = (|| {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        if let Some(metadata) = &existing {
            std::fs::set_permissions(&temporary, metadata.permissions())?;
        }
        std::fs::rename(&temporary, path)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::{replace_whole, write_whole};
    use std::path::{Path, PathBuf};

    fn scratch(test: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("af-files-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("setup: {error}"));
        folder
    }

    #[test]
    fn a_file_is_written_whole_and_nothing_is_left_beside_it() {
        let folder = scratch("whole");
        let file = folder.join("case.review.json");
        assert!(write_whole(&file, b"first").is_ok());
        assert!(write_whole(&file, b"second").is_ok());
        assert_eq!(std::fs::read(&file).ok(), Some(b"second".to_vec()));
        let names: Vec<_> = std::fs::read_dir(&folder)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(names.len(), 1, "{names:?}");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_read_only_file_is_not_written() {
        let folder = scratch("read-only");
        let file = folder.join("case.review.json");
        assert!(write_whole(&file, b"first").is_ok());
        let mut permissions = std::fs::metadata(&file)
            .map(|metadata| metadata.permissions())
            .unwrap_or_else(|error| panic!("setup: {error}"));
        permissions.set_readonly(true);
        assert!(std::fs::set_permissions(&file, permissions.clone()).is_ok());
        assert_eq!(
            write_whole(&file, b"second").map_err(|error| error.kind()),
            Err(std::io::ErrorKind::PermissionDenied)
        );
        assert_eq!(std::fs::read(&file).ok(), Some(b"first".to_vec()));
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        let _ = std::fs::set_permissions(&file, permissions);
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// A link at `link` to the file `target`. Making one needs a right
    /// Windows gives only some users: false without it.
    fn link_file(target: &Path, link: &Path) -> bool {
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(target, link).is_ok();
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_file(target, link).is_ok();
        linked
    }

    #[test]
    fn a_link_is_replaced_not_written_through() {
        let folder = scratch("replace-link");
        let elsewhere = folder.join("elsewhere.json");
        assert!(std::fs::write(&elsewhere, b"kept").is_ok());
        let file = folder.join("case.review.json");
        if !link_file(&elsewhere, &file) {
            eprintln!(
                "no symbolic link made: skipped (Windows gives the right only to some users)"
            );
            let _ = std::fs::remove_dir_all(&folder);
            return;
        }
        assert!(replace_whole(&file, b"report").is_ok());
        assert_eq!(std::fs::read(&elsewhere).ok(), Some(b"kept".to_vec()));
        assert!(
            std::fs::symlink_metadata(&file).is_ok_and(|found| found.file_type().is_file()),
            "the link is replaced by the file"
        );
        assert_eq!(std::fs::read(&file).ok(), Some(b"report".to_vec()));
        // A link waiting at the temporary file's name is not written
        // through either.
        let temporary = folder.join(format!(".case.review.json.af-save-{}", std::process::id()));
        assert!(link_file(&elsewhere, &temporary));
        assert!(write_whole(&file, b"again").is_ok());
        assert_eq!(std::fs::read(&elsewhere).ok(), Some(b"kept".to_vec()));
        assert_eq!(std::fs::read(&file).ok(), Some(b"again".to_vec()));
        assert!(std::fs::symlink_metadata(&temporary).is_err());
        let _ = std::fs::remove_dir_all(&folder);
    }
}
