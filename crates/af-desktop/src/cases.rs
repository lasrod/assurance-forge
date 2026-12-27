//! Cases opened, made and closed, and the lists they are opened from: recent
//! files, the pattern library, and the files a case cites.

use crate::library::PatternFolders;
use crate::named::leads_to;
use crate::recent::{self, RecentFile, RecentFiles};
use crate::saving::{FileOnDisk, digest, folder_named, resolved};
use crate::{Desktop, file_name, read_case};
use af_api::contract::{OpenResult, OpenedFile as Opened};
use af_api::{OpenWatch, Unwatched};
use af_files::paths::Resolved;
use af_files::{Capped, Here};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

impl Desktop {
    /// Reads the recent files kept in `store`, and puts the file named on the
    /// command line first if it opened.
    pub fn load_recent(&mut self, store: PathBuf) {
        self.recent = RecentFiles::load(store);
        if let Some((path, result)) = self.initial_path.take() {
            self.recent.record(&path, &result, recent::now());
        }
    }

    /// The files the open case cites by `href`, each with the path it
    /// names from the case's folder (modular-files plan SF2); none for a
    /// case with no folder, which the user picks instead.
    pub fn linked_files(&self) -> Vec<af_api::contract::LinkedFile> {
        let folder = self.file.as_ref().and_then(|file| file.path.parent());
        let mut files = self.core.linked_files();
        if let Some(folder) = folder {
            for file in &mut files {
                file.path = af_api::linked_path(folder, &file.document)
                    .map(|path| path.display().to_string());
            }
        }
        files
    }

    /// Reads the file the open case cites as `document` from the case's
    /// folder and hands it to the core (SF2): asked only once the user has
    /// chosen to read it. One that is not there, or cannot be read, is
    /// recorded as not read, with the code of why.
    pub fn read_linked_file(&mut self, document: &str) -> af_api::contract::LinkResult {
        use af_api::contract::{self, LinkResult};
        let refused = |code: &str| LinkResult::Refused {
            code: code.to_owned(),
            cause: None,
        };
        // Only a file the case itself cites, by a reference read from the
        // file: the page chooses among them, and names no path (TM2).
        let cited = self
            .core
            .linked_files()
            .iter()
            .any(|file| file.document == document);
        if !cited {
            return refused(contract::LINKED_NOT_CITED);
        }
        let Some(folder) = self.file.as_ref().and_then(|file| file.path.parent()) else {
            return refused(contract::LINKED_NO_FOLDER);
        };
        let Some(path) = af_api::linked_path(folder, document) else {
            return refused(contract::LINKED_NOT_RELATIVE);
        };
        let file = match leads_to(&path, folder_named(folder), self.look) {
            Resolved::Found(file) | Resolved::Unresolved(file) => Ok(file),
            Resolved::Missing(_, _, ErrorKind::NotFound) => Err(contract::LINKED_MISSING),
            // Another reason than that nothing is there; or a link to another
            // computer, which is not followed.
            Resolved::Missing(..) | Resolved::Unreachable(_) | Resolved::TooManyLinks => {
                Err(contract::LINKED_UNREADABLE)
            }
        };
        // The case's own file is never read beside it as another (#970).
        let own = self.file.as_ref().and_then(|file| resolved(&file.path));
        if own.is_some() && file.as_ref().ok() == own.as_ref() {
            self.core.link_failed(document, contract::LINKED_OWN_FILE);
            return refused(contract::LINKED_OWN_FILE);
        }
        // Read where it was resolved, never through a link put there since.
        let read = file.map(|file| af_files::read_here(&file, af_api::case_bytes_max()));
        let code = match read {
            Ok(Ok(Here::File(bytes))) => return self.core.link_file(document, &bytes),
            Ok(Ok(Here::Nothing)) => contract::LINKED_MISSING,
            Ok(Ok(Here::TooLarge(_) | Here::Link) | Err(_)) => contract::LINKED_UNREADABLE,
            Err(code) => code,
        };
        self.core.link_failed(document, code);
        refused(code)
    }

    /// Reads the file at `path` and opens it. A file that opens becomes the
    /// most recent one.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file cannot be read.
    pub fn open_path(&mut self, path: &Path) -> Result<Opened, String> {
        self.open_path_watched(path, &mut Unwatched)
    }

    /// [`Desktop::open_path`] in its phases, each told to `watch`, which
    /// may cancel it (RS8, RS9): the diagram is laid out as its last phase.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file cannot be read.
    pub fn open_path_watched(
        &mut self,
        path: &Path,
        watch: &mut dyn OpenWatch,
    ) -> Result<Opened, String> {
        let read = read_case(path).map_err(|_| "file-unreadable".to_owned())?;
        Ok(self.open_read(path, read, watch))
    }

    /// Opens what was read from `path`: refused as libSACM refuses a file
    /// over its size limit when it was larger than that (SD14). A file that
    /// opens becomes the most recent one, and the one Save writes; a file
    /// refused, or an open cancelled, is neither.
    fn open_read(&mut self, path: &Path, read: Capped, watch: &mut dyn OpenWatch) -> Opened {
        self.give_up_recovery();
        let (result, content) = match read {
            Capped::Bytes(bytes) => (self.core.open_watched(&bytes, watch), digest(&bytes)),
            Capped::TooLarge(length) => (self.core.open_too_large(length), 0),
        };
        self.recent.record(path, &result, recent::now());
        self.review_file = None;
        self.unplaced_name = None;
        self.agents_case_changed();
        self.file = matches!(result, OpenResult::Opened { .. }).then(|| FileOnDisk {
            path: path.to_owned(),
            content,
        });
        self.look_for_recovery();
        Opened {
            name: file_name(path),
            result,
        }
    }

    /// Opens bytes the page read itself (a drop): there is no path to save
    /// to, so Save is Save As… (S6).
    pub fn open_unplaced(&mut self, bytes: &[u8]) -> OpenResult {
        self.open_unplaced_named(bytes, None)
    }

    /// [`Desktop::open_unplaced`], the case named `name`, as the page read
    /// it: the name an agent's answers give it.
    pub fn open_unplaced_named(&mut self, bytes: &[u8], name: Option<String>) -> OpenResult {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = name;
        self.agents_case_changed();
        self.core.open(bytes)
    }

    /// [`Desktop::open_unplaced_named`] in its phases, each told to
    /// `watch`, which may cancel it (RS8, RS9): the diagram is laid out as
    /// its last phase.
    pub fn open_unplaced_watched(
        &mut self,
        bytes: &[u8],
        name: Option<String>,
        watch: &mut dyn OpenWatch,
    ) -> OpenResult {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = name;
        self.agents_case_changed();
        self.core.open_watched(bytes, watch)
    }

    /// Opens a new case (W51) as a drop opens: with no path, so Save is
    /// Save As… (S6), and named `name`, the name the page gives it, which
    /// the save dialog starts with and an agent's answers give the case.
    /// `case_name` and `package_name` are the interface's words for its
    /// packages.
    pub fn new_case(&mut self, name: String, case_name: &str, package_name: &str) -> OpenResult {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = Some(name);
        self.agents_case_changed();
        self.core.new_case(case_name, package_name)
    }

    /// Opens a new pattern (W64) as a new case opens (NC3): with no path,
    /// named `name`. `pattern_name` and `package_name` are the interface's
    /// words; `identifier` and `version` the user's.
    pub fn new_pattern(
        &mut self,
        name: String,
        pattern_name: &str,
        package_name: &str,
        identifier: &str,
        version: &str,
    ) -> OpenResult {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = Some(name);
        self.agents_case_changed();
        self.core
            .new_pattern(pattern_name, package_name, identifier, version)
    }

    /// Opens the new pattern the accepted proposal `id` holds (TP18 b; T8)
    /// in place of the case, as a new pattern opens (NC3): with no path,
    /// named `name`, its changes not saved until the user saves it where
    /// they choose.
    pub fn open_proposed_pattern(&mut self, name: String, id: &str) -> OpenResult {
        // Refused with the case left open: nothing of it is given up.
        if self.core.accepted_pattern(id).is_none() {
            return self.core.open_proposed_pattern(id);
        }
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = Some(name);
        self.agents_case_changed();
        self.core.open_proposed_pattern(id)
    }

    /// Closes what is open: nothing to save after.
    pub fn close(&mut self) {
        self.give_up_recovery();
        self.file = None;
        self.review_file = None;
        self.unplaced_name = None;
        self.agents_case_changed();
        self.core.close();
    }

    /// Opens the recent file with this id. A file that is no longer there is
    /// taken off the list, and the answer is `None`; what is open stays open.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file is there but cannot be read (it is
    /// locked, or on a drive that is not connected): it stays on the list.
    pub fn open_recent(&mut self, id: &str) -> Result<Option<Opened>, String> {
        self.open_recent_watched(id, &mut Unwatched)
    }

    /// [`Desktop::open_recent`] in its phases, each told to `watch`, which
    /// may cancel it (RS8, RS9).
    ///
    /// # Errors
    ///
    /// `file-unreadable`, as [`Desktop::open_recent`].
    pub fn open_recent_watched(
        &mut self,
        id: &str,
        watch: &mut dyn OpenWatch,
    ) -> Result<Option<Opened>, String> {
        if !self.recent.files().iter().any(|file| file.id == id) {
            return Ok(None);
        }
        let path = Path::new(id);
        match read_case(path) {
            Ok(read) => Ok(Some(self.open_read(path, read, watch))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                self.recent.forget(id);
                Ok(None)
            }
            Err(_) => Err("file-unreadable".to_owned()),
        }
    }

    pub fn recent_files(&self) -> &[RecentFile] {
        self.recent.files()
    }

    /// Reads the folders of the pattern library kept in `store` (TP9).
    pub fn load_pattern_folders(&mut self, store: PathBuf) {
        self.patterns = PatternFolders::load(store);
    }

    /// The folders of the pattern library, in the order they were added.
    pub fn pattern_folders(&mut self) -> &mut PatternFolders {
        &mut self.patterns
    }

    /// Opens the file `id` of a folder of the pattern library (TP9), as a
    /// file chosen in the open dialog opens, or answers `None` when it is
    /// no file of a folder kept or is no longer there: nothing else is
    /// opened from the panel.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file is there but cannot be read.
    pub fn open_library_file_watched(
        &mut self,
        id: &str,
        watch: &mut dyn OpenWatch,
    ) -> Result<Option<Opened>, String> {
        let path = Path::new(id);
        // Read where it was found, not by the path the page gave.
        let Some(at) = self.patterns.found(path, self.look) else {
            return Ok(None);
        };
        match read_case(&at) {
            Ok(read) => Ok(Some(self.open_read(path, read, watch))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err("file-unreadable".to_owned()),
        }
    }

    /// Whether the file named on the command line opened.
    pub fn initial_opened(&self) -> bool {
        matches!(
            self.initial,
            Some(Opened {
                result: OpenResult::Opened { .. },
                ..
            })
        )
    }
}
