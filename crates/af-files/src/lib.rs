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

/// What a file read whole up to a cap held (SD14).
#[derive(Debug, PartialEq, Eq)]
pub enum Capped {
    /// All of it: at most the cap.
    Bytes(Vec<u8>),
    /// More than the cap, refused: its length, or, for a file that grew
    /// past the cap after its length was read (or a pipe, which has none),
    /// the bytes read before the read stopped, the cap and one more.
    TooLarge(u64),
}

/// Reads the file at `path` whole if it holds at most `cap` bytes (SD14).
/// Its length is read first, and a file plainly too large is refused before
/// anything is read; then at most `cap` and one more byte are read, so a
/// file that grows past the cap after its length was read, or one that
/// reports no useful length, is refused too, never read without end.
///
/// # Errors
///
/// What the system refused: opening or reading the file.
pub fn read_capped(path: &Path, cap: u64) -> std::io::Result<Capped> {
    let mut file = std::fs::File::open(path)?;
    let length = file.metadata()?.len();
    read_bounded(&mut file, length, cap)
}

/// What `reader`, of `length` bytes as last known, holds, refused beyond
/// `cap` (SD14): the length checked first, then at most `cap + 1` bytes read.
fn read_bounded(reader: &mut impl std::io::Read, length: u64, cap: u64) -> std::io::Result<Capped> {
    use std::io::Read as _;
    if length > cap {
        return Ok(Capped::TooLarge(length));
    }
    // The length is only what it was: the space is set aside for that, and
    // the read itself is what stops at the cap.
    let mut bytes = Vec::with_capacity(usize::try_from(length).unwrap_or(0));
    reader.take(cap.saturating_add(1)).read_to_end(&mut bytes)?;
    let read = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if read > cap {
        return Ok(Capped::TooLarge(read));
    }
    Ok(Capped::Bytes(bytes))
}

/// What [`read_here`] found at a path.
#[derive(Debug, PartialEq, Eq)]
pub enum Here {
    /// Nothing is there.
    Nothing,
    /// A regular file, and what it holds.
    File(Vec<u8>),
    /// A regular file of more than the cap, not read (or not read past the
    /// cap and one more byte), and its length as [`Capped::TooLarge`] gives it.
    TooLarge(u64),
    /// A link or another reparse point: not followed, not read.
    Link,
}

/// Reads the file at `path` itself, never through a link: opened without
/// following a final link (`O_NOFOLLOW` on Unix, the reparse point itself on
/// Windows), checked to be a regular file from the handle opened, and read
/// from that handle, at most `cap` bytes of it, as [`read_capped`] reads
/// (SD14). For a path checked just before it is read, such as af-mcp's
/// report in an allowed folder (MF3), so that a link put there since leads
/// nowhere else.
///
/// # Errors
///
/// What the system refused, and `InvalidInput` for a folder or anything
/// else not a regular file or a link.
pub fn read_here(path: &Path, cap: u64) -> std::io::Result<Here> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, FILE_FLAG_OPEN_REPARSE_POINT);
    let mut file = match options.open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Here::Nothing),
        // On Unix a final link is refused by the open (ELOOP, or EMLINK on
        // some systems): told by what is there, never followed.
        Err(error) => {
            return match std::fs::symlink_metadata(path) {
                Ok(found) if found.file_type().is_symlink() => Ok(Here::Link),
                _ => Err(error),
            };
        }
    };
    let found = file.metadata()?;
    if found.file_type().is_symlink() {
        return Ok(Here::Link);
    }
    if !found.is_file() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    Ok(match read_bounded(&mut file, found.len(), cap)? {
        Capped::Bytes(bytes) => Here::File(bytes),
        Capped::TooLarge(length) => Here::TooLarge(length),
    })
}

/// Opens a reparse point itself, a link or junction, not what it names
/// (`winbase.h`).
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

#[cfg(test)]
mod tests {
    use super::{Capped, Here, read_bounded, read_capped, read_here, replace_whole, write_whole};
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

    #[test]
    fn a_file_is_read_where_it_is_never_through_a_link() {
        let folder = scratch("read-here");
        let file = folder.join("case.review.json");
        assert_eq!(read_here(&file, 6).ok(), Some(Here::Nothing));
        assert!(std::fs::write(&file, b"report").is_ok());
        assert_eq!(
            read_here(&file, 6).ok(),
            Some(Here::File(b"report".to_vec()))
        );
        assert!(read_here(&folder, 6).is_err(), "a folder is not read");
        let link = folder.join("linked.review.json");
        if !link_file(&file, &link) {
            eprintln!(
                "no symbolic link made: skipped (Windows gives the right only to some users)"
            );
            let _ = std::fs::remove_dir_all(&folder);
            return;
        }
        assert_eq!(read_here(&link, 6).ok(), Some(Here::Link));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_file_over_its_cap_is_refused_and_one_at_it_read() {
        let folder = scratch("capped");
        let file = folder.join("case.sacm");
        assert!(std::fs::write(&file, b"123456").is_ok());
        assert_eq!(
            read_capped(&file, 6).ok(),
            Some(Capped::Bytes(b"123456".to_vec()))
        );
        assert_eq!(read_capped(&file, 5).ok(), Some(Capped::TooLarge(6)));
        // Read where it is, the same cap.
        assert_eq!(read_here(&file, 5).ok(), Some(Here::TooLarge(6)));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_file_that_grows_past_its_cap_after_its_length_was_read_is_refused() {
        use std::io::Write as _;
        let folder = scratch("grows");
        let file = folder.join("case.sacm");
        assert!(std::fs::write(&file, b"1234").is_ok());
        let mut opened = std::fs::File::open(&file).unwrap_or_else(|error| panic!("{error}"));
        let length = opened
            .metadata()
            .map(|found| found.len())
            .unwrap_or_default();
        assert_eq!(length, 4);
        // Another program writes on between the length and the read.
        let mut writer = std::fs::OpenOptions::new()
            .append(true)
            .open(&file)
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(writer.write_all(b"5678").is_ok());
        drop(writer);
        assert_eq!(
            read_bounded(&mut opened, length, 6).ok(),
            Some(Capped::TooLarge(7)),
            "read no further than the cap and one byte"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn what_reports_no_length_is_read_only_to_its_cap() {
        // A pipe, or a special file, says its length is 0.
        let mut stream = std::io::Read::take(std::io::repeat(b'x'), 5000);
        assert_eq!(
            read_bounded(&mut stream, 0, 1024).ok(),
            Some(Capped::TooLarge(1025))
        );
    }

    /// What must not be read.
    struct Unread;

    impl std::io::Read for Unread {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            panic!("read");
        }
    }

    #[test]
    fn a_file_known_too_large_is_not_read() {
        assert_eq!(
            read_bounded(&mut Unread, 100, 5).ok(),
            Some(Capped::TooLarge(100))
        );
    }
}
