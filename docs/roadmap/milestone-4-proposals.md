# Milestone 4, step 2: proposals

**Authority: plan.** This page says what a proposal is, how a person makes
one by editing, how the application shows the case as a proposal would leave
it, and how a proposal is accepted as one undo step or rejected. It is
short-lived: when the last goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

It is the second step of milestone 4 in the
[plan for review and agents](review-and-agents.md). It builds on RA5 (a
proposal is a group of the interface's own commands, previewed, accepted as
one undo step or rejected, and refused at accept when stale), RA6 (proposals
live in the session) and RA7 (a person proposes by editing in a proposal
instead of the case), and on the findings of
[step 1](milestone-4-findings.md), whose decisions FI1 to FI13 it extends.

## The outcome

A reviewer who has found something wrong can show the fix rather than only
describe it. **Propose a change…**, on a finding or on a node, opens a new
**proposal**: a banner names it (`Proposal P1 · answers F1`), and from then
on the application shows the case as the proposal leaves it. The diagram,
Element Properties, the registers and the Problems list are those of the
changed case, with the nodes and lines the proposal adds or changes marked;
what it removes is listed in the banner. The reviewer edits with the ordinary
tools, and Undo and Redo take back the proposal's own changes. The case
itself does not change.

**Close** goes back to the case, keeping the proposal. **Accept…** applies
it to the case as one change that Undo takes back, and resolves the finding
it answers. **Reject…** keeps it as rejected, with a note. The Review tab
lists the proposals beside the findings, and a finding's detail names the
proposals that answer it.

A proposal is made against the case as it is. If the case changes after
that, the proposal is **stale**: it cannot be opened or accepted until it is
**made again** against the case as it is now, which runs its changes again
and refuses if one no longer applies.

### Done when

1. A proposal can be started on a finding (answering it), on a node, or
   from the Review tab; while it is open, every edit the interface offers
   goes into it, and Undo and Redo take back its changes and no others.
2. While a proposal is open, the diagram, the outline, Element Properties,
   the registers, the glossary and the Problems list show the case as the
   proposal leaves it; the nodes and lines it adds or changes are marked on
   the diagram, and the banner lists what it removes. Findings cannot be
   filed until it is closed.
3. Closing keeps the proposal (one started and closed without a change is
   dropped).
   Accepting applies it to the case as one undo step and, when it answers a
   finding, resolves the finding with a note unless the reviewer unticks
   it. Rejecting keeps it with a note. An open or a rejected proposal can be
   removed.
4. A proposal whose case has changed since it was made is stale; opening or
   accepting it is refused with a code, and **Make again** runs its changes
   on the case as it is now, refusing with the change that no longer applies,
   and never changing a node the case added since. Undoing the case back to
   where it was makes the proposal current again.
5. The Review tab lists proposals with their status, the finding they
   answer, their changes in words and who made them; Element Properties
   shows the open proposals that touch the selected node.
6. Proposals are kept as findings are: the recovery copy carries them, and
   closing, opening another file or quitting asks first while there are any.
7. It works in the desktop and the web application, in English and
   Japanese, with browser tests in Chromium, Firefox and WebKit.

### Out of scope

| Left out | Why |
|---|---|
| Proposals made by an agent, from a list of commands it sends | Milestone 5. Step 2 builds what an agent's proposal will become: the commands, run by the session, checked and accepted by a person (RA10) |
| Accepting part of a proposal | All or nothing, as the C++ draft decided (its ADR 0016). A reviewer takes a change out by opening the proposal and undoing or editing it |
| Two proposals open at once, or one built on another | One is open at a time. Accepting one makes the others stale; Make again carries one onto the case as it then is |
| Merging a stale proposal's changes with the case's | Make again runs the commands again; one that no longer applies is refused, never guessed |
| A proposal answering several findings | A proposal answers at most one finding, as a finding names one node (RA3). Several findings fixed by one change are resolved by hand |
| Saving proposals, and opening them from a report | Step 4, the review report (RA6) |

## What the C++ application did

Its working draft (on the `cpp` branch, ADRs 0009, 0010 and 0016 and
`src/core/drafts/`) went through two designs. The first kept a draft as
ordered patch operations against a flat model of the case, compiled into a
proposal at accept. That model allowed what the SACM document did not, and
the library was consulted for the first time inside the accept: ADR 0016
counts fourteen changes that could be staged and drawn as pending but never
accepted, one silently dropped, partial writes, and a state that refused
accept, edit and discard. The second design made the draft a SACM document
edited with the library's own operations, showed a structural comparison
with the accepted document, and accepted all or nothing. It allowed one draft
per argument file, written to `.af/drafts/` beside it.

This step keeps the second design's lessons and leaves its side file: a
proposal is the interface's own commands, run by `af-session` on a copy of
the SACM document, so libSACM accepts or refuses each change when it is made
and the accept replaces the document whole. There is no second model and no
file beside the case (RA6), and several proposals may be kept, one open at a
time.

## Decisions

| | Decision | Why |
|---|---|---|
| PP1 | A proposal holds: an id the review gives (`P1`, `P2`, …, never reused, as FI1's); the finding it answers, if any; its commands, in order, as `af-session` records them (W1 to W46: every command but Undo, Redo, Restore and Accept), each with the ids it created; the case it was made against; who made it and when it was made and last changed, by the frontend's clock; and its status: open, accepted (when, by whom, and the case revision the accept made) or rejected (when, by whom, an optional note) | RA5. The commands are the change, in the vocabulary the interface and, in milestone 5, an agent use. One record whether a person or an agent made it |
| PP2 | **The case it was made against** is the document itself, not a revision number: a proposal is **current** while the case's document is equal to the one it was made against, and **stale** otherwise. This is worked out at each revision, not stored, so undoing the case back makes it current again, as FI4 does for findings. The exception is a proposal restored from a recovery copy that was stale when the copy was made: the copy does not keep the document it was made against, so it stays stale until made again (PP11) | RA5 says "revision"; a revision also counts undo and redo, so the document's state is what it means. Equality of the document is what libSACM's `Document` gives and `Session::restore` already uses. A copy holding the whole case once more for each stale proposal would be too large for what it buys |
| PP3 | **Opening a proposal** gives the core a second `Session` over a copy of the case, with every command of the proposal run again on it. While it is open, every query (`diagram`, `outline`, `element`, `evidence`, `cse`, `glossary`, `problems`, …) answers from that session, and every edit goes into it; `undo` and `redo` take back its commands. Its history is not limited to `HISTORY` commands, since the proposal is its commands. Each edit in it updates the proposal's commands in the review, so the review's revision changes. The case's session is untouched. One revision counter runs over both: the proposal's session starts at the core's revision, and the case's session is moved forward to the core's revision when the proposal closes, so an answer for the case is never taken for one of the proposal's, and the history says which is shown. Findings, their states and the Review problem source are worked out against the case as shown, so changing a finding's node in a proposal shows the finding stale. A stale proposal cannot be opened | The changed case is shown by the same code that shows the case, so every panel is right without knowing proposals exist. A copy of the document is not a second model: it is the same type, changed by the same commands (CLAUDE.md, One model) |
| PP4 | **What changed** is found from the change records of the proposal's commands: the elements they created that the proposal's document still holds; those they changed whose element differs between the case and the proposal (a text set and set back is not a change); and those they deleted that the case holds. The core's `proposing` answer, at the revision shown, carries the nodes and lines added and changed (a line removed changes the nodes at its ends), which the canvas marks as it marks problems; the banner and the detail list the nodes removed, named as the case draws them. The interface does not compare documents | Each `ChangeRecord` already says what its command created, changed and deleted. One comparison, from the core; the C++ draft drew changes from one comparison too |
| PP5 | **Accepting** is a command of the case, `Accept { proposal }`: the case's document is replaced by the proposal's, one step Undo takes back, all or nothing, as `Restore` is (R5). A stale proposal is refused, and so is one whose document is equal to the case's. Accept from the banner closes the proposal first, then applies it, then resolves the finding. When the proposal answers a finding, the accept dialog has **Resolve F1** ticked, and the finding is resolved with the note `Proposal P1 accepted`. As FI12 says of a restore, Undo takes back the change to the case and leaves the review alone: the proposal stays accepted and the finding resolved | Decided by the user on 1 December 2026. RA5: one undo step. The review is not undone (FI6) |
| PP6 | **Rejecting** asks for an optional note and keeps the proposal as rejected. **Remove** deletes an open or a rejected proposal, asking first; an accepted one is kept, as a record of what changed the case. A rejected proposal is not opened again; its commands can be read in its detail | As a finding is open or resolved, with no state for "not applicable" (step 1, decided by the user on 30 November 2026) |
| PP7 | **Make again** runs a stale open proposal's commands on a copy of the case as it is now. An element an earlier command of the proposal created may get another id this time (the case may have made one with its id since); a later command naming it is given the new id, and nothing else in a command changes. If a command creates a different number of elements than it did while a later command names one of them, or one is refused, nothing changes and the refusal names the command's place in the proposal and its own code. If every one applies, the proposal is made against the case now, with its commands' ids as made again, and is current. An accepted proposal is not made again: it is a record of what changed the case, and a change Undo took back is brought back by Redo or by a new proposal | RA5: refused at accept, made again. A command is never adapted to make it apply: "Never silently change an argument". Without the ids of what the proposal created, a command made again could change a node the case added since, which happened to get the same id |
| PP8 | **While a proposal is open**, the banner shows its id, the finding it answers, how many changes it makes and the nodes it removes, with Accept…, Reject… and Close. Close keeps the proposal, unless it was started in this opening and changes nothing, when it is dropped; one kept before is kept, and removed only when the user asks (PP6). Opening another file, or closing this one, closes the proposal first. While it is open, nothing else in the review changes: findings cannot be filed, edited or resolved (their checks are against the case), and File finding… says why; other proposals cannot be started, opened, accepted, rejected, made again or removed. Removing the open proposal closes it first. **Save** writes the case, never the proposal; the window's unsaved mark is the case's | Decided by the user on 1 December 2026: the case as changed, edited with the ordinary tools. A finding filed on a node only the proposal has would name a node the case lacks |
| PP9 | **Where proposals appear**: the Review tab gains a Findings and Proposals choice. A proposal's row has its status, its id, the finding it answers, its first change in words and how many more, who made it, and a stale tag. Its detail lists every change in words (`Sets the statement of G3`, `Adds a Solution under G3`, `Removes Sn3 and what is under it`) with Open, Accept…, Reject…, Make again and Remove. A finding's detail names the proposals that answer it, and has **Propose a change…**. Element Properties' Review section lists the open proposals whose changes touch the selected node, or that answer one of its findings | Decided by the user on 1 December 2026. A finding and its answer side by side |
| PP10 | A change in words is made by the interface from a code and the identifiers the core gives: each command's kind, and the nodes and terms it names, as the view of the case or of the proposal draws them | The core sends codes (CLAUDE.md) |
| PP11 | **Keeping proposals** amends FI11 and FI12. The closing question counts findings and proposals ("This review has 2 findings and 1 proposal, which are not saved with the case"); a copy is kept while the document has unsaved changes or the review has findings or proposals. R2 as FI12 amended it already asks for a copy after a change to the review, and an edit in the open proposal is one (PP3). The envelope stays version 1 with no review and version 2 with findings alone; version 3 holds a review with proposals, with or without findings, and is set aside by an earlier build (R7). The open proposal's commands are kept in the copy as they stand, and each proposal records whether it was current when the copy was made. A restored proposal that was current is current against the restored case; any other is stale until made again (PP2) | Decided by the user on 1 December 2026: one rule for the whole review |

### The codes (PP5 to PP8)

| Code | When |
|---|---|
| AF-REVIEW-012 | No proposal with this id |
| AF-REVIEW-013 | The proposal is stale: the case has changed since it was made (open, accept) |
| AF-REVIEW-014 | Made again, one of its commands was refused or created a different number of elements; its place in the proposal and its own code, if it has one, are the arguments |
| AF-REVIEW-015 | The proposal is accepted or rejected already (open, accept, reject) |
| AF-REVIEW-016 | A proposal is open already (start, open, and accept, reject, Make again or remove of another), or none is (close) |
| AF-REVIEW-017 | The proposal changes nothing (accept) |
| AF-REVIEW-018 | Findings are not filed or changed while a proposal is open |

## The pieces

| Piece | Where |
|---|---|
| A command run from its record (`Session::run`), with the ids earlier commands created mapped to the ids they got; a session with unlimited history for a proposal; moving a session's revision forward; and `Accept` as a command | `crates/af-session` |
| The proposal, its checks, current or stale, Make again | `crates/af-review` (gains `af-session` as a dependency, as ARCHITECTURE's planned shape has it) |
| The open proposal held beside the case, every query and edit through it, the marks in the diagram's answer, the envelope's version 3 | `af-api` |
| `proposals` in `review`; `startProposal`, `openProposal`, `closeProposal`, `acceptProposal`, `rejectProposal`, `remakeProposal`, `removeProposal` | `af-api`, both shells, the TypeScript bindings |
| The banner, the marks, Propose a change…, the Review tab's proposals, the accept and reject dialogs | `ui/` |

## The goals

- [x] **G1.** `af-session` and `af-review` (PP1, PP2, PP5 to PP7): every
      command run again from its record gives the same document and the
      same new ids on an equal document, and on a case that added an element
      since, the proposal's later commands reach the elements it made, not
      the case's; `Accept` as one undo step and its undo; the proposal with each refusal tested (each code made to fire
      and made not to); current and stale from the case, including undo
      making it current again; Make again applying and refused.
- [x] **G2.** The core and the shells (PP3, PP4, PP8, PP11): the open
      proposal answering every query, edits and Undo going into it, one
      revision counter, what it adds, changes and removes (`proposing`),
      accept, reject, remove, Make again, findings refused while a proposal
      is open, the envelope's version 3 read and written, the wasm and
      desktop calls, the bindings.
- [x] **G3.** Making and deciding a proposal (PP5, PP8 to PP10): the
      banner, the marks on the canvas, Propose a change… from a finding,
      a node and the Review tab, the accept dialog resolving the finding, the
      reject note, Undo inside a proposal; browser tests in both languages.
- [ ] **G4.** Listing and keeping proposals (PP6, PP7, PP9, PP11): the
      Review tab's proposals and their detail, a finding's proposals,
      Element Properties' proposals, Make again, the closing question
      counting proposals in both shells, a recovery copy restored with its
      proposals; browser tests, and the desktop driven as an e2e run where
      the session allows.
