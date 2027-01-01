//! Where the files are that the case open names by an `href`: a path the user
//! did not choose, looked up only on this computer, or on the share the case
//! is on (#1823). And where what is kept beside a file is, the recovery copies
//! and the review's report, which the user did not name either.

use crate::saving::{folder_named, resolved};
use af_files::paths::{Disk, Resolved, resolve_from, resolve_on, split};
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

    /// `path` by its words alone: nothing is asked of it.
    pub(crate) fn not_asked(path: &Path) -> Self {
        Self {
            found: None,
            words: words(path),
            led: None,
        }
    }

    /// Where the file is that `document`, an `href`'s document part of a case
    /// in `folder`, names on this computer or on the share `folder` is on, as
    /// [`leads_to`] finds it: the file a linked file is read from, on every
    /// system, and for a reference that is not read the one it names. One on
    /// another computer is told by its words alone (#1823).
    pub(crate) fn named(folder: &Path, document: &str, look: &dyn Disk) -> Option<Self> {
        let path = af_api::linked_path(folder, document)
            .or_else(|| af_api::local_path(folder, document))?;
        let mut led = None;
        let found = match leads_to(&path, folder, look) {
            Resolved::Found(file) => Some(file),
            Resolved::Unreachable(to) => {
                led = Some(words(&to));
                None
            }
            Resolved::Unresolved(_) | Resolved::TooManyLinks => None,
            // Not there: where a file of that name would be made.
            Resolved::Missing(..) => {
                split(&path).and_then(|(on, name)| match leads_to(&on, folder, look) {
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

/// What is asked where a path leads: [`af_files::paths::System`], or a stand-in
/// for it in a test.
pub(crate) type Look = &'static (dyn Disk + Sync);

/// Where `path`, named by an `href` of the case in `folder`, leads: found a
/// part at a time from `folder`, which the user opened the case in, a link
/// followed only to a place on this computer or on the share `folder` is on, by
/// its path or resolved. Nothing is asked of a path anywhere else.
pub(crate) fn leads_to(path: &Path, folder: &Path, look: &dyn Disk) -> Resolved {
    if starts_doubled(path) {
        return Resolved::Unreachable(path.to_owned());
    }
    resolve_from(look, path, folder)
}

/// Unix may read a path that starts with two separators in a way of its own;
/// Windows' are judged as they are read.
fn starts_doubled(path: &Path) -> bool {
    !cfg!(windows) && path.to_string_lossy().starts_with("//")
}

/// Where `path`, in or at `folder`, is: a folder the user added once, which is
/// on a list since. The walk begins at the root, so that a folder, or one on
/// the way to it, that is a link to another computer by now is not followed;
/// the share it was on when added is looked at. `None` where nothing is there,
/// or it is not looked for.
pub(crate) fn from_the_root(path: &Path, folder: &str, look: Look) -> Option<PathBuf> {
    if starts_doubled(path) {
        return None;
    }
    match resolve_on(look, path, &[folder.into()]) {
        Resolved::Found(at) | Resolved::Unresolved(at) => Some(at),
        Resolved::Missing(..) | Resolved::Unreachable(_) | Resolved::TooManyLinks => None,
    }
}

/// Where a file kept beside the file open is, by [`beside`].
#[derive(Debug)]
pub(crate) enum Beside {
    /// Here, links followed; or, where nothing is there yet, where it would be.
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
        // In the folder the walk came to, never by the path as given, which
        // the system may follow to another place than the walk did.
        Resolved::Missing(mut at, rest, ErrorKind::NotFound | ErrorKind::NotADirectory)
            if !at.as_os_str().is_empty() && !rest.iter().any(|name| name == "..") =>
        {
            at.extend(rest);
            Beside::At(at)
        }
        Resolved::Missing(_, _, error) => Beside::NotTold(error.into()),
        Resolved::TooManyLinks => Beside::NotTold(ErrorKind::Other.into()),
        Resolved::Unreachable(_) => Beside::Elsewhere,
    }
}

/// `path` as it is given, absolute, its `..` taken and its slashes alike,
/// and on Windows with no verbatim prefix and in small letters: names there
/// differ by more than their letters' case. Nothing is asked of the system.
pub(crate) fn words(path: &Path) -> String {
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
