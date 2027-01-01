//! The open document and its history.
//!
//! A [`Session`] holds the one SACM document of an open file. Every change
//! is a command: the session expands it into SACM operations (through
//! `af-gsn`), applies them all or none, gives the document a new revision and
//! keeps one [`ChangeRecord`] of it; a change of the glossary goes through
//! `af-terms`, and a location of evidence through `af-registers`, in the same
//! way. Undo and redo are commands too, and make
//! revisions of their own: a revision only ever goes up, so an answer the
//! interface holds for an earlier one is always recognisably old.
//!
//! Undo keeps whole-document snapshots: `Document` is `Clone`, and a snapshot
//! cannot be undone wrongly, as an inverse operation could. Since libSACM
//! 0.5.1 a clone shares everything with the original and an edit copies only
//! what it changes (LIB-EDIT-027), so a snapshot holds about what its step
//! changed. The history keeps the last [`HISTORY`] commands.
//!
//! The session also knows which state of the document was last saved, and
//! whether the document is in that state: undo back to it is saved again
//! (plan decision S3). A revision cannot say this, since undo makes one too;
//! each state is named instead by the revision of the command that made it.
//!
//! A command can also be run again from its record ([`Session::run`]), and
//! a list of them made again on another document ([`Session::replayed`]):
//! how a review proposal is shown, accepted and made again (milestone 4,
//! step 2). A command and the ids it created are a [`Step`], which serializes.
//!
//! It does no I/O and builds for `wasm32-unknown-unknown`.

mod challenges;
mod command;
mod evidence;
mod glossary;
mod modules;
mod nodes;
mod patterns;
mod record;
mod replay;

use af_gsn::commands::{self, AddError};
/// The topic `Command::SetPatternText` sets (W77).
pub use af_gsn::pattern::PatternTopic;
use af_gsn::view as gsn_view;
pub use af_registers::covers::is_dependency;
/// The attribute `Command::SetEvidenceArtifact` sets.
pub use af_registers::edit::ArtifactField;
use af_registers::edit::{self as registers, LocationError};
use af_terms::edit::{self as terms, TermError};
pub use challenges::Refuted;
pub use command::{Command, PatternBall, PatternChoice, PatternValue, Relinked};
pub use evidence::relinked;
use record::Touched;
pub use record::{ChangeRecord, Step};
pub use replay::{Replayed, RunError};
use sacm::model::Document;
use std::collections::BTreeSet;

/// How many commands undo can take back.
pub const HISTORY: usize = 100;

/// Who asked for a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Origin {
    /// The person at the interface.
    User,
}

/// An edit that would change a pattern package of the case: refused,
/// AF-EDIT-103 (TP14).
#[derive(Clone, Copy, Debug)]
struct InPatternPackage;

impl From<InPatternPackage> for AddError {
    fn from(_: InPatternPackage) -> Self {
        AddError::Refused(commands::Refusal::InPatternPackage)
    }
}

impl From<InPatternPackage> for TermError {
    fn from(_: InPatternPackage) -> Self {
        TermError::Refused(terms::Refusal::InPatternPackage)
    }
}

impl From<InPatternPackage> for LocationError {
    fn from(_: InPatternPackage) -> Self {
        LocationError::Refused(registers::Refusal::InPatternPackage)
    }
}

/// A command that can be undone: the document before it, and its record.
struct Undoable {
    before: Document,
    record: ChangeRecord,
}

/// The open document, its revision and its history.
pub struct Session {
    document: Document,
    revision: u32,
    undo: Vec<Undoable>,
    redo: Vec<Undoable>,
    records: Vec<ChangeRecord>,
    /// The state of the document before the oldest command undo can take
    /// back: the revision of the command that made it.
    base: u32,
    /// The revision it was opened at: every state of this opening is at or
    /// after it.
    opened: u32,
    /// The state last saved, or `None` when none is known to be on disk.
    saved: Option<u32>,
    /// How many commands undo can take back: [`HISTORY`], or every one for
    /// a proposal's session.
    limit: Option<usize>,
    /// The ids no command of this session may generate
    /// ([`Session::reserve_ids`]): every document it holds reserves them.
    reserved: BTreeSet<String>,
    /// What the commands undo no longer reaches created, each id with the
    /// revision of the last of them and whether it restored a recovery copy
    /// (#1817).
    aged: std::collections::BTreeMap<String, (u32, bool)>,
}

impl Session {
    /// A session over `document`, which is at `revision` and is what its
    /// file holds: it starts saved. The next change makes `revision + 1`.
    pub fn new(document: Document, revision: u32) -> Self {
        Self {
            document,
            revision,
            undo: Vec::new(),
            redo: Vec::new(),
            records: Vec::new(),
            base: revision,
            opened: revision,
            saved: Some(revision),
            limit: Some(HISTORY),
            reserved: BTreeSet::new(),
            aged: std::collections::BTreeMap::new(),
        }
    }

    /// A session over `document` at `revision` whose history keeps every
    /// command: a review proposal's, which is its commands (PP3).
    pub fn unbounded(document: Document, revision: u32) -> Self {
        Self {
            limit: None,
            ..Self::new(document, revision)
        }
    }

    /// Moves the revision forward to `revision`, if it is behind it: one
    /// revision counter runs over the case and the proposal open beside it
    /// (PP3), so the next change makes `revision + 1`.
    pub fn advance(&mut self, revision: u32) {
        self.revision = self.revision.max(revision);
    }

    /// The commands undo can take back, oldest first, with the ids each
    /// created: for a proposal's session, the proposal (PP1).
    pub fn steps(&self) -> Vec<Step> {
        self.undo
            .iter()
            .map(|step| Step {
                command: step.record.command.clone(),
                created: step.record.given.clone(),
            })
            .collect()
    }

    /// The ids this proposal can still replay, including the ones Redo can
    /// bring back. Reserving them on its base would change what replay
    /// gives to the same commands (#1782). Not one the document held before
    /// the first of them, as a pattern package used again is.
    pub fn replayable_ids(&self) -> impl Iterator<Item = &String> {
        let base = self
            .undo
            .first()
            .map_or(&self.document, |step| &step.before);
        self.undo
            .iter()
            .chain(&self.redo)
            // Created too: a Strategy's placeholder is given to no list until
            // a Goal takes it (W3), yet a replay is to make it with its id.
            .flat_map(|step| step.record.created.iter().chain(&step.record.given))
            .filter(|id| base.get(id).is_none())
    }

    /// The state the document is in: the revision of the command that made
    /// it, or the one it was opened at. Undo and redo return to a state, and
    /// so to its name; a new command makes a new one.
    pub fn state(&self) -> u32 {
        self.undo
            .last()
            .map_or(self.base, |step| step.record.revision)
    }

    /// The revision the session was opened at: a state before it is of
    /// another opening.
    pub fn opened(&self) -> u32 {
        self.opened
    }

    /// The document as it was in `state`, while the history holds it: the
    /// state now, one undo returns to, or one redo returns to. `None` for a
    /// state the history no longer holds, as one more than [`HISTORY`]
    /// commands back or one undone and then replaced by a new command, and
    /// for a revision that was never a state of the document. An agent's
    /// proposal from an earlier state is made against the case now from it
    /// (AU6).
    pub fn document_at(&self, state: u32) -> Option<&Document> {
        if state == self.state() {
            return Some(&self.document);
        }
        // The state before each step undo can take back is that step's
        // `before`: the base before the first, then the state each step
        // made before the next.
        let mut before = self.base;
        for step in &self.undo {
            if before == state {
                return Some(&step.before);
            }
            before = step.record.revision;
        }
        // A step undone keeps the document it made, for redo.
        self.redo
            .iter()
            .find(|step| step.record.revision == state)
            .map(|step| &step.before)
    }

    /// The document as it is now has been saved.
    pub fn mark_saved(&mut self) {
        self.saved = Some(self.state());
    }

    /// The document as it is now is on no disk: a new pattern an agent
    /// proposed, opened once accepted (TP18 b), has changes not saved until
    /// the user saves it.
    pub fn mark_unsaved(&mut self) {
        self.saved = None;
    }

    /// Whether the document has changes that are not saved: it is not in the
    /// state last saved.
    pub fn is_modified(&self) -> bool {
        self.saved != Some(self.state())
    }

    pub fn document(&self) -> &Document {
        &self.document
    }

    pub fn revision(&self) -> u32 {
        self.revision
    }

    /// The state the document was in before its last change, while undo or
    /// redo can still give it back ([`Session::document_at`]): what the
    /// last command or redo changed it from, or for an undo, the state it
    /// took back. A save's rewrite of the references (SF8) changes every
    /// state with the document, so the state before it is the one it is in;
    /// one that save forgot is not given ([`Session::relink`]).
    pub fn state_before_last(&self) -> Option<u32> {
        let before = match self.records.last()?.command {
            Command::Undo { revision } => revision,
            Command::Relink { .. } => self.state(),
            _ if self.undo.is_empty() => return None,
            _ => {
                let before = self.undo.iter().rev().nth(1);
                before.map_or(self.base, |step| step.record.revision)
            }
        };
        self.document_at(before).map(|_| before)
    }

    /// Every accepted command, oldest first: the change stream.
    pub fn records(&self) -> &[ChangeRecord] {
        &self.records
    }

    /// Replaces the document by `document`, the one a recovery copy kept, as
    /// one command that undo takes back (plan decision R5). `None` when the
    /// document is that already: nothing is recorded.
    ///
    /// The record lists the ids only one of the two documents has as created
    /// and deleted, and the ids both have as changed: an element is not
    /// compared with its namesake.
    pub fn restore(&mut self, document: Document) -> Option<ChangeRecord> {
        if document == self.document {
            return None;
        }
        let ids = |document: &Document| {
            document
                .elements()
                .map(|element| element.id().as_str().to_owned())
                .collect::<std::collections::BTreeSet<_>>()
        };
        let (old, new) = (ids(&self.document), ids(&document));
        let before = std::mem::replace(&mut self.document, document);
        self.keep_reserved();
        let record = self.record(
            Command::Restore,
            new.difference(&old).cloned().collect(),
            new.intersection(&old).cloned().collect(),
            old.difference(&new).cloned().collect(),
        );
        Some(self.step(before, record))
    }

    /// Records an applied command, which undo can take back to `before`.
    ///
    /// A command other than `usePattern` and `removePattern` that created,
    /// changed or deleted an element of a pattern package is taken back and
    /// refused, AF-EDIT-103 (TP14): the document is again `before`.
    fn made(
        &mut self,
        before: Document,
        command: Command,
        mutation: &sacm::edit::BatchMutation,
    ) -> Result<ChangeRecord, InPatternPackage> {
        self.made_giving(before, command, mutation, None)
    }

    /// [`Session::made`], giving `copy` last, the pattern package a use
    /// made or took (#881).
    fn made_giving(
        &mut self,
        before: Document,
        command: Command,
        mutation: &sacm::edit::BatchMutation,
        copy: Option<&str>,
    ) -> Result<ChangeRecord, InPatternPackage> {
        self.made_touched(before, command, Touched::of(mutation), copy)
    }

    /// [`Session::made_giving`], of what one or more batches of one command
    /// created, changed and deleted.
    fn made_touched(
        &mut self,
        before: Document,
        command: Command,
        mutation: Touched,
        copy: Option<&str>,
    ) -> Result<ChangeRecord, InPatternPackage> {
        let ids = |list: &[sacm::model::ElementId]| {
            list.iter()
                .map(|id| id.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        if !matches!(
            command,
            Command::UsePattern { .. }
                | Command::RemovePattern { .. }
                | Command::Instantiate { .. }
        ) {
            let inside = |document: &Document, id: &sacm::model::ElementId| {
                af_terms::scope::pattern_package_id(document, id.as_str()).is_some()
            };
            let after = &self.document;
            let touched = mutation.created_ids().iter().any(|id| inside(after, id))
                || mutation
                    .changed_ids()
                    .iter()
                    .any(|id| inside(after, id) || inside(&before, id))
                || mutation.deleted_ids().iter().any(|id| inside(&before, id));
            if touched {
                self.document = before;
                return Err(InPatternPackage);
            }
        }
        let created = ids(mutation.created_ids());
        // R16: a placeholder is not drawn, so no command can name it, or its
        // tag, until a Goal takes it (W3), whose Claim it then is.
        let after = &self.document;
        let held = |id: &str| {
            after.get(id).is_some_and(|element| {
                std::iter::once(element)
                    .chain(element.parent())
                    .any(|element| gsn_view::holds_place(after, element.id().as_str()))
            })
        };
        // The mark of the goal of an ACP's own module (#1827) is left out: no
        // command names it, and a record made before it gives one id fewer.
        let mark = |id: &str| {
            matches!(
                command,
                Command::AddAcp {
                    kind: commands::AcpKind::Argument,
                    ..
                }
            ) && after.get(id).is_some_and(|tag| {
                tag.key().and_then(|key| key.values().first()?.content()) == Some(gsn_view::ACP_KEY)
            })
        };
        let given = gsn_view::places_held(&before)
            .into_iter()
            .filter(|id| after.get(id).is_some() && !held(id))
            .map(str::to_owned)
            // What a pattern package a use made holds is left out (TP14):
            // a use made again on a case that holds the copy already makes
            // none of it. The copy itself is given last, whether the use
            // made it or took the one the case holds, so either gives as
            // many ids (AU2), and a later removePattern or usePattern of
            // the list naming it is given its id this time (#881).
            .chain(
                created
                    .iter()
                    .filter(|id| {
                        !held(id)
                            && !mark(id)
                            && af_terms::scope::pattern_package_id(after, id).is_none()
                    })
                    .cloned(),
            )
            .chain(copy.map(str::to_owned))
            .collect();
        // What W106 makes, a list names by the input's key, never by id, and
        // makes only where the case has none: given, it would be another
        // number when another report covered the same first (AU2).
        let given = if matches!(command, Command::SetCovers { .. }) {
            Vec::new()
        } else {
            given
        };
        let record = self.record_given(
            command,
            created,
            ids(mutation.changed_ids()),
            ids(mutation.deleted_ids()),
            given,
        );
        Ok(self.step(before, record))
    }

    /// Keeps a command undo can take back to `before`; redo is cleared.
    fn step(&mut self, before: Document, record: ChangeRecord) -> ChangeRecord {
        self.undo.push(Undoable {
            before,
            record: record.clone(),
        });
        if self.limit.is_some_and(|limit| self.undo.len() > limit) {
            // The state before the oldest step left is the one it made.
            let dropped = self.undo.remove(0);
            self.base = dropped.record.revision;
            let made = (
                dropped.record.revision,
                matches!(dropped.record.command, Command::Restore),
            );
            for id in dropped.record.created {
                self.aged.insert(id, made);
            }
        }
        self.redo.clear();
        record
    }

    /// Reserves `ids` in the document and in every state undo and redo
    /// return to, so that no command generates one of them, whether an
    /// element holds it now or not (libSACM's `Document::reserve_ids`): the
    /// ids a review names, which a new node must never take (#1094). A
    /// document the session takes whole, a recovery copy restored or a
    /// proposal accepted, is given them too. Cumulative: nothing reserved is
    /// given back. Not in the file: libSACM writes no reservation.
    pub fn reserve_ids<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) {
        let new: Vec<String> = ids
            .into_iter()
            .filter(|id| !self.reserved.contains(*id))
            .map(str::to_owned)
            .collect();
        if new.is_empty() {
            return;
        }
        let documents = std::iter::once(&mut self.document).chain(
            self.undo
                .iter_mut()
                .chain(self.redo.iter_mut())
                .map(|step| &mut step.before),
        );
        for document in documents {
            document.reserve_ids(new.iter().map(String::as_str));
        }
        self.reserved.extend(new);
    }

    /// Gives the document the session's reservations: one it took whole
    /// holds none of its own.
    fn keep_reserved(&mut self) {
        self.document
            .reserve_ids(self.reserved.iter().map(String::as_str));
    }

    /// The revision of the state before the oldest command undo can take
    /// back.
    pub fn base(&self) -> u32 {
        self.base
    }

    /// The record of the latest command undo can take back that created an
    /// element `id`: what made the element of that id the document holds,
    /// when it holds one; `None` when the state before the oldest command
    /// did.
    pub fn made_by(&self, id: &str) -> Option<&ChangeRecord> {
        self.undo
            .iter()
            .rev()
            .map(|step| &step.record)
            .find(|record| record.created.iter().any(|created| created == id))
    }

    /// The revision of the latest command that created an element `id` in
    /// this opening, whether undo still reaches it or not, and whether it
    /// restored a recovery copy: what made the element of that id the
    /// document holds, when it holds one (#1817). `None` when the file
    /// opened held it.
    pub fn maker(&self, id: &str) -> Option<(u32, bool)> {
        self.made_by(id)
            .map(|record| (record.revision, matches!(record.command, Command::Restore)))
            .or_else(|| self.aged.get(id).copied())
    }

    /// Whether the last command made the element `id`: the state it was made
    /// on holds none of that id, so one that had it before was another, taken
    /// back or removed since (#1782). A Strategy's placeholder is no element
    /// until a Goal takes it (R16, W3). Never for an undo, a redo or a
    /// recovery copy restored, which give back what was there.
    pub fn gave_anew(&self, id: &str) -> bool {
        let there = |document: &Document| {
            document.get(id).is_some() && !gsn_view::holds_place(document, id)
        };
        self.records.last().is_some_and(|record| {
            !matches!(
                record.command,
                Command::Undo { .. } | Command::Redo { .. } | Command::Restore
            )
        }) && there(&self.document)
            && (self.undo.last()).is_some_and(|step| !there(&step.before))
    }

    /// Whether the command that made `state` was taken back: a state of this
    /// opening the document is no longer built on, however many commands
    /// were made since.
    pub fn undone(&self, state: u32) -> bool {
        self.records
            .iter()
            .rev()
            .find_map(|record| match record.command {
                Command::Undo { revision } if revision == state => Some(true),
                Command::Redo { revision } if revision == state => Some(false),
                _ => None,
            })
            .unwrap_or(false)
    }

    /// Forgets how to redo the command that made `state`, and those after
    /// it, which were made on it: those before it can still be redone.
    pub fn forget_redo(&mut self, state: u32) {
        if let Some(at) = self
            .redo
            .iter()
            .position(|step| step.record.revision == state)
        {
            self.redo.drain(..=at);
        }
    }

    /// The revision undo would take back, if any.
    pub fn can_undo(&self) -> Option<u32> {
        self.undo.last().map(|step| step.record.revision)
    }

    /// The revision redo would make again, if any.
    pub fn can_redo(&self) -> Option<u32> {
        self.redo.last().map(|step| step.record.revision)
    }

    /// Every document undo and redo return to: what a save to another
    /// folder rewrites besides the document (SF8, #1765).
    pub fn past(&self) -> impl Iterator<Item = &Document> {
        self.undo.iter().chain(&self.redo).map(|step| &step.before)
    }

    /// The command [`Session::undo`] would take back.
    pub fn undo_command(&self) -> Option<&Command> {
        self.undo.last().map(|step| &step.record.command)
    }

    /// The command [`Session::redo`] would make again.
    pub fn redo_command(&self) -> Option<&Command> {
        self.redo.last().map(|step| &step.record.command)
    }

    /// Takes back the last command: the document is again what it was before
    /// it. `None` when there is nothing to undo.
    pub fn undo(&mut self) -> Option<ChangeRecord> {
        let step = self.undo.pop()?;
        let after = std::mem::replace(&mut self.document, step.before);
        let undone = &step.record;
        let record = self.record(
            Command::Undo {
                revision: undone.revision,
            },
            undone.deleted.clone(),
            undone.changed.clone(),
            undone.created.clone(),
        );
        self.redo.push(Undoable {
            before: after,
            record: step.record,
        });
        Some(record)
    }

    /// Makes again the last command undo took back. `None` when there is
    /// nothing to redo.
    pub fn redo(&mut self) -> Option<ChangeRecord> {
        let step = self.redo.pop()?;
        let before = std::mem::replace(&mut self.document, step.before);
        let redone = &step.record;
        let record = self.record(
            Command::Redo {
                revision: redone.revision,
            },
            redone.created.clone(),
            redone.changed.clone(),
            redone.deleted.clone(),
        );
        self.undo.push(Undoable {
            before,
            record: step.record,
        });
        Some(record)
    }

    /// Gives the document the next revision and keeps the record of the
    /// command that made it.
    fn record(
        &mut self,
        command: Command,
        created: Vec<String>,
        changed: Vec<String>,
        deleted: Vec<String>,
    ) -> ChangeRecord {
        let given = created.clone();
        self.record_given(command, created, changed, deleted, given)
    }

    /// [`Session::record`], giving a later command `given` to name.
    fn record_given(
        &mut self,
        command: Command,
        created: Vec<String>,
        changed: Vec<String>,
        deleted: Vec<String>,
        given: Vec<String>,
    ) -> ChangeRecord {
        self.revision += 1;
        let record = ChangeRecord {
            revision: self.revision,
            command,
            given,
            created,
            changed,
            deleted,
            origin: Origin::User,
        };
        self.records.push(record.clone());
        record
    }
}
