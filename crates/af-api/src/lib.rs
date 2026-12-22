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

pub mod agents;
pub mod contract;
pub mod gsn_metamodel;
pub use agent::{
    Context as AgentContext, pattern_file_read as agent_pattern_file,
    pattern_listed as agent_pattern_listed, resource as agent_resource,
};

use af_gsn::commands::{self, Challenged, Target};
use af_gsn::view::{self, View};
use af_gsn::wellformed::{Finding, Rule};
use af_layout::{Engine, Fonts, SharedLeaves, Style};
use af_session::{ChangeRecord, Session};
use sacm::model::AbstractClass;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

pub use af_agent::ChallengeSetting;
use contract::{
    AcpChoice, AcpChoices, AcpGoal, AcpKind, AcpRemoval, AddChoice, AddChoices, ArgumentValue,
    ConfidenceArgument, CseLine, DefeatChoice, DiagnosticCounts, DiagramAt, DiagramAtRef,
    EditResult, ElementDetails, ElementKind, History, LineRemoval, MessageArgument, MoveTarget,
    MoveTargets, OpenResult, Outline, OutlineRelation, OutlineRow, Package, Refusal,
    RelationshipDetails, RelationshipEnd, Removal, RemovalNode, ViewCode, WriteResult,
};
pub use contract::{FoundRecovery, KeepResult, RecoveryCopy};

mod agent;
mod linked;
mod overview;
pub use linked::{href_documents, is_relative as linked_is_relative, linked_path, uri_of};
mod convert;
mod recovery;
#[cfg(test)]
mod reference;
#[cfg(test)]
mod same_answers;
// The bench's generator, which the tests of P3 make cases with, names this
// crate as the examples do.
#[cfg(test)]
extern crate self as af_api;

/// A layout that wants the Japanese faces, not handed in yet (#1124):
/// [`Core::laid_out`] laid nothing out with a face standing in for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FacesWanted;

/// What an open tells the shell as it goes, and asks it (RS8 and RS9 of
/// `docs/roadmap/responsiveness.md`): the core has no thread or clock of its
/// own, so the shell that runs it implements this. The desktop sends each
/// phase to the page and reads the user's Cancel from another thread; the
/// browser's worker sends each phase to the page, and is stopped to cancel.
pub trait OpenWatch {
    /// The open's phase `phase` starts now.
    fn phase(&mut self, phase: contract::OpenPhase);

    /// Whether the user has cancelled the open: read between its phases,
    /// and once more after the last, before it is answered.
    fn cancelled(&mut self) -> bool;
}

/// An open no one watches: told nothing, never cancelled.
pub struct Unwatched;

impl OpenWatch for Unwatched {
    fn phase(&mut self, _: contract::OpenPhase) {}

    fn cancelled(&mut self) -> bool {
        false
    }
}

/// The open document and what is derived from it.
pub struct Core {
    /// The layout engine, once the shell has handed in the fonts.
    engine: Option<Engine>,
    /// The text sizes, kept for an engine that does not exist yet.
    style: Style,
    /// How a shared leaf is drawn (#996), kept as the text sizes are: a
    /// setting of the session, kept from one file to the next.
    shared_leaves: SharedLeaves,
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
    /// When an agent may challenge (CR11 of the challenge round), as the
    /// shell last set it from the page: kept from one file to the next.
    challenges: af_agent::ChallengeSetting,
    /// How the shell saves, as an agent is told it (`af_agent::saves`,
    /// #1045): files, or the browser's downloads.
    saved_by: &'static str,
}

struct Open {
    session: Session,
    view: View,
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
    /// The legend's symbols `diagram` draws (#1320), read as it is laid
    /// out: none in the architecture view, whose symbols the legend does
    /// not list yet.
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
    case: Session,
}

impl Open {
    /// Whether the review has changes not saved to a report (RR8): it is
    /// not at its saved revision, and it holds something that would be
    /// lost, or held something when saved.
    fn review_modified(&self) -> bool {
        self.review.kept_revision() != self.review_saved
            && !(self.review.is_empty() && self.review_saved_empty)
    }

    /// The case's session, whether or not a proposal is shown.
    fn case(&self) -> &Session {
        self.proposed
            .as_ref()
            .map_or(&self.session, |proposed| &proposed.case)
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
            Some(proposed) => &mut proposed.case,
            None => &mut self.session,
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
            challenges: af_agent::ChallengeSetting::default(),
            saved_by: af_agent::saves::FILE,
        }
    }

    /// The shell saves by handing over downloads, as the browser does (S7,
    /// RR7), rather than writing files: what an agent is told in
    /// `save_state` (#1045, option 4).
    pub fn saves_by_download(&mut self, downloads: bool) {
        self.saved_by = if downloads {
            af_agent::saves::DOWNLOAD
        } else {
            af_agent::saves::FILE
        };
    }

    /// Whether the case and the review on disk are what is open, as an
    /// agent is told it (#1045, option 4): the case saved (S3) and the
    /// review saved (RR8), whatever proposal is open, with the times the
    /// shell gave the saves. `None` with nothing open.
    pub fn save_state(&self) -> Option<af_agent::SaveState> {
        self.open.as_ref().map(|open| af_agent::SaveState {
            // A new case is in its saved state (NC1), but on no disk.
            case_unsaved: open.case().is_modified() || open.no_file,
            case_saved_at: open.case_saved_at,
            review_unsaved: open.review_modified(),
            review_saved_at: open.review_saved_at,
            saved_by: self.saved_by.to_owned(),
        })
    }

    /// When an agent may challenge (CR11 of the challenge round), as the
    /// user set it in the Agents (MCP) dialog and the page keeps it (DL14):
    /// with `whenAsked`, the default, an agent's finding with a kind of
    /// doubt is taken only on a node of the active challenge request, and
    /// its proposal with a counter goal or counter evidence never; with
    /// `whileBuilding`, both at any time; with `never`, neither
    /// (AF-MCP-029, AF-MCP-030). A person's are never refused.
    pub fn set_agent_challenges(&mut self, setting: af_agent::ChallengeSetting) {
        self.challenges = setting;
    }

    /// The setting [`Core::set_agent_challenges`] last gave.
    pub fn agent_challenges(&self) -> af_agent::ChallengeSetting {
        self.challenges
    }

    /// The patterns of the library the page shows, for agents to read
    /// (`patterns` and `pattern`; TP15, #900), in place of what it told
    /// before. Each is keyed `source/name@digest`, the start of the SHA-256
    /// of its text, so a key names one text. A source that is not `shipped`,
    /// `picked` or `folder` and its number, and a name that is empty or
    /// holds a folder, leave the pattern out: the page names no place on
    /// disk; so does a text that is no pattern file, read here once.
    pub fn set_pattern_library(&mut self, patterns: Vec<contract::LibraryPattern>) {
        self.library = agent::keyed(patterns, std::mem::take(&mut self.library));
    }

    /// Makes the open proposals again after each change of the case one a
    /// call, as the shell asks for each ([`Core::rebase_next`]), so the
    /// change is answered first (RS6 of `docs/roadmap/responsiveness.md`).
    /// Every open proposal is still made again after every change (AU2);
    /// until it is, it is shown as last judged and being checked, and what
    /// needs it made again makes it first: an accept, Make again, an open,
    /// an agent's answer about it, and the review's report. The shells,
    /// whose pages ask, turn it on; a core with none to ask (af-mcp's own,
    /// the tests) makes them inside the change, as before.
    pub fn rebase_in_slices(&mut self, on: bool) {
        self.rebase_in_slices = on;
        if !on {
            self.settle_proposals();
        }
    }

    /// Makes the next open proposal that waits again on the case as it is
    /// (RS6): one proposal a call. `None` when nothing is open.
    pub fn rebase_next(&mut self) -> Option<contract::Rebasing> {
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        let open = self.open.as_mut()?;
        let before = open.review.revision();
        let waiting = if open.review.waiting() == 0 {
            0
        } else {
            let (case, review) = open.case_and_review(false);
            review.rebase_next(case, &language)
        };
        if open.review.revision() != before {
            open.problems = None;
        }
        Some(contract::Rebasing {
            waiting: u32::try_from(waiting).unwrap_or(u32::MAX),
            review_revision: open.review.revision(),
        })
    }

    /// Makes every open proposal that waits again now (RS6): before the
    /// review is written to a report, whose proposals are current only on
    /// the case they were made against.
    pub fn settle_proposals(&mut self) {
        self.settle(None, false);
    }

    /// Makes proposal `id` again now if it waits, with those built on the
    /// same (RS6).
    pub(crate) fn settle_proposal(&mut self, id: &str) {
        self.settle(Some(id), false);
    }

    /// Makes proposal `id` again now if it waits, with those built on the
    /// same, or every one for `None` (RS6): on the case, in `session`
    /// with a proposal open when `in_view`, as an agent's answer has it.
    /// The problem list, which carries the review's revision, is made
    /// again if that moved.
    pub(crate) fn settle(&mut self, id: Option<&str>, in_view: bool) {
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        let Some(open) = self.open.as_mut() else {
            return;
        };
        if open.review.waiting() == 0 {
            return;
        }
        let before = open.review.revision();
        let (case, review) = open.case_and_review(in_view);
        match id {
            Some(id) => review.settle(id, case, &language),
            None => review.settle_all(case, &language),
        }
        if open.review.revision() != before {
            open.problems = None;
        }
    }

    /// Lays text out with `fonts` from now on. What is open is laid out again.
    pub fn set_fonts(&mut self, fonts: Fonts) {
        let mut engine = Engine::new(fonts, self.style);
        engine.set_shared_leaves(self.shared_leaves);
        self.engine = Some(engine);
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.diagram = None;
            open.faces_wanted = false;
        }
    }

    /// Whether the fonts have been handed in, so a diagram can be laid out.
    pub fn has_fonts(&self) -> bool {
        self.engine.is_some()
    }

    /// Adds the two Japanese faces to the fonts handed in without them
    /// (#1124): the web application fetches them once a text needs them,
    /// which a diagram asked for says ([`Core::laid_out`]). Nothing laid out
    /// before changes, so nothing is laid out again: a diagram is never
    /// kept that wanted them.
    ///
    /// # Errors
    ///
    /// A [`FontError`](af_layout::FontError) naming the first file the
    /// shaper cannot read; [`af_layout::FaceName::JapaneseRegular`] when no
    /// fonts have been handed in at all.
    pub fn add_japanese(
        &mut self,
        regular: Vec<u8>,
        semibold: Vec<u8>,
    ) -> Result<(), af_layout::FontError> {
        let Some(engine) = self.engine.as_mut() else {
            return Err(af_layout::FontError {
                face: af_layout::FaceName::JapaneseRegular,
            });
        };
        engine.add_japanese(regular, semibold)?;
        if let Some(open) = self.open.as_mut() {
            open.faces_wanted = false;
        }
        Ok(())
    }

    /// How many layouts the engine has run ([`af_layout::Engine::layouts`]):
    /// what a test counts to see that a diagram known to want faces is not
    /// laid out again (#1124).
    #[doc(hidden)]
    pub fn layouts_run(&self) -> u64 {
        self.engine.as_ref().map_or(0, Engine::layouts)
    }

    /// Whether `face` has been handed in.
    pub fn has_face(&self, face: af_layout::FaceName) -> bool {
        self.engine
            .as_ref()
            .is_some_and(|engine| engine.fonts().has(face))
    }

    /// The answer to a file a shell found larger than [`case_bytes_max`]
    /// before or while reading it, `length` bytes as far as it knows
    /// (SD14): refused as libSACM refuses an input over its size limit
    /// (SACM-SEC-003), and nothing open after it, as after any refused file.
    pub fn open_too_large(&mut self, length: u64) -> OpenResult {
        self.revision += 1;
        self.layout += 1;
        self.close();
        OpenResult::Refused(too_large(length))
    }

    /// Reads `bytes` as SACM 2.3 XMI by a strict read (plan decision D8).
    /// A refused file leaves nothing open. The problem list is not made: it
    /// is made when it is first asked for (RS7 of
    /// `docs/roadmap/responsiveness.md`), and the diagram is laid out when
    /// it is.
    pub fn open(&mut self, bytes: &[u8]) -> OpenResult {
        self.open_phases(bytes, &mut Unwatched, false)
    }

    /// [`Core::open`] in its phases (RS9), each told to `watch` as it
    /// starts: reading the file, checking the case, and, once the fonts
    /// are in, laying out the diagram, which [`Core::diagram`] then gives.
    /// Between the phases, and after the last, the core asks `watch`
    /// whether the user cancelled (RS8): a cancelled open is refused with
    /// [`contract::OPEN_CANCELLED`] and leaves nothing open, as a refused
    /// file does.
    pub fn open_watched(&mut self, bytes: &[u8], watch: &mut dyn OpenWatch) -> OpenResult {
        self.open_phases(bytes, watch, true)
    }

    /// The open, its diagram laid out as its last phase when `lay_out`.
    fn open_phases(
        &mut self,
        bytes: &[u8],
        watch: &mut dyn OpenWatch,
        lay_out: bool,
    ) -> OpenResult {
        self.revision += 1;
        self.layout += 1;
        // The last document's measurements go, whether or not this one opens.
        if let Some(engine) = self.engine.as_mut() {
            engine.clear_cache();
        }
        watch.phase(contract::OpenPhase::Reading);
        // A GSN Metamodel file is read tolerantly with the GSN classes
        // declared, and opened read-only (GF-1, GM2, GM4); any other file
        // strictly (D8). One with a line that cannot be turned round is
        // refused, saying which and why (#1027).
        let gsn = match gsn_metamodel::read(bytes) {
            Ok(gsn) => gsn,
            Err(not_turned) => {
                self.open = None;
                let text = |name: &str, value: String| MessageArgument {
                    name: name.to_owned(),
                    value: ArgumentValue::Text(value),
                    language: None,
                };
                return OpenResult::Refused(Refusal {
                    code: gsn_metamodel::LINE_NOT_TURNED.to_owned(),
                    template: String::new(),
                    arguments: vec![
                        text("relationship", not_turned.relationship),
                        text("code", not_turned.code),
                    ],
                    line: None,
                    column: None,
                });
            }
        };
        let (document, read, read_only) = if let Some(gsn) = gsn {
            (gsn.document, gsn.diagnostics, true)
        } else {
            let output = match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
                Ok(output) => output,
                Err(error) => {
                    self.open = None;
                    let location = error.location();
                    return OpenResult::Refused(Refusal {
                        code: error.code().as_str().to_owned(),
                        template: error.template().to_owned(),
                        arguments: error.arguments().iter().filter_map(argument).collect(),
                        line: location.map(|location| location.line()),
                        column: location.map(|location| location.column()),
                    });
                }
            };
            let read = output.diagnostics().to_vec();
            (output.into_document(), read, false)
        };
        if watch.cancelled() {
            return self.cancelled();
        }
        watch.phase(contract::OpenPhase::Checking);
        let view = view::view(&document, &self.language);
        if watch.cancelled() {
            return self.cancelled();
        }
        // The problem list is made when it is first asked for, after the
        // diagram (RS7): `problems` then keeps it until the document changes.
        let review = af_review::Review::new();
        let result = OpenResult::Opened {
            pattern: af_gsn::pattern::pattern(&document, &self.language).map(|file| {
                Box::new(convert::pattern_file(
                    file,
                    &document,
                    &view,
                    &self.language,
                ))
            }),
            revision: self.revision,
            read_only: read_only.then(|| gsn_metamodel::READ_ONLY.to_owned()),
            nodes: count(view.nodes.len()),
            edges: count(view.edges.len()),
            // A placeholder (R16) is the editor's own mark, not something
            // the file says that the diagram leaves out.
            view_codes: count(
                view.findings.len()
                    + view
                        .unplaced
                        .iter()
                        .filter(|item| {
                            !matches!(
                                item.code,
                                view::Code::Placeholder | view::Code::AcpDescription
                            )
                        })
                        .count(),
            ),
        };
        self.open = Some(Open {
            session: Session::new(document, self.revision),
            view,
            second: af_terms::text::SecondChoice::Unchosen,
            read_only,
            copy_held: false,
            diagram: None,
            faces_wanted: false,
            legend_used: Vec::new(),
            package: None,
            architecture: false,
            base: recovery::digest(bytes),
            written: None,
            read,
            problems: None,
            kept: Kept::default(),
            pattern_files: std::cell::RefCell::default(),
            review_saved: review.kept_revision(),
            review_saved_empty: review.is_empty(),
            case_saved_at: None,
            review_saved_at: None,
            no_file: false,
            review,
            proposed: None,
            sessions: agent::Sessions::default(),
            linked: linked::LinkedFiles::default(),
        });
        if lay_out && self.engine.is_some() {
            watch.phase(contract::OpenPhase::LayingOut);
            let _ = self.diagram_ref();
        }
        if watch.cancelled() {
            return self.cancelled();
        }
        result
    }

    /// The answer to an open the user cancelled (RS8): nothing is open, as
    /// after a refused file.
    fn cancelled(&mut self) -> OpenResult {
        self.close();
        OpenResult::Refused(Refusal {
            code: contract::OPEN_CANCELLED.to_owned(),
            template: String::new(),
            arguments: Vec::new(),
            line: None,
            column: None,
        })
    }

    /// Opens a new case (W51): an `AssuranceCasePackage` named `case_name`
    /// holding an `ArgumentPackage` named `package_name`, with one
    /// top-level Goal, G1, that says nothing yet. The names are the
    /// interface's words. The document is written by the checked write (S1)
    /// and opened from those bytes as a file is, so what is open is what a
    /// save of it writes, and it opens saved: nothing is lost until it is
    /// changed. Where it is saved is the shell's: it has no file yet.
    /// Refused with `AF-NEW-001`, and nothing open, if it could not be made;
    /// its argument `cause` is the code of why: the edit's (AF-EDIT-045 for
    /// a name a file cannot hold) or the write's (AF-SAVE-002, 003).
    pub fn new_case(&mut self, case_name: &str, package_name: &str) -> OpenResult {
        self.open_made(commands::new_case(case_name, package_name))
    }

    /// Opens a new pattern (W64; pattern templates plan, TP2, TP3): a new
    /// case as `new_case` makes it, its root package named `pattern_name`
    /// and abstract, with `identifier` and `version` as its tagged values
    /// (a blank one not written). It opens in the pattern editor, as any
    /// pattern file does. Refused with `AF-NEW-001` as `new_case` is.
    pub fn new_pattern(
        &mut self,
        pattern_name: &str,
        package_name: &str,
        identifier: &str,
        version: &str,
    ) -> OpenResult {
        let named = commands::PatternNamed {
            identifier,
            version,
        };
        let made = commands::new_pattern(pattern_name, package_name, named);
        self.open_made(made)
    }

    /// What `new_case` and `new_pattern` made, written by the checked write
    /// and opened from those bytes, or refused with `AF-NEW-001`.
    fn open_made(&mut self, made: Result<commands::NewCase, commands::AddError>) -> OpenResult {
        let xmi = match made {
            Ok(made) => checked_xmi(&made.document),
            Err(commands::AddError::Edit(error)) => Err(edit_code(&error)),
            Err(commands::AddError::Refused(refusal)) => Err(refusal.code()),
        };
        match xmi {
            Ok(xmi) => {
                let opened = self.open(xmi.as_bytes());
                // No file holds it until it is saved (NC3).
                if let Some(open) = self.open.as_mut() {
                    open.no_file = true;
                }
                opened
            }
            Err(cause) => {
                self.close();
                self.revision += 1;
                self.layout += 1;
                OpenResult::Refused(Refusal {
                    code: NEW_CASE_NOT_MADE.to_owned(),
                    template: String::new(),
                    arguments: vec![MessageArgument {
                        name: "cause".to_owned(),
                        value: ArgumentValue::Text(cause.to_owned()),
                        language: None,
                    }],
                    line: None,
                    column: None,
                })
            }
        }
    }

    /// The file text of the new pattern the accepted proposal `id` holds
    /// (TP18 b; T8), which [`Core::open_proposed_pattern`] opens: `None`
    /// for no such proposal, or one not an accepted new pattern.
    pub fn accepted_pattern(&self, id: &str) -> Option<String> {
        self.open
            .as_ref()
            .and_then(|open| open.review.proposal(id))
            .filter(|proposal| {
                matches!(proposal.status, af_review::ProposalStatus::Accepted { .. })
            })
            .and_then(|proposal| proposal.pattern.clone())
    }

    /// Opens the new pattern the accepted proposal `id` holds (TP18 b;
    /// pattern templates plan, T8): its file text read as a file is opened,
    /// in place of the case open, with no file. Its changes are not saved:
    /// closing it, or opening another, asks first, and the shell's Save is
    /// Save As…, where the user chooses where it goes. Refused with
    /// `AF-REVIEW-041`, the case left open, for no such proposal or one not
    /// an accepted new pattern; with `AF-EDIT-094`, nothing open after, as a
    /// refused file leaves it, for a text that is no pattern file.
    pub fn open_proposed_pattern(&mut self, id: &str) -> OpenResult {
        let refusal = |code: &str| {
            OpenResult::Refused(Refusal {
                code: code.to_owned(),
                template: String::new(),
                arguments: vec![MessageArgument {
                    name: "proposal".to_owned(),
                    value: ArgumentValue::Text(id.to_owned()),
                    language: None,
                }],
                line: None,
                column: None,
            })
        };
        let Some(text) = self.accepted_pattern(id) else {
            return refusal(af_review::PROPOSAL_PATTERN);
        };
        let opened = self.open(text.as_bytes());
        if !matches!(
            opened,
            OpenResult::Opened {
                pattern: Some(_),
                ..
            }
        ) {
            self.close();
            return refusal(commands::Refusal::NotAPattern.code());
        }
        if let Some(open) = self.open.as_mut() {
            open.session.mark_unsaved();
        }
        opened
    }

    /// Accepts the new pattern proposal `id` (TP18 b; T8): it is recorded
    /// accepted, the case unchanged, and with `resolve`, the finding it
    /// answers resolved by `by` with that note. The interface then opens
    /// it with [`Core::open_proposed_pattern`], once the user has answered
    /// for the case open. `AF-REVIEW-041` for a proposal of commands, which
    /// [`Core::accept_proposal`] takes, and `AF-EDIT-094` for a text that is
    /// no pattern file.
    pub fn accept_pattern_proposal(
        &mut self,
        id: &str,
        resolve: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let readable = self
            .open
            .as_ref()
            .and_then(|open| open.review.proposal(id))
            .and_then(|proposal| proposal.pattern.as_deref())
            .is_none_or(|text| {
                use sacm::xmi::{self, Mode, ReadOptions};
                xmi::read(
                    text.as_bytes(),
                    &ReadOptions::default().with_mode(Mode::Strict),
                )
                .is_ok_and(|read| af_gsn::pattern::is_pattern(read.document()))
            });
        if !readable {
            return contract::ReviewResult::Refused {
                code: commands::Refusal::NotAPattern.code().to_owned(),
                arguments: vec![id.to_owned()],
            };
        }
        self.reviewed(|review, _| {
            review
                .accept_pattern(id, resolve, by, at)
                .map(|_| Some(id.to_owned()))
        })
    }

    /// Whether the open document is a pattern file (TP2): the pattern
    /// editor's commands are taken there (TP19).
    pub fn is_pattern(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| af_gsn::pattern::is_pattern(open.session.document()))
    }

    /// Closes what is open, as a refused file does: nothing is open after.
    pub fn close(&mut self) {
        self.open = None;
        if let Some(engine) = self.engine.as_mut() {
            engine.clear_cache();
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

    /// The diagram of the open document, or `None` when nothing is open or
    /// the fonts have not been handed in.
    pub fn diagram(&mut self) -> Option<DiagramAt> {
        self.diagram_ref().map(|at| DiagramAt {
            revision: at.revision,
            layout: at.layout,
            package: at.package.map(str::to_owned),
            architecture: at.architecture,
            diagram: at.diagram.clone(),
        })
    }

    /// The diagram of the open document, borrowed: what a shell serializes
    /// without copying it first. `None` too while it wants faces not handed
    /// in ([`Core::laid_out`]).
    pub fn diagram_ref(&mut self) -> Option<DiagramAtRef<'_>> {
        self.laid_out().ok().flatten()
    }

    /// [`Core::diagram_ref`], or [`FacesWanted`] when a text of it needs
    /// the Japanese faces and they have not been handed in (#1124): the
    /// shell hands them in ([`Core::add_japanese`]) and asks again. Nothing
    /// is laid out with a face standing in for one not there, so no node
    /// drawn changes size once the faces come.
    ///
    /// # Errors
    ///
    /// [`FacesWanted`], and nothing laid out is kept.
    pub fn laid_out(&mut self) -> Result<Option<DiagramAtRef<'_>>, FacesWanted> {
        let (Some(open), Some(engine)) = (self.open.as_mut(), self.engine.as_mut()) else {
            return Ok(None);
        };
        let language = &self.language;
        // Known to want them: not laid out again to learn it (#1124).
        if open.diagram.is_none() && open.faces_wanted {
            return Err(FacesWanted);
        }
        if open.diagram.is_none() {
            let laid = if open.architecture {
                // CA9: derived as it is drawn, and nothing of it kept in
                // the document.
                let architecture = af_gsn::architecture::architecture(
                    open.session.document(),
                    &open.view,
                    open.package.as_deref(),
                    language,
                )
                .unwrap_or_default();
                engine.layout_architecture(&architecture)
            } else {
                let document = open.session.document();
                // A pattern package of the case shows the pattern's view (TP14).
                let shown = open
                    .package
                    .as_deref()
                    .and_then(|package| shown_view(document, &open.view, package, language));
                let view = shown.as_ref().unwrap_or(&open.view);
                let mut laid = engine.layout(view);
                if !engine.wants_faces() {
                    mark_terms(engine, open.session.document(), view, language, &mut laid);
                    mark_links(engine, view, &mut laid);
                }
                laid
            };
            if engine.wants_faces() {
                open.faces_wanted = true;
                return Err(FacesWanted);
            }
            open.legend_used = if open.architecture {
                Vec::new()
            } else {
                af_layout::legend::used(&laid)
            };
            open.diagram = Some(convert::diagram(&laid));
        }
        let Some(diagram) = open.diagram.as_ref() else {
            return Ok(None);
        };
        Ok(Some(DiagramAtRef {
            revision: self.revision,
            layout: self.layout,
            package: open.package.as_deref(),
            architecture: open.architecture,
            diagram,
        }))
    }

    /// The legend of GSN's symbols (#1320): a small diagram for each, by
    /// its code, which the frontend words and draws as it draws the
    /// diagram; and the symbols the diagram shown draws, its "In this
    /// case", none while nothing is open. `None` before the fonts are
    /// handed in.
    pub fn legend(&mut self) -> Option<contract::Legend> {
        // The diagram shown, laid out if it is not, says what it draws.
        let _ = self.laid_out();
        let used = self
            .open
            .as_ref()
            .filter(|open| open.diagram.is_some())
            .map(|open| {
                open.legend_used
                    .iter()
                    .copied()
                    .map(convert::legend_symbol)
                    .collect()
            })
            .unwrap_or_default();
        let engine = self.engine.as_ref()?;
        let entries = engine
            .legend()
            .iter()
            .map(|piece| contract::LegendEntry {
                symbol: convert::legend_symbol(piece.symbol),
                group: convert::legend_group(piece.symbol.group()),
                diagram: convert::diagram(&piece.diagram),
            })
            .collect();
        Some(contract::Legend { entries, used })
    }

    /// Shows the argument package with SACM id `package` as the diagram, or
    /// the contract module (R30; contracts plan CA5), or the pattern
    /// package of the case, whose diagram is the pattern's and read only
    /// (TP14), or the whole case when `None` (A5 of the ACP plan); a module of modules with no
    /// argument, which has no argument view, shows its architecture view
    /// (MX21, CA9), as a module reference naming it opens it. Answers
    /// whether it is shown: `false` when nothing is open or `package` is
    /// neither an argument package nor a contract module the view draws,
    /// and the diagram is then as it was. Another package than the one
    /// shown is a new layout of the same revision.
    pub fn show_package(&mut self, package: Option<&str>) -> bool {
        let Some(open) = self.open.as_ref() else {
            return false;
        };
        if let Some(id) = package {
            let Some(element) = open.session.document().get(id) else {
                return false;
            };
            // TP14: a pattern package of the case shows the pattern's
            // diagram, read only.
            if view::pattern_view(open.session.document(), id, &self.language).is_some() {
                return self.show_view(package, false);
            }
            if view::holds_modules(element) && !view::has_argument_view(element) {
                return self.show_architecture(Some(id));
            }
            if !view::has_argument_view(element) && !view::is_contract_module(element) {
                return false;
            }
        }
        self.show_view(package, false)
    }

    /// Shows the architecture view (contracts plan CA9) of the module of
    /// modules with SACM id `of` (MX21: an argument package that holds
    /// modules, mixed or not), or of the whole case when `None`: its
    /// modules and contract modules and the module relationships between
    /// them (CA10, CA11), derived and laid out at each request. Answers
    /// whether it is shown: `false` when nothing is open or `of` holds no
    /// modules, and the diagram is then as it was. An assurance case
    /// package's view, which [`Package::architecture`] marks, is the whole
    /// case's.
    pub fn show_architecture(&mut self, of: Option<&str>) -> bool {
        let Some(open) = self.open.as_ref() else {
            return false;
        };
        let mut of = of;
        if let Some(id) = of {
            let document = open.session.document();
            if !af_gsn::architecture::has_view(document, id) {
                return false;
            }
            if !document.get(id).is_some_and(view::holds_modules) {
                of = None;
            }
        }
        self.show_view(of, true)
    }

    /// Shows `package`'s argument view, or its architecture view.
    fn show_view(&mut self, package: Option<&str>, architecture: bool) -> bool {
        let Some(open) = self.open.as_mut() else {
            return false;
        };
        if open.package.as_deref() != package || open.architecture != architecture {
            open.package = package.map(str::to_owned);
            open.architecture = architecture;
            open.diagram = None;
            open.faces_wanted = false;
            self.layout += 1;
        }
        true
    }

    /// What the details panel shows for the node with SACM id `id`: a node
    /// of the case's view, or of a pattern's copy, read from the pattern's
    /// view and read only (TP14), every edit of it refused with
    /// `AF-EDIT-103` and no review offered.
    pub fn element(&self, id: &str) -> Option<ElementDetails> {
        let mut details = self.element_details(id)?;
        // GF-1 (GM5): a GSN Metamodel file is opened read only, so every
        // edit of every element is refused with AF-EDIT-126, as each
        // command is.
        if self.open.as_ref().is_some_and(|open| open.read_only) {
            let code = || Some(gsn_metamodel::EDIT_READ_ONLY.to_owned());
            details.undeveloped_refusal = code();
            details.uninstantiated_refusal = code();
            details.multiplicity_label_refusal = code();
            details.choice_refusal = code();
            details.choice_removal_refusal = code();
            details.choice_label_refusal = code();
            details.participant_refusal = code();
            details.descriptions_refusal = code();
            details.edit_refusal = code();
            details.term_context_refusal = code();
            details.supported_by_contract_refusal = code();
            details.public_refusal = code();
        }
        Some(details)
    }

    fn element_details(&self, id: &str) -> Option<ElementDetails> {
        let open = self.open.as_ref()?;
        let copy_view = copy_view(open.session.document(), id, &self.language);
        let read_only = copy_view.is_some();
        let view = copy_view.as_ref().unwrap_or(&open.view);
        // What refuses each edit: for a node of the copy, that it is the
        // copy's (AF-EDIT-103), whatever else would.
        let refused = |refusal: Option<commands::Refusal>| {
            if read_only {
                Some(commands::Refusal::InPatternPackage)
            } else {
                refusal
            }
        };
        // A node, or a confidence Claim an ACP shows (R17).
        let described = view.descriptions.iter().find(|node| node.id == id);
        let node = view.nodes.iter().find(|node| node.id == id).or(described)?;
        // The ball on the line into it (R18).
        let ball = view
            .edges
            .iter()
            .find_map(|edge| edge.multiplicity.as_ref().filter(|_| edge.to == id));
        // W67: why its public mark cannot be changed. An ACP's description
        // is no node, so not published.
        let public_refusal = refused(if described.is_some() {
            Some(commands::Refusal::NotANode)
        } else {
            commands::public_change(open.session.document(), view, id, !node.public).err()
        });
        // A11: the ACPs whose confidence argument it is part of, labelled
        // as the whole case draws them.
        let confidence_for = view
            .confidence
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| {
                entry
                    .acps
                    .iter()
                    .filter_map(|(relationship, claim)| {
                        view.acps
                            .iter()
                            .find(|acp| &acp.relationship == relationship && &acp.claim == claim)
                            .map(|acp| acp.label.clone())
                    })
                    .collect()
            })
            .unwrap_or_default();
        let texts_of = node.away.as_ref().map_or(id, |away| away.cites.as_str());
        Some(ElementDetails {
            package: view::argument_package_of(open.session.document(), id),
            acp_description: described.is_some(),
            confidence_for,
            id: node.id.clone(),
            kind: convert::node_kind(node.kind),
            undeveloped: node.undeveloped,
            undeveloped_refusal: refused(
                commands::undeveloped_change(open.session.document(), view, id, !node.undeveloped)
                    .err(),
            )
            .map(|refusal| refusal.code().to_owned()),
            supported_by_contract: node.supported_by_contract,
            supported_by_contract_refusal: refused(if described.is_some() {
                Some(commands::Refusal::NotANode)
            } else {
                commands::supported_by_contract_change(
                    open.session.document(),
                    view,
                    id,
                    !node.supported_by_contract,
                )
                .err()
            })
            .map(|refusal| refusal.code().to_owned()),
            uninstantiated: node.uninstantiated,
            // W91, decision 3 of #1188: a choice's mark is its ball's; its
            // own menu never offers it, which the command allows only as
            // AF-GSN-012's repair of a ball on a choice not marked.
            uninstantiated_refusal: refused(if node.kind == view::NodeKind::Choice {
                Some(commands::Refusal::AtChoice)
            } else {
                commands::uninstantiated_change(
                    open.session.document(),
                    view,
                    id,
                    !node.uninstantiated,
                )
                .err()
            })
            .map(|refusal| refusal.code().to_owned()),
            multiplicity: ball.map(|ball| convert::multiplicity_kind(ball.kind)),
            multiplicity_label: ball.and_then(|ball| ball.label.clone()),
            multiplicity_label_refusal: refused(
                commands::label_settable(open.session.document(), view, id).err(),
            )
            .map(|refusal| refusal.code().to_owned()),
            choice_refusal: refused(if described.is_some() {
                Some(commands::Refusal::NotANode)
            } else {
                commands::choice_addable(open.session.document(), view, id).err()
            })
            .map(|refusal| refusal.code().to_owned()),
            choice_removal_refusal: (node.kind == view::NodeKind::Choice)
                .then(|| {
                    refused(commands::choice_removable(open.session.document(), view, id).err())
                })
                .flatten()
                .map(|refusal| refusal.code().to_owned()),
            choice_bound: (node.kind == view::NodeKind::Choice)
                .then(|| {
                    let element = open.session.document().get(id)?;
                    let values = view::choice_label_values(element);
                    view::choice_label_bound(values.iter().map(String::as_str))
                })
                .flatten(),
            choice_label_refusal: (node.kind == view::NodeKind::Choice)
                .then(|| {
                    refused(
                        (!af_gsn::pattern::is_pattern(open.session.document()))
                            .then_some(commands::Refusal::PatternOnly),
                    )
                })
                .flatten()
                .map(|refusal| refusal.code().to_owned()),
            participant: af_gsn::pattern::participant(open.session.document(), id, &self.language),
            instance: af_gsn::pattern::instance_of(open.session.document(), id, &self.language)
                .map(|instance| contract::ElementInstance {
                    package: instance.package,
                    name: instance.name,
                    identifier: instance.identifier,
                    version: instance.version,
                    element: instance.element,
                    element_identifier: instance.element_identifier,
                }),
            participant_refusal: refused(if described.is_some() {
                Some(commands::Refusal::NotANode)
            } else if node.kind == view::NodeKind::Choice {
                // A choice takes its label alone (W84).
                Some(commands::Refusal::AtChoice)
            } else {
                commands::description_refusal(open.session.document())
            })
            .map(|refusal| refusal.code().to_owned()),
            edit_refusal: refused(None).map(|refusal| refusal.code().to_owned()),
            supported: view
                .edges
                .iter()
                .any(|edge| edge.kind == view::EdgeKind::SupportedBy && edge.from == id),
            identifier: node.identifier.clone(),
            name: node
                .name
                .clone()
                .filter(|_| !node.term.as_ref().is_some_and(|term| term.name)),
            statement: node
                .statement
                .clone()
                .filter(|_| !node.term.as_ref().is_some_and(|term| term.statement)),
            // An away element's texts are the cited element's (W62).
            name_language: convert::name_language(open.session.document().get(texts_of)),
            statement_texts: convert::lang_text(
                open.session.document(),
                &commands::text_values(
                    open.session.document(),
                    texts_of,
                    commands::TextField::Statement,
                ),
                &self.language,
            ),
            // An away element's are the cited element's (W62), shown read
            // only (#1364).
            further_descriptions: commands::further_descriptions(open.session.document(), texts_of)
                .iter()
                .map(|values| convert::lang_text(open.session.document(), values, &self.language))
                .collect(),
            further_description_keys: commands::further_description_ids(
                open.session.document(),
                texts_of,
            ),
            descriptions_refusal: refused(commands::descriptions_refusal(
                open.session.document(),
                view,
                id,
            ))
            .map(|refusal| refusal.code().to_owned()),
            participant_texts: convert::lang_text(
                open.session.document(),
                &commands::text_values(
                    open.session.document(),
                    id,
                    commands::TextField::Participant,
                ),
                &self.language,
            ),
            multiplicity_label_texts: convert::lang_text(
                open.session.document(),
                &commands::text_values(
                    open.session.document(),
                    id,
                    commands::TextField::MultiplicityLabel,
                ),
                &self.language,
            ),
            codes: codes(view, id),
            term: node.term.as_ref().and_then(|of| {
                let document = open.session.document();
                let term = af_terms::term(document, document.get(&of.term)?, &self.language)?;
                Some(contract::ElementTerm {
                    definition_texts: convert::lang_text(
                        document,
                        &convert::description_values(document.get(&of.term)),
                        &self.language,
                    ),
                    name: term.label().to_owned(),
                    // Its label is its name's, or, with none, its text's,
                    // which is in no language (L8, #1307).
                    name_language: if term
                        .name
                        .as_deref()
                        .is_none_or(|name| name.trim().is_empty())
                    {
                        Some(af_terms::text::NO_LANGUAGE.to_owned())
                    } else {
                        convert::name_language(document.get(&term.id))
                    },
                    id: term.id,
                    definition: term.definition,
                })
            }),
            term_context_refusal: refused(commands::term_context_refusal(
                open.session.document(),
                view,
                id,
            ))
            .map(|refusal| refusal.code().to_owned()),
            term_contexts: commands::term_contexts(view, id)
                .into_iter()
                .filter_map(|context| {
                    Some(contract::TermContextOf {
                        term: context.term.as_ref()?.term.clone(),
                        context: context.id.clone(),
                        identifier: context.identifier.clone(),
                    })
                })
                .collect(),
            // A node of the view (not an ACP's description): its role, and
            // the profile the catalogue gives it (SG3, SG5). A node of a
            // pattern's copy is not reviewed: the copy is read only (TP14).
            sccg: view
                .nodes
                .iter()
                .filter(|_| !read_only)
                .find(|drawn| drawn.id == id)
                .and_then(|drawn| af_sccg::role(view, drawn))
                .map(|role| contract::ElementSccg {
                    role: role.as_str().to_owned(),
                    profile: af_sccg::built_in()
                        .ok()
                        .and_then(|catalogue| af_sccg::profile_of(catalogue, role))
                        .map(|profile| profile.id.clone()),
                }),
            away: node.away.as_ref().map(|away| contract::ElementAway {
                cites: away.cites.clone(),
                module: away.module_name.clone(),
                package: away.package.clone(),
                file: away.file.clone(),
            }),
            reference: node
                .reference
                .as_ref()
                .map(|reference| contract::ElementReference {
                    names: reference.names.clone(),
                    identifier: reference.identifier.clone(),
                    opens: reference.opens,
                }),
            public: node.public,
            public_refusal: public_refusal.map(|refusal| refusal.code().to_owned()),
            public_cited_by: if public_refusal == Some(commands::Refusal::PublicCitedByAway) {
                citers(
                    open.session.document(),
                    view,
                    &commands::public_citers(open.session.document(), view, id),
                )
            } else {
                Vec::new()
            },
            // MX16: what changing the mark does to its module, worked out
            // only when it can change.
            public_narrowing: if public_refusal.is_some() || node.public {
                None
            } else {
                let document = open.session.document();
                commands::public_narrowing(document, view, id).map(|narrowing| {
                    contract::PublicNarrowing {
                        module: view::module_identifier(document, &narrowing.package)
                            .unwrap_or(narrowing.package),
                        affected: citers(document, view, &narrowing.affected),
                    }
                })
            },
            public_widening: if public_refusal.is_some() || !node.public {
                None
            } else {
                // The element's own module, whose interface goes when an
                // outer module's promotion goes too.
                let document = open.session.document();
                let own = view::argument_package_of(document, id);
                let modules: Vec<String> = commands::public_widening(document, view, id)
                    .iter()
                    .filter_map(|interface| document.get(interface.as_str())?.implements())
                    .map(|package| package.as_str().to_owned())
                    .collect();
                modules
                    .iter()
                    .find(|package| Some(*package) == own.as_ref())
                    .or_else(|| modules.first())
                    .map(|package| {
                        view::module_identifier(document, package)
                            .unwrap_or_else(|| package.clone())
                    })
            },
        })
    }

    /// What the details panel shows for the relationship with SACM id `id`,
    /// or `None` when the diagram draws no edge for it.
    pub fn relationship(&self, id: &str) -> Option<RelationshipDetails> {
        let open = self.open.as_ref()?;
        // A line of a pattern's copy is drawn in the pattern's view (TP14).
        let copy_view = copy_view(open.session.document(), id, &self.language);
        let view = copy_view.as_ref().unwrap_or(&open.view);
        let edge = view.edges.iter().find(|edge| edge.relationship == id)?;
        let document = open.session.document();
        let element = document
            .elements()
            .find(|element| element.id().as_str() == id)?;
        // #940: shown in its properties, where it is cleared (W89).
        let declared = commands::line_declaration(document, id);
        let end = |id: &str| {
            let node = view.nodes.iter().find(|node| node.id == id);
            RelationshipEnd {
                id: id.to_owned(),
                identifier: node.map(view::Node::shown_identifier),
                node: node.map(|node| convert::node_kind(node.kind)),
                relationship: view.edges.iter().any(|edge| edge.relationship == id),
            }
        };
        // A source named twice is one end, as it is one edge.
        let mut sources: Vec<RelationshipEnd> = Vec::new();
        for source in element.sources() {
            if !sources.iter().any(|known| known.id == source.as_str()) {
                sources.push(end(source.as_str()));
            }
        }
        let mut target = element.target().map(|target| end(target.as_str()));
        let mut other_targets = Vec::new();
        // GF-1: a GSN Metamodel line left as read runs from the conclusion
        // to the premise, so its ends are told the other way round: each
        // source a conclusion, told as a target, and the target the premise.
        if af_gsn::metamodel::in_gsn_direction(document, element) {
            let premise = target.take();
            let mut conclusions = std::mem::take(&mut sources).into_iter();
            target = conclusions.next();
            other_targets = conclusions.collect();
            sources.extend(premise);
        }
        Some(RelationshipDetails {
            id: id.to_owned(),
            class: element.kind().name().to_owned(),
            kind: convert::edge_kind(edge.kind),
            name: element
                .name()
                .and_then(|name| name.content())
                .map(str::to_owned),
            target,
            other_targets,
            sources,
            reasoning: element.reasoning().map(|reasoning| end(reasoning.as_str())),
            codes: codes(view, id),
            declaration: declared.and_then(|(declared, _)| convert::declaration(declared)),
            replaced: declared
                .and_then(|(_, replaced)| replaced)
                .and_then(convert::declaration),
            is_abstract: element.is_abstract(),
            cited: element.is_citation(),
            description: element
                .descriptions()
                .next()
                .and_then(|description| description.content())
                .and_then(|content| {
                    af_terms::text::in_language(document, content.values(), &self.language)
                })
                .map(str::to_owned),
            // Cleared on the case's view: a line of a pattern's copy is not;
            // nor any line of a file open read-only (GF-1).
            clear_refusal: if open.read_only {
                Some(gsn_metamodel::EDIT_READ_ONLY.to_owned())
            } else {
                commands::declaration_change(document, &open.view, id)
                    .err()
                    .map(|refusal| refusal.code().to_owned())
            },
        })
    }

    /// The argument as a tree, for the Argument Navigator: the tree the
    /// diagram is laid out from, so the two agree. `None` when nothing is
    /// open. It needs no fonts.
    pub fn outline(&self) -> Option<Outline> {
        self.outline_placed().map(|(outline, _)| outline)
    }

    /// The outline, with the index in the view's edges of the line that
    /// puts each row under the row above it (`af_layout::OutlineRow::edge`).
    pub(crate) fn outline_placed(&self) -> Option<(Outline, Vec<Option<usize>>)> {
        let view = &self.open.as_ref()?.view;
        let laid = af_layout::outline(view);
        let edges = laid.iter().map(|row| row.edge).collect();
        let roles = af_sccg::roles(view);
        let rows = laid
            .into_iter()
            .map(|row| {
                let node = &view.nodes[row.node];
                OutlineRow {
                    id: node.id.clone(),
                    level: count(row.level),
                    kind: convert::node_kind(node.kind),
                    undeveloped: node.undeveloped,
                    identifier: node.shown_identifier(),
                    module: node.module_shown.clone(),
                    name: node.name.clone(),
                    statement: node.statement.clone(),
                    name_language: node.name_language.clone(),
                    statement_language: node.statement_language.clone(),
                    reference: row.reference,
                    defeated: node.defeated,
                    supported_by_contract: node.supported_by_contract,
                    uninstantiated: node.uninstantiated,
                    public: node.public,
                    away: node.away.as_ref().map(|away| away.module_name.clone()),
                    reviewable: roles.contains_key(node.id.as_str()),
                    relation: row.edge.map(|edge| {
                        let edge = &view.edges[edge];
                        match edge.kind {
                            af_gsn::view::EdgeKind::SupportedBy => OutlineRelation::Supports,
                            af_gsn::view::EdgeKind::InContextOf => OutlineRelation::InContextOf,
                            af_gsn::view::EdgeKind::Challenge if edge.to_relationship => {
                                OutlineRelation::ChallengesLine
                            }
                            af_gsn::view::EdgeKind::Challenge => OutlineRelation::Challenges,
                            af_gsn::view::EdgeKind::Neutral => OutlineRelation::Neutral,
                        }
                    }),
                    line_defeated: row.edge.is_some_and(|edge| view.edges[edge].defeated),
                    line: row.edge.map(|edge| {
                        let edge = &view.edges[edge];
                        CseLine {
                            relationship: edge.relationship.clone(),
                            from: edge.from.clone(),
                            to: edge.to.clone(),
                        }
                    }),
                }
            })
            .collect();
        Some((
            Outline {
                revision: self.revision,
                rows,
            },
            edges,
        ))
    }

    /// The packages of the open file, depth first in document order, for the
    /// Case Explorer. Empty when nothing is open.
    pub fn packages(&self) -> Vec<Package> {
        let Some(open) = self.open.as_ref() else {
            return Vec::new();
        };
        let mut packages = Vec::new();
        // A11: derived from the ACPs of the whole case.
        let confidence: std::collections::HashSet<String> =
            view::confidence_modules(open.session.document(), &open.view)
                .into_iter()
                .collect();
        // CA9: the modules the whole case's architecture view draws (#1304).
        let case_modules: std::collections::HashSet<String> =
            af_gsn::architecture::case_modules(open.session.document())
                .into_iter()
                .collect();
        let mut stack: Vec<(sacm::model::SacmElement<'_>, u32)> = open
            .session
            .document()
            .roots()
            .filter(|root| root.kind().is_package())
            .map(|root| (root, 1))
            .collect();
        stack.reverse();
        while let Some((element, level)) = stack.pop() {
            let held = element
                .children()
                .filter(|child| !child.kind().is_a(AbstractClass::UtilityElement))
                .count();
            // TP14: a pattern package and what it holds are read only; the
            // pattern package itself opens the pattern's diagram.
            let holder = af_terms::scope::pattern_package_of(open.session.document(), element);
            let pattern = holder.is_some();
            let copy = holder.is_some_and(|holder| holder.id() == element.id());
            // A file open read-only (GF-1): no package of it is changed.
            let read_only = || {
                if open.read_only {
                    Some(gsn_metamodel::EDIT_READ_ONLY.to_owned())
                } else {
                    pattern.then(|| commands::Refusal::InPatternPackage.code().to_owned())
                }
            };
            packages.push(Package {
                id: element.id().as_str().to_owned(),
                level,
                kind: element.kind().name().to_owned(),
                name: element
                    .name()
                    .and_then(|name| name.content())
                    .map(str::to_owned),
                name_language: convert::name_language(Some(element)),
                elements: count(held),
                removal_refusal: if copy {
                    // W82: the copy is removed whole, while no instance
                    // names it (T5).
                    commands::pattern_removal(open.session.document(), element.id().as_str())
                        .err()
                        .map(|refusal| refusal.code().to_owned())
                } else {
                    (element.kind() == sacm::model::ElementKind::ArgumentPackage
                        || view::is_contract_module(element))
                    .then(|| {
                        read_only().or_else(|| {
                            commands::module_removal(open.session.document(), element.id().as_str())
                                .err()
                                .map(|refusal| refusal.code().to_owned())
                        })
                    })
                    .flatten()
                },
                // MX21 (a): a module of modules opens its argument view
                // only when it has an argument; its architecture view
                // otherwise (CA9).
                opens: copy
                    || (!pattern
                        && (view::has_argument_view(element) || view::is_contract_module(element))),
                architecture: !pattern
                    && af_gsn::architecture::has_view(
                        open.session.document(),
                        element.id().as_str(),
                    ),
                holds_modules: view::holds_modules(element),
                confidence: confidence.contains(element.id().as_str()),
                inside_refusal: (element.kind() == sacm::model::ElementKind::ArgumentPackage)
                    .then(|| {
                        read_only().or_else(|| {
                            view::holds_argument(element)
                                .then(|| commands::Refusal::HoldsArgument.code().to_owned())
                        })
                    })
                    .flatten(),
                pattern,
                pattern_version: copy
                    .then(|| {
                        af_gsn::pattern::root_text(
                            open.session.document(),
                            element,
                            af_gsn::pattern::PatternTopic::Version,
                            &self.language,
                        )
                    })
                    .flatten(),
                the_case: commands::is_the_case(element),
                // W102 (#1358): a module's, a contract module's or the
                // case's description, in each language it holds.
                description: commands::describable(open.session.document(), element).then(|| {
                    convert::lang_text(
                        open.session.document(),
                        &commands::package_description_values(
                            open.session.document(),
                            element.id().as_str(),
                        ),
                        &self.language,
                    )
                }),
                case_module: case_modules.contains(element.id().as_str()),
                // #1309: an interface's row shows its module, its public
                // elements marked: a module with an argument view of the
                // case's own, no pattern's (TP14).
                implements: (!pattern
                    && element.kind() == sacm::model::ElementKind::ArgumentPackageInterface)
                    .then(|| element.implements())
                    .flatten()
                    .filter(|id| {
                        open.session
                            .document()
                            .get(id.as_str())
                            .is_some_and(view::has_argument_view)
                    })
                    .map(|id| id.as_str().to_owned()),
                publishes: if pattern {
                    Vec::new()
                } else {
                    af_gsn::interfaces::publishes(open.session.document(), element.id().as_str())
                },
            });
            let inner: Vec<_> = element
                .children()
                .filter(|child| child.kind().is_package())
                .collect();
            stack.extend(inner.into_iter().rev().map(|child| (child, level + 1)));
        }
        packages
    }

    /// The language texts are read in: the interface language, or on a
    /// file the one af-mcp opened the case in (#806).
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The languages the open case's texts are held in (#806;
    /// `af_terms::text::languages`), those it can be read in: a pattern's
    /// copy's count too. None with nothing open.
    pub fn case_languages(&self) -> Vec<String> {
        self.open
            .as_ref()
            .map(|open| af_terms::text::languages(open.session.document()))
            .unwrap_or_default()
    }

    /// The language the open case is read in when none is asked (MF22): the
    /// first its own texts are held in, never one only a pattern's copy
    /// holds (TP14, #1222). `None` when they name none, or with nothing open.
    pub fn own_language(&self) -> Option<String> {
        let open = self.open.as_ref()?;
        af_terms::text::own_languages(open.session.document())
            .into_iter()
            .next()
    }

    /// The two languages the open case's texts are written in, and the
    /// others it holds (LG2, LG4): read from the case's own texts as they
    /// are now, those inside a pattern's copy left out (TP14, #1222), in the
    /// interface language, with nothing stored. `None` with nothing open.
    pub fn edit_languages(&self) -> Option<contract::EditLanguages> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let two = af_terms::text::EditLanguages::chosen(document, &self.language, &open.second);
        Some(contract::EditLanguages {
            interface: self.language.clone(),
            english: two.english,
            second: two.second,
            others: two.others,
            second_from: af_terms::text::second_from(document, &self.language, &open.second)
                .map(contract::SecondFrom::from),
        })
    }

    /// The language LG4 falls back to while the open case's own texts hold
    /// none but English: the second language the person chose for the
    /// session, `en` for English alone, else the interface language
    /// (#1322). What its texts are written in is read with it, in the
    /// interface's checks and in an agent's alike, and proposals are made
    /// with it (LG7); what they are read in stays the interface language
    /// (LG5).
    pub(crate) fn fallback(&self) -> String {
        match self.open.as_ref() {
            Some(open) => open.second.fallback(&self.language).to_owned(),
            None => self.language.clone(),
        }
    }

    /// Chooses the open case's second language for the session (#1322):
    /// `language`, or with `None` English alone. Nothing is written to the
    /// file, its revision stays and nothing is undone: the file holds the
    /// language once a text is written in it (LG4). Refused, with nothing
    /// chosen, when nothing is open (`AF-EDIT-007`), when `language` is not
    /// a well-formed tag (`AF-EDIT-128`) or is English (`AF-EDIT-133`), and
    /// when the case's own texts hold another language besides English
    /// (`AF-EDIT-132`, with that language and how many texts hold it).
    pub fn choose_second_language(&mut self, language: Option<&str>) -> contract::SecondLanguage {
        let choice = match language {
            None => af_terms::text::SecondChoice::EnglishOnly,
            Some(tag) if !af_terms::text::is_well_formed_tag(tag) => {
                return contract::SecondLanguage::refused(
                    commands::Refusal::LanguageTagMalformed.code(),
                    vec![tag.to_owned()],
                );
            }
            Some(tag) => af_terms::text::SecondChoice::Language(tag.to_owned()),
        };
        self.set_second(choice)
    }

    /// Takes back the choice of the open case's second language
    /// (#1322): LG4 then reads it from the file, else from the interface
    /// language. Never refused while a case is open: once a text is
    /// written in the language chosen, the file holds it, and it stays the
    /// second.
    pub fn clear_second_language(&mut self) -> contract::SecondLanguage {
        self.set_second(af_terms::text::SecondChoice::Unchosen)
    }

    fn set_second(&mut self, choice: af_terms::text::SecondChoice) -> contract::SecondLanguage {
        let Some(open) = self.open.as_mut() else {
            return contract::SecondLanguage::refused(NOTHING_OPEN, Vec::new());
        };
        // Nothing is written in a file open read only (GF-1).
        if open.read_only {
            return contract::SecondLanguage::refused(gsn_metamodel::EDIT_READ_ONLY, Vec::new());
        }
        // What the case holds, not a proposal shown over it (PP3).
        if let Some((code, arguments)) = af_terms::text::choice_refused(
            open.case().document(),
            &self.language,
            &open.second,
            &choice,
        ) {
            return contract::SecondLanguage::refused(code, arguments);
        }
        open.second = choice;
        match self.edit_languages() {
            Some(languages) => contract::SecondLanguage::Chosen { languages },
            None => contract::SecondLanguage::refused(NOTHING_OPEN, Vec::new()),
        }
    }

    /// LG7: the one of the open case's two languages a text asked to be
    /// written in `asked` is written in ([`af_terms::text::EditLanguages`]):
    /// `ja` for `ja-JP` in a case that holds `ja`. Refused with
    /// `AF-EDIT-127` for any other; with nothing open, `asked`, which the
    /// edit then refuses as it refuses any.
    fn written_in(&self, asked: &str) -> Result<String, EditResult> {
        let Some(open) = self.open.as_ref() else {
            return Ok(asked.to_owned());
        };
        af_terms::text::EditLanguages::of(open.session.document(), &self.fallback())
            .written_in(asked)
            .map(str::to_owned)
            .ok_or_else(|| refused(af_terms::text::LANGUAGE_NOT_EDITED))
    }

    /// [`Core::written_in`] for a name now in `held` (LG6), which may also
    /// be written in the language it has (empty for none).
    fn name_written_in(&self, held: Option<String>, asked: &str) -> Result<String, EditResult> {
        let Some(open) = self.open.as_ref() else {
            return Ok(asked.to_owned());
        };
        af_terms::text::EditLanguages::of(open.session.document(), &self.fallback())
            .name_written_in(held.as_deref(), asked)
            .ok_or_else(|| refused(af_terms::text::LANGUAGE_NOT_EDITED))
    }

    /// The language a name is written in when none is chosen (the page's
    /// write before it offers the two, LG2): the one it has, so that a
    /// change to an English name in the Japanese interface leaves it
    /// English (LG1); for a name with none, none, and for a name not yet
    /// written, English, as [`af_terms::text::first_written`] tags one.
    /// The name of the element `id`, or with `None` of the pattern's first
    /// root (W77).
    fn kept_name_language(&self, id: Option<&str>) -> String {
        let name = self.open.as_ref().and_then(|open| {
            let document = open.session.document();
            match id {
                Some(id) => document.get(id),
                None => document.roots().next(),
            }?
            .name()
            .cloned()
        });
        match name {
            Some(name) => match name.lang() {
                Some(lang) => lang.to_owned(),
                None if !name.content().unwrap_or_default().is_empty() => String::new(),
                None => af_terms::text::DEFAULT_LANGUAGE.to_owned(),
            },
            None => af_terms::text::DEFAULT_LANGUAGE.to_owned(),
        }
    }

    /// The `lang` of the name of the element `id` in the open document:
    /// `None` when it has none, or there is no such element.
    fn name_language(&self, id: &str) -> Option<String> {
        let open = self.open.as_ref()?;
        let element = open.session.document().get(id)?;
        element.name()?.lang().map(str::to_owned)
    }

    /// Changes the interface language, which changes the node text (T3).
    /// The open document's view and diagram are derived again; its revision
    /// stays, since the document has not changed.
    pub fn set_language(&mut self, language: &str) {
        if language == self.language {
            return;
        }
        self.language = language.to_owned();
        // The measurements are kept: they are by text, and only the texts in
        // the other language are new.
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.linked.draw(&self.language);
            open.view = view::view_linked(
                open.session.document(),
                &self.language,
                &open.linked.linked(),
            );
            open.diagram = None;
            open.faces_wanted = false;
            // The problem list stays until the document or the review
            // changes, as it did; what it is made from again goes.
            open.kept = Kept::default();
        }
    }

    /// The files the open case cites by `href` (modular-files plan SF2), in
    /// the order the case first cites them, each with whether it has been
    /// read in this opening. Empty when nothing is open or it cites none.
    /// The shells ask the user before reading any of them.
    pub fn linked_files(&self) -> Vec<contract::LinkedFile> {
        self.open
            .as_ref()
            .map(|open| {
                open.linked
                    .list(open.case().document(), open.review.linked_recorded())
            })
            .unwrap_or_default()
    }

    /// Reads `bytes`, handed in by a shell once the user chose to, as the
    /// file the open case cites as `document` (an `href`'s document part,
    /// as [`Core::linked_files`] gives it): strictly, as a case is opened,
    /// and held read-only beside the case (SF1 b). Never edited or
    /// written. Refused for a file the case does not cite by a relative
    /// reference, or for bytes that are not SACM 2.3.
    pub fn link_file(&mut self, document: &str, bytes: &[u8]) -> contract::LinkResult {
        let Some(open) = self.open.as_mut() else {
            return contract::LinkResult::Refused {
                code: contract::LINKED_NOT_CITED.to_owned(),
                cause: None,
            };
        };
        let case = open
            .proposed
            .as_ref()
            .map_or(&open.session, |proposed| &proposed.case);
        let result = open.linked.link(case.document(), document, bytes);
        // Drawn again only when it was recorded, read or not SACM: a file
        // the case does not cite changes nothing.
        let recorded = !matches!(
            &result,
            contract::LinkResult::Refused { code, .. } if code != contract::LINKED_NOT_SACM
        );
        if recorded {
            self.read_through();
        }
        result
    }

    /// Records that the shell has no bytes for the file the case cites as
    /// `document`, by `code` (an `AF-LINKED-*` code): not there, outside
    /// the folders allowed, or not readable. False when the case does not
    /// cite it by a relative reference.
    pub fn link_failed(&mut self, document: &str, code: &str) -> bool {
        let Some(open) = self.open.as_mut() else {
            return false;
        };
        let case = open
            .proposed
            .as_ref()
            .map_or(&open.session, |proposed| &proposed.case);
        let recorded = open.linked.fail(case.document(), document, code);
        if recorded {
            self.read_through();
        }
        recorded
    }

    /// The view drawn again once a linked file is read, or not (SF3): its
    /// away elements read through to it. The document has not changed, so
    /// its revision stays; the diagram is laid out again, as for another
    /// language, and the problem list made again.
    fn read_through(&mut self) {
        // SF6: a proposal made with a linked file read otherwise is stale.
        if let Some(open) = self.open.as_mut() {
            open.review.set_linked(open.linked.digests());
        }
        self.layout += 1;
        self.derive();
    }

    /// Forgets the linked files read in this opening, so each is asked for
    /// again: the shell's when the case's folder changes (a Save As
    /// elsewhere), where a relative reference names another file.
    pub fn forget_linked_files(&mut self) {
        if let Some(open) = self.open.as_mut() {
            open.linked.forget();
        }
        self.read_through();
    }

    /// The add menu for the node with SACM id `parent`, or for the empty
    /// canvas when `None`: the six kinds, each with its refusal code when it
    /// cannot be added there. `None` when nothing is open.
    pub fn add_choices(&self, parent: Option<&str>) -> Option<AddChoices> {
        let open = self.open.as_ref()?;
        // Nothing is added in the architecture view (CA13).
        if open.architecture && parent.is_none() {
            return Some(AddChoices {
                revision: self.revision,
                choices: Vec::new(),
            });
        }
        // A Goal from the canvas goes into the package shown (W9), and none
        // into a contract module shown (W74).
        let document = open.session.document();
        let mut names = DescribedNames::default();
        let choices = commands::choices_in(
            document,
            &open.view,
            target(parent),
            open.package.as_deref(),
        )
        .into_iter()
        .filter_map(|choice| {
            Some(AddChoice {
                kind: convert::element_kind(choice.kind)?,
                refusal: choice.refusal.map(|refusal| refusal.code().to_owned()),
                develops: choice.develops,
                // A Goal under a Strategy joins its inference (#944).
                described: names.of(document, &open.view, &choice.described),
                // #940: the line a declaration refuses it for.
                held: convert::held_line(document, &open.view, choice.held),
            })
        })
        .collect();
        Some(AddChoices {
            revision: self.revision,
            choices,
        })
    }

    /// Adds an element of `kind` under the node `parent`, or at the top level
    /// when `None`. `revision` is the one the add menu was made for: an add
    /// chosen from a menu of another revision is refused (AF-EDIT-009), since
    /// the choices it offered may no longer hold. At the top level, it is
    /// refused while the architecture view is shown (AF-EDIT-088).
    pub fn add(&mut self, parent: Option<&str>, kind: ElementKind, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        // Nothing is added in the architecture view (CA13), which holds no
        // argument to add to.
        if open.architecture && parent.is_none() {
            return refused(ARCHITECTURE_READ_ONLY);
        }
        let kind = convert::gsn_element_kind(kind);
        // A top-level Goal goes into the package shown (W9).
        let home = open.package.clone();
        match open
            .session
            .add_in(&open.view, target(parent), kind, home.as_deref())
        {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            // libSACM refused an operation the rules made: a bug in them, not
            // a mapping decision. The document is unchanged.
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Mark Defeated or Clear Defeat for `at`: the node with that SACM id,
    /// or with `line` the line from one node to another of the
    /// relationship with that id (W87, W88). `None` when nothing is open.
    pub fn defeat_choice(&self, at: &str, line: Option<(&str, &str)>) -> Option<DefeatChoice> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let defeated = match line {
            Some((from, to)) => view.edges.iter().any(|edge| {
                edge.relationship == at && edge.from == from && edge.to == to && edge.defeated
            }),
            None => view.nodes.iter().any(|node| node.id == at && node.defeated),
        };
        let refusal = commands::defeat_change(
            open.session.document(),
            view,
            challenged(at, line),
            !defeated,
        )
        .err()
        .map(|refusal| refusal.code().to_owned());
        Some(DefeatChoice {
            revision: self.revision,
            defeated,
            refusal,
        })
    }

    /// Marks `at` defeated, or clears its defeat (W87, W88), as asked at
    /// `revision`: asked at another, it is refused (AF-EDIT-009).
    /// `Unchanged` when it was that already.
    pub fn set_defeated(
        &mut self,
        at: &str,
        line: Option<(&str, &str)>,
        defeated: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .set_defeated(&open.view, challenged(at, line), defeated)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets the declaration of the relationship `relationship`, a line's,
    /// back to `asserted` (W89, #940), as asked at `revision`: asked at
    /// another, it is refused (AF-EDIT-009). `Unchanged` when it was that
    /// already. Its properties say whether it can be (`clearRefusal`).
    pub fn clear_declaration(&mut self, relationship: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.clear_declaration(&open.view, relationship) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// The texts of the open case that have no language, and, with
    /// `language`, how many tagging them with it would tag and leave (#1195,
    /// W92): what the person sees before choosing. `None` when nothing is
    /// open.
    pub fn untagged_texts(&self, language: Option<&str>) -> Option<contract::UntaggedTexts> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let counts = commands::untagged(document, language);
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let refusal = if open.read_only {
            Some(gsn_metamodel::EDIT_READ_ONLY.to_owned())
        } else {
            language.and_then(|language| {
                if !af_terms::text::is_well_formed_tag(language) {
                    Some(commands::Refusal::LanguageTagMalformed.code().to_owned())
                } else if af_terms::text::EditLanguages::of(document, &self.fallback())
                    .is_third(document, language)
                {
                    Some(commands::Refusal::LanguageThird.code().to_owned())
                } else {
                    None
                }
            })
        };
        Some(contract::UntaggedTexts {
            revision: self.revision,
            texts: count(counts.texts),
            tagged: count(counts.tagged),
            left: count(counts.left),
            held: af_terms::text::own_languages(document),
            refusal,
        })
    }

    /// Tags each text of the open case that has no language with
    /// `language`, a BCP 47 tag the person chose (#1195, W92), as asked at
    /// `revision`: asked at another, it is refused (AF-EDIT-009). One undo
    /// step; `Unchanged` when no text was tagged. A tag that is not
    /// well-formed is refused (AF-EDIT-128), and one that is neither English
    /// nor the case's second language once it holds one (AF-EDIT-129).
    pub fn tag_untagged(&mut self, language: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let fallback = open.second.fallback(&self.language);
        let two = af_terms::text::EditLanguages::of(open.session.document(), fallback);
        if af_terms::text::is_well_formed_tag(language)
            && two.is_third(open.session.document(), language)
        {
            return refused(commands::Refusal::LanguageThird.code());
        }
        match open.session.tag_untagged(language) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Which challengers, a Goal and a Solution, may challenge `at`: the node
    /// with that SACM id, or with `line` the line from one node to another of
    /// the relationship with that id (W29, W30). `None` when nothing is open.
    pub fn challenge_choices(&self, at: &str, line: Option<(&str, &str)>) -> Option<AddChoices> {
        let open = self.open.as_ref()?;
        let choices =
            commands::challenge_choices(open.session.document(), &open.view, challenged(at, line))
                .into_iter()
                .filter_map(|choice| {
                    Some(AddChoice {
                        kind: convert::element_kind(choice.kind)?,
                        refusal: choice.refusal.map(|refusal| refusal.code().to_owned()),
                        develops: false,
                        // A challenge joins no premise.
                        described: Vec::new(),
                        held: None,
                    })
                })
                .collect();
        Some(AddChoices {
            revision: self.revision,
            choices,
        })
    }

    /// The ACPs the line from `from` to `to` of `relationship` may take
    /// (W33), and the identifier the next one takes. `None` when nothing is
    /// open.
    pub fn acp_choices(&self, relationship: &str, from: &str, to: &str) -> Option<AcpChoices> {
        let open = self.open.as_ref()?;
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        let answer = commands::acp_choices(open.session.document(), &open.view, line);
        Some(AcpChoices {
            revision: self.revision,
            identifier: answer.identifier,
            choices: answer
                .choices
                .into_iter()
                .map(|(kind, refusal)| AcpChoice {
                    kind: match kind {
                        commands::AcpKind::Description => AcpKind::Description,
                        commands::AcpKind::LocalGoal => AcpKind::LocalGoal,
                        commands::AcpKind::Argument => AcpKind::Argument,
                    },
                    refusal: refusal.map(|refusal| refusal.code().to_owned()),
                })
                .collect(),
            goals: answer
                .goals
                .into_iter()
                .map(|goal| AcpGoal {
                    claim: goal.claim,
                    label: goal.label,
                    refusal: goal.refusal.map(|refusal| refusal.code().to_owned()),
                })
                .collect(),
        })
    }

    /// The balls the line from `from` to `to` of `relationship` may carry
    /// (W55): none, a solid ball and a hollow ball, each with why it cannot
    /// be chosen. `None` when nothing is open.
    pub fn multiplicity_choices(
        &self,
        relationship: &str,
        from: &str,
        to: &str,
    ) -> Option<contract::MultiplicityChoices> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        let identifier = view
            .nodes
            .iter()
            .find(|node| node.id == to)
            .map_or_else(|| to.to_owned(), |node| node.identifier.clone());
        // G5-Q1: a choice is named by the Goal above it.
        let into_choice = view
            .nodes
            .iter()
            .any(|node| node.id == to && node.kind == view::NodeKind::Choice)
            .then(|| {
                view.nodes
                    .iter()
                    .find(|node| node.id == from)
                    .map_or_else(|| from.to_owned(), |node| node.identifier.clone())
            });
        let code = |refusal: commands::Refusal| refusal.code().to_owned();
        let choice = |kind: Option<view::MultiplicityKind>, refusal: Option<String>| {
            contract::MultiplicityChoice {
                kind: kind.map(convert::multiplicity_kind),
                refusal,
            }
        };
        Some(match commands::balls(open.session.document(), view, line) {
            Ok(balls) => contract::MultiplicityChoices {
                revision: self.revision,
                element: balls.element,
                identifier,
                current: balls.current.map(convert::multiplicity_kind),
                choices: balls
                    .choices
                    .into_iter()
                    .map(|(kind, refusal)| choice(kind, refusal.map(code)))
                    .collect(),
                marks: balls.marks,
                labelled: balls.labelled,
                removable: balls.removable,
                choice: into_choice,
                unmarks: balls.unmarks,
            },
            // No ball at all: each says why.
            Err(refusal) => contract::MultiplicityChoices {
                revision: self.revision,
                element: to.to_owned(),
                identifier,
                current: view
                    .edges
                    .iter()
                    .find(|edge| {
                        edge.relationship == relationship && edge.from == from && edge.to == to
                    })
                    .and_then(|edge| edge.multiplicity.as_ref())
                    .map(|ball| convert::multiplicity_kind(ball.kind)),
                choices: commands::BALLS
                    .iter()
                    .map(|kind| choice(*kind, Some(code(refusal))))
                    .collect(),
                marks: false,
                labelled: false,
                removable: false,
                choice: into_choice,
                unmarks: false,
            },
        })
    }

    /// Sets the ball of the line from `from` to `to` of `relationship` to
    /// `kind`, or removes it for `None` (W55), as the menu of `revision`
    /// offered: one asked for at another revision is refused (AF-EDIT-009).
    /// `Unchanged` when it was that already.
    pub fn set_multiplicity(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        kind: Option<contract::MultiplicityKind>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        let kind = kind.map(|kind| match kind {
            contract::MultiplicityKind::Many => view::MultiplicityKind::Many,
            contract::MultiplicityKind::Optional => view::MultiplicityKind::Optional,
        });
        match open.session.set_multiplicity(&open.view, line, kind) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Why the node `id` cannot take an ACP (W33): `AF-EDIT-030` for a
    /// Solution or a Context, which comes with SACM 2.4; `AF-EDIT-029` for
    /// another kind. `None` when nothing is open.
    pub fn acp_node_refusal(&self, id: &str) -> Option<String> {
        let open = self.open.as_ref()?;
        Some(commands::acp_node_refusal(&open.view, id).code().to_owned())
    }

    /// Adds an ACP of `kind` to the line from `from` to `to` of
    /// `relationship` (W34), as the menu of `revision` offered: one asked
    /// for at another revision is refused (AF-EDIT-009). A confidence
    /// argument's package is named `package_name`. The confidence Claim is
    /// the element answered.
    pub fn add_acp(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        kind: AcpKind,
        package_name: &str,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        let kind = match kind {
            AcpKind::Description => commands::AcpKind::Description,
            AcpKind::LocalGoal => commands::AcpKind::LocalGoal,
            AcpKind::Argument => commands::AcpKind::Argument,
        };
        match open.session.add_acp(&open.view, line, kind, package_name) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Names the goal `claim`, the top goal of an argument package, as an
    /// ACP of the line from `from` to `to` of `relationship` (W36), as
    /// the menu of `revision` offered: one asked for at another revision is
    /// refused (AF-EDIT-009). Nothing is selected: the goal stays where it
    /// is.
    pub fn link_acp(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        claim: &str,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        match open.session.link_acp(&open.view, line, claim) {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Challenges `at`, a node or with `line` a line, with a new element of
    /// `kind` (W29 to W31), as the menu of `revision` offered: one asked for
    /// at another revision is refused (AF-EDIT-009). The new challenger is
    /// the element answered.
    pub fn challenge(
        &mut self,
        at: &str,
        line: Option<(&str, &str)>,
        kind: ElementKind,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let kind = convert::gsn_element_kind(kind);
        match open
            .session
            .challenge(&open.view, challenged(at, line), kind)
        {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// What removing the node with SACM id `id` would delete, for the
    /// interface to show before it is made. `None` when nothing is open.
    pub fn removal(&self, id: &str) -> Option<Removal> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let document = open.session.document();
        // #940: the line a declaration refuses it for.
        let (removal, held) = commands::held_by(|| commands::removal(document, view, id));
        let held = convert::held_line(document, view, held);
        // MX16: the modules whose emptied interface goes with it, which
        // then share everything again, by their identifiers (MX5).
        let shared_again: Vec<String> = removal
            .as_ref()
            .map(|removal| shared_again(document, &removal.interfaces))
            .unwrap_or_default();
        // #929: the lines that keep a description, by the node each
        // supports.
        let described: Vec<String> = removal
            .as_ref()
            .map(|removal| DescribedNames::default().of(document, view, &removal.described))
            .unwrap_or_default();
        let (nodes, acps, publications, refusal) = match removal {
            Ok(removal) => (
                {
                    let listed = Listed::of(view);
                    removal
                        .nodes
                        .iter()
                        .filter_map(|id| listed.node(id))
                        .collect()
                },
                // The ACPs it takes, by their labels.
                removal
                    .acps
                    .iter()
                    .filter_map(|(relationship, claim)| {
                        view.acps
                            .iter()
                            .find(|acp| acp.relationship == *relationship && acp.claim == *claim)
                    })
                    .map(|acp| acp.label.clone())
                    .collect(),
                // MX16: the citations in interfaces that go with what they
                // publish, by its identifier and the interface's (MX5).
                removal
                    .publications
                    .iter()
                    .filter_map(|(element, citation)| {
                        let interface = document.get(citation)?.parent()?;
                        Some(contract::RemovalPublication {
                            citation: citation.clone(),
                            element: element.clone(),
                            identifier: view
                                .nodes
                                .iter()
                                .find(|node| node.id == *element)
                                .map_or_else(|| element.clone(), |node| node.identifier.clone()),
                            interface: view::module_identifier(document, interface.id().as_str())
                                .unwrap_or_else(|| interface.id().as_str().to_owned()),
                        })
                    })
                    .collect(),
                None,
            ),
            Err(refusal) => (
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Some(refusal.code().to_owned()),
            ),
        };
        // W63: the away elements that refuse it, by their identifier and
        // the module they are in, which is not the cited element's.
        let cited_by = if refusal.as_deref() == Some(commands::Refusal::CitedByAway.code()) {
            citers(
                document,
                view,
                &commands::removal_citers(document, view, id),
            )
        } else {
            Vec::new()
        };
        Some(Removal {
            revision: self.revision,
            nodes,
            acps,
            refusal,
            cited_by,
            publications,
            shared_again,
            described,
            held,
        })
    }

    /// The away goal, solution, context, assumption and justification the
    /// add menu offers
    /// under the node `parent`, and the elements of other modules each may
    /// cite (W60, W61). `None` when nothing is open.
    pub fn away_choices(&self, parent: &str) -> Option<contract::AwayChoices> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let document = open.session.document();
        // With the modules of the linked files read beside this file's
        // (module files plan SF4).
        let linked = open.linked.linked();
        let choices = commands::away_choices_linked(document, view, &linked, parent);
        let code =
            |refusal: Option<commands::Refusal>| refusal.map(|refusal| refusal.code().to_owned());
        let mut names = DescribedNames::default();
        Some(contract::AwayChoices {
            revision: self.revision,
            kinds: choices
                .kinds
                .iter()
                .filter_map(|choice| {
                    Some(contract::AwayChoice {
                        kind: convert::element_kind(choice.kind)?,
                        refusal: code(choice.refusal),
                        context_refusal: code(choice.context_refusal),
                        // An away goal under a Strategy joins its inference (#944).
                        described: names.of(document, view, &choice.described),
                    })
                })
                .collect(),
            modules: choices
                .modules
                .into_iter()
                .map(|module| contract::AwayModule {
                    elements: module
                        .elements
                        .iter()
                        .filter_map(|id| {
                            // An element of a linked file as its own view
                            // draws it, by its qualified id (SF4).
                            let (nodes, local) = match linked.qualified(id) {
                                Some((_, read, local)) if module.file.is_some() => {
                                    (&read.view.nodes, local)
                                }
                                _ => (&view.nodes, id.as_str()),
                            };
                            let node = nodes.iter().find(|node| node.id == local)?;
                            Some((id, node))
                        })
                        .map(|(id, node)| contract::AwayCandidate {
                            id: id.clone(),
                            kind: convert::node_kind(node.kind),
                            identifier: node.identifier.clone(),
                            name: node.name.clone(),
                            statement: node.statement.clone(),
                            name_language: node.name_language.clone(),
                            statement_language: node.statement_language.clone(),
                        })
                        .collect(),
                    id: module.package,
                    identifier: module.identifier,
                    interface: module.interface,
                    referable: module.referable,
                    holds_modules: module.holds_modules,
                    file: module.file,
                })
                .collect(),
            reference: contract::ReferenceChoice {
                refusal: code(choices.reference.refusal),
                context_refusal: code(choices.reference.context_refusal),
            },
        })
    }

    /// Adds a module reference under the node `parent`, naming the argument
    /// package `module` (W68): in support of a Goal, by evidence, or as
    /// context of a Goal or a Strategy when `as_context`. `revision` is the
    /// one the add menu was made for: another is refused (AF-EDIT-009). The
    /// reference is the element answered.
    pub fn add_module_reference(
        &mut self,
        parent: &str,
        module: &str,
        as_context: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .add_module_reference(&open.view, parent, module, as_context)
        {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds an away element of `kind` under the node `parent`, citing the
    /// element `cites` of another module (W60 to W62, W66): an away goal
    /// joined by support, or as context when `as_context`; a solution as
    /// evidence; a context, an assumption or a justification as context.
    /// `as_context` is read for an away goal alone. `revision` is the one the add menu was
    /// made for: another is refused (AF-EDIT-009). The away element is the
    /// element answered.
    pub fn add_away(
        &mut self,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let kind = convert::gsn_element_kind(kind);
        // An element of a linked file read is cited by `href` (SF4).
        let linked = open.linked.linked();
        match open
            .session
            .add_away_linked(&open.view, &linked, parent, kind, cites, as_context)
        {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// What removing the ACP that `relationship` carries for the Claim
    /// `claim` would delete (W35), for the interface to show before it is
    /// made. `None` when nothing is open.
    pub fn acp_removal(&self, relationship: &str, claim: &str) -> Option<AcpRemoval> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let document = open.session.document();
        let label = view
            .acps
            .iter()
            .find(|acp| acp.relationship == relationship && acp.claim == claim)
            .map(|acp| acp.label.clone())
            .unwrap_or_default();
        let removal = match commands::acp_removal(document, view, relationship, claim) {
            Ok(removal) => removal,
            Err(refusal) => {
                return Some(AcpRemoval {
                    revision: self.revision,
                    label,
                    description: None,
                    argument: None,
                    refusal: Some(refusal.code().to_owned()),
                });
            }
        };
        let listed = Listed::of(view);
        Some(AcpRemoval {
            revision: self.revision,
            label,
            description: removal.description.and_then(|id| listed.node(id.as_str())),
            argument: removal.argument.map(|argument| ConfidenceArgument {
                name: argument
                    .package
                    .as_deref()
                    .and_then(|package| document.get(package))
                    .and_then(|package| package.name())
                    .and_then(|name| name.content())
                    .filter(|name| !name.trim().is_empty())
                    .map(str::to_owned),
                nodes: argument
                    .nodes
                    .iter()
                    .filter_map(|id| listed.node(id))
                    .collect(),
                refusal: argument.refusal.map(|refusal| refusal.code().to_owned()),
                package: argument.package,
            }),
            refusal: None,
        })
    }

    /// Where the node with SACM id `id` may be moved, for the interface to
    /// show while the user chooses. `None` when nothing is open.
    pub fn move_targets(&self, id: &str) -> Option<MoveTargets> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let code = |refusal: commands::Refusal| refusal.code().to_owned();
        // Every place may name the same relationship: each is named once.
        let mut names = DescribedNames::default();
        let (refusal, canvas, canvas_ball, canvas_described, canvas_held, nodes, lines) =
            match commands::move_targets(document, &open.view, id) {
                Ok(targets) => (
                    None,
                    targets.canvas.map(code),
                    targets.canvas_ball.map(convert::ball_gone),
                    names.of(document, &open.view, &targets.canvas_described),
                    convert::held_line(document, &open.view, targets.canvas_held),
                    targets
                        .nodes
                        .into_iter()
                        .map(|target| MoveTarget {
                            described: names.of(document, &open.view, &target.described),
                            held: convert::held_line(document, &open.view, target.held),
                            id: target.node,
                            refusal: target.refusal.map(code),
                            develops: target.develops,
                        })
                        .collect(),
                    targets
                        .lines
                        .into_iter()
                        .map(|line| contract::MoveLine {
                            relationship: line.relationship,
                            from: line.from,
                            to: line.to,
                            refusal: line.refusal.map(code),
                        })
                        .collect(),
                ),
                Err(refusal) => (
                    Some(code(refusal)),
                    None,
                    None,
                    Vec::new(),
                    None,
                    Vec::new(),
                    Vec::new(),
                ),
            };
        Some(MoveTargets {
            revision: self.revision,
            id: id.to_owned(),
            refusal,
            canvas,
            canvas_ball,
            canvas_described,
            canvas_held,
            nodes,
            lines,
        })
    }

    /// Moves the node with SACM id `id`, with what is under it, under the
    /// node `to`, or to the top level when `None`, as [`Core::move_targets`]
    /// said at `revision`: a move asked for at another revision is refused
    /// (AF-EDIT-009).
    pub fn move_node(&mut self, id: &str, to: Option<&str>, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.move_node(&open.view, id, target(to)) {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Which modules the node with SACM id `id` may be moved into, with
    /// what is under it only through it (W105, #1359), for Move to
    /// Module…'s dialog. `None` when nothing is open.
    pub fn module_targets(&self, id: &str) -> Option<contract::ModuleTargets> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let code = |refusal: commands::Refusal| refusal.code().to_owned();
        Some(match commands::module_targets(document, &open.view, id) {
            Ok(targets) => contract::ModuleTargets {
                revision: self.revision,
                id: id.to_owned(),
                refusal: None,
                from: Some(targets.from),
                nodes: targets.nodes,
                modules: targets
                    .modules
                    .into_iter()
                    .map(|module| contract::ModuleTarget {
                        package: module.package,
                        identifier: module.identifier,
                        refusal: module.refusal.map(code),
                        away: module.away,
                        reference: module.reference,
                    })
                    .collect(),
            },
            Err(refusal) => contract::ModuleTargets {
                revision: self.revision,
                id: id.to_owned(),
                refusal: Some(code(refusal)),
                from: None,
                nodes: Vec::new(),
                modules: Vec::new(),
            },
        })
    }

    /// Moves the node with SACM id `id`, with what is under it only through
    /// it, into the module `module` (W105, #1359), as
    /// [`Core::module_targets`] said at `revision`: one asked for at
    /// another revision is refused (AF-EDIT-009). The node stays selected.
    pub fn move_to_module(&mut self, id: &str, module: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.move_to_module(&open.view, id, module) {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Where the node with SACM id `id` may be given another parent, or its
    /// first (W47 to W50), for the interface to show while the user chooses.
    /// `None` when nothing is open.
    pub fn connect_targets(&self, id: &str) -> Option<contract::ConnectTargets> {
        let open = self.open.as_ref()?;
        let answer = commands::connect_targets(open.session.document(), &open.view, id);
        Some(self.connect_answer(open, id, answer))
    }

    /// What may be connected under the node with SACM id `parent`, from the
    /// parent (W96, #1324): every node of the view, an element of another
    /// module by an away element citing it. `None` when nothing is open.
    pub fn connect_children(&self, parent: &str) -> Option<contract::ConnectTargets> {
        let open = self.open.as_ref()?;
        let answer = commands::connect_children(open.session.document(), &open.view, parent);
        Some(self.connect_answer(open, parent, answer))
    }

    fn connect_answer(
        &self,
        open: &Open,
        id: &str,
        answer: Result<commands::ConnectTargets, commands::Refusal>,
    ) -> contract::ConnectTargets {
        let code = |refusal: commands::Refusal| refusal.code().to_owned();
        let document = open.session.document();
        let mut names = DescribedNames::default();
        // The module of each node the list offers, its identifier found
        // once per module (MX5, H4).
        let mut modules: std::collections::HashMap<String, Option<String>> =
            std::collections::HashMap::new();
        let mut module_of = |node: &str| {
            let package = af_gsn::view::argument_package_of(document, node)?;
            modules
                .entry(package)
                .or_insert_with_key(|package| af_gsn::view::module_identifier(document, package))
                .clone()
        };
        let (refusal, nodes) = match answer {
            Ok(targets) => (
                None,
                targets
                    .nodes
                    .into_iter()
                    .map(|target| contract::ConnectTarget {
                        module: if target.refusal.is_none() {
                            module_of(&target.node)
                        } else {
                            None
                        },
                        described: names.of(document, &open.view, &target.described),
                        held: convert::held_line(document, &open.view, target.held),
                        id: target.node,
                        refusal: target.refusal.map(code),
                        develops: target.develops,
                        support: target.support,
                        context: target.context,
                        reuses: target.reuses,
                        cites: target.cites,
                    })
                    .collect(),
            ),
            Err(refusal) => (Some(code(refusal)), Vec::new()),
        };
        contract::ConnectTargets {
            revision: self.revision,
            id: id.to_owned(),
            refusal,
            nodes,
        }
    }

    /// Gives the node with SACM id `id` another parent, or its first, the
    /// node `to`, as [`Core::connect_targets`] said at `revision`: one asked
    /// for at another revision is refused (AF-EDIT-009). `as_context` says
    /// the line where the node takes either (an away goal or a module
    /// reference joined to nothing): true for context, false for support;
    /// read there alone. The node connected is selected.
    pub fn connect_node(
        &mut self,
        id: &str,
        to: &str,
        as_context: Option<bool>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.connect_node_as(&open.view, id, to, as_context) {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Connects the node `child` under the node `parent`, from the parent
    /// (W96), as [`Core::connect_children`] said at `revision`: one asked for
    /// at another revision is refused (AF-EDIT-009). An element of another
    /// module is connected by an away element of the parent's module citing
    /// it, the one there joined to nothing or a new one. `as_context` says
    /// the line where the child takes either. The node connected, the child
    /// or its away element, is selected.
    pub fn connect_child(
        &mut self,
        parent: &str,
        child: &str,
        as_context: Option<bool>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .connect_child(&open.view, parent, child, as_context)
        {
            Ok((connected, record)) => self.changed(&record, Some(connected.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Moves the challenge the node `id` makes onto the line from `from` to
    /// `to` of `relationship` (W32), as [`Core::move_targets`] said at
    /// `revision`: one asked for at another revision is refused
    /// (AF-EDIT-009).
    pub fn move_to_line(
        &mut self,
        id: &str,
        relationship: &str,
        from: &str,
        to: &str,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .move_to_line(&open.view, id, relationship, from, to)
        {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the node with SACM id `id` and what goes with it, as
    /// [`Core::removal`] said at `revision`: a removal asked for at another
    /// revision is refused (AF-EDIT-009), since what it deletes may differ.
    pub fn remove(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove(&open.view, id) {
            Ok((removed, record)) => self.changed(&record, removed.parent),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the ACP that `relationship` carries for the Claim `claim`,
    /// with its description, and with its confidence argument when
    /// `with_argument` (W35), as [`Core::acp_removal`] said at `revision`:
    /// one asked for at another revision is refused (AF-EDIT-009).
    pub fn remove_acp(
        &mut self,
        relationship: &str,
        claim: &str,
        with_argument: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .remove_acp(&open.view, relationship, claim, with_argument)
        {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// What removing the line from `from` to `to` of `relationship` would
    /// take with it, or why it cannot be removed (W37); `None` when nothing
    /// is open.
    pub fn line_removal(&self, relationship: &str, from: &str, to: &str) -> Option<LineRemoval> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        // #940: the line's own declaration, when that refuses it.
        let (removal, held) =
            commands::held_by(|| commands::line_removal(open.session.document(), view, line));
        let held = convert::held_line(open.session.document(), view, held);
        let (acps, ball, refusal) = match removal {
            Ok(removal) => (
                removal
                    .acps
                    .iter()
                    .filter_map(|(relationship, claim)| {
                        view.acps
                            .iter()
                            .find(|acp| acp.relationship == *relationship && acp.claim == *claim)
                    })
                    .map(|acp| acp.label.clone())
                    .collect(),
                removal.ball.map(convert::ball_gone),
                None,
            ),
            Err(refusal) => (Vec::new(), None, Some(refusal.code().to_owned())),
        };
        Some(LineRemoval {
            revision: self.revision,
            acps,
            refusal,
            ball,
            held,
        })
    }

    /// Removes the line from `from` to `to` of `relationship`, the nodes at
    /// its ends staying (W37), as [`Core::line_removal`] said at `revision`:
    /// one asked for at another revision is refused (AF-EDIT-009). The
    /// line's upper end is the element answered, to select.
    pub fn remove_line(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        match open.session.remove_line(&open.view, line) {
            Ok(record) => self.changed(&record, Some(from.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Renumbers the nodes `elements`, which share one identifier, the
    /// first keeping it (W38), as their problem at `revision` offered: one
    /// asked for at another revision is refused (AF-EDIT-009). The first
    /// node renumbered is the element answered, to select.
    pub fn renumber(&mut self, elements: &[String], revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.renumber(&open.view, elements) {
            Ok(record) => self.changed(&record, elements.get(1).cloned()),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds a choice below the Goal with SACM id `id`, over its support
    /// lines (W83), as asked at `revision`; the choice is shown selected.
    pub fn add_choice(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.add_choice(&open.view, id) {
            Ok((choice, record)) => self.changed(&record, Some(choice)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the choice with SACM id `id` (W85), as asked at `revision`:
    /// its alternatives stay, under the Goal.
    pub fn remove_choice(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_choice(&open.view, id) {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Makes the Strategy `id` the reasoning of the one relationship above
    /// it (W39), as its problem at `revision` offered: one asked for at
    /// another revision is refused (AF-EDIT-009). The Strategy is the
    /// element answered, to select.
    pub fn fold_strategy(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.fold_strategy(&open.view, id) {
            Ok(record) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// The text written in the interface language, unchecked: what the page
    /// writes until it offers the two languages to write in (LG2), and what
    /// a shell's `set_text` without a language does. A Japanese interface on
    /// a case in English and German then adds Japanese beside them (LG1),
    /// as the page wrote before LG7, rather than refuse every edit.
    pub fn set_text(&mut self, id: &str, field: contract::TextField, text: &str) -> EditResult {
        let language = self.language.clone();
        self.set_text_as(id, field, text, &language, false)
    }

    /// Sets the identifier, name or statement of the node with SACM id `id`
    /// to `text` in `language`, checked to be one of the case's two
    /// ([`Core::set_text_as`]).
    pub fn set_text_in(
        &mut self,
        id: &str,
        field: contract::TextField,
        text: &str,
        language: &str,
    ) -> EditResult {
        self.set_text_as(id, field, text, language, true)
    }

    /// Sets the identifier, name or statement of the node with SACM id `id`
    /// to `text` (W15 to W17), in `language`, one of the case's two
    /// ([`Core::edit_languages`]; else `AF-EDIT-127`): a statement, a
    /// participant text or a ball's label into its value in `language`, or
    /// a new one beside the others, which are kept (LG1); a name replaced,
    /// taking `language` (LG6). An identifier is in no language.
    ///
    /// With `checked` false, `language` is written without that check: the
    /// interface language the page writes in until it chooses (LG2).
    fn set_text_as(
        &mut self,
        id: &str,
        field: contract::TextField,
        text: &str,
        language: &str,
        checked: bool,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match field {
            contract::TextField::Name if !checked => Ok(self.kept_name_language(Some(id))),
            _ if !checked => Ok(language.to_owned()),
            contract::TextField::Identifier => Ok(language.to_owned()),
            contract::TextField::Name => self.name_written_in(self.name_language(id), language),
            _ => self.written_in(language),
        };
        let language = match language {
            Ok(language) => language,
            Err(refusal) => return refusal,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let field = match field {
            contract::TextField::Identifier => commands::TextField::Identifier,
            contract::TextField::Name => commands::TextField::Name,
            contract::TextField::Statement => commands::TextField::Statement,
            contract::TextField::MultiplicityLabel => commands::TextField::MultiplicityLabel,
            contract::TextField::Participant => commands::TextField::Participant,
        };
        match open
            .session
            .set_text(&open.view, id, field, text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Says the text of the node `id`'s statement in `from` (a language tag
    /// as the file has it; empty for a text with none) is in `to` (#1307),
    /// one of the case's two languages ([`Core::edit_languages`]; else
    /// `AF-EDIT-127`), its words unchanged: one SACM edit and one undo step.
    /// Where `to` holds a text, `when_held` says whether it is refused
    /// (`AF-EDIT-135`), swapped or replaced. `AF-EDIT-134` when the
    /// statement holds no text in `from`; `Unchanged` when it is in `to`
    /// already.
    pub fn set_statement_language(
        &mut self,
        id: &str,
        from: &str,
        to: &str,
        when_held: contract::WhenHeld,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let to = match self.written_in(to) {
            Ok(to) => to,
            Err(refusal) => return refusal,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let when_held = convert::when_held(when_held);
        match open
            .session
            .set_statement_language(&open.view, id, from, &to, when_held)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the text of the node `id`'s statement in `language` (a
    /// language tag as the file has it; empty for a text with none), the
    /// others kept (#1307): one SACM edit and one undo step. `AF-EDIT-134`
    /// when the statement holds no text in it. The last one removed leaves
    /// the node with no statement.
    pub fn remove_statement_text(&mut self, id: &str, language: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.remove_statement_text(&open.view, id, language) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds a description to the node `id` after its others, holding `text`
    /// in `language`, one of the case's two ([`Core::edit_languages`]; else
    /// `AF-EDIT-127`): a further description (W97, #1364), one SACM edit
    /// and one undo step. `AF-EDIT-137` where the node has no description,
    /// whose first is its statement; `Unchanged` for an empty text.
    pub fn add_description(&mut self, id: &str, text: &str, language: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match self.written_in(language) {
            Ok(language) => language,
            Err(refusal) => return refusal,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .session
            .add_description(&open.view, id, text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets the text in `language`, one of the case's two (else
    /// `AF-EDIT-127`), of the node `id`'s further description `key` to
    /// `text`, as a statement is written (W98, #1364): one SACM edit and
    /// one undo step. An empty text removes that language's, and the
    /// description with its last. `key` is the description's SACM id, as
    /// the details give it (`further_description_keys`): it names the
    /// description wherever an edit or an undo made meanwhile has moved
    /// it, so the edit is never made on another (review of #1376).
    /// `AF-EDIT-136` where `key` is no further description of the node now.
    pub fn set_description_text(
        &mut self,
        id: &str,
        key: &str,
        text: &str,
        language: &str,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match self.written_in(language) {
            Ok(language) => language,
            Err(refusal) => return refusal,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let Some(index) = further_place(open.session.document(), id, key) else {
            return refused(commands::Refusal::NoFurtherDescription.code());
        };
        match open
            .session
            .set_description_text(&open.view, id, index, text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the node `id`'s further description `key`, its SACM id,
    /// with every language it holds (W99, #1364): one SACM edit and one
    /// undo step. `AF-EDIT-136` where `key` is no further description of
    /// the node now, as [`Core::set_description_text`] says.
    pub fn remove_description(&mut self, id: &str, key: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let Some(index) = further_place(open.session.document(), id, key) else {
            return refused(commands::Refusal::NoFurtherDescription.code());
        };
        match open.session.remove_description(&open.view, id, index) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// The topic written in the interface language, unchecked, as
    /// [`Core::set_text`].
    pub fn set_pattern_text(&mut self, topic: contract::PatternTopic, text: &str) -> EditResult {
        let language = self.language.clone();
        self.set_pattern_text_as(topic, text, &language, false)
    }

    /// [`Core::set_pattern_text_as`], `language` checked to be one of the
    /// case's two.
    pub fn set_pattern_text_in(
        &mut self,
        topic: contract::PatternTopic,
        text: &str,
        language: &str,
    ) -> EditResult {
        self.set_pattern_text_as(topic, text, language, true)
    }

    /// Sets the topic `topic` of the open pattern's description to `text`
    /// (W77) in `language`, one of the two ([`Core::edit_languages`]; else
    /// `AF-EDIT-127`): a topic held in several languages into its value in
    /// it, or a new one, as a statement is set (W17, LG1); the name taking
    /// it (LG6); the identifier and the version in none. Refused with
    /// `AF-EDIT-090` in a case. Like `set_text`, it takes no revision: the
    /// description of the file open is set.
    ///
    /// With `checked` false, `language` is written without that check: the
    /// interface language the page writes in until it chooses (LG2).
    fn set_pattern_text_as(
        &mut self,
        topic: contract::PatternTopic,
        text: &str,
        language: &str,
        checked: bool,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match topic {
            contract::PatternTopic::Name if !checked => Ok(self.kept_name_language(None)),
            _ if !checked => Ok(language.to_owned()),
            contract::PatternTopic::Identifier | contract::PatternTopic::Version => {
                Ok(language.to_owned())
            }
            // The name is the first root's (W77).
            contract::PatternTopic::Name => {
                let held = self.open.as_ref().and_then(|open| {
                    let root = open.session.document().roots().next()?;
                    root.name()?.lang().map(str::to_owned)
                });
                self.name_written_in(held, language)
            }
            _ => self.written_in(language),
        };
        let language = match language {
            Ok(language) => language,
            Err(refusal) => return refusal,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .session
            .set_pattern_text(convert::pattern_topic(topic), text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Declares `token`, a token in curly brackets the open pattern's texts
    /// use, a parameter of the pattern (W79; TP5): an abstract term written
    /// so, with `definition` when not empty, in the file's first glossary,
    /// or in one made for it named `new_package_name`, the interface's word
    /// for a glossary. `Applied` with the term as its element. Refused with
    /// `AF-EDIT-091` in a case, `AF-EDIT-092` for what is not one token,
    /// `AF-EDIT-093` for a token a term is written as already. Like
    /// `set_text`, it takes no revision: a token is declared by what it
    /// says, whatever changed since.
    pub fn declare_parameter(
        &mut self,
        token: &str,
        definition: &str,
        new_package_name: &str,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .session
            .declare_parameter(token, definition, new_package_name)
        {
            Ok((declared, record)) => self.changed(&record, Some(declared.term)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// What Use pattern… asks of the pattern file whose text is `text`
    /// (W80, W81; TP11), its texts in the interface language: `Form`, or
    /// `Refused` with `AF-EDIT-094` for a text that is not a pattern file
    /// read strictly, and `AF-EDIT-095` to `AF-EDIT-100` for a pattern no
    /// use can be made of. Nothing need be open.
    pub fn pattern_form(&self, text: &str) -> contract::PatternFormResult {
        let refused = |code: &str| contract::PatternFormResult::Refused {
            code: code.to_owned(),
        };
        let Ok(read) = xmi::read(
            text.as_bytes(),
            &ReadOptions::default().with_mode(Mode::Strict),
        ) else {
            return refused(commands::Refusal::NotAPattern.code());
        };
        match commands::pattern_form(read.document(), &self.language) {
            Ok(form) => contract::PatternFormResult::Form {
                form: Box::new(convert::pattern_form(form)),
            },
            Err(refusal) => refused(refusal.code()),
        }
    }

    /// What Instantiate… on the node `id` of the open case asks (pattern
    /// templates plan, T10; TP17): the Goal the branch hangs from, and the
    /// form of the pattern the branch would make once moved into a pattern
    /// package, its texts in the interface language. Its elements keep the
    /// case's ids, so the answers name them as `use_pattern` and
    /// `pattern_preview` with `instantiate` read them. Nothing changes.
    pub fn instantiate_form(&self, id: &str) -> contract::InstantiateFormResult {
        let refused = |code: &str| contract::InstantiateFormResult::Refused {
            code: code.to_owned(),
        };
        let Some(open) = self.open.as_ref() else {
            return refused(NOTHING_OPEN);
        };
        if open.architecture {
            return refused(ARCHITECTURE_READ_ONLY);
        }
        let (goal, pattern) =
            match commands::branch_pattern(open.session.document(), &open.view, id) {
                Ok(made) => made,
                Err(commands::AddError::Refused(refusal)) => return refused(refusal.code()),
                Err(commands::AddError::Edit(_)) => return refused(NOT_MADE),
            };
        match commands::pattern_form(&pattern, &self.language) {
            Ok(form) => contract::InstantiateFormResult::Form {
                goal,
                form: Box::new(convert::pattern_form(form)),
            },
            Err(refusal) => refused(refusal.code()),
        }
    }

    /// What the Patterns panel shows of the pattern file whose text is
    /// `text` (TP9): its name, identifier, version and intent in the
    /// interface language, its problem list as it would be opened, why Use
    /// pattern… would refuse it, and a digest of its content as a copy
    /// compares it (TP14). `Refused` with `AF-EDIT-094` for a text that is
    /// not a pattern file read strictly. Nothing need be open, and nothing
    /// open changes.
    pub fn pattern_summary(&self, text: &str) -> contract::PatternSummaryResult {
        let not_a_pattern = || contract::PatternSummaryResult::Refused {
            code: commands::Refusal::NotAPattern.code().to_owned(),
        };
        let Ok(output) = xmi::read(
            text.as_bytes(),
            &ReadOptions::default().with_mode(Mode::Strict),
        ) else {
            return not_a_pattern();
        };
        let read = output.diagnostics().to_vec();
        let document = output.into_document();
        let Some(file) = af_gsn::pattern::pattern(&document, &self.language) else {
            return not_a_pattern();
        };
        let view = view::view(&document, &self.language);
        let listed = af_problems::problems(&read, &document, &view);
        let list = problem_list(listed, &document, &view, 0, &af_review::Review::new());
        let intent = file
            .text(af_gsn::pattern::PatternTopic::Intent)
            .map(str::to_owned);
        let language_of = |topic| af_gsn::pattern::topic_language(&document, topic, &self.language);
        contract::PatternSummaryResult::Summary {
            summary: Box::new(contract::PatternSummary {
                name: file.name,
                identifier: file.identifier,
                version: file.version,
                intent,
                name_language: language_of(af_gsn::pattern::PatternTopic::Name),
                intent_language: language_of(af_gsn::pattern::PatternTopic::Intent),
                problems: list.problems,
                counts: list.counts,
                unusable: commands::pattern_form(&document, &self.language)
                    .err()
                    .map(|refusal| refusal.code().to_owned()),
                content: recovery::digest(commands::content_key(&document).as_bytes()),
            }),
        }
    }

    /// What the use of the pattern whose file text is `text` that `ask`
    /// says would leave (W80: the dialog's preview), made on a copy of the
    /// document: the Goal's branch, laid out, with the nodes it adds marked.
    /// Nothing of the case, its revision or its diagram changes. Refused as
    /// [`Core::use_pattern`] refuses, the revision aside, and with
    /// `AF-EDIT-007` when nothing is open or the fonts are not handed in.
    pub fn pattern_preview(
        &mut self,
        text: &str,
        ask: &contract::PatternUseAsk,
    ) -> contract::PatternPreview {
        let refused = |code: &str| contract::PatternPreview::Refused {
            code: code.to_owned(),
        };
        let fallback = self.fallback();
        let (Some(open), Some(engine)) = (self.open.as_ref(), self.engine.as_mut()) else {
            return refused(NOTHING_OPEN);
        };
        if open.architecture && ask.goal.is_none() {
            return refused(ARCHITECTURE_READ_ONLY);
        }
        let values: Vec<af_session::PatternValue> =
            ask.values.iter().map(convert::pattern_value).collect();
        let balls: Vec<af_session::PatternBall> =
            ask.balls.iter().map(convert::pattern_ball).collect();
        let choices: Vec<af_session::PatternChoice> =
            ask.choices.iter().map(convert::pattern_choice).collect();
        let previewed = if ask.instantiate {
            open.session.preview_instantiate(
                &open.view,
                ask.goal.as_deref().unwrap_or_default(),
                &values,
                &balls,
                &choices,
                &self.language,
            )
        } else {
            open.session.preview_pattern(
                &open.view,
                text,
                None,
                ask.goal.as_deref(),
                open.package.as_deref(),
                &values,
                &balls,
                &choices,
                ask.take_statement,
                &self.language,
                // The case's two, with the second chosen (#1322).
                &fallback,
            )
        };
        let (document, used) = match previewed {
            Ok(previewed) => previewed,
            Err(commands::AddError::Refused(refusal)) => return refused(refusal.code()),
            Err(commands::AddError::Edit(_)) => return refused(NOT_MADE),
        };
        let after = view::view(&document, &self.language);
        let branch = view::branch(&after, &used.top);
        let before: std::collections::HashSet<&str> = open
            .view
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect();
        let added = branch
            .nodes
            .iter()
            .filter(|node| !before.contains(node.id.as_str()))
            .map(|node| node.id.clone())
            .collect();
        let lines_before: std::collections::HashSet<&str> = open
            .view
            .edges
            .iter()
            .map(|edge| edge.relationship.as_str())
            .collect();
        let mut added_lines: Vec<String> = branch
            .edges
            .iter()
            .filter(|edge| !lines_before.contains(edge.relationship.as_str()))
            .map(|edge| edge.relationship.clone())
            .collect();
        added_lines.dedup();
        let changed = ask
            .goal
            .iter()
            .filter(|_| ask.take_statement && !ask.instantiate)
            .cloned()
            .collect();
        let mut laid = engine.layout(&branch);
        if engine.wants_faces() {
            return refused(contract::FACES_WANTED);
        }
        mark_terms(engine, &document, &branch, &self.language, &mut laid);
        // A term's width wants them as a text does (#1124).
        if engine.wants_faces() {
            return refused(contract::FACES_WANTED);
        }
        contract::PatternPreview::Preview {
            diagram: Box::new(convert::diagram(&laid)),
            added,
            added_lines,
            changed,
        }
    }

    /// Uses the pattern whose file text is `text` as `ask` says (W80, W81;
    /// TP10 to TP14), as asked at `revision`: on a Goal, or on a new
    /// top-level Goal in the package shown. One command and one undo step;
    /// `Applied` with the Goal that stands for the pattern's top as its
    /// element. Refused with `AF-EDIT-009` for another revision,
    /// `AF-EDIT-088` with no Goal while the architecture view is shown, and
    /// as [`af_session::Session::use_pattern`] refuses.
    pub fn use_pattern(
        &mut self,
        text: &str,
        ask: &contract::PatternUseAsk,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let fallback = self.fallback();
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        if open.architecture && ask.goal.is_none() {
            return refused(ARCHITECTURE_READ_ONLY);
        }
        let values: Vec<af_session::PatternValue> =
            ask.values.iter().map(convert::pattern_value).collect();
        let balls: Vec<af_session::PatternBall> =
            ask.balls.iter().map(convert::pattern_ball).collect();
        let choices: Vec<af_session::PatternChoice> =
            ask.choices.iter().map(convert::pattern_choice).collect();
        let home = open.package.clone();
        let made = if ask.instantiate {
            open.session.instantiate(
                &open.view,
                ask.goal.as_deref().unwrap_or_default(),
                &values,
                &balls,
                &choices,
                &self.language,
            )
        } else {
            open.session.use_pattern(
                &open.view,
                text,
                None,
                ask.goal.as_deref(),
                home.as_deref(),
                &values,
                &balls,
                &choices,
                ask.take_statement,
                &self.language,
                // The case's two, with the second chosen (#1322).
                &fallback,
            )
        };
        match made {
            Ok((used, record)) => self.changed(&record, Some(used.top)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Marks the Goal with SACM id `id` undeveloped, or clears the mark
    /// (W26), as asked at `revision`: asked at another, it is refused
    /// (AF-EDIT-009). `Unchanged` when it was that already.
    pub fn set_undeveloped(&mut self, id: &str, undeveloped: bool, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.set_undeveloped(&open.view, id, undeveloped) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Marks the node with SACM id `id` uninstantiated, or clears the mark
    /// (W54), as asked at `revision`: asked at another, it is refused
    /// (AF-EDIT-009). `Unchanged` when it was that already.
    pub fn set_uninstantiated(
        &mut self,
        id: &str,
        uninstantiated: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .set_uninstantiated(&open.view, id, uninstantiated)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Makes the node with SACM id `id` public, or clears the mark (W67;
    /// modular plan MX16), as asked at `revision`: asked at another, it is
    /// refused (AF-EDIT-009). `Unchanged` when it was that already.
    pub fn set_public(&mut self, id: &str, public: bool, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.set_public(&open.view, id, public) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Marks the Goal with SACM id `id` to be supported by contract, or
    /// clears the mark (W70; modular plan MX18), as asked at `revision`:
    /// asked at another, it is refused (AF-EDIT-009). `Unchanged` when it
    /// was that already.
    pub fn set_supported_by_contract(
        &mut self,
        id: &str,
        supported_by_contract: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .set_supported_by_contract(&open.view, id, supported_by_contract)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Clears the away element `id`'s own identifier, name and statement
    /// (W95, #742), as the problem list of `revision` offered AF-GSN-015's
    /// repair: asked at another revision, it is refused (AF-EDIT-009). What
    /// the diagram draws, the cited element's text, stays; one undo step.
    /// `AF-EDIT-011` for anything but an away element; `Unchanged` when it
    /// gives none.
    pub fn clear_away_text(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.clear_away_text(&open.view, id) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Joins the node `id` by context in place of the support line that
    /// `relationship` draws (W27), as the problem list of `revision` offered:
    /// a repair asked for at another revision is refused (AF-EDIT-009).
    pub fn repair_join(&mut self, id: &str, relationship: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.repair_join(&open.view, id, relationship) {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds the term `term` as context of the node `node` (W44), as asked
    /// at `revision`: asked at another, it is refused (AF-EDIT-009). The new
    /// context is the element answered.
    pub fn add_term_context(&mut self, node: &str, term: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.add_term_context(&open.view, node, term) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Takes back the last command.
    pub fn undo(&mut self) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let relinked = relink_of(open.session.undo_command(), true);
        match open.session.undo() {
            Some(record) => {
                rename_linked(open, &relinked);
                self.changed(&record, None)
            }
            None => refused(NOTHING_TO_DO),
        }
    }

    /// Makes again the last command undo took back.
    pub fn redo(&mut self) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let relinked = relink_of(open.session.redo_command(), false);
        match open.session.redo() {
            Some(record) => {
                rename_linked(open, &relinked);
                self.changed(&record, None)
            }
            None => refused(NOTHING_TO_DO),
        }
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

    /// What Edit ▸ Undo and Redo would do. Both false when nothing is open.
    pub fn history(&self) -> History {
        let Some(open) = self.open.as_ref() else {
            return History {
                revision: self.revision,
                ..History::default()
            };
        };
        History {
            revision: self.revision,
            can_undo: open.session.can_undo().is_some(),
            can_redo: open.session.can_redo().is_some(),
            modified: open.case().is_modified(),
            proposal: open.proposed.as_ref().map(|proposed| proposed.id.clone()),
            review_modified: open.review_modified(),
            review_revision: open.review.revision(),
            pattern: af_gsn::pattern::pattern(open.session.document(), &self.language).map(
                |file| {
                    convert::pattern_file(file, open.session.document(), &open.view, &self.language)
                },
            ),
            rebasing: u32::try_from(open.review.waiting()).unwrap_or(u32::MAX),
            read_only: open.read_only.then(|| gsn_metamodel::READ_ONLY.to_owned()),
        }
    }

    /// The review as a report (RR1), saved with the case's file `file` at
    /// `saved_at` (milliseconds since 1970, by the shell's clock). The open
    /// proposal is written as it stands. Nothing is marked saved.
    ///
    /// A proposal waiting to be made again on the case (RS6) is written
    /// against the case it was made against: a shell that makes them in
    /// slices makes them again first ([`Core::settle_proposals`]).
    pub fn write_review(&self, file: &str, saved_at: f64) -> contract::ReviewWrite {
        let Some(open) = self.open.as_ref() else {
            return contract::ReviewWrite::Refused {
                code: SAVE_NOTHING_OPEN.to_owned(),
            };
        };
        let version = af_sccg::built_in()
            .map(|catalogue| catalogue.sccg_version.clone())
            .unwrap_or_default();
        let case = open.case().document();
        let bytes = af_review::report::write(&open.review, case, file, &version, saved_at);
        // Read back before it is given out, as the case's write is (S1): a
        // report that would not open again is never marked saved.
        let reads = af_sccg::built_in().is_ok_and(|catalogue| {
            let view = open.linked.view(case, &self.language);
            af_review::report::read(
                &bytes,
                af_review::Case {
                    document: case,
                    view: &view,
                    catalogue,
                },
            )
            .is_ok()
        });
        match String::from_utf8(bytes) {
            Ok(json) if reads => contract::ReviewWrite::Written {
                review_revision: open.review.revision(),
                json,
            },
            _ => contract::ReviewWrite::Refused {
                code: REVIEW_NOT_WRITTEN.to_owned(),
            },
        }
    }

    /// What the export dialog offers to split the diagram shown at (X2):
    /// the stem of the files' names for the case's file `file`, and the
    /// nodes [`af_export::split::can_cut`] allows, none in an architecture
    /// view (contracts plan CA9). `None` when nothing is open.
    pub fn export_split_offer(&self, file: &str) -> Option<contract::ExportSplitOffer> {
        let open = self.open.as_ref()?;
        if open.architecture {
            return Some(contract::ExportSplitOffer {
                stem: af_export::case_stem(file),
                cuts: Vec::new(),
            });
        }
        let shown = open
            .package
            .as_deref()
            .and_then(|id| shown_view(open.session.document(), &open.view, id, &self.language));
        let view = shown.as_ref().unwrap_or(&open.view);
        Some(contract::ExportSplitOffer {
            stem: af_export::case_stem(file),
            cuts: af_export::split::cuttable_ids(view),
        })
    }

    /// File ▸ Export ▸ Diagram as SVG… (X1 of
    /// `docs/roadmap/diagram-export.md`), its faces not yet embedded: the
    /// diagram shown, or every argument package, drawn as the canvas draws
    /// it (DX2), in `request`'s look and words, with what each face draws.
    /// `af_export::pack` embeds the faces: the desktop at once, after the
    /// core is let go, and the browser in the module it loads on the first
    /// export (DX3). Nothing of the case changes.
    ///
    /// # Errors
    ///
    /// The `AF-EXPORT-*` code of why not: nothing is open or the fonts have
    /// not been handed in (`AF-EXPORT-001`), a proposal is shown, which is
    /// not the case (`AF-EXPORT-002`), every module was asked of a case
    /// with none (`AF-EXPORT-004`), text shapes beyond what a subset of
    /// its face carries (`AF-EXPORT-006`), the diagram was asked to be split
    /// at a node it cannot be cut at (`AF-EXPORT-009`), or a split was asked
    /// of every module (`AF-EXPORT-010`).
    pub fn export_svg(
        &mut self,
        request: &contract::SvgExport,
    ) -> Result<af_export::Export, &'static str> {
        // The argument packages and the contract modules (R30), depth first
        // in document order, as the Case Explorer lists them, and the
        // architecture view of each module of modules after its argument
        // view, if it has one (CA9).
        let modules: Vec<(String, bool)> = match request.scope {
            contract::ExportScope::Shown => Vec::new(),
            contract::ExportScope::Modules => export_views(self.packages()),
        };
        let (Some(open), Some(engine)) = (self.open.as_ref(), self.engine.as_mut()) else {
            return Err(EXPORT_NOTHING_OPEN);
        };
        if open.proposed.is_some() {
            return Err(EXPORT_PROPOSAL_SHOWN);
        }
        if request.scope == contract::ExportScope::Modules && modules.is_empty() {
            return Err(EXPORT_NO_MODULES);
        }
        if request.scope == contract::ExportScope::Modules && request.split.is_some() {
            return Err(EXPORT_SPLIT_MODULES);
        }
        let document = open.session.document();
        let theme = match request.theme {
            contract::ExportTheme::Light => af_layout::svg::Theme::Light,
            contract::ExportTheme::Dark => af_layout::svg::Theme::Dark,
        };
        let words = &request.words;
        let stem = af_export::case_stem(&request.file);
        let module_name = |id: &str| module_name(document, id, words);
        let language = self.language.clone();
        // The view of `package`, or of the whole case when it is none or no
        // longer an argument package, as the canvas then shows it, and the
        // package it is of.
        let view_of = |package: Option<&str>| {
            let shown = package.and_then(|id| shown_view(document, &open.view, id, &language));
            let package = package.filter(|_| shown.is_some()).map(str::to_owned);
            (shown, package)
        };
        // The architecture view of `package`, or of the whole case (CA9),
        // derived as the canvas derives it.
        let architecture_of = |package: Option<&str>| {
            af_gsn::architecture::architecture(document, &open.view, package, &language)
                .unwrap_or_default()
        };
        // `view` drawn, titled as `package`'s diagram or the whole case's,
        // or as a fragment of it named `fragment`, with the off-diagram
        // decorators `marks` (X2); or `architecture` drawn, `view` being
        // its view.
        let mut draw = |view: &View,
                        package: Option<&str>,
                        marks: &[af_layout::OffDiagram],
                        fragment: Option<&str>,
                        architecture: Option<&af_gsn::architecture::Architecture>|
         -> Result<af_export::Unpacked, &'static str> {
            let laid = if let Some(architecture) = architecture {
                engine.layout_architecture(architecture)
            } else {
                let mut laid = if marks.is_empty() {
                    engine.layout(view)
                } else {
                    engine.layout_split(view, marks)
                };
                if !engine.wants_faces() {
                    mark_terms(engine, document, view, &language, &mut laid);
                }
                laid
            };
            if engine.wants_faces() {
                return Err(contract::FACES_WANTED);
            }
            let (title, _) = diagram_title(document, package, architecture.is_some(), words);
            let title = match fragment {
                Some(name) => af_export::fill(
                    &words.fragment_title,
                    &[("title", &title), ("fragment", name)],
                ),
                None => title,
            };
            let description = diagram_description(&laid, architecture.is_some(), words);
            let nodes: std::collections::HashMap<&str, &view::Node> = view
                .nodes
                .iter()
                .map(|node| (node.id.as_str(), node))
                .collect();
            let picture = af_export::picture(
                engine,
                &laid,
                theme,
                &af_layout::svg::Words {
                    title: &title,
                    description: &description,
                    language: &language,
                },
                &words.notice,
                |node| {
                    nodes
                        .get(node.id.as_str())
                        .and_then(|node| af_export::node_title(node))
                },
            )
            .map_err(af_export::Refusal::code)?;
            Ok(picture.unpacked())
        };
        match (request.scope, &request.split) {
            (contract::ExportScope::Shown, None) if open.architecture => {
                let architecture = architecture_of(open.package.as_deref());
                let file = draw(
                    &architecture.as_view(),
                    open.package.as_deref(),
                    &[],
                    None,
                    Some(&architecture),
                )?;
                Ok(af_export::Export::Svg {
                    name: format!("{stem}.svg"),
                    file: Box::new(file),
                })
            }
            (contract::ExportScope::Shown, None) => {
                let (shown, package) = view_of(open.package.as_deref());
                let view = shown.as_ref().unwrap_or(&open.view);
                Ok(af_export::Export::Svg {
                    name: format!("{stem}.svg"),
                    file: Box::new(draw(view, package.as_deref(), &[], None, None)?),
                })
            }
            // An architecture view is not split: it has no node to cut at.
            (_, Some(_)) if open.architecture => Err(EXPORT_NOT_A_CUT),
            // The diagram shown, split at the nodes the user picked (X2):
            // `<case>-<n>.svg` for each fragment, in one `.zip`.
            (_, Some(split)) => {
                let (shown, package) = view_of(open.package.as_deref());
                let view = shown.as_ref().unwrap_or(&open.view);
                let cuts: Vec<&str> = split.cuts.iter().map(|cut| cut.node.as_str()).collect();
                let fragments =
                    af_export::split::split(view, &cuts).map_err(|_| EXPORT_NOT_A_CUT)?;
                let names: Vec<&str> = std::iter::once(split.first.as_str())
                    .chain(split.cuts.iter().map(|cut| cut.name.as_str()))
                    .collect();
                let mut files: Vec<(String, af_export::Unpacked)> = Vec::new();
                for (n, fragment) in fragments.iter().enumerate() {
                    let marks: Vec<af_layout::OffDiagram> = fragment
                        .marks
                        .iter()
                        .map(|mark| af_layout::OffDiagram {
                            node: mark.node.clone(),
                            up: mark.up,
                            label: mark
                                .fragments
                                .iter()
                                .map(|&other| names[other])
                                .collect::<Vec<_>>()
                                .join(&words.separator),
                        })
                        .collect();
                    let file = draw(
                        &fragment.view,
                        package.as_deref(),
                        &marks,
                        Some(names[n]),
                        None,
                    )?;
                    files.push((format!("{stem}-{}.svg", n + 1), file));
                }
                Ok(af_export::Export::Zip {
                    name: format!("{stem}.zip"),
                    files,
                })
            }
            (contract::ExportScope::Modules, None) => {
                let mut files: Vec<(String, af_export::Unpacked)> = Vec::new();
                for (id, architecture) in &modules {
                    let file = if *architecture {
                        let architecture = architecture_of(Some(id));
                        draw(
                            &architecture.as_view(),
                            Some(id),
                            &[],
                            None,
                            Some(&architecture),
                        )?
                    } else {
                        let (shown, package) = view_of(Some(id));
                        let view = shown.as_ref().unwrap_or(&open.view);
                        draw(view, package.as_deref(), &[], None, None)?
                    };
                    let stem = af_export::file_stem(&module_name(id))
                        .or_else(|| af_export::file_stem(&words.unnamed_module))
                        .unwrap_or_else(|| "module".to_owned());
                    // `<module>-architecture.svg` beside `<module>.svg`.
                    let stem = if *architecture {
                        format!("{stem}-architecture")
                    } else {
                        stem
                    };
                    let name = af_export::unique_name(
                        &stem,
                        "svg",
                        files.iter().map(|(name, _)| name.as_str()),
                    );
                    files.push((name, file));
                }
                Ok(af_export::Export::Zip {
                    name: format!("{stem}.zip"),
                    files,
                })
            }
        }
    }

    /// File ▸ Export ▸ Interactive Diagram… (X3 of
    /// `docs/roadmap/diagram-export.md`), its faces not yet embedded: the
    /// diagram shown as one HTML page, `<case>.html`, with `request`'s
    /// viewer and words: the drawing of [`Core::export_svg`] as data
    /// (DX11), each node's details and the argument's outline, which the
    /// viewer reads (DX13, DX22); and what `request.reading` lets readers
    /// see (X4): the descriptions, the glossary's terms the diagrams use,
    /// every other argument package and contract module (R30) as a view of
    /// its own, and each node's SACM class and declaration. `af_export::pack` embeds the faces and
    /// writes the page, as for an SVG. Nothing of the case changes.
    ///
    /// With `request.kit`, File ▸ Export ▸ Diagram for a Website… (X5): the
    /// same views and reading as the website kit, `<case>.zip`, its viewer
    /// the module `request.viewer` hands in (`af_export::kit`).
    ///
    /// # Errors
    ///
    /// As [`Core::export_svg`]: `AF-EXPORT-001`, `AF-EXPORT-002` and
    /// `AF-EXPORT-006`; and `AF-EXPORT-011` for a viewer the page cannot
    /// hold.
    pub fn export_page(
        &mut self,
        request: &contract::PageExport,
    ) -> Result<af_export::Export, &'static str> {
        let reading = request.reading;
        // The argument packages and the contract modules (R30), depth first
        // in document order, as the Case Explorer lists them: each a view of
        // its own with modules on, as every module's SVG export has them.
        // A module of modules' architecture view is a view too (CA9).
        let packages: Vec<(String, bool)> = if reading.modules {
            export_views(self.packages())
        } else {
            Vec::new()
        };
        // X7: the problem list at this revision and the evidence register,
        // as the panels have them, when chosen. The list is the app's, its
        // filters aside: it holds the CSE register's problems while the user
        // has that register's tab on (PL2), as the Problems panel does.
        let problems = if reading.problems {
            self.problems().map(|list| export_problems(list.problems))
        } else {
            None
        };
        let locations = if reading.evidence {
            self.evidence().map(|register| {
                register
                    .rows
                    .into_iter()
                    .map(|row| {
                        let texts = row
                            .locations
                            .into_iter()
                            .map(|location| {
                                // Of the value shown, as the evidence register has it (#1190).
                                let shown = location.texts.shown.map(|shown| shown as usize);
                                let values = location.texts.values.into_iter();
                                let shown = shown.and_then(|shown| values.into_iter().nth(shown));
                                af_export::page::Location {
                                    text: location.text,
                                    language: shown.and_then(|value| value.lang),
                                }
                            })
                            .collect();
                        (row.id, texts)
                    })
                    .collect()
            })
        } else {
            None
        };
        let (Some(open), Some(engine)) = (self.open.as_ref(), self.engine.as_mut()) else {
            return Err(EXPORT_NOTHING_OPEN);
        };
        if open.proposed.is_some() {
            return Err(EXPORT_PROPOSAL_SHOWN);
        }
        let document = open.session.document();
        let words = &request.words;
        let language = self.language.clone();
        let architecture_of = |package: Option<&str>| {
            af_gsn::architecture::architecture(document, &open.view, package, &language)
                .unwrap_or_default()
        };
        // The diagram shown, then every other argument package's and
        // contract module's, and every other module of modules'
        // architecture view; an architecture view with the architecture it
        // draws.
        type Of<'v> = (
            Option<&'v str>,
            std::borrow::Cow<'v, View>,
            Option<af_gsn::architecture::Architecture>,
        );
        let mut views: Vec<Of<'_>> = Vec::new();
        let main_package = if open.architecture {
            let architecture = architecture_of(open.package.as_deref());
            views.push((
                open.package.as_deref(),
                std::borrow::Cow::Owned(architecture.as_view()),
                Some(architecture),
            ));
            open.package.as_deref()
        } else {
            let shown = open
                .package
                .as_deref()
                .and_then(|id| shown_view(document, &open.view, id, &self.language));
            let package = open.package.as_deref().filter(|_| shown.is_some());
            views.push((
                package,
                shown.map_or(
                    std::borrow::Cow::Borrowed(&open.view),
                    std::borrow::Cow::Owned,
                ),
                None,
            ));
            package
        };
        for (id, architecture) in &packages {
            if Some(id.as_str()) == main_package && *architecture == open.architecture {
                continue;
            }
            if *architecture {
                let architecture = architecture_of(Some(id));
                views.push((
                    Some(id.as_str()),
                    std::borrow::Cow::Owned(architecture.as_view()),
                    Some(architecture),
                ));
            } else if let Some(view) = view::of_package(document, &open.view, id) {
                views.push((Some(id.as_str()), std::borrow::Cow::Owned(view), None));
            }
        }
        let mut drawn = Vec::with_capacity(views.len());
        for (package, view, architecture) in &views {
            let laid = if let Some(architecture) = architecture {
                engine.layout_architecture(architecture)
            } else {
                let mut laid = engine.layout(view);
                if !engine.wants_faces() {
                    mark_terms(engine, document, view, &language, &mut laid);
                }
                laid
            };
            if engine.wants_faces() {
                return Err(contract::FACES_WANTED);
            }
            let title = diagram_title(document, *package, architecture.is_some(), words);
            let description = diagram_description(&laid, architecture.is_some(), words);
            let module = package.map(|id| af_export::page::Module {
                id: id.to_owned(),
                identifier: view::module_identifier(document, id).unwrap_or_else(|| id.to_owned()),
                name: document
                    .get(id)
                    .and_then(|package| package.name().and_then(|name| name.content()))
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned),
            });
            drawn.push((laid, title, description, module));
        }
        let nodes = || views.iter().flat_map(|(_, view, _)| &view.nodes);
        let glossary = reading.glossary.then(|| {
            let found = af_terms::glossary(document, &language);
            let matcher = af_terms::Matcher::new(&found);
            let mut uses = std::collections::HashMap::new();
            for node in nodes() {
                let Some(statement) = node.statement.as_deref() else {
                    continue;
                };
                let found: Vec<(std::ops::Range<usize>, String)> = matcher
                    .find(statement)
                    .into_iter()
                    .map(|occurrence| (occurrence.start..occurrence.end, occurrence.term))
                    .collect();
                if !found.is_empty() {
                    uses.insert(node.id.clone(), found);
                }
            }
            af_export::page::Glossary {
                terms: found
                    .packages
                    .into_iter()
                    .flat_map(|package| package.terms)
                    .map(|term| af_export::page::Term {
                        // Each text's language, as a node's statement has it (#1190).
                        name_language: convert::name_language(document.get(&term.id)),
                        definition_language: af_terms::text::in_language_tag(
                            document,
                            &convert::description_values(document.get(&term.id)),
                            &language,
                        )
                        .map(str::to_owned),
                        id: term.id,
                        kind: match term.kind {
                            af_terms::TermKind::Term => "term",
                            af_terms::TermKind::Expression => "expression",
                        },
                        name: term.name,
                        value: term.value,
                        definition: term.definition,
                    })
                    .collect(),
                uses,
            }
        });
        let sacm = reading.sacm.then(|| {
            nodes()
                .filter_map(|node| {
                    let element = document.get(node.id.as_str())?;
                    Some((
                        node.id.clone(),
                        af_export::page::Sacm {
                            class: element.kind().name().to_owned(),
                            declaration: element
                                .assertion_declaration()
                                .map(|declaration| declaration.as_str().to_owned()),
                        },
                    ))
                })
                .collect()
        });
        let shown: Vec<af_export::page::Shown<'_>> = views
            .iter()
            .zip(&drawn)
            .map(
                |((_, view, architecture), (laid, (title, title_parts), description, module))| {
                    af_export::page::Shown {
                        view,
                        diagram: laid,
                        title,
                        title_parts,
                        description,
                        module: module.clone(),
                        architecture: architecture.is_some(),
                    }
                },
            )
            .collect();
        let Some((main, modules)) = shown.split_first() else {
            return Err(EXPORT_NOTHING_OPEN);
        };
        let viewer = af_export::page::Viewer {
            script: request.viewer.script.clone(),
            style: request.viewer.style.clone(),
        };
        let findings = reading
            .findings
            .then(|| export_findings(document, &open.view, &open.review));
        let reading = af_export::page::Reading {
            descriptions: reading.descriptions,
            glossary,
            sacm,
            locations,
            problems,
            findings,
        };
        let stem = af_export::case_stem(&request.file);
        // The website kit (X5): the same views and reading, as files.
        if let Some(kit) = &request.kit {
            let kit = af_export::kit::kit(
                engine,
                main,
                modules,
                &language,
                &words.notice,
                &viewer,
                &reading,
                &stem,
                &kit.readme,
                &af_export::kit::Unopened {
                    why: &kit.unopened.why,
                    serve: &kit.unopened.serve,
                    command: &kit.unopened.command,
                    open: &kit.unopened.open,
                    instead: &kit.unopened.instead,
                },
            )
            .map_err(af_export::Refusal::code)?;
            return Ok(af_export::Export::Kit {
                name: format!("{stem}.zip"),
                kit: Box::new(kit),
            });
        }
        let page = af_export::page::page(
            engine,
            main,
            modules,
            &language,
            &words.notice,
            &viewer,
            &reading,
        )
        .map_err(af_export::Refusal::code)?;
        Ok(af_export::Export::Html {
            name: format!("{stem}.html"),
            page: Box::new(page),
        })
    }

    /// The bytes of `face` as handed in, which `af_export::pack` subsets
    /// (DX3); `None` before the fonts are.
    pub fn font_bytes(&self, face: af_layout::FaceName) -> Option<&[u8]> {
        self.engine
            .as_ref()
            .map(|engine| engine.fonts().bytes(face))
    }

    /// The review's revision, which goes up with every change to it; `None`
    /// when nothing is open.
    pub fn review_revision(&self) -> Option<u32> {
        self.open.as_ref().map(|open| open.review.revision())
    }

    /// Whether the review holds anything a report would keep: a finding, a
    /// proposal, a mark or a request. `false` when nothing is open. Save
    /// As… writes a review that does beside the case's new file (SG5 of
    /// the agent save plan).
    pub fn review_holds_something(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| !open.review.is_empty())
    }

    /// The shell has saved what [`Core::write_review`] gave at
    /// `review_revision`, at `at` (milliseconds since 1970, by its clock):
    /// the review is saved, until it changes (RR8). `false`, and nothing
    /// marked, when it has changed since.
    pub fn mark_review_saved(&mut self, review_revision: u32, at: f64) -> bool {
        match self.open.as_mut() {
            Some(open) if open.review.revision() == review_revision => {
                open.review_saved = open.review.kept_revision();
                open.review_saved_empty = open.review.is_empty();
                open.review_saved_at = Some(millis(at));
                // SF6: the report saved records the linked files as read
                // now, which a file changed since is then compared with.
                let now = open.review.linked_now().to_vec();
                open.review.set_linked_recorded(now);
                true
            }
            _ => false,
        }
    }

    /// Replaces the review by the one the report `bytes` holds, checked
    /// against the case (RR3, RR4, RR6), at `at`. A proposal open is closed
    /// first; when it cannot be, nothing changes (`AF-REPORT-008`). The
    /// review is then saved: it is the report's.
    pub fn open_review(&mut self, bytes: &[u8], at: f64) -> contract::ReviewOpened {
        self.read_review(bytes, at, true)
    }

    /// As [`Core::open_review`], for a report no file may hold: the
    /// browser's copy of the one File ▸ Save handed over as a second
    /// download (SG5 of the agent save plan). The review brought back has
    /// changes not saved, so its usual protections hold (RR8): the status
    /// bar, the closing question and the recovery copy.
    pub fn open_review_unsaved(&mut self, bytes: &[u8], at: f64) -> contract::ReviewOpened {
        self.read_review(bytes, at, false)
    }

    fn read_review(&mut self, bytes: &[u8], at: f64, saved: bool) -> contract::ReviewOpened {
        let refused = |code: &str, arguments: Vec<String>| contract::ReviewOpened::Refused {
            code: code.to_owned(),
            arguments,
        };
        let Some(open) = self.open.as_ref() else {
            return refused(NOTHING_OPEN, Vec::new());
        };
        let Ok(catalogue) = af_sccg::built_in() else {
            return refused(REVIEW_UNAVAILABLE, Vec::new());
        };
        // Read first, against the case: a report that does not read leaves
        // the review, and any proposal open, as they are.
        let read = {
            let case = open.case().document();
            let view = open.linked.view(case, &self.language);
            af_review::report::read_saved(
                bytes,
                af_review::Case {
                    document: case,
                    view: &view,
                    catalogue,
                },
            )
        };
        let (kept, saved_at) = match read {
            Ok(read) => read,
            Err(refusal) => return refused(refusal.code, refusal.arguments),
        };
        if open.proposed.is_some() {
            if !self.closed(at) {
                return refused(REVIEW_NOT_REPLACED, Vec::new());
            }
            self.show(None);
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN, Vec::new());
        };
        let document = open.session.document().clone();
        open.review.replace(kept, &document);
        retake(open);
        // The review is another: what a session filed is in it or not as
        // the report says, and an id may be another finding's.
        open.sessions = agent::Sessions::default();
        if saved {
            open.review_saved = open.review.kept_revision();
            open.review_saved_empty = open.review.is_empty();
            // Saved when the report says it was, by the clock that saved it.
            open.review_saved_at = Some(millis(saved_at));
        } else {
            // Taking it in was a change, which moved the review's revision
            // on from the one last saved: it has changes not saved, and no
            // time it was saved.
            open.review_saved_at = None;
        }
        open.problems = None;
        let case = af_review::Case {
            document: &document,
            view: &open.view,
            catalogue,
        };
        let review = &open.review;
        let (mut stale, mut orphaned) = (0, 0);
        let states = review
            .findings()
            .iter()
            .map(|finding| review.state(case, finding))
            .chain(
                review
                    .marks()
                    .iter()
                    .map(|mark| review.mark_state(case, mark)),
            );
        for state in states {
            match state {
                af_review::State::Stale(_) => stale += 1,
                af_review::State::Orphaned => orphaned += 1,
                af_review::State::Current => {}
            }
        }
        // Each distinct case a proposal was made against compared once.
        let now = review.case_now(&document);
        stale += review
            .proposals()
            .iter()
            .filter(|proposal| {
                proposal.status == af_review::ProposalStatus::Open
                    && review.state_now(proposal, &now) == af_review::ProposalState::Stale
            })
            .count();
        contract::ReviewOpened::Opened {
            revision: self.revision,
            review_revision: review.revision(),
            findings: count(review.findings().len()),
            marks: count(review.marks().len()),
            proposals: count(review.proposals().len()),
            stale: count(stale),
            orphaned: count(orphaned),
        }
    }

    /// The open document as SACM 2.3 XMI, by libSACM's strict save, which
    /// checks that the output is schema-valid. The bytes are read back by a
    /// strict read and given out only if they are the document (S1): a
    /// writer fault never reaches the disk. Nothing is marked saved.
    pub fn write(&mut self) -> WriteResult {
        let revision = self.revision;
        let Some(open) = self.open.as_mut() else {
            return write_refused(SAVE_NOTHING_OPEN);
        };
        // A GSN Metamodel file is never saved over (GF-1, GM1 b).
        if open.read_only {
            return write_refused(gsn_metamodel::SAVE_READ_ONLY);
        }
        // The case, never a proposal (PP8).
        match checked_xmi(open.case().document()) {
            Ok(xmi) => {
                open.written = Some((revision, recovery::digest(xmi.as_bytes())));
                WriteResult::Written { revision, xmi }
            }
            Err(code) => write_refused(code),
        }
    }

    /// [`Core::write`], with each `href` whose document part is a `from` of
    /// `documents` rewritten to name its `to` (module files plan SF8): what
    /// the desktop writes to another folder, so that each `href` names the
    /// same file from there. The case itself is not changed until
    /// [`Core::mark_saved_relinked`]. Refused with AF-SAVE-011 while a
    /// proposal is open, and with AF-SAVE-012 when an `href` that no edit
    /// rewrites (a proxy's, or an expression's) names a `from`
    /// ([`Core::relink_blocked`]). Refused with AF-SAVE-013 for a file open
    /// read-only, as [`Core::write`] is (GF-1).
    pub fn write_relinked(&mut self, documents: &[contract::Relinked]) -> WriteResult {
        let revision = self.revision;
        let Some(open) = self.open.as_mut() else {
            return write_refused(SAVE_NOTHING_OPEN);
        };
        // Nor to another folder (GF-1, GM1 b).
        if open.read_only {
            return write_refused(gsn_metamodel::SAVE_READ_ONLY);
        }
        if open.proposed.is_some() {
            return write_refused(SAVE_RELINK_IN_PROPOSAL);
        }
        let documents = relinked_of(documents);
        let mut document = open.session.document().clone();
        if relink_blocked(&document, &documents).is_some() {
            return write_refused(SAVE_LINKED_NOT_REWRITTEN);
        }
        if af_session::relinked(&mut document, &documents).is_err() {
            return write_refused(SAVE_LINKED_NOT_NAMED);
        }
        match checked_xmi(&document) {
            Ok(xmi) => {
                open.written = Some((revision, recovery::digest(xmi.as_bytes())));
                WriteResult::Written { revision, xmi }
            }
            Err(code) => write_refused(code),
        }
    }

    /// What File ▸ Import GSN Metamodel File… shows of the file open
    /// read-only first (GSN Metamodel files plan, GF-2, GM5): what refuses
    /// it, and each choice and away context, carried one way each, its
    /// texts in the interface language. Refused with `AF-IMPORT-007` when
    /// no GSN Metamodel file is open.
    pub fn import_questions(&self) -> contract::ImportQuestions {
        match self.open.as_ref().filter(|open| open.read_only) {
            Some(open) => gsn_metamodel::questions(open.case().document(), &self.language),
            None => contract::ImportQuestions::Refused {
                code: gsn_metamodel::IMPORT_NOTHING.to_owned(),
            },
        }
    }

    /// The GSN Metamodel file open read-only imported into a SACM 2.3 case
    /// (GF-2, GM5, GM6), as XMI that reads back strictly as the case made,
    /// for the shell to write to a new file the user names, never the file
    /// open, and then open. The file open, and what it shows, are not
    /// changed; refused, nothing is made. Refused with `AF-IMPORT-007` when
    /// no GSN Metamodel file is open.
    pub fn import_gsn_metamodel(&self) -> contract::ImportResult {
        match self.open.as_ref().filter(|open| open.read_only) {
            Some(open) => gsn_metamodel::import(open.case().document(), &self.language),
            None => contract::ImportResult::Refused {
                refusals: vec![contract::ImportRefusal {
                    code: gsn_metamodel::IMPORT_NOTHING.to_owned(),
                    element: String::new(),
                    detail: None,
                }],
            },
        }
    }

    /// The file of `documents`, a `from`, that an `href` of a proxy or an
    /// expression names, which no edit rewrites (SF8): a save to another
    /// folder that would name it anew is refused for it (AF-SAVE-012).
    pub fn relink_blocked(&self, documents: &[contract::Relinked]) -> Option<String> {
        let open = self.open.as_ref()?;
        relink_blocked(open.session.document(), &relinked_of(documents))
    }

    /// The shell has saved what [`Core::write_relinked`] gave at `revision`
    /// for `documents`: the case's `href`s are rewritten as written, as one
    /// command undo takes back, the linked files read are kept under their
    /// new document parts, and the document is saved. `false`, and nothing
    /// changed, when the document has changed since, a proposal is open or
    /// the file is open read-only (GF-1). Saved at `at`, as
    /// [`Core::mark_saved`].
    pub fn mark_saved_relinked(
        &mut self,
        revision: u32,
        documents: &[contract::Relinked],
        at: f64,
    ) -> bool {
        let documents = relinked_of(documents);
        let record = match self.open.as_mut() {
            Some(open)
                if revision == self.revision && open.proposed.is_none() && !open.read_only =>
            {
                match open.session.relink(&documents) {
                    Ok(record) => {
                        rename_linked(open, &documents);
                        record
                    }
                    Err(_) => return false,
                }
            }
            _ => return false,
        };
        if let Some(record) = record {
            self.changed(&record, None);
            if let Some(open) = self.open.as_mut() {
                open.written = open
                    .written
                    .take()
                    .map(|(_, digest)| (self.revision, digest));
            }
        }
        self.mark_saved(self.revision, at)
    }

    /// The shell has saved what [`Core::write`] gave at `revision`, at `at`
    /// (milliseconds since 1970, by its clock): the document is now saved,
    /// until it changes, and what was written is what its file holds.
    /// `false`, and nothing marked, when the document has changed since (a
    /// revision other than the one written) or nothing is open.
    pub fn mark_saved(&mut self, revision: u32, at: f64) -> bool {
        match self.open.as_mut() {
            Some(open) if revision == self.revision => {
                open.case_mut().mark_saved();
                open.case_saved_at = Some(millis(at));
                open.no_file = false;
                if let Some((_, written)) = open.written.take_if(|(at, _)| *at == revision) {
                    open.base = written;
                }
                true
            }
            _ => false,
        }
    }

    /// A recovery copy of the open document, the file `name`, written at
    /// `written_at` (milliseconds since 1970, by the shell's clock): the
    /// bytes to keep while it has changes that are not saved, or `Remove`
    /// once it is in its saved state (R1, R3). The document is written by
    /// the checked write (S1), so a copy restores to the document.
    pub fn recovery_copy(&self, name: &str, written_at: f64) -> RecoveryCopy {
        let Some(open) = self.open.as_ref() else {
            return RecoveryCopy::Refused {
                code: RECOVER_NOTHING_OPEN.to_owned(),
            };
        };
        // GF-1: the copy found holds another file's changes, refused: it is
        // neither written over nor removed.
        if open.copy_held {
            return RecoveryCopy::Refused {
                code: RECOVER_INTO_READ_ONLY.to_owned(),
            };
        }
        // Kept while the document or the review has changes that are not
        // saved (RR8): a review saved to a report is kept there.
        // A review that holds nothing has nothing a copy could give back.
        if !open.case().is_modified() && (!open.review_modified() || open.review.is_empty()) {
            return RecoveryCopy::Remove {
                revision: self.revision,
            };
        }
        // Each proposal saying whether it is current against the case kept
        // (PP11).
        let review =
            (!open.review.is_empty()).then(|| open.review.kept(open.case().document(), written_at));
        // A file open read-only (GF-1) is never changed, so its copy holds
        // the review alone: the document is the file's, which a strict
        // write would refuse.
        let xmi = if open.read_only {
            Ok(String::new())
        } else {
            checked_xmi(open.case().document())
        };
        let copy = xmi.ok().and_then(|xmi| {
            recovery::Envelope::new(
                name,
                &open.base,
                written_at,
                xmi,
                review,
                open.linked.digests(),
            )
            .to_json()
        });
        match copy {
            // One larger than is read is not kept: it would be set aside.
            Some(copy)
                if !u64::try_from(copy.len()).is_ok_and(|length| length <= RECOVERY_BYTES_MAX) =>
            {
                RecoveryCopy::Refused {
                    code: RECOVER_TOO_LARGE.to_owned(),
                }
            }
            Some(copy) => RecoveryCopy::Keep {
                revision: self.revision,
                copy,
            },
            None => RecoveryCopy::Refused {
                code: RECOVER_NOT_WRITTEN.to_owned(),
            },
        }
    }

    /// What the recovery copy in `copy`, found for the file just opened, is:
    /// one to offer, with whether the file still holds the content its
    /// changes began from (R6), or one that cannot be read (R7).
    pub fn read_recovery(&self, copy: &[u8]) -> FoundRecovery {
        let Some(open) = self.open.as_ref() else {
            return FoundRecovery::Unreadable {
                code: RECOVER_NOTHING_OPEN.to_owned(),
            };
        };
        match read_copy(copy, open.read_only) {
            Ok((envelope, _)) => FoundRecovery::Found {
                base_matches: envelope.base == open.base,
                findings: envelope
                    .review
                    .as_ref()
                    .map_or(0, |review| count(review.findings().len())),
                proposals: envelope
                    .review
                    .as_ref()
                    .map_or(0, |review| count(review.proposals().len())),
                // The nodes challenged with nothing found are marks too
                // (CR6).
                marks: envelope.review.as_ref().map_or(0, |review| {
                    count(review.marks().len() + review.challenge_marks().len())
                }),
                requests: envelope
                    .review
                    .as_ref()
                    .map_or(0, |review| count(review.requests().len())),
                review_of_other_file: envelope.xmi.is_empty() && envelope.base != open.base,
                name: envelope.name,
                written_at: envelope.written_at,
            },
            Err(code) => FoundRecovery::Unreadable {
                code: code.to_owned(),
            },
        }
    }

    /// Replaces the open document by the one the recovery copy `copy` kept,
    /// as one command that Edit ▸ Undo takes back (R5). `Unchanged` when it
    /// is that document already and the copy has no findings. The findings
    /// it carries replace the review's, outside that command (FI12): undoing
    /// it leaves them, and a copy of the same document restores them alone,
    /// as `Reviewed`.
    pub fn restore(&mut self, copy: &[u8]) -> EditResult {
        let Some(open) = self.open.as_mut() else {
            return refused(RECOVER_NOTHING_OPEN);
        };
        // Offered as a file opens, before any proposal: never into one.
        if open.proposed.is_some() {
            return refused(af_review::PROPOSAL_OPEN);
        }
        let (envelope, document) = match read_copy(copy, open.read_only) {
            Ok(read) => read,
            Err(code) => return refused(code),
        };
        // GF-1: a file open read-only takes no change. A copy holding
        // changes to a case, made of another file of its name opened
        // editable, is refused and kept: restoring its review alone would
        // drop them unsaid, and the copy with them once replaced.
        if open.read_only && !envelope.xmi.is_empty() {
            open.copy_held = true;
            return refused(RECOVER_INTO_READ_ONLY);
        }
        // SF6: the linked files read when the copy was made, to say which
        // changed since once read again; also for a copy with no review.
        if !envelope.linked.is_empty() {
            open.review.set_linked_recorded(envelope.linked.clone());
        }
        // A file open read-only (GF-1), or a copy of one found for a file
        // of its name that can be edited (#1027): the copy holds the review
        // alone, restored on the document open, which it does not change.
        let Some(document) = document else {
            return match envelope.review {
                Some(review) => {
                    open.review.restore(review, open.session.document());
                    retake(open);
                    // Not the report's review any more: when that was saved
                    // is not when this one was (#1045).
                    open.review_saved_at = None;
                    open.sessions = agent::Sessions::default();
                    open.problems = None;
                    EditResult::Reviewed {
                        review_revision: open.review.revision(),
                    }
                }
                None => EditResult::Unchanged,
            };
        };
        let reviewed = envelope.review.clone().map(|review| {
            open.review.restore(review, &document);
            open.review_saved_at = None;
            if !envelope.linked.is_empty() {
                open.review.set_linked_recorded(envelope.linked.clone());
            }
            // As for a report opened (`open_review`): another review, whose
            // ids may be other findings'.
            open.sessions = agent::Sessions::default();
            open.problems = None;
            open.review.revision()
        });
        match open.session.restore(document) {
            Some(record) => {
                // The changes began from the copy's base, not from what the
                // file holds now: later copies say so too, until a save, so a
                // copy of other content is still flagged after another crash
                // (R6).
                open.base = envelope.base;
                self.changed(&record, None)
            }
            None => match reviewed {
                // The document is the one open: no revision derives it
                // again, so the review restored is taken here (#1094).
                Some(_) => {
                    retake(open);
                    EditResult::Reviewed {
                        review_revision: open.review.revision(),
                    }
                }
                None => EditResult::Unchanged,
            },
        }
    }

    /// The problem list of the open document at its revision, derived once
    /// per revision. `None` when nothing is open.
    pub fn problems(&mut self) -> Option<contract::Problems> {
        let revision = self.revision;
        let open = self.open.as_mut()?;
        let problems = open.problems.get_or_insert_with(|| {
            let document = open.session.document();
            // The document's problems, kept while only the review changes:
            // a finding filed makes the review's part alone again.
            let listed = kept(&open.kept.listed, || {
                Some(gsn_metamodel::listed(
                    &open.read,
                    document,
                    &open.view,
                    open.read_only,
                ))
            })
            .unwrap_or_default();
            let mut list = problem_list(listed, document, &open.view, revision, &open.review);
            // A file open read-only (GF-1) is never changed: no repair is
            // offered, as none is made (AF-EDIT-126).
            if open.read_only {
                for problem in &mut list.problems {
                    problem.repairs.clear();
                }
            }
            list
        });
        Some(problems.clone())
    }

    /// The evidence register (EV1 to EV6, EV8): each node drawn as a
    /// Solution, with its locations in the interface language; `None` when
    /// nothing is open.
    pub fn evidence(&self) -> Option<contract::EvidenceRegister> {
        let open = self.open.as_ref()?;
        kept(&open.kept.evidence, || self.evidence_made())
    }

    /// The web addresses the open case holds, as written (#1038, CS9): each
    /// candidate (`af_weblink::candidates`) in its evidence locations and in
    /// the names and statements of the nodes it draws, in the interface
    /// language, of the package shown, and of every pattern's copy in it,
    /// shown or not: every text Element Properties lists an address of
    /// (`element_details` reads a node from these views). What the desktop shell opens, and
    /// nothing else: the shell reads each with the parser before comparing.
    /// Empty when nothing is open.
    pub fn addresses(&self) -> Vec<String> {
        let Some(open) = self.open.as_ref() else {
            return Vec::new();
        };
        let document = open.session.document();
        let shown = open
            .package
            .as_deref()
            .and_then(|package| shown_view(document, &open.view, package, &self.language));
        // Every pattern's copy in the case, shown or not: Element Properties
        // reads a node of one from its own view (`element_details`).
        let copies: Vec<view::View> = af_terms::scope::pattern_packages(document)
            .iter()
            .filter_map(|package| {
                view::pattern_view(document, package.id().as_str(), &self.language)
            })
            .collect();
        let mut texts: Vec<String> = Vec::new();
        for view in std::iter::once(&open.view)
            .chain(shown.as_ref())
            .chain(&copies)
        {
            for node in view.nodes.iter().chain(&view.descriptions) {
                texts.extend(node.name.iter().chain(&node.statement).cloned());
            }
        }
        if let Some(register) = self.evidence() {
            for row in register.rows {
                texts.extend(row.locations.into_iter().map(|location| location.text));
            }
        }
        let mut found = std::collections::BTreeSet::new();
        for text in &texts {
            for range in af_weblink::candidates(text) {
                found.insert(text[range].to_owned());
            }
        }
        found.into_iter().collect()
    }

    /// The evidence register, made from the document shown (`evidence`).
    fn evidence_made(&self) -> Option<contract::EvidenceRegister> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let rows =
            af_registers::evidence::evidence(open.session.document(), &open.view, &self.language)
                .into_iter()
                .map(|row| contract::EvidenceRow {
                    id: row.id,
                    identifier: row.identifier,
                    name: row.name,
                    statement: row.statement,
                    name_language: row.name_language,
                    statement_language: row.statement_language,
                    counter: row.counter,
                    package: row.package,
                    supports: row.supports.into_iter().map(evidence_target).collect(),
                    challenges: row.challenges.into_iter().map(evidence_target).collect(),
                    away_supports: row.away_supports.into_iter().map(evidence_away).collect(),
                    away_challenges: row.away_challenges.into_iter().map(evidence_away).collect(),
                    cites: row
                        .cites
                        .into_iter()
                        .map(|cited| contract::EvidenceCited {
                            id: cited.id,
                            class: cited.class.map(str::to_owned),
                            name: cited.name,
                            name_language: cited.name_language,
                        })
                        .collect(),
                    hrefs: row.hrefs,
                    locations: row
                        .locations
                        .into_iter()
                        .map(|location| contract::EvidenceLocation {
                            texts: convert::lang_text(
                                document,
                                &document
                                    .get(&location.resource)
                                    .and_then(|resource| resource.location())
                                    .map(|values| values.values().to_vec())
                                    .unwrap_or_default(),
                                &self.language,
                            ),
                            resource: location.resource,
                            text: location.text,
                            shared_with: location.shared_with,
                        })
                        .collect(),
                    artifacts: row
                        .artifacts
                        .into_iter()
                        .map(|artifact| contract::EvidenceArtifact {
                            artifact: artifact.artifact,
                            name: artifact.name,
                            name_language: artifact.name_language,
                            version: artifact.version,
                            date: artifact.date,
                            covers: artifact
                                .covers
                                .into_iter()
                                .map(|covered| contract::CoveredInput {
                                    input: covered.input,
                                    key: covered.key,
                                    name: covered.name,
                                    name_language: covered.name_language,
                                    version: covered.version,
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect();
        Some(contract::EvidenceRegister {
            revision: self.revision,
            language: self.language.clone(),
            rows,
        })
    }

    /// The location written in the interface language, unchecked, as
    /// [`Core::set_text`].
    pub fn set_evidence_location(
        &mut self,
        evidence: &str,
        resource: Option<&str>,
        new_package_name: &str,
        text: &str,
    ) -> EditResult {
        let language = self.language.clone();
        self.set_evidence_location_as(evidence, resource, new_package_name, text, &language, false)
    }

    /// [`Core::set_evidence_location_as`], `language` checked to be one of
    /// the case's two.
    pub fn set_evidence_location_in(
        &mut self,
        evidence: &str,
        resource: Option<&str>,
        new_package_name: &str,
        text: &str,
        language: &str,
    ) -> EditResult {
        self.set_evidence_location_as(evidence, resource, new_package_name, text, language, true)
    }

    /// Sets the location of the evidence `evidence`, in `language`, one of
    /// the two ([`Core::edit_languages`]; else `AF-EDIT-127`), to `text`
    /// (W45, W46; LG1): in the `Resource` `resource` it cites, or, with
    /// none, in a new one, placed in an artifact package named
    /// `new_package_name` when the file has none. An empty text clears the
    /// value in `language`. `Unchanged` when it was that already.
    ///
    /// With `checked` false, `language` is written without that check: the
    /// interface language the page writes in until it chooses (LG2).
    fn set_evidence_location_as(
        &mut self,
        evidence: &str,
        resource: Option<&str>,
        new_package_name: &str,
        text: &str,
        language: &str,
        checked: bool,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = if checked {
            match self.written_in(language) {
                Ok(language) => language,
                Err(refusal) => return refusal,
            }
        } else {
            language.to_owned()
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let place = af_registers::edit::Place {
            resource,
            new_package_name,
        };
        match open
            .session
            .set_evidence_location(&open.view, evidence, place, text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets `field`, the name, the version or the date, of the `Artifact`
    /// `artifact` the evidence `evidence` cites, or with none named of the
    /// only one it cites, or of a new one, which holds that alone, placed in
    /// an artifact package named `new_package_name` when the file has none
    /// (W53). An empty text clears it, and never removes the `Artifact`.
    /// `Unchanged` when it was that already.
    ///
    /// A name is written in `language`, checked as a node's name is
    /// (LG6; else `AF-EDIT-127`): one of the case's two, or the one the
    /// name has. With none, the name keeps its own, and a new one is
    /// English, as the page writes until it offers the two (LG2). A
    /// version or a date is in no language, and `language` is not used.
    pub fn set_evidence_artifact(
        &mut self,
        evidence: &str,
        artifact: Option<&str>,
        new_package_name: &str,
        field: contract::ArtifactField,
        text: &str,
        language: Option<&str>,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let field = match field {
            contract::ArtifactField::Name => af_registers::edit::ArtifactField::Name,
            contract::ArtifactField::Version => af_registers::edit::ArtifactField::Version,
            contract::ArtifactField::Date => af_registers::edit::ArtifactField::Date,
        };
        let language = match (field, language) {
            (af_registers::edit::ArtifactField::Name, Some(asked)) => {
                let held = self.open.as_ref().and_then(|open| {
                    af_registers::edit::artifact_set(open.session.document(), evidence, artifact)
                        .and_then(|element| element.name()?.lang().map(str::to_owned))
                });
                match self.name_written_in(held, asked) {
                    Ok(language) => Some(language),
                    Err(refusal) => return refusal,
                }
            }
            _ => None,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let place = af_registers::edit::ArtifactPlace {
            artifact,
            new_package_name,
        };
        match open.session.set_evidence_artifact(
            &open.view,
            evidence,
            place,
            field,
            text,
            language.as_deref(),
        ) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// What a piece of evidence may cite (W101, #1380): every `Artifact`
    /// and `Resource` of the open file, with the evidence citing each;
    /// locations in the interface language. `None` when nothing is open.
    pub fn citable_evidence(&self) -> Option<contract::CitableEvidence> {
        let open = self.open.as_ref()?;
        let rows =
            af_registers::evidence::citable(open.session.document(), &open.view, &self.language)
                .into_iter()
                .map(|row| contract::CitableRow {
                    id: row.id,
                    class: row.class.to_owned(),
                    name: row.name,
                    name_language: row.name_language,
                    location: row.location,
                    version: row.version,
                    date: row.date,
                    cited_by: row
                        .cited_by
                        .into_iter()
                        .map(|node| contract::EvidenceNode {
                            id: node.id,
                            identifier: node.identifier,
                        })
                        .collect(),
                })
                .collect();
        Some(contract::CitableEvidence {
            revision: self.revision,
            language: self.language.clone(),
            rows,
        })
    }

    /// The evidence `evidence` cites the `Artifact` or `Resource` `element`
    /// the file holds already, after what it cites already (W101, #1380):
    /// nothing about the element changes. Refused for what is no Solution
    /// or an away one (AF-EVID-001), no `Artifact` or `Resource` of the file
    /// (AF-EVID-011), and one it cites already (AF-EVID-012).
    pub fn cite_evidence(&mut self, evidence: &str, element: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.cite_evidence(&open.view, evidence, element) {
            Ok(record) => self.changed(&record, None),
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// The inputs the open file has (V37, #1489): what a report may be said
    /// to cover without naming it anew. `None` when nothing is open.
    pub fn case_inputs(&self) -> Option<contract::CaseInputs> {
        let open = self.open.as_ref()?;
        Some(contract::CaseInputs {
            revision: self.revision,
            inputs: af_registers::covers::inputs(open.session.document())
                .into_iter()
                .map(|input| contract::CaseInput {
                    key: input.key,
                    name: input.name,
                    name_language: input.name_language,
                    versions: input.versions,
                })
                .collect(),
        })
    }

    /// The report `artifact` covers the input with the key `key` at
    /// `version`, in place of any other version of it, or with no version
    /// stops covering it (W106, #1489), for this report alone. `name`, in
    /// `language`, is for a key the file has no input for. `Unchanged` when
    /// it was so already.
    ///
    /// A name's language is checked as a new node's is (LG6; else
    /// `AF-EDIT-127`): one of the case's two.
    pub fn set_covers(
        &mut self,
        artifact: &str,
        key: &str,
        name: Option<&str>,
        language: Option<&str>,
        version: Option<&str>,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match language.filter(|language| !language.is_empty()) {
            Some(asked) => match self.name_written_in(None, asked) {
                Ok(language) => Some(language),
                Err(refusal) => return refusal,
            },
            None => None,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.set_covers(af_registers::covers::Covering {
            artifact,
            key,
            name,
            language: language.as_deref(),
            version,
        }) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// The evidence `evidence` stops citing the `Artifact` or `Resource`
    /// `element` (W104, #1380): only the citation goes, never the element,
    /// and every other piece of evidence citing it still does. Refused for
    /// what is no Solution or an away one (AF-EVID-001), an element it does
    /// not cite directly (AF-EVID-017), one that is no `Artifact` or
    /// `Resource` (AF-EVID-018), and inside a pattern's copy (AF-EDIT-103).
    pub fn stop_citing(&mut self, evidence: &str, element: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.stop_citing(&open.view, evidence, element) {
            Ok(record) => self.changed(&record, None),
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the `Resource` `resource`, which nothing cites, with what it
    /// holds (W52), as asked at `revision`: asked at another, it is refused
    /// (AF-EDIT-009). The repair of its AF-REG-003 problem.
    pub fn remove_resource(&mut self, resource: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_resource(resource) {
            Ok(record) => self.changed(&record, None),
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the `Artifact` `artifact`, which nothing cites, with what it
    /// holds (W103, #1380), as asked at `revision`: asked at another, it is
    /// refused (AF-EDIT-009). The repair of its AF-REG-005 problem.
    pub fn remove_artifact(&mut self, artifact: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_artifact(artifact) {
            Ok(record) => self.changed(&record, None),
            Err(af_registers::edit::LocationError::Refused(refusal)) => refused(refusal.code()),
            Err(af_registers::edit::LocationError::Edit(error)) => not_made(&error),
        }
    }

    /// The CSE register (CA-2, CA-3): each claim with its evidence and its
    /// argument, in the view's order; texts in the interface language.
    /// `None` when nothing is open.
    pub fn cse(&self) -> Option<contract::CseRegister> {
        let open = self.open.as_ref()?;
        kept(&open.kept.cse, || self.cse_made())
    }

    /// The CSE register, made from the document shown (`cse`).
    fn cse_made(&self) -> Option<contract::CseRegister> {
        let open = self.open.as_ref()?;
        let side = |side: af_registers::cse::Side| contract::CseSide {
            id: side.id,
            identifier: side.identifier,
            name: side.name,
            statement: side.statement,
            name_language: side.name_language,
            statement_language: side.statement_language,
        };
        let node = |node: af_registers::evidence::NodeRef| contract::EvidenceNode {
            id: node.id,
            identifier: node.identifier,
        };
        let rows = af_registers::cse::claims(open.session.document(), &open.view, &self.language)
            .into_iter()
            .map(|claim| contract::CseClaim {
                node: side(claim.node),
                of_relationship: claim.of_relationship,
                defeated: claim.defeated,
                module: claim.module,
                module_name: claim.module_name,
                evidence: claim
                    .evidence
                    .into_iter()
                    .map(|piece| contract::CsePiece {
                        line: contract::CseLine {
                            relationship: piece.line.relationship,
                            from: piece.line.from,
                            to: piece.line.to,
                        },
                        evidence: side(piece.evidence),
                        counter: piece.counter,
                        against: piece.against.map(|against| contract::CseAgainst {
                            relationship: against.relationship,
                            by: against.by.into_iter().map(node).collect(),
                            defeated: against.defeated,
                            context: against.context,
                            challenge: against.challenge,
                        }),
                        via: piece.via.map(node),
                        through: piece.through.into_iter().map(node).collect(),
                        away: piece.away.map(|away| contract::CseAway {
                            id: away.id,
                            module: away.module_name,
                        }),
                        package: piece.package,
                        defeated: piece.defeated,
                        locations: piece.locations,
                    })
                    .collect(),
                justifications: claim
                    .justifications
                    .into_iter()
                    .map(|justification| contract::CseJustification {
                        node: side(justification.node),
                        on: node(justification.on),
                    })
                    .collect(),
                acps: claim
                    .acps
                    .into_iter()
                    .map(|acp| contract::CseAcp {
                        claim: acp.claim,
                        label: acp.label,
                        package: acp.package,
                        relationship: acp.relationship,
                        on: acp.on.into_iter().map(node).collect(),
                        name: acp.name,
                        statement: acp.statement,
                        name_language: acp.name_language,
                        statement_language: acp.statement_language,
                    })
                    .collect(),
            })
            .collect();
        // A case of modules shows each claim's (CA-4): more than one of the
        // modules its architecture view draws (CA9), a confidence module (A11)
        // not counted, as it argues about another module's argument.
        let document = open.session.document();
        let confidence = view::confidence_modules(document, &open.view);
        let modules = af_gsn::architecture::case_modules(document)
            .into_iter()
            .filter(|module| !confidence.contains(module))
            .count();
        Some(contract::CseRegister {
            revision: self.revision,
            language: self.language.clone(),
            modular: modules > 1,
            rows,
        })
    }

    /// The SCCG catalogue built in (milestone 3, step 5; SG1 to SG4): the
    /// same for every case, with none open too, made once. `None` only when
    /// the catalogue built in is refused, which its tests do not let pass.
    pub fn guidelines(&self) -> Option<contract::Guidelines> {
        static MADE: std::sync::OnceLock<Option<contract::Guidelines>> = std::sync::OnceLock::new();
        MADE.get_or_init(guidelines).clone()
    }

    /// The review of the open case (FI1, FI4): every finding with its state
    /// against the case as it is. `None` when nothing is open.
    pub fn review(&self) -> Option<contract::Review> {
        let open = self.open.as_ref()?;
        let catalogue = af_sccg::built_in().ok()?;
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue,
        };
        let case_view = open
            .proposed
            .as_ref()
            .map(|proposed| open.linked.view(proposed.case.document(), &self.language));
        let against = open.case().document();
        // What the proposals others are built on leave, so an element one
        // of those created is named in the changes of one built on it (AU4).
        let mut bases: Vec<String> = open
            .review
            .proposals()
            .iter()
            .filter(|proposal| proposal.status == af_review::ProposalStatus::Open)
            .filter_map(|proposal| proposal.after.clone())
            .collect();
        bases.sort();
        bases.dedup();
        let base_views: std::collections::HashMap<String, (View, sacm::model::Document)> = bases
            .iter()
            .filter_map(|after| {
                let mut left = open
                    .review
                    .leaves_shown(after, against, &self.fallback())
                    .ok()?;
                let (_, document) = left.pop()?;
                Some((
                    after.clone(),
                    (open.linked.view(&document, &self.language), document),
                ))
            })
            .collect();
        // The case as it is, and the proposal shown, if one is.
        let (shown, case_now) = match (&open.proposed, case_view.as_ref()) {
            (Some(proposed), Some(case_now)) => (Some((&proposed.id, &open.view)), case_now),
            _ => (None, &open.view),
        };
        // A proposal is named from its own preview, what the ones it is
        // built on leave, then the case: never from another's.
        let views_of = |proposal: &af_review::Proposal| -> Vec<&View> {
            shown
                .filter(|(id, _)| **id == proposal.id)
                .map(|(_, view)| view)
                .into_iter()
                .chain(
                    proposal
                        .after
                        .as_ref()
                        .and_then(|after| base_views.get(after))
                        .map(|(view, _)| view),
                )
                .chain(std::iter::once(case_now))
                .collect()
        };
        // Its modules by their module identifier (MX5) as they were before
        // it: from the case, what the ones it is built on leave, then its
        // own preview, for a module it made itself.
        let documents_of = |proposal: &af_review::Proposal| -> Vec<&sacm::model::Document> {
            std::iter::once(against)
                .chain(
                    proposal
                        .after
                        .as_ref()
                        .and_then(|after| base_views.get(after))
                        .map(|(_, document)| document),
                )
                .chain(
                    shown
                        .filter(|(id, _)| **id == proposal.id)
                        .map(|_| open.session.document()),
                )
                .collect()
        };
        // Each case a proposal was made against compared with the case once.
        let now = open.review.case_now(against);
        // Those that wait, shown as last judged, on the case before the
        // change that set them waiting (RS6).
        let judged = open
            .review
            .judged_now(&|state| open.case().document_at(state));
        let state_of = |proposal: &af_review::Proposal| {
            if open.review.waits(&proposal.id) {
                open.review.judged_state(proposal, &judged)
            } else {
                open.review.state_now(proposal, &now)
            }
        };
        Some(contract::Review {
            revision: open.review.revision(),
            sccg_version: catalogue.sccg_version.clone(),
            proposals: {
                let mut pattern_files = open.pattern_files.borrow_mut();
                let proposals: Vec<_> = open
                    .review
                    .proposals()
                    .iter()
                    .map(|proposal| {
                        // One waiting to be made again on the case is shown as
                        // last judged, being checked (RS6).
                        let checking = open.review.waits(&proposal.id);
                        let mut made = convert::proposal(
                            proposal,
                            state_of(proposal),
                            &views_of(proposal),
                            &documents_of(proposal),
                            proposal
                                .after
                                .as_ref()
                                .and_then(|after| base_views.get(after))
                                .map_or(against, |(_, document)| document),
                            &mut pattern_files,
                        );
                        made.checking = checking;
                        made.pattern = pattern_files.proposed(proposal, &self.language);
                        // Why, only while it is stale: one held so and undone
                        // back is current, and keeps its reason unshown (AU2).
                        let held = if checking {
                            (made.state == contract::ProposalState::Stale)
                                .then(|| proposal.held.clone())
                                .flatten()
                        } else {
                            open.review.stale_reason_now(proposal, &now)
                        };
                        made.held = held.map(|held| contract::ProposalHeld {
                            code: held.code,
                            arguments: held.arguments,
                        });
                        if proposal.status == af_review::ProposalStatus::Open {
                            if proposal.after.is_none() {
                                // Offered only as far as each is current: a
                                // stale one would refuse the accept.
                                let chain: Vec<String> = open
                                    .review
                                    .chain(&proposal.id)
                                    .into_iter()
                                    .take_while(|id| {
                                        open.review.proposal(id).is_some_and(|each| {
                                            state_of(each) == af_review::ProposalState::Current
                                        })
                                    })
                                    .collect();
                                if chain.len() > 1 {
                                    made.chain = chain;
                                }
                            }
                            made.built_on_it = open.review.built_on(&proposal.id);
                        }
                        made
                    })
                    .collect();
                pattern_files.settle();
                proposals
            },
            open: open.review.open_proposal().map(str::to_owned),
            marks: open
                .review
                .marks()
                .iter()
                .map(|mark| convert::mark(mark, open.review.mark_state(case, mark), &open.view))
                .collect(),
            requests: open
                .review
                .requests()
                .iter()
                .map(|request| contract::ReviewRequestKept {
                    id: request.id.clone(),
                    scope: request.scope.into(),
                    nodes: request.nodes.clone(),
                    by: request.by.clone(),
                    at: request.at,
                    kind: (request.kind == af_review::RequestKind::Challenge)
                        .then_some(contract::RequestKind::Challenge),
                    status: match request.status {
                        af_review::RequestStatus::Active => contract::ReviewRequestStatus::Active,
                        af_review::RequestStatus::Withdrawn { at } => {
                            contract::ReviewRequestStatus::Withdrawn { at }
                        }
                        af_review::RequestStatus::Dismissed { at } => {
                            contract::ReviewRequestStatus::Dismissed { at }
                        }
                        af_review::RequestStatus::Replaced { at } => {
                            contract::ReviewRequestStatus::Replaced { at }
                        }
                    },
                })
                .collect(),
            // The active request's nodes with the passes of each one's
            // profile, read on the case, not a proposal shown (RP2): the
            // roles read once, for a request of the whole case.
            request_nodes: open
                .review
                .active_request()
                .map(|request| {
                    let roles = af_sccg::roles(case_now);
                    request
                        .nodes
                        .iter()
                        .map(|id| {
                            let profile = roles
                                .get(id.as_str())
                                .and_then(|role| af_sccg::profile_of(catalogue, *role));
                            contract::ReviewRequestNode {
                                // Only a node whose profile has SU.1 is
                                // challenged (CR5, CR6): any other is not
                                // counted in a challenge request.
                                challenged: (request.kind == af_review::RequestKind::Challenge
                                    && profile.is_some_and(|profile| {
                                        profile
                                            .guideline_ids
                                            .iter()
                                            .any(|id| id == af_review::CHALLENGE_GUIDELINE)
                                    }))
                                .then(|| open.review.challenge_checked(request, id)),
                                id: id.clone(),
                                profile: profile.map(|profile| profile.id.clone()),
                                passes: profile
                                    .map(|profile| {
                                        profile
                                            .review_passes
                                            .iter()
                                            .map(|pass| pass.id.clone())
                                            .collect()
                                    })
                                    .unwrap_or_default(),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default(),
            next_request: open.review.next_request(),
            challenged: (!open.review.challenge_marks().is_empty()).then(|| {
                open.review
                    .challenge_marks()
                    .iter()
                    .map(|mark| {
                        convert::mark(
                            mark,
                            open.review.challenge_mark_state(case, mark),
                            &open.view,
                        )
                    })
                    .collect()
            }),
            findings: open
                .review
                .findings()
                .iter()
                .map(|finding| {
                    convert::finding(
                        finding,
                        open.review.state(case, finding),
                        &open.view,
                        catalogue,
                    )
                })
                .collect(),
        })
    }

    /// Files a finding on the node `node` (FI3), at `at` (milliseconds since
    /// 1970, by the frontend's clock).
    pub fn file_finding(
        &mut self,
        node: &str,
        guidelines: &[String],
        problem: &str,
        repair: Option<&str>,
        reviewer: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.file_with(node, guidelines, problem, repair, None, reviewer, at)
    }

    /// Files a challenge on the node `node`: a finding that says its kind
    /// of doubt (CR4 of the challenge round), checked as [`Core::file_finding`]
    /// checks one.
    #[allow(clippy::too_many_arguments)]
    pub fn file_challenge(
        &mut self,
        node: &str,
        guidelines: &[String],
        problem: &str,
        repair: Option<&str>,
        doubt: contract::Doubt,
        reviewer: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.file_with(
            node,
            guidelines,
            problem,
            repair,
            Some(doubt.into()),
            reviewer,
            at,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn file_with(
        &mut self,
        node: &str,
        guidelines: &[String],
        problem: &str,
        repair: Option<&str>,
        doubt: Option<af_review::Doubt>,
        reviewer: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let content = af_review::Content {
            guidelines: guidelines.to_vec(),
            problem: problem.to_owned(),
            repair: repair.map(str::to_owned),
            doubt,
        };
        self.reviewed(|review, case| {
            review
                .file(case, node, content, reviewer, at)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// Changes what the finding `id` says (FI3). A challenge keeps its
    /// kind of doubt.
    pub fn edit_finding(
        &mut self,
        id: &str,
        guidelines: &[String],
        problem: &str,
        repair: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let doubt = self
            .open
            .as_ref()
            .and_then(|open| open.review.finding(id))
            .and_then(|finding| finding.doubt);
        let content = af_review::Content {
            guidelines: guidelines.to_vec(),
            problem: problem.to_owned(),
            repair: repair.map(str::to_owned),
            doubt,
        };
        self.reviewed(|review, case| {
            review
                .edit(case, id, content, at)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// Resolves the finding `id`, by `by`, with an optional note.
    pub fn resolve_finding(
        &mut self,
        id: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.reviewed(|review, _| {
            review
                .resolve(id, by, note, at)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// Resolves the challenge `id` as fixed or refuted (CR7 of the
    /// challenge round), by `by`, with a note: a refutation's is required
    /// (`AF-REVIEW-046`). A finding with no kind of doubt is refused
    /// (`AF-REVIEW-050`): it is resolved with [`Core::resolve_finding`].
    pub fn resolve_challenge(
        &mut self,
        id: &str,
        ending: contract::ChallengeEnding,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let ending = match ending {
            contract::ChallengeEnding::Fixed => af_review::challenge::Ending::Fixed,
            contract::ChallengeEnding::Refuted => af_review::challenge::Ending::Refuted,
        };
        self.reviewed(|review, case| {
            review
                .resolve_challenge(case.view, id, ending, by, note, at)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// Records the challenge `id` in the case (CR7 of the challenge round),
    /// by `by`, with an optional note, as the case of `revision` showed it:
    /// a counter goal on the finding's node (W31), or on the inference into
    /// a Strategy (W29), with W31's command, its statement the finding's
    /// problem for the user to edit, as one change Undo takes back; the
    /// finding is resolved as recorded, naming it. Undone, the finding is
    /// open again until it is redone (FI6): that is worked out from the
    /// case, not kept.
    pub fn record_challenge(
        &mut self,
        id: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
        revision: u32,
    ) -> contract::RecordResult {
        self.record_in_case(id, by, note, at, revision, false)
    }

    /// Refutes the challenge `id`, by `by`, with `note`, its reason, and
    /// records it in the case (CR8 of the challenge round), as the case of
    /// `revision` showed it, as one change Undo takes back: the counter goal
    /// CR7 records ([`Core::record_challenge`]); a second counter goal, its
    /// statement the note, challenging the first one's challenge line
    /// (W29, W31; GSN v3 §1:6.3.13); and that line marked defeated (W87),
    /// as DF6 allows once it is challenged. The finding is resolved as
    /// refuted, naming both. Undone, it stays refuted: the refutation is the
    /// person's judgement, kept in the review. Refused with
    /// `AF-REVIEW-046` for no note, and as `record_challenge` is; nothing is
    /// then changed.
    pub fn record_refutation(
        &mut self,
        id: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
        revision: u32,
    ) -> contract::RecordResult {
        self.record_in_case(id, by, note, at, revision, true)
    }

    /// [`Core::record_challenge`], or with `refuted`,
    /// [`Core::record_refutation`].
    fn record_in_case(
        &mut self,
        id: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
        revision: u32,
        refuted: bool,
    ) -> contract::RecordResult {
        let refused = |code: &str, arguments: Vec<String>| contract::RecordResult::Refused {
            code: code.to_owned(),
            arguments,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN, Vec::new());
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE, Vec::new());
        }
        let checked = if refuted {
            open.review.refutable(&open.view, id, note)
        } else {
            open.review.recordable(&open.view, id)
        };
        let (node, problem) = match checked {
            Ok(finding) => (finding.node.clone(), finding.problem.clone()),
            Err(refusal) => return refused(refusal.code, refusal.arguments),
        };
        let made = if refuted {
            open.session
                .challenge_refuted(
                    &open.view,
                    Challenged::Node(&node),
                    &problem,
                    note.unwrap_or_default().trim(),
                    &self.language,
                )
                .map(|(made, record)| (made.counter_goal, Some(made.countered_by), record))
        } else {
            open.session
                .challenge_stated(
                    &open.view,
                    Challenged::Node(&node),
                    &problem,
                    &self.language,
                )
                .map(|(added, record)| (added.element, None, record))
        };
        let (counter_goal, countered_by, record) = match made {
            Ok(made) => made,
            Err(commands::AddError::Refused(refusal)) => {
                return refused(
                    af_review::NOT_CHALLENGEABLE,
                    vec![refusal.code().to_owned(), node],
                );
            }
            Err(commands::AddError::Edit(error)) => {
                return refused(edit_code(&error), Vec::new());
            }
        };
        // Which change made the counter goals, to tell them from a node
        // given their ids later (#1092).
        open.review.recording(
            id,
            std::iter::once(counter_goal.as_str()).chain(countered_by.as_deref()),
            record.revision,
        );
        // Checked above, on the case as it was shown: not refused now.
        let _ = match &countered_by {
            Some(countered_by) => open.review.refuted_recorded(
                &open.view,
                id,
                af_review::Refutation {
                    counter_goal: counter_goal.clone(),
                    countered_by: countered_by.clone(),
                },
                by,
                note,
                at,
            ),
            None => open
                .review
                .recorded(&open.view, id, &counter_goal, by, note, at),
        };
        open.problems = None;
        open.sessions.as_filed(&open.review);
        match self.changed(&record, Some(counter_goal.clone())) {
            EditResult::Applied {
                revision,
                created,
                changed,
                deleted,
                ..
            } => contract::RecordResult::Recorded {
                revision,
                // Read after the change: the open proposals made again on
                // the case may have moved the review on (AU2).
                review_revision: self.open.as_ref().map_or(0, |open| open.review.revision()),
                counter_goal,
                countered_by,
                created,
                changed,
                deleted,
            },
            _ => refused(NOT_MADE, Vec::new()),
        }
    }

    /// Opens the finding `id` again.
    pub fn reopen_finding(&mut self, id: &str) -> contract::ReviewResult {
        self.reviewed(|review, _| review.reopen(id).map(|finding| Some(finding.id.clone())))
    }

    /// The reviewer says the finding `id` still applies to its node as it is
    /// (FI4).
    pub fn confirm_finding(&mut self, id: &str) -> contract::ReviewResult {
        self.reviewed(|review, case| {
            review
                .confirm(case, id)
                .map(|finding| Some(finding.id.clone()))
        })
    }

    /// Removes the finding `id`, one filed by mistake.
    pub fn remove_finding(&mut self, id: &str) -> contract::ReviewResult {
        self.reviewed(|review, _| review.remove(id).map(|_| None))
    }

    /// The review packet of the node `node`, as the case is shown, in the
    /// interface language, with the user's `intent`, if any (PK1, PK6).
    pub fn packet(&self, node: &str, intent: Option<&str>) -> contract::PacketResult {
        self.packet_for(node, intent, None, &std::collections::BTreeSet::new())
    }

    /// The packet of `node` read for the review that filed `current`,
    /// whose findings are not prior findings (V29, MF17); of the pass
    /// `pass` alone, when one is given (#807).
    pub(crate) fn packet_for(
        &self,
        node: &str,
        intent: Option<&str>,
        pass: Option<&str>,
        current: &std::collections::BTreeSet<String>,
    ) -> contract::PacketResult {
        let (Some(open), Ok(catalogue)) = (self.open.as_ref(), af_sccg::built_in()) else {
            return contract::PacketResult::Refused {
                code: REVIEW_UNAVAILABLE.to_owned(),
                arguments: Vec::new(),
            };
        };
        let document = open.session.document();
        let case = af_review::Case {
            document,
            view: &open.view,
            catalogue,
        };
        let glossary = af_terms::glossary(document, &self.language);
        let sources = af_review::Sources {
            glossary: &glossary,
            review: &open.review,
            current,
        };
        let built = af_review::packet(case, sources, node, intent).and_then(|packet| match pass {
            Some(pass) => packet.of_pass(pass),
            None => Ok(packet),
        });
        match built {
            Ok(packet) => contract::PacketResult::Packet {
                revision: self.revision,
                packet: Box::new(convert::packet(&packet, &open.view, catalogue)),
            },
            Err(refusal) => contract::PacketResult::Refused {
                code: refusal.code.to_owned(),
                arguments: refusal.arguments,
            },
        }
    }

    /// Marks the pass `pass` of the node `node` (none for a profile without
    /// passes) as having found nothing, by `by`, at `at` (PK7).
    pub fn mark_nothing_found(
        &mut self,
        node: &str,
        pass: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.reviewed(|review, case| {
            review
                .mark_nothing_found(case, node, pass, by, at)
                .map(|_| None)
        })
    }

    /// Marks the node `node` as challenged with nothing found, by `by`, at
    /// `at` (CR6 of the challenge round).
    pub fn mark_challenged(
        &mut self,
        node: &str,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.reviewed(|review, case| review.mark_challenged(case, node, by, at).map(|_| None))
    }

    /// Removes the mark of CR6 of the node `node`.
    pub fn remove_challenge_mark(&mut self, node: &str) -> contract::ReviewResult {
        self.reviewed(|review, _| review.remove_challenge_mark(node).map(|_| None))
    }

    /// Removes the mark of the pass `pass` of the node `node` (PK7).
    pub fn remove_mark(&mut self, node: &str, pass: Option<&str>) -> contract::ReviewResult {
        self.reviewed(|review, _| review.remove_mark(node, pass).map(|_| None))
    }

    /// Asks the user's own agent to review `nodes`, by `by`, at `at`
    /// (DL16): a review request, replacing the one active. Its id is the
    /// result's `finding`.
    pub fn ask_review(
        &mut self,
        scope: contract::ReviewScope,
        nodes: Vec<String>,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.ask_for(af_review::RequestKind::Review, scope, nodes, by, at)
    }

    /// Asks the user's own agent to challenge `nodes` (CR3 of the challenge
    /// round), as [`Core::ask_review`] asks for a review: one request is
    /// active at a time, of either kind.
    pub fn ask_challenge(
        &mut self,
        scope: contract::ReviewScope,
        nodes: Vec<String>,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.ask_for(af_review::RequestKind::Challenge, scope, nodes, by, at)
    }

    fn ask_for(
        &mut self,
        kind: af_review::RequestKind,
        scope: contract::ReviewScope,
        nodes: Vec<String>,
        by: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        let result = self.reviewed(|review, case| {
            review
                .ask_for(case, kind, scope.into(), nodes, by, at)
                .map(|request| Some(request.id.clone()))
        });
        // A new review starts: what agents filed in the one before is an
        // earlier review's from now on, in the same session too (MF17), and
        // a request cancelled stops nothing more (RP6).
        if let (contract::ReviewResult::Done { .. }, Some(open)) = (&result, self.open.as_mut()) {
            open.sessions.asked();
        }
        result
    }

    /// Withdraws the active review request `id` at `at` (DL16): the
    /// interface's Cancel review, taken while a proposal is open too (RP4
    /// of `docs/roadmap/review-progress.md`). Its review ends (RP7), and
    /// until a new request starts every af-mcp session is refused a packet
    /// of its nodes and a filing on them (RP6, AF-MCP-024). What was filed
    /// stays as it was (RP9).
    pub fn withdraw_review_request(&mut self, id: &str, at: f64) -> contract::ReviewResult {
        let mut nodes = Vec::new();
        let result = self.reviewed(|review, _| {
            review.withdraw_request(id, at).map(|request| {
                nodes.clone_from(&request.nodes);
                Some(request.id.clone())
            })
        });
        if let (contract::ReviewResult::Done { .. }, Some(open)) = (&result, self.open.as_mut()) {
            open.sessions.cancelled(id, &nodes);
        }
        result
    }

    /// Dismisses the active review request `id` at `at`, every node checked
    /// (DL16).
    pub fn dismiss_review_request(&mut self, id: &str, at: f64) -> contract::ReviewResult {
        self.reviewed(|review, _| {
            review
                .dismiss_request(id, at)
                .map(|request| Some(request.id.clone()))
        })
    }

    /// Starts a proposal on the case, answering the finding `answers` if
    /// given, by `by`, at `at`, and shows it: the case as it leaves it,
    /// changing nothing yet. Every edit then goes into it (PP3, PP8).
    pub fn start_proposal(
        &mut self,
        answers: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let id = match open.review.start(open.session.document(), answers, by, at) {
            Ok(proposal) => proposal.id.clone(),
            Err(refusal) => return refused(refusal.code),
        };
        let draft = Session::unbounded(open.session.document().clone(), self.revision);
        let case = std::mem::replace(&mut open.session, draft);
        open.proposed = Some(Proposed {
            id: id.clone(),
            case,
        });
        self.show(Some(id))
    }

    /// Opens the proposal `id` and shows it: its commands made again on a
    /// copy of the case (PP3). A stale or a decided one is refused.
    pub fn open_proposal(&mut self, id: &str) -> EditResult {
        // Made again on the case first, if it waits to be (RS6).
        self.settle_proposal(id);
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let draft = match open
            .review
            .open(id, open.session.document(), self.revision, &language)
        {
            Ok(draft) => draft,
            Err(refusal) => return refused(refusal.code),
        };
        let case = std::mem::replace(&mut open.session, draft);
        open.proposed = Some(Proposed {
            id: id.to_owned(),
            case,
        });
        self.show(Some(id.to_owned()))
    }

    /// Closes the proposal open, at `at`, and shows the case again (PP8).
    /// It is kept, unless it was started in this opening and changes
    /// nothing.
    pub fn close_proposal(&mut self, at: f64) -> EditResult {
        if self.open.is_none() {
            return refused(NOTHING_OPEN);
        }
        if !self.closed(at) {
            return refused(af_review::PROPOSAL_OPEN);
        }
        self.show(None)
    }

    /// Accepts the proposal `id` (PP5): the case becomes what it leaves, as
    /// one change Undo takes back. The proposal open is closed first. With
    /// `resolve`, the finding it answers is resolved by `by` with that note,
    /// in the interface's words.
    pub fn accept_proposal(
        &mut self,
        id: &str,
        resolve: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        // Accept carries no revision: made again on the case first, if it
        // waits to be, and refused as stale if that holds it so (RS6).
        self.settle_proposal(id);
        if let Some(code) = self.away_text_refused(&[id.to_owned()]) {
            return refused(code);
        }
        let Some(open) = self.open.as_ref() else {
            return refused(NOTHING_OPEN);
        };
        if let Some(proposed) = open.proposed.as_ref().filter(|proposed| proposed.id == id) {
            // What the accept would refuse of the proposal open, refused
            // before it is closed, so a refusal leaves it shown: open, it is
            // undecided and current, since the case waits unchanged.
            if open.session.document() == proposed.case.document() {
                return refused(af_review::PROPOSAL_EMPTY);
            }
            if self.closed(at) {
                self.show(None);
            }
        }
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .review
            .accept(id, &mut open.session, &language, resolve, by, at)
        {
            Ok(record) => {
                // The finding it answers, resolved by a person (MF17).
                open.sessions.as_filed(&open.review);
                self.changed(&record, None)
            }
            Err(refusal) => refused(refusal.code),
        }
    }

    /// Accepts the chain `ids` (AU4): the first proposal, built on none, and
    /// each built on the one before, as the user confirmed them, as one
    /// change Undo takes back; each recorded accepted, and the finding each
    /// answers resolved by `by` with its note in `resolve`, in the same
    /// order. The proposal open is closed first.
    pub fn accept_chain(
        &mut self,
        ids: &[String],
        resolve: &[Option<String>],
        by: Option<&str>,
        at: f64,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        // Made again on the case first, if they wait to be (RS6).
        if let Some(first) = ids.first() {
            self.settle_proposal(first);
        }
        let Some(open) = self.open.as_ref() else {
            return refused(NOTHING_OPEN);
        };
        // What the accept would refuse, refused before the proposal open is
        // closed, so a refusal leaves it shown.
        if let Err(refusal) = open.review.chain_acceptable(ids, open.case().document()) {
            return refused(refusal.code);
        }
        if let Some(code) = self.away_text_refused(ids) {
            return refused(code);
        }
        let open_one = open
            .proposed
            .as_ref()
            .is_some_and(|proposed| ids.contains(&proposed.id));
        if open_one && self.closed(at) {
            self.show(None);
        }
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .review
            .accept_chain(ids, &mut open.session, &language, resolve, by, at)
        {
            Ok(record) => {
                // The findings they answer, resolved by a person (MF17).
                open.sessions.as_filed(&open.review);
                self.changed(&record, None)
            }
            Err(refusal) => refused(refusal.code),
        }
    }

    /// W95 (#742), W62 (#1366): why accepting `ids`, one proposal or a
    /// chain, is refused when one of them clears the own text of an element
    /// that the view with the linked files read no longer draws away, or
    /// writes the own text of one it draws away, on what it is made on: the
    /// case for the first, and what the one before leaves for each after it
    /// (AU4). `None` when nothing of theirs clears or writes such a text.
    fn away_text_refused(&self, ids: &[String]) -> Option<&'static str> {
        let open = self.open.as_ref()?;
        if ids
            .iter()
            .all(|id| clears_away_text(open, id).is_empty() && !writes_own_text(open, id))
        {
            return None;
        }
        let case = open.case().document();
        // A stale one is refused as stale, which says why (SF6).
        let stale = |id: &String| {
            open.review.proposal(id).is_none_or(|proposal| {
                open.review.proposal_state(proposal, case) == af_review::ProposalState::Stale
            })
        };
        if ids.iter().any(stale) {
            return None;
        }
        // What each of the chain leaves: one the accept refuses on its own.
        let left = match ids {
            [_, .., last] => open.review.leaves(last, case, &self.fallback()).ok()?,
            _ => Vec::new(),
        };
        ids.iter().enumerate().find_map(|(index, id)| {
            let on = match index {
                0 => case,
                _ => &left.get(index - 1)?.1,
            };
            self.away_text_refused_on(open, id, on)
                .map(|(_, code)| code)
        })
    }

    /// W95 (#742), W62 (#1366): why proposal `id`, made on `on`, may not
    /// clear the own text it clears, or write the own text it writes, with
    /// the place of that step, from 0. An agent's `clearAwayText` was checked against the
    /// view with the linked files read when it was filed, and is made again
    /// from its record without them (`clear_away_text_recorded`); a linked
    /// file changed or not read since leaves the node drawn with its own
    /// text (AF-VIEW-026, AF-VIEW-027), which the proposal would delete.
    fn away_text_refused_on(
        &self,
        open: &Open,
        id: &str,
        on: &sacm::model::Document,
    ) -> Option<(usize, &'static str)> {
        let elements = clears_away_text(open, id);
        // W62 (#1366) only where a file is read: without one, the view with
        // the files read draws no away element the steps' view does not.
        let texts = open.linked.any_read() && writes_own_text(open, id);
        if elements.is_empty() && !texts {
            return None;
        }
        let view = open.linked.view(on, &self.language);
        let cleared = elements.into_iter().find_map(|(index, element)| {
            on.get(element).and_then(|_| {
                af_gsn::commands::away_text_clearing(on, &view, element)
                    .err()
                    .map(|refusal| (index, refusal.code()))
            })
        });
        if cleared.is_some() || !texts {
            return cleared;
        }
        // W62 (#1366): its steps are made again without the linked files,
        // which draw an away element of one neutral (AF-VIEW-020), so a
        // text of its own is checked here, as `agent_propose` checks it: of
        // the node on what it is made on, and of the node it leaves, an
        // away element it adds among them, each as its command ran there.
        // One the steps no longer make is refused as the accept refuses it.
        let steps = &open.review.proposal(id)?.steps;
        #[cfg(test)]
        W62_REMADE.with(|remade| remade.set(remade.get() + 1));
        let (made, _, run) = af_review::Review::made_run(on, steps, &self.fallback()).ok()?;
        let left = open.linked.view(made.document(), &self.language);
        own_text_refused(on, &view, &left, &run)
    }

    /// Rejects the proposal `id`, by `by`, with an optional note (PP6). The
    /// proposal open is refused (`AF-REVIEW-016`): the interface closes it
    /// first.
    pub fn reject_proposal(
        &mut self,
        id: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> contract::ReviewResult {
        self.reviewed(|review, _| review.reject(id, by, note, at).map(|_| None))
    }

    /// Sets why the proposal `id` is proposed (AU8), or clears it when
    /// `why` is empty: a person's proposal, made in the interface, while
    /// it waits; an agent's why is its own (AF-REVIEW-043).
    pub fn set_proposal_why(&mut self, id: &str, why: Option<&str>) -> contract::ReviewResult {
        self.reviewed(|review, _| review.set_why(id, why).map(|_| None))
    }

    /// Makes the proposal `id` again on the case as it is (PP7).
    pub fn remake_proposal(&mut self, id: &str, at: f64) -> contract::ReviewResult {
        // Made again as the rebase makes it first, if it waits to be (RS6):
        // the problem list follows the review's revision even when Make
        // again then refuses.
        self.settle_proposal(id);
        let language = self.fallback();
        // W95 (#742): made again, it clears only an element still drawn
        // away; otherwise it stays stale, its linked file changed (SF6).
        // W62 (#1366): nor writes the own text of one drawn away. Asked of
        // the case, not of a proposal open in its place (#1366).
        if let Some(open) = self.open.as_ref() {
            let case = open.case().document();
            let on = match open.review.proposal(id).and_then(|p| p.after.as_deref()) {
                Some(after) => open
                    .review
                    .leaves(after, case, &language)
                    .ok()
                    .and_then(|mut left| left.pop())
                    .map(|(_, document)| document),
                None => None,
            };
            // As a step not made again is said (PP7): the proposal, the
            // step's place, and why.
            if let Some((index, code)) =
                self.away_text_refused_on(open, id, on.as_ref().unwrap_or(case))
            {
                return contract::ReviewResult::Refused {
                    code: af_review::PROPOSAL_NOT_MADE.to_owned(),
                    arguments: vec![id.to_owned(), (index + 1).to_string(), code.to_owned()],
                };
            }
        }
        self.reviewed(|review, case| {
            review
                .remake(id, case.document, &language, at)
                .map(|_| None)
        })
    }

    /// Removes the proposal `id`, open or rejected (PP6): the proposal open
    /// is closed first, and the case shown.
    pub fn remove_proposal(&mut self, id: &str, at: f64) -> EditResult {
        let open_here = self
            .open
            .as_ref()
            .and_then(|open| open.proposed.as_ref())
            .is_some_and(|proposed| proposed.id == id);
        let shown = (open_here && self.closed(at)).then(|| self.show(None));
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let removed = open.review.remove_proposal(id);
        open.problems = None;
        match (removed, shown) {
            // Closed and dropped as changing nothing, or removed: shown.
            (_, Some(shown)) => shown,
            (Ok(_), None) => EditResult::Reviewed {
                review_revision: open.review.revision(),
            },
            (Err(refusal), None) => refused(refusal.code),
        }
    }

    /// The proposal open, and what it changes against the case (PP4):
    /// `None` when none is open.
    pub fn proposing(&self) -> Option<contract::Proposing> {
        let open = self.open.as_ref()?;
        let proposed = open.proposed.as_ref()?;
        let case = proposed.case.document();
        let shown = open.session.document();
        let proposal = open.review.proposal(&proposed.id);
        // Built on others (AU4): their changes are theirs, against the case,
        // and its own are against what they leave.
        let built_on = proposal
            .and_then(|proposal| proposal.after.as_deref())
            .and_then(|after| open.review.leaves(after, case, &self.fallback()).ok());
        let case_view = open.linked.view(case, &self.language);
        // #945: what the agent's answer lists (#936), for the review in the
        // application: each relationship it gives other premises that keeps
        // its description, against what it starts from.
        let kept = |from: &sacm::model::Document| {
            let relationships: Vec<String> = af_review::kept_descriptions(from, shown)
                .into_iter()
                .map(|(relationship, _)| relationship)
                .collect();
            DescribedNames::default().of(shown, &open.view, &relationships)
        };
        let (added, changed, removed, after, described) = match built_on
            .as_ref()
            .and_then(|left| left.last().map(|(_, base)| (left, base)))
        {
            Some((left, base)) => {
                let base_view = open.linked.view(base, &self.language);
                let (added, changed, removed) =
                    proposal_changes(base, shown, &open.view, &base_view);
                let (their_added, their_changed, their_removed) =
                    proposal_changes(case, base, &base_view, &case_view);
                // What it changes of theirs is its own change, drawn once.
                let theirs = |list: Vec<String>| {
                    list.into_iter()
                        .filter(|id| !added.contains(id) && !changed.contains(id))
                        .collect::<Vec<_>>()
                };
                let after = contract::ProposingAfter {
                    ids: left.iter().map(|(id, _)| id.clone()).collect(),
                    added: theirs(their_added),
                    changed: theirs(their_changed),
                    removed: their_removed,
                };
                (added, changed, removed, Some(after), kept(base))
            }
            None => {
                let (added, changed, removed) =
                    proposal_changes(case, shown, &open.view, &case_view);
                (added, changed, removed, None, kept(case))
            }
        };
        Some(contract::Proposing {
            revision: self.revision,
            id: proposed.id.clone(),
            answers: proposal.and_then(|proposal| proposal.answers.clone()),
            commands: count(proposal.map_or(0, |proposal| proposal.steps.len())),
            added,
            changed,
            removed,
            described,
            after,
        })
    }

    /// Closes the proposal open, if one is, at `at`: the case's session is
    /// put back. `false` when none is open.
    fn closed(&mut self, at: f64) -> bool {
        let Some(open) = self.open.as_mut() else {
            return false;
        };
        let Some(proposed) = open.proposed.take() else {
            return false;
        };
        let draft = std::mem::replace(&mut open.session, proposed.case);
        // Only "none open" is refused, and one is.
        let _ = open
            .review
            .close(open.session.document(), draft.document(), at);
        true
    }

    /// What is shown has changed, the case or a proposal of it: a new
    /// revision, which the session shown goes on from, and every view
    /// derived again (PP3).
    fn show(&mut self, proposal: Option<String>) -> EditResult {
        let shown = self.open.as_ref().map_or(0, |open| open.session.revision());
        self.revision = self.revision.max(shown) + 1;
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.session.advance(self.revision);
        }
        self.derive();
        EditResult::Shown {
            revision: self.revision,
            proposal,
        }
    }

    /// Runs `change` on the open review; the problem list is made again
    /// when the review changed (FI10).
    fn reviewed(
        &mut self,
        change: impl FnOnce(
            &mut af_review::Review,
            af_review::Case<'_>,
        ) -> Result<Option<String>, af_review::Refusal>,
    ) -> contract::ReviewResult {
        let (Some(open), Ok(catalogue)) = (self.open.as_mut(), af_sccg::built_in()) else {
            return contract::ReviewResult::Refused {
                code: REVIEW_UNAVAILABLE.to_owned(),
                arguments: Vec::new(),
            };
        };
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue,
        };
        let before = open.review.revision();
        let marked: Vec<(String, Option<String>)> = open
            .review
            .marks()
            .iter()
            .map(|mark| (mark.node.clone(), mark.pass.clone()))
            .collect();
        let challenged: Vec<String> = open
            .review
            .challenge_marks()
            .iter()
            .map(|mark| mark.node.clone())
            .collect();
        match change(&mut open.review, case) {
            Ok(finding) => {
                if open.review.revision() != before {
                    open.problems = None;
                    // A finding a person resolved, edited, confirmed or
                    // removed is an earlier review's at once (MF17).
                    open.sessions.as_filed(&open.review);
                }
                let unmarked = marked
                    .into_iter()
                    .filter(|(node, pass)| {
                        !open
                            .review
                            .marks()
                            .iter()
                            .any(|mark| mark.node == *node && mark.pass == *pass)
                    })
                    .map(|(node, pass)| contract::Unmarked {
                        node,
                        pass,
                        challenge: None,
                    })
                    // The marks of CR6 a challenge took away, or removed.
                    .chain(
                        challenged
                            .into_iter()
                            .filter(|node| {
                                !open
                                    .review
                                    .challenge_marks()
                                    .iter()
                                    .any(|mark| mark.node == *node)
                            })
                            .map(|node| contract::Unmarked {
                                node,
                                pass: None,
                                challenge: Some(true),
                            }),
                    )
                    .collect();
                contract::ReviewResult::Done {
                    revision: open.review.revision(),
                    finding,
                    unmarked,
                }
            }
            Err(refusal) => contract::ReviewResult::Refused {
                code: refusal.code.to_owned(),
                arguments: refusal.arguments,
            },
        }
    }

    /// The case's glossary (L1, L2), its definitions in the interface
    /// language; `None` when nothing is open.
    pub fn glossary(&self) -> Option<contract::Glossary> {
        let open = self.open.as_ref()?;
        kept(&open.kept.glossary, || self.glossary_made())
    }

    /// The glossary, made from the document shown (`glossary`).
    fn glossary_made(&self) -> Option<contract::Glossary> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let found = af_terms::glossary(document, &self.language);
        // A case has no parameters (R34): a token there is plain text.
        let pattern = af_gsn::pattern::is_pattern(open.session.document());
        Some(contract::Glossary {
            revision: self.revision,
            language: self.language.clone(),
            packages: found
                .packages
                .into_iter()
                .map(|package| contract::GlossaryPackage {
                    name_language: convert::name_language(document.get(&package.id)),
                    id: package.id,
                    name: package.name,
                    addable: package.addable,
                    categories: package
                        .categories
                        .into_iter()
                        .map(|category| contract::GlossaryCategory {
                            name_language: convert::name_language(document.get(&category.id)),
                            id: category.id,
                            name: category.name,
                            uses: u32::try_from(category.uses).unwrap_or(u32::MAX),
                        })
                        .collect(),
                    terms: package
                        .terms
                        .into_iter()
                        .map(|term| contract::GlossaryTerm {
                            name_language: convert::name_language(document.get(&term.id)),
                            definition_texts: convert::lang_text(
                                document,
                                &convert::description_values(document.get(&term.id)),
                                &self.language,
                            ),
                            id: term.id,
                            kind: match term.kind {
                                af_terms::TermKind::Term => contract::TermKind::Term,
                                af_terms::TermKind::Expression => contract::TermKind::Expression,
                            },
                            name: term.name,
                            value: term.value,
                            definition: term.definition,
                            categories: term
                                .categories
                                .into_iter()
                                .map(|category| contract::GlossaryCategoryName {
                                    id: category.id,
                                    name: category.name,
                                })
                                .collect(),
                            source: term.source,
                            parameter: pattern && term.parameter,
                        })
                        .collect(),
                })
                .collect(),
        })
    }

    /// What refers to the term or category `id`, or to what it holds (L9),
    /// at the revision; `None` when nothing is open.
    pub fn glossary_uses(&self, id: &str) -> Option<contract::GlossaryUses> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let uses = af_terms::edit::uses(document, id)
            .into_iter()
            .map(|found| {
                let in_text = found.in_description;
                let node = open
                    .view
                    .nodes
                    .iter()
                    .chain(&open.view.descriptions)
                    .find(|node| node.id == found.element);
                let element = document.get(found.element.as_str());
                let named = |element: sacm::model::SacmElement<'_>| {
                    element
                        .name()
                        .and_then(|name| name.content())
                        .filter(|name| !name.is_empty())
                        .map(str::to_owned)
                };
                let (kind, label) = match (node, element.map(|element| element.kind())) {
                    (Some(node), _) => (contract::GlossaryUseKind::Node, node.identifier.clone()),
                    (
                        None,
                        Some(sacm::model::ElementKind::Term | sacm::model::ElementKind::Expression),
                    ) => (
                        contract::GlossaryUseKind::Term,
                        element
                            .and_then(named)
                            .or_else(|| element.and_then(|term| term.value()).map(str::to_owned))
                            .unwrap_or_else(|| found.element.clone()),
                    ),
                    (None, Some(sacm::model::ElementKind::Category)) => (
                        contract::GlossaryUseKind::Category,
                        element
                            .and_then(named)
                            .unwrap_or_else(|| found.element.clone()),
                    ),
                    _ => (contract::GlossaryUseKind::Other, found.element.clone()),
                };
                contract::GlossaryUse {
                    element: found.element,
                    kind,
                    label,
                    in_text,
                }
            })
            .collect();
        Some(contract::GlossaryUses {
            revision: self.revision,
            element: id.to_owned(),
            uses,
        })
    }

    /// Adds a term written `text`, named `name`, to the terminology package
    /// `package`, or to the file's one; with none, to a new one named
    /// `new_package_name` (W40). The term is the element answered.
    pub fn add_term(
        &mut self,
        package: Option<&str>,
        new_package_name: &str,
        name: &str,
        text: &str,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let place = af_terms::edit::Place {
            package,
            new_package_name,
        };
        match open.session.add_term(place, name, text) {
            Ok((made, record)) => self.changed(&record, Some(made.element)),
            Err(error) => term_refused(&error),
        }
    }

    /// The term's text written in the interface language, unchecked, as
    /// [`Core::set_text`].
    pub fn set_term_text(
        &mut self,
        id: &str,
        field: contract::TermField,
        text: &str,
    ) -> EditResult {
        let language = self.language.clone();
        self.set_term_text_as(id, field, text, &language, false)
    }

    /// [`Core::set_term_text_as`], `language` checked to be one of the
    /// case's two.
    pub fn set_term_text_in(
        &mut self,
        id: &str,
        field: contract::TermField,
        text: &str,
        language: &str,
    ) -> EditResult {
        self.set_term_text_as(id, field, text, language, true)
    }

    /// Sets the name, text, definition or source of the term `id` (W41):
    /// a definition in `language`, one of the two
    /// ([`Core::edit_languages`]; else `AF-EDIT-127`), into its value in it
    /// or a new one (LG1); a name replaced, taking `language` (LG6); a text
    /// and a source in none. `Unchanged` when it was that already.
    ///
    /// With `checked` false, `language` is written without that check: the
    /// interface language the page writes in until it chooses (LG2).
    fn set_term_text_as(
        &mut self,
        id: &str,
        field: contract::TermField,
        text: &str,
        language: &str,
        checked: bool,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match field {
            contract::TermField::Name if !checked => Ok(self.kept_name_language(Some(id))),
            _ if !checked => Ok(language.to_owned()),
            contract::TermField::Name => self.name_written_in(self.name_language(id), language),
            contract::TermField::Definition => self.written_in(language),
            contract::TermField::Text | contract::TermField::Source => Ok(language.to_owned()),
        };
        let language = match language {
            Ok(language) => language,
            Err(refusal) => return refusal,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let field = match field {
            contract::TermField::Name => af_terms::edit::TermField::Name,
            contract::TermField::Text => af_terms::edit::TermField::Text,
            contract::TermField::Definition => af_terms::edit::TermField::Definition,
            contract::TermField::Source => af_terms::edit::TermField::Source,
        };
        match open.session.set_term_text(id, field, text, &language) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(error) => term_refused(&error),
        }
    }

    /// Sets the categories of the term `id` (W41). `Unchanged` when they were
    /// those already.
    pub fn set_term_categories(&mut self, id: &str, categories: &[String]) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.set_term_categories(id, categories) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(error) => term_refused(&error),
        }
    }

    /// Removes the term `id` (W43): refused while anything refers to it
    /// (AF-TERM-009), as [`Core::glossary_uses`] says.
    pub fn remove_term(&mut self, id: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.remove_term(id) {
            Ok(record) => self.changed(&record, None),
            Err(error) => term_refused(&error),
        }
    }

    /// Adds a category named `name`, placed as [`Core::add_term`] places a
    /// term (W42). The category is the element answered.
    pub fn add_category(
        &mut self,
        package: Option<&str>,
        new_package_name: &str,
        name: &str,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let place = af_terms::edit::Place {
            package,
            new_package_name,
        };
        match open.session.add_category(place, name) {
            Ok((made, record)) => self.changed(&record, Some(made.element)),
            Err(error) => term_refused(&error),
        }
    }

    /// Renames the category `id` (W42), its language kept (W16): what the
    /// page does until it offers the name's language (LG6). `Unchanged`
    /// when it was named that.
    pub fn set_category_name(&mut self, id: &str, name: &str) -> EditResult {
        self.set_category_name_in(id, name, None)
    }

    /// Renames the category `id` (W42), in `language` when one is given
    /// (LG6): English, the case's second language, or the one the name has
    /// (empty for none; else `AF-EDIT-127`), which the name then takes;
    /// with none, its own kept. `Unchanged` when it was named that.
    pub fn set_category_name_in(
        &mut self,
        id: &str,
        name: &str,
        language: Option<&str>,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match language {
            None => None,
            Some(asked) => match self.name_written_in(self.name_language(id), asked) {
                Ok(language) => Some(language),
                Err(refusal) => return refusal,
            },
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .session
            .set_category_name(id, name, language.as_deref())
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(error) => term_refused(&error),
        }
    }

    /// Removes the category `id` (W43): refused while anything refers to it
    /// (AF-TERM-009).
    pub fn remove_category(&mut self, id: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.remove_category(id) {
            Ok(record) => self.changed(&record, None),
            Err(error) => term_refused(&error),
        }
    }

    /// Adds an empty argument package named `name` beside the argument
    /// package `beside`, or where W57 puts one when it is `None`. The
    /// package made is the element answered, which the interface then shows.
    pub fn add_module(&mut self, beside: Option<&str>, name: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.add_module(beside, name) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds an empty argument package named `name` inside the argument
    /// package `inside`, which then holds modules (W57, MX21 a). The
    /// package made is the element answered, which the interface then
    /// shows.
    pub fn add_module_inside(&mut self, inside: &str, name: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.add_module_inside(inside, name) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// The modules a new contract module may relate (W71), each with why
    /// it cannot when it has no interface or several. `None` when nothing
    /// is open.
    pub fn contract_participants(&self) -> Option<contract::ContractParticipants> {
        let open = self.open.as_ref()?;
        Some(contract::ContractParticipants {
            revision: self.revision,
            modules: commands::contract_participants(open.session.document())
                .into_iter()
                .map(|participant| contract::ContractParticipant {
                    id: participant.package,
                    identifier: participant.identifier,
                    refusal: participant.refusal.map(|refusal| refusal.code().to_owned()),
                })
                .collect(),
        })
    }

    /// The contract table of the contract module `id` (GSN v3 Table 2:9-1;
    /// contracts plan CA14), derived from the case as it is; `None` when
    /// nothing is open or `id` is no contract module the view draws.
    pub fn contract_table(&self, id: &str) -> Option<contract::ContractTable> {
        let open = self.open.as_ref()?;
        let table =
            af_gsn::contract_table::contract_table(open.session.document(), &open.view, id)?;
        Some(convert::contract_table(table, self.revision))
    }

    /// Makes a contract module named `name` relating the argument packages
    /// `participants`, through their interfaces (W71). The binding made is
    /// the element answered, which the interface then shows.
    pub fn add_contract_module(&mut self, name: &str, participants: &[String]) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.add_contract_module(name, participants) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Renames the argument package or contract module `id` (W58, W73).
    /// `Unchanged` when it was named that already.
    pub fn rename_module(&mut self, id: &str, name: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.rename_module(id, name) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets the name of the case's package `id` (W93), as the Case Explorer
    /// of `revision` offered it: one asked for at another revision is
    /// refused (AF-EDIT-009). In `language` when one is given (LG6):
    /// English, the case's second language, or the one the name has (empty
    /// for none; else `AF-EDIT-127`), which the name then takes; with none,
    /// its own kept. `Unchanged` when it was named that already.
    pub fn set_case_name(
        &mut self,
        id: &str,
        name: &str,
        language: Option<&str>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        if self.open.is_none() {
            return refused(NOTHING_OPEN);
        }
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let language = match language {
            None => None,
            Some(asked) => match self.name_written_in(self.name_language(id), asked) {
                Ok(language) => Some(language),
                Err(refusal) => return refusal,
            },
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.set_case_name(id, name, language.as_deref()) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets the description of the module, contract module or case `id`
    /// to `text` in `language`, one of the case's two
    /// ([`Core::edit_languages`]; else `AF-EDIT-127`), as a statement is
    /// written (W102, #1358): one SACM edit and one undo step. An empty
    /// text removes that language's, and the description with its last.
    /// `AF-EDIT-139` for any other element; `Unchanged` when it says that
    /// already.
    pub fn set_package_description(&mut self, id: &str, text: &str, language: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match self.written_in(language) {
            Ok(language) => language,
            Err(refusal) => return refusal,
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.set_package_description(id, text, &language) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the argument package or contract module `id` (W59, W73), as
    /// the Case Explorer of
    /// `revision` offered it: one asked for at another revision is refused
    /// (AF-EDIT-009). Shown, the whole case is shown after it.
    pub fn remove_module(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_module(id) {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the pattern package `id`, the copy of a pattern a use made,
    /// whole (W82; pattern templates plan, TP14, T5), as the Case Explorer
    /// of `revision` offered it: one asked for at another revision is
    /// refused (AF-EDIT-009); one an instance names, with AF-EDIT-106.
    /// Shown, the whole case is shown after it.
    pub fn remove_pattern(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_pattern(id) {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Where the statements of the whole case's nodes, and of the ACP
    /// descriptions, use the glossary's terms (L3, L4), derived at the
    /// revision in the interface language; `None` when nothing is open.
    pub fn term_uses(&self) -> Option<contract::TermUses> {
        let open = self.open.as_ref()?;
        kept(&open.kept.term_uses, || self.term_uses_made())
    }

    /// The term uses, made from the document shown (`term_uses`).
    fn term_uses_made(&self) -> Option<contract::TermUses> {
        let open = self.open.as_ref()?;
        let found = af_terms::glossary(open.session.document(), &self.language);
        let matcher = af_terms::Matcher::new(&found);
        // A byte offset of `text`, as JavaScript counts: UTF-16 code units.
        let utf16 = |text: &str, at: usize| {
            u32::try_from(text[..at].encode_utf16().count()).unwrap_or(u32::MAX)
        };
        // The ACPs' descriptions too, whose text is edited as a node's is.
        let nodes = open
            .view
            .nodes
            .iter()
            .chain(&open.view.descriptions)
            .filter_map(|node| {
                let text = node.statement.as_deref()?;
                let uses: Vec<contract::TermUse> = matcher
                    .find(text)
                    .into_iter()
                    .map(|occurrence| contract::TermUse {
                        start: utf16(text, occurrence.start),
                        end: utf16(text, occurrence.end),
                        term: occurrence.term,
                    })
                    .collect();
                (!uses.is_empty()).then(|| contract::NodeTermUses {
                    node: node.id.clone(),
                    uses,
                })
            })
            .collect();
        Some(contract::TermUses {
            revision: self.revision,
            language: self.language.clone(),
            nodes,
        })
    }

    /// After an accepted command: the new revision, and the view and diagram
    /// derived again from the document.
    fn changed(&mut self, record: &ChangeRecord, element: Option<String>) -> EditResult {
        self.revision = record.revision;
        self.layout += 1;
        // Made with the languages its texts are written in (LG7, #1322).
        let language = self.fallback();
        if let Some(open) = self.open.as_mut() {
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
        self.derive();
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
        }
    }

    /// Every view of the case shown derived again: after a command, and
    /// when another case is shown.
    fn derive(&mut self) {
        if let Some(open) = self.open.as_mut() {
            open.linked.draw(&self.language);
            open.view = view::view_linked(
                open.session.document(),
                &self.language,
                &open.linked.linked(),
            );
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

    /// Draws a shared leaf once, with a line from each node that uses it,
    /// when `once`; else once under each of them, the default (#996, View ▸
    /// Draw shared elements once). A change lays the diagram out again, at
    /// the same revision: nothing of the case changes. Answers whether
    /// anything changed.
    pub fn set_shared_leaves(&mut self, once: bool) -> bool {
        let shared = if once {
            SharedLeaves::Once
        } else {
            SharedLeaves::Copied
        };
        if shared == self.shared_leaves {
            return false;
        }
        self.shared_leaves = shared;
        if let Some(engine) = self.engine.as_mut() {
            engine.set_shared_leaves(shared);
        }
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.diagram = None;
            open.faces_wanted = false;
        }
        true
    }

    /// Changes the text sizes, which lays the diagram out again.
    pub fn set_style(&mut self, style: Style) {
        // Without an engine yet, checked as the engine checks it and kept.
        let changed = match self.engine.as_mut() {
            Some(engine) => engine.set_style(style),
            None => style != self.style && Engine::style_is_usable(style),
        };
        if !changed {
            return;
        }
        self.style = style;
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.diagram = None;
            open.faces_wanted = false;
        }
    }
}

/// AF-EDIT-007: nothing is open.
const NOTHING_OPEN: &str = "AF-EDIT-007";
/// AF-EDIT-008: there is nothing to undo, or nothing to redo.
const NOTHING_TO_DO: &str = "AF-EDIT-008";
/// The nodes and the ACPs' descriptions of a view by SACM id, made once for
/// a removal's list: a node listed is looked up, where each searched them
/// all, which grew with the square of what a removal takes (H4).
struct Listed<'v> {
    /// The view, for the search the index replaced (`reference`).
    #[cfg(test)]
    view: &'v View,
    /// The first node or description with each id, as a search in that
    /// order finds it.
    by_id: std::collections::HashMap<&'v str, &'v view::Node>,
    descriptions: std::collections::HashSet<&'v str>,
}

impl<'v> Listed<'v> {
    fn of(view: &'v View) -> Self {
        let mut by_id = std::collections::HashMap::new();
        for node in view.nodes.iter().chain(&view.descriptions) {
            by_id.entry(node.id.as_str()).or_insert(node);
        }
        Self {
            #[cfg(test)]
            view,
            by_id,
            descriptions: view
                .descriptions
                .iter()
                .map(|node| node.id.as_str())
                .collect(),
        }
    }

    /// A node, or an ACP's description, as a removal lists it.
    fn node(&self, id: &str) -> Option<RemovalNode> {
        #[cfg(test)]
        if reference::searching() {
            return reference::removal_node(self.view, id);
        }
        let node = self.by_id.get(id)?;
        Some(RemovalNode {
            acp_description: self.descriptions.contains(node.id.as_str()),
            id: node.id.clone(),
            kind: convert::node_kind(node.kind),
            identifier: node.shown_identifier(),
            name: node.name.clone(),
            statement: node.statement.clone(),
        })
    }
}

/// AF-EDIT-009: the document changed after the add menu, or the removal
/// shown, was made.
const OUT_OF_DATE: &str = "AF-EDIT-009";
/// AF-EDIT-010: libSACM refused the operations the writing rules made.
const NOT_MADE: &str = "AF-EDIT-010";
/// AF-EDIT-088: the architecture view is shown, and nothing is added in it
/// (CA13).
const ARCHITECTURE_READ_ONLY: &str = "AF-EDIT-088";
/// AF-EDIT-045: a text given holds a character a SACM file cannot hold (XML
/// 1.0 cannot represent it, as U+0001 or U+FFFF), which libSACM refuses.
const UNREPRESENTABLE: &str = "AF-EDIT-045";

/// The refusal of operations libSACM refused: AF-EDIT-045 for a text a file
/// cannot hold, which the user typed; AF-EDIT-010, a fault in the rules, for
/// any other.
fn not_made(error: &sacm::edit::BatchError) -> EditResult {
    refused(edit_code(error))
}

/// The code of an operation libSACM refused: a character a file cannot
/// hold, or a fault in the rules.
fn edit_code(error: &sacm::edit::BatchError) -> &'static str {
    match error.error() {
        sacm::edit::EditError::UnrepresentableCharacter { .. } => UNREPRESENTABLE,
        _ => NOT_MADE,
    }
}

/// AF-NEW-001: a new case could not be made (W51): a name the interface
/// gave holds a character a file cannot, or the document did not write and
/// read back. A fault, not something the user did.
const NEW_CASE_NOT_MADE: &str = "AF-NEW-001";
/// AF-SAVE-001: nothing is open to save.
const SAVE_NOTHING_OPEN: &str = "AF-SAVE-001";
/// A review report is not opened: a proposal is open and cannot be closed
/// (RR6).
const REVIEW_NOT_REPLACED: &str = "AF-REPORT-008";
/// The review changed while it was being saved: nothing was marked saved.
pub const REVIEW_CHANGED_MEANWHILE: &str = "AF-REPORT-009";
/// The report written did not read back: nothing was written (S1).
const REVIEW_NOT_WRITTEN: &str = "AF-REPORT-010";
/// AF-EXPORT-001: nothing is open to export, or the fonts it is drawn with
/// have not been handed in.
const EXPORT_NOTHING_OPEN: &str = "AF-EXPORT-001";
/// AF-EXPORT-002: a proposal is shown, and an export draws the case.
const EXPORT_PROPOSAL_SHOWN: &str = "AF-EXPORT-002";
/// AF-EXPORT-004: every module was asked of a case that has none.
/// AF-EXPORT-003 and AF-EXPORT-006 are `af_export::Refusal::code`'s.
const EXPORT_NO_MODULES: &str = "AF-EXPORT-004";
/// AF-EXPORT-009: the diagram was asked to be split at a node it cannot be
/// cut at: not a goal or strategy another node supports, or not in the
/// diagram shown (X2, DX7).
const EXPORT_NOT_A_CUT: &str = "AF-EXPORT-009";
/// AF-EXPORT-010: a split was asked of every module: only the diagram
/// shown is split.
const EXPORT_SPLIT_MODULES: &str = "AF-EXPORT-010";
/// AF-SAVE-002: libSACM refused to write the document.
const SAVE_NOT_WRITTEN: &str = "AF-SAVE-002";
/// AF-SAVE-003: what was written does not read back as the document.
const SAVE_NOT_READ_BACK: &str = "AF-SAVE-003";
/// AF-SAVE-008: a save to another folder is refused: a file the case cites
/// by a relative `href` is not there from its folder now, so the shell
/// cannot tell what to name it from the new one (module files plan SF8).
pub const SAVE_LINKED_NOT_THERE: &str = "AF-SAVE-008";
/// AF-SAVE-009: a save to another folder is refused: a relative `href`
/// cannot name the same file from the new folder (another drive).
pub const SAVE_LINKED_NOT_NAMED: &str = "AF-SAVE-009";
/// AF-SAVE-010: the file chosen is one the case cites: a linked file is
/// never written (SF5).
pub const SAVE_OVER_LINKED: &str = "AF-SAVE-010";
/// AF-SAVE-011: a save that rewrites the case's `href`s waits until no
/// proposal is open: the rewrite is a change to the case.
pub const SAVE_RELINK_IN_PROPOSAL: &str = "AF-SAVE-011";
/// AF-SAVE-012: a file a save to another folder would name anew is named
/// by an interface's proxy or an expression, which no edit rewrites (SF8).
pub const SAVE_LINKED_NOT_REWRITTEN: &str = "AF-SAVE-012";

/// AF-RECOVER-001: nothing is open.
const RECOVER_NOTHING_OPEN: &str = "AF-RECOVER-001";
/// Nothing is open to review, or the catalogue built in is not there.
const REVIEW_UNAVAILABLE: &str = "AF-REVIEW-010";
/// AF-RECOVER-002: not a recovery copy this version reads.
const RECOVER_UNKNOWN: &str = "AF-RECOVER-002";
/// AF-RECOVER-003: the copy's SACM is refused by a strict read.
const RECOVER_NOT_SACM: &str = "AF-RECOVER-003";
/// AF-RECOVER-004: the copy could not be made.
const RECOVER_NOT_WRITTEN: &str = "AF-RECOVER-004";
/// AF-RECOVER-005: the copy is larger than [`RECOVERY_BYTES_MAX`]: one found
/// is not read, and one that large is not kept (SD14).
pub const RECOVER_TOO_LARGE: &str = "AF-RECOVER-005";
/// AF-RECOVER-006: the copy holds changes to a case, and the file open is
/// read-only (GF-1), which takes none: not restored, and kept.
const RECOVER_INTO_READ_ONLY: &str = "AF-RECOVER-006";
/// AF-RECOVER-007: a copy is there but could not be read just now (held
/// open by another program, say): a shell says so and leaves it where it
/// is, to be offered again when its file is next opened (#1106).
pub const RECOVER_NOT_READ: &str = "AF-RECOVER-007";
/// AF-RECOVER-008: a copy is there but no later read will read it either
/// (a folder under its name, say): set aside as one the core cannot read is
/// (R7, #1106).
pub const RECOVER_NOT_READABLE: &str = "AF-RECOVER-008";
/// AF-RECOVER-009: no copy of the changes is kept, as the file's own copy
/// from an earlier session is held open by another program and nothing may
/// be written over it; kept again once it is read and set aside (#1116).
pub const RECOVER_HELD: &str = "AF-RECOVER-009";
/// The largest recovery copy read, and so the largest kept (SD14): 128 MiB,
/// room for the largest case libSACM reads with each of its characters
/// escaped in JSON, and a review as large as the largest report.
pub const RECOVERY_BYTES_MAX: u64 = 128 * 1024 * 1024;

/// The SCCG catalogue as the contract gives it (`Core::guidelines`).
fn guidelines() -> Option<contract::Guidelines> {
    let catalogue = af_sccg::built_in().ok()?;
    let roles = [
        af_sccg::Role::Claim,
        af_sccg::Role::Strategy,
        af_sccg::Role::Evidence,
        af_sccg::Role::Context,
        af_sccg::Role::Assumption,
        af_sccg::Role::Justification,
        af_sccg::Role::Challenge,
    ];
    // Each profile's roles: those whose GSN element it applies to.
    let roles_of = |profile: &str| -> Vec<String> {
        roles
            .iter()
            .filter(|role| {
                af_sccg::profile_of(catalogue, **role).is_some_and(|found| found.id == profile)
            })
            .map(|role| role.as_str().to_owned())
            .collect()
    };
    let source_name = |id: &str| {
        catalogue
            .reference_sources
            .iter()
            .find(|source| source.id == id)
            .map_or_else(|| id.to_owned(), |source| source.display_name.clone())
    };
    Some(contract::Guidelines {
        sccg_version: catalogue.sccg_version.clone(),
        schema_version: catalogue.schema_version.clone(),
        title: catalogue.document.title.clone(),
        copyright: catalogue.document.copyright.clone(),
        licence: contract::GuidelineLicence {
            id: catalogue.document.license.id.clone(),
            name: catalogue.document.license.name.clone(),
            url: catalogue.document.license.url.clone(),
        },
        categories: catalogue
            .categories
            .iter()
            .map(|category| contract::GuidelineCategory {
                id: category.id.clone(),
                title: category.title.clone(),
            })
            .collect(),
        guidelines: catalogue
            .guidelines
            .iter()
            .map(|guideline| contract::Guideline {
                id: guideline.id.clone(),
                category: guideline.category.clone(),
                title: guideline.title.clone(),
                statement: guideline.statement.clone(),
                short_rule: guideline.short_rule.clone(),
                rationale: guideline.rationale.clone(),
                review_prompts: guideline.review_prompts.clone(),
                examples: contract::GuidelineExamples {
                    bad: guideline.examples.bad.clone(),
                    good: guideline.examples.good.clone(),
                    problem: guideline.examples.problem.clone(),
                },
                references: guideline
                    .references
                    .iter()
                    .map(|reference| contract::GuidelineReference {
                        source: reference.source_id.clone(),
                        name: source_name(&reference.source_id),
                        clauses: reference.clauses.clone(),
                    })
                    .collect(),
                repairs: guideline
                    .tool
                    .repair
                    .iter()
                    .map(|repair| contract::GuidelineRepair {
                        action: repair.action.clone(),
                        statement: repair.statement.clone(),
                        element_role: repair.element_role.clone(),
                        attach_to: repair.attach_to.clone(),
                    })
                    .collect(),
                distinguish_from: guideline
                    .distinguish_from
                    .iter()
                    .map(|other| contract::GuidelineDistinction {
                        id: other.id.clone(),
                        note: other.note.clone(),
                    })
                    .collect(),
                roles: catalogue
                    .review_profiles
                    .iter()
                    .filter(|profile| profile.guideline_ids.contains(&guideline.id))
                    .flat_map(|profile| roles_of(&profile.id))
                    .collect(),
            })
            .collect(),
        retired: catalogue
            .retired_guidelines
            .iter()
            .map(|retired| contract::RetiredGuideline {
                id: retired.id.clone(),
                title: retired.title.clone(),
                replaced_by: retired.replaced_by.clone(),
                retired_in: retired.retired_in.clone(),
                note: retired.note.clone(),
            })
            .collect(),
        prechecks: catalogue
            .prechecks
            .iter()
            .map(|precheck| contract::GuidelinePrecheck {
                id: precheck.id.clone(),
                display_name: precheck.display_name.clone(),
                guideline_ids: precheck.related_guideline_ids.clone(),
                interpretation: precheck.interpretation.clone(),
            })
            .collect(),
        profiles: catalogue
            .review_profiles
            .iter()
            .map(|profile| contract::GuidelineProfile {
                id: profile.id.clone(),
                display_name: profile.display_name.clone(),
                description: profile.description.clone(),
                roles: roles_of(&profile.id),
                guideline_ids: profile.guideline_ids.clone(),
                passes: profile
                    .review_passes
                    .iter()
                    .map(|pass| contract::GuidelinePass {
                        id: pass.id.clone(),
                        display_name: pass.display_name.clone(),
                        question: pass.question.clone(),
                        guideline_ids: pass.guideline_ids.clone(),
                    })
                    .collect(),
            })
            .collect(),
    })
}

/// The problems an interactive export carries (X7, DX16): the list's errors
/// and warnings, as codes and arguments. Information is not a defect, and
/// the review's open findings are their own choice (`export_findings`),
/// without the agent that filed them.
fn export_problems(list: Vec<contract::Problem>) -> Vec<af_export::page::Problem> {
    use af_export::page::{Argument, Named, Problem, Severity};
    list.into_iter()
        .filter(|problem| problem.source != contract::ProblemSource::Review)
        .filter_map(|problem| {
            let severity = match problem.severity {
                contract::ProblemSeverity::Error => Severity::Error,
                contract::ProblemSeverity::Warning => Severity::Warning,
                contract::ProblemSeverity::Info => return None,
            };
            Some(Problem {
                code: problem.code,
                requirement: problem.requirement,
                severity,
                arguments: problem
                    .arguments
                    .into_iter()
                    .map(|argument| {
                        let value = match argument.value {
                            contract::ArgumentValue::Text(text) => Argument::Text(text),
                            contract::ArgumentValue::Count(count) => Argument::Count(count),
                        };
                        (argument.name, value)
                    })
                    .collect(),
                elements: problem
                    .elements
                    .into_iter()
                    .map(|element| Named {
                        id: element.id,
                        identifier: element.identifier,
                        kind: element.kind.map(view_kind),
                    })
                    .collect(),
            })
        })
        .collect()
}

/// The GSN view's kind of a node the contract names.
fn view_kind(kind: contract::NodeKind) -> af_gsn::view::NodeKind {
    use af_gsn::view::NodeKind as Kind;
    match kind {
        contract::NodeKind::Goal => Kind::Goal,
        contract::NodeKind::Strategy => Kind::Strategy,
        contract::NodeKind::Solution => Kind::Solution,
        contract::NodeKind::Context => Kind::Context,
        contract::NodeKind::Assumption => Kind::Assumption,
        contract::NodeKind::Justification => Kind::Justification,
        contract::NodeKind::ModuleReference => Kind::ModuleReference,
        contract::NodeKind::ContractReference => Kind::ContractReference,
        contract::NodeKind::Choice => Kind::Choice,
        contract::NodeKind::Neutral => Kind::Neutral,
        contract::NodeKind::Module => Kind::Module,
        contract::NodeKind::Contract => Kind::Contract,
    }
}

/// The review's open findings an interactive export carries (X7, DX16):
/// those on a node of the case, stale or not, each with the guidelines it
/// cites and their titles in the catalogue, what is wrong and how to repair
/// it. Never the reviewer, the agent's client, when it was filed or
/// resolved: names are personal data, and the review's own record stays in
/// the report (DL18).
fn export_findings(
    document: &sacm::model::Document,
    view: &View,
    review: &af_review::Review,
) -> Vec<af_export::page::Finding> {
    // A catalogue that did not load leaves out the titles and whether a
    // finding is stale, not the findings: one whose node is gone is dropped
    // with the nodes not drawn (`af_export::page`).
    let catalogue = af_sccg::built_in().ok();
    review
        .findings()
        .iter()
        .filter(|finding| finding.is_open_in(view))
        .filter_map(|finding| {
            let state = catalogue.map(|catalogue| {
                let case = af_review::Case {
                    document,
                    view,
                    catalogue,
                };
                review.state(case, finding)
            });
            let stale = match state {
                Some(af_review::State::Orphaned) => return None,
                Some(af_review::State::Stale(_)) => true,
                Some(af_review::State::Current) | None => false,
            };
            Some(af_export::page::Finding {
                id: finding.id.clone(),
                node: finding.node.clone(),
                guidelines: finding
                    .guidelines
                    .iter()
                    .map(|id| {
                        let title = catalogue
                            .and_then(|catalogue| catalogue.guideline(id))
                            .map(|guideline| guideline.title.clone());
                        (id.clone(), title)
                    })
                    .collect(),
                problem: finding.problem.clone(),
                repair: finding.repair.clone(),
                stale,
            })
        })
        .collect()
}

/// The problem list of `listed`, the problems of a document whose view is
/// `view` (`af_problems::problems`), with the open findings of `review`, at
/// `revision`: every problem counted by its severity, those of the diagram
/// among the information, each with its repairs.
pub(crate) fn problem_list(
    listed: Vec<af_problems::Problem>,
    document: &sacm::model::Document,
    view: &View,
    revision: u32,
    review: &af_review::Review,
) -> contract::Problems {
    let mut counts = DiagnosticCounts::default();
    // What the repairs read of the case, made once for the whole list (H4).
    let repairs = commands::Repairs::new(document, view);
    // A relationship a repair leaves with its description, named once (#944).
    let mut names = DescribedNames::default();
    let found = |finding: &Finding| {
        // As before: each finding's read the case again.
        #[cfg(test)]
        if reference::searching() {
            return commands::repairs(document, view, finding);
        }
        repairs.of(finding)
    };
    let problems = af_problems::with_review(listed, document, view, review)
        .into_iter()
        .map(|problem| {
            let severity = match problem.severity {
                af_problems::Severity::Error => {
                    counts.errors += 1;
                    contract::ProblemSeverity::Error
                }
                af_problems::Severity::Warning => {
                    counts.warnings += 1;
                    contract::ProblemSeverity::Warning
                }
                af_problems::Severity::Info => {
                    counts.infos += 1;
                    contract::ProblemSeverity::Info
                }
            };
            // TP14: a problem inside a pattern package is the pattern's,
            // which no edit changes, so it offers no repair: none of the
            // GSN rules', the pattern checks' or the registers'.
            let read_only = problem
                .elements
                .iter()
                .any(|id| af_terms::scope::pattern_package_id(document, id).is_some());
            // F1: a GSN problem is its finding, whose repairs the rules say.
            let finding = (problem.source == af_problems::Source::Gsn && !read_only)
                .then(|| {
                    Rule::ALL
                        .into_iter()
                        .find(|rule| rule.code() == problem.code)
                })
                .flatten()
                .map(|rule| Finding {
                    rule,
                    nodes: problem.elements.clone(),
                    relationship: problem.relationship.clone(),
                });
            // T3 (TP8): a pattern check, whose repairs its rule says.
            let checked = (problem.source == af_problems::Source::Gsn && !read_only)
                .then(|| {
                    af_gsn::parameters::PatternRule::ALL
                        .into_iter()
                        .find(|rule| rule.code() == problem.code)
                })
                .flatten()
                .map(|rule| af_gsn::parameters::PatternFinding {
                    rule,
                    elements: problem.elements.clone(),
                    argument: problem.arguments.first().and_then(|(name, value)| {
                        let name = ["token", "tokens", "topic"]
                            .into_iter()
                            .find(|known| known == name)?;
                        match value {
                            af_problems::Value::Text(text) => Some((name, text.clone())),
                            af_problems::Value::Count(_) => None,
                        }
                    }),
                });
            // W52, W103: a Resource or an Artifact nothing cites is removed.
            let uncited = (problem.source == af_problems::Source::Evidence && !read_only)
                .then(|| {
                    use af_registers::problems::Rule;
                    let artifact = if problem.code == Rule::ResourceUncited.code() {
                        false
                    } else if problem.code == Rule::ArtifactUncited.code() {
                        true
                    } else {
                        return None;
                    };
                    Some((problem.elements.first().cloned()?, artifact))
                })
                .flatten();
            let mut problem = convert::problem(problem, severity, view);
            if let Some(finding) = finding {
                problem.repairs = found(&finding)
                    .into_iter()
                    .map(|repair| convert::repair(repair, document, view, &mut names))
                    .collect();
            }
            if let Some(checked) = checked {
                problem.repairs = commands::pattern_repairs(document, view, &checked)
                    .into_iter()
                    .map(|repair| convert::repair(repair, document, view, &mut names))
                    .collect();
            }
            // #1307: the case's texts with no language, offered the dialog
            // that tags them (#1195).
            if problem.code == af_problems::UNTAGGED {
                problem.repairs = vec![contract::ProblemRepair::TagUntagged {}];
            }
            if let Some((element, artifact)) = uncited {
                problem.repairs = vec![if artifact {
                    // AF-REG-005 is raised only in a file that names
                    // nothing by an href, and AF-REG-003 only in one with
                    // no XPointer into itself: `af_registers::problems`
                    // asked it of this same document, so the hrefs are not
                    // read again here (#1407).
                    let refusal =
                        af_registers::edit::artifact_removal_with(document, &element, || false)
                            .map(|refusal| refusal.code().to_owned());
                    contract::ProblemRepair::RemoveArtifact {
                        artifact: element,
                        refusal,
                    }
                } else {
                    let refusal =
                        af_registers::edit::resource_removal_with(document, &element, || false)
                            .map(|refusal| refusal.code().to_owned());
                    contract::ProblemRepair::RemoveResource {
                        resource: element,
                        refusal,
                    }
                }];
            }
            problem
        })
        .collect();
    contract::Problems {
        revision,
        review_revision: review.revision(),
        problems,
        counts,
    }
}

/// The contract's rewrites as the session takes them.
fn relinked_of(documents: &[contract::Relinked]) -> Vec<af_session::Relinked> {
    documents
        .iter()
        .map(|each| af_session::Relinked {
            from: each.from.clone(),
            to: each.to.clone(),
        })
        .collect()
}

/// `document` as XMI by the strict save, read back as `document` (S1), or
/// the `AF-SAVE-*` code of why not.
pub(crate) fn checked_xmi(document: &sacm::model::Document) -> Result<String, &'static str> {
    let xmi = xmi::write(document, &WriteOptions::default()).map_err(|_| SAVE_NOT_WRITTEN)?;
    if reads_back_as(&xmi, document) {
        Ok(xmi)
    } else {
        Err(SAVE_NOT_READ_BACK)
    }
}

/// The envelope in `copy` and the document its XMI holds, by the strict read
/// a file is opened with, or the `AF-RECOVER-*` code of why not.
/// The recovery copy's envelope and its document, read strictly: none for a
/// file open read-only (GF-1), whose copy holds the review alone; none
/// either for a copy that holds the review alone, made of a file of the same
/// name open read-only, found for a file that can be edited (#1027): its
/// review is offered, and the document open is left as it is.
fn read_copy(
    copy: &[u8],
    read_only: bool,
) -> Result<(recovery::Envelope, Option<sacm::model::Document>), &'static str> {
    if !u64::try_from(copy.len()).is_ok_and(|length| length <= RECOVERY_BYTES_MAX) {
        return Err(RECOVER_TOO_LARGE);
    }
    let envelope = recovery::Envelope::read(copy).ok_or(RECOVER_UNKNOWN)?;
    if read_only || (envelope.xmi.is_empty() && envelope.review.is_some()) {
        return Ok((envelope, None));
    }
    let document = xmi::read(
        envelope.xmi.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .map_err(|_| RECOVER_NOT_SACM)?
    .into_document();
    Ok((envelope, Some(document)))
}

/// Whether `xmi`, read as a file is opened (a strict read), is `document`.
fn reads_back_as(xmi: &str, document: &sacm::model::Document) -> bool {
    matches!(
        xmi::read(xmi.as_bytes(), &ReadOptions::default().with_mode(Mode::Strict)),
        Ok(output) if output.document() == document
    )
}

/// Reserves every counter goal id the review names, in the case and in a
/// proposal open beside it, so that no node the application numbers is
/// given one (#1094), nor a node a pattern copies in (#1136).
fn reserve_named(open: &mut Open) {
    let named = open.review.counter_goals_named();
    let ids = || named.iter().map(String::as_str);
    open.session.reserve_ids(ids());
    // Defensive: no path names a new counter goal while a proposal is open
    // (recording is refused, a report closes it, a restore is refused), and
    // the case set aside shares the session's reserved ids already.
    if let Some(proposed) = open.proposed.as_mut() {
        proposed.case.reserve_ids(ids());
    }
}

/// Each finding recorded in the case (CR7, CR8) whose counter goal's id a
/// node that is not that counter goal has in the case shown, recorded no
/// longer, and recorded again once none has, as the session's history says
/// what made each node (`Review::retake`, #1092). First, every counter
/// goal id the review names is reserved, in the case and in a proposal open
/// beside it, so that no node the application numbers is given one (#1094):
/// on each revision, so after a recording, an undo or a redo, and when a
/// report is opened or a recovery copy restored.
fn retake(open: &mut Open) {
    reserve_named(open);
    let session = &open.session;
    let origin = |id: &str| match session.made_by(id) {
        Some(record) => af_review::Origin::Made {
            revision: record.revision,
            restored: matches!(record.command, af_session::Command::Restore),
        },
        None => af_review::Origin::Base,
    };
    if open.review.retake(&open.view, session.base(), origin) {
        open.problems = None;
        open.sessions.as_filed(&open.review);
    }
}

/// The rewrites of a save to another folder that `command` made (SF8),
/// each turned back when `back`, for an undo of it: none for any other.
fn relink_of(command: Option<&af_session::Command>, back: bool) -> Vec<af_session::Relinked> {
    match command {
        Some(af_session::Command::Relink { documents }) => documents
            .iter()
            .map(|each| {
                let (from, to) = if back {
                    (each.to.clone(), each.from.clone())
                } else {
                    (each.from.clone(), each.to.clone())
                };
                af_session::Relinked { from, to }
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The linked files read, and the proposals made with them and their
/// citations, named by `documents`' new names (SF8, SF6): each the same
/// file. Nothing for no rewrite.
fn rename_linked(open: &mut Open, documents: &[af_session::Relinked]) {
    if documents.is_empty() {
        return;
    }
    open.linked.rename(documents);
    let pairs: Vec<(String, String)> = documents
        .iter()
        .map(|each| (each.from.clone(), each.to.clone()))
        .collect();
    open.review.rename_linked(&pairs);
    open.review.set_linked(open.linked.digests());
}

/// The first file of `documents` to be named anew that an `href` of a
/// proxy or an expression names (SF8): no edit rewrites one, so it would be
/// left to name another file from the new folder.
fn relink_blocked(
    document: &sacm::model::Document,
    documents: &[af_session::Relinked],
) -> Option<String> {
    let xmi = checked_xmi(document).ok()?;
    linked::href_counts(&xmi)
        .into_iter()
        .find(|(part, count)| {
            documents.iter().any(|each| each.from == *part)
                && *count > linked::end_count(document, part)
        })
        .map(|(part, _)| part)
}

fn write_refused(code: &str) -> WriteResult {
    WriteResult::Refused {
        code: code.to_owned(),
    }
}

/// The pattern's view of the copy that holds the element `id` (TP14), or
/// `None` for an element of no pattern package of the case: what the
/// pattern's diagram draws it in, where the case's view leaves it out.
fn copy_view(document: &sacm::model::Document, id: &str, language: &str) -> Option<view::View> {
    let copy = af_terms::scope::pattern_package_id(document, id)?;
    view::pattern_view(document, &copy, language)
}

/// The view of the package `package` as the canvas shows it: a pattern
/// package's own diagram (TP14), or an argument package's or contract
/// module's view of `whole` (A5, R30); `None` for any other package.
fn shown_view(
    document: &sacm::model::Document,
    whole: &view::View,
    package: &str,
    language: &str,
) -> Option<view::View> {
    view::pattern_view(document, package, language)
        .or_else(|| view::of_package(document, whole, package))
}

/// The views every module's export draws, in the Case Explorer's order:
/// each argument package's and contract module's argument view (R30), and
/// each module of modules' architecture view (MX21, CA9), after its
/// argument view when it mixes the two. `true` marks an architecture view.
/// The export dialog counts the files by the same rule from the packages
/// (`moduleFiles` in ui/src/export/ExportSvgDialog.tsx): a change here changes it.
fn export_views(packages: Vec<Package>) -> Vec<(String, bool)> {
    let mut views = Vec::new();
    for package in packages {
        // A pattern package's diagram is the pattern's, not the case's (TP14).
        if package.opens && !package.pattern {
            views.push((package.id.clone(), false));
        }
        if package.architecture && package.holds_modules {
            views.push((package.id, true));
        }
    }
    views
}

/// The name of `element`, or `unnamed`, the interface's words, where it has
/// none: as a piece of a title, with its language (#1190).
fn named_part(
    element: Option<sacm::model::SacmElement<'_>>,
    unnamed: &str,
) -> af_export::page::TitlePart {
    let name = element
        .and_then(|element| element.name())
        .and_then(|name| name.content())
        .map(str::trim)
        .filter(|name| !name.is_empty());
    af_export::page::TitlePart {
        text: name.unwrap_or(unnamed).to_owned(),
        language: name.map(|_| convert::name_language(element)),
    }
}

/// The name of the package `id`, or `words`' for a package with none.
fn module_name(
    document: &sacm::model::Document,
    id: &str,
    words: &contract::ExportWords,
) -> String {
    named_part(document.get(id), &words.unnamed_module).text
}

/// An exported diagram's title (DX4): `package`'s diagram or the whole
/// case's, its argument view or, with `architecture`, its architecture
/// view (contracts plan CA9), in `words`. Cut where it quotes the case's
/// text, each in its own language (#1190).
fn diagram_title(
    document: &sacm::model::Document,
    package: Option<&str>,
    architecture: bool,
    words: &contract::ExportWords,
) -> (String, Vec<af_export::page::TitlePart>) {
    let case = document
        .roots()
        .find(|root| root.kind() == sacm::model::ElementKind::AssuranceCasePackage);
    let case = named_part(case, &words.unnamed_case);
    let (module_title, case_title) = if architecture {
        (
            &words.module_architecture_title,
            &words.case_architecture_title,
        )
    } else {
        (&words.module_title, &words.case_title)
    };
    let module = package.map(|id| named_part(document.get(id), &words.unnamed_module));
    let template = if module.is_some() {
        module_title
    } else {
        case_title
    };
    let quoted: Vec<(&str, &af_export::page::TitlePart)> = std::iter::once(("case", &case))
        .chain(module.as_ref().map(|module| ("module", module)))
        .collect();
    let values: Vec<(&str, &str)> = quoted
        .iter()
        .map(|(name, part)| (*name, part.text.as_str()))
        .collect();
    let parts: Vec<af_export::page::TitlePart> = af_export::fill_parts(template, &values)
        .into_iter()
        .map(|(text, value)| af_export::page::TitlePart {
            text: text.to_owned(),
            language: value.and_then(|value| quoted[value].1.language.clone()),
        })
        .collect();
    let title = parts.iter().map(|part| part.text.as_str()).collect();
    (title, parts)
}

/// An exported diagram's description (DX4): what `laid` draws, counted;
/// the modules and contract modules of an architecture view (CA9).
fn diagram_description(
    laid: &af_layout::Diagram,
    architecture: bool,
    words: &contract::ExportWords,
) -> String {
    let counts = af_export::counts(laid);
    if architecture {
        return af_export::fill(
            &words.architecture_description,
            &[
                ("modules", &counts.modules.to_string()),
                ("contracts", &counts.contracts.to_string()),
            ],
        );
    }
    af_export::fill(
        &words.description,
        &[
            ("goals", &counts.goals.to_string()),
            ("strategies", &counts.strategies.to_string()),
            ("solutions", &counts.solutions.to_string()),
            ("undeveloped", &counts.undeveloped.to_string()),
        ],
    )
}

/// Marks where the statements of `laid`'s nodes use the glossary's terms
/// (L5), on the lines `engine` set them on: the canvas's underlines and an
/// export's, from one geometry.
fn mark_terms(
    engine: &mut Engine,
    document: &sacm::model::Document,
    view: &View,
    language: &str,
    laid: &mut af_layout::Diagram,
) {
    let found = af_terms::glossary(document, language);
    if found
        .packages
        .iter()
        .all(|package| package.terms.is_empty())
    {
        return;
    }
    let matcher = af_terms::Matcher::new(&found);
    let statements: std::collections::HashMap<&str, &str> = view
        .nodes
        .iter()
        .filter_map(|node| Some((node.id.as_str(), node.statement.as_deref()?)))
        .collect();
    let mut marker = engine.term_marker();
    for node in &mut laid.nodes {
        let Some(statement) = statements.get(node.id.as_str()) else {
            continue;
        };
        let uses: Vec<(std::ops::Range<usize>, String)> = matcher
            .find(statement)
            .into_iter()
            .map(|occurrence| (occurrence.start..occurrence.end, occurrence.term))
            .collect();
        if !uses.is_empty() {
            node.terms = marker.term_marks(node, statement, &uses);
        }
    }
}

/// Marks the web addresses the drawn names and statements of `laid`'s
/// nodes hold (#1038, CS4), on the lines `engine` set them on.
fn mark_links(engine: &mut Engine, view: &View, laid: &mut af_layout::Diagram) {
    let texts: std::collections::HashMap<&str, (Option<&str>, Option<&str>)> = view
        .nodes
        .iter()
        .chain(&view.descriptions)
        .filter(|node| {
            [&node.name, &node.statement]
                .into_iter()
                .flatten()
                .any(|text| text.contains("http://") || text.contains("https://"))
        })
        .map(|node| {
            (
                node.id.as_str(),
                (node.name.as_deref(), node.statement.as_deref()),
            )
        })
        .collect();
    if texts.is_empty() {
        return;
    }
    let mut marker = engine.term_marker();
    for node in &mut laid.nodes {
        if let Some((name, statement)) = texts.get(node.id.as_str()) {
            node.links = marker.link_marks(node, *name, *statement);
        }
    }
}

/// The away elements `ids`, each by its identifier and the module identifier
/// (MX5) of the argument package it is in, which is not the cited
/// element's: what a refused removal (W63) or a refused clearing of the
/// public mark (W67) names.
/// The module identifiers (MX5) of the argument packages the interfaces
/// `interfaces` implement, each once, in order.
fn shared_again(document: &sacm::model::Document, interfaces: &[String]) -> Vec<String> {
    let mut modules: Vec<String> = Vec::new();
    for interface in interfaces {
        if let Some(package) = document
            .get(interface.as_str())
            .and_then(|interface| interface.implements())
        {
            let module = view::module_identifier(document, package.as_str())
                .unwrap_or_else(|| package.as_str().to_owned());
            if !modules.contains(&module) {
                modules.push(module);
            }
        }
    }
    modules
}

fn citers(
    document: &sacm::model::Document,
    view: &view::View,
    ids: &[String],
) -> Vec<contract::RemovalCiter> {
    ids.iter()
        .filter_map(|citer| {
            let node = view.nodes.iter().find(|node| node.id == *citer)?;
            let package = view::argument_package_of(document, citer);
            Some(contract::RemovalCiter {
                id: node.id.clone(),
                kind: convert::node_kind(node.kind),
                identifier: node.identifier.clone(),
                module: package
                    .as_deref()
                    .and_then(|package| view::module_identifier(document, package))
                    .or(package)
                    .unwrap_or_else(|| node.id.clone()),
            })
        })
        .collect()
}

/// Whether proposal `id` has a step that writes a node's own text (W62,
/// #1366, `Command::own_text_of`).
fn writes_own_text(open: &Open, id: &str) -> bool {
    open.review.proposal(id).is_some_and(|proposal| {
        proposal
            .steps
            .iter()
            .any(|step| step.command.own_text_of().is_some())
    })
}

/// W62 (#1366): the first command of `run`, each as it ran by the place,
/// from 0, of its step ([`af_review::Review::made_run`], `Since::run`),
/// that writes the own text of a node `on_view` draws away on `on`, where
/// it is, or `left` draws away on what the commands leave, with that
/// place and AF-EDIT-067.
pub(crate) fn own_text_refused(
    on: &sacm::model::Document,
    on_view: &view::View,
    left: &view::View,
    run: &[(usize, af_session::Command)],
) -> Option<(usize, &'static str)> {
    run.iter().find_map(|(index, command)| {
        let element = command.own_text_of()?;
        on.get(element)
            .and_then(|_| commands::away_text_refused(on_view, element))
            .or_else(|| commands::away_text_refused(left, element))
            .map(|refusal| (*index, refusal.code()))
    })
}

#[cfg(test)]
thread_local! {
    /// How many times an accept or a Make again made a proposal's steps to
    /// check W62 (#1366): never for a case with no linked file read.
    static W62_REMADE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The elements whose own text proposal `id` clears (W95, #742), each with
/// the place of its step, from 0.
fn clears_away_text<'o>(open: &'o Open, id: &str) -> Vec<(usize, &'o str)> {
    open.review
        .proposal(id)
        .map(|proposal| {
            proposal
                .steps
                .iter()
                .enumerate()
                .filter_map(|(index, step)| match &step.command {
                    af_session::Command::ClearAwayText { element } => {
                        Some((index, element.as_str()))
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn refused(code: &str) -> EditResult {
    EditResult::Refused {
        code: code.to_owned(),
    }
}

/// What a piece of evidence supports or challenges through an away
/// solution, in the contract's form.
fn evidence_away(through: af_registers::evidence::ThroughAway) -> contract::EvidenceAway {
    contract::EvidenceAway {
        target: evidence_target(through.target),
        away: through.away,
        module: through.module,
    }
}

/// What a piece of evidence supports or challenges, in the contract's form.
fn evidence_target(target: af_registers::evidence::Target) -> contract::EvidenceTarget {
    use af_registers::evidence::Target;
    match target {
        Target::Node(node) => contract::EvidenceTarget::Node {
            id: node.id,
            identifier: node.identifier,
        },
        Target::Line {
            relationship,
            from,
            to,
        } => contract::EvidenceTarget::Line {
            relationship,
            from: contract::EvidenceNode {
                id: from.id,
                identifier: from.identifier,
            },
            to: Box::new(evidence_target(*to)),
        },
        Target::Relationship { relationship } => {
            contract::EvidenceTarget::Relationship { relationship }
        }
    }
}

/// A glossary change refused: its `AF-TERM-*` code, or [`not_made`]'s when
/// libSACM refused the operations.
fn term_refused(error: &af_terms::edit::TermError) -> EditResult {
    match error {
        af_terms::edit::TermError::Refused(refusal) => refused(refusal.code()),
        af_terms::edit::TermError::Edit(error) => not_made(error),
    }
}

fn target(parent: Option<&str>) -> Target<'_> {
    parent.map_or(Target::Canvas, Target::Node)
}

/// The node `at`, or with `line` the line from one node to another of the
/// relationship `at`.
fn challenged<'a>(at: &'a str, line: Option<(&'a str, &'a str)>) -> Challenged<'a> {
    match line {
        Some((from, to)) => Challenged::Line {
            relationship: at,
            from,
            to,
        },
        None => Challenged::Node(at),
    }
}

/// The view's codes about one element or relationship.
fn codes(view: &View, id: &str) -> Vec<ViewCode> {
    view.findings
        .iter()
        .filter(|finding| finding.element == id)
        .map(|finding| ViewCode {
            code: finding.code.as_str().to_owned(),
            end: finding.end.clone(),
        })
        .collect()
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// A time a shell gave, as whole milliseconds since 1970, never before it.
fn millis(at: f64) -> u64 {
    at.max(0.0) as u64
}

/// The largest case file libSACM reads, in bytes (`xmi::Limits`, 32 MiB):
/// a shell reads a case at most to this and one byte more (SD14).
pub fn case_bytes_max() -> u64 {
    xmi::Limits::default().max_input_bytes()
}

/// libSACM's refusal of an input of `length` bytes, over its size limit
/// (SACM-SEC-003), as its strict read gives it.
fn too_large(length: u64) -> Refusal {
    let count = |name: &str, count: u64| MessageArgument {
        name: name.to_owned(),
        value: ArgumentValue::Count(count),
        language: None,
    };
    Refusal {
        code: "SACM-SEC-003".to_owned(),
        template: "SACM-SEC-003/input-bytes".to_owned(),
        arguments: vec![count("size", length), count("max", case_bytes_max())],
        line: None,
        column: None,
    }
}

/// An argument of a refusal: a name, an id or a count. libSACM's English
/// prose is left out (`None`), since the core sends codes, not sentences.
fn argument(argument: &sacm::diagnostic::Argument) -> Option<MessageArgument> {
    let value = match argument.value() {
        sacm::diagnostic::ArgumentValue::Count(count) => ArgumentValue::Count(*count),
        sacm::diagnostic::ArgumentValue::Prose(_) => return None,
        other => ArgumentValue::Text(other.to_string()),
    };
    Some(MessageArgument {
        name: argument.name().to_owned(),
        value,
        language: None,
    })
}

/// The identifiers relationships that keep a description written for the
/// premises they had are named by (#929, #937), each relationship looked
/// up once: a Move… menu asks it of every place, which may all name the
/// same one (H4 of `docs/roadmap/responsiveness.md`).
#[derive(Default)]
pub(crate) struct DescribedNames {
    known: std::collections::HashMap<String, Option<String>>,
}

impl DescribedNames {
    /// The relationships `described` by the identifier of the node each is
    /// to, each once: for a challenge of a line, the node that line leaves.
    pub(crate) fn of(
        &mut self,
        document: &sacm::model::Document,
        view: &View,
        described: &[String],
    ) -> Vec<String> {
        let mut named: Vec<String> = Vec::new();
        for relationship in described {
            let identifier = self
                .known
                .entry(relationship.clone())
                .or_insert_with(|| {
                    let target = document
                        .get(relationship.as_str())?
                        .target()?
                        .as_str()
                        .to_owned();
                    let node = view
                        .edges
                        .iter()
                        .find(|edge| edge.relationship == target)
                        .map_or(target.as_str(), |edge| edge.from.as_str());
                    view.nodes
                        .iter()
                        .find(|drawn| drawn.id == node)
                        // As the whole case's view shows it (M11): `[Module]G1`.
                        .map(|drawn| drawn.shown_identifier())
                })
                .clone();
            if let Some(identifier) = identifier
                && !named.contains(&identifier)
            {
                named.push(identifier);
            }
        }
        named
    }
}

/// What the document `shown`, as `shown_view` draws it, adds, changes and
/// removes against `case`, as `case_view` draws it (PP4): the nodes (by
/// SACM id) and lines (by relationship id) it adds and changes, and the
/// nodes it removes. A proposal open, and one an agent previews (DL9).
pub(crate) fn proposal_changes(
    case: &sacm::model::Document,
    shown: &sacm::model::Document,
    shown_view: &View,
    case_view: &View,
) -> (Vec<String>, Vec<String>, Vec<contract::ProblemElement>) {
    let changes = sacm::compare::changes(case, shown);
    // The node or line an element is, or is a part of, as `view` draws it.
    let drawn = |id: &sacm::model::ElementId, document: &sacm::model::Document, view: &View| {
        let mut at = document.get(id);
        while let Some(element) = at {
            let id = element.id().as_str();
            if view.nodes.iter().any(|node| node.id == id)
                || view.edges.iter().any(|edge| edge.relationship == id)
            {
                return Some(id.to_owned());
            }
            at = element.parent();
        }
        None
    };
    let mut added: Vec<String> = Vec::new();
    let mut changed: Vec<String> = Vec::new();
    let mut note = |id: String, made: bool| {
        if made {
            if !added.contains(&id) {
                added.push(id);
            }
        } else if !changed.contains(&id) {
            changed.push(id);
        }
    };
    for id in changes.created_ids() {
        if let Some(drawn) = drawn(id, shown, shown_view) {
            // A part made for a node or line the case has, as a first
            // statement is: the node changed.
            let made = case.get(&drawn).is_none();
            note(drawn, made);
        }
    }
    for id in changes.changed_ids() {
        if let Some(drawn) = drawn(id, shown, shown_view) {
            let made = case.get(&drawn).is_none();
            note(drawn, made);
        }
    }
    let mut removed = Vec::new();
    for id in changes.deleted_ids() {
        // A line removed, its nodes kept: they changed.
        for edge in case_view
            .edges
            .iter()
            .filter(|edge| edge.relationship == id.as_str())
        {
            for end in [&edge.from, &edge.to] {
                if shown_view.nodes.iter().any(|node| node.id == *end) {
                    note(end.clone(), false);
                }
            }
        }
        match case_view.nodes.iter().find(|node| node.id == id.as_str()) {
            Some(node) => removed.push(contract::ProblemElement {
                id: node.id.clone(),
                identifier: Some(node.shown_identifier()),
                kind: Some(convert::node_kind(node.kind)),
            }),
            // A part of a node or line the proposal keeps: it changed.
            None => {
                if let Some(drawn) = drawn(id, case, case_view)
                    && shown.get(&drawn).is_some()
                {
                    note(drawn, false);
                }
            }
        }
    }
    // A node made public or private: the citations that publish it are in
    // an interface, which no node or line draws (R26, W67), so the node
    // itself changed.
    let was_public: std::collections::HashMap<&str, bool> = case_view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.public))
        .collect();
    for node in &shown_view.nodes {
        if was_public
            .get(node.id.as_str())
            .is_some_and(|public| *public != node.public)
        {
            note(node.id.clone(), false);
        }
    }
    changed.retain(|id| !added.contains(id));
    (added, changed, removed)
}

/// The place among the node `id`'s descriptions (1 for the second) of its
/// further description `key`, its SACM id, or `None` where `key` is none of
/// them now (#1364).
fn further_place(document: &sacm::model::Document, id: &str, key: &str) -> Option<usize> {
    commands::further_description_ids(document, id)
        .iter()
        .position(|each| each == key)
        .map(|at| at + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (String, sacm::model::Document) {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/sacm/sacm_example_core_argument.sacm.xmi"
        );
        let text = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("setup: {error}"));
        let document = match xmi::read(
            text.as_bytes(),
            &ReadOptions::default().with_mode(Mode::Strict),
        ) {
            Ok(output) => output.into_document(),
            Err(error) => panic!("setup: {error:?}"),
        };
        (text, document)
    }

    #[test]
    fn bytes_that_read_back_as_another_document_are_not_given_out() {
        let (text, document) = sample();
        assert!(reads_back_as(&text, &document));
        // One letter of one statement different: a writer that lost or
        // changed anything would read back like this.
        let changed = text.replacen("safe", "sAfe", 1);
        assert_ne!(changed, text, "setup: the sample says `safe`");
        assert!(!reads_back_as(&changed, &document));
        // Bytes a strict read refuses are not the document either.
        assert!(!reads_back_as("<not-sacm/>", &document));
    }

    /// How many pattern files have been read on this thread, for the names
    /// of the patterns proposed uses name or for what a new pattern says.
    fn pattern_files_read() -> usize {
        convert::PATTERN_FILES_READ.with(std::cell::Cell::get)
    }

    /// An agent's request, on a file.
    fn agent() -> AgentContext<'static> {
        AgentContext {
            answerer: "file-1",
            case: "case.sacm.xmi",
            client: Some("Test"),
            session: "s1",
            at: 1_764_000_000_000.0,
            mode: af_agent::modes::FILE,
        }
    }

    /// An agent's proposal that names G1 `name`, filed: its id.
    fn propose_name(core: &mut Core, name: &str) -> String {
        let Ok(af_agent::Answer::Overview(overview)) =
            core.answer(af_agent::Request::CaseOverview, agent())
        else {
            panic!("overview");
        };
        let command = serde_json::json!({ "command": "setText", "element": "G1",
            "field": "Name", "text": name, "language": "en" });
        let proposed = core.answer(
            af_agent::Request::Propose(af_agent::ProposeRequest {
                commands: vec![af_agent::ProposedCommand(
                    command.as_object().cloned().unwrap_or_default(),
                )],
                answers: None,
                state: overview.of.state,
                preview: Some(false),
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
            agent(),
        );
        match proposed {
            Ok(af_agent::Answer::Proposed(filed)) => filed.proposal.expect("filed"),
            other => panic!("{other:?}"),
        }
    }

    fn w62_remade() -> u32 {
        W62_REMADE.with(std::cell::Cell::get)
    }

    /// #1366: an accept makes a proposal's steps again to ask W62 of the
    /// texts it writes only where a linked file is read; a case that reads
    /// none, most of them, is not made again for it.
    #[test]
    fn issue_1366_a_case_with_no_linked_file_read_is_not_made_again_for_w62() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/sacm/");
        let read = |name: &str| {
            std::fs::read_to_string(format!("{folder}{name}"))
                .unwrap_or_else(|error| panic!("setup: {error}"))
        };
        let mut core = Core::without_fonts(Style::default(), "en");
        assert!(matches!(
            core.open(read("linked-case.sacm.xmi").as_bytes()),
            contract::OpenResult::Opened { .. }
        ));
        let id = propose_name(&mut core, "Renamed");
        let before = w62_remade();
        let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
        assert!(
            matches!(accepted, EditResult::Applied { .. }),
            "{accepted:?}"
        );
        assert_eq!(w62_remade(), before, "made again with no file read");
        // With the file read, it is.
        assert!(matches!(
            core.link_file(
                "linked-steering.sacm.xmi",
                read("linked-steering.sacm.xmi").as_bytes()
            ),
            contract::LinkResult::Read { .. }
        ));
        let id = propose_name(&mut core, "RenamedAgain");
        let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_002.0);
        assert!(
            matches!(accepted, EditResult::Applied { .. }),
            "{accepted:?}"
        );
        assert_eq!(w62_remade(), before + 1, "asked once with the file read");
    }

    /// An agent proposes a use of the pattern file `pattern` on `goal`, its
    /// texts read in `language`.
    fn propose_use(core: &mut Core, goal: &str, pattern: &str, language: &str) {
        let Ok(af_agent::Answer::Overview(overview)) =
            core.answer(af_agent::Request::CaseOverview, agent())
        else {
            panic!("overview");
        };
        let command = serde_json::json!({
            "command": "usePattern",
            "pattern": pattern,
            "goal": goal,
            "package": null,
            "values": [{ "token": "{list}", "value": "the shell's command table" }],
            "balls": [
                { "ball": "optional", "element": "A1", "included": false },
                { "ball": "many", "element": "G2", "instances": [[{ "token": "{command}", "value": "open_case" }]] }
            ],
            "takeStatement": false,
            "language": language
        });
        let proposed = core.answer(
            af_agent::Request::Propose(af_agent::ProposeRequest {
                commands: vec![af_agent::ProposedCommand(
                    command.as_object().cloned().unwrap_or_default(),
                )],
                answers: None,
                state: overview.of.state,
                preview: Some(false),
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
            agent(),
        );
        assert!(
            matches!(proposed, Ok(af_agent::Answer::Proposed(_))),
            "{proposed:?}"
        );
    }

    /// #885: a proposed use names its pattern from the pattern file, read
    /// once for its text and language, not again at each conversion of
    /// the review, which is after every edit, accept and reject; and the
    /// names are those read at every conversion before.
    #[test]
    fn issue_885_a_proposed_uses_pattern_file_is_read_once_for_its_names() {
        let pattern = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/sacm/pattern-use.sacm.xmi"
        ))
        .unwrap_or_else(|error| panic!("setup: {error}"));
        let renamed = pattern.replacen(
            "<name content=\"Argument over each command\" />",
            "<name content=\"Argument over every command\" />",
            1,
        );
        assert_ne!(renamed, pattern, "setup: the pattern's name");
        let mut core = Core::without_fonts(Style::default(), "en");
        assert!(
            matches!(
                core.new_case("Shell case", "Main argument"),
                OpenResult::Opened { .. }
            ),
            "setup"
        );
        let goal = core
            .outline()
            .and_then(|outline| outline.rows.first().map(|row| row.id.clone()))
            .unwrap_or_else(|| panic!("setup: G1"));
        // Four uses: one pattern file twice in English and once in
        // Japanese, and another file once: three to read.
        let before = pattern_files_read();
        propose_use(&mut core, &goal, &pattern, "en");
        propose_use(&mut core, &goal, &pattern, "en");
        propose_use(&mut core, &goal, &pattern, "ja");
        propose_use(&mut core, &goal, &renamed, "en");
        let mut shown = Vec::new();
        for _ in 0..3 {
            shown.push(core.review().unwrap_or_else(|| panic!("a review")));
        }
        assert!(matches!(
            core.set_text(&goal, contract::TextField::Statement, "The shell is safe."),
            EditResult::Applied { .. }
        ));
        shown.push(core.review().unwrap_or_else(|| panic!("a review")));
        assert!(
            pattern_files_read() - before == 3,
            "read {} times",
            pattern_files_read() - before
        );
        // Each named as the file says, in the language it was asked in,
        // and the review as it was when every file was read again.
        let names = |review: &contract::Review| -> Vec<(Vec<String>, Option<String>)> {
            review
                .proposals
                .iter()
                .map(|proposal| {
                    let change = &proposal.changes[0];
                    assert_eq!(change.command, "usePattern");
                    (change.texts.clone(), change.text_languages[0].clone())
                })
                .collect()
        };
        let read = |text: &str, language: &str| {
            let mut fresh = convert::PatternFiles::default();
            fresh.names(text, language)
        };
        let expected = vec![
            read(&pattern, "en"),
            read(&pattern, "en"),
            read(&pattern, "ja"),
            read(&renamed, "en"),
        ];
        assert_eq!(
            expected[0].0,
            [
                "Argument over each command",
                "argument-over-each-command",
                "1.1"
            ]
        );
        assert_eq!(expected[3].0[0], "Argument over every command");
        for review in &shown {
            assert_eq!(names(review), expected);
        }
        let as_before = reference::with(|| core.review());
        assert_eq!(
            format!("{:?}", shown.last()),
            format!("{as_before:?}"),
            "the review as before #885"
        );
    }

    /// #885: what a conversion of the review did not ask for, a pattern
    /// file the review no longer holds, is not kept past it.
    #[test]
    fn issue_885_a_pattern_file_no_longer_asked_for_is_not_kept() {
        let (first, second) = ("<first/>", "<second/>");
        let mut names = convert::PatternFiles::default();
        let start = pattern_files_read();
        names.names(first, "en");
        names.names(first, "en");
        names.settle();
        assert_eq!(pattern_files_read() - start, 1);
        names.names(first, "en");
        names.names(second, "en");
        names.settle();
        assert_eq!(pattern_files_read() - start, 2);
        // The first not asked for in this conversion: dropped at its end.
        names.names(second, "en");
        names.settle();
        names.names(first, "en");
        assert_eq!(pattern_files_read() - start, 3);
    }

    /// An agent proposes the new pattern whose file text is `text`.
    fn propose_new_pattern(core: &mut Core, text: &str) {
        let Ok(af_agent::Answer::Overview(overview)) =
            core.answer(af_agent::Request::CaseOverview, agent())
        else {
            panic!("overview");
        };
        let proposed = core.answer(
            af_agent::Request::Propose(af_agent::ProposeRequest {
                commands: Vec::new(),
                answers: None,
                state: overview.of.state,
                preview: Some(false),
                reviewer: None,
                after: None,
                new_pattern: Some(text.to_owned()),
                why: None,
            }),
            agent(),
        );
        assert!(
            matches!(proposed, Ok(af_agent::Answer::Proposed(_))),
            "{proposed:?}"
        );
    }

    /// #1351: a new pattern proposed says what its file says of itself,
    /// the file read once for its text and the interface language, not
    /// again at each conversion of the review, which is after every edit,
    /// accept and reject; and what is shown is what was shown when every
    /// file was read at every conversion.
    #[test]
    fn issue_1351_a_new_patterns_file_is_read_once_per_text_and_language() {
        let pattern = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/sacm/pattern-use.sacm.xmi"
        ))
        .unwrap_or_else(|error| panic!("setup: {error}"));
        let renamed = pattern.replacen(
            "<name content=\"Argument over each command\" />",
            "<name content=\"Argument over every command\" />",
            1,
        );
        assert_ne!(renamed, pattern, "setup: the pattern's name");
        let mut core = Core::without_fonts(Style::default(), "en");
        assert!(
            matches!(
                core.new_case("Shell case", "Main argument"),
                OpenResult::Opened { .. }
            ),
            "setup"
        );
        let goal = core
            .outline()
            .and_then(|outline| outline.rows.first().map(|row| row.id.clone()))
            .unwrap_or_else(|| panic!("setup: G1"));
        // Three new patterns: one file twice, and another once: two to read.
        let before = pattern_files_read();
        propose_new_pattern(&mut core, &pattern);
        propose_new_pattern(&mut core, &pattern);
        propose_new_pattern(&mut core, &renamed);
        let mut shown = Vec::new();
        for _ in 0..3 {
            shown.push(core.review().unwrap_or_else(|| panic!("a review")));
        }
        assert!(matches!(
            core.set_text(&goal, contract::TextField::Statement, "The shell is safe."),
            EditResult::Applied { .. }
        ));
        shown.push(core.review().unwrap_or_else(|| panic!("a review")));
        assert!(
            pattern_files_read() - before == 2,
            "read {} times",
            pattern_files_read() - before
        );
        let said = |review: &contract::Review| -> Vec<(Option<String>, Option<String>)> {
            review
                .proposals
                .iter()
                .map(|proposal| {
                    let pattern = proposal
                        .pattern
                        .as_ref()
                        .unwrap_or_else(|| panic!("a new pattern"));
                    (pattern.name.clone(), pattern.intent.clone())
                })
                .collect()
        };
        let english = (
            Some("Argument over each command".to_owned()),
            Some(
                "Argue that each command of a shell is safe by one branch per command.".to_owned(),
            ),
        );
        let renamed_english = (
            Some("Argument over every command".to_owned()),
            english.1.clone(),
        );
        for review in &shown {
            assert_eq!(
                said(review),
                [english.clone(), english.clone(), renamed_english.clone()]
            );
        }
        let as_before = reference::with(|| core.review());
        assert_eq!(
            format!("{:?}", shown.last()),
            format!("{as_before:?}"),
            "the review as before #1351"
        );
        // In another interface language each file is read once again, for
        // its texts in that language.
        core.set_language("ja");
        let before = pattern_files_read();
        let japanese = core.review().unwrap_or_else(|| panic!("a review"));
        let again = core.review().unwrap_or_else(|| panic!("a review"));
        assert!(
            pattern_files_read() - before == 2,
            "read {} times",
            pattern_files_read() - before
        );
        let intent = Some(
            "シェルの各コマンドが安全であることを、コマンドごとに 1 つの枝で論証する。".to_owned(),
        );
        assert_eq!(
            said(&japanese),
            [
                (english.0.clone(), intent.clone()),
                (english.0.clone(), intent.clone()),
                (renamed_english.0.clone(), intent),
            ]
        );
        assert_eq!(format!("{japanese:?}"), format!("{again:?}"));
        let as_before = reference::with(|| core.review());
        assert_eq!(
            format!("{:?}", Some(again)),
            format!("{as_before:?}"),
            "the review in Japanese as before #1351"
        );
    }

    /// #1351: what a conversion of the review did not ask for, a new
    /// pattern the review no longer holds, is not kept past it; and a
    /// proposal of changes reads no pattern file.
    #[test]
    fn issue_1351_a_new_pattern_no_longer_asked_for_is_not_kept() {
        let mut core = Core::without_fonts(Style::default(), "en");
        assert!(
            matches!(
                core.new_case("Shell case", "Main argument"),
                OpenResult::Opened { .. }
            ),
            "setup"
        );
        propose_new_pattern(
            &mut core,
            &std::fs::read_to_string(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../testdata/sacm/pattern-use.sacm.xmi"
            ))
            .unwrap_or_else(|error| panic!("setup: {error}")),
        );
        let filed = core
            .open
            .as_ref()
            .and_then(|open| open.review.proposals().first().cloned())
            .unwrap_or_else(|| panic!("setup: the proposal"));
        let holding = |text: Option<&str>| {
            let mut proposal = filed.clone();
            proposal.pattern = text.map(str::to_owned);
            proposal
        };
        let (first, second, changes) = (
            holding(Some("<first/>")),
            holding(Some("<second/>")),
            holding(None),
        );
        let mut files = convert::PatternFiles::default();
        let start = pattern_files_read();
        assert!(files.proposed(&changes, "en").is_none());
        assert_eq!(pattern_files_read() - start, 0);
        files.proposed(&first, "en");
        files.proposed(&first, "en");
        files.settle();
        assert_eq!(pattern_files_read() - start, 1);
        files.proposed(&first, "en");
        files.proposed(&second, "en");
        files.settle();
        assert_eq!(pattern_files_read() - start, 2);
        // The first not asked for in this conversion: dropped at its end.
        files.proposed(&second, "en");
        files.settle();
        files.proposed(&first, "en");
        assert_eq!(pattern_files_read() - start, 3);
    }
}
