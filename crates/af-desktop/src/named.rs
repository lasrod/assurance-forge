//! Where the files are that the case open names by an `href`: a path the user
//! did not choose, looked up only on this computer, or on the share the case
//! is on (#1823). And where what is kept beside a file is, the recovery copies
//! and the review's report, which the user did not name either.

use crate::saving::{folder_named, resolved};
use af_files::paths::{Resolved, split};
use std::path::{Path, PathBuf};

/// Where a file is, to tell whether two paths name one file.
#[derive(Clone, Debug)]
pub(crate) struct Place {
    /// As the system resolves it; `None` where it cannot, as on a volume it
    /// has no name for (a RAM disk), and where it is not asked.
    found: Option<PathBuf>,
    /// The path as given, as [`words`] writes it.
    words: String,
    /// The path a link on the way leads to, which was not followed, as
    /// [`words`] writes it.
    led: Option<String>,
}

impl Place {
    /// Where `path` is, which the user chose, or the case's own file.
    pub(crate) fn of(path: &Path) -> Self {
        Self {
            found: resolved(path),
            words: words(path),
            led: None,
        }
    }

    /// Where the file is that `document`, an `href`'s document part of a case
    /// in `folder`, names on this computer or on the share `folder` is on, as
    /// [`leads_to`] finds it. One on another computer is told by its words
    /// alone (#1823).
    pub(crate) fn named(
        folder: &Path,
        document: &str,
        look: impl Fn(&Path, &[PathBuf]) -> Resolved,
    ) -> Option<Self> {
        let path = af_api::local_path(folder, document)?;
        let mut led = None;
        let found = match leads_to(&path, folder, &look) {
            Resolved::Found(file) => Some(file),
            Resolved::Unreachable(to) => {
                led = Some(words(&to));
                None
            }
            Resolved::Unresolved(_) | Resolved::TooManyLinks => None,
            // Not there: where a file of that name would be made.
            Resolved::Missing(..) => {
                split(&path).and_then(|(on, name)| match leads_to(&on, folder, &look) {
                    Resolved::Found(on) => Some(on.join(name)),
                    _ => None,
                })
            }
        };
        Some(Self {
            found,
            words: words(&path),
            led,
        })
    }

    /// Whether both are one file: resolved where both are, and otherwise by
    /// their words, those of what one resolves to among them, as a mapped
    /// drive resolves to its share (#1823), and those of where a link leads.
    pub(crate) fn is(&self, other: &Self) -> bool {
        if let (Some(one), Some(other)) = (&self.found, &other.found) {
            return one == other;
        }
        let names = |place: &Self| {
            let found = place.found.as_deref().map(words);
            [Some(place.words.clone()), found, place.led.clone()]
        };
        let theirs = names(other);
        names(self)
            .iter()
            .flatten()
            .any(|one| theirs.iter().flatten().any(|other| one == other))
    }
}

/// How a path is resolved: [`af_files::paths::resolve`], or a stand-in for it
/// in a test.
pub(crate) type Look = fn(&Path, &[PathBuf]) -> Resolved;

/// Where `path`, named by an `href` of the case in `folder`, leads: found a
/// part at a time by `look`, a link followed only to a place on this computer
/// or on the share the case's folder is on, by its path or resolved. Nothing
/// is asked of a path anywhere else.
pub(crate) fn leads_to(
    path: &Path,
    folder: &Path,
    look: impl Fn(&Path, &[PathBuf]) -> Resolved,
) -> Resolved {
    // Unix may read a path that starts with two separators in a way of its
    // own; Windows' are judged as they are read.
    if !cfg!(windows) && path.to_string_lossy().starts_with("//") {
        return Resolved::Unreachable(path.to_owned());
    }
    let mut folders = Vec::new();
    // None for a case with no folder.
    if !folder.as_os_str().is_empty() {
        folders.push(folder.to_owned());
        // The user opened the case there, through a link or a mapped drive
        // perhaps. Asked by `look` too, so that a stand-in is asked of it all.
        if let Resolved::Found(resolved) = look(folder, &folders) {
            folders.push(resolved);
        }
    }
    look(path, &folders)
}

/// Where a file kept beside the file open is, by [`beside`].
#[derive(Debug)]
pub(crate) enum Beside {
    /// Here, links followed; or, where nothing is there yet, by its own path.
    At(PathBuf),
    /// Behind a link to another computer, which is not followed.
    Elsewhere,
    /// The system does not say: nothing more is asked.
    NotTold(std::io::Error),
}

/// Where `path`, kept in or below `folder`, the folder of the file open, is:
/// found as what an `href` names is, since anyone may have put a link there.
/// The file is read and written where this says, never by `path` itself.
pub(crate) fn beside(path: &Path, folder: &Path, look: Look) -> Beside {
    use std::io::ErrorKind;
    match leads_to(path, folder_named(folder), look) {
        Resolved::Found(at) | Resolved::Unresolved(at) => Beside::At(at),
        Resolved::Missing(_, ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Beside::At(path.to_owned())
        }
        Resolved::Missing(_, error) => Beside::NotTold(error.into()),
        Resolved::TooManyLinks => Beside::NotTold(ErrorKind::Other.into()),
        Resolved::Unreachable(_) => Beside::Elsewhere,
    }
}

/// `path` as it is given, absolute, its `..` taken and its slashes alike,
/// and on Windows with no verbatim prefix and in small letters: names there
/// differ by more than their letters' case. Nothing is asked of the system.
fn words(path: &Path) -> String {
    use std::path::Component;
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
    let mut start = String::new();
    let mut names: Vec<std::borrow::Cow<'_, str>> = Vec::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => start.push_str(&prefix.as_os_str().to_string_lossy()),
            Component::ParentDir => {
                names.pop();
            }
            Component::Normal(name) => names.push(name.to_string_lossy()),
            Component::RootDir | Component::CurDir => {}
        }
    }
    if !cfg!(windows) {
        return format!("/{}", names.join("/"));
    }
    // A share written so that the prefix is not read as one: `\\\host\x`.
    if start.is_empty() && path.to_string_lossy().starts_with(r"\\") {
        start.push('\\');
    }
    let text = format!("{start}\\{}", names.join("\\")).to_lowercase();
    let plain = text.strip_prefix(r"\\?\");
    match plain.or_else(|| text.strip_prefix(r"\\.\")) {
        Some(plain) => match plain.strip_prefix(r"unc\") {
            Some(share) => format!(r"\\{share}"),
            None => plain.to_owned(),
        },
        None => text,
    }
}
