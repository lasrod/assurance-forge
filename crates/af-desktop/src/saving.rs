//! Files written: the case, its review beside it, and an import, each to a
//! temporary file renamed over its target, never over one changed on disk.

use crate::commands::{claims_evidence_name, findings_name, review_name, save_refused};
use crate::{Desktop, file_name, read_case, recent, recovery};
use af_api::OpenWatch;
use af_api::contract::{
    EditResult, ImportOpened, ImportRefusal, ImportResult, KeepResult, ReviewOpened, ReviewWrite,
    SaveResult, WriteResult,
};
use af_files::{Capped, write_whole};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A file as it was last read or saved: the open document's, or its
/// review's report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileOnDisk {
    pub(crate) path: PathBuf,
    /// What it held then, as `digest` tells it.
    pub(crate) content: u64,
}

/// What tells one content of a file from another: a hash of its bytes. It is
/// compared only within one run of the application.
pub(crate) fn digest(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

/// AF-SAVE-004: the file has changed on disk since it was read or saved.
pub(crate) const CHANGED_ON_DISK: &str = "AF-SAVE-004";

/// AF-REPORT-016: the review's report has changed on disk since it was
/// opened or saved (#1746), as AF-SAVE-004 says of the case.
pub(crate) const REPORT_CHANGED_ON_DISK: &str = "AF-REPORT-016";

/// AF-SAVE-015: the file is there and could not be read, so it is not known
/// whether it has changed on disk.
pub(crate) const NOT_READ: &str = "AF-SAVE-015";

/// AF-REPORT-017: the same of the review's report (#1746).
pub(crate) const REPORT_NOT_READ: &str = "AF-REPORT-017";

/// AF-REPORT-018: the file chosen for the review's report, or for what else
/// is made of the case, is the case or one it cites (#1823).
pub(crate) const REPORT_OVER_CASE: &str = "AF-REPORT-018";

/// AF-SAVE-005: the system refused to write the file.
pub(crate) const NOT_WRITABLE: &str = "AF-SAVE-005";

/// AF-SAVE-006: the document changed while it was being saved.
pub(crate) const CHANGED_MEANWHILE: &str = "AF-SAVE-006";

/// AF-SAVE-007: the shell failed to answer, as the page names it when a
/// command fails (`useDocument.ts`).
pub(crate) const SHELL_FAILED: &str = "AF-SAVE-007";

/// AF-SAVE-014: saving on accept (SG9 of the agent save plan) found no file
/// to save the case to, where File ▸ Save would ask (S6, R6).
pub(crate) const NO_FILE_ON_ACCEPT: &str = "AF-SAVE-014";

/// AF-REPORT-015: saving on accept found another file where the review's
/// report goes beside the case, where File ▸ Save would ask (SG5).
pub(crate) const REPORT_PLACE_TAKEN_ON_ACCEPT: &str = "AF-REPORT-015";

/// `saved`, the case's save, with how the review's save after it fared
/// (SG5 of the agent save plan). A case not saved is left as it is.
pub(crate) fn with_review(saved: SaveResult, review: SaveResult) -> SaveResult {
    match saved {
        SaveResult::Saved {
            revision,
            name,
            relinked,
            ..
        } => SaveResult::Saved {
            revision,
            name,
            relinked,
            review: Some(Box::new(review)),
        },
        other => other,
    }
}

/// Where File ▸ Save writes the review's report once the case is saved
/// (SG5 of the agent save plan).
#[derive(Debug, PartialEq, Eq)]
pub enum ReviewTarget {
    /// Written there, without asking.
    Write(PathBuf),
    /// Asked where first, starting there: a file is there that is not the
    /// review's report, as Save Review asks (RR7).
    Ask(PathBuf),
}

/// File ▸ Save of the case, and then of its review (SG5 of the agent save
/// plan), as far as the desktop goes without the user.
#[derive(Debug)]
pub enum SavedThenReview {
    /// Done: the case's save, with the review's in it when it had one.
    Done(SaveResult),
    /// The case is saved; where its review goes is asked first, from
    /// `start`, then saved at `review_revision` with the case at
    /// `revision`.
    Ask {
        saved: SaveResult,
        start: PathBuf,
        revision: u32,
        review_revision: u32,
    },
}

/// `path` with its links and `..` resolved, or, for a file not there yet,
/// its folder resolved and its name after it: where a write to `path` would
/// land. `None` when neither is there.
pub(crate) fn resolved(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok().or_else(|| {
        let folder = std::fs::canonicalize(path.parent()?).ok()?;
        Some(folder.join(path.file_name()?))
    })
}

/// Where a file is, to tell whether two paths name one file.
#[derive(Clone, Debug)]
pub(crate) struct Place {
    /// As the system resolves it; `None` where it cannot, as on a volume it
    /// has no name for (a RAM disk), and where it is not asked.
    found: Option<PathBuf>,
    /// The path as given, as [`words`] writes it.
    words: String,
}

impl Place {
    /// Where `path` is, which the user chose, or the case's own file.
    pub(crate) fn of(path: &Path) -> Self {
        Self {
            found: resolved(path),
            words: words(path),
        }
    }

    /// Where the file is that `document`, an `href`'s document part of a case
    /// in `folder`, names on this computer or on the share `folder` is on,
    /// asked of `look`. One that names another computer is told by its words
    /// alone: Windows, asked of a file there, connects to that computer and
    /// signs in to it, which a case must not bring about (#1823).
    pub(crate) fn named(
        folder: &Path,
        document: &str,
        look: impl FnOnce(&Path) -> Option<PathBuf>,
    ) -> Option<Self> {
        let path = af_api::local_path(folder, document)?;
        Some(Self {
            found: near(&path, folder).then(|| look(&path)).flatten(),
            words: words(&path),
        })
    }

    /// Whether both are one file: resolved where both are, and otherwise by
    /// their words, those of what one resolves to among them, as a mapped
    /// drive resolves to its share (#1823).
    pub(crate) fn is(&self, other: &Self) -> bool {
        if let (Some(one), Some(other)) = (&self.found, &other.found) {
            return one == other;
        }
        let resolves_to = |one: &Self, other: &Self| {
            one.found
                .as_deref()
                .is_some_and(|found| words(found) == other.words)
        };
        self.words == other.words || resolves_to(self, other) || resolves_to(other, self)
    }
}

/// Whether `path` is on this computer, or on the share the case's folder
/// `folder` is on, by the path alone: nothing is asked of the system. Only
/// what is known is taken: on Windows a path that comes to a drive letter, or
/// to `folder`'s own share; elsewhere a path from one root. Any other, a share,
/// a device or what starts with two separators however mixed, is not.
fn near(path: &Path, folder: &Path) -> bool {
    use std::path::{Component, Prefix};
    let start = |path: &Path| -> Option<(String, Option<String>)> {
        let path = std::path::absolute(path).ok()?;
        let Some(Component::Prefix(prefix)) = path.components().next() else {
            return None;
        };
        let lower = |text: &std::ffi::OsStr| text.to_string_lossy().to_lowercase();
        match prefix.kind() {
            Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => {
                Some((char::from(drive).to_string(), None))
            }
            Prefix::UNC(host, share) | Prefix::VerbatimUNC(host, share) => {
                Some((lower(host), Some(lower(share))))
            }
            Prefix::Verbatim(_) | Prefix::DeviceNS(_) => None,
        }
    };
    let text = path.to_string_lossy();
    let doubled = text
        .bytes()
        .take(2)
        .filter(|b| matches!(b, b'/' | b'\\'))
        .count()
        == 2;
    if !cfg!(windows) {
        return !doubled;
    }
    match start(path) {
        // `\\?\C:\x`, in the case's folder resolved, starts with two as well.
        Some((_, None)) => !doubled || text.as_bytes().get(2) == Some(&b'?'),
        Some(share) => start(folder) == Some(share),
        None => false,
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

/// The names on the way from the folder `folder` to the file `file`, both
/// resolved, `..` to go up (module files plan SF8). `None` when they share
/// no root (another drive) or a name is not text.
pub(crate) fn relative_from(folder: &Path, file: &Path) -> Option<Vec<String>> {
    use std::path::Component;
    let from: Vec<Component<'_>> = folder.components().collect();
    let to: Vec<Component<'_>> = file.components().collect();
    let rooted = |components: &[Component<'_>]| {
        components
            .iter()
            .take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
            .count()
    };
    let roots = rooted(&from);
    if roots == 0 || roots != rooted(&to) || from[..roots] != to[..roots] {
        return None;
    }
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut segments: Vec<String> = vec!["..".to_owned(); from.len() - shared];
    for component in &to[shared..] {
        segments.push(component.as_os_str().to_str()?.to_owned());
    }
    Some(segments)
}

/// Whether `a` and `b` name one file, whichever spelling of its path.
pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    a == b
        || matches!(
            (std::fs::canonicalize(a), std::fs::canonicalize(b)),
            (Ok(a), Ok(b)) if a == b
        )
}

impl Desktop {
    /// Where File ▸ Import GSN Metamodel File… first offers to write the
    /// case made of the file open read-only (GF-2): beside it, named as
    /// [`af_api::gsn_metamodel::import_name`] names it. `None` for a file
    /// with no path (a drop): the dialog starts with the page's name.
    pub fn import_start(&self) -> Option<PathBuf> {
        let file = self.file.as_ref()?;
        let name = af_api::gsn_metamodel::import_name(&file_name(&file.path));
        Some(file.path.with_file_name(name))
    }

    /// Writes `made`, the case the import of the file open read-only gave
    /// before the save dialog was shown, to `path`, which the user chose in
    /// it, and opens it in place of that file (GF-2, GM5). Refused, with
    /// nothing written and the file left open, when:
    ///
    /// - the import no longer gives `made` (another file was opened
    ///   meanwhile, `AF-SAVE-006`), or refuses now;
    /// - `path` is the file imported, never written over
    ///   (`AF-IMPORT-009`);
    /// - the file cites others by a relative `href` and `path` is in
    ///   another folder, from which they would name other files or none
    ///   (`AF-IMPORT-010`), or `path` is one of those files (`AF-SAVE-010`,
    ///   SF5);
    /// - the system refuses to write it (`AF-SAVE-005`).
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file written cannot be read back to open.
    pub fn import_to(
        &mut self,
        path: &Path,
        made: &str,
        watch: &mut dyn OpenWatch,
    ) -> Result<ImportOpened, String> {
        use af_api::gsn_metamodel::{IMPORT_LINKED_ELSEWHERE, IMPORT_OVER_SOURCE};
        let refused = |code: &str, detail: Option<String>| ImportOpened::Refused {
            refusals: vec![ImportRefusal {
                code: code.to_owned(),
                element: String::new(),
                detail,
            }],
        };
        match self.core.import_gsn_metamodel() {
            ImportResult::Written { xmi } if xmi == made => {}
            ImportResult::Written { .. } => return Ok(refused(CHANGED_MEANWHILE, None)),
            ImportResult::Refused { refusals } => return Ok(ImportOpened::Refused { refusals }),
        }
        let source = self.file.as_ref().map(|file| file.path.clone());
        if source
            .as_deref()
            .is_some_and(|source| same_file(source, path))
        {
            return Ok(refused(IMPORT_OVER_SOURCE, None));
        }
        let old = source.as_deref().and_then(Path::parent);
        let moved = match (old, path.parent()) {
            (Some(old), Some(new)) => !same_file(old, new),
            _ => true,
        };
        let target = Place::of(path);
        for part in af_api::href_documents(made) {
            // An `href` that names the same file from any folder stays.
            if moved && !af_api::linked_from_any_folder(&part) {
                return Ok(refused(IMPORT_LINKED_ELSEWHERE, Some(part)));
            }
            if self.place_of(&part).is_some_and(|at| at.is(&target)) {
                return Ok(refused(af_api::SAVE_OVER_LINKED, Some(part)));
            }
        }
        if write_whole(path, made.as_bytes()).is_err() {
            return Ok(refused(NOT_WRITABLE, None));
        }
        let opened = self.open_path_watched(path, watch)?;
        Ok(ImportOpened::Imported { file: opened })
    }

    /// Where Save writes, or `None` when Save is Save As…: a file without a
    /// path (S6), or one a copy of other content was restored over (R6).
    pub fn save_path(&self) -> Option<&Path> {
        self.file
            .as_ref()
            .filter(|_| !self.save_as_only)
            .map(|file| file.path.as_path())
    }

    /// Whether the open document has changes that are not saved.
    pub fn is_modified(&self) -> bool {
        self.core.history().modified
    }

    /// Whether the review has changes not saved to a report (RR8).
    pub fn is_review_modified(&self) -> bool {
        self.core.history().review_modified
    }

    /// Where Save Review writes: the report the review was opened from or
    /// last saved to; `None` when Save Review is Save Review As… (RR7).
    pub fn review_path(&self) -> Option<&Path> {
        self.review_file.as_ref().map(|file| file.path.as_path())
    }

    /// The report of the open case beside it, `<case>.review.<extension>`
    /// (RR7, RR9, RR10); `None` for a case with no path.
    pub fn beside(&self, extension: &str) -> Option<PathBuf> {
        self.file.as_ref().map(|file| {
            file.path
                .with_file_name(review_name(&file_name(&file.path), extension))
        })
    }

    /// The findings exported from the open case beside it,
    /// `<case>.findings.<extension>` (CR9 of the challenge round); `None`
    /// for a case with no path.
    /// The Claims and evidence CSV beside the open case (#1330), named as
    /// [`claims_evidence_name`] names it.
    pub fn claims_evidence_beside(&self) -> Option<PathBuf> {
        self.file.as_ref().map(|file| {
            file.path
                .with_file_name(claims_evidence_name(&file_name(&file.path)))
        })
    }

    pub fn findings_beside(&self, extension: &str) -> Option<PathBuf> {
        self.file.as_ref().map(|file| {
            file.path
                .with_file_name(findings_name(&file_name(&file.path), extension))
        })
    }

    /// Saves the review as a report to `path`, whole or not at all (RR7),
    /// at `saved_at` (milliseconds since 1970), as it was at `review_revision`
    /// with the case at `revision` when the page asked: a review that has
    /// changed since, or another case opened meanwhile, is not saved
    /// (AF-REPORT-009). `chosen` is whether the user chose `path` in the
    /// save dialog, as for [`Desktop::save_to`]: when not, a report that
    /// holds something other than when it was opened or last saved is not
    /// written over (AF-REPORT-016, #1746), nor one that cannot be read to
    /// tell (AF-REPORT-017). Chosen or not, the case's own file and one it
    /// links to are never written over (AF-REPORT-018, #1823). The report
    /// saved to is the one
    /// Save Review writes from then on. With the case unchanged too, its
    /// copy goes (R3, RR8).
    pub fn save_review_to(
        &mut self,
        path: &Path,
        revision: u32,
        review_revision: u32,
        saved_at: f64,
        chosen: bool,
    ) -> SaveResult {
        let history = self.core.history();
        if history.revision != revision || self.core.review_revision() != Some(review_revision) {
            return save_refused(af_api::REVIEW_CHANGED_MEANWHILE);
        }
        if self.is_case_or_linked(path) {
            return save_refused(REPORT_OVER_CASE);
        }
        let case = self
            .file
            .as_ref()
            .map(|file| file_name(&file.path))
            .unwrap_or_default();
        // Its proposals made again on the case first (RS6).
        self.core.settle_proposals();
        let (review_revision, json) = match self.core.write_review(&case, saved_at) {
            ReviewWrite::Written {
                review_revision,
                json,
            } => (review_revision, json),
            ReviewWrite::Refused { code } => {
                return SaveResult::Refused {
                    code,
                    document: None,
                };
            }
        };
        if !chosen {
            let read = || af_files::read_capped(path, af_review::report::BYTES_MAX);
            match on_disk(path, self.review_file.as_ref(), read) {
                OnDisk::AsKnown => {}
                OnDisk::Changed => return save_refused(REPORT_CHANGED_ON_DISK),
                OnDisk::NotRead => return save_refused(REPORT_NOT_READ),
            }
        }
        if write_whole(path, json.as_bytes()).is_err() {
            return save_refused(NOT_WRITABLE);
        }
        if !self.core.mark_review_saved(review_revision, saved_at) {
            return save_refused(af_api::REVIEW_CHANGED_MEANWHILE);
        }
        self.review_file = Some(FileOnDisk {
            path: path.to_owned(),
            content: digest(json.as_bytes()),
        });
        // Not over a copy that is another file's own work (#1062): a Save
        // As… onto that file names it here.
        if self.found.is_none()
            && !self.foreign_copy
            && !self.is_modified()
            && let Some(file) = &self.file
        {
            recovery::remove(&file.path);
        }
        SaveResult::Saved {
            revision: review_revision,
            name: file_name(path),
            relinked: None,
            review: None,
        }
    }

    /// Writes `bytes`, made of the case or its review for others to read (the
    /// review as Markdown, the findings, claims and evidence, the diagram), to
    /// `path`, which the user chose in the save dialog, whole or not at all.
    /// `revision` is the case's when `bytes` were made: with another case
    /// open since, or this one changed, `path` could not be held against the
    /// files of the case exported, and nothing is written (AF-SAVE-006).
    /// Refused for the case, or a file it links to (AF-REPORT-018, #1823).
    pub fn export_to(&self, path: &Path, revision: u32, bytes: &[u8]) -> SaveResult {
        if revision != self.core.revision() {
            return save_refused(CHANGED_MEANWHILE);
        }
        if self.is_case_or_linked(path) {
            return save_refused(REPORT_OVER_CASE);
        }
        if write_whole(path, bytes).is_err() {
            return save_refused(NOT_WRITABLE);
        }
        SaveResult::Saved {
            revision: 0,
            name: file_name(path),
            relinked: None,
            review: None,
        }
    }

    /// Whether `path` is the file of the case open, or one named by an `href`
    /// of the case (SF5), of a state Undo or Redo returns to, or of a
    /// proposal ([`af_api::Core::kept_documents`]). The latter are written
    /// out to be looked through, so not again for the review's own report,
    /// which holds the report and nothing else.
    fn is_case_or_linked(&self, path: &Path) -> bool {
        let target = Place::of(path);
        let linked = |part: &String| self.place_of(part).is_some_and(|at| at.is(&target));
        self.file
            .as_ref()
            .is_some_and(|file| Place::of(&file.path).is(&target))
            || self.core.cited_documents().iter().any(linked)
            || (self.review_path() != Some(path) && self.core.kept_documents().iter().any(linked))
    }

    /// The [`Place`] of the file that `part`, an `href`'s document part of the
    /// case, names from the case's folder, whether or not it is one that is
    /// read; `None` for a web address, and without a folder for one that
    /// needs it.
    fn place_of(&self, part: &str) -> Option<Place> {
        let folder = self.file.as_ref().and_then(|file| file.path.parent());
        if folder.is_none() && !af_api::linked_from_any_folder(part) {
            return None;
        }
        let folder = folder.map_or(Path::new(""), folder_named);
        Place::named(folder, part, resolved)
    }

    /// An agent's `save` (SG6 of the agent save plan), allowed by the user:
    /// as File ▸ Save does, the case to its file and then the review to its
    /// report, each only when it has changes not saved, with no dialog, at
    /// this computer's clock. The case's session is what is written, never
    /// a proposal open (PP3). `review_only` is `save_review` over the link
    /// (SG8). Where Save would ask, the agent is refused: a case only Save
    /// As… writes (no file, or a recovery copy restored over it, R6:
    /// AF-MCP-033) and a read-only GSN Metamodel file (AF-SAVE-013) are not
    /// written, though the review still is where it has a report; a review
    /// with nowhere to go (AF-MCP-033) or whose place beside the case is
    /// another file (AF-MCP-034, after the case is saved, as Save asks after
    /// it) is not. A file changed on disk is not written over (AF-SAVE-004),
    /// nor one not read to tell (AF-SAVE-015), and then nothing is; nor is
    /// such a report (AF-REPORT-016, AF-REPORT-017), the case saved.
    pub fn agent_save(&mut self, review_only: bool) -> af_api::agents::SaveWritten {
        use af_api::agents::SaveWritten;
        // Unsaved as the agent is told (SG4): a new case, which no file
        // holds, is unsaved for it though it opens saved for the person.
        let told = self.core.save_state();
        let case_unsaved = !review_only && told.as_ref().is_some_and(|told| told.case_unsaved);
        let review_unsaved = told.as_ref().is_some_and(|told| told.review_unsaved);
        let mut written = SaveWritten::default();
        // The case, as File ▸ Save writes it: refused where Save would ask
        // (a file only Save As… writes, R6, S6) or never writes (a GSN
        // Metamodel file open read-only); the review is still written where
        // it has a place, as Save Review writes it, and the answer is the
        // case's refusal.
        let mut case_refused: Option<String> = None;
        if case_unsaved {
            if let Some(SaveResult::Refused { code, .. }) = self.refused_before_asking() {
                case_refused = Some(code);
            } else if let Some(path) = self.save_path().map(Path::to_path_buf) {
                match self.save_to(&path, self.core.revision(), false) {
                    SaveResult::Saved { name, .. } => written.case = Some(name),
                    // Not written: nor is the review, as File ▸ Save stops.
                    SaveResult::Refused { code, .. } => {
                        written.refused = Some(af_agent::Refusal::new(&code, Vec::new()));
                        return written;
                    }
                    _ => {
                        written.refused =
                            Some(af_agent::Refusal::new(CHANGED_MEANWHILE, Vec::new()));
                        return written;
                    }
                }
            } else {
                case_refused = Some(af_agent::codes::NO_FILE_TO_SAVE.to_owned());
            }
        }
        let mut review_refused: Option<String> = None;
        if review_unsaved {
            let target = match self.review_target(false) {
                Some(ReviewTarget::Write(report)) => Some(report),
                Some(ReviewTarget::Ask(_)) => {
                    review_refused = Some(af_agent::codes::REPORT_PLACE_TAKEN.to_owned());
                    None
                }
                // No case file to be beside: the report it was saved to, else
                // nowhere without a dialog.
                None => {
                    let report = self.review_path().map(Path::to_path_buf);
                    if report.is_none() {
                        review_refused = Some(af_agent::codes::NO_FILE_TO_SAVE.to_owned());
                    }
                    report
                }
            };
            if let (Some(target), Some(review_revision)) = (target, self.core.review_revision()) {
                match self.save_review_to(
                    &target,
                    self.core.history().revision,
                    review_revision,
                    recent::now() as f64,
                    false,
                ) {
                    SaveResult::Saved { name, .. } => written.review = Some(name),
                    SaveResult::Refused { code, .. } => review_refused = Some(code),
                    _ => review_refused = Some(af_api::REVIEW_CHANGED_MEANWHILE.to_owned()),
                }
            }
        }
        written.refused = case_refused
            .or(review_refused)
            .map(|code| af_agent::Refusal::new(&code, Vec::new()));
        written
    }

    /// Save on accept (SG9 of the agent save plan): after an accept the
    /// core applied, File ▸ Save of the case and then its review as SG5
    /// has it, with no dialog, in the same call to the commands' thread,
    /// so nothing is taken between them; the case at the revision the
    /// accept made (SG10). `None` when `accepted` was not applied: nothing
    /// is saved. Where Save would ask, nothing is asked and that file is
    /// not written: a case only Save As… writes is not saved, nor its
    /// review: one with no file (AF-SAVE-014), or a recovery copy restored
    /// over a file another program changed since (R6), which is refused as
    /// a file changed on disk is (AF-SAVE-004); a review whose place beside the case is another
    /// file is not, the case saved (AF-REPORT-015), nor one whose report
    /// changed on disk (AF-REPORT-016) or could not be read to tell
    /// (AF-REPORT-017; AF-SAVE-015 for the case). A file open read-only
    /// is refused as Save refuses it (AF-SAVE-013). A save refused never
    /// undoes the accept.
    pub fn save_after_accept(&mut self, accepted: &EditResult) -> Option<SaveResult> {
        if !matches!(accepted, EditResult::Applied { .. }) {
            return None;
        }
        if let Some(refused) = self.refused_before_asking() {
            return Some(refused);
        }
        let Some(path) = self.save_path().map(Path::to_path_buf) else {
            // A file is there, but it changed since the copy restored was
            // kept (R6): not "no file".
            let code = if self.file.is_some() && self.save_as_only {
                CHANGED_ON_DISK
            } else {
                NO_FILE_ON_ACCEPT
            };
            return Some(save_refused(code));
        };
        let revision = self.core.revision();
        let review_revision = self.core.review_revision();
        Some(
            match self.save_with_review(&path, revision, false, review_revision) {
                SavedThenReview::Done(saved) => saved,
                SavedThenReview::Ask { saved, .. } => {
                    with_review(saved, save_refused(REPORT_PLACE_TAKEN_ON_ACCEPT))
                }
            },
        )
    }

    /// Where File ▸ Save writes the review once the case is saved (SG5 of
    /// the agent save plan); `None` when it writes none. `follows`: the case
    /// was saved to a file chosen in the save dialog (Save As…, or Save of a
    /// case with no path), and its report follows it beside the new file
    /// as `<case>.review.json` (RR7's default) when the review holds
    /// something, saved or not, or has changes not saved. Otherwise only a
    /// review with changes not saved (RR8) is written: to the report it was
    /// opened from or last saved to, else beside the case. One with nothing
    /// in it has changes only when it held something when last saved or
    /// opened, so it is written emptied, as the browser hands it over; one
    /// that never held anything makes no report. Beside the case, a file
    /// that is not the review's report is not written over unasked.
    pub fn review_target(&self, follows: bool) -> Option<ReviewTarget> {
        let beside = self.beside("json")?;
        let ours = self.review_path() == Some(beside.as_path());
        let modified = self.is_review_modified();
        let holds = self.core.review_holds_something();
        if follows {
            if !modified && (ours || !holds) {
                return None;
            }
            // Saved, it is not asked about unasked: when another file is
            // beside the new one, nothing is written, and the old report,
            // the old case's, is no longer the review's link (I2): Save
            // asks, or writes beside the new case, once it changes.
            if !modified && !ours && beside.exists() {
                return None;
            }
        } else {
            if !modified {
                return None;
            }
            if let Some(report) = self.review_path() {
                return Some(ReviewTarget::Write(report.to_owned()));
            }
        }
        Some(if ours || !beside.exists() {
            ReviewTarget::Write(beside)
        } else {
            ReviewTarget::Ask(beside)
        })
    }

    /// File ▸ Save of the case to `path` (as [`Desktop::save_to`]), and
    /// then of its review where [`Desktop::review_target`] says, at
    /// `review_revision`, the review's revision on screen when the page
    /// asked; `None` saves the case alone (the closing question's Save, the
    /// review's having been answered). Each file is written whole or not at
    /// all, but the two are not one transaction: a review refused leaves
    /// the case saved, and the answer says both. Times are this
    /// computer's clock (`recent::now`).
    pub fn save_with_review(
        &mut self,
        path: &Path,
        revision: u32,
        chosen: bool,
        review_revision: Option<u32>,
    ) -> SavedThenReview {
        // The review on screen, judged before the case's save: a save to
        // another folder rewrites the case's references (SF8), a command
        // of its own, which may move the review's revision too.
        let shown = review_revision.map(|asked| self.core.review_revision() == Some(asked));
        // The review follows the case only to another file: Save As… to the
        // file it is in is a Save.
        let moves = self.file.as_ref().is_none_or(|file| file.path != path);
        let follows = chosen && moves;
        // A copy beside another file saved over is that file's own unsaved
        // work, not this session's (#1062): no save of this case removes it.
        let theirs = moves && recovery::copy_there(path);
        let saved = self.save_to(path, revision, chosen);
        // The case alone, from the closing question: the review was answered
        // there, saved or given up, so no copy keeps it (I3).
        if review_revision.is_none()
            && self.found.is_none()
            && !theirs
            && !self.foreign_copy
            && matches!(saved, SaveResult::Saved { .. })
        {
            recovery::remove(path);
        }
        let done = self.review_after_save(saved, follows, shown, review_revision);
        // The review still not saved after a save of the case from the
        // page (refused, cancelled to be asked, or failed): a copy of it
        // with the case as now saved is written at once beside the file
        // saved (R2), the same file or another, or the first of a new
        // case. One written before the save may hold an older case, which
        // restored would undo saved edits; without one, a crash before the
        // review is saved would lose its findings. When the new copy is not
        // written, the one from before the save goes, as for a save that
        // leaves nothing unsaved: it holds an older case (I3). Over another
        // file's own copy none is kept (#1062): the review stays unsaved
        // and shown, and the closing question asks about it. The closing
        // question's save keeps none: the review was answered there.
        let case_saved = match &done {
            SavedThenReview::Done(result) | SavedThenReview::Ask { saved: result, .. } => {
                matches!(result, SaveResult::Saved { .. })
            }
        };
        if case_saved
            && review_revision.is_some()
            && self.is_review_modified()
            && (self.found.is_none() || self.found_unread)
            && !theirs
            && !self.foreign_copy
        {
            match self.keep_recovery(self.core.revision()) {
                KeepResult::Kept => {}
                // Written, and a setting aside still to say: the page's
                // next keep says it (#1088).
                KeepResult::SetAside => self.set_aside_unsaid = true,
                // The file's own copy still held is not this session's.
                _ if self.found_unread => {}
                _ => recovery::remove(path),
            }
        }
        done
    }

    /// The review's half of [`Desktop::save_with_review`], after the case's
    /// save gave `saved`.
    fn review_after_save(
        &mut self,
        saved: SaveResult,
        follows: bool,
        shown: Option<bool>,
        review_revision: Option<u32>,
    ) -> SavedThenReview {
        let (
            SaveResult::Saved {
                revision: saved_revision,
                ..
            },
            Some(shown),
            Some(asked),
        ) = (&saved, shown, review_revision)
        else {
            return SavedThenReview::Done(saved);
        };
        let saved_revision = *saved_revision;
        let Some(target) = self.review_target(follows) else {
            return SavedThenReview::Done(saved);
        };
        // Changed since the page asked: refused as such (AF-REPORT-009),
        // with no dialog for a save that cannot be made. A saved review
        // following the case to a new file is never refused: nothing of it
        // is lost. Its old report stays on disk, no longer linked: Save asks,
        // or writes beside the new case, once it changes (I2).
        if !shown {
            if follows && !self.is_review_modified() {
                return SavedThenReview::Done(saved);
            }
            return SavedThenReview::Done(with_review(
                saved,
                save_refused(af_api::REVIEW_CHANGED_MEANWHILE),
            ));
        }
        let review_revision = self.core.review_revision().unwrap_or(asked);
        match target {
            ReviewTarget::Write(report) => {
                let review = self.save_review_to(
                    &report,
                    saved_revision,
                    review_revision,
                    recent::now() as f64,
                    false,
                );
                SavedThenReview::Done(with_review(saved, review))
            }
            ReviewTarget::Ask(start) => SavedThenReview::Ask {
                saved,
                start,
                revision: saved_revision,
                review_revision,
            },
        }
    }

    /// Opens the review report at `path` in place of the review (RR6), at
    /// `at`. A report that opens is the one Save Review writes.
    ///
    /// # Errors
    ///
    /// `file-unreadable` when the file cannot be read. A report larger than
    /// [`af_review::report::BYTES_MAX`] is refused unread (AF-REPORT-012,
    /// SD14).
    pub fn open_review_from(&mut self, path: &Path, at: f64) -> Result<ReviewOpened, String> {
        let read = af_files::read_capped(path, af_review::report::BYTES_MAX)
            .map_err(|_| "file-unreadable".to_owned())?;
        let content = match &read {
            Capped::Bytes(bytes) => digest(bytes),
            Capped::TooLarge(_) => 0,
        };
        let opened = match read {
            Capped::Bytes(bytes) => self.core.open_review(&bytes, at),
            Capped::TooLarge(length) => {
                let refusal = af_review::report::too_large(length);
                ReviewOpened::Refused {
                    code: refusal.code.to_owned(),
                    arguments: refusal.arguments,
                }
            }
        };
        if matches!(opened, ReviewOpened::Opened { .. }) {
            self.review_file = Some(FileOnDisk {
                path: path.to_owned(),
                content,
            });
        }
        Ok(opened)
    }

    /// Why Save or Save As… is refused before the save dialog is opened:
    /// a file open read-only (GF-1) is never saved over, so the user is not
    /// asked where to save it (AF-SAVE-013, #1027), whatever the page has
    /// read of its history yet. `None` when the dialog may be opened.
    pub fn refused_before_asking(&self) -> Option<SaveResult> {
        self.core
            .history()
            .read_only
            .is_some()
            .then(|| save_refused(af_api::gsn_metamodel::SAVE_READ_ONLY))
    }

    /// Saves the open document, as it was at `revision` when the page asked,
    /// to `path`, whole or not at all (S4). A document that has changed
    /// since, or another file opened meanwhile, is not saved (AF-SAVE-006):
    /// what is written is what the user asked to save.
    ///
    /// `chosen` is whether the user chose `path` in the save dialog, which
    /// asks before it replaces a file. When not (File ▸ Save), the file is
    /// not overwritten if it holds something other than what it held when it
    /// was read or last written (S5). The file saved to is the one Save
    /// writes from then on, and the most recent file.
    ///
    /// Saved to another folder than the case's (module files plan SF8),
    /// each relative `href` is rewritten so that it names the same file
    /// from there, and the answer lists them; one that cannot be (its file
    /// is not there now or cannot be read, is on another drive, or is named by
    /// what is not read as a path) refuses the save, naming it, and nothing is
    /// written. What Undo and Redo return to is rewritten
    /// with the case, so that Undo takes back the last edit and leaves the
    /// references as they are (#1765).
    /// A file the case cites is never written over (SF5).
    pub fn save_to(&mut self, path: &Path, revision: u32, chosen: bool) -> SaveResult {
        if revision != self.core.revision() {
            return save_refused(CHANGED_MEANWHILE);
        }
        let (mut revision, mut xmi) = match self.core.write() {
            WriteResult::Written { revision, xmi } => (revision, xmi),
            WriteResult::Refused { code } => {
                return SaveResult::Refused {
                    code,
                    document: None,
                };
            }
        };
        let moved_to = match self.relinks(path, chosen, &xmi) {
            Ok(moved_to) => moved_to,
            Err((code, document)) => {
                return SaveResult::Refused {
                    code: code.to_owned(),
                    document: Some(document),
                };
            }
        };
        let relinked = moved_to
            .as_ref()
            .map_or_else(Vec::new, |named| named.relinked.clone());
        if let Some(document) = self.core.relink_blocked(&relinked) {
            return SaveResult::Refused {
                code: af_api::SAVE_LINKED_NOT_REWRITTEN.to_owned(),
                document: Some(document),
            };
        }
        // What Undo returns to is named anew too (#1765), which waits for the
        // proposal open to be closed, as the case's own does.
        let in_proposal = self.core.history().proposal.is_some();
        if in_proposal && moved_to.as_ref().is_some_and(|named| named.anew) {
            return save_refused(af_api::SAVE_RELINK_IN_PROPOSAL);
        }
        if !relinked.is_empty() {
            (revision, xmi) = match self.core.write_relinked(&relinked) {
                WriteResult::Written { revision, xmi } => (revision, xmi),
                WriteResult::Refused { code } => {
                    return SaveResult::Refused {
                        code,
                        document: None,
                    };
                }
            };
        }
        if !chosen {
            match on_disk(path, self.file.as_ref(), || read_case(path)) {
                OnDisk::AsKnown => {}
                OnDisk::Changed => return save_refused(CHANGED_ON_DISK),
                OnDisk::NotRead => return save_refused(NOT_READ),
            }
        }
        if write_whole(path, xmi.as_bytes()).is_err() {
            return save_refused(NOT_WRITABLE);
        }
        // When, by this computer's clock: what an agent is told (#1045).
        let at = recent::now() as f64;
        let marked = match &moved_to {
            Some(named) if !in_proposal || !named.anew => {
                self.core
                    .mark_saved_relinked(revision, &named.documents, at)
            }
            _ => self.core.mark_saved(revision, at),
        };
        if !marked {
            return save_refused(CHANGED_MEANWHILE);
        }
        // The rewrite is a command of its own: the revision saved is its.
        let revision = self.core.revision();
        // The changes are in a file now: their copy goes (R3), unless the
        // review still has changes not saved (RR8), which it keeps until
        // they are. It is beside the file they were made on; a copy beside
        // the file saved to, when that is another, is that file's own
        // unsaved work: this save leaves it, and keeps no copy over it;
        // the page's next keep sets it aside first (#1062). Saved to another
        // file, the old file's copy goes whatever the review holds: that
        // file is not this case's any more, and a copy is kept beside the
        // new one (R2) while the review is not saved.
        let moved = self.file.as_ref().is_some_and(|file| file.path != path);
        let had_no_file = self.file.is_none();
        let theirs =
            self.file.as_ref().is_none_or(|file| file.path != path) && recovery::copy_there(path);
        if self.found.is_none()
            && !self.foreign_copy
            && (moved || !self.is_review_modified())
            && let Some(file) = &self.file
        {
            recovery::remove(&file.path);
        }
        if theirs {
            self.foreign_copy = true;
        } else if moved || self.file.is_none() {
            self.foreign_copy = false;
        }
        // A copy set aside beside the old file and not yet said is that
        // file's, offered when it is opened (I5): not said beside this one.
        if moved {
            self.set_aside_unsaid = false;
            // The old file's own copy held unread is that file's, there for
            // its next open: this case is kept beside the new one (#1116).
            self.let_go_of_held();
        }
        self.save_as_only = false;
        // In another folder, a relative reference names another file: the
        // linked files read from the old one are asked for again (SF2),
        // unless the save told what each is named from there (SF8), and the
        // core keeps them under their new names.
        let folder = |file: &FileOnDisk| file.path.parent().map(Path::to_path_buf);
        if moved_to.is_none()
            && self.file.as_ref().and_then(folder) != path.parent().map(Path::to_path_buf)
        {
            self.core.forget_linked_files();
        }
        self.file = Some(FileOnDisk {
            path: path.to_owned(),
            content: digest(xmi.as_bytes()),
        });
        // Saved to another file, a report of the case where it was is not
        // this file's (I2): Save writes the review beside the new file, or
        // asks, from now on, unless that report is the one beside it. The
        // first save of a case with no file too: a report chosen for it
        // before (Save Review As…) was not beside any file of it, and the
        // report follows the case to its file, as RR11's Save As… does.
        if (moved || had_no_file) && self.review_path() != self.beside("json").as_deref() {
            self.review_file = None;
        }
        if let Some((nodes, edges)) = self.core.counts() {
            self.recent.record_counts(path, nodes, edges, recent::now());
        }
        SaveResult::Saved {
            revision,
            name: file_name(path),
            relinked: (!relinked.is_empty()).then_some(relinked),
            review: None,
        }
    }

    /// What a save of the case, written as `xmi`, to `path` rewrites of its
    /// relative `href`s (module files plan SF8): `None` in the case's own
    /// folder, or for a case with no folder, whose references name nothing
    /// on disk yet; otherwise each document part whose file, found from the
    /// case's folder, is named otherwise from the new one. Refused, with
    /// the document part, when its file is not there now or cannot be read
    /// (AF-SAVE-008),
    /// cannot be named from the new folder (AF-SAVE-009: another drive, or a
    /// reference not read as a path), or
    /// is the file chosen (AF-SAVE-010: a linked file is never written,
    /// SF5). One that only what is kept beside the case names, as what Undo
    /// returns to (#1765), refuses nothing: it is left out of what is told.
    fn relinks(
        &self,
        path: &Path,
        chosen: bool,
        xmi: &str,
    ) -> Result<Option<Named>, (&'static str, String)> {
        let parts = af_api::href_documents(xmi);
        // SF5: the file chosen is never one the case cites, unless it is
        // the case's own file, which a reference may name (#970).
        let own = self.file.as_ref().map(|file| Place::of(&file.path));
        let target = chosen
            .then(|| Place::of(path))
            .filter(|target| !own.as_ref().is_some_and(|own| own.is(target)));
        let over = |part: &str| {
            let named = |target| self.place_of(part).is_some_and(|at| at.is(target));
            target.as_ref().is_some_and(named)
        };
        if let Some(part) = parts.iter().find(|part| over(part)) {
            return Err((af_api::SAVE_OVER_LINKED, part.clone()));
        }
        let Some(old) = self.file.as_ref().and_then(|file| file.path.parent()) else {
            return Ok(None);
        };
        let Some(new) = path.parent() else {
            return Ok(None);
        };
        // A name alone is in the folder the program is in.
        let (old, new) = (folder_named(old), folder_named(new));
        let moved = !same_file(old, new);
        // One that only what is kept beside the case names has no name once
        // the case is written over it: what names it is forgotten (#1765).
        let kept = |part: &String| !parts.contains(part) && !over(part);
        if !moved {
            if target.is_none() {
                return Ok(None);
            }
            let beside = self.core.kept_documents();
            if !beside.iter().any(|part| over(part)) {
                return Ok(None);
            }
            let documents = parts.iter().chain(beside.iter().filter(|part| kept(part)));
            let documents = documents.map(|part| af_api::contract::Relinked {
                from: part.clone(),
                to: part.clone(),
            });
            return Ok(Some(Named {
                relinked: Vec::new(),
                documents: documents.collect(),
                anew: false,
            }));
        }
        // The folder is not there: the write that follows is refused. Asked
        // of the folder itself: Windows gives the same error for one that is
        // there, on a volume it has no name for.
        if absent(new) {
            return Ok(None);
        }
        let folder = std::fs::canonicalize(new).ok();
        let mut documents = named_from(old, folder.as_deref(), &parts)?;
        // SF8: a file no longer readable refuses the save. What Undo returns
        // to needs its file's name alone.
        if let Some(part) = parts
            .iter()
            .find(|part| af_api::linked_path(old, part).is_some_and(|at| !is_readable(&at)))
        {
            return Err((af_api::SAVE_LINKED_NOT_THERE, part.clone()));
        }
        let relinked: Vec<_> = documents
            .iter()
            .filter(|each| anew(each))
            .cloned()
            .collect();
        let mut anew = !relinked.is_empty();
        for part in self.core.kept_documents() {
            if !kept(&part) {
                // Forgotten, or with the case's own already.
                anew |= !parts.contains(&part);
                continue;
            }
            let part = [part];
            match named_from(old, folder.as_deref(), &part) {
                Ok(named) => {
                    anew |= named.iter().any(self::anew);
                    documents.extend(named);
                }
                // What names it is forgotten, or made with a file not read.
                Err(_) => anew = true,
            }
        }
        Ok(Some(Named {
            relinked,
            documents,
            anew,
        }))
    }
}

/// What a save to another folder names each file from there (SF8).
struct Named {
    /// The case's own references named anew: what the answer lists.
    relinked: Vec<af_api::contract::Relinked>,
    /// Every relative reference of the case and of what is kept beside it
    /// ([`af_api::Core::kept_documents`]), with its name from the new folder,
    /// the same or not; but one only the latter hold, whose file has none.
    documents: Vec<af_api::contract::Relinked>,
    /// Whether any of them has another name from there, or none.
    anew: bool,
}

/// Whether `named` has another name than it had.
fn anew(named: &af_api::contract::Relinked) -> bool {
    named.from != named.to
}

/// `folder`, the parent of a path: `.` for the empty one of a name alone.
fn folder_named(folder: &Path) -> &Path {
    if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    }
}

/// Whether nothing is at `path`, as the system answers for the path itself.
fn absent(path: &Path) -> bool {
    std::fs::metadata(path).is_err_and(|error| gone(&error))
}

/// Whether a file is at `path` and opens for reading, tried again as one about
/// to be written over is. Only a file is opened: a pipe would be waited for.
fn is_readable(path: &Path) -> bool {
    path.is_file() && read_again(|| std::fs::File::open(path)).is_ok()
}

/// `parts`, the documents a case in the folder `old` cites, as they are named
/// from `folder`: each that does not name the same from any folder, whether
/// named otherwise from there or not, its query kept as written. Refused as
/// `relinks` says, for one not read as a path (#1823), and when the system
/// could not say what `folder` is (`None`), so that no reference is left
/// naming another file unsaid (SF8, #1748).
fn named_from(
    old: &Path,
    folder: Option<&Path>,
    parts: &[String],
) -> Result<Vec<af_api::contract::Relinked>, (&'static str, String)> {
    let mut named = Vec::new();
    for part in parts {
        if af_api::linked_from_any_folder(part) {
            // Kept as it is.
            continue;
        }
        let not_named = || (af_api::SAVE_LINKED_NOT_NAMED, part.clone());
        let at = af_api::linked_path(old, part).ok_or_else(not_named)?;
        let file = std::fs::canonicalize(&at).ok();
        // The system may not resolve a file it reads, as on a RAM disk.
        if absent(&at) || (file.is_none() && !is_readable(&at)) {
            return Err((af_api::SAVE_LINKED_NOT_THERE, part.clone()));
        }
        let mut to = folder
            .zip(file)
            .and_then(|(folder, file)| relative_from(folder, &file))
            .and_then(|segments| af_api::uri_of(&segments))
            .ok_or_else(not_named)?;
        if let Some((_, query)) = part.split_once('?') {
            to = format!("{to}?{query}");
        }
        named.push(af_api::contract::Relinked {
            from: part.clone(),
            to,
        });
    }
    Ok(named)
}

/// What a file about to be written over holds, against what it held when it
/// was last read or written (S5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OnDisk {
    /// The same, or it is gone: a write loses nothing.
    AsKnown,
    /// Something else: another program has changed it, or it was never read.
    Changed,
    /// It is there and could not be read, so it may have been changed.
    NotRead,
}

/// How often, and how long apart, a file that cannot be read before a save is
/// read: a virus scanner or a sync client holds one for a moment.
const READS: u32 = 5;
const READ_AGAIN: Duration = Duration::from_millis(100);

/// What `read` gives, asked again while it fails on a file that is there.
fn read_again<T>(read: impl Fn() -> std::io::Result<T>) -> std::io::Result<T> {
    let mut now = read();
    for _ in 1..READS {
        match &now {
            Err(error) if !gone(error) => {
                std::thread::sleep(READ_AGAIN);
                now = read();
            }
            _ => break,
        }
    }
    now
}

/// Whether the file at `path`, as `read` reads it, holds what it did when
/// `known` was read or written (S5). What it holds is compared, not its time
/// or length, so a change of the same length is seen and a file touched but
/// not changed is not taken as changed; one at another path than `known`'s was
/// never read. Only a file that is not there has nothing to lose: one that
/// cannot be read is replaced by a write all the same, which renames another
/// over it and needs no leave to read it (#1746).
///
/// A file larger than its kind is read is not one that was read or written (a
/// save is read back under the same limit), so it has changed; it is not read
/// to find out (SD14).
fn on_disk(
    path: &Path,
    known: Option<&FileOnDisk>,
    read: impl Fn() -> std::io::Result<Capped>,
) -> OnDisk {
    let same = match read_again(read) {
        Ok(Capped::Bytes(now)) => known
            .filter(|file| same_file(&file.path, path))
            .is_some_and(|file| digest(&now) == file.content),
        Ok(Capped::TooLarge(_)) => false,
        Err(error) if gone(&error) => true,
        Err(_) => return OnDisk::NotRead,
    };
    if same {
        OnDisk::AsKnown
    } else {
        OnDisk::Changed
    }
}

/// Whether `error` says that no file is there, or no folder for it: on Windows
/// a share that cannot be reached is `NotFound` too, and says nothing of the
/// file.
pub(crate) fn gone(error: &std::io::Error) -> bool {
    /// `ERROR_FILE_NOT_FOUND` and `ERROR_PATH_NOT_FOUND` (`winerror.h`).
    const NOT_THERE: [i32; 2] = [2, 3];
    error.kind() == ErrorKind::NotFound
        && (!cfg!(windows)
            || error
                .raw_os_error()
                .is_some_and(|code| NOT_THERE.contains(&code)))
}

#[cfg(test)]
mod on_disk_tests {
    use super::{FileOnDisk, OnDisk, READS, digest, on_disk};
    use af_files::Capped;
    use std::cell::Cell;
    use std::io::{Error, ErrorKind};
    use std::path::Path;

    const PATH: &str = "case.sacm";

    /// What [`on_disk`] makes of a file last known to hold `ours`, `read`
    /// given the number of the read, from 1; and how often it was read.
    fn judged(read: impl Fn(u32) -> std::io::Result<Capped>) -> (OnDisk, u32) {
        let known = FileOnDisk {
            path: PATH.into(),
            content: digest(b"ours"),
        };
        let reads = Cell::new(0);
        let found = on_disk(Path::new(PATH), Some(&known), || {
            reads.set(reads.get() + 1);
            read(reads.get())
        });
        (found, reads.get())
    }

    fn denied() -> std::io::Result<Capped> {
        Err(ErrorKind::PermissionDenied.into())
    }

    #[test]
    fn a_file_denied_is_read_again_and_judged_by_what_it_then_holds() {
        assert_eq!(judged(|_| denied()), (OnDisk::NotRead, READS));
        let then = |bytes: &'static [u8]| {
            judged(move |read| {
                if read < 3 {
                    denied()
                } else {
                    Ok(Capped::Bytes(bytes.to_vec()))
                }
            })
        };
        assert_eq!(then(b"ours"), (OnDisk::AsKnown, 3));
        assert_eq!(then(b"theirs"), (OnDisk::Changed, 3));
    }

    #[test]
    fn only_a_file_that_is_not_there_is_gone() {
        // ENOENT, and ERROR_FILE_NOT_FOUND.
        assert_eq!(
            judged(|_| Err(Error::from_raw_os_error(2))),
            (OnDisk::AsKnown, 1)
        );
        #[cfg(windows)]
        {
            assert_eq!(
                judged(|_| Err(Error::from_raw_os_error(3))),
                (OnDisk::AsKnown, 1)
            );
            // A share whose computer, or whose name, is not found.
            for unreachable in [53, 67] {
                assert_eq!(
                    judged(|_| Err(Error::from_raw_os_error(unreachable))),
                    (OnDisk::NotRead, READS),
                    "{unreachable}"
                );
            }
        }
    }
}

#[cfg(test)]
mod relative_tests {
    use super::{absent, folder_named, named_from, relative_from};
    use std::path::Path;

    /// Where the system cannot say what the new folder is, a save that would
    /// leave a reference naming another file is refused (SF8, #1748).
    #[test]
    fn a_folder_the_system_cannot_name_refuses_the_references() {
        let root = std::env::temp_dir().join(format!("af-relinked-{}", std::process::id()));
        let old = root.join("old");
        assert!(std::fs::create_dir_all(&old).is_ok());
        assert!(std::fs::write(old.join("x.sacm"), b"x").is_ok());
        let parts = ["x.sacm".to_owned()];
        assert_eq!(
            named_from(&old, None, &parts),
            Err((af_api::SAVE_LINKED_NOT_NAMED, "x.sacm".to_owned()))
        );
        assert_eq!(
            named_from(&old, None, &["gone.sacm".to_owned()]),
            Err((af_api::SAVE_LINKED_NOT_THERE, "gone.sacm".to_owned()))
        );
        // No relative reference: nothing to leave wrong.
        assert_eq!(
            named_from(&old, None, &["https://example.com/x".to_owned()]),
            Ok(Vec::new())
        );
        let new = std::fs::canonicalize(&root).ok();
        assert_eq!(
            named_from(&old, new.as_deref(), &parts)
                .map(|named| named.into_iter().map(|one| one.to).collect::<Vec<_>>()),
            Ok(vec!["old/x.sacm".to_owned()])
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A name alone is in the folder the program is in, never in none.
    #[test]
    fn the_folder_of_a_name_alone_is_this_one() {
        let of = |path| Path::new(path).parent().map(folder_named);
        assert_eq!(of("copy.sacm"), Some(Path::new(".")));
        assert_eq!(of("new/copy.sacm"), Some(Path::new("new")));
        assert!(!absent(Path::new(".")));
        assert!(absent(Path::new("no-such-folder-here")));
    }

    #[test]
    fn a_file_is_named_from_a_folder_by_the_names_on_the_way() {
        let root = std::env::temp_dir();
        let names = |list: &[&str]| {
            list.iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            relative_from(
                &root.join("dst").join("deeper"),
                &root.join("src").join("x.sacm")
            ),
            Some(names(&["..", "..", "src", "x.sacm"]))
        );
        assert_eq!(
            relative_from(&root.join("src"), &root.join("src").join("x.sacm")),
            Some(names(&["x.sacm"]))
        );
        // Not rooted: no way from one to the other is known.
        assert_eq!(relative_from(Path::new("a"), &root.join("x.sacm")), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_file_on_another_drive_cannot_be_named_relatively() {
        assert_eq!(
            relative_from(
                Path::new(r"\\?\C:\cases"),
                Path::new(r"\\?\D:\modules\x.sacm")
            ),
            None
        );
        assert_eq!(
            relative_from(Path::new(r"C:\cases"), Path::new(r"D:\modules\x.sacm")),
            None
        );
    }
}
