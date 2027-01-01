//! The frontend contract.
//!
//! [`Core`] holds the open document and answers the interface's queries: open
//! a file, give the diagram, give an element's details. The desktop shell
//! (`af-desktop`) and the browser shell (`af-wasm`) both serve this one type,
//! so the interface is the same code on both (plan decision D1). The types in
//! [`contract`] are what crosses to the frontend, as JSON.
//!
//! It does no I/O and builds for `wasm32-unknown-unknown`: a shell reads the
//! file and the fonts and hands in bytes. A file opens before the fonts
//! arrive; the diagram is laid out once they have.
//!
//! The open document lives in an `af-session` [`Session`]: every change is a
//! command it applies all or not at all, with one revision per opened file
//! and one more per accepted command, undo and redo included. A revision only
//! goes up, across files too.
//!
//! [`Core::write`] gives the open document as SACM 2.3 XMI, only once it has
//! read the bytes back as the same document (plan decision S1). The shell
//! puts them on disk, or in the browser's downloads, and then says so with
//! [`Core::mark_saved`].
//!
//! [`Core::recovery_copy`] gives the bytes of a recovery copy while the
//! document has changes that are not saved, and [`Core::read_recovery`] and
//! [`Core::restore`] read one back (plan decisions R1 to R7). The core knows
//! the **base** of the open document, a digest of what its file held when it
//! was opened or last saved, and a copy carries it, so that a copy of other
//! content is told apart. The shells keep the bytes and do not read them.
//!
//! [`Core::problems`] gives the problem list of the open document at its
//! revision (`af-problems`): what libSACM reported reading the file, kept
//! from the open, and what validation, the GSN checks and the view find now.

mod agent;
mod agent_find;
pub mod agents;
pub mod changes;
mod choices;
pub mod contract;
mod convert;
mod details;
mod drawing;
mod editing;
mod exporting;
mod finding;
mod glossary;
pub mod gsn_metamodel;
mod languages;
mod linked;
mod modules;
mod opening;
mod overview;
mod patterns;
mod proposing;
mod recovery;
#[cfg(test)]
mod reference;
mod refusals;
mod registers;
mod review_many;
mod reviewing;
#[cfg(test)]
mod same_answers;
mod saving;
#[cfg(test)]
mod tests;
mod texts;

pub use agent::{
    Context as AgentContext, pattern_file_read as agent_pattern_file,
    pattern_listed as agent_pattern_listed, resource as agent_resource,
};
pub use drawing::FacesWanted;
pub use opening::{OpenWatch, Unwatched, case_bytes_max};
pub use refusals::{
    RECOVER_NOT_READ, RECOVER_NOT_READABLE, RECOVER_TOO_LARGE, REVIEW_CHANGED_MEANWHILE,
    SAVE_LINKED_NOT_FOLLOWED, SAVE_LINKED_NOT_NAMED, SAVE_LINKED_NOT_REWRITTEN,
    SAVE_LINKED_NOT_THERE, SAVE_OVER_LINKED, SAVE_RELINK_IN_PROPOSAL,
};
pub(crate) use refusals::{REVIEW_UNAVAILABLE, refused};
pub(crate) use reviewing::{DescribedNames, proposal_changes};
pub use saving::RECOVERY_BYTES_MAX;
pub(crate) use saving::strict_xmi;
use saving::{reserve_named, retake};
pub(crate) use texts::own_text_refused;

use af_gsn::view::{self, View};
use af_layout::{Engine, Fonts, SharedLeaves, Style};
use af_session::{ChangeRecord, Session};

use contract::EditResult;
pub use contract::{FoundRecovery, KeepResult, RecoveryCopy};

pub use linked::{
    from_any_folder as linked_from_any_folder, href_documents, is_relative as linked_is_relative,
    linked_path, local_path, uri_of,
};
// The bench's generator, which the tests of P3 make cases with, names this
// crate as the examples do.
#[cfg(test)]
extern crate self as af_api;

/// The open document and what is derived from it.
pub struct Core {
    /// The layout engine, once the shell has handed in the fonts.
    engine: Option<Engine>,
    /// The text sizes, kept for an engine that does not exist yet.
    style: Style,
    /// How a shared leaf is drawn (#996), kept as the text sizes are: a
    /// setting of the session, kept from one file to the next.
    shared_leaves: SharedLeaves,
    /// The interface language. The case's texts are read in [`Open::reads`].
    language: String,
    revision: u32,
    /// Counts layouts, which change with the language and the text sizes.
    layout: u32,
    open: Option<Open>,
    /// Whether the open proposals are made again after a change of the case
    /// one a call, as the shell asks ([`Core::rebase_next`]), rather than
    /// inside the change (RS6 of `docs/roadmap/responsiveness.md`).
    rebase_in_slices: bool,
    /// The library the page shows, as it last told it, each pattern by its
    /// key: what an agent reads over the link (TP15, #900). Kept from one
    /// file to the next.
    library: Vec<agent::Kept>,
    /// Counts the reviews agents were told of (AU7): a `since` of one is
    /// not read in another.
    told: u32,
    /// How the shell saves, as an agent is told it (`af_agent::saves`,
    /// #1045): files, or the browser's downloads.
    saved_by: &'static str,
}

struct Open {
    session: Session,
    /// The change file held beside the case (WC5, #1489): of the session,
    /// never stored in the case.
    changes: Option<af_changes::ChangeFile>,
    view: View,
    /// The language the case's texts are read in (#1690), one of its two:
    /// the diagram's, and that of every view the page is given. As the case
    /// opens, the one `EditLanguages::start` says; then the one the person
    /// swaps to ([`Core::read_in`]). The interface language is not it: only
    /// an agent's answer reads the case in that ([`Core::answer_gated`]).
    reads: String,
    /// Whether the page has said `reads`: a change of the interface language
    /// then leaves it.
    reads_chosen: bool,
    /// The case's view in the interface language, made when an agent asks
    /// while `reads` is another, and kept until the case or either changes.
    agents_view: Option<View>,
    /// The second language the person chose for this case, for the session
    /// (#1322): never stored in the file. LG4 falls back to it in place of
    /// the interface language.
    second: af_terms::text::SecondChoice,
    /// A GSN Metamodel file, opened read-only (GSN Metamodel files plan,
    /// GF-1, GM4): every edit and Save is refused.
    read_only: bool,
    /// The recovery copy found for a read-only file holds changes to a
    /// case, and its restore was refused (AF-RECOVER-006): no copy of this
    /// file is kept or removed, so it is not written over.
    copy_held: bool,
    /// Laid out on first request, and again after the language or text size
    /// changes, or another package is shown.
    diagram: Option<contract::Diagram>,
    /// Laying the diagram out wanted the Japanese faces (#1124): it is not
    /// laid out again until they come or what it lays out changes, as
    /// `diagram` is laid out again.
    faces_wanted: bool,
    /// The legend's symbols `diagram` draws (#1320, #1683), read as it is
    /// laid out.
    legend_used: Vec<af_layout::legend::Symbol>,
    /// The argument package the diagram is of, or `None` for the whole case
    /// (A5 of the ACP plan).
    package: Option<String>,
    /// The diagram is the architecture view of `package`, a module that
    /// holds modules, or of the whole case (contracts plan CA9), not an
    /// argument view.
    architecture: bool,
    /// A digest of what the file held when it was opened or last saved.
    base: String,
    /// The revision [`Core::write`] last wrote, and a digest of what it gave:
    /// the base once the shell says it is saved.
    written: Option<(u32, String)>,
    /// What libSACM reported reading the file: about the file as read, so
    /// kept until the next open.
    read: Vec<sacm::diagnostic::Diagnostic>,
    /// The problem list, derived once per revision of the document and of
    /// the review.
    problems: Option<contract::Problems>,
    /// What else is made from the document shown, kept until it changes.
    kept: Kept,
    /// What the review's proposals read of the pattern files they hold:
    /// the names of the patterns its proposed uses name (#885), and what
    /// each new pattern proposed says of itself (#1351). Each pattern file
    /// is read once, kept while the review holds it.
    pattern_files: std::cell::RefCell<convert::PatternFiles>,
    /// The review of this case: its findings and proposals, not part of
    /// the file (FI6).
    review: af_review::Review,
    /// The review's kept revision when it was last saved to a report or
    /// opened from one (RR8): it has changes not saved while it is at
    /// another. Opening and closing a proposal unchanged is not one (RT9).
    review_saved: u32,
    /// Whether the review held nothing then: one that holds nothing now,
    /// such as one with a proposal started and not changed (PP11), has
    /// nothing to lose.
    review_saved_empty: bool,
    /// When the case was last saved in this opening, by the shell's clock
    /// (milliseconds since 1970): what an agent is told (#1045).
    case_saved_at: Option<u64>,
    /// A new case or pattern (NC1, W64) not saved yet: it opens saved, so
    /// closing it unchanged asks nothing, but no file holds it, so an agent
    /// is told it is unsaved (#1045). Cleared by its first save.
    no_file: bool,
    /// When the review was last saved to a report in this opening, else
    /// when the report it was opened from was saved (its `savedAt`).
    review_saved_at: Option<u64>,
    /// The proposal open, whose session is `session` while it is: the
    /// case's session waits here (PP3). Every query and edit then answers
    /// for the case as the proposal leaves it; only saving, the recovery
    /// copy and whether the case is saved reach the case.
    proposed: Option<Proposed>,
    /// The problem list in words, as the interface last handed it in for a
    /// search (#1918).
    find_problems: finding::Problems,
    /// What each af-mcp session filed in the review it is doing, by its
    /// session (MF17).
    sessions: agent::Sessions,
    /// The files the case cites by `href`, as the shells handed them in in
    /// this opening (modular-files plan SF2): never kept to the next.
    linked: linked::LinkedFiles,
}

/// What the core makes from the document shown and keeps until it changes
/// (RS11 of `docs/roadmap/responsiveness.md`): made again for every read,
/// the page's reads after each diagram repeated them at one revision.
/// Dropped wherever the view is made again: an edit, an undo, a proposal
/// shown, the language changed.
#[derive(Default)]
struct Kept {
    evidence: std::cell::OnceCell<contract::EvidenceRegister>,
    cse: std::cell::OnceCell<contract::CseRegister>,
    glossary: std::cell::OnceCell<contract::Glossary>,
    term_uses: std::cell::OnceCell<contract::TermUses>,
    /// The texts a search looks through, folded (FN15 of
    /// `docs/architecture/find.md`): of the review and the problems too, and made
    /// again when those change.
    find: std::cell::RefCell<Option<finding::Kept>>,
    /// The problem list's own problems, without the review's: kept while
    /// only the review changes. Dropped too when the CSE register's
    /// problems are turned on or off.
    listed: std::cell::OnceCell<Vec<af_problems::Problem>>,
}

/// What `cell` keeps, or what `make` makes, then kept.
fn kept<T: Clone>(cell: &std::cell::OnceCell<T>, make: impl FnOnce() -> Option<T>) -> Option<T> {
    // As before: made at every read.
    #[cfg(test)]
    if reference::searching() {
        return make();
    }
    if let Some(kept) = cell.get() {
        return Some(kept.clone());
    }
    let made = make()?;
    Some(cell.get_or_init(|| made).clone())
}

/// The proposal open, and the case's session put by while it is.
struct Proposed {
    id: String,
    /// The case, set aside while the proposal is shown; the proposal's own
    /// session while `answering`.
    case: Session,
    /// Whether an agent is being answered: the case is then in
    /// [`Open::session`] and the proposal here (`agent.rs`, `case_in_view`).
    answering: bool,
}

impl Open {
    /// Whether the review has changes not saved to a report (RR8): it is
    /// not at its saved revision, and it holds something that would be
    /// lost, or held something when saved.
    fn review_modified(&self) -> bool {
        self.review.kept_revision() != self.review_saved
            && !(self.review.is_empty() && self.review_saved_empty)
    }

    /// The proposals whose accept is the case's last change, for Undo to
    /// open again with it (#1949): none while a proposal is open, or while
    /// Redo has edits to make again, made after the accept.
    fn undoes_accept(&self) -> Vec<String> {
        let made = self.session.can_undo();
        let accept = matches!(
            self.session.undo_command(),
            Some(af_session::Command::Accept { .. })
        );
        if !accept || self.proposed.is_some() || self.session.can_redo().is_some() {
            return Vec::new();
        }
        self.review
            .proposals()
            .iter()
            .filter(|proposal| {
                matches!(proposal.status, af_review::ProposalStatus::Accepted { revision, .. } if revision == made)
            })
            .map(|proposal| proposal.id.clone())
            .collect()
    }

    /// The case's session, whether or not a proposal is shown, while an
    /// agent is answered too.
    fn case(&self) -> &Session {
        match self.proposed.as_ref() {
            Some(proposed) if !proposed.answering => &proposed.case,
            _ => &self.session,
        }
    }

    /// The case's document and the review, borrowed apart: what the rebase
    /// reads and what it changes (RS6), with no copy of the case.
    /// `in_view`: the case's session is in `session` while a proposal is
    /// open, as an agent's answer puts it (`agent.rs`, `case_in_view`).
    fn case_and_review(
        &mut self,
        in_view: bool,
    ) -> (&sacm::model::Document, &mut af_review::Review) {
        let case = match self.proposed.as_ref() {
            Some(proposed) if !in_view => &proposed.case,
            _ => &self.session,
        };
        (case.document(), &mut self.review)
    }

    fn case_mut(&mut self) -> &mut Session {
        match self.proposed.as_mut() {
            Some(proposed) if !proposed.answering => &mut proposed.case,
            _ => &mut self.session,
        }
    }
}

impl Core {
    /// A core with nothing open, laying text out with `fonts`. `language` is
    /// the interface language, a BCP 47 tag such as `en` or `ja`.
    pub fn new(fonts: Fonts, style: Style, language: &str) -> Self {
        let mut core = Self::without_fonts(style, language);
        core.set_fonts(fonts);
        core
    }

    /// A core with nothing open and no fonts yet. It opens files, counts what
    /// they hold and answers [`Core::element`]; [`Core::diagram`] waits for
    /// [`Core::set_fonts`]. The desktop shell opens a file named on the
    /// command line this way, before its page has loaded the fonts.
    pub fn without_fonts(style: Style, language: &str) -> Self {
        Self {
            engine: None,
            style,
            shared_leaves: SharedLeaves::default(),
            language: language.to_owned(),
            revision: 0,
            layout: 0,
            open: None,
            rebase_in_slices: false,
            library: Vec::new(),
            told: 0,
            saved_by: af_agent::saves::FILE,
        }
    }

    /// How many nodes and edges the open document's view has, or `None`
    /// when nothing is open: what a recent file is listed with.
    pub fn counts(&self) -> Option<(u32, u32)> {
        let view = &self.open.as_ref()?.view;
        Some((count(view.nodes.len()), count(view.edges.len())))
    }

    /// Whether the open case's review has findings or proposals: what a
    /// recovery copy is kept for, besides changes not saved (FI12, PP11),
    /// and what closing asks about.
    pub fn has_findings(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| !open.review.is_empty())
    }

    /// The revision of what is open, or of the last refusal.
    pub fn revision(&self) -> u32 {
        self.revision
    }

    /// Whether a case is open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// AF-EDIT-126 when the file open is read-only (GF-1, GM4): no edit is
    /// made on a GSN Metamodel file.
    fn read_only_refusal(&self) -> Option<EditResult> {
        self.open
            .as_ref()
            .filter(|open| open.read_only)
            .map(|_| refused(gsn_metamodel::EDIT_READ_ONLY))
    }

    /// After an accepted command: the new revision, and the view and diagram
    /// derived again from the document.
    fn changed(&mut self, record: &ChangeRecord, element: Option<String>) -> EditResult {
        self.revision = record.revision;
        self.layout += 1;
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        if let Some(open) = self.open.as_mut() {
            // What the review names is not what this command made with its
            // id (#1782): first, as what it named is to be reserved still.
            if open.proposed.is_none() {
                let session = &open.session;
                let gone = (open.review).given_anew(record.revision, session.document(), &|id| {
                    session.gave_anew(id)
                });
                open.sessions.named_anew(&gone);
            } else if !record.given.is_empty() {
                // Before record adds the replacement to the proposal's own
                // steps. Only proposals built on it see the draft (#1782).
                let session = &open.session;
                open.review.given_in_proposal(
                    record.revision,
                    session.document(),
                    record.given.iter().filter(|id| session.gave_anew(id)),
                );
            }
            // Before the open proposals are made again on the case: a review
            // a recovery copy restored names ids the case may not reserve
            // yet (#1094).
            reserve_named(open);
            if open.proposed.is_some() {
                // The proposal is its commands: an edit, an undo or a redo in
                // it changes them (PP3). Its session holds only those it may.
                let _ = open.review.record(open.session.steps());
            } else if self.rebase_in_slices {
                // The case changed: every open proposal waits to be made
                // again on it, after the change's answer (RS6, AU2).
                open.review.case_changed(open.session.state_before_last());
            } else {
                // The case changed: every open proposal is made again on it,
                // current with its ids now or stale with why (AU2, AU3).
                let _ = open.review.rebase(open.session.document(), &language);
            }
        }
        let marked = self
            .open
            .as_ref()
            .map_or_else(Vec::new, |open| open.review.marks().to_vec());
        self.derive();
        // The marks a challenge open again took (#1854).
        let left = self
            .open
            .as_ref()
            .map_or(&[][..], |open| open.review.marks());
        let unmarked = marked
            .into_iter()
            .filter(|was| {
                !left
                    .iter()
                    .any(|mark| mark.node == was.node && mark.pass == was.pass)
            })
            .map(|mark| contract::Unmarked {
                node: mark.node,
                pass: mark.pass,
                challenge: None,
            })
            .collect();
        // An identifier the user changed in the proposal is the one its
        // renamed element has now (AU3).
        if let Some(open) = self.open.as_mut()
            && open.proposed.is_some()
        {
            open.review.identified(&open.view);
        }
        EditResult::Applied {
            revision: record.revision,
            element,
            created: record.created.clone(),
            changed: record.changed.clone(),
            deleted: record.deleted.clone(),
            unmarked,
            reopened: Vec::new(),
            edit: match record.command {
                af_session::Command::Undo { revision } | af_session::Command::Redo { revision } => {
                    Some(revision)
                }
                _ => None,
            },
        }
    }

    /// Every view of the case shown derived again: after a command, and
    /// when another case is shown.
    fn derive(&mut self) {
        if let Some(open) = self.open.as_mut() {
            open.linked.draw(&open.reads);
            open.view =
                view::view_linked(open.session.document(), &open.reads, &open.linked.linked());
            open.agents_view = None;
            open.diagram = None;
            open.faces_wanted = false;
            open.problems = None;
            open.kept = Kept::default();
            // A package the command took away, as an undo of the add that
            // made it, or one it made a module of modules with no argument
            // (MX21 a): the whole case is shown, or that module's
            // architecture view (CA9). A contract module shown stays (R30),
            // as `show_package` takes it. An architecture view shown stays
            // while its module holds modules; once it holds none, its
            // argument view is shown.
            let document = open.session.document();
            let element = open.package.as_deref().and_then(|id| document.get(id));
            match (open.package.is_some(), element) {
                (false, _) => {}
                (true, None) => {
                    open.package = None;
                    open.architecture = false;
                }
                // A pattern's copy shown stays: its diagram is the
                // pattern's, which no command of the case changes (TP14).
                (true, Some(element))
                    if af_terms::scope::pattern_package_of(document, element)
                        .is_some_and(|holder| holder.id() == element.id()) => {}
                (true, Some(element)) if open.architecture => {
                    if !view::holds_modules(element) {
                        open.architecture = false;
                        if !view::has_argument_view(element) {
                            open.package = None;
                        }
                    }
                }
                (true, Some(element)) => {
                    if view::holds_modules(element) && !view::has_argument_view(element) {
                        open.architecture = true;
                    } else if !view::has_argument_view(element)
                        && !view::is_contract_module(element)
                    {
                        open.package = None;
                    }
                }
            }
            retake(open);
        }
    }
}

#[cfg(test)]
thread_local! {
    /// How many times an accept or a Make again made a proposal's steps to
    /// check W62 (#1366): never for a case with no linked file read.
    static W62_REMADE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// A time a shell gave, as whole milliseconds since 1970, never before it.
fn millis(at: f64) -> u64 {
    at.max(0.0) as u64
}
