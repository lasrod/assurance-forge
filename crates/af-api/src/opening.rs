//! A case opened, made or closed, and the files it cites read beside it.

use crate::contract::{self, ArgumentValue, MessageArgument, OpenResult, Refusal};
use crate::refusals::{NEW_CASE_NOT_MADE, edit_code};
use crate::registers::argument;
use crate::saving::strict_xmi;
use crate::{Core, Kept, Open, agent, convert, count, finding, gsn_metamodel, linked, recovery};
use af_gsn::lines::{IDS_MAX, LINES_MAX, REPEATED_MAX};
use af_gsn::{commands, view};
use af_session::Session;
use sacm::xmi::{self, Mode, ReadOptions};

/// What an open tells the shell as it goes, and asks it (RS8 and RS9 of
/// `docs/roadmap/responsiveness.md`): the core has no thread or clock of its
/// own, so the shell that runs it implements this. The desktop sends each
/// phase to the page and reads the user's Cancel from another thread; the
/// browser's worker sends each phase to the page, and is stopped to cancel.
pub trait OpenWatch {
    /// The open's phase `phase` starts now.
    fn phase(&mut self, phase: contract::OpenPhase);

    /// Whether the user has cancelled the open: read between its phases,
    /// as the diagram is laid out, which can take long, and once more after
    /// the last phase, before it is answered.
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

/// The largest case file libSACM reads, in bytes (`xmi::Limits`, 32 MiB):
/// a shell reads a case at most to this and one byte more (SD14).
pub fn case_bytes_max() -> u64 {
    xmi::Limits::default().max_input_bytes()
}

/// `count` as the argument `name` of a refusal.
fn counted(name: &str, count: u64) -> MessageArgument {
    MessageArgument {
        name: name.to_owned(),
        value: ArgumentValue::Count(count),
        language: None,
    }
}

/// The refusal `code` of a file with `count` of what `name` says, where a file
/// may have `max`.
fn over(code: &str, name: &str, count: usize, max: usize) -> Refusal {
    let number = |count: usize| u64::try_from(count).unwrap_or(u64::MAX);
    Refusal {
        code: code.to_owned(),
        template: String::new(),
        arguments: vec![counted(name, number(count)), counted("max", number(max))],
        line: None,
        column: None,
    }
}

/// Why `document` is not drawn, for having more lines, or repeating more
/// text, than a file is opened with ([`af_gsn::lines`]).
fn too_much(document: &sacm::model::Document) -> Option<Refusal> {
    let lines = af_gsn::lines::lines(document);
    if lines > LINES_MAX {
        return Some(over(contract::TOO_MANY_LINES, "lines", lines, LINES_MAX));
    }
    let size = af_gsn::lines::repeated(document);
    if size > REPEATED_MAX {
        return Some(over(
            contract::TOO_MUCH_REPEATED,
            "size",
            size,
            REPEATED_MAX,
        ));
    }
    None
}

/// libSACM's refusal of an input of `length` bytes, over its size limit
/// (SACM-SEC-003), as its strict read gives it.
fn too_large(length: u64) -> Refusal {
    Refusal {
        code: "SACM-SEC-003".to_owned(),
        template: "SACM-SEC-003/input-bytes".to_owned(),
        arguments: vec![counted("size", length), counted("max", case_bytes_max())],
        line: None,
        column: None,
    }
}

/// The away elements `ids`, each by its identifier and the module identifier
/// (MX5) of the argument package it is in, which is not the cited
/// element's: what a refused removal (W63) or a refused clearing of the
/// public mark (W67) names.
/// The module identifiers (MX5) of the argument packages the interfaces
/// `interfaces` implement, each once, in order.
pub(crate) fn shared_again(document: &sacm::model::Document, interfaces: &[String]) -> Vec<String> {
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

impl Core {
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
    /// A refused file leaves nothing open, one of more lines than are drawn
    /// or with more text
    /// repeated (AF-OPEN-008, AF-OPEN-009) too. The problem list is not made: it
    /// is made when it is first asked for (RS7 of
    /// `docs/roadmap/responsiveness.md`), and the diagram is laid out when
    /// it is.
    pub fn open(&mut self, bytes: &[u8]) -> OpenResult {
        self.open_phases(bytes, &mut Unwatched, false)
    }

    /// [`Core::open`] in its phases (RS9), each told to `watch` as it
    /// starts: reading the file, checking the case, and, once the fonts
    /// are in, laying out the diagram, which [`Core::diagram`] then gives.
    /// Between the phases, in a long layout and after the last, the core asks `watch`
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
        let ids = if gsn_metamodel::declares_gsn(bytes) {
            af_gsn::lines::ids_by_path(bytes)
        } else {
            af_gsn::lines::ids(bytes)
        };
        if ids > IDS_MAX {
            self.open = None;
            return OpenResult::Refused(over(contract::TOO_MUCH_REPEATED, "size", ids, IDS_MAX));
        }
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
        if let Some(refusal) = too_much(&document) {
            self.open = None;
            return OpenResult::Refused(refusal);
        }
        if watch.cancelled() {
            return self.cancelled();
        }
        watch.phase(contract::OpenPhase::Checking);
        // Read in the language the switch starts on (#1690), so the diagram
        // is laid out once, as the panels show it.
        let reads = af_terms::text::EditLanguages::start(&document, &self.language, false);
        let view = view::view(&document, &reads);
        if watch.cancelled() {
            return self.cancelled();
        }
        // The problem list is made when it is first asked for, after the
        // diagram (RS7): `problems` then keeps it until the document changes.
        let review = af_review::Review::new();
        let result = OpenResult::Opened {
            pattern: af_gsn::pattern::pattern(&document, &reads)
                .map(|file| Box::new(convert::pattern_file(file, &document, &view, &reads))),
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
            reads,
            reads_chosen: false,
            agents_view: None,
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
            find_problems: finding::Problems::default(),
            changes: None,
        });
        if lay_out && self.engine.is_some() {
            watch.phase(contract::OpenPhase::LayingOut);
            // The layout asks as it goes. Told to stop, the open is refused
            // below without asking again.
            let asked = std::cell::RefCell::new(&mut *watch);
            let cancelled = std::cell::Cell::new(false);
            let _ = self.laid_out_until(&|| {
                cancelled.set(asked.borrow_mut().cancelled());
                cancelled.get()
            });
            if cancelled.get() {
                return self.cancelled();
            }
        }
        if watch.cancelled() {
            return self.cancelled();
        }
        result
    }

    /// The answer to an open the user cancelled (RS8): nothing is open, as
    /// after a refused file.
    pub(crate) fn cancelled(&mut self) -> OpenResult {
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
    /// interface's words, the case's tagged with its language (#1772). The
    /// document is written by the checked write (S1) and opened from those bytes as a file is, so what is open is what a
    /// save of it writes, and it opens saved: nothing is lost until it is
    /// changed. Where it is saved is the shell's: it has no file yet.
    /// Refused with `AF-NEW-001`, and nothing open, if it could not be made;
    /// its argument `cause` is the code of why: the edit's (AF-EDIT-045 for
    /// a name a file cannot hold) or the write's (AF-SAVE-002, 003).
    pub fn new_case(&mut self, case_name: &str, package_name: &str) -> OpenResult {
        self.open_made(commands::new_case_in(
            case_name,
            package_name,
            &self.language,
        ))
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
            Ok(made) => strict_xmi(&made.document),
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
                // A new case has no text yet: it starts in the interface's.
                self.start_reading();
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
    pub(crate) fn read_through(&mut self) {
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

    /// What File ▸ Import GSN Metamodel File… shows of the file open
    /// read-only first (GSN Metamodel files plan, GF-2, GM5): what refuses
    /// it, and each choice and away context, carried one way each, its
    /// texts in the interface language. Refused with `AF-IMPORT-007` when
    /// no GSN Metamodel file is open.
    pub fn import_questions(&self) -> contract::ImportQuestions {
        match self.open.as_ref().filter(|open| open.read_only) {
            Some(open) => gsn_metamodel::questions(open.case().document(), &open.reads),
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
}
