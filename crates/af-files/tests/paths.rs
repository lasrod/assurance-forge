//! What `af_files::paths` asks the system of, on Windows: a stand-in answers,
//! and records each question. None is of another computer than the one whose
//! share a folder allowed is on, however a path or a link's target is written.
//! Nothing is asked of the system, and no link is made.
#![cfg(windows)]

use af_files::paths::{Disk, Resolved, resolve_from, resolve_on};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

/// A disk of links and folders by their paths in small letters, plain: any
/// other path is a file or a folder there.
#[derive(Default)]
struct Fake {
    links: HashMap<String, String>,
    /// Folders that may be passed through and not looked at.
    closed: Vec<&'static str>,
    /// What a start of a path is resolved to.
    mapped: Vec<(&'static str, &'static str)>,
    asked: RefCell<Vec<String>>,
}

/// `path` in small letters, with no verbatim start.
fn plain(path: &Path) -> String {
    let text = path.to_string_lossy().to_lowercase();
    match text.strip_prefix(r"\\?\unc\") {
        Some(share) => format!(r"\\{share}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned(),
    }
}

impl Fake {
    fn of(links: &[(&str, &str)]) -> Self {
        let links = links.iter();
        Self {
            links: links
                .map(|(at, to)| ((*at).to_owned(), (*to).to_owned()))
                .collect(),
            ..Self::default()
        }
    }

    fn ask(&self, path: &Path) -> io::Result<String> {
        let text = path.to_string_lossy().into_owned();
        self.asked.borrow_mut().push(text);
        let text = plain(path);
        if self.closed.contains(&text.as_str()) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(text)
    }
}

impl Fake {
    /// `text` where a mapped drive has it.
    fn on_its_share(&self, text: String) -> String {
        let mapped = self.mapped.iter().find_map(|(from, to)| {
            let rest = text.strip_prefix(from)?;
            Some(plain(Path::new(&format!("{to}{rest}"))))
        });
        mapped.unwrap_or(text)
    }
}

impl Disk for Fake {
    fn is_link(&self, path: &Path) -> io::Result<bool> {
        let text = self.ask(path)?;
        Ok(self.links.contains_key(&self.on_its_share(text)))
    }

    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        let text = self.ask(path)?;
        let target = self.links.get(&self.on_its_share(text));
        target
            .map(PathBuf::from)
            .ok_or_else(|| io::ErrorKind::InvalidInput.into())
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        let text = self.ask(path)?;
        for (from, to) in &self.mapped {
            if let Some(rest) = text.strip_prefix(from) {
                return Ok(PathBuf::from(format!("{to}{rest}")));
            }
        }
        Ok(path.to_owned())
    }
}

/// Whether Windows, asked of `path`, asks only this computer or the share
/// `\\nas\safety`: by its own reading of the words, not this crate's.
fn is_near(path: &str) -> bool {
    let Ok(path) = std::path::absolute(path) else {
        return false;
    };
    let text = path.to_string_lossy().to_lowercase();
    let on = |text: &str, root: &str| {
        text.strip_prefix(root)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'))
    };
    let drive = |text: &str| {
        let bytes = text.as_bytes();
        bytes.len() > 2 && bytes[0].is_ascii_lowercase() && &bytes[1..3] == br":\"
    };
    if text.contains('/') {
        return false;
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) => drive(rest) || on(rest, r"unc\nas\safety") || rest.starts_with("volume{"),
        None => drive(&text) || on(&text, r"\\nas\safety"),
    }
}

#[track_caller]
fn asked_near(disk: &Fake, of: &str) -> usize {
    let asked = disk.asked.take();
    for path in &asked {
        assert!(is_near(path), "{of}: asked of {path}");
    }
    asked.len()
}

fn allowed() -> Vec<PathBuf> {
    [r"C:\cases", r"\\nas\safety\cases"]
        .map(PathBuf::from)
        .to_vec()
}

/// Paths that become another computer's once they are joined or made
/// absolute: a verbatim path, in which `/` separates nothing, and one whose
/// `..` takes the drive away.
const TURNING: [&str; 9] = [
    r"\\?\C:\//host/share/x.sacm",
    r"\\?\C:\cases\//host/share/x.sacm",
    r"\\?\C:\/\host\share\x.sacm",
    r"\\?\UNC\nas\safety\//host/share/x.sacm",
    "//?/C:/../UNC/host/share/x.sacm",
    "//?/C:/cases/../../UNC/host/share/x.sacm",
    r"\\?/C:/../UNC/host/share/x.sacm",
    "//?/C:/../GLOBALROOT/Device/Mup/host/share/x.sacm",
    r"\\?\UNC\nas\safety/../../host/share\x.sacm",
];

#[test]
fn a_path_that_turns_into_another_computers_is_not_asked_of() {
    for path in TURNING {
        let disk = Fake::default();
        let found = resolve_on(&disk, Path::new(path), &allowed());
        asked_near(&disk, path);
        assert!(
            matches!(found, Resolved::Unreachable(_)),
            "{path}: {found:?}"
        );
        assert!(!af_files::paths::reachable(Path::new(path), &allowed()));

        let disk = Fake::of(&[(r"c:\cases\link", path)]);
        let found = resolve_on(&disk, Path::new(r"C:\cases\link\y.sacm"), &allowed());
        assert!(asked_near(&disk, path) > 0);
        assert!(
            matches!(found, Resolved::Unreachable(_)),
            "a link to {path}: {found:?}"
        );
    }
}

/// Numbers that look random and are the same each time.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(count).unwrap_or(1)).unwrap_or(0)
    }

    fn of(&mut self, from: &[&'static str]) -> &'static str {
        from[self.below(from.len())]
    }

    fn path(&mut self) -> String {
        const STARTS: [&str; 16] = [
            "",
            r"C:\cases\",
            r"C:\",
            "C:",
            r"\\?\C:\",
            r"\\?\C:\cases\",
            "//?/C:/",
            r"\\?/C:/",
            r"\\nas\safety\",
            "//nas/safety/",
            r"\\?\UNC\nas\safety\",
            "//?/UNC/nas/safety/",
            r"\\?\Volume{0}\",
            r"\\.\",
            r"\??\",
            r"\\",
        ];
        const BETWEEN: [&str; 10] = [r"\", r"\", "/", "/", r"\\", "//", r"\/", r"/\", r"\\\", ""];
        const NAMES: [&str; 26] = [
            "..",
            "..",
            "..",
            "",
            ".",
            "?",
            "??",
            "C:",
            "D:",
            "UNC",
            "UNC",
            "host",
            "host",
            "share",
            "nas",
            "safety",
            "cases",
            "link",
            "link",
            "a",
            "x.sacm",
            "GLOBALROOT",
            "Device",
            "Mup",
            "Volume{0}",
            ".. ",
        ];
        let mut path = self.of(&STARTS).to_owned();
        for _ in 0..self.below(9) {
            path.push_str(self.of(&NAMES));
            path.push_str(self.of(&BETWEEN));
        }
        path
    }
}

/// A disk on which any path may be a link, to anywhere.
struct Anywhere {
    numbers: RefCell<Numbers>,
    asked: RefCell<Vec<String>>,
}

impl Anywhere {
    fn ask(&self, path: &Path) -> usize {
        self.asked
            .borrow_mut()
            .push(path.to_string_lossy().into_owned());
        self.numbers.borrow_mut().below(8)
    }
}

impl Disk for Anywhere {
    fn is_link(&self, path: &Path) -> io::Result<bool> {
        match self.ask(path) {
            0 => Err(io::ErrorKind::PermissionDenied.into()),
            at => Ok(at < 4),
        }
    }

    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        let _ = self.ask(path);
        Ok(self.numbers.borrow_mut().path().into())
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        match self.ask(path) {
            0 => Err(io::ErrorKind::PermissionDenied.into()),
            1 => Ok(self.numbers.borrow_mut().path().into()),
            _ => Ok(path.to_owned()),
        }
    }
}

#[test]
fn no_mix_of_what_a_path_is_written_with_is_asked_of_another_computer() {
    let disk = Anywhere {
        numbers: RefCell::new(Numbers(0x9E37_79B9_7F4A_7C15)),
        asked: RefCell::default(),
    };
    let allowed = allowed();
    let mut numbers = Numbers(0x2545_F491_4F6C_DD1D);
    let (mut asked, mut found) = (0, 0);
    for _ in 0..60_000 {
        let path = numbers.path();
        for resolved in [
            resolve_on(&disk, Path::new(&path), &allowed),
            resolve_from(&disk, Path::new(&path), &allowed[1]),
        ] {
            found += usize::from(matches!(resolved, Resolved::Found(_)));
        }
        for of in disk.asked.take() {
            assert!(is_near(&of), "{path}: asked of {of}");
            asked += 1;
        }
    }
    // Enough of them are walked to say something.
    assert!(asked > 50_000 && found > 5_000, "{asked} {found}");
}

/// A folder the user may pass through and not look into, on the way to the
/// case's own, stops nothing: it is passed over, or the way is the user's own.
/// One not on that way stops the walk.
#[test]
fn a_closed_folder_on_the_way_to_an_allowed_one_stops_nothing() {
    for path in [r"C:\closed\cases\a\x.sacm", r"C:\closed\cases\..\b\x.sacm"] {
        let disk = Fake {
            closed: vec![r"c:\closed"],
            ..Fake::default()
        };
        let allowed = [PathBuf::from(r"C:\closed\cases")];
        let at = std::path::absolute(path).unwrap_or_default();
        let at = Resolved::Found(PathBuf::from(format!(r"\\?\{}", at.display())));
        assert_eq!(resolve_on(&disk, Path::new(path), &allowed), at);
        assert_eq!(resolve_from(&disk, Path::new(path), &allowed[0]), at);
    }
    let disk = Fake {
        closed: vec![r"c:\cases\closed"],
        ..Fake::default()
    };
    let found = resolve_on(&disk, Path::new(r"C:\cases\closed\x\y"), &allowed());
    let rest = vec!["closed".into(), "x".into(), "y".into()];
    let denied = io::ErrorKind::PermissionDenied;
    assert_eq!(
        found,
        Resolved::Missing(PathBuf::from(r"\\?\C:\cases"), rest, denied)
    );
}

/// A drive named by a link on a share is not one of this computer; nor is a
/// path from a root with no drive.
#[test]
fn a_link_on_a_share_leads_to_no_drive() {
    let plain = [PathBuf::from(r"\\nas\safety\cases")];
    let mapped = [r"Z:\cases", r"\\?\UNC\nas\safety\cases"].map(PathBuf::from);
    let ways: [(&[PathBuf], &str); 3] = [
        (&plain, r"\\nas\safety\cases\link\x.sacm"),
        (&mapped, r"Z:\cases\link\x.sacm"),
        (&mapped, r"Z:\cases\..\cases\link\x.sacm"),
    ];
    for (allowed, path) in ways {
        for target in [
            r"D:\data",
            r"\\?\D:\data",
            r"\\?\Volume{0}\data",
            r"\data",
            "D:data",
        ] {
            let mut disk = Fake::of(&[(r"\\nas\safety\cases\link", target)]);
            disk.mapped = vec![(r"z:\", r"\\?\UNC\nas\safety\")];
            let found = resolve_on(&disk, Path::new(path), allowed);
            assert!(
                matches!(found, Resolved::Unreachable(_)),
                "{path} {target}: {found:?}"
            );
            for asked in disk.asked.take() {
                assert!(!asked.contains("data"), "{path} {target}: asked of {asked}");
            }
        }
        // One that stays on the share is followed.
        for target in [r"..\data", r"\\NAS\safety\data"] {
            let mut disk = Fake::of(&[(r"\\nas\safety\cases\link", target)]);
            disk.mapped = vec![(r"z:\", r"\\?\UNC\nas\safety\")];
            let found = resolve_on(&disk, Path::new(path), allowed);
            assert!(
                matches!(&found, Resolved::Found(at) if self::plain(at) == r"\\nas\safety\data\x.sacm"),
                "{path} {target}: {found:?}"
            );
        }
    }
}

/// The user's own way to the folder is taken as it is, and the walk goes on
/// from where it comes to.
#[test]
fn the_way_to_an_allowed_folder_is_the_users_own() {
    let disk = Fake {
        mapped: vec![(r"c:\mine", r"\\?\D:\real")],
        ..Fake::of(&[(r"d:\real\link", r"E:\more")])
    };
    let found = resolve_from(&disk, Path::new(r"C:\mine\link\x"), Path::new(r"C:\mine"));
    assert_eq!(found, Resolved::Found(PathBuf::from(r"\\?\E:\more\x")));
}

/// A name with a `:` is a stream or a drive, and no file here.
#[test]
fn a_name_with_a_colon_is_no_file() {
    let disk = Fake::default();
    let found = resolve_on(&disk, Path::new(r"C:\cases\x.sacm:y"), &allowed());
    assert!(matches!(found, Resolved::Missing(..)), "{found:?}");
    assert!(disk.asked.take().iter().all(|path| !path.contains(":y")));
}

/// An allowed folder that was put elsewhere since the user wrote it, itself or
/// a folder on the way to it, is seen to be, and not followed.
#[test]
fn an_allowed_folder_made_a_link_to_another_computer_is_not_followed() {
    let allowed = [PathBuf::from(r"\\?\C:\work\cases")];
    for link in [r"c:\work", r"c:\work\cases"] {
        for target in [
            r"\\host\share",
            r"\\?\UNC\host\share",
            r"\??\UNC\host\share",
        ] {
            for path in [r"C:\work\cases", r"C:\work\cases\x.sacm"] {
                let disk = Fake::of(&[(link, target)]);
                let found = resolve_on(&disk, Path::new(path), &allowed);
                assert!(asked_near(&disk, target) > 0);
                assert!(
                    matches!(found, Resolved::Unreachable(_)),
                    "{link} to {target}, {path}: {found:?}"
                );
            }
        }
    }
    // Nor behind a folder that is passed over.
    let disk = Fake {
        closed: vec![r"c:\work"],
        ..Fake::of(&[(r"c:\work\cases", r"\\host\share")])
    };
    let found = resolve_on(&disk, Path::new(r"C:\work\cases\x.sacm"), &allowed);
    asked_near(&disk, "passed over");
    assert!(matches!(found, Resolved::Unreachable(_)), "{found:?}");
}

/// Folders and links as Windows has them, with its two ways of reading a name:
/// as it stands where the path is verbatim or a link leads on, and otherwise
/// without the dots and spaces that end it.
struct Tree {
    /// By the path in small letters, plain.
    links: HashMap<String, String>,
    folders: Vec<String>,
    closed: Vec<String>,
    /// Set when a question came to another computer, by a link or by itself.
    beyond: std::cell::Cell<bool>,
}

impl Tree {
    /// Whether anything is at `path`, once the links before its last name are
    /// followed, and that path; as the system does it when it is asked.
    fn at(&self, path: &Path) -> io::Result<String> {
        let mut path = path.to_string_lossy().to_lowercase();
        if !path.starts_with(r"\\?\") {
            let drive = path[..2].to_owned();
            let names = path[3..]
                .split('\\')
                .map(|name| name.trim_end_matches(['.', ' ']));
            path = format!(r"{drive}\{}", names.collect::<Vec<_>>().join(r"\"));
        }
        let mut path = plain(Path::new(&path));
        for _ in 0..50 {
            let before = path
                .match_indices('\\')
                .map(|(at, _)| at)
                .filter(|at| *at > 2);
            let link = before.map(|at| (at, &path[..at])).find_map(|(at, start)| {
                self.links
                    .get(start)
                    .map(|target| (at, start, target.clone()))
            });
            let Some((at, start, target)) = link else {
                let there = self.links.contains_key(&path) || self.folders.contains(&path);
                return if there || path.len() == 3 {
                    Ok(path)
                } else {
                    Err(io::ErrorKind::NotFound.into())
                };
            };
            if target.starts_with(r"\\") {
                self.beyond.set(true);
                return Err(io::ErrorKind::Other.into());
            }
            let folder = &start[..start.rfind('\\').unwrap_or(0)];
            let led = if target.as_bytes().get(1) == Some(&b':') {
                target
            } else {
                format!(r"{folder}\{target}")
            };
            path = format!("{led}{}", &path[at..]).to_lowercase();
        }
        Err(io::ErrorKind::Other.into())
    }
}

impl Disk for Tree {
    fn is_link(&self, path: &Path) -> io::Result<bool> {
        let at = self.at(path)?;
        if self.closed.contains(&at) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(self.links.contains_key(&at))
    }

    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        let target = self.links.get(&self.at(path)?).map(PathBuf::from);
        target.ok_or_else(|| io::ErrorKind::InvalidInput.into())
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        // Followed to its end: a name more, and none, so that the last is too.
        let mut whole = path.as_os_str().to_owned();
        whole.push(r"\?");
        let _ = self.at(Path::new(&whole));
        let at = self.at(path)?;
        if self.closed.contains(&at) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        if self.links.contains_key(&at) {
            return Err(io::ErrorKind::Other.into());
        }
        Ok(PathBuf::from(format!(r"\\?\{at}")))
    }
}

/// What a caller does with the answer, by the path it is given: whether that
/// comes to another computer.
fn is_used_near(disk: &Tree, found: Resolved) -> bool {
    let at = match found {
        Resolved::Found(at) | Resolved::Unresolved(at) => at,
        Resolved::Missing(at, rest, _) => {
            let mut at = at;
            at.extend(rest);
            at
        }
        Resolved::Unreachable(_) | Resolved::TooManyLinks => return true,
    };
    if !at.as_os_str().is_empty() {
        let _ = disk.canonicalize(&at);
    }
    !disk.beyond.get()
}

/// A name that ends in a dot is asked of as it is, as a link leads to it: not
/// said to be missing by the name without.
#[test]
fn a_name_that_ends_in_a_dot_is_the_one_a_link_leads_to() {
    let disk = Fake::of(&[(r"c:\cases\link", r"D:\more\a.")]);
    let found = resolve_on(&disk, Path::new(r"C:\cases\link\x"), &allowed());
    let at = PathBuf::from(r"\\?\D:\more\a.\x");
    assert_eq!(found, Resolved::Found(at));
    for closed in [None, Some(r"c:\cases")] {
        let links = [
            (r"c:\cases\case.af", r"D:\cases\a"),
            (r"d:\cases\a", r"hop.\hop."),
            (r"d:\cases\hop.", r"\\host\share"),
        ];
        let disk = Tree {
            links: links.map(|(at, to)| (at.to_owned(), to.to_owned())).into(),
            folders: vec![r"c:\cases".to_owned(), r"d:\cases".to_owned()],
            closed: closed.map(str::to_owned).into_iter().collect(),
            beyond: false.into(),
        };
        let folder = Path::new(r"C:\cases");
        for path in [r"C:\cases\case.af", r"C:\cases\case.af\recovery.json"] {
            for found in [
                resolve_from(&disk, Path::new(path), folder),
                resolve_on(&disk, Path::new(path), &[folder.to_owned()]),
            ] {
                assert!(
                    matches!(found, Resolved::Unreachable(_)),
                    "{path} {closed:?}: {found:?}"
                );
            }
            assert!(!disk.beyond.get(), "{path} {closed:?}");
        }
    }
}

/// Trees of links on two drives, with names that end in dots and spaces, and a
/// link to another computer among them: no question comes there, nor does the
/// use of the answer.
#[test]
fn no_tree_of_links_with_dots_and_spaces_leads_to_another_computer() {
    const NAMES: [&str; 7] = ["a", "a.", "a ", "a. .", "b", "b.", "b.."];
    let mut numbers = Numbers(0x9E37_79B9_7F4A_7C15);
    let (mut refused, mut found) = (0, 0);
    for round in 0..30_000 {
        let place = |numbers: &mut Numbers| {
            let drive = numbers.of(&["c:", "d:"]);
            let mut path = format!(r"{drive}\cases");
            for _ in 0..=numbers.below(2) {
                path = format!(r"{path}\{}", numbers.of(&NAMES));
            }
            path
        };
        let mut disk = Tree {
            links: HashMap::new(),
            folders: vec![r"c:\cases".to_owned(), r"d:\cases".to_owned()],
            closed: Vec::new(),
            beyond: false.into(),
        };
        for _ in 0..4 {
            let at = place(&mut numbers);
            disk.folders.push(at);
        }
        for at in 0..6 {
            let from = place(&mut numbers);
            let target = match (at, numbers.below(3)) {
                (0, _) => r"\\host\share".to_owned(),
                (_, 0) => place(&mut numbers),
                (_, 1) => format!(r"{}\{}", numbers.of(&NAMES), numbers.of(&NAMES)),
                _ => numbers.of(&NAMES).to_owned(),
            };
            disk.links.insert(from, target);
        }
        // Each is in a folder, and what holds something is no link.
        let all: Vec<_> = disk.links.keys().chain(&disk.folders).cloned().collect();
        for path in all {
            let ends = path.match_indices('\\').map(|(at, _)| at).skip(1);
            disk.folders.extend(ends.map(|at| path[..at].to_owned()));
        }
        disk.links.retain(|at, _| !disk.folders.contains(at));
        if numbers.below(3) == 0 {
            disk.closed.push(r"c:\cases".to_owned());
        }
        let path = format!(r"{}\{}", place(&mut numbers), numbers.of(&NAMES));
        let folder = Path::new(r"C:\cases");
        for whole in [true, false] {
            let answer = if whole {
                resolve_from(&disk, Path::new(&path), folder)
            } else {
                resolve_on(&disk, Path::new(&path), &[folder.to_owned()])
            };
            refused += usize::from(matches!(answer, Resolved::Unreachable(_)));
            found += usize::from(matches!(answer, Resolved::Found(_)));
            let said = format!("{round}: {path} {answer:?} {:?}", disk.links);
            assert!(!disk.beyond.get(), "asked: {said}");
            assert!(is_used_near(&disk, answer), "used: {said}");
        }
    }
    assert!(refused > 500 && found > 500, "{refused} {found}");
}

#[test]
fn a_path_is_split_into_a_folder_and_one_name() {
    use af_files::paths::split;
    let of = |path: &str| {
        split(Path::new(path)).map(|(at, name)| (at, name.to_string_lossy().into_owned()))
    };
    assert_eq!(
        of(r"C:\cases\x.json"),
        Some((PathBuf::from(r"\\?\C:\cases"), "x.json".to_owned()))
    );
    for path in [
        r"C:\",
        r"C:\cases\x:y",
        r"\\?\C:\cases\//host/share/x",
        r"\\.\x",
    ] {
        assert_eq!(of(path), None, "{path}");
    }
}
