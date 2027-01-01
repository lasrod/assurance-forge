# Modules in separate files

**Authority: plan, decided.** Written on 5 December 2026. The user decided
SF1 on its own on 5 December 2026, and accepted every other decision as a set
the same day; the mappings are in the
[mapping record](../standards/sacm-gsn-mapping.md). The [modular plan](modular-extension.md) keeps a case in one
file and draws a citation into another file neutral with a code (MX10,
decided 3 December 2026), and calls cases split across files "a plan of
their own". This is that plan. Each decision says who settled it: **the standard** (cited), or **decided by the user** (on its own, or with the other decisions of 5 December 2026 accepted as a set).

## The need

- **GSN allows it.** "It may be desirable to publish individual modules
  together with their interfaces in a separate, stand-alone document or file
  with a unique configuration identifier and version control" (§2:9.7.1).
  Since modules support each other, versions can ripple through every file,
  so "an overarching configuration document that indexes the relevant
  versions of modules to provide a baseline should be considered" (§2:9.7.1).
- **SACM and XMI allow it.** XMI 2.5.1 names an element of another file by
  `href="document#id"` (§7.10.2, rule 2l). SACM bindings name participants
  "external to" their package, and Annex E's binding "externally references
  its participant packages" (libSACM ADR 0040, Context).
- **libSACM reads, keeps and writes such references** (ADR 0040 and its
  amendment): a `citedElement` may hold an `Href`, which strict reads and
  writes keep byte-stable, and `AddReference::new_href` makes one. It
  resolves none: "No file is opened … `document()` and `fragment()` let an
  application load the other file and check it" (D9). "Cross-file type and
  locality checks are the application's."
- **Assurance Forge today** draws a citation by `href` neutral with
  AF-VIEW-020 (R21, MX10), and the C++ application cited within
  one file (#454).

## What it touches

- **Pure crates do no I/O** (ARCHITECTURE.md). The core is handed bytes. A second
  file reaches the core only through the shells: the desktop can read the
  folder of the open file; the web application can read only a file the user
  picks.
- **Desktop and web.** Every feature works in both. A browser cannot follow
  a relative path, so the web application asks the user for each file.
- **No data leaves the machine**, and an agent over af-mcp opens files only
  in the folders it is allowed (`--allow`).
- **One model.** The other files are SACM `Document`s too; nothing else is
  added.

## Decisions

| | Question | Options | Recommended | Who | Why |
|---|---|---|---|---|---|
| SF1 | **What "separate files" means here** | (a) one file, as now (MX10); (b) **linked files, read-only**: the file open is the case and is the only one edited and saved; a file its `href`s name is opened beside it, read-only, so its away elements read through to what they cite; (c) **several files edited together** as one case: one undo history, saved together | (b), decided | **Decided by the user on 5 December 2026** (Q-SF1) | (b) meets §2:9.7.1's case, a module published by someone else with its interface, which the author cites and does not edit, and it needs no change to "one case is one SACM file" (Phase 0) for what is saved. (c) is a workspace: undo, recovery, review digests (RR4) and proposals across files, each a design of its own |
| SF2 | **How a linked file is found** | The `href`'s document part, a URI relative to the open file. The desktop shell resolves it in the open file's folder and asks the user before reading it; the web shell asks the user to pick the file, naming it. Nothing is read without the user's choice, and nothing is fetched over a network | As listed | **The standard** for the reference (XMI 2.5.1 §7.10.2); **decided by the user on 5 December 2026 (accepted as a set)** for the rest | Works in both shells. A relative URI is all a file carries; matching by name in the folder is what it means. The user's consent stays explicit |
| SF3 | **What a linked file gives** | Its elements, read strictly, held read-only: an away element whose `citedElement` is an `href` into it is read as an away element (R19 to R23, MX9), its compartment naming that file's module (MX5). A linked file that is missing, unreadable or does not hold the `href`'s id keeps R21's neutral drawing, with AF-VIEW-020 or a new code that says which | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | §2:9.4.2 step 3: "a confirmation is required that these referenced elements exist in the referenced module … suitable tool support will enforce the validity of these cross references" |
| SF4 | **Citing an element of a linked file** | The add menu's away dialog (M3) lists the linked files' modules beside this file's; choosing one writes an `href` (`AddReference::new_href`), relative to the open file | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | libSACM already makes the reference; MX6's rule (public ones when an interface exists) applies to the linked module's interfaces |
| SF5 | **What is saved** | Only the open file. A linked file is never written. Removing an element that another file cites cannot be checked from here and is not refused (MX13 covers this file only) | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | (b) of SF1. The author of a published module is responsible for its interface (§2:9.4.2 step 3) |
| SF6 | **Review, recovery and agents** | The review report and the recovery copy record each linked file read: its `href` document part and the SHA-256 digest of its bytes as read. A proposal is current only when the open file's digest matches (RR4) **and** every linked file recorded with it is read again with the same digest. When a linked file differs, or cannot be verified (missing, refused, or in the web application not yet picked again), each open proposal recorded with it is stale with a new code saying which file, and findings on away elements that read through it are checked again by FI4 against what is drawn now. Restoring a recovery copy says which linked files changed since. af-mcp reads a linked file only in a folder it is allowed | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | A linked goal or piece of evidence can change while the open file's bytes, and so its digest, stay the same: RR4 alone would call a proposal current against an argument that now reads differently (`crates/af-review/src/report.rs`, where `current` compares the open file's digest only). Recording names alone could not tell. Pinning copies of the linked files in the report was the other way, and is rejected: it would keep a second copy of another author's module |
| SF7 | **A configuration baseline** (§2:9.7.1) | Not planned now: no SACM 2.3 class records "these files at these versions" | Later | **Decided by the user on 5 December 2026 (accepted as a set)** | §2:9.7.1 says "should be considered", not required; a carrier would be new |
| SF8 | **Saving to another folder** | A relative `href` names its file from the case's folder, so saving the case elsewhere would make it name another file or none (the desktop's Save As writes the XMI unchanged and adopts the new path: `crates/af-desktop/src/lib.rs`, `save_to`). Desktop: each relative `href` is rewritten relative to the new folder so that it names the same file, as part of the save, and the save's confirmation lists them; an `href` that cannot name the same file from there (another drive, a target no longer readable) refuses the save with a code naming it, and nothing is written. Web: the shell knows no folders, so nothing is rewritten; Save As says which files the case cites by relative path and must sit beside it, and the user confirms. An absolute `href` is kept as it is | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | "Never silently change an argument": the same citation must reach the same module after a save. Rewriting keeps the target, so the meaning is kept; refusing is the rule where it cannot be |

### Decided by the user

**Q-SF1. What "modules in separate files" should be.** Decided on
5 December 2026: **(b)**. GSN v3 allows a module
to be published as a file of its own (§2:9.7.1), and libSACM keeps the
cross-file references but opens no file.

- (a) One file only, as now.
- (b) **Recommended.** The open file is the case; files it cites are opened
  beside it, read-only, with the user's consent, so their away elements are
  drawn and checked.
- (c) Several files edited and saved together as one case.

## The goals

- [x] **SF-1.** The shells' way to ask for a linked file, in the desktop and
      the web application, with the user's consent each time; af-mcp's
      folder rule. Built on 9 December 2026: `Core::linked_files` lists
      each document part the case cites by `href`, with whether it is read
      in this opening; `Core::link_file` reads bytes a shell hands in
      strictly and holds them read-only, and `Core::link_failed` records
      why a shell has none, with AF-LINKED-001 to 007. Only a relative
      reference is read (an absolute one, AF-LINKED-004, never is). The
      desktop reads from the case's folder only a file the case cites, by
      the path it shows the user first (TM2); a case with no folder, and
      the browser, take a file the user picks or drops on its row, and
      only of the name the case cites. File ▸ Linked Files… and the status
      bar's count of files not read open the list; nothing is read without
      a click, and nothing is kept to the next opening. af-mcp reads a
      linked file only when, resolved, it is inside an allowed folder
      (AF-LINKED-002 otherwise). Fixture: `testdata/sacm/linked-case.sacm.xmi`
      and `linked-steering.sacm.xmi`. Tests in
      `crates/af-api/tests/linked_files.rs`,
      `crates/af-desktop/tests/linked_files.rs`, af-mcp's
      `a_linked_file_is_read_only_inside_an_allowed_folder` and
      `ui/e2e/linked-files.spec.ts`. The choices the plan left open were
      proposed with it, for the user to confirm: the list behind a status
      and a menu item rather than asked on open; a picked file's name must
      match; only relative references read.
- [x] **SF-2.** Reading through (SF3): away elements by `href` drawn as
      away elements; the codes for a missing file or element; a fixture of
      two files. Built on 9 December 2026: `af_gsn::view::view_linked`
      takes the linked files read (`Linked`), and an away element whose
      `citedElement` is an `href` into one reads through to the element it
      names, directly or through that file's interface citation, exactly as
      R19 to R23 and R25 read one in this file: its kind, texts and marks
      the cited element's, its compartment naming that file's module (MX5)
      and its `cites` qualified by the file's name, so that an id of the
      linked file never names one of this file. One hop only: no `href` is
      followed out of a linked file, nor from an interface citation of this
      file. A file not read stays AF-VIEW-020; one that could not be read
      is AF-VIEW-026, and an id it does not hold AF-VIEW-027, each drawn
      neutral. The core draws the view again once a file is read or fails,
      the document and its revision unchanged. Its module in Element
      Properties names the file and is no link, and a click on its
      compartment opens nothing, since the module is not in this file.
      Fixture: the two files of SF-1. Tests in
      `crates/af-gsn/tests/linked.rs`,
      `crates/af-api/tests/linked_files.rs` and
      `ui/e2e/linked-files.spec.ts`.
- [x] **SF-3.** Citing an element of a linked file (SF4), one undo step,
      written strictly and read back; saving to another folder (SF8), with
      tests that a rewritten `href` names the same file and that an
      unreachable one refuses the save with nothing written. Built on
      9 December 2026: the add menu's away dialog lists the modules of each
      linked file read under that file's name, beside this file's, each by
      that file's own view and, with an interface, only what it publishes
      (MX6); choosing an element writes an away element whose
      `citedElement` is the `href` `part#id`, its document part as the case
      already writes it, relative to the open file (`AddReference::new_href`;
      `af_gsn::commands::add_away_linked`), one command undo takes back.
      Only a file the case already cites, and has read, is offered. The
      desktop's Save As to another folder writes each relative `href` of an
      element's end rewritten to name the same file from there, found by
      its path resolved, then rewrites the case so, and its status lists
      them (Undo took the rewrite back as a step at first; since #1765 it
      takes back the last edit, and what it returns to is rewritten with
      the case); one whose file is not there
      now or cannot be read (AF-SAVE-008), or is on another drive or not
      read as a path (AF-SAVE-009), or is reached through a link to another
      computer, which is not followed (AF-SAVE-017), or is also
      named by a proxy or an expression, which no edit rewrites
      (AF-SAVE-012), refuses the save, naming it, with nothing written, and
      a file the case cites is never written over (AF-SAVE-010, SF5), one
      cited by an absolute path or a `file:` URL neither. While a
      proposal is open such a save waits (AF-SAVE-011). The browser
      rewrites nothing: before its first save of an opening it names the
      files cited by a relative path, and the user confirms. The case's own
      file is never read as a linked file (AF-LINKED-008, #970). A query is
      kept, a reference that is only a query stays, and two readings of one file that differ and come to one name
      are both let go, to be read again (#1823). Tests in
      `crates/af-gsn/tests/linked.rs`, `crates/af-api/tests/linked_files.rs`,
      `crates/af-desktop/tests/linked_files.rs` and
      `ui/e2e/linked-files.spec.ts`.
- [x] **SF-4.** Review, recovery and what an agent sees (SF6): the linked
      files' digests in the review report and the recovery copy; a test
      that changing a linked file, with the open file unchanged, makes a
      proposal stale. Built on 9 December 2026: the core keeps the SHA-256
      digest of each linked file's bytes as read and tells the review after
      each is read, fails or is forgotten (`Review::set_linked`). A
      proposal records the linked files read, with their digests, when it
      is made, edited or made again (`Proposal.linked`), and is current
      only while each is read now with the same digest, as well as on the
      case (RR4); otherwise it is stale with AF-REVIEW-044 naming the file,
      until the file is read as it was or the proposal is made again. The
      review report writes the files read and each proposal's as `linked`,
      version 9, and the recovery copy as version 12, each only when it
      holds one, so an older build reads the rest; read back, a proposal
      waits until its files are read again, and a file read with other
      bytes than the report or copy recorded is listed as changed since
      (`LinkedFile.changed`). A save to another folder names the
      proposals' files, and their citations, anew with the case's; a file
      a proposal cites that has no name from there is kept as written, and
      the proposal is not made again (AF-REVIEW-077, #1823). An
      agent's `element` and `review_packet` refuse a qualified `file#id`
      with AF-MCP-027: the linked file is read-only here and not reviewed
      in this case. Tests in `crates/af-api/tests/linked_files.rs` and
      `crates/af-desktop/tests/linked_files.rs`.
