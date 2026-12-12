# Saving what an agent's work changed

Status: **decided by the user on 11 December 2026**: build all four options
of issue #1045, in this order, each its own pull request: (4) tell the agent
the save state; (3) save the case and the review together, or say clearly
which is unsaved; (2) an agent save over MCP, allowed once per session; (1) a
setting, off by default, that also saves on accept. How each works was
proposed below, and the user decided each the same day, with the seven
[questions](#questions-answered) answered as proposed. Option 4 is built in
#1056, option 3 after it (RR11 in `ARCHITECTURE.md`), option 2 (DL21) and
option 1 (RR12) after that: all four are built.
Tracking issue: #1045.

**Authority: plan.** This page says how the four options work in the desktop
and in the web application, and in what order they are built. It is
short-lived: once the last option is built, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

## The problem

An agent working on a case over MCP proposes; the user accepts in the
application. Each accept changes the case the application holds, not the
file on disk. The agent needs the file on disk to commit it, run tests on
it and pin its links, so it asks the user to save after each accept. In one
session on libSACM's security case (10 and 11 December 2026) the maintainer
was asked to save about ten times:

1. **An accept changes the case, not its file.** The agent asks for a save
   after each one.
2. **Saving the case does not save the review** (RR7). Once a save wrote
   only the case, the agent asked a second time: R2's 119 findings were in
   the recovery copy alone.
3. **`save_review` is refused over the link** (AF-MCP-013, DL11), so the
   agent cannot save the review either.
4. **The agent cannot see what is saved.** Twice the user saved before
   accepting, or before the last accept landed, and the agent asked again.

The review gate is right: the agent proposes and a person decides. Saving
after that decision adds no control; it is a chore, and a source of
mistakes.

## What is on disk today

| | Desktop (`af-desktop`) | Web (`af-wasm` in a browser) | af-mcp on a file |
|---|---|---|---|
| **The case** | File ▸ Save writes the file it was opened from, whole or not at all, never over a file changed on disk (S4, S5); Save As… asks; a dropped file or a new case has no path, so Save is Save As… (S6, NC3) | File ▸ Save **downloads** the case under its name and says "downloaded", not saved; the case is marked saved once the download is handed over, as the page cannot tell whether it was kept (S7). No Save As…, and no File System Access API (left out of milestone 2's saving: Chromium only) | Never written (MF7) |
| **The review** | File ▸ Save Review writes `<case>.review.json` beside the case, or the report it was opened from or last saved to; asks where the first time (RR7) | Save Review downloads `<case>.review.json` each time and says "downloaded" (RR7) | `save_review` writes `<case>.review.json` beside the case, in an allowed folder, never over a report changed since it was read (MF7) |
| **The recovery copy** | `<file name>.af/recovery.json` beside the file, about a second behind each change not saved, the case and the review in one envelope; removed once neither has changes not saved (R1 to R3, FI12, RR8) | IndexedDB, by file name, in the core's worker (`ui/src/core/webRecovery.ts`) | none |
| **Unsaved, shown** | The title and the status bar: "Not saved" for the case, "Review not saved" for the review (RR8); the closing question counts what would be lost | The same | `Of.waiting` while af-mcp's review is not saved and an application waits (DL3) |

**What "the review" is on disk.** The review a person or an agent can open
is its **report**, `<case>.review.json` (RR1): what Open Review… reads, what
the desktop offers beside a case (RR9) and what af-mcp opens with a case on a
file (MF4). The **recovery copy** is not the review on disk: it is the
application's own envelope, kept only while something is unsaved, offered
back after a crash, and read by nothing else; af-mcp never reads it. A review
whose findings are only in the recovery copy is an unsaved review. Every
option below means the report when it says "the review is saved".

## Decisions

| | Decision | Why |
|---|---|---|
| SG1 | **The order and the pieces**: option 4 first, then 3, then 2, then 1, each its own pull request, each working in the desktop and in the web application (or, where it cannot work the same there, saying what it does there, decided by the user first) | Decided by the user on 11 December 2026. Option 4 alone removes most of the confusion; options 1 and 2 remove the chore |
| SG2 | **"Saved" means the file on disk holds what the application holds**: the case when its document is the one last saved (S3), the review when it is at the revision last saved to or opened from a report (RR8). In the browser it means handed over as a download (S7, RR7), which the agent is told (SG4) | One meaning for the flags, the status bar and the agent |
| SG3 | **The consent rule holds unchanged**: no option sends anything off the machine. A save writes the user's own file on the user's own computer, in the desktop; in the browser it is a download to the user's own computer. The agent reads nothing more than the read grant already gives it (DL6): what it does with the file afterwards with its own tools (commit it, push it) is outside Assurance Forge, as DL6's question already says. An agent's save (option 2) is still asked for, as it writes the user's files at the agent's word | "No data leaves the machine without the user's explicit consent." Writing a file is a change on the user's disk, not data leaving it; it is asked for because it is the agent acting, not the user (RA10) |
| SG4 | **Option 4: the save state, told to the agent** (decided by the user on 11 December 2026, question 1): `status` and `review_changes` give `save_state`: `case_unsaved` and `review_unsaved` (the flags of SG2), `case_saved_at` and `review_saved_at` (milliseconds since 1970, by the shell's clock: the last save in this opening, and for the review the `savedAt` of the report it was opened from when there was none since), each absent where the application does not know it (a review restored from a recovery copy has no save time: the copy is not the report), and `saved_by`, `file` or `download`. `status` gives it only once the client may read the case (DL6), as it gives the case's name; on a file always, once a case is open. A new case or pattern, which no file holds (NC3), is unsaved for the agent until its first save, though it opens saved for the person (NC1). `review_changes` with `wait` answers too when something is saved while it waits (a flag goes from unsaved to saved, or a save time changes), so an agent that asked the user to save hears it; an edit does not wake it. The core keeps the times; the shells hand them in with each save, as they hand in `savedAt` (RR1): the core has no clock | The agent asks for a save only when something is unsaved, and knows a save landed. A time the application did not see (another tool wrote the file) is not guessed |
| SG5 | **Option 3: one Save for the case and its review** (decided by the user on 11 December 2026, question 2). Desktop: File ▸ Save writes the case and then, when the review has changes not saved and holds something, the report: the one it was opened from or last saved to, else `<case>.review.json` beside the case when no file is there; when one is there that is not its report, Save asks as Save Review does today. Each file is written whole or not at all; the two are not one transaction: if the report fails, the case stays saved and the status says "Saved safety.sacm. The review was not saved." with the reason. Save Review stays, for the review alone. The status bar names each that is unsaved, "Case not saved" and "Review not saved", as two items, so neither hides the other. Web: Save hands over two downloads, the case and the report (question 2). Chromium may block the second unseen ("download multiple files"), and the page cannot tell (S7): the browser keeps the report it handed over, the review alone, never the case, until the review is saved beyond doubt, by Save Review or by opening that report again (Open Review… of the report with its `savedAt`). It is kept for the case's file that Save downloaded (its SHA-256 digest, following later saves of that case in the session), so another file of that name is neither offered it nor removes it. Opening that case again while one is kept asks, in a question of its own apart from the recovery copy's and after it, "The review from your last Save may not have been downloaded." with **Open it** and **Discard** (decided by the user on 11 December 2026, twice: a safety copy, then the review alone in a question of its own). Open it brings the review back in place of the review, the case as it opened, and the report kept goes into it: the review brought back is unsaved, so its usual protections hold (the status bar, the closing question, the recovery copy), and the next Save hands it over again (settled in review within the user's decision). Discard asks no confirmation: a review is relatively easy to reproduce (decided by the user on 11 December 2026, answering the accessibility audit's WCAG 3.3.4 point). The recovery copy keeps R3: removed once nothing is unsaved. The status bar still clears "Review not saved", as S7 has it | The user's "save" means everything they see. The second half of the option ("say clearly which is unsaved") comes with it, as Save cannot write a review it has nowhere to put |
| SG6 | **Option 2: an agent save, allowed by the user** (decided by the user on 11 December 2026, question 7). A tool `save` writes, as File ▸ Save does after SG5, the case and its review, each only when it has changes not saved, and answers what it wrote, with `save_state` (SG4). It saves the case as the application holds it: the case's session, never a proposal open (PP3), so what is saved is what the user accepted or edited themselves, and a proposal open is left out, the case saved as the user left it; open proposals stay proposals, in the report. It opens no dialog: a case with no path (a dropped file, a new case) is refused (AF-MCP-033), and a review with no report is written to `<case>.review.json` beside the case only when no file is there (else AF-MCP-034). A file changed on disk is not written over (AF-SAVE-004), as for the user. The status bar says "Claude Code saved safety.sacm and its review."; the MCP dialog lists the call (DL10); the desktop's security log records it (SD13) | RA10: no client accepts or applies anything; saving what the user accepted is neither. No dialog can be answered for the user, so where Save would ask, the agent is refused |
| SG7 | **Option 2's grant** (decided by the user on 11 December 2026, question 3): saving is asked apart from reading, as filing is (DL7), and in the way reading is (DL6): the first `save` is refused with AF-MCP-032 and a request id while the application asks "Allow *client* to save *case* and its review? It writes what you have accepted to the files on this computer." with **For this session**, **While this case is open** and **Not now** (the answer the reading and filing questions called **Once** until the user made it one word on 12 December 2026, DL14); `outcome` says how it ended; **Not now** answers AF-MCP-005 until the case is opened again. It is a grant of its own, kept by `af_agent::grants` beside Read and File (`Need::Save`), never **Always**, and not a box in the read question | The user said "allowed once per session, with the same prompt as reading the case (AF-MCP-004)". A grant that outlived the session would let a later conversation write the user's files unasked |
| SG8 | **AF-MCP-013 is narrowed, not dropped** (decided by the user on 11 December 2026): over the link `cases` and `open_case` stay refused with it (the user decides what is open, DL11). `save_review` is no longer refused with it once option 2 is built: over the link it is `save` of the review alone, under the same grant (SG7). On a file `save_review` stays as MF7 has it, asked of no one (the allowed folders are the consent, RA8), and `save` on a file is `save_review`: the case file is never written there | One way to save for an agent in every mode; the refusal stays for what it was for, the choice of the case |
| SG9 | **Option 1: save on accept** (decided by the user on 11 December 2026, questions 5 and 6): a setting, **Save when I accept a proposal**, off until the user turns it on, kept per user in the page's storage as the layout is, never in a file. With it on, the user's Accept (one proposal or a chain, with Resolve or not) is followed by Save as SG5 has it, the case and the review, with no dialog: a case with no path is not saved and the status says so. The accept is never undone by a save that fails: the status says the accept was made and the save refused, with its reason. The setting is in the MCP dialog, beside the challenge setting; the interaction designer proposes its exact place before it is built (question 5). The browser does not offer it until it has a save that writes a file in place (question 6) | Decided by the user: off by default. A save is the user's own act made at once after their own accept |
| SG10 | **Saved before the last accept landed**: a save is of the document at the revision on screen when it was asked for (S10). An accept the core takes after the save leaves the case unsaved again, and the review too, as the proposal's status changed. A save asked while an accept is on its way reaches the core after it (both are the user's commands, sent in the order made, `ui/src/core/lanes.ts`), names the revision before it, and is refused (AF-SAVE-006) rather than saving a case the user did not see. Either way, with option 4 the agent sees `case_unsaved` and `review_unsaved` after the accept and asks once more, or (option 2) saves; with option 1 the accept saves itself | What happened twice in the session the issue reports |

## The options, shell by shell

### Option 4: the save state, told to the agent (SG4)

- **Desktop.** The desktop hands the core the time of each save of the case
  (`save_to`) and of the review (`save_review_to`) by its clock
  (`recent::now`). Over the link (`af_api::agents::AgentSide`), `status`
  gives `save_state` once the client may read; `review_changes` always.
  `saved_by` is `file`.
- **Web.** The worker hands the core `Date.now()` with `markSaved` and
  `markReviewSaved`, once the download is handed over (S7, RR7). The same
  `AgentSide` answers. `saved_by` is `download`, set by `af-wasm` when it
  makes its core: the agent then knows a save lands in the browser's
  downloads, not in a file it may have open. Works the same as the desktop
  in every other way.
- **af-mcp on a file.** `case_unsaved` is always false: the case is never
  changed there. `review_unsaved` is true while af-mcp's review holds
  findings or marks not saved by `save_review` (the state DL3 holds af-mcp on
  the file for); `review_saved_at` is the last `save_review`'s time, or the
  report's `savedAt` when the case was opened with one. `saved_by` is `file`.
- **What the agent is told to do**: the server's instructions and the
  descriptions of `status` and `review_changes` say to ask the user to save
  only when `case_unsaved` or `review_unsaved` is true, to say which, and,
  once asked, to wait with `review_changes` until it says saved.
  The review skill says the same where it says "In the application, the user
  saves it".
- **New codes:** none. It adds fields, and refuses nothing new.

### Option 3: one Save for the case and its review (SG5)

- **Desktop.** As SG5: Save writes the case, then the review; Save As…
  writes the case to the file chosen and the review beside it as
  `<new case>.review.json` (the report follows the case, as RR7's default
  does). When it is not written there (another file is beside the new
  case, or the review was asked for at a revision since moved on), the
  old report stays on disk, but it is the old case's: the link to it is
  dropped, and Save then asks, or writes beside the new case (I2). The
  closing question already counts both (RR8).
- **Web.** Save would hand over two downloads, `safety.sacm` and
  `safety.review.json`. Chromium asks the user once per site before a page
  makes several downloads ("This site is attempting to download multiple
  files"); Firefox and Safari let them through. The page cannot tell whether
  either was kept (S7). **Decided** (question 2): two downloads, which keeps
  the two shells alike. **Decided** by the user on 11 December 2026: since
  the second download can be blocked unseen, the browser keeps the report
  it handed over, the review alone (`ui/src/core/webRecovery.ts`,
  `handOver`, in a store of its own beside the recovery copies), until the
  review is saved beyond doubt: by Save Review, or by Open Review… of the
  report that Save handed over (the same `savedAt`). Opening the case again
  while one is kept asks, apart from the recovery copy's question and after
  it (not at all once a recovery copy is restored, whose review is later):
  "The review from your last Save may not have been downloaded.", with
  **Open it** and **Discard** (`ui/src/ReportWaitingDialog.tsx`; Escape
  answers Open it, which loses nothing, as the recovery copy's Escape
  restores). Open it brings the review back in place of the review, the
  case as it opened, and the report kept goes: the review brought back is
  unsaved, so its usual protections hold (the status bar, the closing
  question, the recovery copy), and the next Save hands it over again,
  keeping a new report (settled in review within the user's decision of
  11 December 2026). Discard deletes the report with no confirmation: a
  review is relatively easy to reproduce (decided by the user on 11
  December 2026, answering the accessibility audit's point under WCAG
  3.3.4). The report is kept for the case's file that Save
  downloaded, by its SHA-256 digest, and follows later saves of that case
  in the session: another file of that name, from another project, is
  neither offered it nor removes it, and two cases of one name keep a
  report each (kept by name and digest, in a database of their own, so
  the recovery copies' database stays at the version every build opens).
  A first version kept the recovery copy of the case and the
  review instead: after a later Save of the case alone, it offered back
  an older case, whose restore would have undone saved edits; so the
  recovery copy keeps R3 (removed once nothing is unsaved). The case's
  download no longer removes that copy while the review has changes not
  saved (as the desktop's save, RR11). A review with nothing in it makes
  no report where none was saved; one emptied since it was saved or
  handed over is, emptied (RR8). With no digest to give (a page not in a
  secure context), the report is kept by the case's name alone. The
  review is marked saved by the case's Save only once that report is
  kept: for a new case, which keeps nothing (NC3), or where the browser
  cannot keep it (a private window with no IndexedDB), the review is
  downloaded and stays not saved, for Save Review, and the status says
  so (AF-REPORT-014), never that it was saved.
- **Invariants of every save path**, in both shells (checked path by
  path in #1058):
  - **I1.** A review is marked saved only once a durable place holds it:
    its report written (desktop), or in the browser the download handed
    over and the kept report committed. What Save writes is the review as
    the core holds it when Save is asked, as it writes the case: an
    agent's finding that reached the core before the panel showed it is
    saved with it (#1058, round 12); one that arrives during the save is
    refused as changed meanwhile (AF-REPORT-009).
  - **I2.** A report written is the report of the case open now (beside
    it, opened with it, or chosen for it), never another case's: after
    Save As… leaves the review in the old case's report, Save writes it
    beside the new file, or asks.
  - **I3.** A recovery copy never holds a case older than the file on
    disk, nor a review the user chose to discard (the closing question's
    Save of the case alone removes it; a copy that cannot be written after
    a save takes the one from before it away); no copy of unsaved work is
    removed before another durable place holds that work, and a copy that
    is another file's own (a file saved over by Save As…) is never removed
    by this case's saves or close (#1062 is about the page's keep writing
    over it).
  - **I4.** A save never reports the review not saved, in error tone, for
    a review that is saved, nor saved for a review that is not: the review
    saved is the core's when Save is asked, which the page's list may not
    have caught up with.
- **The status bar, in both**: "Case not saved" and "Review not saved",
  each only while true, in place of today's "Not saved" beside "Review not
  saved". Wording is the UI text plan's to settle ([`ui-text.md`](ui-text.md)).
- **New codes:** none an agent meets.

### Option 2: an agent save (SG6 to SG8)

- **Desktop.** `save` is answered under the page's lock (DL12) by the
  desktop itself, not the core: the core writes the bytes (S1, RR1) and the
  desktop writes the files as `save_to` and `save_review_to` do, with no
  dialog. The page is told (`af-review-changed` and a new event for the
  save), and the title and status bar follow. The question of SG7 is a new
  alert dialog beside DL6's and DL7's.
- **Web.** An agent's `save` would hand over downloads the user did not ask
  for, at a time they did not choose. Browsers allow a download without a
  click, but Chromium asks before a page's second and later downloads, and
  each lands in the downloads folder as `safety (1).sacm`, `safety (2).sacm`:
  not the file the agent has, so it cannot commit it. **Decided** (question
  4): `save` is refused in the browser with a code of its own, AF-MCP-035
  ("the browser cannot save for an agent: the user saves with File ▸ Save,
  which downloads the case"), and option 4 tells the agent what to ask
  for.
- **af-mcp on a file.** `save` is `save_review` (SG8).
- **New codes** (each with an English meaning in `af_agent::meanings`; a
  test fails without one):
  - AF-MCP-032: saving not allowed yet, asked in the application; the
    request id is the argument (as AF-MCP-004 and AF-MCP-009);
  - AF-MCP-033: the case has no file to save to (a dropped file or a new
    case): the user saves it first with Save As…;
  - AF-MCP-034: the review has no report yet and `<case>.review.json` beside
    the case is another file: the user saves the review first with Save
    Review;
  - AF-MCP-035: the browser cannot save for an agent (question 4);
  - AF-MCP-005 is reused for **Not now**, and AF-MCP-013's meaning is
    narrowed to `cases` and `open_case` (SG8);
  - the save refusals an agent then meets, passed on as the core and the
    desktop give them: AF-SAVE-001 to 004 and 006, which have no meaning
    yet, beside AF-SAVE-005 and 008 to 013, which have; AF-REPORT-009 and
    010 have one.

### Option 1: save on accept (SG9)

- **Desktop.** Accept, then Save as SG5, in the same call to the desktop's
  commands thread, so nothing is taken between them; the files are written
  only once the core has read the bytes back (S1). A refused save leaves the
  accept made.
- **Web.** Each accept would hand over a download, `safety.sacm`,
  `safety (1).sacm`, …, and two with the review. **Decided** (question 6):
  the browser does not offer the setting until it has a save that writes a
  file in place.
- **New codes:** none an agent meets; the user's own refusals are the save's
  (AF-SAVE-*, AF-REPORT-*), worded by the interface.

## The goals

- [x] **Option 4** (#1056): the save state in `status` and `review_changes`, the
  times handed in by the shells, over the desktop's link, over the web link
  and on a file; the instructions, the descriptions, the review skill and
  the MCP reference. Tests: the flags and times in the core, over a real
  pipe, over a real WebSocket and on a file; `review_changes` answering when
  something is saved during a wait, and not on an edit.
- [x] **Option 3** (RR11 in ARCHITECTURE.md): one Save for both in the desktop; the web as the user
  decided: two downloads (question 2); the status bar's two items. Tests: the two files
  written, the report failing after the case, each in both shells; checked
  in the running application in both.
- [x] **Option 2** (DL21 in ARCHITECTURE.md): `save`, `Need::Save` and its question, the narrowed
  AF-MCP-013, the new codes and their meanings, the desktop's security log;
  in the web, refused with AF-MCP-035 (question 4). Tests: asked once, refused
  until allowed, Not now, never **Always**; what is saved is the case's
  session, not a proposal open; no dialog, the refusals of SG6; over a real
  pipe and the refusal over the WebSocket; the MCP reference made again.
- [x] **Option 1** (RR12 in ARCHITECTURE.md): the setting, Accept then Save in one command, a refused
  save leaving the accept; not offered in the web (question 6). Tests in
  the desktop (`save_after_accept`, and over CDP,
  `ui/scripts/desktop-save-on-accept.mjs`), and that the browser does not
  offer it (`ui/e2e/save-on-accept.spec.ts`); checked in the running
  application.

## Questions answered

The user answered each on 11 December 2026, with the option proposed:

1. **The save state's names** (SG4): kept as built in #1056: `save_state`
   with `case_unsaved`, `case_saved_at`, `review_unsaved`, `review_saved_at`
   and `saved_by`.
2. **One Save in the browser** (SG5): two downloads, the case and the
   report.
3. **Where saving is allowed** (SG7): a question of its own at the agent's
   first `save`, apart from reading, as filing is asked (DL7); not a box in
   the read question.
4. **An agent's save in the browser** (option 2): refused with a code of its
   own, AF-MCP-035.
5. **Where the save-on-accept setting lives** (SG9): in the MCP dialog,
   beside the challenge setting; the interaction designer proposes the exact
   place before it is built.
6. **Save on accept in the browser** (option 1): not offered until the
   browser has a save that writes a file in place.
7. **A save the agent asks for while a proposal is open** (SG6): saves the
   case as the user left it, without the open proposal, as Save does (PP3).
