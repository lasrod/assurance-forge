//! Files for the shells that have a file system: the desktop application
//! and af-mcp. The pure crates do no I/O; this one is only I/O.

pub mod paths;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Writes `bytes` to `path` whole or not at all: to a temporary file in the
/// same folder, flushed to disk, then renamed over `path`. On failure the
/// temporary file is removed and `path` is as it was.
///
/// A link is followed: the file it names is the one written, and the link
/// stays. A read-only file is not written. The new file has the old one's
/// permissions, its mode; on Windows it takes its folder's access list, not the
/// old file's own (#1760).
///
/// # Errors
///
/// What the system refused: creating, writing or renaming the file;
/// `PermissionDenied` for a read-only file.
pub fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    replace_whole(&written_at(path)?, bytes)
}

/// The file a write to `path` replaces: the one a link there names.
fn written_at(path: &Path) -> std::io::Result<PathBuf> {
    match std::fs::canonicalize(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(path.to_owned()),
        target => target,
    }
}

/// What is where a file is to be written, looked at before a refused
/// replacement is tried again ([`write_whole_again`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum There {
    /// What the caller found before the write began.
    AsBefore,
    /// Nothing: a new file loses nothing, as long as nothing is there still.
    Gone,
    /// Not to be told just now: not replaced, and looked at again.
    NotKnown,
    /// Something else, another program's: never replaced.
    Changed,
}

/// [`write_whole`], but on Windows a replacement refused for a moment, as by a
/// virus scanner that holds the file just written (seen for up to 1.5 s,
/// #1828), is tried again, for as long as `within`, which is made
/// shorter by the time that took. `look` is asked before every further try,
/// so that what another program wrote meanwhile is never replaced unseen; nor
/// is what a link put or changed there since leads to, a folder or a
/// read-only file.
///
/// # Errors
///
/// As [`write_whole`]; `AlreadyExists` where something else is there by then.
pub fn write_whole_again(
    path: &Path,
    bytes: &[u8],
    within: &mut Duration,
    mut look: impl FnMut() -> There,
) -> std::io::Result<()> {
    let target = written_at(path)?;
    put_with(
        &target,
        |file| file.write_all(bytes),
        |temporary, target| {
            let look = || match look() {
                There::AsBefore if written_at(path).is_ok_and(|now| now != target) => {
                    There::Changed
                }
                there => there,
            };
            replace_again(temporary, target, within, look, |from, to| {
                std::fs::rename(from, to)
            })
        },
    )
}

/// [`write_whole_again`], but at `path` itself, as [`replace_whole`]: a link put
/// there since is not followed, nor replaced once the first try is refused.
/// `look` says also whether `path` is still where the caller found it.
///
/// # Errors
///
/// As [`write_whole_again`].
pub fn replace_whole_again(
    path: &Path,
    bytes: &[u8],
    within: &mut Duration,
    look: impl FnMut() -> There,
) -> std::io::Result<()> {
    put_with(
        path,
        |file| file.write_all(bytes),
        |temporary, path| {
            replace_again(temporary, path, within, look, |from, to| {
                std::fs::rename(from, to)
            })
        },
    )
}

/// The first and the longest pause before a refused replacement is tried again.
const PAUSES: (Duration, Duration) = (Duration::from_millis(20), Duration::from_millis(320));

/// Whether `error`, of a rename over a file, may be gone in a moment:
/// `ERROR_ACCESS_DENIED` and `ERROR_SHARING_VIOLATION`, which Windows gives
/// while another program, or itself, has either file open.
fn may_pass(error: &std::io::Error) -> bool {
    cfg!(windows) && matches!(error.raw_os_error(), Some(5 | 32))
}

/// Gives `temporary` the name `path` by `rename`, tried again as
/// [`write_whole_again`] says.
fn replace_again(
    temporary: &Path,
    path: &Path,
    within: &mut Duration,
    mut look: impl FnMut() -> There,
    mut rename: impl FnMut(&Path, &Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    // One deadline for all of it, the refused tries' own time counted.
    let until = Instant::now() + *within;
    let left = || until.saturating_duration_since(Instant::now());
    let Err(refused) = rename(temporary, path) else {
        return Ok(());
    };
    let done = again_until(temporary, path, left, refused, &mut look, &mut rename);
    *within = left();
    done
}

/// The further tries of [`replace_again`], after `refused`, while any time is
/// `left`.
fn again_until(
    temporary: &Path,
    path: &Path,
    left: impl Fn() -> Duration,
    mut refused: std::io::Error,
    look: &mut impl FnMut() -> There,
    rename: &mut impl FnMut(&Path, &Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let mut pause = PAUSES.0;
    while may_pass(&refused) && !left().is_zero() {
        std::thread::sleep(pause.min(left()));
        pause = (pause * 2).min(PAUSES.1);
        let there = look();
        let named = match there {
            There::Changed => return Err(std::io::ErrorKind::AlreadyExists.into()),
            There::NotKnown => continue,
            // The look itself may have taken long.
            _ if left().is_zero() => break,
            There::Gone => name_new(temporary, path),
            // No other try takes the place of a folder or a read-only file.
            There::AsBefore if !replaceable(path) => break,
            There::AsBefore => rename(temporary, path),
        };
        match named {
            Ok(()) => return Ok(()),
            Err(error) => refused = error,
        }
    }
    Err(refused)
}

/// Whether a file that may be written is at `path`, not a link or a folder.
fn replaceable(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .is_ok_and(|there| there.is_file() && !there.permissions().readonly())
}

/// Writes `bytes` to `path` whole or not at all, as [`write_whole`] does,
/// but at `path` itself: a link there is not followed, and is replaced by
/// the file. For a path checked just before it is written, such as af-mcp's
/// report in an allowed folder (MF3), so that a link put there since leads
/// nowhere else.
///
/// The temporary file is always made new: a link waiting at its name is
/// not written through.
///
/// # Errors
///
/// What the system refused: creating, writing or renaming the file;
/// `PermissionDenied` for a read-only file.
pub fn replace_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    replace_with(path, |file| file.write_all(bytes))
}

/// Writes `bytes` to a new file at `path` whole or not at all, and never over
/// what is there: for a file found not to be there just before, so that one
/// another program has made since is left as it is (#1783).
///
/// # Errors
///
/// `AlreadyExists` where anything is at `path`, a link that leads nowhere
/// too; else what the system refused: creating, writing or naming the file.
pub fn create_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if std::fs::symlink_metadata(path).is_ok() {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    put_with(path, |file| file.write_all(bytes), name_new)
}

/// Gives the file or folder at `from` the name `to`, and never over what is
/// there: two programs that move to one name at once lose neither (#1828).
///
/// # Errors
///
/// `AlreadyExists` where anything is at `to`; else what the system refused,
/// and what is at `from` has its name still.
pub fn move_new(from: &Path, to: &Path) -> std::io::Result<()> {
    let there = std::fs::symlink_metadata(from)?;
    if std::fs::symlink_metadata(to).is_ok() {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    #[cfg(windows)]
    let folder =
        there.is_dir() || std::os::windows::fs::FileTypeExt::is_symlink_dir(&there.file_type());
    #[cfg(not(windows))]
    let folder = there.is_dir();
    if folder {
        // No system moves a folder over a file, nor over one that holds any.
        return std::fs::rename(from, to);
    }
    if !there.is_file() {
        // A link, above all, would take the place of a file made there since.
        return name_over_made(from, to);
    }
    match std::fs::hard_link(from, to) {
        // One name again, whichever can be taken away.
        Ok(()) => std::fs::remove_file(from).inspect_err(|_| {
            let _ = std::fs::remove_file(to);
        }),
        Err(error) if one_name_only(&error) => name_over_made(from, to),
        Err(error) => Err(error),
    }
}

/// Opens the file at `path` to read alone, only where it is a regular file
/// that holds nothing, and never through a link: a lock file, which nothing
/// is written to, told from a file of the user's that has its name (#1828).
///
/// # Errors
///
/// What the system refused; `InvalidInput` for anything else there.
pub fn open_empty(path: &Path) -> std::io::Result<std::fs::File> {
    let empty = |found: &std::fs::Metadata| found.is_file() && found.len() == 0;
    // Looked at before it is opened, as opening a device may do something,
    // and again as it was opened.
    if !empty(&std::fs::symlink_metadata(path)?) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let file = open_itself(path)?;
    if !empty(&file.metadata()?) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    Ok(file)
}

/// Opens what is at `path` to read it, a link itself or not at all.
fn open_itself(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    return open_unwaiting(&mut options, path, libc::O_NOFOLLOW);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, FILE_FLAG_OPEN_REPARSE_POINT);
    #[cfg(not(unix))]
    options.open(path)
}

/// Whether `file` is the one under the name `path` now, and not one that was
/// removed or replaced there since it was opened (#1828). Both are held open
/// while they are compared, and the second is let go of at once.
///
/// # Errors
///
/// What the system refused; `NotFound` where nothing is at `path`.
pub fn is_at(file: &std::fs::File, path: &Path) -> std::io::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        let (held, there) = (file.metadata()?, std::fs::symlink_metadata(path)?);
        Ok((held.dev(), held.ino()) == (there.dev(), there.ino()))
    }
    #[cfg(windows)]
    {
        let there = same_file::Handle::from_file(open_itself(path)?)?;
        Ok(same_file::Handle::from_file(file.try_clone()?)? == there)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (file, path);
        Err(std::io::ErrorKind::Unsupported.into())
    }
}

/// Gives the file `temporary` the name `path`, which nothing may have: by a
/// second name for it, which no system gives over another file. A file system
/// without those (FAT, exFAT) has an empty file made there first, which only
/// one program can, and that one replaced: a program that replaces it or
/// writes into it in that instant is not seen, and a crash in it leaves the
/// empty file. So has one that refuses the second name as denied, as a share
/// of such a file system does (#1901): where the folder cannot be written, the
/// empty file is refused too.
fn name_new(temporary: &Path, path: &Path) -> std::io::Result<()> {
    name_after(std::fs::hard_link(temporary, path), temporary, path)
}

/// [`name_new`], once the second name was asked for and `second` answered.
fn name_after(second: std::io::Result<()>, temporary: &Path, path: &Path) -> std::io::Result<()> {
    match second {
        Ok(()) => {
            let _ = std::fs::remove_file(temporary);
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Err(error),
        Err(error)
            if one_name_only(&error) || error.kind() == std::io::ErrorKind::PermissionDenied =>
        {
            name_over_made(temporary, path)
        }
        Err(error) => Err(error),
    }
}

/// Whether `error`, of a second name asked for a file, says that the file
/// system has none.
fn one_name_only(error: &std::io::Error) -> bool {
    /// `ERROR_INVALID_FUNCTION`, as FAT answers, and `ERROR_NOT_SUPPORTED`.
    #[cfg(windows)]
    const CODES: [i32; 2] = [1, 50];
    /// `EPERM`, as Linux answers of FAT, and what other systems do.
    #[cfg(unix)]
    const CODES: [i32; 3] = [libc::EPERM, libc::ENOTSUP, libc::EOPNOTSUPP];
    error.kind() == std::io::ErrorKind::Unsupported
        || error
            .raw_os_error()
            .is_some_and(|code| CODES.contains(&code))
}

/// [`name_new`] where a file has one name only.
fn name_over_made(temporary: &Path, path: &Path) -> std::io::Result<()> {
    let made = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?
        .metadata();
    let named = std::fs::rename(temporary, path);
    if named.is_err()
        && let Ok(made) = made
    {
        remove_made(path, &made);
    }
    named
}

/// Removes the empty file at `path` where it is the one `made` tells of still,
/// and not one another program has put there since.
fn remove_made(path: &Path, made: &std::fs::Metadata) {
    let Ok(there) = std::fs::symlink_metadata(path) else {
        return;
    };
    #[cfg(unix)]
    let same = {
        use std::os::unix::fs::MetadataExt as _;
        (there.dev(), there.ino()) == (made.dev(), made.ino())
    };
    // The times it was made and written: the first alone is given to a file
    // that takes the name of one removed just before.
    #[cfg(not(unix))]
    let same = there.created().ok() == made.created().ok();
    if same && there.is_file() && there.len() == 0 && there.modified().ok() == made.modified().ok()
    {
        let _ = std::fs::remove_file(path);
    }
}

/// [`replace_whole`], with what `write` puts in the temporary file: apart so
/// that a test can stop it half way, as a full disk does.
fn replace_with(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>,
) -> std::io::Result<()> {
    put_with(path, write, |temporary, path| {
        std::fs::rename(temporary, path)
    })
}

/// A temporary file beside `path`, filled by `write` and flushed to disk,
/// given the name `path` by `place`; removed when any of it fails.
fn put_with(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>,
    place: impl FnOnce(&Path, &Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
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
    #[cfg_attr(not(unix), expect(unused_mut, reason = "its mode is Unix's"))]
    let mut options = std::fs::OpenOptions::new();
    // The user's alone until it has the old one's permissions, which
    // may let nobody else read it.
    #[cfg(unix)]
    if existing.is_some() {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    let named = |number: u32| folder.join(format!(".{name}.af-save-{number:06x}"));
    let (mut file, temporary) = made_new(options, named, numbers())?;
    let written = (|| {
        write(&mut file)?;
        file.sync_all()?;
        drop(file);
        if let Some(metadata) = &existing {
            std::fs::set_permissions(&temporary, metadata.permissions())?;
        }
        place(&temporary, path)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

/// The most names tried for a temporary file.
const NAMES: usize = 16;

/// Numbers for a temporary file's name, new for each save: a process id is the
/// same on two computers that save to one folder (#1904). Six hexadecimal
/// digits, so that a long file name does not fit by one number and not by
/// another.
fn numbers() -> impl Iterator<Item = u32> {
    use std::hash::{BuildHasher as _, Hasher as _, RandomState};
    #[expect(clippy::cast_possible_truncation, reason = "any 24 bits will do")]
    std::iter::repeat_with(|| RandomState::new().build_hasher().finish() as u32 & 0xff_ffff)
}

/// A file made new by `options` under the first of `numbers` whose name is
/// free. What has a name already is another save's, or a link put there: it is
/// never opened or removed, as removing it could take away what another
/// computer is writing just now.
fn made_new(
    mut options: std::fs::OpenOptions,
    named: impl Fn(u32) -> PathBuf,
    numbers: impl Iterator<Item = u32>,
) -> std::io::Result<(std::fs::File, PathBuf)> {
    options.write(true).create_new(true);
    let mut taken = std::io::ErrorKind::AlreadyExists.into();
    for number in numbers.take(NAMES) {
        let temporary = named(number);
        match options.open(&temporary) {
            Ok(file) => return Ok((file, temporary)),
            // Windows says that a folder there is denied.
            Err(error)
                if error.kind() == std::io::ErrorKind::AlreadyExists
                    || std::fs::symlink_metadata(&temporary).is_ok() =>
            {
                taken = error;
            }
            Err(error) => return Err(error),
        }
    }
    Err(taken)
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
/// What the system refused: opening or reading the file; `InvalidInput` for
/// what is no regular file, such as a folder or a named pipe, which is not
/// waited for (#1760).
pub fn read_capped(path: &Path, cap: u64) -> std::io::Result<Capped> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    let opened = open_unwaiting(&mut options, path, 0);
    #[cfg(not(unix))]
    let opened = options.open(path);
    let mut file = opened?;
    let found = file.metadata()?;
    if !found.is_file() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    read_bounded(&mut file, found.len(), cap)
}

/// Opens `path` with `flags` and without waiting, so that a named pipe nobody
/// writes to does not hold the caller for ever (#1760). A regular file that
/// would have to be waited for, as Linux says of one a file server on this
/// computer has lent out, is waited for as any open does.
#[cfg(unix)]
fn open_unwaiting(
    options: &mut std::fs::OpenOptions,
    path: &Path,
    flags: i32,
) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt as _;
    match options.custom_flags(flags | libc::O_NONBLOCK).open(path) {
        Err(error)
            if error.kind() == std::io::ErrorKind::WouldBlock
                && std::fs::metadata(path).is_ok_and(|found| found.is_file()) =>
        {
            options.custom_flags(flags).open(path)
        }
        opened => opened,
    }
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
/// (SD14). On Windows only a reparse point that names another file (a
/// symbolic link, a junction) is a link; a filter's own, such as a cloud
/// placeholder (OneDrive), is opened again through its filter, which
/// fetches its data, and read only if it is the same file. For a path checked just before it is read, such as af-mcp's
/// report in an allowed folder (MF3), so that a link put there since leads
/// nowhere else.
///
/// # Errors
///
/// What the system refused, and `InvalidInput` for a folder or anything
/// else not a regular file or a link.
pub fn read_here(path: &Path, cap: u64) -> std::io::Result<Here> {
    let opened = open_itself(path);
    // On Windows the handle read from is the one below, which may be
    // another opening of the same file.
    #[cfg_attr(windows, allow(unused_mut))]
    let mut file = match opened {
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
    // A filter's reparse point, a cloud placeholder among them, is read
    // through its filter, as the same file.
    #[cfg(windows)]
    let (mut file, found) = match opened_as(
        std::os::windows::fs::MetadataExt::file_attributes(&found),
        found.file_type().is_symlink(),
    ) {
        Opened::ThroughFilter => match through_filter(path, file)? {
            Some(again) => again,
            None => return Ok(Here::Link),
        },
        Opened::Plain | Opened::Link => (file, found),
    };
    if !found.is_file() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    Ok(match read_bounded(&mut file, found.len(), cap)? {
        Capped::Bytes(bytes) => Here::File(bytes),
        Capped::TooLarge(length) => Here::TooLarge(length),
    })
}

/// The file at `path`, whose handle `first` was opened as itself and found
/// a filter's reparse point (a cloud placeholder, such as OneDrive's file
/// not yet on this computer), opened again through its filter, which
/// fetches its data: opened as itself its data may not be there. Read only
/// if it is the same file as `first`, by its volume's serial and its index
/// (`same_file`): `None` for another, or a link, put there since. `first`
/// is held open until then. A link put there between the two opens is
/// followed by the second before it is told apart, as a folder on the way
/// swapped for one is (MC16).
///
/// # Errors
///
/// What the system refused.
#[cfg(windows)]
fn through_filter(
    path: &Path,
    first: std::fs::File,
) -> std::io::Result<Option<(std::fs::File, std::fs::Metadata)>> {
    let first = same_file::Handle::from_file(first)?;
    let again = same_file::Handle::from_file(std::fs::File::open(path)?)?;
    if again != first {
        return Ok(None);
    }
    let metadata = again.as_file().metadata()?;
    if metadata.file_type().is_symlink() {
        return Ok(None);
    }
    // `same_file::Handle` keeps its file; this one, the same, is read from.
    Ok(Some((again.as_file().try_clone()?, metadata)))
}

/// Opens a reparse point itself, a link or junction, not what it names
/// (`winbase.h`).
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// A file with a reparse point (`winnt.h`).
#[cfg(any(windows, test))]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;

/// What a file opened as itself, its final reparse point not followed, is
/// to [`read_here`] on Windows.
#[cfg(any(windows, test))]
#[derive(Debug, PartialEq, Eq)]
enum Opened {
    /// No reparse point: read from the handle opened.
    Plain,
    /// A reparse point that names another file (a name surrogate): a
    /// symbolic link, a junction, a mount point. Not followed.
    Link,
    /// A reparse point that is no name for another file, but a filter's
    /// own: a cloud placeholder (OneDrive's `IO_REPARSE_TAG_CLOUD_*`), a
    /// deduplicated or WIM-backed file. Opened again through its filter,
    /// which fetches its data, and read only if it is the same file.
    ThroughFilter,
}

/// What a file of `attributes`, whose reparse tag is a name surrogate or
/// not, is to [`read_here`]. On Windows `name_surrogate` is std's
/// `FileType::is_symlink`, which is that bit of the tag
/// (`name_surrogate`).
#[cfg(any(windows, test))]
fn opened_as(attributes: u32, name_surrogate: bool) -> Opened {
    if attributes & FILE_ATTRIBUTE_REPARSE_POINT == 0 {
        Opened::Plain
    } else if name_surrogate {
        Opened::Link
    } else {
        Opened::ThroughFilter
    }
}

/// Whether a reparse tag names another file (`IsReparseTagNameSurrogate`,
/// `winnt.h`).
#[cfg(test)]
#[path = "../tests/common/tried.rs"]
mod tried;
#[cfg(test)]
fn name_surrogate(tag: u32) -> bool {
    tag & 0x2000_0000 != 0
}

#[cfg(test)]
mod tests {
    use super::{
        Capped, Here, create_whole, name_after, name_new, name_over_made, one_name_only,
        read_bounded, read_capped, read_here, remove_made, replace_whole, replace_with,
        write_whole,
    };
    #[cfg(windows)]
    use super::{There, replace_again, write_whole_again};
    use crate::tried::tried;
    use std::io::Write as _;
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

    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(folder)
            .unwrap_or_else(|error| panic!("setup: {error}"))
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_disk_full_half_way_leaves_the_file_as_it_was_and_nothing_beside_it() {
        let folder = scratch("full");
        let file = folder.join("case.sacm");
        assert!(write_whole(&file, b"first").is_ok());
        let full = replace_with(&file, |file| {
            file.write_all(b"sec")?;
            Err(std::io::ErrorKind::StorageFull.into())
        });
        assert_eq!(
            full.map_err(|error| error.kind()),
            Err(std::io::ErrorKind::StorageFull)
        );
        assert_eq!(std::fs::read(&file).ok(), Some(b"first".to_vec()));
        assert_eq!(names(&folder), ["case.sacm"]);
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// A new file is never made over one that is there, one that appeared as
    /// it was written among them, whichever way the file system names it
    /// (#1783).
    #[test]
    fn a_new_file_is_made_whole_and_never_over_one_that_is_there() {
        let folder = scratch("new");
        let exists = Err(std::io::ErrorKind::AlreadyExists);
        let file = folder.join("case.sacm");
        assert!(create_whole(&file, b"ours").is_ok());
        assert_eq!(std::fs::read(&file).ok(), Some(b"ours".to_vec()));
        assert_eq!(
            create_whole(&file, b"again").map_err(|error| error.kind()),
            exists
        );
        for (at, name) in [name_new, name_over_made].into_iter().enumerate() {
            let file = folder.join(format!("{at}.sacm"));
            let temporary = folder.join("temporary");
            assert!(std::fs::write(&temporary, b"ours").is_ok());
            assert!(std::fs::write(&file, b"theirs").is_ok());
            assert_eq!(
                name(&temporary, &file).map_err(|error| error.kind()),
                exists
            );
            assert_eq!(std::fs::read(&file).ok(), Some(b"theirs".to_vec()));
            assert!(std::fs::remove_file(&file).is_ok());
            assert!(name(&temporary, &file).is_ok());
            assert_eq!(std::fs::read(&file).ok(), Some(b"ours".to_vec()));
        }
        assert_eq!(names(&folder), ["0.sacm", "1.sacm", "case.sacm"]);
        let link = folder.join("link.sacm");
        if link_file(&folder.join("nowhere"), &link) {
            assert_eq!(
                create_whole(&link, b"ours").map_err(|error| error.kind()),
                exists
            );
        }
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// Only a file system without second names has the empty file made first;
    /// one that could not then be replaced goes, and no other program's does
    /// (#1783).
    #[test]
    fn a_name_not_given_leaves_nothing_and_takes_nothing_of_another_program() {
        let folder = scratch("not-named");
        let file = folder.join("case.sacm");
        let missing = folder.join("temporary");
        // No file to name: refused as such, and nothing is made.
        let refused = name_new(&missing, &file).map_err(|error| error.kind());
        assert_eq!(refused, Err(std::io::ErrorKind::NotFound));
        assert!(names(&folder).is_empty());
        assert!(one_name_only(&std::io::ErrorKind::Unsupported.into()));
        assert!(one_name_only(&std::io::Error::from_raw_os_error(1)));
        for other in [
            std::io::ErrorKind::PermissionDenied,
            std::io::ErrorKind::StorageFull,
        ] {
            assert!(!one_name_only(&other.into()));
        }
        assert!(name_over_made(&missing, &file).is_err());
        assert!(names(&folder).is_empty());
        // A share of such a file system answers that it is denied (#1901): the
        // file is made all the same, and never over another's.
        let denied = || Err(std::io::ErrorKind::PermissionDenied.into());
        let temporary = folder.join("ours");
        assert!(std::fs::write(&temporary, b"ours").is_ok());
        assert!(name_after(denied(), &temporary, &file).is_ok());
        assert_eq!(std::fs::read(&file).ok(), Some(b"ours".to_vec()));
        assert!(std::fs::write(&temporary, b"again").is_ok());
        let there = name_after(denied(), &temporary, &file).map_err(|error| error.kind());
        assert_eq!(there, Err(std::io::ErrorKind::AlreadyExists));
        assert_eq!(std::fs::read(&file).ok(), Some(b"ours".to_vec()));
        assert!(std::fs::remove_file(&temporary).is_ok());
        assert!(std::fs::remove_file(&file).is_ok());
        // Another's, as empty, in the place of the one made.
        assert!(std::fs::write(&file, b"").is_ok());
        let made = std::fs::metadata(&file).unwrap_or_else(|error| panic!("setup: {error}"));
        let theirs = folder.join("theirs");
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(std::fs::write(&theirs, b"").is_ok());
        assert!(std::fs::rename(&theirs, &file).is_ok());
        remove_made(&file, &made);
        assert_eq!(names(&folder), ["case.sacm"]);
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// A folder with the file `case.sacm` and one to take its place; what
    /// [`replace_again`] made of `refusals`, one for each try, and `looks`, one
    /// before each further try; how many of each were used; and what is
    /// in the folder then.
    #[cfg(windows)]
    fn tried_again(
        test: &str,
        within: u64,
        refusals: &[i32],
        looks: &[There],
    ) -> (Result<(), std::io::Error>, usize, usize, PathBuf) {
        let folder = scratch(test);
        let (file, temporary) = (folder.join("case.sacm"), folder.join("temporary"));
        assert!(std::fs::write(&file, b"before").is_ok());
        assert!(std::fs::write(&temporary, b"ours").is_ok());
        let (mut tries, mut looked) = (0, 0);
        let mut left = std::time::Duration::from_millis(within);
        let done = replace_again(
            &temporary,
            &file,
            &mut left,
            || {
                looked += 1;
                looks.get(looked - 1).copied().unwrap_or(There::AsBefore)
            },
            |from, to| {
                tries += 1;
                match refusals.get(tries - 1) {
                    Some(code) => Err(std::io::Error::from_raw_os_error(*code)),
                    None => std::fs::rename(from, to),
                }
            },
        );
        (done, tries, looked, folder)
    }

    #[cfg(windows)]
    #[test]
    fn a_replacement_refused_for_a_moment_is_tried_again_after_a_look() {
        for code in [5, 32] {
            let (done, tries, looks, folder) = tried_again("again", 2000, &[code, code], &[]);
            assert!(done.is_ok());
            assert_eq!(
                (tries, looks),
                (3, 2),
                "each further try is looked at before"
            );
            let holds = std::fs::read(folder.join("case.sacm")).ok();
            assert_eq!(holds, Some(b"ours".to_vec()));
            let _ = std::fs::remove_dir_all(&folder);
        }
        // Not to be told, it is not tried until it can be.
        let not = [There::NotKnown, There::NotKnown, There::AsBefore];
        let (done, tries, looks, folder) = tried_again("again", 2000, &[5], &not);
        assert!(done.is_ok());
        assert_eq!((tries, looks), (2, 3));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[cfg(windows)]
    #[test]
    fn a_replacement_refused_to_the_end_or_for_good_is_refused() {
        let (done, tries, looks, folder) = tried_again("to-the-end", 150, &[5; 99], &[]);
        assert_eq!(done.err().and_then(|error| error.raw_os_error()), Some(5));
        // The time is over at the last look, with no try after it, or before.
        assert!(
            (3..=6).contains(&tries) && (looks == tries || looks + 1 == tries),
            "{tries}"
        );
        assert_eq!(names(&folder), ["case.sacm", "temporary"]);
        // Not a refusal that passes: 112 is a full disk.
        let (done, tries, looks, folder) = tried_again("to-the-end", 2000, &[112], &[]);
        assert_eq!(done.err().and_then(|error| error.raw_os_error()), Some(112));
        assert_eq!((tries, looks), (1, 0));
        let _ = std::fs::remove_dir_all(&folder);
        // A folder, and a file made read-only since.
        let folder = scratch("for-good");
        let (at, temporary) = (folder.join("at"), folder.join("temporary"));
        for read_only in [false, true] {
            if read_only {
                assert!(std::fs::remove_dir(&at).is_ok() && std::fs::write(&at, b"").is_ok());
                set_read_only(&at, true);
            } else {
                assert!(std::fs::create_dir(&at).is_ok());
            }
            let mut tries = 0;
            let done = replace_again(
                &temporary,
                &at,
                &mut std::time::Duration::from_secs(2),
                || There::AsBefore,
                |_, _| {
                    tries += 1;
                    Err(std::io::Error::from_raw_os_error(5))
                },
            );
            assert!(done.is_err() && tries == 1);
        }
        set_read_only(&at, false);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[cfg(windows)]
    fn set_read_only(path: &Path, read_only: bool) {
        let mut permissions = std::fs::metadata(path)
            .unwrap_or_else(|error| panic!("setup: {error}"))
            .permissions();
        permissions.set_readonly(read_only);
        assert!(std::fs::set_permissions(path, permissions).is_ok());
    }

    /// One deadline (#1828): a look that takes the rest of the time is
    /// followed by no other try, and the time of each try counts for what
    /// comes after, a report's say.
    #[cfg(windows)]
    #[test]
    fn a_replacement_is_not_tried_past_its_time_and_its_tries_count() {
        use std::time::Duration;
        let folder = scratch("deadline");
        let (file, temporary) = (folder.join("case.sacm"), folder.join("temporary"));
        assert!(std::fs::write(&file, b"before").is_ok());
        assert!(std::fs::write(&temporary, b"ours").is_ok());
        let refused = || Err(std::io::Error::from_raw_os_error(5));
        let mut tries = 0;
        let mut left = Duration::from_millis(100);
        let done = replace_again(
            &temporary,
            &file,
            &mut left,
            || {
                std::thread::sleep(Duration::from_millis(120));
                There::AsBefore
            },
            |_, _| {
                tries += 1;
                refused()
            },
        );
        assert!(done.is_err() && tries == 1 && left.is_zero(), "{tries}");
        // Each try, refused and made, takes 300 ms.
        let mut tries = 0;
        let mut left = Duration::from_secs(20);
        let done = replace_again(
            &temporary,
            &file,
            &mut left,
            || There::AsBefore,
            |_, _| {
                tries += 1;
                std::thread::sleep(Duration::from_millis(300));
                if tries == 1 { refused() } else { Ok(()) }
            },
        );
        assert!(done.is_ok());
        assert!(left <= Duration::from_millis(19_400), "{left:?}");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[cfg(windows)]
    #[test]
    fn a_file_changed_between_two_tries_is_never_replaced() {
        let (done, tries, _, folder) = tried_again("changed", 2000, &[5], &[There::Changed]);
        let exists = Some(std::io::ErrorKind::AlreadyExists);
        assert_eq!(done.err().map(|error| error.kind()), exists);
        assert_eq!(tries, 1);
        // Told gone, and yet there: made since, it is not replaced either.
        let (done, tries, _, _) = tried_again("changed", 2000, &[5], &[There::Gone]);
        assert_eq!(done.err().map(|error| error.kind()), exists);
        assert_eq!(tries, 1);
        assert_eq!(
            std::fs::read(folder.join("case.sacm")).ok(),
            Some(b"before".to_vec())
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// The system's own refusal, while the file is held open in a way that
    /// does not let it be replaced: let go of before the second try.
    #[cfg(windows)]
    #[test]
    fn a_file_another_program_holds_for_a_moment_is_written() {
        use std::os::windows::fs::OpenOptionsExt as _;
        let folder = scratch("held");
        let file = folder.join("case.sacm");
        assert!(std::fs::write(&file, b"before").is_ok());
        let hold = || {
            let mut options = std::fs::OpenOptions::new();
            options.read(true).share_mode(3).open(&file).ok()
        };
        let mut held = hold();
        assert!(held.is_some() && write_whole(&file, b"ours").is_err());
        let mut within = std::time::Duration::from_secs(2);
        let mut looks = 0;
        let written = write_whole_again(&file, b"ours", &mut within, || {
            looks += 1;
            if looks == 2 {
                held = None;
            }
            There::AsBefore
        });
        assert!(written.is_ok(), "{written:?}");
        assert_eq!(looks, 2);
        assert!(within < std::time::Duration::from_secs(2));
        assert_eq!(std::fs::read(&file).ok(), Some(b"ours".to_vec()));
        // To the end: the file as it was, and nothing beside it.
        let held = hold();
        let mut within = std::time::Duration::from_millis(100);
        let written = write_whole_again(&file, b"more", &mut within, || There::AsBefore);
        assert!(written.is_err() && within.is_zero());
        drop(held);
        assert_eq!(std::fs::read(&file).ok(), Some(b"ours".to_vec()));
        assert_eq!(names(&folder), ["case.sacm"]);
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// A link put in the file's place, or led elsewhere, between two tries.
    #[cfg(windows)]
    #[test]
    fn a_link_put_there_between_two_tries_is_not_followed_nor_replaced() {
        use std::os::windows::fs::OpenOptionsExt as _;
        let folder = scratch("link-since");
        let (file, theirs) = (folder.join("case.sacm"), folder.join("theirs.sacm"));
        assert!(std::fs::write(&file, b"same").is_ok());
        assert!(std::fs::write(&theirs, b"same").is_ok());
        let mut options = std::fs::OpenOptions::new();
        let mut held = options.read(true).share_mode(3).open(&file).ok();
        let mut linked = true;
        let mut within = std::time::Duration::from_secs(2);
        let written = write_whole_again(&file, b"ours", &mut within, || {
            held = None;
            assert!(std::fs::remove_file(&file).is_ok());
            linked = link_file(&theirs, &file);
            There::AsBefore
        });
        if linked {
            assert_eq!(
                written.map_err(|error| error.kind()),
                Err(std::io::ErrorKind::AlreadyExists)
            );
            assert!(std::fs::symlink_metadata(&file).is_ok_and(|there| there.is_symlink()));
        }
        assert_eq!(std::fs::read(&theirs).ok(), Some(b"same".to_vec()));
        let _ = std::fs::remove_dir_all(&folder);
    }

    const HALF: &str = "AF_FILES_ENDED_HALF_WAY";

    /// This test, run again as a process of its own, ends half way through
    /// a save, as one killed or without power does: nothing after it runs.
    #[test]
    fn a_process_ended_half_way_leaves_the_file_as_it_was_and_the_next_save_is_made() {
        if let Some(file) = std::env::var_os(HALF) {
            let _ = replace_with(Path::new(&file), |file| {
                file.write_all(b"sec")?;
                file.sync_all()?;
                std::process::exit(9);
            });
            return;
        }
        let folder = scratch("ended");
        let file = folder.join("case.sacm");
        assert!(write_whole(&file, b"first").is_ok());
        let ended = std::env::current_exe().and_then(|tests| {
            std::process::Command::new(tests)
                .args([
                    "--exact",
                    "tests::a_process_ended_half_way_leaves_the_file_as_it_was_and_the_next_save_is_made",
                ])
                .env(HALF, &file)
                .output()
        });
        assert_eq!(ended.ok().and_then(|ended| ended.status.code()), Some(9));

        assert_eq!(std::fs::read(&file).ok(), Some(b"first".to_vec()));
        // What it had written is left, under a name that is no case's.
        let left = names(&folder);
        assert_eq!(left.len(), 2, "{left:?}");
        assert!(left[0].starts_with(".case.sacm.af-save-"), "{left:?}");
        assert!(write_whole(&file, b"second").is_ok());
        assert_eq!(std::fs::read(&file).ok(), Some(b"second".to_vec()));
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
        tried(linked, "a link")
    }

    #[test]
    fn a_move_never_takes_the_place_of_another() {
        let folder = scratch("move-new");
        let (from, to) = (folder.join("from"), folder.join("to"));
        assert!(std::fs::write(&from, b"one").is_ok());
        assert!(std::fs::write(&to, b"two").is_ok());
        let kind = |moved: std::io::Result<()>| moved.err().map(|error| error.kind());
        let there = Some(std::io::ErrorKind::AlreadyExists);
        assert_eq!(kind(super::move_new(&from, &to)), there);
        assert_eq!(std::fs::read(&to).ok().as_deref(), Some(&b"two"[..]));
        // Many at once to one name: one of them is there, and no other lost.
        for round in 0..40 {
            let to = folder.join(format!("to-{round}"));
            let all: Vec<_> = (0..4)
                .map(|n| folder.join(format!("from-{round}-{n}")))
                .collect();
            for from in &all {
                assert!(std::fs::write(from, b"work").is_ok());
            }
            std::thread::scope(|threads| {
                for from in &all {
                    threads.spawn(|| super::move_new(from, &to));
                }
            });
            assert!(to.is_file());
            assert_eq!(all.iter().filter(|from| from.is_file()).count(), 3);
        }
        // A folder moves too, and over nothing.
        let inner = folder.join("folder");
        assert!(std::fs::create_dir(&inner).is_ok());
        assert_eq!(kind(super::move_new(&inner, &to)), there);
        assert!(super::move_new(&inner, &folder.join("moved")).is_ok());
        // A link moves as itself, and not over a file made since it was seen
        // that there was none.
        let link = folder.join("link");
        if link_file(&to, &link) {
            assert_eq!(kind(name_over_made(&link, &from)), there);
            assert_eq!(std::fs::read(&from).ok().as_deref(), Some(&b"one"[..]));
            let moved = folder.join("moved-link");
            assert!(super::move_new(&link, &moved).is_ok());
            assert!(std::fs::symlink_metadata(&moved).is_ok_and(|there| there.is_symlink()));
            assert!(std::fs::symlink_metadata(&link).is_err());
        }
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_file_is_known_by_its_name_until_another_has_it() {
        let folder = scratch("is-at");
        let path = folder.join("lock");
        assert!(std::fs::write(&path, b"").is_ok());
        let Ok(file) = super::open_empty(&path) else {
            panic!("setup");
        };
        assert_eq!(super::is_at(&file, &path).ok(), Some(true));
        assert!(std::fs::remove_file(&path).is_ok());
        assert!(super::is_at(&file, &path).is_err());
        assert!(std::fs::write(&path, b"").is_ok());
        assert_eq!(super::is_at(&file, &path).ok(), Some(false));
        // One that holds anything is none, nor is a folder.
        assert!(std::fs::write(&path, b"text").is_ok());
        assert!(super::open_empty(&path).is_err());
        assert!(super::open_empty(&folder).is_err());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[cfg(unix)]
    #[test]
    fn an_empty_file_behind_a_link_is_not_opened() {
        let folder = scratch("open-empty-link");
        let (file, link) = (folder.join("file"), folder.join("link"));
        assert!(std::fs::write(&file, b"").is_ok());
        assert!(std::os::unix::fs::symlink(&file, &link).is_ok());
        assert!(super::open_empty(&link).is_err());
        assert!(super::open_itself(&link).is_err());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_link_is_replaced_not_written_through() {
        let folder = scratch("replace-link");
        let elsewhere = folder.join("elsewhere.json");
        assert!(std::fs::write(&elsewhere, b"kept").is_ok());
        let file = folder.join("case.review.json");
        if !link_file(&elsewhere, &file) {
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
        // Nor through one by the way that tries again.
        assert!(std::fs::remove_file(&file).is_ok() && link_file(&elsewhere, &file));
        let mut within = std::time::Duration::from_millis(100);
        let looked = || super::There::Changed;
        assert!(super::replace_whole_again(&file, b"report", &mut within, looked).is_ok());
        assert_eq!(std::fs::read(&elsewhere).ok(), Some(b"kept".to_vec()));
        assert_eq!(std::fs::read(&file).ok(), Some(b"report".to_vec()));
        // A link waiting at the temporary file's name is not written
        // through either.
        let waiting = folder.join("1");
        assert!(link_file(&elsewhere, &waiting));
        let named = |number: u32| folder.join(number.to_string());
        let (_, made) = made_with(&named, &[1, 2]).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(made, folder.join("2"));
        assert_eq!(std::fs::read(&elsewhere).ok(), Some(b"kept".to_vec()));
        assert!(std::fs::symlink_metadata(&waiting).is_ok());
        let _ = std::fs::remove_dir_all(&folder);
    }

    fn made_with(
        named: &impl Fn(u32) -> std::path::PathBuf,
        numbers: &[u32],
    ) -> std::io::Result<(std::fs::File, std::path::PathBuf)> {
        super::made_new(std::fs::OpenOptions::new(), named, numbers.iter().copied())
    }

    /// #1904: what another computer's save is writing under the name this one
    /// comes to is left as it is, and so is a folder there.
    #[test]
    fn a_temporary_file_of_another_save_is_never_removed() {
        let folder = scratch("another-save");
        let named = |number: u32| folder.join(format!("t{number}"));
        assert!(std::fs::write(named(1), b"theirs").is_ok());
        assert!(std::fs::create_dir(named(2)).is_ok());
        let (_, made) = made_with(&named, &[1, 2, 3]).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(made, named(3));
        assert_eq!(std::fs::read(named(1)).ok(), Some(b"theirs".to_vec()));
        assert!(named(2).is_dir());
        // With no free name the save is refused, and still removes nothing.
        assert!(made_with(&named, &[1, 1, 3]).is_err());
        assert_eq!(std::fs::read(named(1)).ok(), Some(b"theirs".to_vec()));
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// #1904: two saves to one file at once, as from two computers, each have a
    /// temporary file of their own, and one of the two is there whole after.
    #[test]
    fn two_saves_at_once_do_not_share_a_temporary_file() {
        let folder = scratch("at-once");
        let file = folder.join("case.sacm");
        let mut during = Vec::new();
        assert!(
            super::replace_with(&file, |outer| {
                use std::io::Write as _;
                outer.write_all(b"first, ")?;
                // The whole of another save, while this one is half written.
                write_whole(&file, b"second")?;
                during = names(&folder);
                outer.write_all(b"whole")
            })
            .is_ok()
        );
        assert_eq!(during.len(), 2, "{during:?}");
        assert_eq!(std::fs::read(&file).ok(), Some(b"first, whole".to_vec()));
        assert_eq!(names(&folder), ["case.sacm"]);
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
            let _ = std::fs::remove_dir_all(&folder);
            return;
        }
        assert_eq!(read_here(&link, 6).ok(), Some(Here::Link));
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// On Windows, a link (a name surrogate) is not followed; a filter's
    /// reparse point, such as a cloud placeholder, is read through its
    /// filter; a file with none is read as it was opened.
    #[test]
    fn a_reparse_point_is_a_link_only_when_it_names_another_file() {
        use super::{FILE_ATTRIBUTE_REPARSE_POINT, Opened, name_surrogate, opened_as};
        const ARCHIVE: u32 = 0x20;
        let reparse = ARCHIVE | FILE_ATTRIBUTE_REPARSE_POINT;
        for (what, tag, opened) in [
            ("a symbolic link", 0xA000_000C, Opened::Link),
            ("a junction", 0xA000_0003, Opened::Link),
            ("a cloud placeholder", 0x9000_001A, Opened::ThroughFilter),
            (
                "a cloud placeholder in a folder",
                0x9000_101A,
                Opened::ThroughFilter,
            ),
            ("a deduplicated file", 0x8000_0013, Opened::ThroughFilter),
            ("a WIM-backed file", 0x8000_0008, Opened::ThroughFilter),
        ] {
            assert_eq!(opened_as(reparse, name_surrogate(tag)), opened, "{what}");
        }
        assert_eq!(opened_as(ARCHIVE, false), Opened::Plain, "no reparse point");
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

    /// Reading a pipe nobody writes to would wait for ever (#1760).
    #[cfg(unix)]
    #[test]
    fn a_named_pipe_is_refused_and_never_waited_for() {
        let folder = scratch("pipe");
        let pipe = folder.join("linked.sacm");
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.is_ok_and(|made| made.success()), "setup: mkfifo");
        for read in [
            |path: &Path| read_capped(path, 6).map(|_| ()),
            |path: &Path| read_here(path, 6).map(|_| ()),
        ] {
            let (answer, answered) = std::sync::mpsc::channel();
            let pipe = pipe.clone();
            std::thread::spawn(move || {
                let _ = answer.send(read(&pipe).map_err(|error| error.kind()));
            });
            assert_eq!(
                answered.recv_timeout(std::time::Duration::from_secs(20)),
                Ok(Err(std::io::ErrorKind::InvalidInput))
            );
        }
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_file_known_too_large_is_not_read() {
        assert_eq!(
            read_bounded(&mut Unread, 100, 5).ok(),
            Some(Capped::TooLarge(100))
        );
    }
}
