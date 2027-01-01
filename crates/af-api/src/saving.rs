//! The case written as SACM, only once it reads back the same, and its recovery
//! copy.

use crate::contract::{self, EditResult, FoundRecovery, RecoveryCopy, WriteResult};
use crate::refusals::{
    RECOVER_INTO_READ_ONLY, RECOVER_NOT_SACM, RECOVER_NOT_WRITTEN, RECOVER_NOTHING_OPEN,
    RECOVER_TOO_LARGE, RECOVER_UNKNOWN, SAVE_LINKED_NOT_NAMED, SAVE_LINKED_NOT_REWRITTEN,
    SAVE_NOT_READ_BACK, SAVE_NOT_WRITTEN, SAVE_NOTHING_OPEN, SAVE_RELINK_IN_PROPOSAL, refused,
    write_refused,
};
use crate::{Core, Open, agent, count, gsn_metamodel, linked, millis, recovery};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// The largest recovery copy read, and so the largest kept (SD14): 128 MiB,
/// room for the largest case libSACM reads with each of its characters
/// escaped in JSON, and a review as large as the largest report.
pub const RECOVERY_BYTES_MAX: u64 = 128 * 1024 * 1024;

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

/// `document`, opened from a file, as XMI, read back strictly as `document`
/// (S1), or the `AF-SAVE-*` code of why not. What the file held that is not
/// valid SACM is written back as it was (#1530).
pub(crate) fn checked_xmi(document: &Document) -> Result<String, &'static str> {
    read_back(af_review::report::written(document), document)
}

/// [`checked_xmi`] of a `document` made here: valid SACM alone, by the
/// strict save.
pub(crate) fn strict_xmi(document: &Document) -> Result<String, &'static str> {
    read_back(xmi::write(document, &WriteOptions::default()), document)
}

fn read_back(
    written: Result<String, xmi::WriteError>,
    document: &Document,
) -> Result<String, &'static str> {
    let xmi = written.map_err(|_| SAVE_NOT_WRITTEN)?;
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
) -> Result<(recovery::Envelope, Option<Document>), &'static str> {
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
pub(crate) fn reads_back_as(xmi: &str, document: &Document) -> bool {
    matches!(
        xmi::read(xmi.as_bytes(), &ReadOptions::default().with_mode(Mode::Strict)),
        Ok(output) if output.document() == document
    )
}

/// Reserves every id the review names, in the case and in a proposal open
/// beside it, so that no element the application numbers is given one
/// (#1094, #1536), nor one a pattern copies in (#1136).
pub(crate) fn reserve_named(open: &mut Open) {
    let mut named = open.review.ids_named();
    if let Some(proposed) = open.proposed.as_ref() {
        // The review still holds the previous step list here. An id the
        // draft just gave back or Redo can restore remains the draft's,
        // while an agent is answered too: only its own, never the case's.
        let draft = if proposed.answering {
            &proposed.case
        } else {
            &open.session
        };
        for id in draft.replayable_ids() {
            named.remove(id);
        }
    }
    let ids = || named.iter().map(String::as_str);
    open.session.reserve_ids(ids());
    // The case set aside: what is proposed names its elements too.
    if let Some(proposed) = open.proposed.as_mut() {
        proposed.case.reserve_ids(ids());
    }
}

/// Each finding recorded in the case (CR7, CR8) whose counter goal's id a
/// node that is not that counter goal has in the case shown, recorded no
/// longer, and recorded again once none has, as the session says
/// what made each node (`Review::retake`, #1092). First, every id
/// the review names is reserved, in the case and in a proposal open beside
/// it, so that no element the application numbers is given one (#1094):
/// on each revision, so after a recording, an undo or a redo, and when a
/// report is opened or a recovery copy restored. A finding removed comes back
/// with its counter goal, and a challenge open again takes its pass's mark
/// (#1854).
pub(crate) fn retake(open: &mut Open) {
    reserve_named(open);
    let Ok(catalogue) = af_sccg::built_in() else {
        return;
    };
    let session = &open.session;
    let case = af_review::Case {
        document: session.document(),
        view: &open.view,
        catalogue,
    };
    let origin = |id: &str| match session.maker(id) {
        Some((revision, restored)) => af_review::Origin::Made { revision, restored },
        None => af_review::Origin::File,
    };
    if open.review.retake(case, origin) {
        open.problems = None;
        open.sessions.as_filed(&open.review);
    }
}

/// The linked files read, and the proposals made with them and their
/// citations, named by `documents`' new names (SF8, SF6): each the same
/// file. Whether the linked files changed by it.
fn rename_linked(open: &mut Open, documents: &[af_session::Relinked]) -> bool {
    let changed = open.linked.rename(documents);
    open.review.rename_linked(
        documents,
        |case| linked::follows(case, documents),
        |part| !linked::from_any_folder(part),
    );
    open.review.set_linked(open.linked.digests());
    changed
}

/// The first file of `documents` to be named anew that an `href` of a
/// proxy or an expression names (SF8): no edit rewrites one, so it would be
/// left to name another file from the new folder.
fn relink_blocked(document: &Document, documents: &[af_session::Relinked]) -> Option<String> {
    let xmi = checked_xmi(document).ok()?;
    linked::href_counts(&xmi)
        .into_iter()
        .find(|(part, count)| {
            documents
                .iter()
                .any(|each| each.from == *part && each.from != each.to)
                && *count > linked::end_count(document, part)
        })
        .map(|(part, _)| part)
}

impl Core {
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

    /// The file of `documents`, a `from`, that an `href` of a proxy or an
    /// expression names, which no edit rewrites (SF8): a save to another
    /// folder that would name it anew is refused for it (AF-SAVE-012).
    pub fn relink_blocked(&self, documents: &[contract::Relinked]) -> Option<String> {
        let open = self.open.as_ref()?;
        relink_blocked(open.session.document(), &relinked_of(documents))
    }

    /// The document part of each file the case open names by an `href`, in
    /// the order first written, each once: of every end, proxy and
    /// expression, as [`crate::href_documents`] reads them of what a save
    /// writes.
    pub fn cited_documents(&self) -> Vec<String> {
        self.open
            .as_ref()
            .map(|open| linked::parts_in(open.case().document()))
            .unwrap_or_default()
    }

    /// The document part of each file named by what is kept beside the case
    /// open (#1765): by the documents Undo and Redo return to, the proposals
    /// and the linked files read. Each once, whether the case names it too
    /// or not. A save to another folder tells [`Core::mark_saved_relinked`]
    /// what each is named from there.
    pub fn kept_documents(&self) -> Vec<String> {
        let Some(open) = self.open.as_ref() else {
            return Vec::new();
        };
        let session = open.case();
        let mut parts: Vec<String> = Vec::new();
        let mut add = |part: &str| {
            if !parts.iter().any(|known| known == part) {
                parts.push(part.to_owned());
            }
        };
        for document in session.past().chain(open.review.cases()) {
            for part in linked::parts_in(document) {
                add(&part);
            }
        }
        for part in open.review.linked_parts().iter().chain(open.linked.parts()) {
            add(part);
        }
        parts
    }

    /// The shell has saved to another folder what [`Core::write_relinked`]
    /// gave at `revision`, or [`Core::write`] where the case names no file
    /// anew. `documents` tells what each file the case, or what is kept
    /// beside it ([`Core::kept_documents`]), names by a relative `href` is
    /// named from there, one whose name stays the same included. The case's
    /// `href`s are rewritten as written, and with them those of the
    /// documents Undo and Redo return to, so that Undo takes back the user's
    /// last edit and never the rewrite (#1765); one of those that names a
    /// file `documents` does not tell is forgotten, with those beyond it. The
    /// linked files read and the proposals are kept under the new document
    /// parts, and the document is saved. `false`, and nothing changed, when
    /// the document has changed since, a proposal is open and a name changes,
    /// or the file is open read-only (GF-1). Saved at `at`, as [`Core::mark_saved`].
    pub fn mark_saved_relinked(
        &mut self,
        revision: u32,
        documents: &[contract::Relinked],
        at: f64,
    ) -> bool {
        let documents = relinked_of(documents);
        // With no name changed, the case is not touched, nor a proposal open.
        let same = documents.iter().all(|each| each.from == each.to);
        let (record, files) = match self.open.as_mut() {
            Some(open)
                if revision == self.revision
                    && (open.proposed.is_none() || same)
                    && !open.read_only =>
            {
                let follows = |document: &Document| linked::follows(document, &documents);
                match open.case_mut().relink(&documents, follows) {
                    Ok(record) => (record, rename_linked(open, &documents)),
                    Err(_) => return false,
                }
            }
            _ => return false,
        };
        if record.is_none() && files {
            self.read_through();
        }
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
                // (CR6), and the passes assessed one guideline at a time.
                marks: envelope.review.as_ref().map_or(0, |review| {
                    count(
                        review.marks().len()
                            + review.challenge_marks().len()
                            + review.assessed_passes().len(),
                    )
                }),
                requests: envelope
                    .review
                    .as_ref()
                    .map_or(0, |review| count(review.requests().len())),
                decisions: envelope
                    .review
                    .as_ref()
                    .map_or(0, |review| count(review.decisions().len())),
                suggestions: envelope
                    .review
                    .as_ref()
                    .map_or(0, |review| count(review.waiting_suggestions().count())),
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
}
