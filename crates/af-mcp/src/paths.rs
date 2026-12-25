//! Where a path leads, for every path af-mcp opens or writes (MF3, MC16;
//! #1123): the case `open_case` names, the files `cases` and `patterns`
//! list, the files a case cites by `href` (SF6) or as evidence (MF26), and
//! the review report beside the case, read and written.
//!
//! A path is resolved a part at a time: each link on the way is read where
//! it is, never followed by the system, and its target checked before the
//! walk goes on from it. On Windows, a link inside an allowed folder to
//! `\\host\share` would otherwise be followed by the system, which connects
//! to the host and offers it the user's sign-in (an NTLM hash) before
//! anything here could see where it leads. Only once every link is known
//! to stay on this computer, or on a share an allowed folder is on, is the
//! path resolved whole by [`std::fs::canonicalize`].
//!
//! The allowed folders themselves are the user's, written into the
//! client's setup, and resolved as given (`Server::new`).

use std::path::{Path, PathBuf};

/// Links followed on the way before a path is given up: more is a loop, or
/// a case that wants to make af-mcp work.
const LINKS_MAX: usize = 40;

/// Where a path leads, links followed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Resolved {
    /// To this file or folder, resolved as [`std::fs::canonicalize`] gives it.
    Found(PathBuf),
    /// To nothing: this is the nearest folder on its way that is there,
    /// links followed, and itself no link.
    Missing(PathBuf),
    /// To another computer or a device, or through a link to one, not
    /// followed; or through more than [`LINKS_MAX`] links.
    Unreachable,
}

/// Where `candidate` leads, a part at a time: a path that is itself on
/// another computer is not looked at ([`reachable`]); each link on the way
/// is read, never followed, and its target checked by [`link_reachable`]
/// before the walk goes on from it (MC16).
pub(crate) fn resolve(candidate: &Path, allowed: &[PathBuf]) -> Resolved {
    use std::path::Component;
    if !reachable(candidate, allowed) {
        return Resolved::Unreachable;
    }
    // `..` as Windows reads it: taken out of the path as written, before
    // a link is followed (on Unix it is kept, and taken from the resolved
    // folder, which is how Unix reads it).
    let Ok(start) = std::path::absolute(candidate) else {
        return Resolved::Missing(PathBuf::new());
    };
    let mut ahead: std::collections::VecDeque<std::ffi::OsString> =
        std::collections::VecDeque::new();
    let mut here = PathBuf::new();
    let mut links = 0;
    let mut path = start;
    'walk: loop {
        here.clear();
        ahead.clear();
        for component in path.components() {
            match component {
                Component::Prefix(_) | Component::RootDir => here.push(component.as_os_str()),
                Component::CurDir => {}
                _ => ahead.push_back(component.as_os_str().to_owned()),
            }
        }
        while let Some(part) = ahead.pop_front() {
            if part == ".." {
                here.pop();
                continue;
            }
            let next = here.join(&part);
            let Ok(metadata) = std::fs::symlink_metadata(&next) else {
                return Resolved::Missing(here);
            };
            if !metadata.file_type().is_symlink() {
                here = next;
                continue;
            }
            // A link (on Windows also a junction): where it leads, read,
            // and looked at only if it stays where a look is allowed.
            links += 1;
            let Ok(target) = std::fs::read_link(&next) else {
                return Resolved::Missing(here);
            };
            if links > LINKS_MAX || !link_reachable(&target, allowed) {
                return Resolved::Unreachable;
            }
            let mut led = here.join(&target);
            for rest in &ahead {
                led.push(rest);
            }
            let Ok(led) = std::path::absolute(&led) else {
                return Resolved::Missing(here);
            };
            path = led;
            continue 'walk;
        }
        break;
    }
    match std::fs::canonicalize(&here) {
        Ok(found) => Resolved::Found(found),
        Err(_) => Resolved::Missing(here),
    }
}

/// `path` resolved as [`resolve`] resolves it, in place of
/// [`std::fs::canonicalize`]: `None` for nothing there, or a way to another
/// computer or a device, which is not followed.
pub(crate) fn canonical(path: &Path, allowed: &[PathBuf]) -> Option<PathBuf> {
    match resolve(path, allowed) {
        Resolved::Found(found) => Some(found),
        Resolved::Missing(_) | Resolved::Unreachable => None,
    }
}

/// Whether `resolved`, a path [`resolve`] found, is inside an allowed folder.
pub(crate) fn inside(resolved: &Path, allowed: &[PathBuf]) -> bool {
    allowed.iter().any(|folder| resolved.starts_with(folder))
}

/// Where a file that may not be there yet is read and written, such as the
/// review report beside the case.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Beside {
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
pub(crate) fn beside(path: &Path, allowed: &[PathBuf]) -> Beside {
    let Some(name) = path.file_name() else {
        return Beside::Outside;
    };
    let folder = match path.parent().map(|parent| resolve(parent, allowed)) {
        Some(Resolved::Found(folder)) => folder,
        Some(Resolved::Unreachable) => return Beside::Outside,
        Some(Resolved::Missing(_)) | None => return Beside::Missing,
    };
    if !inside(&folder, allowed) {
        return Beside::Outside;
    }
    let at = folder.join(name);
    // Looked at itself, never followed: the folder holds no link.
    if std::fs::symlink_metadata(&at).is_ok_and(|found| found.file_type().is_symlink()) {
        return Beside::Link;
    }
    Beside::At(at)
}

/// Whether a link's `target` may be followed: [`reachable`], and on Windows
/// never a path from a root with no drive into the system's own names for
/// devices and shares (`\Device\Mup\host`, `\??\UNC\host`,
/// `\GLOBAL??\...`). Any other such target (`\data\cases`) is of the
/// link's own drive, as Windows reads a relative link, and is walked on
/// that drive (`PathBuf::join` keeps the drive): never followed by the
/// system, so where it leads is checked part by part like any other.
fn link_reachable(target: &Path, allowed: &[PathBuf]) -> bool {
    use std::path::Component;
    const SYSTEM: [&str; 6] = [
        "device",
        "??",
        "global??",
        "dosdevices",
        "globalroot",
        "global",
    ];
    let mut parts = target.components();
    if cfg!(windows)
        && target.has_root()
        && !matches!(parts.next(), Some(Component::Prefix(_)))
        && parts.next().is_some_and(|first| {
            let first = first.as_os_str().to_string_lossy().to_lowercase();
            SYSTEM.contains(&first.as_str())
        })
    {
        return false;
    }
    reachable(target, allowed)
}

/// The share a Windows path is on, `\\host\share` or `\\?\UNC\host\share`,
/// lowercased; `None` for a path on this computer.
fn share(path: &Path) -> Option<(String, String)> {
    use std::path::{Component, Prefix};
    match path.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::UNC(host, share) | Prefix::VerbatimUNC(host, share) => Some((
                host.to_string_lossy().to_lowercase(),
                share.to_string_lossy().to_lowercase(),
            )),
            _ => None,
        },
        _ => None,
    }
}

/// Whether `candidate` may be looked at: a path on this computer, or one on
/// a share an allowed folder is on. A device path (`\\.\x`, `\\?\GLOBALROOT`)
/// never is; a disk of this computer by its volume's name
/// (`\\?\Volume{...}`, where a folder a disk is mounted on leads) is.
///
/// Written with `/`, as a client may give a resolved path
/// (`//?/C:/cases/x`), the same prefixes are read as with `\`, as Windows
/// reads them: `//?/C:` is a disk of this computer, never a share `C:` on
/// a host `?`; `//?/UNC/host/share` is that share; `//./x` is a device.
pub(crate) fn reachable(candidate: &Path, allowed: &[PathBuf]) -> bool {
    use std::path::{Component, Prefix};
    if cfg!(windows) {
        let text = candidate.to_string_lossy();
        let bytes = text.as_bytes();
        let slashed = bytes.len() >= 4
            && bytes[..4].contains(&b'/')
            && bytes[..2].iter().all(|byte| matches!(byte, b'/' | b'\\'))
            && matches!(bytes[2], b'?' | b'.')
            && matches!(bytes[3], b'/' | b'\\');
        if slashed {
            return reachable(Path::new(&text.replace('/', "\\")), allowed);
        }
    }
    let device = match candidate.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::DeviceNS(_) => true,
            Prefix::Verbatim(name) => !name.to_string_lossy().starts_with("Volume{"),
            _ => false,
        },
        _ => false,
    };
    if device {
        return false;
    }
    match share(candidate) {
        None => true,
        Some(on) => allowed
            .iter()
            .any(|folder| share(folder).as_ref() == Some(&on)),
    }
}

#[cfg(test)]
mod tests {
    use super::{Beside, beside};
    #[cfg(windows)]
    use super::{Resolved, link_reachable, reachable, resolve};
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
        assert_eq!(
            resolve(Path::new(r"\\192.0.2.71\share\x.txt"), &allowed),
            Resolved::Unreachable
        );
        assert_eq!(
            beside(Path::new(r"\\192.0.2.72\share\x.json"), &allowed),
            Beside::Outside
        );
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }

    #[test]
    fn a_file_beside_is_in_its_folder_resolved_and_never_a_link() {
        let root = std::env::temp_dir().join(format!("af-mcp-beside-{}", std::process::id()));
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
