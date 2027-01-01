//! The folders of the pattern library (pattern templates plan, T6; TP9).
//!
//! The desktop keeps the folders the user adds to the Patterns panel as it
//! keeps the recent files: their paths, as JSON in the application's own
//! configuration directory, on this machine only. Each folder is listed when
//! the panel shows: the files directly in it whose extension is a case's
//! (`.sacm`, `.xmi`, `.xml`), each with a stamp of its size and when it was
//! last written. The page asks for a file's text only when it has not read
//! it at that stamp, and hands it to the core, which says what it is. Only
//! a file of a folder kept here is read for its text or opened from the
//! panel. Adding a folder never moves, copies or writes a file in it,
//! and removing one only takes it off the list.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::named::{Look, from_the_root};
use crate::recent::known_path;

/// A file larger than this is not read: a pattern is small, and a large case
/// beside it is not read only to be found not to be one.
pub const MAX_BYTES: u64 = 4 * 1024 * 1024;

/// A folder of the library, as the page lists it (`LibrarySource` in
/// `ui/src/core/Core.ts`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFolder {
    /// What names it to `remove_pattern_folder`: its path.
    pub id: String,
    /// Where it is: its path.
    pub location: String,
    /// Whether it could be read: a folder gone, or on a drive not connected,
    /// stays on the list with nothing in it.
    pub found: bool,
    /// Its files, by name.
    pub files: Vec<LibraryFile>,
}

/// A file of a library folder that may be a pattern.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFile {
    /// What names it to `library_text` and `open_library_file`: its path.
    pub id: String,
    /// Its file name.
    pub name: String,
    /// Its size and when it was last written: another stamp, other content.
    pub stamp: String,
}

/// The folders, in the order they were added, and the file they are kept in.
#[derive(Debug, Default)]
pub struct PatternFolders {
    store: Option<PathBuf>,
    folders: Vec<String>,
}

impl PatternFolders {
    /// The folders kept in `store`, or none when there is no list yet or it
    /// cannot be read.
    pub fn load(store: PathBuf) -> Self {
        let folders = crate::read_store(&store)
            .and_then(|bytes| serde_json::from_slice::<Vec<String>>(&bytes).ok())
            .unwrap_or_default();
        Self {
            store: Some(store),
            folders,
        }
    }

    pub fn folders(&self) -> &[String] {
        &self.folders
    }

    /// Adds the folder `path`, once whatever its path is spelt, and answers
    /// its id.
    pub fn add(&mut self, path: &Path) -> String {
        let id = known_path(path).display().to_string();
        if !self.folders.contains(&id) {
            self.folders.push(id.clone());
            self.save();
        }
        id
    }

    /// Takes the folder with this id off the list. Nothing in it changes.
    pub fn remove(&mut self, id: &str) {
        let before = self.folders.len();
        self.folders.retain(|folder| folder != id);
        if self.folders.len() != before {
            self.save();
        }
    }

    /// Where `file` is, one the panel lists ([`held`]).
    pub(crate) fn found(&self, file: &Path, look: Look) -> Option<PathBuf> {
        held(&self.folders, file, look)
    }

    fn save(&self) {
        let Some(store) = &self.store else {
            return;
        };
        if let Some(directory) = store.parent() {
            let _ = std::fs::create_dir_all(directory);
        }
        if let Ok(json) = serde_json::to_vec_pretty(&self.folders) {
            let _ = std::fs::write(store, json);
        }
    }
}

/// Where `file`, a file with a case's extension directly in one of `folders`,
/// is; `None` for any other. The page names it, and anyone may have put a link
/// in the folder, or in its place, since the user added it, so both are found
/// from the root ([`from_the_root`]): nothing is asked of another computer
/// that the folder was not on.
fn held(folders: &[String], file: &Path, look: Look) -> Option<PathBuf> {
    if !listed_extension(file) {
        return None;
    }
    folders.iter().find_map(|folder| {
        let at = from_the_root(file, folder, look)?;
        let on = from_the_root(Path::new(folder), folder, look)?;
        (at.parent() == Some(&*on)).then_some(at)
    })
}

/// The text of the file `id` of one of `folders`: `None` when it is held by
/// none of them, is gone or cannot be read, and empty text, which is no
/// pattern, when it is larger than [`MAX_BYTES`] or not UTF-8.
pub(crate) fn text(folders: &[String], id: &str, look: Look) -> Option<String> {
    let at = held(folders, Path::new(id), look)?;
    match af_files::read_capped(&at, MAX_BYTES).ok()? {
        af_files::Capped::Bytes(bytes) => Some(String::from_utf8(bytes).unwrap_or_default()),
        af_files::Capped::TooLarge(_) => Some(String::new()),
    }
}

/// A file's stamp: its size and when it was last written, in nanoseconds.
fn stamp(meta: &std::fs::Metadata) -> String {
    let written = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos());
    format!("{}-{written}", meta.len())
}

/// Whether `file`'s extension is one the open dialog offers for a case.
fn listed_extension(file: &Path) -> bool {
    file.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            crate::CASE_EXTENSIONS
                .iter()
                .any(|listed| listed.eq_ignore_ascii_case(extension))
        })
}

/// The folder `id` as the panel lists it: each file directly in it with a
/// case's extension, by name, not larger than [`MAX_BYTES`], with its stamp.
/// No file's content is read. The folder is found again each time, as [`held`]
/// finds it, and listed where it was found: one that leads to another computer
/// by now is not there.
pub(crate) fn read_folder(id: &str, look: Look) -> LibraryFolder {
    let on = from_the_root(Path::new(id), id, look);
    let Some(entries) = on.and_then(|on| look.read_dir(&on).ok()) else {
        return LibraryFolder {
            id: id.to_owned(),
            location: id.to_owned(),
            found: false,
            files: Vec::new(),
        };
    };
    let mut files: Vec<LibraryFile> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .map(|entry| entry.path())
        .filter(|path| listed_extension(path))
        .filter_map(|path| {
            // Of the file itself: a link put there since is no file to list.
            let meta = std::fs::symlink_metadata(&path).ok()?;
            let name = path.file_name()?;
            (meta.is_file() && meta.len() <= MAX_BYTES).then(|| LibraryFile {
                id: Path::new(id).join(name).display().to_string(),
                name: name.to_string_lossy().into_owned(),
                stamp: stamp(&meta),
            })
        })
        .collect();
    files.sort_by_key(|file| file.name.to_lowercase());
    LibraryFolder {
        id: id.to_owned(),
        location: id.to_owned(),
        found: true,
        files,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use af_files::paths::System;

    /// A scratch folder of its own, and the store beside it.
    fn scratch(name: &str) -> (PathBuf, PathBuf) {
        let root =
            std::env::temp_dir().join(format!("af-desktop-library-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let folder = root.join("patterns");
        assert!(std::fs::create_dir_all(folder.join("inner")).is_ok());
        (folder, root.join("config").join("pattern-folders.json"))
    }

    fn holds(folders: &PatternFolders, file: &Path) -> bool {
        folders.found(file, &System).is_some()
    }

    fn clean(folder: &Path) {
        if let Some(root) = folder.parent() {
            let _ = std::fs::remove_dir_all(root);
        }
    }

    #[test]
    fn a_folder_is_kept_once_between_runs_and_removed_alone() {
        let (folder, store) = scratch("kept");
        assert!(std::fs::write(folder.join("a.sacm"), "<pattern/>").is_ok());
        let mut folders = PatternFolders::load(store.clone());
        assert!(folders.folders().is_empty());
        let id = folders.add(&folder);
        // Spelt another way, it is the same folder.
        assert_eq!(folders.add(&folder.join("inner").join("..")), id);
        assert_eq!(folders.folders(), std::slice::from_ref(&id));
        assert!(!id.starts_with(r"\\?\"), "{id}");

        let mut again = PatternFolders::load(store.clone());
        assert_eq!(again.folders(), std::slice::from_ref(&id));
        again.remove("not on the list");
        again.remove(&id);
        assert!(PatternFolders::load(store).folders().is_empty());
        // Its files are as they were.
        assert_eq!(
            std::fs::read_to_string(folder.join("a.sacm"))
                .ok()
                .as_deref(),
            Some("<pattern/>")
        );
        clean(&folder);
    }

    #[test]
    fn a_folder_lists_the_files_with_a_cases_extension_directly_in_it() {
        let (folder, _) = scratch("listed");
        for (name, bytes) in [
            ("b.sacm", "b".as_bytes()),
            ("A.xmi", b"a"),
            ("c.XML", b"c"),
            ("notes.txt", b"not listed"),
            ("binary.sacm", &[0xff, 0xfe, 0x00]),
        ] {
            assert!(std::fs::write(folder.join(name), bytes).is_ok());
        }
        assert!(std::fs::write(folder.join("inner").join("deep.sacm"), "deep").is_ok());
        let large = vec![b' '; usize::try_from(MAX_BYTES + 1).unwrap_or(usize::MAX)];
        assert!(std::fs::write(folder.join("large.sacm"), large).is_ok());

        let id = folder.display().to_string();
        let read = read_folder(&id, &System);
        assert!(read.found);
        let names: Vec<&str> = read.files.iter().map(|file| file.name.as_str()).collect();
        assert_eq!(names, ["A.xmi", "b.sacm", "binary.sacm", "c.XML"]);
        assert_eq!(
            read.files[1].id,
            folder.join("b.sacm").display().to_string()
        );
        assert!(
            read.files[1].stamp.starts_with("1-"),
            "{}",
            read.files[1].stamp
        );

        // Its stamp changes with its content.
        assert!(std::fs::write(folder.join("b.sacm"), "bb").is_ok());
        let again = read_folder(&id, &System);
        assert!(
            again.files[1].stamp.starts_with("2-"),
            "{}",
            again.files[1].stamp
        );
        assert_ne!(again.files[1].stamp, read.files[1].stamp);
        // And with when it was written, at the same size.
        let written = std::fs::OpenOptions::new()
            .write(true)
            .open(folder.join("b.sacm"))
            .and_then(|file| {
                file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000))
            });
        assert!(written.is_ok());
        let later = read_folder(&id, &System);
        assert!(later.files[1].stamp.starts_with("2-"));
        assert_ne!(later.files[1].stamp, again.files[1].stamp);
        clean(&folder);
    }

    #[test]
    fn a_files_text_is_read_only_from_a_folder_kept() {
        let (folder, _) = scratch("text");
        assert!(std::fs::write(folder.join("a.sacm"), "pattern").is_ok());
        assert!(std::fs::write(folder.join("binary.sacm"), [0xff, 0xfe]).is_ok());
        assert!(std::fs::write(folder.join("notes.txt"), "notes").is_ok());
        assert!(std::fs::write(folder.join("inner").join("deep.sacm"), "deep").is_ok());
        let large = vec![b' '; usize::try_from(MAX_BYTES + 1).unwrap_or(usize::MAX)];
        assert!(std::fs::write(folder.join("large.sacm"), large).is_ok());
        let kept = [known_path(&folder).display().to_string()];
        let at = |name: &str| folder.join(name).display().to_string();

        assert_eq!(
            text(&kept, &at("a.sacm"), &System).as_deref(),
            Some("pattern")
        );
        // Not UTF-8, or too large: no pattern, not read again until it changes.
        assert_eq!(
            text(&kept, &at("binary.sacm"), &System).as_deref(),
            Some("")
        );
        assert_eq!(text(&kept, &at("large.sacm"), &System).as_deref(), Some(""));
        // Not a case's extension, not directly in the folder, or no folder kept: nothing.
        assert_eq!(text(&kept, &at("notes.txt"), &System), None);
        assert_eq!(
            text(
                &kept,
                &folder.join("inner").join("deep.sacm").display().to_string(),
                &System
            ),
            None
        );
        assert_eq!(text(&[], &at("a.sacm"), &System), None);
        // Gone.
        assert_eq!(text(&kept, &at("gone.sacm"), &System), None);
        clean(&folder);
    }

    #[test]
    fn a_folder_gone_stays_listed_with_nothing_in_it() {
        let (folder, store) = scratch("gone");
        let mut folders = PatternFolders::load(store);
        let id = folders.add(&folder);
        clean(&folder);
        let read = read_folder(&id, &System);
        assert!(!read.found);
        assert!(read.files.is_empty());
        assert_eq!(folders.folders(), [id]);
    }

    #[test]
    fn only_a_file_directly_in_a_folder_kept_is_held() {
        let (folder, store) = scratch("held");
        for name in ["a.sacm", "notes.txt"] {
            assert!(std::fs::write(folder.join(name), "x").is_ok());
        }
        assert!(std::fs::write(folder.join("inner").join("deep.sacm"), "x").is_ok());
        let mut folders = PatternFolders::load(store);
        assert!(
            !holds(&folders, &folder.join("a.sacm")),
            "no folder kept yet"
        );
        folders.add(&folder);
        assert!(holds(&folders, &folder.join("a.sacm")));
        assert!(holds(
            &folders,
            &folder.join("inner").join("..").join("a.sacm")
        ));
        assert!(!holds(&folders, &folder.join("notes.txt")));
        assert!(!holds(&folders, &folder.join("inner").join("deep.sacm")));
        let outside = folder.parent().map(|root| root.join("a.sacm"));
        assert!(outside.is_some_and(|path| !holds(&folders, &path)));
        clean(&folder);
    }
}
