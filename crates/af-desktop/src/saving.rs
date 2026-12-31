//! Files written: the case, its review beside it, and an import, each to a
//! temporary file renamed over its target, never over one changed on disk.

use crate::commands::{claims_evidence_name, findings_name, review_name, save_refused};
use crate::named::{Beside, Look, Place, leads_to};
use crate::{Desktop, file_name, read_case, recent};
use af_api::OpenWatch;
use af_api::contract::{
    EditResult, ImportOpened, ImportRefusal, ImportResult, KeepResult, ReviewOpened, ReviewWrite,
    SaveResult, WriteResult,
};
use af_files::paths::Resolved;
use af_files::{
    Capped, There, create_whole, replace_whole, replace_whole_again, write_whole, write_whole_again,
};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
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

/// AF-REPORT-018: the file chosen for a report or export
/// is the case or one it cites (#1823), or an export or a case save would
/// replace the current review report (#1843, #1871).
pub(crate) const REPORT_OVER_CASE: &str = "AF-REPORT-018";

/// AF-SAVE-005: the system refused to write the file.
pub(crate) const NOT_WRITABLE: &str = "AF-SAVE-005";

/// AF-SAVE-006: the document changed while it was being saved.
pub(crate) const CHANGED_MEANWHILE: &str = "AF-SAVE-006";

/// AF-SAVE-007: the shell failed to answer, as the page names it when a
/// command fails (`useDocument.ts`).
pub(crate) const SHELL_FAILED: &str = "AF-SAVE-007";

/// AF-SAVE-016: the file chosen is a link to one in another folder, where the
/// case's relative references would name other files (#1795).
pub(crate) const THROUGH_LINK: &str = "AF-SAVE-016";

/// AF-SAVE-018: another program made a file at the free name chosen for an
/// import or an export, which nobody was asked about (#1904).
pub(crate) const MADE_MEANWHILE: &str = "AF-SAVE-018";

/// AF-SAVE-014: saving on accept (SG9 of the agent save plan) found no file
/// to save the case to, where File ▸ Save would ask (S6, R6).
pub(crate) const NO_FILE_ON_ACCEPT: &str = "AF-SAVE-014";

/// AF-REPORT-020: the review's report beside the case is behind a link to
/// another computer, which is not followed: it is not read, nor written.
pub(crate) const REPORT_ELSEWHERE: &str = "AF-REPORT-020";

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
    /// review's report, as Save Review asks (RR7); at another name where that
    /// one is refused, and at none where its folder is.
    Ask(Option<PathBuf>),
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
        start: Option<PathBuf>,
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

/// The names on the way from the folder `folder` to the file `file`, both
/// resolved, `..` to go up (module files plan SF8). `None` when they share
/// no root (another drive) or a name is not text.
pub(crate) fn relative_from(folder: &Path, file: &Path) -> Option<Vec<String>> {
    let from = names_of(folder);
    let to = names_of(file);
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

/// The names of `path`, resolved, one after another. A share's root is named
/// `\\?\UNC\server\share` and with a separator after it, which only then
/// is a component: left out, as such a path is absolute either way (#1795).
fn names_of(path: &Path) -> Vec<Component<'_>> {
    let mut names: Vec<_> = path.components().collect();
    if matches!(names[..], [Component::Prefix(at), Component::RootDir, ..] if at.kind().is_verbatim())
    {
        names.remove(1);
    }
    names
}

/// Whether `a` and `b`, both resolved, are one path.
fn same_path(a: &Path, b: &Path) -> bool {
    names_of(a) == names_of(b)
}

/// Whether `a` and `b` name one file, whichever spelling of its path.
pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    a == b
        || matches!(
            (std::fs::canonicalize(a), std::fs::canonicalize(b)),
            (Ok(a), Ok(b)) if same_path(&a, &b)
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
        self.to_offer(file.path.with_file_name(name))
    }

    /// What the dialog for a file named `name` that is made of the open case
    /// starts at, a diagram or a page: beside the case, as
    /// [`Desktop::to_offer`] gives it; `None` for a case with no path.
    pub(crate) fn export_start(&self, name: &str) -> Option<PathBuf> {
        self.to_offer(self.file.as_ref()?.path.with_file_name(name))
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
    /// - nothing was at `path` and another program has made a file there since
    ///   (`AF-SAVE-018`, #1904);
    /// - the system refuses to write it, or to say whether anything is at
    ///   `path` (`AF-SAVE-005`).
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
        let free = is_free(path);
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
        // Through a link, it is the folder of the file written that counts.
        let moved = leads_elsewhere(path)
            || match (old, path.parent()) {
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
        if let Err(code) = write_chosen(path, made.as_bytes(), &free) {
            return Ok(refused(code, None));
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

    /// Where the report at `path` is read and written. One the user chose, now
    /// (`chosen`) or as the review's own, is where they said; one beside the
    /// case, which nobody named, is found as what an `href` names is: a link
    /// there is followed on this computer, and never to another.
    pub(crate) fn report_at(&self, path: &Path, chosen: bool) -> Beside {
        if chosen || (self.review_chosen && self.review_path() == Some(path)) {
            return Beside::At(path.to_owned());
        }
        crate::named::beside(path, path.parent().unwrap_or(Path::new("")), self.look)
    }

    /// Whether a report is beside the open case, to be offered (RR9): not one
    /// behind a link to another computer.
    pub fn has_report_beside(&self) -> bool {
        self.beside("json").is_some_and(
            |path| matches!(self.report_at(&path, false), Beside::At(at) if at.is_file()),
        )
    }

    /// Whether the place of the report beside the case, `path`, is taken: also
    /// where what is there is not known, or not looked at.
    fn is_taken(&self, path: &Path) -> bool {
        match self.report_at(path, false) {
            Beside::At(at) => at.exists(),
            Beside::Elsewhere | Beside::NotTold(_) => true,
        }
    }

    /// What a dialog for the review's report starts at: the review's own, or
    /// the one beside the case.
    pub fn report_start(&self) -> Option<PathBuf> {
        let own = self.review_path().map(Path::to_owned);
        self.to_offer(own.or_else(|| self.beside("json"))?)
    }

    /// What the dialog for the review's Markdown starts at (RR10), as
    /// [`Desktop::to_offer`] gives it.
    pub fn review_markdown_start(&self) -> Option<PathBuf> {
        self.to_offer(self.beside("md")?)
    }

    /// `file`, a name beside the case that the user did not choose, for a
    /// dialog to start at; or, where that is behind a link to another computer,
    /// the first name like it that nothing has in its folder. `None` where that
    /// folder is behind one too.
    fn to_offer(&self, file: PathBuf) -> Option<PathBuf> {
        if !matches!(self.report_at(&file, false), Beside::Elsewhere) {
            return Some(file);
        }
        let name = file_name(&file);
        let (stem, extension) = name.rsplit_once('.')?;
        (2..100)
            .map(|count| file.with_file_name(format!("{stem}-{count}.{extension}")))
            .find(|free| {
                matches!(self.report_at(free, false), Beside::At(at)
                    if at.file_name() == free.file_name() && !at.exists())
            })
    }

    /// What the dialog for the Claims and evidence CSV starts at: beside the
    /// open case (#1330), named as [`claims_evidence_name`] names it, as
    /// [`Desktop::to_offer`] gives it.
    pub fn claims_evidence_beside(&self) -> Option<PathBuf> {
        let case = &self.file.as_ref()?.path;
        self.to_offer(case.with_file_name(claims_evidence_name(&file_name(case))))
    }

    /// What the dialog for the findings exported starts at: beside the open
    /// case, `<case>.findings.<extension>` (CR9 of the challenge round), as
    /// [`Desktop::to_offer`] gives it; `None` for a case with no path.
    pub fn findings_beside(&self, extension: &str) -> Option<PathBuf> {
        let case = &self.file.as_ref()?.path;
        self.to_offer(case.with_file_name(findings_name(&file_name(case), extension)))
    }

    /// Saves the review as a report to `path`, whole or not at all (RR7),
    /// at `saved_at` (milliseconds since 1970), as it was at `review_revision`
    /// with the case at `revision` when the page asked: a review that has
    /// changed since, or another case opened meanwhile, is not saved
    /// (AF-REPORT-009). `chosen` is whether the user chose `path` in the
    /// save dialog, as for [`Desktop::save_to`]: when not, a report that
    /// holds something other than when it was opened or last saved is not
    /// written over (AF-REPORT-016, #1746), nor one that cannot be read to
    /// tell (AF-REPORT-017), nor one beside the case that is behind a link to
    /// another computer (AF-REPORT-020). Chosen or not, the case's own file and one it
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
        // Read and written where this says from here on.
        let at = match self.report_at(path, chosen) {
            Beside::At(at) => at,
            Beside::Elsewhere => return save_refused(REPORT_ELSEWHERE),
            Beside::NotTold(_) => return save_refused(REPORT_NOT_READ),
        };
        if self.is_case_or_linked(&at, self.review_path() == Some(path)) {
            return save_refused(REPORT_OVER_CASE);
        }
        let read = || af_files::read_capped(&at, af_review::report::BYTES_MAX);
        let place = Chosen::now(&at, chosen, read);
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
        let known = self.review_file.as_ref();
        // Known by the path it is written by; another one is looked at
        // only where the user named it.
        let known = known.filter(|file| file.path == path || self.review_chosen);
        let known = known.map(|file| FileOnDisk {
            path: if file.path == path {
                at.clone()
            } else {
                file.path.clone()
            },
            content: file.content,
        });
        let (found, known) = to_replace(&at, known.as_ref(), place, read);
        match found {
            OnDisk::AsKnown | OnDisk::Gone => {}
            OnDisk::Changed => return save_refused(REPORT_CHANGED_ON_DISK),
            OnDisk::NotRead => return save_refused(REPORT_NOT_READ),
        }
        let mut within = self.save_waits.take().unwrap_or(SAVE_WAITS);
        // One the user named is written as they named it, a link followed.
        let still = || match self.report_at(path, false) {
            Beside::At(now) if now == at => There::AsBefore,
            Beside::At(_) | Beside::Elsewhere => There::Changed,
            Beside::NotTold(_) => There::NotKnown,
        };
        let named = chosen || (self.review_chosen && self.review_path() == Some(path));
        let way = if named {
            Way::Named
        } else {
            Way::Found(&still)
        };
        let written = write_over(&at, json.as_bytes(), found, &mut within, known, read, &way);
        if let Err(error) = written {
            return save_refused(if made_since(&error) {
                REPORT_CHANGED_ON_DISK
            } else {
                NOT_WRITABLE
            });
        }
        if !self.core.mark_review_saved(review_revision, saved_at) {
            return save_refused(af_api::REVIEW_CHANGED_MEANWHILE);
        }
        self.review_chosen = chosen || (self.review_chosen && self.review_path() == Some(path));
        self.review_file = Some(FileOnDisk {
            path: path.to_owned(),
            content: digest(json.as_bytes()),
        });
        // The review is in its report now, and the case in the file saved to.
        self.remove_superseded();
        if !self.is_modified()
            && let Some(old) = self.file.as_ref().map(|file| file.path.clone())
        {
            self.remove_own(&old);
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
    /// Refused for the case, a file it links to or the review report
    /// (AF-REPORT-018, #1823, #1843), and for a file another program has made
    /// at `path` since, where nothing was (AF-SAVE-018, #1904).
    pub fn export_to(&self, path: &Path, revision: u32, bytes: &[u8]) -> SaveResult {
        let free = is_free(path);
        if revision != self.core.revision() {
            return save_refused(CHANGED_MEANWHILE);
        }
        if self.is_review_report(path) || self.is_case_or_linked(path, false) {
            return save_refused(REPORT_OVER_CASE);
        }
        if let Err(code) = write_chosen(path, bytes, &free) {
            return save_refused(code);
        }
        SaveResult::Saved {
            revision: 0,
            name: file_name(path),
            relinked: None,
            review: None,
        }
    }

    /// A first save or a different destination, not a second spelling
    /// of the open file. Decide before replacing the file (RR11).
    fn saves_elsewhere(&self, path: &Path) -> bool {
        self.file
            .as_ref()
            .is_none_or(|file| file.path != path && !Place::of(&file.path).is(&Place::of(path)))
    }

    /// Whether `path` is the review's report (#1843), found as it is when it
    /// is written: one the user did not name is not looked for behind a link
    /// to another computer, and is told by its words there.
    fn is_review_report(&self, path: &Path) -> bool {
        self.review_path().is_some_and(|report| {
            report == path
                || match self.report_at(report, false) {
                    Beside::At(at) => Place::of(&at).is(&Place::of(path)),
                    Beside::Elsewhere | Beside::NotTold(_) => {
                        Place::not_asked(report).is(&Place::not_asked(path))
                    }
                }
        })
    }

    /// Whether `path` is the file of the case open, or one named by an `href`
    /// of the case (SF5), of a state Undo or Redo returns to, or of a
    /// proposal ([`af_api::Core::kept_documents`]). The latter are written
    /// out to be looked through, so not again for the review's own report,
    /// which holds the report and nothing else (`own_report`).
    fn is_case_or_linked(&self, path: &Path, own_report: bool) -> bool {
        let target = Place::of(path);
        let linked = |part: &String| self.place_of(part).is_some_and(|at| at.is(&target));
        self.file
            .as_ref()
            .is_some_and(|file| Place::of(&file.path).is(&target))
            || self.core.cited_documents().iter().any(linked)
            || (!own_report && self.core.kept_documents().iter().any(linked))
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
        Place::named(folder, part, self.look)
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
        let written = self.agent_save_now(review_only);
        self.save_waits = None;
        if written.case.is_some() {
            self.keep_review_left();
        }
        written
    }

    fn agent_save_now(&mut self, review_only: bool) -> af_api::agents::SaveWritten {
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
                    let elsewhere = self.beside("json").is_some_and(|report| {
                        matches!(self.report_at(&report, false), Beside::Elsewhere)
                    });
                    let code = if elsewhere {
                        REPORT_ELSEWHERE
                    } else {
                        af_agent::codes::REPORT_PLACE_TAKEN
                    };
                    review_refused = Some(code.to_owned());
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
            if !modified && !ours && self.is_taken(&beside) {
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
        Some(if ours || !self.is_taken(&beside) {
            ReviewTarget::Write(beside)
        } else {
            ReviewTarget::Ask(self.to_offer(beside))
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
        let follows = chosen && self.saves_elsewhere(path);
        let saved = self.save_to(path, revision, chosen);
        // The case alone, from the closing question: the review was answered
        // there, saved or given up, so no copy keeps it (I3).
        if review_revision.is_none() && matches!(saved, SaveResult::Saved { .. }) {
            self.remove_own(path);
            self.remove_superseded();
        }
        let done = self.review_after_save(saved, follows, shown, review_revision);
        self.save_waits = None;
        // The review still not saved after a save of the case from the
        // page (refused, cancelled to be asked, or failed): a copy of it
        // with the case as now saved is written at once beside the file
        // saved (R2), the same file or another, or the first of a new
        // case. One written before the save may hold an older case, which
        // restored would undo saved edits; without one, a crash before the
        // review is saved would lose its findings. While the new copy is not
        // written, the one from before the save stays, the only place that
        // holds the review: it is said to be of another case than the file
        // holds if it is offered (R5, #1795). The closing
        // question's save keeps none: the review was answered there.
        let case_saved = match &done {
            SavedThenReview::Done(result) | SavedThenReview::Ask { saved: result, .. } => {
                matches!(result, SaveResult::Saved { .. })
            }
        };
        if case_saved && review_revision.is_some() {
            self.keep_review_left();
        }
        done
    }

    /// After a save of the case: a copy of a review not saved with it is
    /// written at once, with the case as saved, whoever saved it (R2; an
    /// agent, #1901). Only then does the one from before go.
    fn keep_review_left(&mut self) {
        if self.is_review_modified()
            && matches!(self.keep_copy(self.core.revision()), KeepResult::Kept)
        {
            self.remove_superseded();
        }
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
        self.open_report(path, path, true, at)
    }

    /// Opens the report beside the case, which was offered (RR9), found again
    /// as [`Desktop::report_at`] finds it; `None` for a case with no path.
    ///
    /// # Errors
    ///
    /// As [`Desktop::open_review_from`].
    pub fn open_report_beside(&mut self, at: f64) -> Result<Option<ReviewOpened>, String> {
        let Some(path) = self.beside("json") else {
            return Ok(None);
        };
        match self.report_at(&path, false) {
            Beside::At(found) => self.open_report(&path, &found, false, at).map(Some),
            Beside::Elsewhere => Ok(Some(ReviewOpened::Refused {
                code: REPORT_ELSEWHERE.to_owned(),
                arguments: Vec::new(),
            })),
            Beside::NotTold(_) => Err("file-unreadable".to_owned()),
        }
    }

    /// Opens the report at `path`, which is read at `from`; `chosen` is
    /// whether the user named it.
    fn open_report(
        &mut self,
        path: &Path,
        from: &Path,
        chosen: bool,
        at: f64,
    ) -> Result<ReviewOpened, String> {
        let read = af_files::read_capped(from, af_review::report::BYTES_MAX)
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
            self.review_chosen = chosen;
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
    /// Neither the review report nor a file the case cites is written over
    /// (AF-REPORT-018, SF5). Nor is a case with
    /// relative references saved through a link the user chose to a file in
    /// another folder (AF-SAVE-016, #1795): opened through the link and
    /// opened itself, the file would name others by them.
    pub fn save_to(&mut self, path: &Path, revision: u32, chosen: bool) -> SaveResult {
        if revision != self.core.revision() {
            return save_refused(CHANGED_MEANWHILE);
        }
        if self.is_review_report(path) {
            return save_refused(REPORT_OVER_CASE);
        }
        let chosen = Chosen::now(path, chosen, || read_case(path));
        let (mut revision, mut xmi) = match self.core.write() {
            WriteResult::Written { revision, xmi } => (revision, xmi),
            WriteResult::Refused { code } => {
                return SaveResult::Refused {
                    code,
                    document: None,
                };
            }
        };
        if chosen.is_so()
            && leads_elsewhere(path)
            && self.file.as_ref().is_none_or(|file| file.path != path)
            && let Some(document) = af_api::href_documents(&xmi)
                .into_iter()
                .find(|part| !af_api::linked_from_any_folder(part))
        {
            return SaveResult::Refused {
                code: THROUGH_LINK.to_owned(),
                document: Some(document),
            };
        }
        let moved_to = match self.relinks(path, chosen.is_so(), &xmi) {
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
        let moved = self.file.is_some() && self.saves_elsewhere(path);
        // The copy is found by the file's path as it is written, so a second
        // spelling of the same file leaves the old one as another file does.
        let respelled = self.file.as_ref().is_some_and(|file| file.path != path);
        let read = || read_case(path);
        let (found, known) = to_replace(path, self.file.as_ref(), chosen, read);
        match found {
            OnDisk::AsKnown | OnDisk::Gone => {}
            OnDisk::Changed => return save_refused(CHANGED_ON_DISK),
            OnDisk::NotRead => return save_refused(NOT_READ),
        }
        let mut within = SAVE_WAITS;
        let written = write_over(
            path,
            xmi.as_bytes(),
            found,
            &mut within,
            known,
            read,
            &Way::Named,
        );
        self.save_waits = Some(within);
        if let Err(error) = written {
            return save_refused(if made_since(&error) {
                CHANGED_ON_DISK
            } else {
                NOT_WRITABLE
            });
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
        // unsaved work, which nothing of this session writes over or
        // removes (#1062). Saved to another
        // file, the old file's copy goes whatever the review holds: that
        // file is not this case's any more, and a copy is kept beside the
        // new one (R2) while the review is not saved; only once that is
        // written, when the review is in the old copy alone (#1795).
        let had_no_file = self.file.is_none();
        if (respelled || !self.is_review_modified())
            && let Some(old) = self.file.as_ref().map(|file| file.path.clone())
        {
            if self.is_review_modified() {
                self.supersede_own();
            } else {
                self.remove_own(&old);
            }
        }
        // Another's copy beside the old file and not yet said is that
        // file's, offered when it is opened (I5): not said beside this one.
        if respelled {
            self.other_said = false;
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
        if (moved_to.is_none() || had_no_file)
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
    /// folder, which for a case with none yet is the one it is saved to
    /// (#1843); otherwise each document part whose file, found from the
    /// case's folder, is named otherwise from the new one. Refused, with
    /// the document part, when its file is not there now or cannot be read
    /// (AF-SAVE-008),
    /// is reached through a link to another computer, which is not followed
    /// (AF-SAVE-017),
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
        // A dropped case has no folder until this save. Its relative
        // references will be read from the chosen folder (#1843).
        let old = self.file.as_ref().and_then(|file| file.path.parent());
        let old = old.or_else(|| path.parent());
        let from = old.map_or(Path::new(""), folder_named);
        // By the name it was dropped with, it names itself (#970), where it
        // is saved under that name.
        let itself = self.unplaced_name.as_ref().map(|name| from.join(name));
        let itself = itself
            .filter(|own| self.file.is_none() && Place::not_asked(own).is(&Place::not_asked(path)));
        let over = |part: &str| {
            if itself.is_some() && af_api::linked_path(from, part) == itself {
                return false;
            }
            let named =
                |target| Place::named(from, part, self.look).is_some_and(|at| at.is(target));
            target.as_ref().is_some_and(named)
        };
        if let Some(part) = parts.iter().find(|part| over(part)) {
            return Err((af_api::SAVE_OVER_LINKED, part.clone()));
        }
        let Some(old) = old else {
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
        let mut documents = named_from(old, folder.as_deref(), &parts, self.look)?;
        // SF8: a file no longer readable refuses the save. What Undo returns
        // to needs its file's name alone.
        if let Some(part) = parts.iter().find(|part| {
            let at = af_api::linked_path(old, part);
            at.is_some_and(|at| match leads_to(&at, old, self.look) {
                Resolved::Found(file) => !is_readable(&file),
                _ => true,
            })
        }) {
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
            match named_from(old, folder.as_deref(), &part, self.look) {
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
pub(crate) fn folder_named(folder: &Path) -> &Path {
    if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    }
}

/// Whether `path` is a link to a file in another folder than the link's.
fn leads_elsewhere(path: &Path) -> bool {
    let Ok(file) = std::fs::canonicalize(path) else {
        return false;
    };
    let folder = path
        .parent()
        .and_then(|folder| std::fs::canonicalize(folder_named(folder)).ok());
    !matches!((file.parent(), folder), (Some(at), Some(folder)) if same_path(at, &folder))
}

/// Whether `path`, of a file opened, is a link to one in another folder than
/// the link's, or to one on another computer, which nothing is asked of here.
pub(crate) fn opened_elsewhere(path: &Path, look: Look) -> bool {
    let Some(folder) = path.parent().map(folder_named) else {
        return false;
    };
    let file = match leads_to(path, folder, look) {
        Resolved::Found(file) | Resolved::Unresolved(file) => file,
        Resolved::Unreachable(_) => return true,
        Resolved::Missing(..) | Resolved::TooManyLinks => return false,
    };
    match leads_to(folder, folder, look) {
        Resolved::Found(folder) | Resolved::Unresolved(folder) => {
            !file.parent().is_some_and(|at| same_path(at, &folder))
        }
        Resolved::Unreachable(_) | Resolved::Missing(..) | Resolved::TooManyLinks => false,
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
    look: Look,
) -> Result<Vec<af_api::contract::Relinked>, (&'static str, String)> {
    let mut named = Vec::new();
    for part in parts {
        if af_api::linked_from_any_folder(part) {
            // Kept as it is.
            continue;
        }
        let not_named = || (af_api::SAVE_LINKED_NOT_NAMED, part.clone());
        let at = af_api::linked_path(old, part).ok_or_else(not_named)?;
        let file = match leads_to(&at, old, look) {
            Resolved::Found(file) => file,
            // The system reads it, and has no path to name it by.
            Resolved::Unresolved(at) if is_readable(&at) => return Err(not_named()),
            Resolved::Unreachable(_) => {
                return Err((af_api::SAVE_LINKED_NOT_FOLLOWED, part.clone()));
            }
            Resolved::Missing(..) | Resolved::Unresolved(_) | Resolved::TooManyLinks => {
                return Err((af_api::SAVE_LINKED_NOT_THERE, part.clone()));
            }
        };
        let mut to = folder
            .and_then(|folder| relative_from(folder, &file))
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
    /// The same, or a link that leads nowhere: a write loses nothing.
    AsKnown,
    /// Nothing is there: a new file loses nothing, as long as there is
    /// nothing still.
    Gone,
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
    judged(path, known, read_again(read))
}

/// What [`on_disk`] makes of `now`, the file at `path` as it was read.
fn judged(path: &Path, known: Option<&FileOnDisk>, now: std::io::Result<Capped>) -> OnDisk {
    let same = match now {
        Ok(Capped::Bytes(now)) => known
            .filter(|file| same_file(&file.path, path))
            .is_some_and(|file| digest(&now) == file.content),
        Ok(Capped::TooLarge(_)) => false,
        Err(error) if gone(&error) => {
            return match std::fs::symlink_metadata(path) {
                Err(error) if gone(&error) => OnDisk::Gone,
                Err(_) => OnDisk::NotRead,
                // A link that leads nowhere still; anything else has been
                // made since the read (#1783).
                Ok(there) if there.is_symlink() && absent(path) => OnDisk::AsKnown,
                Ok(_) => OnDisk::Changed,
            };
        }
        Err(_) => return OnDisk::NotRead,
    };
    if same {
        OnDisk::AsKnown
    } else {
        OnDisk::Changed
    }
}

/// The longest one Save, of the case and its review together, tries a
/// replacement the system refuses again.
pub(crate) const SAVE_WAITS: Duration = Duration::from_secs(2);

/// Whether the user chose, in the save dialog, the place a save writes to, and
/// what was there as the save began: writing out a large case takes a while,
/// and what another program puts there meanwhile nobody was asked about.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Chosen {
    Not,
    /// Nothing was there, not a link either.
    Free,
    /// Something was, which held this, or could not be read.
    Taken(Option<FileOnDisk>),
}

impl Chosen {
    fn now(path: &Path, chosen: bool, read: impl Fn() -> std::io::Result<Capped>) -> Self {
        if !chosen {
            return Self::Not;
        }
        if is_free(path).unwrap_or(false) {
            return Self::Free;
        }
        Self::Taken(held_now(path, read))
    }

    fn is_so(&self) -> bool {
        *self != Self::Not
    }
}

/// Whether nothing is at `path`, not a link either; an error where that cannot
/// be told.
fn is_free(path: &Path) -> std::io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(error) if gone(&error) => Ok(true),
        Err(error) => Err(error),
    }
}

/// Writes `bytes` to `path`, which the user chose for an import or an export:
/// over the file there, which the save dialog asked about, or, where nothing
/// was (`free`), as a new file, never over one made there since (#1904). Not
/// at all where it was not known: it may have been free. Else the code of why
/// not.
pub(crate) fn write_chosen(
    path: &Path,
    bytes: &[u8],
    free: &std::io::Result<bool>,
) -> Result<(), &'static str> {
    #[cfg(test)]
    between::before_a_try(path);
    match free {
        Ok(true) => {}
        Ok(false) => return write_whole(path, bytes).map_err(|_| NOT_WRITABLE),
        Err(_) => return Err(NOT_WRITABLE),
    }
    create_whole(path, bytes).map_err(|error| {
        if made_since(&error) {
            MADE_MEANWHILE
        } else {
            NOT_WRITABLE
        }
    })
}

/// What the file at `path` holds now; `None` where it cannot be read.
fn held_now(path: &Path, read: impl Fn() -> std::io::Result<Capped>) -> Option<FileOnDisk> {
    match read() {
        Ok(Capped::Bytes(now)) => Some(FileOnDisk {
            path: path.to_owned(),
            content: digest(&now),
        }),
        _ => None,
    }
}

/// What is at `path` before it is written, and what the save may write over
/// there: the file only while it holds what `known` was read or written with,
/// or, for one the user `chose`, which the save dialog asks about before it is
/// replaced, what it held as the save began. Where nothing is, a new file is
/// made, never over one made there since (#1783), nor over one made at a chosen
/// name since the save began, when it was free (#1901). One the user chose is
/// replaced though it cannot be read (S5). The second is `None` where what is
/// there cannot be told, or nothing is.
fn to_replace(
    path: &Path,
    known: Option<&FileOnDisk>,
    chosen: Chosen,
    read: impl Fn() -> std::io::Result<Capped>,
) -> (OnDisk, Option<FileOnDisk>) {
    #[cfg(test)]
    if chosen.is_so() {
        between::before_a_try(path);
    }
    match chosen {
        Chosen::Not => (on_disk(path, known, read), known.cloned()),
        Chosen::Free => (judged(path, None, read()), None),
        Chosen::Taken(Some(began)) => match judged(path, Some(&began), read()) {
            OnDisk::NotRead => (OnDisk::AsKnown, Some(began)),
            found => (found, Some(began)),
        },
        Chosen::Taken(None) => match read() {
            Err(error) if gone(&error) => (judged(path, None, Err(error)), None),
            _ => (OnDisk::AsKnown, held_now(path, read)),
        },
    }
}

/// Writes `bytes` to `path`, where `found` was just now: where nothing was, as
/// a new file, never over one another program has made there since (#1783).
/// One there is tried again for as long as `within` while the system refuses
/// to replace it, each time only while it holds what `known` tells; not where
/// that is not known. By the `way` the path is known.
fn write_over(
    path: &Path,
    bytes: &[u8],
    found: OnDisk,
    within: &mut Duration,
    known: Option<FileOnDisk>,
    read: impl Fn() -> std::io::Result<Capped>,
    way: &Way<'_>,
) -> std::io::Result<()> {
    if found == OnDisk::Gone {
        #[cfg(test)]
        between::before_a_try(path);
        return create_whole(path, bytes);
    }
    let Some(known) = known else {
        return match way {
            Way::Named => write_whole(path, bytes),
            Way::Found(_) => replace_whole(path, bytes),
        };
    };
    let look = || {
        #[cfg(test)]
        between::before_a_try(path);
        // Before it is read: it may be a way to another computer by now.
        if let Way::Found(still) = way {
            match still() {
                There::AsBefore => {}
                other => return other,
            }
        }
        match judged(path, Some(&known), read()) {
            OnDisk::AsKnown => There::AsBefore,
            OnDisk::Gone => There::Gone,
            OnDisk::Changed => There::Changed,
            OnDisk::NotRead => There::NotKnown,
        }
    };
    match way {
        Way::Named => write_whole_again(path, bytes, within, look),
        Way::Found(_) => replace_whole_again(path, bytes, within, look),
    }
}

/// How the path of a file to write is known.
enum Way<'a> {
    /// The user named it: a link there is followed.
    Named,
    /// Found beside the case, by [`Desktop::report_at`], which is asked again
    /// before each further try whether it is there still.
    Found(&'a dyn Fn() -> There),
}

/// Whether [`write_over`] was refused by `error` for a file made or changed
/// since.
fn made_since(error: &std::io::Error) -> bool {
    error.kind() == ErrorKind::AlreadyExists
}

/// What a test does as another program would, between two tries of a save.
#[cfg(test)]
pub(crate) mod between {
    use std::cell::{Cell, RefCell};
    use std::path::Path;
    use std::time::Duration;

    type Between = Box<dyn FnMut(&Path)>;
    thread_local!(static BETWEEN: RefCell<Option<Between>> = const { RefCell::new(None) });
    // A test keeps once and has no page to ask again, so it waits as long as
    // a scanner was seen to hold a file, and does not fail by one here.
    thread_local!(static KEEPS: Cell<Duration> = const { Cell::new(Duration::from_secs(2)) });

    /// The longest this thread's keeps try again.
    pub(crate) fn keep_waits() -> Duration {
        KEEPS.get()
    }

    /// This thread's keeps try again for as long as those of the application.
    #[cfg(windows)]
    pub(crate) fn keep_as_shipped() {
        KEEPS.set(crate::copies::KEEP_WAITS);
    }

    /// `does` is called before each further try of this thread's saves and
    /// keeps, once a save to a chosen place has written the case out, before a
    /// save makes a new file, and before an import or an export is written, with
    /// the file to be written.
    pub(crate) fn between_tries(does: impl FnMut(&Path) + 'static) {
        BETWEEN.with(|between| *between.borrow_mut() = Some(Box::new(does)));
    }

    pub(crate) fn before_a_try(path: &Path) {
        BETWEEN.with(|between| {
            if let Some(does) = between.borrow_mut().as_mut() {
                does(path);
            }
        });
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
    use super::{FileOnDisk, OnDisk, READS, SAVE_WAITS, digest, made_since, on_disk, write_over};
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

    /// #1783: a file another program makes between the look and the write is
    /// left as it is, and said as one changed.
    #[test]
    fn a_file_made_since_it_was_found_gone_is_not_written_over() {
        let file = std::env::temp_dir().join(format!("af-made-since-{}", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let found = on_disk(&file, None, || af_files::read_capped(&file, 9));
        assert_eq!(found, OnDisk::Gone);
        assert!(std::fs::write(&file, b"theirs").is_ok());
        let write = |file: &Path, found| {
            let read = || af_files::read_capped(file, 9);
            write_over(
                file,
                b"ours",
                found,
                &mut SAVE_WAITS.clone(),
                None,
                read,
                &super::Way::Named,
            )
        };
        let written = write(&file, found);
        assert!(written.is_err_and(|error| made_since(&error)));
        let holds = |bytes: &[u8]| {
            af_files::read_capped(&file, 9).is_ok_and(|read| read == Capped::Bytes(bytes.to_vec()))
        };
        assert!(holds(b"theirs"));
        assert!(std::fs::remove_file(&file).is_ok());
        assert!(write(&file, found).is_ok());
        assert!(holds(b"ours"));
        let _ = std::fs::remove_file(&file);
    }

    /// #1783: one made after the read that found none, and before the look at
    /// what is there, is another program's too; a link that leads nowhere is
    /// not.
    #[test]
    fn a_file_made_as_it_is_found_gone_has_changed() {
        let file = std::env::temp_dir().join(format!("af-made-as-gone-{}", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let made = || {
            assert!(std::fs::write(&file, b"theirs").is_ok());
            Err(Error::from_raw_os_error(2))
        };
        assert_eq!(on_disk(&file, None, made), OnDisk::Changed);
        let link = file.with_extension("link");
        let _ = std::fs::remove_file(&link);
        assert!(std::fs::remove_file(&file).is_ok());
        if crate::tests::saving::link_file(&file, &link) {
            let read = || af_files::read_capped(&link, 9);
            assert_eq!(on_disk(&link, None, read), OnDisk::AsKnown);
            let made = || {
                let read = read();
                assert!(std::fs::write(&file, b"theirs").is_ok());
                read
            };
            assert_eq!(on_disk(&link, None, made), OnDisk::Changed);
        }
        let _ = std::fs::remove_file(&link);
        let _ = std::fs::remove_file(&file);
    }

    /// The root of a Windows share is named with a separator at its end and
    /// without (#1795).
    #[cfg(windows)]
    #[test]
    fn a_file_in_the_root_of_a_share_is_in_its_folder() {
        let [root, ended] = [r"\\?\UNC\server\share", r"\\?\UNC\server\share\"].map(Path::new);
        let file = ended.join("case.sacm");
        for folder in [root, ended] {
            assert!(super::same_path(folder, file.parent().unwrap_or(root)));
            assert_eq!(
                super::relative_from(folder, &file),
                Some(vec!["case.sacm".to_owned()])
            );
        }
        let elsewhere = Path::new(r"\\?\UNC\server\other\case.sacm");
        assert_eq!(super::relative_from(root, elsewhere), None);
        assert!(!super::same_path(root, Path::new(r"\\?\UNC\server\other")));
    }

    #[test]
    fn only_a_file_that_is_not_there_is_gone() {
        // ENOENT, and ERROR_FILE_NOT_FOUND.
        assert_eq!(
            judged(|_| Err(Error::from_raw_os_error(2))),
            (OnDisk::Gone, 1)
        );
        #[cfg(windows)]
        {
            assert_eq!(
                judged(|_| Err(Error::from_raw_os_error(3))),
                (OnDisk::Gone, 1)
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
            named_from(&old, None, &parts, &af_files::paths::System),
            Err((af_api::SAVE_LINKED_NOT_NAMED, "x.sacm".to_owned()))
        );
        assert_eq!(
            named_from(
                &old,
                None,
                &["gone.sacm".to_owned()],
                &af_files::paths::System
            ),
            Err((af_api::SAVE_LINKED_NOT_THERE, "gone.sacm".to_owned()))
        );
        // No relative reference: nothing to leave wrong.
        assert_eq!(
            named_from(
                &old,
                None,
                &["https://example.com/x".to_owned()],
                &af_files::paths::System
            ),
            Ok(Vec::new())
        );
        let new = std::fs::canonicalize(&root).ok();
        assert_eq!(
            named_from(&old, new.as_deref(), &parts, &af_files::paths::System)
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
