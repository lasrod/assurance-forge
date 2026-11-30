# Architecture

This file describes the shape of Assurance Forge and the rules its code follows.
It is kept short and current. It says first what is **built**, then what is
**planned**. Why a rule exists is recorded in the decision records under
`docs/decisions/`, once there are any; the reasoning so far is in the
[Phase 0 page](docs/roadmap/rust-rebuild-phase-0.md).

## Goals

1. **GSN for people, SACM underneath.** Users work in GSN. The tool stays simple
   without preventing anyone from building an argument the way the standards
   intend.
2. **The case belongs to the user.** A case is a standard SACM 2.3 XMI file. The
   tool never silently changes or reinterprets an argument, and nothing leaves
   the machine without consent.
3. **One model.** The SACM document is the only model. Everything shown is
   derived from it; every change is a SACM operation.
4. **Fast to change.** A small change is checked in seconds locally and in
   minutes in CI.
5. **Desktop and web.** The tool runs as a standalone desktop application,
   built with Tauri, and as a web application in the browser, with the core
   compiled to WebAssembly. Both have the same interface and the same core;
   only the shell differs.

## What is built

Milestone 1, step 1 ([the diagram](docs/roadmap/milestone-1-diagram.md)): a
viewer. A SACM 2.3 file opens in the desktop or the web application and is
drawn as a GSN diagram in a workspace with a Case Explorer, an Argument
Navigator, Element Properties and a Problems panel. Milestone 1, step 2
([the problem list](docs/roadmap/milestone-1-problems.md)): the Problems panel
lists what libSACM reported reading the file, what its validation finds, where
the argument breaks GSN's rules (cycles, connections GSN does not permit, a
Strategy out of place or with no Goal, shared identifiers, a stale undeveloped
mark) and what the diagram does not draw. It follows every edit, the status
bar counts it, and choosing a problem shows its element. Milestone 2,
step 1 ([adding elements](docs/roadmap/milestone-2-add-elements.md)): an
element is added from a right-click menu, and Edit ▸ Undo and Redo take it
back and bring it again. A node's identifier, name and description are
changed in Element Properties, each change one undo step. A node is removed
from the same menu or with Delete, with what is under it after the user has
seen the list. Milestone 2, step 2 ([saving](docs/roadmap/milestone-2-save.md)):
File ▸ Save writes the case back to its file in the desktop application, and
downloads it in the browser; Save As… writes it to a file the user names. A
save is written only once the core has read the bytes back as the document.
The title and the status bar say when changes are not saved, and Close, Open
and closing the window ask before losing them. Milestone 2, step 3
([the recovery copy](docs/roadmap/milestone-2-recovery.md)): while changes
are not saved, a copy of the case is kept about a second behind, in the
working folder beside the file (`<file name>.af/`) or in the browser's
IndexedDB. A crash leaves it, and opening the file again offers it back as
one change that undo takes back. Milestone 2, step 4
([moving an element](docs/roadmap/milestone-2-move.md)), its first part: an
element is moved, with what is under it, under another Goal or Strategy or
to the top level, by dragging it there or from **Move…** in its menu. The
canvas shows where it may go, and a drop or a click on a place, or the
place's own menu, moves it there. Milestone 2, step 5
([the undeveloped mark, and a repair](docs/roadmap/milestone-2-mark-and-repair.md)):
a Goal is marked undeveloped, and the mark cleared, in Element Properties and
from its menu; and the problem of an Assumption, Justification or Context
joined by a support line offers its repair, which joins it as context.
Milestone 2, step 8 ([defect repair](docs/roadmap/milestone-2-repair.md)):
a support or context line is removed from its menu, or with Delete once
selected, and the nodes at its ends stay as the kinds they were; and each GSN
problem but a Strategy with no Goal offers its repairs: a cycle each of its
lines, a line GSN does not allow its removal, a stale undeveloped mark its
clearing, a shared identifier the renumbering of every node but the first,
and a Strategy at an end of a relationship its making that relationship's
reasoning.

```mermaid
flowchart LR
    subgraph frontend["ui/ (React, DATUM, Canvas2D): the same code in both shells"]
        app[App: workspace and panels] --> view[useViewport<br/>view and selection]
        app --> doc[useDocument<br/>answers from the core]
        view --> canvas[DiagramCanvas<br/>draw.ts]
        doc --> core[Core.ts<br/>one interface]
    end
    core -->|browser| wasm[af-wasm]
    core -->|desktop| desktop[af-desktop<br/>Tauri commands]
    wasm --> api[af-api<br/>Core: revision, queries, commands]
    desktop --> api
    api --> session[af-session<br/>document, revisions, undo]
    session --> gsn
    session --> terms
    session --> registers
    api --> layout[af-layout<br/>text, placement, lines, render model]
    api --> problems[af-problems<br/>the problem list]
    api --> gsn[af-gsn<br/>GSN view of SACM, well-formedness]
    api --> terms[af-terms<br/>glossary, texts, term uses, term edits]
    api --> registers[af-registers<br/>evidence register, locations]
    api --> sccg[af-sccg<br/>SCCG catalogue, roles, pre-checks]
    api --> review
    problems --> review
    problems --> sccg
    problems --> registers
    problems --> terms
    sccg --> gsn
    sccg --> terms
    sccg --> sacm
    review[af-review<br/>findings and their checks] --> sccg
    review --> gsn
    review --> terms
    review --> sacm
    registers --> gsn
    registers --> terms
    layout --> gsn
    problems --> gsn
    gsn --> terms
    terms --> sacm
    gsn --> sacm[sacm: libSACM<br/>model, XMI, validation]
    api --> sacm
```

Everything from `af-api` down is pure: it builds for `wasm32-unknown-unknown`
and does no I/O. The shells read files and fonts and hand in bytes.

### Crates and folders

| Crate or folder | Owns | Built |
|---|---|---|
| `sacm` | The SACM model, XMI, validation, edits. External: [libSACM](https://github.com/lasrod/libSACM), from crates.io | external |
| `af-gsn` | The GSN view of a document: nodes, edges in GSN direction, and a code for each thing it could not draw; the GSN commands, as SACM operations; the well-formedness checks, each with the GSN v3 requirement it enforces. The reading and writing rules are in `docs/standards/sacm-gsn-mapping.md` | the view, with challenges of elements and of relationships, and the view of one argument package with the nodes of other packages its lines reach (`of_package`); assurance claim points on support and context lines, and the confidence Claims they show as their description (E11, R17); the commands that add an element, with what may be added where and a code for why not; the command that sets a node's identifier, name or statement; the command that removes a node and what is under it, and what it would remove; the command that moves a node with what is under it, and where it may go; the command that sets a Goal's undeveloped mark; the command that challenges a node or a line with a counter goal or counter evidence, and the one that moves a challenge onto another node or line; the command that adds an assurance claim point to a line, with a description or a confidence argument in a new package, the one that links one to the top goal of another package, and the one that removes one, with or without its confidence argument, and what it would remove; removing one line, the nodes at its ends staying, and what it would take (`remove_line`); the repair of a context element joined by a support line, renumbering nodes that share an identifier (`renumber`), making a Strategy at an end its relationship's reasoning (`fold_strategy`), and which repairs each GSN problem has (`repairs`); a term of the glossary as context, drawn with the term's name and definition while it has none of its own (T4), and the command that adds one (`add_term_context`, W44); ten well-formedness checks (`wellformed`) |
| `af-terms` | The case's terminology: how a SACM text reads in the interface language, a value that names a term read as the term (T3, L8); the glossary of every terminology package; where a text uses a term, by the matching rules of the terminology plan (L1 to L4); adding, changing and removing terms and categories, and what refers to one (W40 to W43, L9); the glossary's problems (AF-GLOS-001 to 003). `af-gsn` reads and writes statements through it | the glossary, the texts and the matching (milestone 3, step 1, G1); editing terms and categories (G2); reading one term (`term`), for the glossary and a term context (G5); its problems (`problems`, step 4, G1) |
| `af-problems` | The problem list: what libSACM reported reading the file, what its validation finds, the GSN checks, what the view does not draw, and the problems of the evidence register, the glossary and, while the user has its tab on, the CSE register, and SCCG's pre-checks' candidates, as one list in order of severity and source; and the review's open findings (`with_review`), which come from the session's review, not the file | yes, the registers' and the glossary's (milestone 3, step 4, G1); the review's (milestone 4, step 1, G2) |
| `af-registers` | The case's registers: the evidence, each node the view draws as a Solution, with what it supports and challenges, what it cites and where it is (V1 to V4 of the mapping record; EV1 to EV6 and EV8 of the evidence plan); and its location given, changed and cleared, as SACM operations (W45, W46); and the claims and evidence, each pairing of a piece of evidence with a claim it supports or challenges, with the relationship that carries it and its ACPs (V5 to V8; CS1 to CS4 of the CSE plan); and their problems (AF-REG-001 to 004). It reads the view and the document | the evidence register's rows (milestone 3, step 2, G1); a location given, changed and cleared, with its refusals (`edit`, G3); the CSE register's pairings (`cse`, step 3, G1); their problems (`problems`, step 4, G1) |
| `af-sccg` | The Safety Case Core Guidelines catalogue, SCCG 0.10.0 built in from the submodule `external/safety-case-core-guidelines` at its tag and checked as the contract requires; the SCCG role of a node of the view and the one review profile it chooses (V10 to V14 of the mapping record; SG1 to SG3 of the catalogue plan). The catalogue reaches the interface through `Core::guidelines` | the catalogue, its checks and the roles (milestone 3, step 5, G1); each node's role and profile in `element` (G3); SCCG's five pre-checks, as candidates (`prechecks`, V15 to V19, G4) |
| `af-review` | Review findings (milestone 4, step 1): a finding cites guidelines of one node's SCCG profile, from one pass where the profile has passes, and is checked when filed or edited, each refusal a code (AF-REVIEW-001 to 009); open or resolved; current, stale or orphaned, worked out from the case as it is. And proposals (milestone 4, step 2): the interface's own commands with the ids each created, made against a state of the case, opened as a session over a copy of it with the commands made again, accepted as one command of the case or rejected, current or stale against the case as it is, made again, each refusal a code (AF-REVIEW-012 to 018); nothing else in the review changes while one is open. It holds no document but a proposal's copy, and keeps no clock: times are given. Review packets and reports are to come (`docs/roadmap/review-and-agents.md`) | the finding, filing and editing with their checks, resolve, reopen, still applies, remove, and a finding's state (G1); held by `af-api` beside the open document, kept in the recovery copy (G2); proposals: started, recorded, closed, opened, accepted, rejected, removed, made again, current or stale, kept in a review read back (step 2, G1) |
| `af-layout` | Text measurement (`rustybuzz`, `unicode-linebreak`), node sizing, placement, the line of every relationship, the render model, and the checks of its geometry (`check`) | support in rows below, a node with several parents below the lowest of them, separate trees side by side in shelves about a screen's proportions wide, context in a lane on either side of its node, a challenge beside the node or the relationship it challenges; an assurance claim point halfway along its line, labelled beside a line that runs down and above one that runs across; a relationship that placed no node (a second parent, the line that closes a cycle, a context of two nodes) routed around every node; the outline the Argument Navigator shows; where a statement uses a term, one mark on each line the use is on (`term_marks`), which the canvas underlines and an export will |
| `af-session` | The open document, a revision per command, a change record of each, undo and redo as whole-document snapshots, and which state of the document was saved | yes, and a restore from a recovery copy as one command; a command run again from its record, a list of them made again on another document with the ids it created given to what names them, a history that keeps every command for a proposal, and a proposal accepted as one command (milestone 4, step 2, G1); storage no |
| `af-api` | The frontend contract: `Core` holds the session, the revision and the derived views, answers queries and runs commands. TypeScript types generated into `crates/af-api/bindings/api.ts` | open, close, diagram, the argument package it is of (`show_package`), element, relationship, outline, packages, language, text sizes, fonts; the add menu's choices, add, set a text, what a removal deletes, remove, where a node may be moved, move, the undeveloped mark, the repair of a join, the challenge menu's choices, challenge, move a challenge onto a line, the ACP choices of a line, with the goals it may link to, and of a node, add an ACP, link an ACP to a goal, what removing an ACP deletes, remove an ACP, what removing a line takes, remove a line, renumber a shared identifier, make a Strategy the reasoning, the glossary and where statements use its terms (`glossary`, `term_uses`, and the diagram's term marks), add a term as context, with a node's term contexts and a term context's term, and its SCCG role and profile, in `element`, the evidence register (`evidence`), a location of evidence given, changed and cleared (`set_evidence_location`), the CSE register (`cse`), the SCCG catalogue (`guidelines`), undo, redo, history with whether changes are not saved; write (the document as XMI, read back before it is given out), mark saved; the recovery copy (made, read, restored) and the base it carries; the problem list at the revision, with the read diagnostics kept from the open and each problem's repairs, and whether it holds the CSE register's problems (`set_cse_problems`); the review of the open case, not part of the file, with a revision of its own (`review`, `file_finding`, `edit_finding`, `resolve_finding`, `reopen_finding`, `confirm_finding`, `remove_finding`), its open findings in the problem list, and its findings in the recovery copy (version 2); proposals (milestone 4, step 2): started, opened, closed, accepted as one undo step, rejected, made again and removed, the one open shown in place of the case by every query and taking every edit while the case waits, what it adds, changes and removes (`proposing`), in the review with each change by command and the elements it names (an add its parent alone), and in the recovery copy (version 3) |
| `af-wasm` | The browser shell: `af-api` compiled to WebAssembly, answering in JSON | yes |
| `af-desktop` | The Tauri shell: files, the open and save dialogs, saving (whole or not at all, never over a file changed on disk), recent files as paths, the window's close held while changes are not saved, the recovery copy in the working folder beside the file, the command line, `--smoke` for CI | yes; Windows checked in CI |
| `ui/` | React and DATUM. Draws the render model on a Canvas2D; owns selection, hover, pan, zoom and panels | open, draw, pan, zoom, fit, select nodes and relationships, the whole case or one argument package as the diagram from the Case Explorer, a node of another package marked with its name, which opens it, assurance claim points on their lines, added from a line's menu with a description or a confidence argument or linked from it to the top goal of another package, removed from it or by Delete with the question whether its confidence argument stays, and a click on one opening its argument, Element Properties with its editable identifier, name and description, the add menu with Move… and Remove, the confirmation of a removal, the places a move may go and its prompt, a drag of a node to another place, the undeveloped mark in Element Properties and the menu, a line's menu (right-click and the menu key), Remove Line on it and Delete on a selected line, with the ACPs that go asked about first, Add Counter Goal and Add Counter Evidence on a node or a line with the name ready to type, a challenge moved onto a node or a line by Move… or by a drag, the repairs a problem offers, or why none can be made, Edit ▸ Undo and Redo, File ▸ Save and Save As…, the mark and the question for changes not saved, the recovery copy's timer and question, the Problems panel and the status bar's counts, with the problems of the registers and the glossary, a term's offering to open it in the Glossary tab, filtered by severity and source with the user's filters kept and the status bar saying how many errors and warnings they hide, a node with an error or a warning marked on the diagram, pointed at for what is wrong and clicked to choose its problem, the Guidelines tab, SCCG 0.10.0 by category or by element role with a guideline shown whole and its credit, and in Element Properties the selected node's Review section: its SCCG role and profile on one line, the profile's guidelines a link away in the tab, its open findings, its pre-check candidates, which the Problems panel lists too, each fileable as a finding, and File finding…, whose dialog picks the profile's guidelines by pass, one pass at a time, and offers their published repair; a guideline of the selected node's profile filed on it from the tab; open findings listed as warnings in the Problems panel's Review source and marked on the diagram, the Review tab with every finding by node or by guideline, the resolved and those whose node is gone on request, the one chosen shown whole with what changed since it was filed, edited, resolved with a note, reopened, said to still apply or removed, the reviewer's name kept per user, a question before closing loses findings, and findings offered back by the recovery copy, a proposal (milestone 4, step 2) started from a finding, a node or the Review tab, shown with a banner naming it, the finding it answers and the nodes it removes, the nodes and lines it adds outlined and those it changes outlined in dashes on the diagram, every edit and Undo going into it while findings wait, closed, accepted as one undo step with the finding it answers resolved, or rejected with a note, and the Review tab's proposals beside its findings, each with its status and its changes in words, opened again, accepted, rejected, made again when the case has changed since, with the change that no longer applies named, or removed, a finding's detail naming the proposals that answer it and Element Properties the open proposals that touch the node, and proposals in the closing question and offered back by the recovery copy, the Glossary tab with its terms and categories added, changed and removed and a refused removal naming what uses it, the terms a statement uses underlined on the canvas, with the definition shown on pointing (a stand-in until DATUM has a tooltip anchored at a rectangle) and a click opening the term in the Glossary tab, and listed in Element Properties, each added there as a Context of the node or linked to the Context it is, the node staying selected, and a term context's properties showing its term, the Evidence tab, read-only on DATUM's table, each Solution a row with what it cites, where it is and what it supports or challenges, sorted by a heading, a row and a selected Solution choosing each other, a Solution's locations given, changed and cleared in Element Properties, the others sharing a Resource named, and Enter on a row putting the focus there, the Claims and evidence tab, off until View ▸ Claims and evidence turns it on for the user and never in a file, each pairing of evidence and claim a row with for or against, the Strategy it supports through, its ACPs and the pairings sharing its relationship, a row and its selected line choosing each other, the trees, welcome page, English and Japanese, dark and light |

### Who owns what state

| State | Owner | Changes when |
|---|---|---|
| The SACM `Document` | `af-session`, held by `af-api`'s `Core` | a file is opened or closed, and each accepted command. It is the only model |
| Revision | `af-api` | each open, and each accepted command (undo and redo included) |
| Undo and redo | `af-session`: a snapshot of the document per command | each accepted command |
| The proposal open, and the case's session put by while it is (PP3) | `af-api`'s `Open`: the proposal's session is the one every query and edit reaches; saving, the recovery copy and whether the case is saved reach the case's | a proposal started, opened, closed, accepted or removed |
| Which state of the document is saved | `af-session`, named by the revision of the command that made it, so undo back to it is saved again | a file is opened, and each save the shell reports (`mark_saved`) |
| The file Save writes, and a hash of what it held when read or written | `af-desktop` | a file is opened from a path, saved, or closed; none for a dropped file, whose Save is Save As… |
| The GSN view | `af-api`, derived by `af-gsn` | open, language, each command |
| The diagram (render model) | `af-api` caches what `af-layout` gives; laid out on first request | open, language, text sizes, fonts, the package shown, each command |
| Layout generation (`DiagramAt.layout`) | `af-api` | each new layout of the same revision: language, text sizes, fonts, the package shown |
| Fonts | the page loads DATUM's measured faces and hands their bytes to the core | start |
| Text sizes | the frontend reads DATUM's type tokens and sends them (`setStyle`) | the user's text size |
| The answers on screen (diagram, outline, packages, details, what Undo and Redo can do) and the order of opens and edits | `ui/src/useDocument.ts`; which answer is newer is `ui/src/freshness.ts` | each answer from the core |
| Selection, hover, viewport (pan and zoom), whether the view is a fit | `ui/src/canvas/useViewport.ts`, `DiagramCanvas.tsx` | user input; both start again with each new file. An edit keeps the view, keeping a node where it was, and selects what it added |
| A move being chosen: the node, and where the core said it may go at a revision | `ui/src/App.tsx` | **Move…**, or a drag that begins on a node; ended by the move, the drop, Escape, Cancel, or any other revision or file on screen |
| A drag of a node: the node and where the pointer is | `ui/src/canvas/DiagramCanvas.tsx` | a press on a node that moves (held first, for a touch), until it is let go |
| Panel layout | DATUM's `Workspace`, held by `App.tsx`, kept in the browser's storage (`ui/src/layout.ts`) | the user moves or hides a panel |
| Tree expansion | `App.tsx` | the user, a selection that must be shown, and a new file (not an edit) |
| The problem list | `af-api`, derived by `af-problems` once per revision; what libSACM reported reading the file is kept from the open | open, each command |
| Recent files | desktop: paths in the configuration directory (`af-desktop/src/recent.rs`); browser: copies in IndexedDB (`ui/src/core/webRecent.ts`) | each open |
| The base: a SHA-256 of what the file held when opened or last saved | `af-api`'s `Core` | open, and each save the shell reports |
| The recovery copy (an envelope the core makes and reads) | desktop: `<file name>.af/recovery.json` beside the file (`af-desktop/src/recovery.rs`); browser: IndexedDB, by file name (`ui/src/core/webRecovery.ts`) | about a second after each change not saved (the page's timer, `useDocument.ts`); removed on save, undo to the saved state, and a close the user chose |
| Theme and language | `ui/`; the language is sent to the core | the user |

### From a file to pixels

1. **Open.** The shell reads the bytes (the browser from a file input, a drop
   or a URL; the desktop from a path) and calls `Core::open`.
2. **Parse.** `sacm::xmi::read` reads them strictly. A refusal comes back as a
   code, its arguments, and a line and column; nothing stays open. Otherwise
   the document is validated, and the counts of what the read and the
   validation found are returned with the new revision.
3. **Project.** `af_gsn::view::view(document, language)` derives the GSN view:
   every argument element appears once, as a node, as part of an edge, or as a
   code saying why it is not drawn.
4. **Lay out.** On the first `diagram()` request, `af_layout::Engine::layout`
   sizes every node from its measured text, places the nodes along a
   spanning tree of the argument, routes the lines the tree did not place
   around the nodes, and returns the render model: shapes, text lines, decorators,
   lines with their arrowheads, all in CSS pixels at 100%. `af-api` keeps it
   until the language, the text sizes or the fonts change, or a command
   changes the document.
5. **Render.** The frontend asks for the diagram, outline and packages, which
   each carry the revision they belong to, and the diagram its layout
   generation. An answer is shown only if it is of the revision on screen
   and no older a layout than the one shown (`ui/src/freshness.ts`): answers
   can come back in any order. `DiagramCanvas` draws the render
   model with Canvas2D (`draw.ts`): only what is in view, with DATUM's colours
   read from its tokens. Hit testing uses the same geometry.

An edit runs the other way. The add menu asks `Core::add_choices` what may
go under a node and why not, `Core::removal` what removing one would
delete, and `Core::move_targets` where a node may be moved; `Core::add`,
`remove`, `move_node`, `undo` and `redo` go to
`af-session`, which applies `af-gsn`'s operations (or, for the glossary,
`af-terms`'s) as one SACM batch, all or none, and makes a new revision. A refusal is a code. The view and diagram are
then derived again and read as at step 5, and the interface keeps its view
where it was.

The interface never computes a position or a size of its own. To change how a
diagram looks, change `af-layout`, and the canvas follows.

### How it is checked

| What | Where | Runs in |
|---|---|---|
| Rust: format, lint, tests, the pure crates built for WebAssembly | `cargo` (see `CLAUDE.md`) | CI and locally |
| The desktop shell builds and opens a sample | `af-desktop --smoke` over a placeholder page | CI, Windows. It does not check the interface |
| The interface: types, lint, unit tests | `pnpm --dir ui check` | locally only: it needs DATUM |
| The interface in Chromium, Firefox and WebKit | `pnpm --dir ui e2e` against the production build | locally only: it needs DATUM |
| Layout geometry on the gallery fixtures: overlaps, lines through nodes, text outside its shape, crossings, size, time | `cargo run --release -p af-layout --example gallery` | locally; its invariants are also layout tests in CI |
| All of the above against the real application, with screenshots and a report | `pnpm --dir ui verify` | locally only: it needs DATUM |

DATUM is private and never enters CI, so **public CI does not verify the real
interface**. Interface results are run locally and put in each pull request.

## What is next

Milestone 2's steps are built, defect repair
([its plan](docs/roadmap/milestone-2-repair.md)) the last of them. What the
release plan still names for it, content in several languages, waits on two
decisions recorded in issue #523: where a name's other languages go, which
SACM 2.3 holds in one, and where the setting of a case's languages lives.

Milestone 3, registers and guidance ([its plan](docs/roadmap/milestone-3.md)),
started with terminology: the case's glossary, and the terms a node's text
uses. The evidence register ([its plan](docs/roadmap/milestone-3-evidence.md))
is read by `af-registers` and listed in the Evidence tab on DATUM's table; a
Solution's location is given, changed and cleared in Element Properties. The CSE
register ([its plan](docs/roadmap/milestone-3-cse.md)), each pairing of evidence
with a claim, is read by `af-registers` and listed, read-only, in the Claims and
evidence tab, which a user turns on from the View menu. The SCCG catalogue is
SCCG 0.10.0 ([its plan](docs/roadmap/milestone-3-sccg.md)), and review and
agents over MCP follow ([their plan](docs/roadmap/review-and-agents.md)).
Nothing else in the planned shape below is started.

Requirements editing places on the parts already built:

- A small edit keeps the order of unrelated branches, does not move context to
  the other side of its node, and keeps the user's view where it was.
- Presentation hints (a branch's order, a side, a collapsed branch) are kept
  apart from the argument's content, never written into its SACM text.
- The frontend drops any answer older than what it shows: by revision for
  a new document state, and by layout generation for a new layout of the
  same revision (`ui/src/freshness.ts`). An edit's answers go through the
  same rule, and a relayout answered during an edit is read again after it.

## The planned shape

This is the target, most of it not built. It is here so new code goes in the
right place, not as a description of what exists.

```mermaid
flowchart LR
    User([Safety engineer]) --> App[Assurance Forge<br/>desktop or web app]
    Agent([User's AI assistant]) --> Mcp[MCP server]
    Mcp --> App
    App --> File[(SACM XMI file<br/>and its .af folder)]
    Agent -. its user's own account .-> Model([The agent's model])
```

```mermaid
flowchart TD
    ui[ui: React frontend] --> api
    desktop[af-desktop] --> api[af-api]
    wasm[af-wasm] --> api
    mcp[af-mcp] --> agent[af-agent]
    api --> agent
    api --> review[af-review]
    api --> layout[af-layout]
    agent --> review
    agent --> session
    review --> session[af-session]
    api --> problems[af-problems] & sccg[af-sccg] & registers[af-registers]
    problems & sccg & registers --> gsn
    gsn --> terms[af-terms]
    layout --> gsn[af-gsn]
    session --> gsn
    session --> terms
    session --> registers
    gsn --> sacm[sacm: libSACM]
```

| Planned crate | Will own |
|---|---|
| `af-review` | Review, beyond findings and proposals: review packets and reports |
| `af-agent` | Operations an external agent may request |
| `af-mcp` | MCP server executable: stdio to the client, a link to the open desktop or web application, or a file on its own |

Planned additions to built crates: well-formedness checks in `af-gsn`; SVG
export in `af-layout`; the change stream and the storage trait in
`af-session`. Proposals in the session take the place of a working draft
([plan](docs/roadmap/review-and-agents.md), RA5).

A crate is added when it can be built and tested without the rest.

### How a change will flow

1. The frontend sends a **command**: a requested change.
2. The session expands it into SACM operations and applies them all or not at
   all.
3. A successful command produces one **change record** (revision, command,
   mutations, origin) on the session's change stream.
4. Views are derived again from the new revision, and the frontend receives an
   **event**.
5. The frontend asks for the **views** it shows. Each carries its revision, and
   an answer older than what is on screen is dropped.

The interface, AI review and MCP agents all use the same commands. Selection,
pan, zoom and open panels stay in the frontend.

### Files

One case is one SACM XMI file. Review findings and proposed changes live in
the session, and are kept by saving a review report beside the case
([plan](docs/roadmap/review-and-agents.md), RA6); nothing of a review is
written into the SACM file or a side folder. The recovery copy is the one
working state kept outside the file.

## Rules

| Rule | Enforced by |
|---|---|
| Every crate down to `af-api` is pure: no file system, network, threads or clock. Those arrive through traits the shells implement. | CI builds these crates for `wasm32-unknown-unknown` |
| The application calls no AI provider and stores no API key: a model is reached only by the user's own agent over MCP ([plan](docs/roadmap/review-and-agents.md), RA1). | Review; no crate does network I/O but the shells |
| Only `af-desktop`, `af-mcp` and `af-wasm` touch the outside world. | The first rule |
| Every feature works in the desktop and the web application. The interface talks to the core through one interface with two implementations, Tauri commands (`ui/src/core/tauriCore.ts`) and `af-wasm` (`ui/src/core/wasmCore.ts`). | Both implement `ui/src/core/Core.ts`, which the type check enforces; the interface tests drive the web build only |
| Layout decisions are made in `af-layout`. The interface draws the render model and does not place, size or route anything. | Review |
| No `unsafe`. | `unsafe_code = "forbid"` in the workspace lints |
| The core sends codes and arguments, never sentences. The frontend translates. | not yet checked |

## What is deliberately absent

- A second model of the argument. There is no GSN model that can be edited.
- A project format, manifest or file hashing.
- Sentences in the core. Text for people is produced in the frontend.

## Repository layout

| Path | Holds |
|---|---|
| `crates/` | The Rust workspace |
| `ui/` | The interface |
| `docs/` | The documentation site: roadmap, standards notes, reference |
| `testdata/sacm/` | Sample SACM files |
| `testdata/fonts/` | Faces for the layout's tests |
| `i18n/` | Translation catalogues carried over from the C++ application |
| `assets/` | The application icon |
| `examples/` | Example cases (submodule) |
| `external/safety-case-core-guidelines/` | The SCCG catalogue (submodule) |
