//! The folders of the pattern library (pattern templates plan, T6; TP9).
//!
//! The desktop keeps the folders the user adds to the Patterns panel as it
//! keeps the recent files: their paths, as JSON in the application's own
//! configuration directory, on this machine only. Each folder is read when
//! the panel lists it: the files directly in it whose extension is a case's
//! (`.sacm`, `.xmi`, `.xml`), read as text and handed to the page, which
//! asks the core what each is. Only a file of a folder kept here is opened
//! from the panel. Adding a folder never moves, copies or writes a file in it,
//! and removing one only takes it off the list.

use std::path::{Path, PathBuf};

use serde::Serialize;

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
    /// What names it to `open_library_file`: its path.
    pub id: String,
    /// Its file name.
    pub name: String,
    pub text: String,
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
        let folders = std::fs::read(&store)
            .ok()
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

    /// Whether `file` is one the panel lists: a file with a case's extension
    /// directly in one of the folders.
    pub fn holds(&self, file: &Path) -> bool {
        if !listed_extension(file) {
            return false;
        }
        let file = known_path(file);
        file.parent().is_some_and(|parent| {
            self.folders
                .iter()
                .any(|folder| known_path(Path::new(folder)) == parent)
        })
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
/// case's extension, by name, that can be read as UTF-8 and is not larger
/// than [`MAX_BYTES`]. Nothing else of it is read.
pub fn read_folder(id: &str) -> LibraryFolder {
    let Ok(entries) = std::fs::read_dir(id) else {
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
        .filter(|path| std::fs::metadata(path).is_ok_and(|meta| meta.len() <= MAX_BYTES))
        .filter_map(|path| {
            let text = String::from_utf8(std::fs::read(&path).ok()?).ok()?;
            Some(LibraryFile {
                id: path.display().to_string(),
                name: path.file_name()?.to_string_lossy().into_owned(),
                text,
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

    /// A scratch folder of its own, and the store beside it.
    fn scratch(name: &str) -> (PathBuf, PathBuf) {
        let root =
            std::env::temp_dir().join(format!("af-desktop-library-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let folder = root.join("patterns");
        assert!(std::fs::create_dir_all(folder.join("inner")).is_ok());
        (folder, root.join("config").join("pattern-folders.json"))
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
        let read = read_folder(&id);
        assert!(read.found);
        let names: Vec<(&str, &str)> = read
            .files
            .iter()
            .map(|file| (file.name.as_str(), file.text.as_str()))
            .collect();
        assert_eq!(names, [("A.xmi", "a"), ("b.sacm", "b"), ("c.XML", "c")]);
        assert_eq!(
            read.files[1].id,
            folder.join("b.sacm").display().to_string()
        );
        clean(&folder);
    }

    #[test]
    fn a_folder_gone_stays_listed_with_nothing_in_it() {
        let (folder, store) = scratch("gone");
        let mut folders = PatternFolders::load(store);
        let id = folders.add(&folder);
        clean(&folder);
        let read = read_folder(&id);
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
        assert!(!folders.holds(&folder.join("a.sacm")), "no folder kept yet");
        folders.add(&folder);
        assert!(folders.holds(&folder.join("a.sacm")));
        assert!(folders.holds(&folder.join("inner").join("..").join("a.sacm")));
        assert!(!folders.holds(&folder.join("notes.txt")));
        assert!(!folders.holds(&folder.join("inner").join("deep.sacm")));
        let outside = folder.parent().map(|root| root.join("a.sacm"));
        assert!(outside.is_some_and(|path| !folders.holds(&path)));
        clean(&folder);
    }
}
