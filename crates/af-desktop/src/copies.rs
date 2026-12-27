//! The recovery copy beside the open file: found, offered, kept and let go.

use crate::named::Look;
use crate::saving::{REPORT_ELSEWHERE, digest};
use crate::{Desktop, file_name, named, recent, recovery};
use af_api::contract::{EditResult, FoundRecovery, KeepResult, RecoveryCopy};
use af_files::Capped;
use std::path::{Path, PathBuf};

/// AF-RECOVER-001: no recovery copy is there to restore.
pub(crate) const NOTHING_FOUND: &str = "AF-RECOVER-001";

/// AF-RECOVER-004: the system refused to write the recovery copy.
pub(crate) const RECOVER_NOT_WRITTEN: &str = "AF-RECOVER-004";

/// AF-RECOVER-011: the recovery copies beside the file are behind a link to
/// another computer, which is not followed: those there are not used, and where
/// it is their folder, none is kept.
pub(crate) const COPIES_ELSEWHERE: &str = "AF-RECOVER-011";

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
fn delete(look: Look, copy: &Path, content: u64) -> std::io::Result<()> {
    match recovery::read_earlier(look, copy) {
        recovery::Reading::Read(Capped::Bytes(bytes)) if digest(&bytes) == content => {
            recovery::remove_copy(look, copy)
        }
        recovery::Reading::Read(_) => Ok(()),
        recovery::Reading::Gone => {
            recovery::remove_folder(copy);
            Ok(())
        }
        recovery::Reading::NotRead
        | recovery::Reading::Unreadable
        | recovery::Reading::Elsewhere => Err(std::io::ErrorKind::PermissionDenied.into()),
    }
}

impl Desktop {
    /// Removes this session's copy of the file at `path`, if it has one
    /// there. One that could not be deleted is said by the next keep, once,
    /// and tried again by each (#1795).
    pub(crate) fn remove_own(&mut self, path: &Path) {
        let Some(folder) = recovery::working_folder(path) else {
            return;
        };
        // Its own no more: what is there after this is another's, or one
        // tried again by what it held.
        let beside = |own: &mut (PathBuf, u64)| own.0.parent() == Some(&folder);
        let Some((copy, content)) = self.own_copy.take_if(beside) else {
            // The folder a keep made for a copy it then could not write.
            recovery::remove_folder(&folder.join("copy"));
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
        let removed = delete(self.look, copy, content);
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
        let look = self.look;
        self.unremoved
            .retain(|left| delete(look, &left.copy, left.content).is_err());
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
        self.unread = None;
        self.earlier = Vec::new();
        self.earlier_of = None;
        self.other_said = false;
        self.elsewhere_unsaid.clear();
        self.copies_said_elsewhere = false;
        let Some(path) = self.file.as_ref().map(|file| file.path.clone()) else {
            return;
        };
        // Offered after the file's own copy, one at a time (#1088); none that
        // was discarded in this run and could not be deleted (#1795).
        self.remove_again();
        self.earlier = recovery::earlier_copies(self.look, &path);
        self.earlier
            .retain(|aside| !self.unremoved.iter().any(|left| left.copy == *aside));
        self.earlier_of = Some(path.clone());
        let there = recovery::find(self.look, &path);
        self.say_elsewhere(&path, there == recovery::Reading::Elsewhere);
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
            // Said with the report's, once asked for the next.
            recovery::Reading::Gone | recovery::Reading::Elsewhere => return,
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
                None,
            ),
            recovery::Reading::Read(Capped::Bytes(bytes)) => {
                (self.core.read_recovery(&bytes), Some(bytes))
            }
            // Set aside unread, as the core refuses a copy that large.
            recovery::Reading::Read(Capped::TooLarge(_)) => (
                FoundRecovery::Unreadable {
                    code: af_api::RECOVER_TOO_LARGE.to_owned(),
                },
                None,
            ),
        };
        let content = bytes.as_deref().map(digest);
        match said {
            FoundRecovery::Found { .. } => self.found = bytes,
            FoundRecovery::Unreadable { .. } => {
                // A copy that could not be set aside stays where it is, and
                // that is said: held as one not read, so that nothing is
                // written over it (#1748).
                self.unread = recovery::set_aside(self.look, &path, recent::now())
                    .map(|aside| (aside, content));
                if self.unread.is_none() {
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

    /// Has it said, once, that the recovery copies or the review's report
    /// beside the file at `path`, just opened, are behind a link to another
    /// computer, which is not followed: neither is used there. `copies`:
    /// the file's own copy is.
    fn say_elsewhere(&mut self, path: &Path, copies: bool) {
        if copies || recovery::is_elsewhere(self.look, path) {
            self.copies_elsewhere();
        }
        if self.beside("json").is_some_and(|report| {
            matches!(self.report_at(&report, false), named::Beside::Elsewhere)
        }) {
            self.elsewhere_unsaid.push(REPORT_ELSEWHERE);
        }
    }

    fn copies_elsewhere(&mut self) {
        if !self.copies_said_elsewhere {
            self.copies_said_elsewhere = true;
            self.elsewhere_unsaid.push(COPIES_ELSEWHERE);
        }
    }

    /// The open file is given up by the user's choice (Close, opening
    /// another, the window's end): its recovery copy goes, unless it is one
    /// found on open and not yet decided on (R3, R5).
    pub(crate) fn give_up_recovery(&mut self) {
        self.found = None;
        if let Some(path) = self.file.as_ref().map(|file| file.path.clone()) {
            self.remove_own(&path);
        }
        self.own_copy = None;
        self.remove_superseded();
        self.found_said = None;
        self.found_unread = false;
        self.found_at = None;
        self.unread = None;
        self.earlier = Vec::new();
        self.earlier_of = None;
        self.other_said = false;
        self.elsewhere_unsaid.clear();
        self.copies_said_elsewhere = false;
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
            // The copy is the session's now, where it is: the next one is
            // written over it. Beside another file since (a Save As…), it is
            // that file's, offered when it is opened again.
            if self.beside_earlier() {
                let content = digest(bytes);
                let copy = self.found_copy().map(|copy| (copy, content));
                self.own_is(copy);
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

    /// Discards the recovery copy found on open, or the one told last as one
    /// the core cannot read (decided by the maintainer on 27 December 2026,
    /// #1783): the only way one is deleted. Not one held as found unread
    /// (#1116), which a later read may give.
    ///
    /// # Errors
    ///
    /// What the system refused: the copy is there still, and may be offered
    /// again in a later run (#1783). It is answered all the same, and each
    /// keep tries to delete it again (#1795).
    pub fn discard_recovery(&mut self) -> std::io::Result<()> {
        match self.unread.take() {
            Some((copy, Some(content))) => return self.removed(&copy, content),
            // Known by its name alone, which is new for each set aside.
            Some((copy, None)) => return recovery::remove_copy(self.look, &copy),
            None => {}
        }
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
        self.unread = None;
        if self.found.is_some() {
            return if self.found_at.is_some() {
                self.found_said.clone()
            } else {
                None
            };
        }
        // First, each once: what is beside the file and not used. After a copy
        // is offered and restored, the next is not asked for.
        if let Some(code) = self.say_unused() {
            return Some(code);
        }
        if !self.beside_earlier() {
            return None;
        }
        while !self.earlier.is_empty() {
            let aside = self.earlier.remove(0);
            let mut content = None;
            let said = match recovery::read_earlier(self.look, &aside) {
                // Gone since the file opened: nothing to offer.
                recovery::Reading::Gone => continue,
                // A link there leads to another computer: left, and said.
                recovery::Reading::Elsewhere => {
                    self.copies_elsewhere();
                    continue;
                }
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
                    content = Some(digest(&bytes));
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
            let moved = recovery::set_aside_unreadable(self.look, &aside, recent::now());
            let Some(moved) = moved else {
                return Some(FoundRecovery::Unreadable {
                    code: af_api::RECOVER_NOT_READ.to_owned(),
                });
            };
            self.unread = Some((moved, content));
            return Some(said);
        }
        // An earlier copy's link, found on the way.
        self.say_unused()
    }

    /// The next of what is beside the file, behind a link to another computer
    /// and so not used, that is still to be said.
    fn say_unused(&mut self) -> Option<FoundRecovery> {
        (!self.elsewhere_unsaid.is_empty()).then(|| FoundRecovery::Unreadable {
            code: self.elsewhere_unsaid.remove(0).to_owned(),
        })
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
        if !matches!(kept, KeepResult::Kept | KeepResult::Removed) {
            return kept;
        }
        self.remove_superseded();
        if kept == KeepResult::Kept && !self.other_said && self.another_there() {
            self.other_said = true;
            return KeepResult::SetAside;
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

    /// [`Desktop::keep_recovery`], with nothing said of a copy not deleted or
    /// of another's there: a save's own, whose answer leaves that to the
    /// page's next keep.
    pub(crate) fn keep_copy(&mut self, revision: u32) -> KeepResult {
        let Some(path) = self.file.as_ref().map(|file| file.path.clone()) else {
            return KeepResult::Skipped;
        };
        // The file's own copy held unread is no copy to decide on: this
        // session is kept against a crash all the same, beside it (#1116).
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
                if recovery::is_elsewhere(self.look, &path) {
                    return KeepResult::Refused {
                        code: COPIES_ELSEWHERE.to_owned(),
                    };
                }
                let Ok(at) = self.write_own(&path, copy.as_bytes()) else {
                    return KeepResult::Refused {
                        code: RECOVER_NOT_WRITTEN.to_owned(),
                    };
                };
                self.unremoved.retain(|left| left.copy != at);
                self.own_is(Some((at, digest(copy.as_bytes()))));
                KeepResult::Kept
            }
            RecoveryCopy::Remove { .. } => {
                self.remove_own(&path);
                // The copy held unread is not this session's (#1116).
                if self.found_unread {
                    KeepResult::Skipped
                } else {
                    KeepResult::Removed
                }
            }
            RecoveryCopy::Refused { code } => KeepResult::Refused { code },
        }
    }

    /// This session's copy is `own` from now on. One it had elsewhere, not
    /// read when it was to be written over or replaced by one restored, goes
    /// with the next keep, if it is its own still.
    fn own_is(&mut self, own: Option<(PathBuf, u64)>) {
        let before = std::mem::replace(&mut self.own_copy, own);
        if let Some((copy, content)) = before
            && self.own_copy.as_ref().is_none_or(|(at, _)| *at != copy)
        {
            self.unremoved.push(Unremoved { copy, content });
        }
    }

    /// Writes `bytes` as this session's copy of the file at `path`: over its
    /// own there, while that holds what this session wrote, else as a new
    /// one. Another's, an earlier session's or another window's, is left as
    /// it is (decided by the maintainer on 27 December 2026, #1828; #1062),
    /// and [`Desktop::keep_recovery`] tells that once.
    fn write_own(&mut self, path: &Path, bytes: &[u8]) -> std::io::Result<PathBuf> {
        let folder = recovery::working_folder(path);
        let own = self.own_copy.iter().map(|(copy, content)| (copy, *content));
        // One given up or discarded and not deleted is written over too.
        // Not one set aside as unreadable, under a name nothing looks for.
        let left = self
            .unremoved
            .iter()
            .filter(|left| recovery::is_looked_for(&left.copy))
            .map(|left| (&left.copy, left.content));
        let own = own.chain(left).find(|(copy, content)| {
            copy.parent() == folder.as_deref()
                && matches!(
                    recovery::read_earlier(self.look, copy),
                    recovery::Reading::Read(Capped::Bytes(there)) if digest(&there) == *content
                )
        });
        if let Some((copy, _)) = own {
            recovery::write_over(self.look, copy, bytes)?;
            return Ok(copy.clone());
        }
        recovery::keep_new(self.look, path, bytes, recent::now())
    }

    /// Whether this session's copy is beside another's, which is there now:
    /// one of its own that could not be deleted yet is not another's.
    fn another_there(&self) -> bool {
        let Some(path) = self.file.as_ref().map(|file| &file.path) else {
            return false;
        };
        let named = recovery::copy_path(path);
        let Some((own, _)) = self.own_copy.as_ref() else {
            return false;
        };
        // The file's own held as not read is not known to be this session's.
        let held = named.clone().filter(|_| self.found_unread);
        let its = |copy: &PathBuf| {
            held.as_ref() != Some(copy) && self.unremoved.iter().any(|left| left.copy == *copy)
        };
        named.as_ref() != Some(own)
            && named
                .into_iter()
                .filter(|copy| recovery::is_there(self.look, copy))
                .chain(recovery::earlier_copies(self.look, path))
                .any(|copy| copy != *own && !its(&copy))
    }

    /// The file's own copy held unread is this session's no more (#1116): the
    /// case is saved to another file, whose copy it is not.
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
