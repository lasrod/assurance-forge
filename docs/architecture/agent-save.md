# Saving what an agent's work changed

Issue #1045: an agent proposes over MCP and the user accepts in the
application, but an accept changes the case the application holds, not the
file on disk, which the agent needs to commit, test and pin its links. In
one session on libSACM's security case (10 and 11 December 2026) the
maintainer was asked to save about ten times: an accept left the file
unchanged, saving the case did not save the review (RR7), `save_review`
was refused over the link (AF-MCP-013), and the agent could not see what
was saved. The review gate stays: the agent proposes and a person decides;
saving after that decision adds no control. The user decided on 11 December
2026 to build all four options of the issue, each its own pull request,
and each was built: (4) the save state told to the agent (#1056, MF24); (3)
one Save for the case and its review (RR11); (2) an agent's save over MCP
(DL21); (1) a setting that saves on accept (RR12). The decisions keep the
numbers they had in the agent save plan, which the code cites as "SG*n* of
the agent save plan" (the catalogue plan's SG1 to SG9,
[milestone-3-sccg.md](../roadmap/milestone-3-sccg.md), are another set,
cited as "of the catalogue plan").

**The review on disk** is its **report**, `<case>.review.json` (RR1): what
Open Review… reads, what the desktop offers beside a case (RR9) and what
af-mcp opens with a case on a file (MF4). The recovery copy is not: it is
the application's own envelope, kept only while something is unsaved and
read by nothing else (af-mcp never reads it), so a review whose findings
are only in the recovery copy is an unsaved review.

| | Decision | Why |
|---|---|---|
| SG1 | **The order and the pieces**: option 4, then 3, then 2, then 1, each its own pull request, each working in the desktop and in the web application, or, where it cannot work the same there, saying what it does there, decided by the user first (decided by the user on 11 December 2026) | Option 4 alone removes most of the confusion; options 1 and 2 remove the chore |
| SG2 | **"Saved" means the file on disk holds what the application holds**: the case when its document is the one last saved (S3), the review when it is at the revision last saved to or opened from a report (RR8). In the browser it means handed over as a download (S7, RR7), which the agent is told (SG4) | One meaning for the flags, the status bar and the agent |
| SG3 | **The consent rule holds unchanged**: no option sends anything off the machine. A save writes the user's own file on the user's own computer, in the desktop; in the browser it is a download to it. The agent reads nothing more than the read grant gives it (DL6); what it does with the file afterwards with its own tools is outside Assurance Forge. An agent's save is still asked for, as it writes the user's files at the agent's word (SG7) | Writing a file is a change on the user's disk, not data leaving it; it is asked for because it is the agent acting, not the user (RA10) |
| SG4 | **Option 4: the save state, told to the agent** (decided by the user on 11 December 2026, question 1; built in #1056): `save_state` in `status` and `review_changes`, as MF24 has it. The core keeps the times, which the shells hand in with each save (the desktop's `recent::now`, the worker's `Date.now()`), as they hand in `savedAt` (RR1): the core has no clock. `saved_by` is `download` where `af-wasm` makes the core, so the agent knows a save lands in the browser's downloads, not in a file it may have open. On a file `case_unsaved` is always false (the case is never changed there). The server's instructions, the descriptions of `status` and `review_changes` and the review skill say to ask the user to save only when a flag says unsaved, to say which, and then to wait with `review_changes` until it says saved. No new code | The agent asks for a save only when something is unsaved, and knows a save landed. A time the application did not see (another tool wrote the file) is not guessed |
| SG5 | **Option 3: one Save for the case and its review** (decided by the user on 11 December 2026, question 2): File ▸ Save writes the case and then, when it has changes not saved, the review's report, as RR11 has it; Save Review stays, for the review alone. The status bar names each that is unsaved, "Case not saved" and "Review not saved", as two items. In the browser Save hands over two downloads, and the report handed over is kept in the browser until the review is saved beyond doubt, with its own question on opening the case again, **Open it** and **Discard** (decided by the user on 11 December 2026, twice: a safety copy, then the review alone in a question of its own), and **Not now**, which is Escape's answer and keeps it for the next opening (decided by the user on 27 December 2026); Discard asks no confirmation, as a review is relatively easy to reproduce (decided by the user on 11 December 2026, answering the accessibility audit's WCAG 3.3.4 point). A first version kept the recovery copy of the case and the review instead: after a later Save of the case alone it offered back an older case, whose restore would have undone saved edits, so the recovery copy keeps R3 | The user's "save" means everything they see. Save cannot write a review it has nowhere to put, so the option's other half, saying clearly which is unsaved, comes with it |
| SG6 | **Option 2: an agent save, allowed by the user** (decided by the user on 11 December 2026, question 7): a tool `save` writes, as File ▸ Save does, the case and its review, each only when it has changes not saved, and answers what it wrote with `save_state`, as DL21 has it. It saves the case's session, never a proposal open (PP3): what the user accepted or edited themselves. It opens no dialog: where Save would ask, the agent is refused (AF-MCP-033, AF-MCP-034), and a file changed on disk is not written over (AF-SAVE-004). The browser refuses it with a code of its own, AF-MCP-035, before asking anything (question 4): each save there would be another download, `safety (1).sacm`, not the file the agent has | RA10: no client accepts or applies anything; saving what the user accepted is neither. No dialog can be answered for the user |
| SG7 | **Option 2's grant** (decided by the user on 11 December 2026, question 3): saving is asked apart from reading, as filing is (DL7), and in the way reading is (DL6), at the agent's first `save`, with **For this session**, **While this case is open** and **Not now** (the answer the user made one word, Once, on 12 December 2026; it ends as the session is heard to end, with the exceptions DL14 names); refused with AF-MCP-032 until answered and with AF-MCP-005 after Not now, until the case is opened again. A grant of its own (`Need::Save` in `af_agent::grants`), never **Always**, and not a box in the read question | The user asked for it "allowed once per session, with the same prompt as reading the case". A grant that outlived the session would let a later conversation write the user's files unasked |
| SG8 | **AF-MCP-013 is narrowed, not dropped** (decided by the user on 11 December 2026): over the link `cases` and `open_case` stay refused with it (DL11); `save_review` is `save` of the review alone, under SG7's grant. On a file `save_review` stays as MF7 has it, asked of no one (the allowed folders are the consent, RA8), and `save` is `save_review`: the case file is never written there | One way to save for an agent in every mode; the refusal stays for what it was for, the choice of the case |
| SG9 | **Option 1: save on accept** (decided by the user on 11 December 2026, questions 5 and 6): **Save when I accept a proposal**, off until the user turns it on, kept per user in the page's storage, never in a file, as RR12 has it: the user's Accept (one proposal or a chain, with Resolve or not) followed by Save as SG5 has it, with no dialog; an accept is never undone by a save that fails. In the MCP dialog beside the challenge setting, where the interaction designer placed it (question 5). The browser does not offer it until it has a save that writes a file in place (question 6) | Off by default, as the user decided. A save is the user's own act, made at once after their own accept |
| SG10 | **Saved before the last accept landed**: a save is of the document at the revision on screen when it was asked for (S10). An accept the core takes after the save leaves the case unsaved again, and the review too, as the proposal's status changed. A save asked while an accept is on its way reaches the core after it (both are the user's commands, sent in the order made, `ui/src/core/lanes.ts`), names the revision before it, and is refused (AF-SAVE-006) rather than saving a case the user did not see. With option 4 the agent then sees the flags unsaved and asks once more, or with option 2 saves; with option 1 the accept saves itself | What happened twice in the session the issue reports |

**Invariants of every save path**, in both shells (checked path by path in
#1058):

- **I1.** A review is marked saved only once a durable place holds it: its
  report written (desktop), or in the browser the download handed over and
  the kept report committed. What Save writes is the review as the core
  holds it when Save is asked, as it writes the case: an agent's finding
  that reached the core before the panel showed it is saved with it; one
  that arrives during the save is refused as changed meanwhile
  (AF-REPORT-009).
- **I2.** A report written is the report of the case open now (beside it,
  opened with it, or chosen for it), never another case's: after Save As…
  leaves the review in the old case's report, Save writes it beside the new
  file, or asks.
- **I3.** A recovery copy never holds a review the user chose to discard
  (the closing question's Save of the case alone removes it), nor a case
  older than the file on disk, but for one: where the copy cannot be written
  after a save that leaves the review not saved, the one from before the save
  stays, as it alone holds the review, as far as it was last kept (#1795, in both shells; decided by the
  maintainer on 27 December 2026; it went until then). Offered after a crash, it is said to be of another case than the file
  holds (R5), and in the desktop Save asks where (R6). Nor is the copy beside
  the file before removed by a Save As… until one beside the new file is
  written or the review is saved or answered. No copy of unsaved work is
  removed before another durable place holds that work.
  A save of the case that leaves the review not saved writes the new copy
  itself, a save asked for on the page and an agent's alike (#1901).
  **Each window keeps a copy of its own** (#1828, decided by the maintainer
  on 27 December 2026, for the desktop's windows and the browser's tabs
  alike): one that is another window's, an earlier session's, or the file's
  that Save As… wrote over (#1062) is neither written over, renamed nor
  removed by a keep, a save, an undo or a close of this one. Where such a
  copy has the file's own name, `recovery.json`, this window's is kept beside
  it as `recovery.earlier-<time>.json`, a new file for certain, and written
  over from then on (in the browser: under a key of its own in the store of
  those set aside). What two windows leave as they crash is thus offered,
  each, when the file is next opened (I5). A window writes over and deletes a
  copy only while it holds what this window last wrote or restored there, or
  showed and the user discarded; one of its own it cannot read just then it
  leaves, keeps the next beside it, and deletes it once it can. The look and
  the write are two steps on the desktop, one in the browser.
  **A window at work is told from one that crashed by a lock** (#1828,
  decided by the maintainer on 27 December 2026), which the system lets go of
  however the window ends. A copy whose lock another window holds is that
  window's: neither offered, restored, discarded nor written over. That there
  is one is said once as the file opens, after the copies offered:
  AF-RECOVER-011, "Another window has changes to this file that are not
  saved." One whose lock is free, or that has none, as a
  version before leaves it, is from a crash: it is offered, and Restore makes
  it this window's.
  On the desktop the lock is a file beside the copy, `<copy>.lock`, held
  open with the system's file lock (`af-desktop/src/copy_lock.rs`): taken
  before a copy is written and while one is offered, and removed, still held,
  when the copy is let go of. As another window may have opened the file
  before it was removed, a lock counts only once it is proven: the locked file
  is the one under the name, by the system's identity of a file, and a second
  try for it is refused. A lock file is empty, and nothing is ever written to
  one: what is under its name that holds anything, is a link or is no file is
  not a lock, and is left as it is. One a crash left is removed, held, and
  made anew, so each window's lock is a file of its own: one whose lock a
  network drive lost sees another file there once another window has taken it,
  and not its own. Where that file cannot be removed it is used as it is, and
  a window whose lock was lost on it cannot tell. That is asked again at each keep, as a network drive may let
  go of a lock while the computer sleeps: a lock lost is taken again, or,
  where another window has the copy by then, the next is kept beside it. A
  lock without its copy goes when the file is next opened. The case opened by
  two paths to one folder has one lock; by a link to the file itself, it has a
  folder of copies beside the link, as before. While a window has changes not
  saved, Windows does not let the folder the case is in be renamed or moved,
  as the lock file in it is open.
  In the browser each page holds one lock (Web Locks, `ui/src/core/tabLock.ts`)
  under an id of its own for as long as its core runs, and each copy says
  which tab keeps it (`by`, which earlier versions neither read nor write). A
  page lets go of its lock as it is left (`pagehide`), so that a page loaded
  again is offered its own copy; no open, keep or save waits for a lock. It
  was gone within 0.05 s in Chromium, 0.35 s in Firefox and 0.6 s in WebKit
  (27 December 2026), before the page loaded again had opened the case (0.7,
  1.3 and 2.4 s). It asks for it again when the browser brings the page back,
  and whether it is held is asked at each keep. A copy is read again once its tab's lock is seen free, as that tab may
  have written or removed it meanwhile. Two tabs may be asked about one copy:
  the first to restore it takes it, in one step of the store, and the other's
  Restore is refused.
  **What was offered is looked at again as it is answered**, as the question
  may have been open for long. Restore is refused where another window or tab
  has the copy by then or has written over it (AF-RECOVER-012: what is there
  now is said or offered when the file is next opened). On the desktop it is
  read again under the lock, and one that cannot be read just then is not
  known to have changed. One that is gone is restored from what was read: it
  may have been deleted by hand or by a program that tidies up, its lock with
  it, and be the last of that work. In the browser one that is gone was
  discarded in another tab, or with the site's data, and is refused
  (AF-RECOVER-001); a copy that could
  not be taken is asked about once more by a read alone, and restored, and
  left, where that fails too. A Discard asks
  again whether another is at work on it, or has changed it: then the copy
  stays, and the Discard is said to have failed; one gone by then is
  discarded. In the browser the question whose it is and the
  removal are two steps: a page brought back between the two loses the copy,
  which its next keep writes again. A copy taken by a Restore that is then
  refused is given back as it was, tried twice. Whether a copy is of a tab at
  work, or changed since it was read, is asked as it is offered: one that
  changed is read again, three times at most, and one that cannot be asked
  of, or changed each time, is passed, with AF-RECOVER-010 once; the file's
  own is then held as one that could not be read.
  **Where it cannot be told** (a drive without locks, a folder that cannot be
  written, a page served without https; on Unix a shared folder where another
  user's lock file cannot be opened, or a network drive that gives no lock on
  a file opened to read), a copy is kept, written over and
  removed as without locks, and one found is offered. Restore leaves it where
  it is, as another window may be at work on it, and this window's own is kept
  beside it: it is offered again at each opening until it is discarded, so
  there each crash leaves one copy more. A
  Discard there does delete it. A tab that cannot tell whether its own lock is
  held says so in its copy (`unsure`), and no other tab takes that for a
  crash's. A window on another computer whose files are
  brought here by a cloud service holds no lock here: its copy is offered as
  a crash's is.
  A copy it cannot delete is said (#1795): a
  Discard that fails in its answer, the others by the next keep, once, as
  `KeepResult::NotRemoved`; each keep tries again, and it is not offered
  again in the same run.
  As the window ends there is no page left to say it to.
- **I4.** A save never reports the review not saved, in error tone, for a
  review that is saved, nor saved for a review that is not: the review
  saved is the core's when Save is asked, which the page's list may not
  have caught up with.
- **I5.** A copy set aside is told and offered, never left unfound (#1088,
  decided by the user on 12 December 2026: both). The first keep made beside
  another's copy that is there still (I3, #1828) answers `KeepResult::SetAside`, once while the
  file is open, and the status line says "Another copy of unsaved changes is
  kept beside this file. It is offered when the file is opened and no other
  window is using it." (a
  save's own keep leaves it to the page's next; a save to another file drops
  it, as the copy is offered when its file is opened); the page says it even
  when another
  request has come since, as the shell says it once. Opening the file in the desktop asks the
  recovery question (R5) of the file's own `recovery.json` first, then of
  each `recovery.earlier-<time>.json` beside it, newest first by the time
  in its name, but for those of windows at work (I3), one at a time (`Desktop::recovery_next`, the page's
  `Recovery.next`, `ui/src/shell/recoveryOffers.ts`), the same question with its
  intro saying "Unsaved changes from another session, kept at <time>." (the
  time the copy was written, from the copy).
  Restore brings back the case and its review (FI12) as the file's own
  copy's Restore does, and the copy is the session's from then on where it
  is, written over by the next keep; Discard deletes
  that copy alone, with no confirmation, as the file's own Discard does.
  A copy that this version cannot read (R7: AF-RECOVER-002, 003 or 005) is
  asked about in the same row of questions, once it is set aside: Keep it,
  where the focus starts and what Escape does, or Discard, which deletes that
  copy alone, by what was read of it (#1783, decided by the maintainer on
  27 December 2026; until then it was only said). The shell remembers the one
  told last until it is answered, and its `discard_recovery` deletes that one;
  a Discard that fails is said, and the copy stays. The questions of an
  opening come one at a time: the next copy is looked for before the reviews
  kept are asked about (`copiesSought`, RR11), and what could not be read is
  said with each answer. One press discards one thing: the question, or the
  row, that comes after a Discard takes no other for 0.7 seconds, nor any the
  second press of a double click, and neither does Not now, which comes at the
  same place; a press is of the time and of the question it began in, however
  late it is let go of (`ui/src/shell/discardOnce.ts`); the keyboard
  waits for nothing, as each starts on the answer that loses nothing, and a
  press not taken leaves the focus there.
  While one is offered nothing is kept over it and a close leaves it, as
  R5 says, and asked for again (a page loaded again) the same one is
  answered; one the core cannot read is set aside as unreadable, under the
  first free time from now, and said (R7), and the next is offered, as is
  one no later read will read either, which only a folder or anything else
  that is no regular file under its name, or data that is not what it says,
  proves (AF-RECOVER-008); one there but
  not read now for any other reason (held by another program, an antivirus
  scan, a sync client: Windows' sharing or lock violation, a busy file; or
  its access denied, which a file being deleted or locked down for a moment
  gives too) is said, AF-RECOVER-007, and left where it is, offered again
  when the file is next opened, as nothing proves it lasting; only one gone
  since the file opened is passed unsaid; and when several cannot be read the
  status line says those set aside, how many with the first one's reason,
  then those not read just now, how many, not the last one's reason alone
  (#1106). The file's own `recovery.json` is read by the same rule (#1116):
  one not read now is said, AF-RECOVER-007, and held as found, so that no
  keep, save, discard or close of that session writes over it or removes
  it, and nothing of it is restored; those beside it are offered all the
  same (#1828). One the core cannot read that cannot be
  moved aside either, in a folder that is read-only say, is said and held in
  the same way, never said to be set aside (#1748). This session's copy is kept
  beside it (I3), so the session is not left unprotected; until #1828 it was
  not, which AF-RECOVER-009 said.
  The folder of the copies, or a copy, may be a link: one on this computer is
  followed, and is not removed with the folder's last copy; one to another
  computer is not followed. The copies behind it are not used, which is said
  once as the file opens (AF-RECOVER-013), and where it is the folder, none is
  kept, which is said as any copy not kept is (R8). The lock is beside the copy
  where that is found, so a copy behind such a link has none, and nothing is
  made, taken or removed there. A copy or a report is found again before each
  further try to write it, and is left where that leads elsewhere by then.
  A Save As… to another file lets go of it: it stays beside its own file
  for that file's next open, and the new file's copy is kept as any is. The
  copies belong to the file they are beside: after a Save As… to another
  file none more is offered, and one restored then stays where it is,
  offered when its file is opened again. Settled in building it, each the choice
  that loses no work: **once one copy is restored, no other is offered in
  that session**: restoring a second would replace the first, which would
  then be in Undo alone, so the others stay beside the file and are
  offered when it is opened again; a copy restored that holds what the
  file holds is discarded, as R5's is, and the next is offered. The browser keeps copies by
  the file's name and saves only under the name the file opened as, so it
  never meets another file's copy. A copy it could not read when the file
  was opened it treats as the desktop does its own (#1747,
  `ui/src/core/webRecovery.ts`): it is read again after a moment, then said
  (AF-RECOVER-010, as the browser cannot tell whether one is there), and no
  keep, save, discard or close writes over it or removes it. Each keep reads
  it again: not read, nothing is written and AF-RECOVER-004 is said once;
  read, the session's is kept beside it, and it is offered at the next open.
  One set aside that the core cannot read is
  said and marked in the store, kept and listed no more, but not one a
  later version may read (AF-RECOVER-002), said at each opening; where they cannot be
  listed, after a second try, AF-RECOVER-010 is said. Another tab may write
  a copy of the same file at any time, so what is under the file's name is
  the session's only while it is, to the letter, what the session last wrote
  or restored in this opening (`Session.own`, #1783), kept by this tab (I3). A save,
  a close and a keep of nothing remove that text and no other; a write
  compares and writes in one step of the store, beside another's where there
  is one (#1828). So two
  tabs that both change one file keep a copy each. Nothing is kept while a copy is still being looked for, those set
  aside among them; where the core fails looking, what waited fails too, and
  the copy stays where it is. A copy that cannot be read and could not be set
  aside is not said to have been: AF-RECOVER-010 is said, and the next write
  tries again. Those a version before 0.8.0 set aside carry no mark of why:
  the ones that can be read are offered, the others marked without a word, as
  they were said then. A Discard that fails is said. The copies set aside are
  read one after another, and those of the file asked for are all held in
  memory until the newest is offered. A storage that has never answered (a
  private window, blocked site data) is not spoken of at each open: only
  changes that cannot be kept are said, as R8 has it. The report handed over
  with a Save (SG5) is known by an id and its text, and only an answer to it,
  or the tab that made it, removes it (#1803), or Open Review… of the very
  text, which removes each of that text: it is in a file. Open Review… of
  another review makes the one a tab kept no longer its own. Each has a place of its own in
  the store, so none takes another tab's, one of the same text neither; the
  tab's one before goes once the review is marked saved, or once another file
  opened while the later one was kept, which has the same review as it went
  on; it stays where the later one is refused (#1821). A tab still on a
  version up to 0.8.0 writes over what such a version keeps, and neither
  finds nor removes these. All that are kept for the file opened are offered
  in one question: one by the time it was saved, several in a list of their
  times, the newest chosen, to open one or discard any (decided by the
  maintainer on 27 December 2026, #1821; until then the newest alone was
  offered). Opening one closes the question, and the others are asked about at
  the next opening; so are all of them after Not now or Escape, which touch
  none (decided by the user on 27 December 2026); discarding one asks on about the others, once it is gone:
  one that could not be deleted stays in the list, which says so. Those of one
  second are told apart by the millisecond (`keptTimes`). One offered and not answered is not the
  tab's: it stays for the file it was of, and as the case is saved to later
  files it is kept for the last fifty of them too, those of a store that did
  not answer as the file opened once it does. No number bounds the reports of
  one case: each time a tab opens it, saves it and is left without its review
  being saved or answered, one more stays, as does each refused one that
  could not be deleted before the tab was closed. A store that is full keeps
  no further one, which Save says (AF-REPORT-014).

**The questions the user answered** on 11 December 2026, each with the
option proposed: (1) the save state's names, kept as built in #1056 (SG4);
(2) one Save in the browser is two downloads, the case and the report
(SG5); (3) saving is asked in a question of its own at the agent's first
`save`, not a box in the read question (SG7); (4) an agent's save in the
browser is refused with AF-MCP-035 (SG6); (5) the save-on-accept setting is
in the MCP dialog beside the challenge setting, its exact place proposed by
the interaction designer first (SG9); (6) save on accept is not offered in
the browser until it has a save that writes a file in place (SG9); (7) a
save the agent asks for while a proposal is open saves the case as the user
left it, without the open proposal, as Save does (PP3, SG6).
