//! Where a path leads, for the paths a program is given and the user did not
//! choose: for af-mcp every path it opens or writes (MF3, MC16; #1123), the
//! case `open_case` names, the files `cases` and `patterns` list, the files a
//! case cites by `href` (SF6) or as evidence (MF26), and the review report
//! beside the case; for the desktop each file a case names by an `href`.
//!
//! A path is resolved a part at a time: each link on the way is read where
//! it is, never followed by the system, and its target checked before the
//! walk goes on from it. Only once every link is known to stay on this
//! computer, or on a share a folder allowed is on, is the path resolved whole
//! by [`std::fs::canonicalize`]; on Windows the system connects to another
//! computer as soon as it is asked of a path there.
//!
//! The folders allowed are the user's: written into the client's setup for
//! af-mcp, which resolves them once as it starts (`Server::new`), and the
//! folder of the case opened for the desktop. For af-mcp the walk starts at the
//! root ([`resolve_on`]), so that an allowed folder put elsewhere since is seen
//! to be; a folder on the way to one that the user may pass through and not
//! look at is passed over. For the desktop it starts at the case's folder,
//! resolved whole as the case itself is each time it is saved ([`resolve_from`]).
//!
//! What is asked of the disk is never a path as it was given, but one put
//! together from a [`Known`] root and names of one part each, and read again
//! just before each question ([`Asking`]): a form not known is not asked of.
//! On Windows it is written verbatim (`\\?\C:\x`), so that the system reads each
//! name as it is, as it does where a link leads; otherwise a `.` or a space that
//! ends a name is dropped from the question, and is not where a link is followed.

use std::collections::VecDeque;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

/// Links followed on the way before a path is given up: more is a loop, or
/// a case that wants to make a program work.
const LINKS_MAX: usize = 40;

/// Where a path leads, links followed.
#[derive(Debug, PartialEq, Eq)]
pub enum Resolved {
    /// To this file or folder, resolved as [`std::fs::canonicalize`] gives it.
    Found(PathBuf),
    /// To nothing: this is the nearest folder on its way that is there,
    /// links followed, and itself no link, the names still to go from it, and
    /// what the system said of the first of them.
    Missing(PathBuf, Vec<OsString>, io::ErrorKind),
    /// To this file or folder, links followed, which the system does not
    /// resolve, as on a volume it has no name for (a RAM disk).
    Unresolved(PathBuf),
    /// To another computer or a device, or through a link to one, not
    /// followed: the path it leads to.
    Unreachable(PathBuf),
    /// Through more than [`LINKS_MAX`] links: given up.
    TooManyLinks,
}

/// What [`resolve`] asks the system, through [`Asking`] alone: a stand-in answers in a test, so that
/// nothing is asked of another computer.
pub trait Disk {
    /// Whether a link is at `path` itself (on Windows also a junction).
    ///
    /// # Errors
    ///
    /// What the system refused, or that nothing is there.
    fn is_link(&self, path: &Path) -> io::Result<bool>;
    /// Where the link at `path` leads, as written.
    ///
    /// # Errors
    ///
    /// What the system refused.
    fn read_link(&self, path: &Path) -> io::Result<PathBuf>;
    /// `path` resolved whole.
    ///
    /// # Errors
    ///
    /// What the system refused, or that nothing is there.
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf>;
    /// What the folder at `path` holds: asked for of a path resolved.
    ///
    /// # Errors
    ///
    /// What the system refused, or that no folder is there.
    fn read_dir(&self, path: &Path) -> io::Result<std::fs::ReadDir> {
        System.read_dir(path)
    }
}

/// The system's own files.
#[derive(Clone, Copy, Debug)]
pub struct System;

/// In a test, that the system is asked of no other computer: the answer would
/// say nothing of this program, and the network is somebody's.
fn asks_here(path: &Path) {
    #[cfg(all(windows, any(test, feature = "no-other-computer")))]
    assert!(
        Known::read(path).is_ok_and(|at| !at.on_a_share()),
        "a test asks the system of another computer or a device: {}",
        path.display()
    );
    let _ = path;
}

impl Disk for System {
    fn is_link(&self, path: &Path) -> io::Result<bool> {
        asks_here(path);
        std::fs::symlink_metadata(path).map(|found| found.file_type().is_symlink())
    }

    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        asks_here(path);
        std::fs::read_link(path)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        asks_here(path);
        std::fs::canonicalize(path)
    }

    fn read_dir(&self, path: &Path) -> io::Result<std::fs::ReadDir> {
        asks_here(path);
        std::fs::read_dir(path)
    }
}

/// What a path is of, as far as this module knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Of {
    /// This computer: its one root, a drive by its letter, or a disk by its
    /// volume's name.
    Here(String),
    /// Another computer, by its name, and the share on it.
    Share(String, String),
}

/// Why a path is not a [`Known`] one.
#[derive(Debug, PartialEq, Eq)]
enum Unknown {
    /// Of a device, or in no form known: it may be on another computer.
    Elsewhere,
    /// No path at all, as the system says.
    NoPath(io::ErrorKind),
}

/// A path in a form this module knows: a root, and names of one part each.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Known {
    of: Of,
    /// The root, its separator last: `\\?\C:\`, `\\?\UNC\host\share\`,
    /// `\\?\Volume{...}\` or `/`.
    root: String,
    /// What follows it; `..` among them only on Unix, as given.
    names: Vec<OsString>,
}

impl Known {
    /// `path` as Windows or Unix reads it, by its words alone. On Windows
    /// `..` is taken out as written, before a link is followed; on Unix it is
    /// kept, and taken from the resolved folder, which is how Unix reads it.
    fn read(path: &Path) -> Result<Self, Unknown> {
        let path = std::path::absolute(path).map_err(|error| Unknown::NoPath(error.kind()))?;
        Self::read_raw(&path)
    }

    /// `path`, a whole one, each name as it stands: how the system reads where
    /// a link leads.
    fn read_raw(path: &Path) -> Result<Self, Unknown> {
        use std::path::Component;
        let mut parts = path.components().peekable();
        let (of, root) = if cfg!(windows) {
            match parts.next() {
                Some(Component::Prefix(prefix)) => windows_root(prefix.kind()),
                _ => None,
            }
            .ok_or(Unknown::Elsewhere)?
        } else {
            (Of::Here("/".to_owned()), "/".to_owned())
        };
        let mut names: Vec<OsString> = Vec::new();
        for part in parts {
            match part {
                Component::Prefix(_) => return Err(Unknown::Elsewhere),
                Component::RootDir | Component::CurDir => {}
                Component::ParentDir if cfg!(windows) => {
                    names.pop();
                }
                Component::ParentDir => names.push("..".into()),
                Component::Normal(name) => {
                    if !is_one_part(name) {
                        return Err(Unknown::Elsewhere);
                    }
                    names.push(name.to_owned());
                }
            }
        }
        Ok(Self { of, root, names }.placed())
    }

    /// It once its names have changed: on Unix they may lead to another
    /// computer, or no more.
    fn placed(mut self) -> Self {
        if !cfg!(windows) {
            self.of = match mounted_from(&self.names, cfg!(target_os = "macos")) {
                Some((at, host)) => Of::Share(host, at),
                None => Of::Here("/".to_owned()),
            };
        }
        self
    }

    /// Its first `count` names.
    fn start(&self, count: usize) -> Self {
        let mut start = self.clone();
        start.names.truncate(count);
        start.placed()
    }

    fn path(&self) -> PathBuf {
        let mut text = OsString::from(&self.root);
        for (at, name) in self.names.iter().enumerate() {
            if at > 0 {
                text.push(std::path::MAIN_SEPARATOR_STR);
            }
            text.push(name);
        }
        PathBuf::from(text)
    }

    /// Whether it may be looked at: on this computer, or on the share a
    /// folder of `allowed` is on.
    fn may(&self, allowed: &[PathBuf]) -> bool {
        matches!(self.of, Of::Here(_))
            || allowed
                .iter()
                .any(|folder| Self::read(folder).is_ok_and(|folder| folder.of == self.of))
    }

    fn on_a_share(&self) -> bool {
        matches!(self.of, Of::Share(..))
    }
}

/// The root of a Windows path by its prefix, where that is one known: a
/// drive, a share of a host, or a disk by its volume's name.
fn windows_root(prefix: std::path::Prefix<'_>) -> Option<(Of, String)> {
    use std::path::Prefix;
    let drive = |letter: u8| {
        letter
            .is_ascii_alphabetic()
            .then(|| (char::from(letter), char::from(letter.to_ascii_uppercase())))
    };
    // Compared with no more than ASCII's letters alike: another letter that
    // is a small one of theirs somewhere is another host.
    let share = |host: &OsStr, share: &OsStr| {
        let (host, share) = (host.to_str()?, share.to_str()?);
        let known = |name: &str| {
            !matches!(name, "" | "." | "..") && !name.contains(NOT_IN_A_NAME) && !name.contains(':')
        };
        (known(host) && known(share)).then(|| {
            (
                Of::Share(host.to_ascii_lowercase(), share.to_ascii_lowercase()),
                format!("\\\\?\\UNC\\{host}\\{share}\\"),
            )
        })
    };
    match prefix {
        Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => drive(letter)
            .map(|(letter, of)| (Of::Here(of.to_string()), format!("\\\\?\\{letter}:\\"))),
        Prefix::UNC(host, name) | Prefix::VerbatimUNC(host, name) => share(host, name),
        Prefix::Verbatim(name) => {
            let name = name.to_str()?;
            let id = name.strip_prefix("Volume{")?.strip_suffix('}')?;
            (!id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')).then(|| {
                (
                    Of::Here(name.to_ascii_lowercase()),
                    format!("\\\\?\\{name}\\"),
                )
            })
        }
        Prefix::DeviceNS(_) => None,
    }
}

/// What no name in a Windows path holds; `:` too, which is told apart.
const NOT_IN_A_NAME: [char; 8] = ['/', '\\', '*', '?', '"', '<', '>', '|'];

/// Whether `name` is one part of a path by itself. In a verbatim path of
/// Windows `/` separates nothing, and a name holding it, joined to a folder,
/// is a path of its own.
fn is_one_part(name: &OsStr) -> bool {
    !cfg!(windows) || !name.to_string_lossy().contains(['/', '\\'])
}

/// The place in `names`, those of a path from Unix's root, where a mounter of
/// other computers' folders is by custom, and the host named there: `/net` of
/// Linux and macOS, `/Network/Servers` of macOS; looking there asks that host.
/// Nothing for what comes after a `..`, which is judged once that is taken
/// out. `alike`: letters of either case are, as on macOS.
fn mounted_from(names: &[OsString], alike: bool) -> Option<(String, String)> {
    let is = |name: &OsString, known: &str| {
        name.to_str()
            .is_some_and(|name| name == known || (alike && name.eq_ignore_ascii_case(known)))
    };
    let on = |start: &[&str]| {
        names.len() > start.len() && names.iter().zip(start).all(|(name, known)| is(name, known))
    };
    let host = |start: &[&str], at: &str| {
        let host = names.get(start.len())?.to_string_lossy().into_owned();
        (on(start) && host != "..").then(|| (at.to_owned(), host))
    };
    host(&["net"], "/net")
        .or_else(|| host(&["System", "Volumes", "Data", "net"], "/net"))
        .or_else(|| host(&["Network", "Servers"], "/Network/Servers"))
        .or_else(|| {
            let data = ["System", "Volumes", "Data", "Network", "Servers"];
            host(&data, "/Network/Servers")
        })
}

/// The one way from here to a [`Disk`]: each question is asked of a path read
/// again just before it, and found to be the [`Known`] one meant and one that
/// may be looked at; `None` where it is not, and nothing is asked.
struct Asking<'a> {
    disk: &'a dyn Disk,
    allowed: &'a [PathBuf],
    /// Whether the way to an allowed folder is resolved whole, as the user's
    /// own each time, and not walked.
    whole: bool,
}

/// Where a walk starts.
struct Start {
    here: Known,
    /// Whether that is on a share, a mapped drive too.
    share: bool,
    /// The names still to walk.
    ahead: VecDeque<OsString>,
    /// How many of them lead to a folder allowed.
    own: usize,
}

impl Asking<'_> {
    fn judged(&self, at: &Known) -> Option<PathBuf> {
        let path = at.path();
        let again = Known::read(&path).ok()?;
        (again == *at && again.may(self.allowed)).then_some(path)
    }

    fn is_link(&self, at: &Known) -> Option<io::Result<bool>> {
        self.judged(at).map(|path| self.disk.is_link(&path))
    }

    fn read_link(&self, at: &Known) -> Option<io::Result<PathBuf>> {
        self.judged(at).map(|path| self.disk.read_link(&path))
    }

    fn canonicalize(&self, at: &Known) -> Option<io::Result<PathBuf>> {
        self.judged(at).map(|path| self.disk.canonicalize(&path))
    }

    /// Where the walk of `at` starts: its root, or, for a way that is `whole`,
    /// as much of it as leads to a folder allowed too, resolved.
    fn start(&self, at: &Known) -> Start {
        let own = self
            .allowed
            .iter()
            .filter_map(|folder| Known::read(folder).ok())
            .filter(|folder| folder.of == at.of)
            .map(|folder| {
                let both = folder.names.iter().zip(&at.names);
                both.take_while(|(one, other)| one == other && *one != "..")
                    .count()
            })
            .max();
        let ahead = |from: usize| at.names[from..].iter().cloned().collect();
        if let Some(own) = own.filter(|_| self.whole) {
            let chosen = at.start(own);
            if let Some(Ok(found)) = self.canonicalize(&chosen) {
                let found = Known::read(&found).ok();
                let found = found.filter(|found| found.may(self.allowed));
                return Start {
                    // Or the user's own way there, over another share.
                    share: found.as_ref().is_none_or(Known::on_a_share),
                    here: found.unwrap_or(chosen),
                    ahead: ahead(own),
                    own: 0,
                };
            }
        }
        let here = at.start(0);
        Start {
            share: self.is_on_a_share(&here),
            here,
            ahead: ahead(0),
            own: own.unwrap_or(0),
        }
    }

    /// Whether `root` is of a share, as a mapped drive is: a link there says
    /// a drive of that computer. Where the system does not say (a RAM disk), it
    /// is if any folder allowed is on one.
    fn is_on_a_share(&self, root: &Known) -> bool {
        let of_a_share = |path: &PathBuf| Known::read(path).map_or(true, |at| at.on_a_share());
        root.on_a_share()
            || (cfg!(windows)
                && match self.canonicalize(root) {
                    Some(Ok(found)) => of_a_share(&found),
                    _ => self.allowed.iter().any(of_a_share),
                })
    }
}

/// Where `candidate` leads, a part at a time: a path that is itself on
/// another computer is not looked at ([`reachable`]); each link on the way
/// is read, never followed, and its target checked by [`led_to`]
/// before the walk goes on from it (MC16).
pub fn resolve(candidate: &Path, allowed: &[PathBuf]) -> Resolved {
    resolve_on(&System, candidate, allowed)
}

/// [`resolve`], the system's part of it done by `disk`.
pub fn resolve_on(disk: &dyn Disk, candidate: &Path, allowed: &[PathBuf]) -> Resolved {
    let asking = Asking {
        disk,
        allowed,
        whole: false,
    };
    walk(&asking, candidate)
}

/// Where `candidate` leads as [`resolve_on`] says, where the one folder allowed
/// is `folder`, which the user chose, of a file open: the way to it is theirs,
/// links and mapped drives on it followed, and only what comes after is walked.
/// With no `folder`, none is allowed.
pub fn resolve_from(disk: &dyn Disk, candidate: &Path, folder: &Path) -> Resolved {
    let mut allowed = Vec::new();
    if !folder.as_os_str().is_empty() {
        allowed.push(folder.to_owned());
        let asking = Asking {
            disk,
            allowed: &allowed,
            whole: true,
        };
        let folder = Known::read(folder).ok();
        if let Some(Ok(found)) = folder.and_then(|folder| asking.canonicalize(&folder)) {
            allowed.push(found);
        }
    }
    let asking = Asking {
        disk,
        allowed: &allowed,
        whole: true,
    };
    walk(&asking, candidate)
}

fn walk(asking: &Asking<'_>, candidate: &Path) -> Resolved {
    let allowed = asking.allowed;
    let mut at = match Known::read(candidate) {
        Ok(at) if at.may(allowed) => at,
        Ok(_) | Err(Unknown::Elsewhere) => return Resolved::Unreachable(candidate.to_owned()),
        Err(Unknown::NoPath(error)) => return Resolved::Missing(PathBuf::new(), Vec::new(), error),
    };
    let mut links = 0;
    'walk: loop {
        let Start {
            mut here,
            share,
            mut ahead,
            mut own,
        } = asking.start(&at);
        while let Some(part) = ahead.pop_front() {
            let on_the_way = own > 0;
            own = own.saturating_sub(1);
            if part == ".." {
                here.names.pop();
                here = here.placed();
                continue;
            }
            let missing = |here: &Known, ahead: VecDeque<OsString>, error| {
                let rest = std::iter::once(part.clone()).chain(ahead).collect();
                Resolved::Missing(here.path(), rest, error)
            };
            // `x:y` is a stream of a file, or a path of its own: no file.
            if cfg!(windows) && part.to_string_lossy().contains(':') {
                return missing(&here, ahead, io::ErrorKind::InvalidFilename);
            }
            let mut next = here.clone();
            next.names.push(part.clone());
            let next = next.placed();
            match asking.is_link(&next) {
                Some(Ok(false)) => {
                    here = next;
                    continue;
                }
                Some(Ok(true)) => {}
                // The user may pass through it to the folder, and not look.
                Some(Err(error))
                    if on_the_way && error.kind() == io::ErrorKind::PermissionDenied =>
                {
                    here = next;
                    continue;
                }
                Some(Err(error)) => return missing(&here, ahead, error.kind()),
                None => return Resolved::Unreachable(with(next.path(), &ahead)),
            }
            // A link (on Windows also a junction): where it leads, read,
            // and looked at only if it stays where a look is allowed.
            links += 1;
            let target = match asking.read_link(&next) {
                Some(Ok(target)) => target,
                Some(Err(error)) => return missing(&here, ahead, error.kind()),
                None => return Resolved::Unreachable(with(next.path(), &ahead)),
            };
            let Some(mut led) = led_to(&here, &target, share).filter(|led| led.may(allowed)) else {
                return Resolved::Unreachable(with(here.path().join(&target), &ahead));
            };
            if links > LINKS_MAX {
                return Resolved::TooManyLinks;
            }
            led.names.extend(ahead);
            at = led.placed();
            if !at.may(allowed) {
                return Resolved::Unreachable(at.path());
            }
            continue 'walk;
        }
        return match asking.canonicalize(&here) {
            Some(Ok(found)) => Resolved::Found(found),
            Some(Err(_)) => Resolved::Unresolved(here.path()),
            None => Resolved::Unreachable(here.path()),
        };
    }
}

/// `path`, with `names` after it.
fn with(path: PathBuf, names: &VecDeque<OsString>) -> PathBuf {
    let mut text = path.into_os_string();
    for name in names {
        text.push(std::path::MAIN_SEPARATOR_STR);
        text.push(name);
    }
    PathBuf::from(text)
}

/// `path` resolved as [`resolve`] resolves it, in place of
/// [`std::fs::canonicalize`]: `None` for nothing there, or a way to another
/// computer or a device, which is not followed. The system's part of it is
/// done by `disk`.
pub fn canonical_on(disk: &dyn Disk, path: &Path, allowed: &[PathBuf]) -> Option<PathBuf> {
    match resolve_on(disk, path, allowed) {
        Resolved::Found(found) => Some(found),
        Resolved::Missing(..)
        | Resolved::Unresolved(_)
        | Resolved::Unreachable(_)
        | Resolved::TooManyLinks => None,
    }
}

/// Whether `resolved`, a path [`resolve`] found, is inside an allowed folder.
pub fn inside(resolved: &Path, allowed: &[PathBuf]) -> bool {
    allowed.iter().any(|folder| resolved.starts_with(folder))
}

/// Where a file that may not be there yet is read and written, such as the
/// review report beside the case.
#[derive(Debug, PartialEq, Eq)]
pub enum Beside {
    /// At this path: its folder resolved, inside an allowed folder, and
    /// nothing there that is a link.
    At(PathBuf),
    /// Its folder is outside the allowed folders, or reached through a
    /// link to another computer or a device; or it has no file name.
    Outside,
    /// What is at its name is a link (on Windows also a junction), not
    /// followed.
    Link,
    /// Its folder is not there.
    Missing,
}

/// Where the file `path` names is read and written: in its folder,
/// resolved as [`resolve`] resolves it and inside an allowed folder, by its
/// own name, which must not be a link. Asked again before each read and
/// write, and the answer used for it, so a link or junction put on the way
/// since leads nowhere else (MF3).
pub fn beside(path: &Path, allowed: &[PathBuf]) -> Beside {
    beside_on(&System, path, allowed)
}

/// [`beside`], the system's part of it done by `disk`.
pub fn beside_on(disk: &dyn Disk, path: &Path, allowed: &[PathBuf]) -> Beside {
    let Some((folder, name)) = split(path) else {
        return Beside::Outside;
    };
    let folder = match resolve_on(disk, &folder, allowed) {
        Resolved::Found(folder) => folder,
        Resolved::Unreachable(_) | Resolved::TooManyLinks => return Beside::Outside,
        Resolved::Missing(..) | Resolved::Unresolved(_) => return Beside::Missing,
    };
    if !inside(&folder, allowed) {
        return Beside::Outside;
    }
    let Ok(mut at) = Known::read(&folder) else {
        return Beside::Outside;
    };
    at.names.push(name);
    // Looked at itself, never followed: the folder holds no link.
    let asking = Asking {
        disk,
        allowed,
        whole: false,
    };
    let at = match asking.is_link(&at) {
        None => return Beside::Outside,
        Some(Ok(true)) => return Beside::Link,
        Some(_) => at.path(),
    };
    Beside::At(at)
}

/// The folder `path` names a file in, by its words, and the file's name, one
/// part by itself; `None` for a path in no form known, or with no name.
pub fn split(path: &Path) -> Option<(PathBuf, OsString)> {
    let mut at = Known::read(path).ok()?;
    let name = at.names.pop()?;
    let is_name = name != ".." && !(cfg!(windows) && name.to_string_lossy().contains(':'));
    is_name.then(|| (at.path(), name))
}

/// Where the link in the folder `here`, resolved, leads by its `target`, as
/// Windows or Unix reads it; `None` for a target in no form known. On Windows
/// also for a path from a root with no drive into the system's own names for
/// devices and shares (`\Device\Mup\host`, `\??\UNC\host`,
/// `\GLOBAL??\...`); any other such target (`\data\cases`) is of the
/// link's own drive, as Windows reads a relative link. A drive in a link
/// found on a `share` is one of that computer, or of whichever looks: such a
/// target is not read as one of this computer.
fn led_to(here: &Known, target: &Path, share: bool) -> Option<Known> {
    use std::path::Component;
    const SYSTEM: [&str; 6] = [
        "device",
        "??",
        "global??",
        "dosdevices",
        "globalroot",
        "global",
    ];
    if cfg!(windows) {
        let mut parts = target.components();
        if matches!(parts.next(), Some(Component::Prefix(_))) {
            let led = Known::read_raw(target).ok()?;
            return (target.has_root() && (led.on_a_share() || !share)).then_some(led);
        }
        if target.has_root() {
            let first = parts.next()?.as_os_str().to_string_lossy().to_lowercase();
            let text = target.to_string_lossy();
            let doubled = text[1..].starts_with(['/', '\\']);
            if share || doubled || SYSTEM.contains(&first.as_str()) {
                return None;
            }
        }
    }
    Known::read_raw(&here.path().join(target)).ok()
}

/// Whether `candidate` may be looked at: a path on this computer, or one on
/// a share an allowed folder is on. A device path (`\\.\x`, `\\?\GLOBALROOT`)
/// never is; a disk of this computer by its volume's name
/// (`\\?\Volume{...}`, where a folder a disk is mounted on leads) is.
///
/// Written with `/`, as a client may give a resolved path
/// (`//?/C:/cases/x`), the same prefixes are read as with `\`, as Windows
/// reads them, its `..` taken out first: `//?/C:` is a disk of this computer,
/// never a share `C:` on a host `?`; `//?/UNC/host/share` and
/// `//?/C:/../UNC/host/share` are that share; `//./x` is a device.
pub fn reachable(candidate: &Path, allowed: &[PathBuf]) -> bool {
    Known::read(candidate).is_ok_and(|at| at.may(allowed))
}

#[cfg(test)]
mod tests {
    use super::{Beside, beside};
    #[cfg(windows)]
    use super::{Known, Resolved, led_to, reachable, resolve};
    use crate::tried::tried;
    #[cfg(windows)]
    use std::path::{Path, PathBuf};

    #[cfg(windows)]
    #[test]
    fn a_share_is_looked_at_only_when_an_allowed_folder_is_on_it() {
        let allowed = [
            PathBuf::from(r"\\?\UNC\nas\safety"),
            PathBuf::from(r"\\?\C:\cases"),
        ];
        assert!(reachable(Path::new(r"C:\cases\x.txt"), &allowed));
        assert!(reachable(Path::new(r"\\NAS\Safety\x.txt"), &allowed));
        assert!(!reachable(Path::new(r"\\attacker\s\x.txt"), &allowed));
        assert!(!reachable(Path::new(r"\\?\UNC\attacker\s\x.txt"), &allowed));
        assert!(!reachable(Path::new(r"\\.\pipe\x"), &allowed));
        assert!(!reachable(Path::new(r"\\?\GLOBALROOT\x"), &allowed));
        assert!(reachable(Path::new(r"\\?\Volume{0}\x"), &allowed));
        // Written with `/`, as a client may give a resolved path: a disk
        // of this computer, or a device, never a share on a host `?`.
        assert!(reachable(Path::new("//?/C:/cases/x.txt"), &allowed));
        assert!(!reachable(Path::new("//?/UNC/attacker/s/x.txt"), &allowed));
        assert!(!reachable(Path::new("//?/GLOBALROOT/x"), &allowed));
        assert!(!reachable(Path::new("//./pipe/x"), &allowed));
        assert!(reachable(Path::new("//?/UNC/nas/safety/x.txt"), &allowed));
        assert!(reachable(Path::new(r"\\?/C:/cases/x.txt"), &allowed));
        // Another letter that is a small `k` or `s` somewhere is another host.
        let kelvin = [PathBuf::from(r"\\kilo\safety")];
        assert!(reachable(Path::new(r"\\KILO\safety\x"), &kelvin));
        assert!(!reachable(Path::new("\\\\\u{212a}ilo\\safety\\x"), &kelvin));
        let here = Known::read(Path::new(r"C:\cases\in")).expect("known");
        let link_reachable = |target: &Path, allowed: &[PathBuf]| {
            led_to(&here, target, false).is_some_and(|led| led.may(allowed))
        };
        // A link's target from a root with no drive is the system's own
        // name for a device or a share.
        assert!(!link_reachable(Path::new(r"\Device\Mup\host\s"), &allowed));
        assert!(!link_reachable(Path::new(r"\??\UNC\host\s"), &allowed));
        assert!(!link_reachable(
            Path::new(r"\GLOBAL??\UNC\host\s"),
            &allowed
        ));
        assert!(link_reachable(Path::new(r"C:\cases\y"), &allowed));
        // A root with no drive otherwise is the link's own drive.
        assert!(link_reachable(Path::new(r"\cases\y"), &allowed));
        assert!(link_reachable(Path::new(r"..\y"), &allowed));
        // A path on another computer is not looked at, and a relative
        // part of one not either.
        let started = std::time::Instant::now();
        assert!(matches!(
            resolve(Path::new(r"\\192.0.2.71\share\x.txt"), &allowed),
            Resolved::Unreachable(_)
        ));
        assert_eq!(
            beside(Path::new(r"\\192.0.2.72\share\x.json"), &allowed),
            Beside::Outside
        );
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }

    /// Every link is read where it is, and where it leads is judged before
    /// anything is asked there: no part of another computer's path is.
    #[cfg(windows)]
    #[test]
    fn nothing_is_asked_past_a_link_to_another_computer() {
        use super::{Disk, resolve_on};
        use std::cell::RefCell;
        use std::io;

        /// `C:\cases\link` leads to `target`, `C:\cases\hop` to it.
        struct Links {
            target: &'static str,
            asked: RefCell<Vec<String>>,
        }
        impl Links {
            fn ask(&self, path: &Path) -> String {
                let text = path.to_string_lossy().to_lowercase();
                self.asked.borrow_mut().push(text.clone());
                text
            }
        }
        impl Disk for Links {
            fn is_link(&self, path: &Path) -> io::Result<bool> {
                let text = self.ask(path);
                Ok(text.ends_with("link") || text.ends_with("hop"))
            }
            fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
                let hop = self.ask(path).ends_with("hop");
                Ok(PathBuf::from(if hop { "link" } else { self.target }))
            }
            fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
                self.ask(path);
                Ok(path.to_owned())
            }
        }
        let allowed = [
            PathBuf::from(r"\\nas\safety\cases"),
            PathBuf::from(r"C:\cases"),
        ];
        let resolved = |target: &'static str, path: &str| {
            let links = Links {
                target,
                asked: RefCell::default(),
            };
            let found = resolve_on(&links, Path::new(path), &allowed);
            (found, links.asked.into_inner())
        };
        for target in [
            r"\\host\share",
            r"\\?\UNC\host\share",
            r"\??\UNC\host\share",
            r"\Device\Mup\host\share",
            r"\\.\UNC\host\share",
            "//host/share",
            r"\\nas\other",
        ] {
            for path in [r"C:\cases\link\x.sacm", r"C:\cases\hop\x.sacm"] {
                let (found, asked) = resolved(target, path);
                assert!(
                    matches!(&found, Resolved::Unreachable(to) if to.ends_with("x.sacm")),
                    "{target} {path}: {found:?}"
                );
                assert!(!asked.is_empty());
                for path in asked {
                    assert!(
                        r"\\?\c:\cases\link".starts_with(&path) || path == r"\\?\c:\cases\hop",
                        "{target}: asked of {path}"
                    );
                    assert!(
                        path.starts_with(r"\\?\c:\")
                            && !path.contains("host")
                            && !path.contains("x.sacm"),
                        "{target}: asked of {path}"
                    );
                }
            }
        }
        // On this computer, or on the share of a folder allowed, it is
        // followed.
        for (target, to) in [
            (r"D:\data", r"\\?\D:\data\x.sacm"),
            (r"\\nas\safety\y", r"\\?\UNC\nas\safety\y\x.sacm"),
        ] {
            let (found, _) = resolved(target, r"C:\cases\hop\x.sacm");
            assert_eq!(found, Resolved::Found(PathBuf::from(to)), "{target}");
        }
    }

    /// The guard of every test here and in the crates that use this one, alone:
    /// nothing is asked.
    #[cfg(windows)]
    #[test]
    fn a_test_asks_the_system_of_no_other_computer() {
        super::asks_here(Path::new(r"C:\cases\x"));
        for path in [r"\\host\share\x", r"\\?\UNC\host\share", r"\\.\pipe\x"] {
            let asked = std::panic::catch_unwind(|| super::asks_here(Path::new(path)));
            assert!(asked.is_err(), "{path}");
        }
    }

    /// By its names alone, so held on every system.
    #[test]
    fn where_other_computers_folders_are_mounted_is_known_by_custom() {
        let of = |path: &str, alike: bool| {
            let names: Vec<_> = path.split('/').map(std::ffi::OsString::from).collect();
            super::mounted_from(&names, alike).map(|(at, host)| format!("{at} {host}"))
        };
        let net = Some("/net host".to_owned());
        assert_eq!(of("net/host/share/x", false), net);
        assert_eq!(of("net/host", false), net);
        assert_eq!(of("System/Volumes/Data/net/host/x", true), net);
        assert_eq!(of("NET/host", true), net);
        assert_eq!(
            of("Network/Servers/host/x", true),
            Some("/Network/Servers host".to_owned())
        );
        for path in ["net", "home/net/host", "NET/host", "nets/host", "net/.."] {
            assert_eq!(of(path, false), None, "{path}");
        }
    }

    #[test]
    fn a_file_beside_is_in_its_folder_resolved_and_never_a_link() {
        let root = std::env::temp_dir().join(format!("af-files-beside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let allowed_folder = root.join("allowed");
        let outside = root.join("outside");
        assert!(std::fs::create_dir_all(&allowed_folder).is_ok());
        assert!(std::fs::create_dir_all(&outside).is_ok());
        let allowed = [std::fs::canonicalize(&allowed_folder).unwrap_or_default()];
        let report = allowed_folder.join("x.review.json");
        assert_eq!(
            beside(&report, &allowed),
            Beside::At(allowed[0].join("x.review.json"))
        );
        assert_eq!(
            beside(&outside.join("x.review.json"), &allowed),
            Beside::Outside
        );
        assert_eq!(
            beside(&allowed_folder.join("gone").join("x.json"), &allowed),
            Beside::Missing
        );
        assert!(std::fs::write(outside.join("y.json"), b"{}").is_ok());
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(outside.join("y.json"), &report).is_ok();
        #[cfg(windows)]
        let linked = std::os::windows::fs::symlink_file(outside.join("y.json"), &report).is_ok();
        if tried(linked, "a link") {
            assert_eq!(beside(&report, &allowed), Beside::Link);
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
