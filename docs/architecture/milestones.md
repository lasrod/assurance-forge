# Milestones: what was built, and what is planned

## What is built

Milestone 1, step 1 ([the diagram](../roadmap/milestone-1-diagram.md)): a
viewer. A SACM 2.3 file opens in the desktop or the web application and is
drawn as a GSN diagram in a workspace with a Case Explorer, an Argument
Navigator, Element Properties and a Problems panel. Milestone 1, step 2
([the problem list](../roadmap/milestone-1-problems.md)): the Problems panel
lists what libSACM reported reading the file, what its validation finds, where
the argument breaks GSN's rules (cycles, connections GSN does not permit, a
Strategy out of place or with no Goal, shared identifiers, a stale undeveloped
mark) and what the diagram does not draw. It follows every edit, the status
bar counts it, and choosing a problem shows its element. Milestone 2,
step 1 ([adding elements](../roadmap/milestone-2-add-elements.md)): an
element is added from a right-click menu, and Edit ▸ Undo and Redo take it
back and bring it again. A node's identifier, name and description are
changed in Element Properties, each change one undo step. A node is removed
from the same menu or with Delete, with what is under it after the user has
seen the list. Milestone 2, step 2 ([saving](../roadmap/milestone-2-save.md)):
File ▸ Save writes the case back to its file in the desktop application, and
downloads it in the browser; Save As… writes it to a file the user names. A
save is written only once the core has read the bytes back as the document.
The title and the status bar say when changes are not saved, and Close, Open
and closing the window ask before losing them. Milestone 2, step 3
([the recovery copy](../roadmap/milestone-2-recovery.md)): while changes
are not saved, a copy of the case is kept about a second behind, in the
working folder beside the file (`<file name>.af/`) or in the browser's
IndexedDB. A crash leaves it, and opening the file again offers it back as
one change that undo takes back. Milestone 2, step 4
([moving an element](../roadmap/milestone-2-move.md)), its first part: an
element is moved, with what is under it, under another Goal or Strategy or
to the top level, by dragging it there or from **Move…** in its menu. The
canvas shows where it may go, and a drop or a click on a place, or the
place's own menu, moves it there. Milestone 2, step 5
([the undeveloped mark, and a repair](../roadmap/milestone-2-mark-and-repair.md)):
a Goal is marked undeveloped, and the mark cleared, in Element Properties and
from its menu; a line's declaration (assumed, axiomatic, needing support),
which the diagram does not draw, is shown in the line's Element Properties
and cleared there, and a change refused for it names the line (#940); and the problem of an Assumption, Justification or Context
joined by a support line offers its repair, which joins it as context.
Milestone 2, step 8 ([defect repair](../roadmap/milestone-2-repair.md)):
a support or context line is removed from its menu, or with Delete once
selected, and the nodes at its ends stay as the kinds they were; and each GSN
problem but a Strategy with no Goal offers its repairs: a cycle each of its
lines, a line GSN does not allow its removal, a stale undeveloped mark its
clearing, a shared identifier the renumbering of every node but the first,
and a Strategy at an end of a relationship its making that relationship's
reasoning. A `Resource` nothing cites (AF-REG-003) offers its removal, with
what it holds (W52), and so does an `Artifact` (AF-REG-005, W103). A new case ([below](new-case.md)) starts from File ▸ New Case or
the welcome page: one top-level Goal, G1, to build under, with no file until
it is saved.

## What is next

Milestone 2's nine steps are built: defect repair
([its plan](../roadmap/milestone-2-repair.md)) and then a second parent
([above](second-parent.md)) the last of them. What the
release plan still names for it, content in several languages, waits on two
decisions recorded in issue #523: where a name's other languages go, which
SACM 2.3 holds in one, and where the setting of a case's languages lives.

Milestone 3, registers and guidance ([its plan](../roadmap/milestone-3.md)),
started with terminology: the case's glossary, and the terms a node's text
uses. The evidence register ([its plan](../roadmap/milestone-3-evidence.md))
is read by `af-registers` and listed in the Evidence tab on DATUM's table; a
Solution's location is given, changed and cleared in Element Properties, and so
are the version and the date of the `Artifact` it cites (W53). The CSE
register ([its plan](../roadmap/milestone-3-cse.md)), each pairing of evidence
with a claim, is read by `af-registers` and listed, read-only, in the Claims and
evidence tab, which a user turns on from the View menu. The SCCG catalogue is
SCCG 0.11.0 ([its plan](../roadmap/milestone-3-sccg.md)).

Milestone 4, review ([its plan](../roadmap/review-and-agents.md)), is
built: findings ([above](review-findings.md)), proposals
([above](review-proposals.md)), review packets ([above](review-packets.md)) and
review reports ([above](review-reports.md)). Agents over MCP (milestone 5) are
being built: af-mcp on a file ([above](agents-on-a-file.md)) and the
desktop link ([above](agents-on-the-desktop.md)) are built, each tried
with Claude Code; so are the web link ([above](web-link.md)) and
distribution ([above](distribution.md)): the setup of each client in the MCP
dialog, and the Claude Code plugin with the review skill and the Claude
Desktop bundle, made as files and tried with Claude Code. A live review with
the plugin, step 5 of the
[plan for review and agents](../roadmap/review-and-agents.md), is next.
Nothing else in the planned shape below is started.

What of GSN v3 is built, and what is not, is listed construct by construct in
the [coverage inventory](../roadmap/gsn-coverage.md), with the plan that
covers each and an order of work. Three plans cover the notation still to come:
[patterns](../roadmap/pattern-multiplicity.md) (decided),
[pattern templates](../roadmap/pattern-templates.md): patterns as files of
their own, a library of them, and their use in a case (decided, issue
#709), and
[modules, away elements first](../roadmap/modular-extension.md) (decided,
issue #691).

How the interface stays responsive as a case grows is planned in
[responsiveness on large cases](../roadmap/responsiveness.md) (decided,
issue #701): what is measured and what is only read from the code, a
benchmark and budgets first, then the core off the page's main thread, with
the user's commands ahead of the checks that follow them.

How a case's diagram is exported is planned in
[diagram export](../roadmap/diagram-export.md) (decided, issue
#564): an SVG drawn from the render model with GSN's off-diagram
decorator where the user splits it, then an interactive diagram for
documentation sites, as one HTML file or as a script and a data file. The
SVG of the diagram shown or of every module (X1) is built: `af-layout`
draws the render model as an SVG tree, `af-export` embeds the faces subset
to what it draws, and the shells write the bytes where the user chooses. In
the browser the embedding is a module of its own, `af-export-wasm`, fetched
on the first export, so the application starts without it. The split (X2)
is built: the user picks the goals and strategies to split at in the
dialog, on a picture of the diagram or in a list, and names each part;
`af-export` makes the fragments and `af-layout` lays out each with the
off-diagram decorator. The cuts are kept per user and case in the page's
storage, as the panel layout is, never in the file. The interactive page
(X3) and what its readers can see (X4) are built: one HTML file with the
viewer, its data and its faces, under its own policy, and in it, as the
dialog chooses, descriptions, the glossary, every module as a view and the
SACM details. The website kit (X5) is built: the viewer as an
`<af-diagram>` element with its data, style and faces as files a
documentation site serves. The website's files (X6) are built: a command
makes the example cases' kits into `docs/af/` from IBM's own Plex, checked by
hash, without DATUM, and CI fails while what is committed is not what it
makes. Evidence locations, problems and review findings (X7) are built: each
offered in the dialog, off by default; a location a link only for a web or
mail address, a problem in the app's own words and an open finding with its
guidelines, never a reviewer's or an agent's name.

How a case is challenged once it is written is planned in
[the challenge round](../roadmap/challenge-round.md) (decided, issue
#775; built after the GSN work and the other planned tasks): a round the user asks for as they
ask for a review, in which their agent files each doubt as a finding that
says its kind; each finding fixed, refuted with a reason, or recorded in
the case as a counter goal; and the findings exported as Markdown and CSV.
Its core (G1) is built: a request's kind, a finding's kind of doubt, the
mark of a node challenged with nothing found, the three ways a challenge
ends with their checks, a challenge recorded as a counter goal in one undo
step, and the report's version 10 and the recovery copy's version 13. What
an agent is told and may do (G2) is built (MF21): the setting held by the
core with its two refusals, the tools' kinds of doubt and endings, and the
method as prompts and as the plugin's challenge skill. The interface (G3)
is built: Ask an agent to challenge…, its strip, the Challenges filter
with its groups, the three endings with a counter goal recorded as one
edit, a person's kind of doubt, and the setting's control. The export (G4)
is built: Export Findings… as Markdown and CSV, of what the Review tab
lists.

How an agent's work reaches the files on disk is
[saving what an agent's work changed](agent-save.md) (decided,
issue #1045): four options, each its own step, in the desktop and the web
application: the save state told to the agent in `status` and
`review_changes` (built, MF24); one Save for the case and its review
(built, RR11); an agent's save
over MCP that the user allows per session (built, DL21); and a setting, off by default,
that saves on accept (built, RR12). In the browser, Save hands over two downloads, an
agent's save is refused (AF-MCP-035), and save on accept is not offered
until the browser has a save that writes a file in place.

Requirements editing places on the parts already built:

- A small edit keeps the order of unrelated branches, does not move context to
  the other side of its node, and keeps the user's view where it was.
- Presentation hints (a branch's order, a side, a collapsed branch) are kept
  apart from the argument's content, never written into its SACM text.
- The frontend drops any answer older than what it shows: by revision for
  a new document state, and by layout generation for a new layout of the
  same revision (`ui/src/review/freshness.ts`). An edit's answers go through the
  same rule, and a relayout answered during an edit is read again after it.

## The planned shape

This is the target, most of it not built. It is here so new code goes in the
right place, not as a description of what exists.

```mermaid
flowchart TD
    ui[ui: React frontend] --> api
    desktop[af-desktop] --> api[af-api]
    wasm[af-wasm] --> api
    xwasm[af-export-wasm] --> export[af-export]
    api --> export
    export --> layout
    mcp[af-mcp] --> agent[af-agent]
    mcp --> api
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
| `af-mcp` | Built on a file ([above](agents-on-a-file.md)), with the link to the open desktop application (step 2) and to the web application (step 3, [above](web-link.md)), and carried by a Claude Code plugin and a Claude Desktop bundle (step 4, [above](distribution.md)); shipped inside the desktop packages once they are built |

Planned additions to built crates: the change stream and the storage trait in
`af-session`. The diagram export's split, interactive page and website files
(X2 to X7) are built: see the `af-layout`, `af-export` and `ui/website/` rows
above.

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
([plan](../roadmap/review-and-agents.md), RA6); nothing of a review is
written into the SACM file or a side folder. The recovery copy is the one
working state kept outside the file.
