# Milestone 2, step 2: saving

**Authority: plan.** This page says what saving a case is, how it is checked,
and in what order it is built. It is short-lived: when the last goal is done,
what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

## The outcome

File ▸ Save writes the open case back to its file, and File ▸ Save As… to a
file the user names. In the browser, Save downloads the case. The window's
title and the status bar say when the case has changes that are not saved,
and nothing that would lose them (Close, Open, a recent file, the example,
a dropped file, closing the window) does so without asking first.

It is the second step of milestone 2 (Edit) in the
[Phase 0 release plan](rust-rebuild-phase-0.md#releases). The recovery copy
is the next step.

### Done when

1. Every sample, opened, edited and saved, reads back `==` to the document
   that was saved, and the bytes of a second save are the bytes of the first.
2. A save that would not read back as the document is refused with a code,
   and the file on disk is not touched.
3. The desktop application writes the file whole or not at all: a failed
   save leaves the file as it was. A file changed on disk since it was opened
   or last saved is not overwritten.
4. Undo back to the saved state shows the case as saved again; an edit after
   a save shows it as changed.
5. Save and the unsaved-changes question work from the menu and the keyboard
   (Ctrl+S, Ctrl+Shift+S; ⌘S, ⇧⌘S), in the desktop and the web application,
   in English and Japanese, with browser tests in Chromium, Firefox and WebKit.
6. CI is green and `ARCHITECTURE.md` says what is built.

### Out of scope

The recovery copy and the working folder beside the file (`<file>.sacm.af/`):
the next step. Saving to a place in the browser other than its downloads (the
File System Access API is in Chromium only). Opening files that a strict read
refuses (libSACM#66): when they open, saving one converts it, which needs its
own rule.

## Decisions

| | Decision | Why |
|---|---|---|
| S1 | The core writes the document with libSACM's strict save, reads the bytes back by a strict read, and gives them out only if what it read is `==` to the open document. Otherwise the save is refused (AF-SAVE-003) | "Never silently change an argument": a writer fault must not reach the disk. It costs one read per save. Since #1530 what a file came with that is not valid SACM, another tool's content or a reference to nothing, is written back as it was, by libSACM's tolerant save: the strict one refused the whole case, so it could be edited and never saved. Problems names each, as an error, and the strict read back is the same |
| S2 | The first save of a file written by another tool or by hand rewrites its layout: libSACM writes deterministically, in its own order. Its meaning is unchanged | Accepted on 25 November 2026. A byte-preserving writer is not something libSACM offers |
| S3 | Whether the case is saved is told by what the document is, not by its revision: undo back to the saved state is saved again | A revision only goes up, undo included, so it cannot say this |
| S4 | The desktop writes a temporary file beside the target and renames it over the target. A link is followed and stays a link, but a case with relative references is not saved through one the user chose to a file in another folder (AF-SAVE-016, #1795): opened there itself, or through the link, it would name other files by them; one opened through such a link is saved through it, and that its references may lead to the wrong files is said once as it opens (AF-OPEN-007, decided by the maintainer on 29 December 2026, #1901), and not after a recovery copy offered then is restored; the new file has the old one's permissions; a read-only file is not written (AF-SAVE-005). On Windows, where a virus scanner may hold a file just written for a moment, a replacement refused as denied or in use (errors 5 and 32) is tried again, for 2 s at the most for one Save of the case and its review, a recovery copy for 0.3 s; before each further try S5's check is made again, for a file chosen in the save dialog too (against what it held as the save began), so what another program wrote meanwhile is not replaced (AF-SAVE-004), nor a link, a folder or a read-only file. The save holds the case until it is answered, so no other save, keep or close comes between two tries; the window and the page do not wait for it ([RS4](responsiveness.md)) (#1828) | A crash or a full disk mid-save leaves the old file, never half a new one. Found in review: a rename on Linux or macOS replaces a read-only file, and a link with a file |
| S5 | The desktop keeps a hash of what the file held when it was read or last written. File ▸ Save refuses to overwrite a file that holds something else now (AF-SAVE-004). A file the user chose in the save dialog, which asks before it replaces one, is written; a file gone from disk is written again, as a new file that takes the place of none made there meanwhile (#1783), and so is one at a name chosen in the save dialog where nothing was as the save began (#1901); one that is there and cannot be read, for about half a second, is refused too, as it may have changed (AF-SAVE-015, #1746), an unreachable share among them. A change made to a file that is there, in the moment between the check and the replacement, is not seen | Another program's change to the file is not lost without the user knowing. What the file holds is compared, not its time and length, so a change of the same length is seen and a file touched but not changed is not refused |
| S6 | A file opened without a path (dropped on the window) has nowhere to be saved to: Save is Save As… | |
| S7 | The browser's Save downloads the file under its name, and the status says it was downloaded, not saved. There is no Save As… in the browser | Downloads are where every browser can write. The page cannot tell whether the user kept the download, so the case is marked saved once it is handed over |
| S10 | A save is of the document at the revision on screen when it was asked for. The save dialog is the window's child, so the window takes no input while it is open; a document that changed meanwhile all the same is not saved (AF-SAVE-006) | Found in review: on Windows a dialog without a parent let another file be opened, and its content written over the first file's name |
| S8 | Asking before changes are lost: Save, Don't save, Cancel. Save that is cancelled or refused cancels what was asked for | What every editor does |
| S9 | Closing the desktop window with unsaved changes is held in Rust and asked about in the page; the browser asks through `beforeunload`. The page says it heard each close held for it; when it did not hear the last one (it has stopped), the next close is not held. On macOS, Quit (⌘Q) is the application's own menu item and closes the window as its close button does | The window's close needs no extra permission on the page. Found in review: a page that had stopped held the window open for good, and the system's Quit ended the application without a close |
| S11 | **A text that was not applied**, refused by the core or not answered, is kept in its field alone, so no save keeps it. It counts as long as the case, as it is then, has what the text is of, also where that is not drawn or has moved to another module; not once that is deleted, nor once the artifact, resource, description or covered thing it is of is no longer the element's, and again after an Undo. The core says so, not a field that is not found. Where that cannot be told, it counts: one question too many loses nothing. What it is of is named as the case names it, by the element or line, the attribute, the id of the artifact, resource, term or description and the language, never by where its field is drawn or numbered: it is shown in that field alone, or, where it cannot be told from others, in none. **It is written only by an edit in its field or Enter**, never by the field being shown, clicked in or left, one not answered too. **It is marked wherever its field shows it, with why**: the core's reason, or that the application did not answer; not where it is the text that stands by then. Before the open file is left, by another taking its place or by closing it or the window, one question is asked: **Go back**, which returns to the field with the text, marked and with its reason where it was refused, also where the case's own text has changed since, and opens it where it is a name's replacement or a new description; where the case has the text no more the status says so, and it is not counted; where its field could not be shown in time the status says that, and it still counts. Or **Open without it** (**Close without it** where nothing is opened). Changes to the case not saved are named in the same question, in place of S8's, and no save is offered there; the review is still asked about first (FI11). Where the browser asks in its own words (S9), such a text makes it ask too, and so does one sent and not answered yet. Decided by the maintainer on 27 December 2026 (#1775) | It was lost without a word. An offer to save would say the text is kept, and two questions after each other would ask the same thing twice. To save the changes, the user goes back first. Named by its place, a text was shown as another artifact's after an Undo, and written there |

## Known limits

- Text typed in Element Properties and not yet applied (by Enter, or by
  leaving the field) is not a change: closing the window or the tab then
  loses it without asking.
- The rename that makes a save whole gives the file a new identity: other
  hard links to it keep the old content, and its owner, ACLs and extended
  attributes are those of a new file. Only its permissions are kept.
- A file that is not there is made without replacing one that another program
  makes meanwhile (#1783). A file system without hard links (FAT, exFAT) can
  only make an empty file first and replace that, and so is it done where a
  second name is refused as denied, as a share of such a disk does (#1901): what another program puts
  there in that instant is replaced, and a crash in it leaves the empty file.
- On macOS, Quit from the Dock, and logging out, end the application without
  a close of the window, so they do not ask.
- A page that has stopped (an error took it down) cannot ask: the second
  close of the window closes it without asking.
- Ctrl+S in a field whose text the core refuses saves nothing; the status
  says why, and the next Ctrl+S saves. The focus and the caret stay in the
  field, refused or not (#1958). A single line is saved without the space
  around it, which the field shows until it is left, so that typing goes on
  from it.

## Codes

| Code | A save is refused because |
|---|---|
| AF-SAVE-001 | Nothing is open |
| AF-SAVE-002 | libSACM refused to write the document |
| AF-SAVE-003 | What was written does not read back as the document (S1) |
| AF-SAVE-004 | The file has changed on disk since it was opened or saved (S5) |
| AF-SAVE-005 | The file could not be written: the system refused it |
| AF-SAVE-006 | The document changed while it was being saved |
| AF-SAVE-007 | The shell or the core did not answer the save (the page's own code) |
| AF-SAVE-013 | The file is open read-only, a GSN Metamodel file (GF-1, [GM1 b](gsn-metamodel-files.md)): it is never saved over |
| AF-SAVE-014 | Save on accept (RR12 in `ARCHITECTURE.md`) found no file to save the case to, where File ▸ Save would ask (S6): a new case or a dropped file; a recovery copy restored over a file changed (R6) is AF-SAVE-004. The desktop's code; the accept stays made |
| AF-SAVE-015 | The file is there and could not be read, so it is not known whether it changed on disk (S5): not written over. Save As… replaces it. The desktop's code (#1746) |
| AF-SAVE-016 | The file chosen is a link to one in another folder, and the case has relative references, which would name other files there (S4). The desktop's code (#1795) |
| AF-SAVE-017 | A file the case cites is reached through a link to another computer, which is not followed: not saved to another folder ([module files plan](modular-files.md) SF8, #1823). The desktop's code |
| AF-SAVE-018 | Another program made a file at the name chosen for an import or an export, where nothing was: not written over. The desktop's code (#1904) |

## The pieces

| Crate or part | Adds |
|---|---|
| `af-session` | Which document state was saved, and whether the document is that state (S3) |
| `af-api` | `write()`: the checked bytes (S1); `mark_saved(revision)`; `modified` in `History`; the TypeScript bindings |
| `af-desktop` | The open file's path and stamp; `save` and `save_as` with the save dialog; the atomic write (S4, S5); the window's close held while changes are not saved (S9); a file saved as becomes a recent file |
| `af-wasm` | `write` and `markSaved` |
| `ui/` | File ▸ Save and Save As…, their shortcuts, the title's and the status bar's mark, the unsaved-changes dialog before Close, Open, a recent file, the example, a drop and the window's close; the codes in English and Japanese |

## The goals

1. **G1 Saved state.** `af-session` and `af-api` (done when 1, 2, 4 in Rust).
2. **G2 Shells.** `af-desktop` and `af-wasm` (done when 3).
3. **G3 Interface.** The menu, the dialog and the marks, words, browser tests
   (done when 5), checked in the running application.

All three are one pull request.
