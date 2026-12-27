//! The recovery copy beside the open file: found, offered, kept and let go.

use crate::saving::digest;
use crate::{Desktop, file_name, recent, recovery};
use af_api::contract::{EditResult, FoundRecovery, KeepResult, RecoveryCopy};
use af_files::Capped;
use std::path::{Path, PathBuf};

/// AF-RECOVER-001: no recovery copy is there to restore.
pub(crate) const NOTHING_FOUND: &str = "AF-RECOVER-001";

/// AF-RECOVER-004: the system refused to write the recovery copy.
pub(crate) const RECOVER_NOT_WRITTEN: &str = "AF-RECOVER-004";

/// A copy that could not be deleted (#1795).
pub(crate) struct Unremoved {
    copy: PathBuf,
    /// A hash of what it held: only a copy that still holds it is deleted.
    content: u64,
}

/// The name of the file whose copy, or one set aside, is at `copy`.
fn name_of(copy: &Path) -> String {
    let folder = copy.parent().map(file_name).unwrap_or_default();
    folder
        .strip_suffix(".af")
        .map(str::to_owned)
        .unwrap_or(folder)
}

/// Deletes the copy at `copy`, with its folder if that is empty then, but
/// only while it holds what `content` tells: anything else there is another
/// session's work (#1062), and stays.
fn delete(copy: &Path, content: u64) -> std::io::Result<()> {
    match recovery::read_earlier(copy) {
        recovery::Reading::Read(Capped::Bytes(bytes)) if digest(&bytes) == content => {
            recovery::remove_copy(copy)
        }
        recovery::Reading::Read(_) => Ok(()),
        recovery::Reading::Gone => {
            recovery::remove_folder(copy);
            Ok(())
        }
        recovery::Reading::NotRead | recovery::Reading::Unreadable => {
            Err(std::io::ErrorKind::PermissionDenied.into())
        }
    }
}

impl Desktop {
    /// Removes this session's copy of the file at `path`, if it has one
    /// there. One that could not be deleted is said by the next keep, once,
    /// and tried again by each (#1795).
    pub(crate) fn remove_own(&mut self, path: &Path) {
        let Some(copy) = recovery::copy_path(path) else {
            return;
        };
        // Its own no more: what is there after this is another's, or one
        // tried again by what it held.
        let Some((copy, content)) = self.own_copy.take_if(|(own, _)| *own == copy) else {
            // The folder a keep made for a copy it then could not write.
            recovery::remove_folder(&copy);
            return;
        };
        self.remove_said(&copy, content);
    }

    /// Removes the copy at `copy`, which held `content`; one that could not
    /// be is said by the next keep.
    fn remove_said(&mut self, copy: &Path, content: u64) {
        if self.removed(copy, content).is_err() {
            self.unremoved_unsaid = Some(name_of(copy));
        }
    }

    /// Leaves this session's copy where it is as the case is saved to another
    /// file, until a copy beside that one holds what it does (#1795).
    pub(crate) fn supersede_own(&mut self) {
        let own = self.own_copy.take();
        if own.is_some() {
            self.remove_superseded();
            self.superseded = own;
        }
    }

    /// Removes the copy left by [`Desktop::supersede_own`]: what it held is
    /// kept elsewhere now, saved, or given up.
    pub(crate) fn remove_superseded(&mut self) {
        if let Some((copy, content)) = self.superseded.take() {
            self.remove_said(&copy, content);
        }
    }

    /// Removes the copy at `copy`, which held `content`.
    ///
    /// # Errors
    ///
    /// What the system refused; `Ok` for one said already, which is tried
    /// again all the same.
    fn removed(&mut self, copy: &Path, content: u64) -> std::io::Result<()> {
        let removed = delete(copy, content);
        // One of other content there before is another copy.
        let same = |left: &Unremoved| left.copy == copy && left.content == content;
        if removed.is_ok() {
            self.unremoved.retain(|left| !same(left));
        } else if self.unremoved.iter().any(same) {
            return Ok(());
        } else {
            self.unremoved.push(Unremoved {
                copy: copy.to_owned(),
                content,
            });
        }
        removed
    }

    /// Tries again to delete each copy that could not be.
    fn remove_again(&mut self) {
        self.unremoved
            .retain(|left| delete(&left.copy, left.content).is_err());
    }

    /// Looks for a recovery copy of the file just opened, when it opened: one
    /// the core reads is offered, one it does not is set aside (R7), and one
    /// held by another program for a moment is said and held as found, never
    /// written over or removed in this session (#1116).
    pub(crate) fn look_for_recovery(&mut self) {
        self.found = None;
        self.found_said = None;
        self.found_unread = false;
        self.found_at = None;
        self.earlier = Vec::new();
        self.earlier_of = None;
        self.set_aside_unsaid = false;
        let Some(path) = self.file.as_ref().map(|file| file.path.clone()) else {
            return;
        };
        // Offered after the file's own copy, one at a time (#1088); none that
        // was discarded in this run and could not be deleted (#1795).
        self.remove_again();
        self.earlier = recovery::earlier_copies(&path);
        self.earlier
            .retain(|aside| !self.unremoved.iter().any(|left| left.copy == *aside));
        self.earlier_of = Some(path.clone());
        let there = recovery::find(&path);
        // Nor the file's own, given up or discarded: this session's, written
        // over by its keep. One that cannot be read is not known to be that
        // still, and is held as any is (#1116).
        if let recovery::Reading::Read(Capped::Bytes(bytes)) = &there
            && let Some(copy) = recovery::copy_path(&path)
            && self
                .unremoved
                .iter()
                .any(|left| left.copy == copy && left.content == digest(bytes))
        {
            return;
        }
        let (said, bytes) = match there {
            recovery::Reading::Gone => return,
            // There, held by another program for a moment: said, and held as
            // found, so that nothing this session does writes over it or
            // removes it; read when the file is next opened (#1116).
            recovery::Reading::NotRead => {
                self.found = Some(Vec::new());
                self.found_unread = true;
                self.found_said = Some(FoundRecovery::Unreadable {
                    code: af_api::RECOVER_NOT_READ.to_owned(),
                });
                return;
            }
            // Never to be read: set aside, as the core's refusal is (R7).
            recovery::Reading::Unreadable => (
                FoundRecovery::Unreadable {
                    code: af_api::RECOVER_NOT_READABLE.to_owned(),
                },
                Vec::new(),
            ),
            recovery::Reading::Read(Capped::Bytes(bytes)) => {
                (self.core.read_recovery(&bytes), bytes)
            }
            // Set aside unread, as the core refuses a copy that large.
            recovery::Reading::Read(Capped::TooLarge(_)) => (
                FoundRecovery::Unreadable {
                    code: af_api::RECOVER_TOO_LARGE.to_owned(),
                },
                Vec::new(),
            ),
        };
        match said {
            FoundRecovery::Found { .. } => self.found = Some(bytes),
            FoundRecovery::Unreadable { .. } => {
                // A copy that could not be set aside stays where it is, and
                // that is said: held as one not read, so that nothing is
                // written over it and each keep tries again (#1748).
                if recovery::set_aside(&path, recent::now()).is_none() {
                    self.found = Some(Vec::new());
                    self.found_unread = true;
                    self.found_said = Some(FoundRecovery::Unreadable {
                        code: af_api::RECOVER_NOT_READ.to_owned(),
                    });
                    return;
                }
            }
        }
        self.found_said = Some(said);
    }

    /// The open file is given up by the user's choice (Close, opening
    /// another, the window's end): its recovery copy goes, unless it is one
    /// found on open and not yet decided on (R3, R5).
    pub(crate) fn give_up_recovery(&mut self) {
        if self.found.take().is_none()
            && !self.foreign_copy
            && let Some(path) = self.file.as_ref().map(|file| file.path.clone())
        {
            self.remove_own(&path);
        }
        self.own_copy = None;
        self.remove_superseded();
        self.foreign_copy = false;
        self.found_said = None;
        self.found_unread = false;
        self.found_at = None;
        self.earlier = Vec::new();
        self.earlier_of = None;
        self.set_aside_unsaid = false;
        self.save_as_only = false;
    }

    /// What the page is told of a recovery copy of the file just opened:
    /// one to offer, until it is restored or discarded, or one set aside,
    /// once. One set aside by an earlier session is the page's to ask for
    /// with `recovery_next`, which says it is one (#1088).
    pub fn recovery_found(&mut self) -> Option<FoundRecovery> {
        if self.found_at.is_some() {
            return None;
        }
        match &self.found_said {
            Some(FoundRecovery::Unreadable { .. }) => self.found_said.take(),
            said => said.clone(),
        }
    }

    /// Whether the open file is the one the copies set aside are beside.
    fn beside_earlier(&self) -> bool {
        self.file.as_ref().map(|file| &file.path) == self.earlier_of.as_ref()
    }

    /// Restores the recovery copy found on open, as one command undo takes
    /// back. A copy of other content than the file holds makes File ▸ Save
    /// Save As… (R6).
    pub fn restore_recovery(&mut self) -> EditResult {
        // Nothing of one not read is there to restore (#1116).
        let Some(bytes) = self.found.as_ref().filter(|_| !self.found_unread) else {
            return EditResult::Refused {
                code: NOTHING_FOUND.to_owned(),
            };
        };
        let result = self.core.restore(bytes);
        if result == EditResult::Unchanged {
            // The copy holds what the file holds: nothing to keep it for.
            // One that could not be deleted is said by the next keep.
            let copy = self.found_copy();
            if self.discard_recovery().is_err() {
                self.unremoved_unsaid = copy.as_deref().map(name_of);
            }
        } else if !matches!(result, EditResult::Refused { .. }) {
            if matches!(
                self.found_said,
                Some(FoundRecovery::Found {
                    base_matches: false,
                    ..
                })
            ) {
                self.save_as_only = true;
            }
            // The copy is the session's now: the next one is written over it.
            // One set aside is put back as the file's copy for that, and
            // stays where it is when it cannot be (#1088).
            // Beside another file since (a Save As…), it stays where it
            // is, that file's, offered when it is opened again.
            let beside = self.beside_earlier();
            let content = digest(bytes);
            if let (Some(file), true) = (&self.file, beside)
                && self
                    .found_at
                    .take()
                    .is_none_or(|aside| recovery::put_back(&file.path, &aside))
            {
                self.own_copy = recovery::copy_path(&file.path).map(|copy| (copy, content));
            }
            self.found_at = None;
            self.found = None;
            self.found_said = None;
            // The others set aside stay beside the file, offered when it is
            // opened again: restoring one over this would leave this one in
            // Undo alone (#1088).
            self.earlier = Vec::new();
        }
        result
    }

    /// Discards the recovery copy found on open: the only way one is deleted.
    /// Not one held as found unread (#1116): nothing of it was shown to be
    /// discarded.
    ///
    /// # Errors
    ///
    /// What the system refused: the copy is there still, and may be offered
    /// again in a later run (#1783). It is answered all the same, and each
    /// keep tries to delete it again (#1795).
    pub fn discard_recovery(&mut self) -> std::io::Result<()> {
        if self.found_unread {
            return Ok(());
        }
        let copy = self.found_copy();
        let content = self.found.take().map(|bytes| digest(&bytes));
        self.found_at = None;
        self.found_said = None;
        match (copy, content) {
            (Some(copy), Some(content)) => self.removed(&copy, content),
            _ => Ok(()),
        }
    }

    /// Where the copy found and shown is: one set aside, beside whichever
    /// file it is, or the file's own, beside the file it was found beside,
    /// which a Save As… may have left since for one with a copy of its own.
    fn found_copy(&self) -> Option<PathBuf> {
        self.found_at.clone().or_else(|| {
            let file = self.file.as_ref()?;
            recovery::copy_path(self.earlier_of.as_ref().unwrap_or(&file.path))
        })
    }

    /// The next copy an earlier session set aside beside the file (#1062),
    /// newest first, offered as the copy found once the one before it is
    /// answered (#1088): the same one again while it is undecided (a page
    /// loaded again asks anew); `None` while the file's own copy is
    /// undecided, once one is restored, when none is left, or once the case
    /// is saved to another file. One the core cannot read is set aside as
    /// unreadable (R7) and said, once, as one no read will read is; one
    /// that is there but held by another program for a moment is said, and
    /// left to be offered when the file is next opened; only one gone since
    /// the file opened is passed unsaid (#1106).
    pub fn recovery_next(&mut self) -> Option<FoundRecovery> {
        if self.found.is_some() {
            return if self.found_at.is_some() {
                self.found_said.clone()
            } else {
                None
            };
        }
        if !self.beside_earlier() {
            return None;
        }
        let path = self.file.as_ref()?.path.clone();
        while !self.earlier.is_empty() {
            let aside = self.earlier.remove(0);
            let said = match recovery::read_earlier(&aside) {
                // Gone since the file opened: nothing to offer.
                recovery::Reading::Gone => continue,
                // There, but not read just now: said, and left where it is,
                // offered again when the file is next opened (#1106).
                recovery::Reading::NotRead => {
                    return Some(FoundRecovery::Unreadable {
                        code: af_api::RECOVER_NOT_READ.to_owned(),
                    });
                }
                recovery::Reading::Read(Capped::Bytes(bytes)) => {
                    let said = self.core.read_recovery(&bytes);
                    if matches!(said, FoundRecovery::Found { .. }) {
                        self.found = Some(bytes);
                        self.found_at = Some(aside);
                        self.found_said = Some(said.clone());
                        return Some(said);
                    }
                    said
                }
                recovery::Reading::Read(Capped::TooLarge(_)) => FoundRecovery::Unreadable {
                    code: af_api::RECOVER_TOO_LARGE.to_owned(),
                },
                // Never to be read: set aside as unreadable (R7).
                recovery::Reading::Unreadable => FoundRecovery::Unreadable {
                    code: af_api::RECOVER_NOT_READABLE.to_owned(),
                },
            };
            // One that cannot be moved stays where it is, which is said, and
            // said again when the file is next opened (#1748).
            let moved = recovery::set_aside_unreadable(&path, &aside, recent::now());
            return Some(if moved.is_some() {
                said
            } else {
                FoundRecovery::Unreadable {
                    code: af_api::RECOVER_NOT_READ.to_owned(),
                }
            });
        }
        None
    }

    /// Keeps a recovery copy of the document at `revision`, or removes it
    /// when the document is in its saved state (R2, R3). Nothing is done for
    /// a revision that is not current, while a copy found is undecided, for
    /// a file without a path, or after the window has ended. A copy that
    /// could not be deleted, now or before, is tried again first, and said
    /// once (#1795).
    pub fn keep_recovery(&mut self, revision: u32) -> KeepResult {
        if !self.ended {
            self.remove_again();
        }
        let kept = self.keep_copy(revision);
        if matches!(
            kept,
            KeepResult::Kept | KeepResult::SetAside | KeepResult::Removed
        ) {
            self.remove_superseded();
        }
        if !matches!(kept, KeepResult::Kept | KeepResult::Removed) {
            return kept;
        }
        match self.unremoved_unsaid.take() {
            Some(name)
                if self
                    .unremoved
                    .iter()
                    .any(|left| name_of(&left.copy) == name) =>
            {
                KeepResult::NotRemoved { name }
            }
            _ => kept,
        }
    }

    /// [`Desktop::keep_recovery`], with nothing said of a copy not deleted: a
    /// save's own, whose answer leaves that to the page's next keep.
    pub(crate) fn keep_copy(&mut self, revision: u32) -> KeepResult {
        let Some(path) = self.file.as_ref().map(|file| file.path.clone()) else {
            return KeepResult::Skipped;
        };
        // The file's own copy held unread is no copy decided on: this
        // session is kept against a crash all the same, once it is set
        // aside (#1116).
        if self.ended
            || (self.found.is_some() && !self.found_unread)
            || revision != self.core.revision()
        {
            return KeepResult::Skipped;
        }
        match self
            .core
            .recovery_copy(&file_name(&path), recent::now() as f64)
        {
            RecoveryCopy::Keep { copy, .. } => {
                if self.found_unread
                    && let Some(refused) = self.set_aside_held(&path)
                {
                    return refused;
                }
                // A copy another session left beside the file this one was
                // saved to is that file's own unsaved work (#1062): set
                // aside whole before this session's is kept there, never
                // written over. One that cannot be set aside keeps this
                // copy out. Set aside, it stays so though this copy then
                // fails to be written: the next keep writes it.
                let theirs = self.foreign_copy && recovery::copy_there(&path);
                if theirs {
                    if recovery::set_aside_earlier(&path, recent::now()).is_none() {
                        return KeepResult::Refused {
                            code: RECOVER_NOT_WRITTEN.to_owned(),
                        };
                    }
                    self.set_aside_unsaid = true;
                }
                match recovery::keep(&path, copy.as_bytes()) {
                    Ok(()) => {
                        self.foreign_copy = false;
                        if let Some(own) = recovery::copy_path(&path) {
                            self.unremoved.retain(|left| left.copy != own);
                            self.own_copy = Some((own, digest(copy.as_bytes())));
                        }
                        // The status says so, though a keep between failed
                        // to write this one (#1088).
                        if std::mem::take(&mut self.set_aside_unsaid) {
                            KeepResult::SetAside
                        } else {
                            KeepResult::Kept
                        }
                    }
                    Err(_) => KeepResult::Refused {
                        code: RECOVER_NOT_WRITTEN.to_owned(),
                    },
                }
            }
            // Nothing to keep; the copy held is no copy of this session's
            // to remove (#1116).
            RecoveryCopy::Remove { .. } if self.found_unread => KeepResult::Skipped,
            RecoveryCopy::Remove { .. } => {
                if !self.foreign_copy {
                    self.remove_own(&path);
                }
                KeepResult::Removed
            }
            RecoveryCopy::Refused { code } => KeepResult::Refused { code },
        }
    }

    /// Tries again to read the file's own copy held unread since the file
    /// opened (#1116): still held, the keep is not made, and says so
    /// (AF-RECOVER-009); read now, or never to be, it is set aside whole as
    /// an earlier session's (#1088), offered at the next open and said with
    /// the keep that follows; gone, nothing is left to protect. `None` once
    /// the keep may go on.
    fn set_aside_held(&mut self, path: &Path) -> Option<KeepResult> {
        match recovery::find(path) {
            recovery::Reading::NotRead => {
                return Some(KeepResult::Refused {
                    code: af_api::RECOVER_HELD.to_owned(),
                });
            }
            recovery::Reading::Gone => {}
            recovery::Reading::Read(_) | recovery::Reading::Unreadable => {
                if recovery::set_aside_earlier(path, recent::now()).is_none() {
                    return Some(KeepResult::Refused {
                        code: RECOVER_NOT_WRITTEN.to_owned(),
                    });
                }
                self.set_aside_unsaid = true;
            }
        }
        self.let_go_of_held();
        None
    }

    /// The file's own copy held unread is this session's no more (#1116):
    /// set aside, gone, or the case saved to another file, whose copy it
    /// is not.
    pub(crate) fn let_go_of_held(&mut self) {
        if std::mem::take(&mut self.found_unread) {
            self.found = None;
            self.found_said = None;
        }
    }

    /// The page asked about the changes not saved, and the user chose to
    /// close the window (`quit`).
    pub fn choose_quit(&mut self) {
        self.quit_chosen = true;
    }

    /// The window has ended. Its copy goes when the user chose that: there
    /// were no changes not saved and no review findings, or the page asked
    /// and the user chose to close (R3, FI12). A close the page did not ask
    /// about (it had stopped, so the second close was not held) leaves the
    /// copy, as a crash does. No copy is kept after.
    pub fn end(&mut self) {
        if self.quit_chosen || (!self.is_modified() && !self.is_review_modified()) {
            self.give_up_recovery();
        }
        self.ended = true;
    }
}
