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
reasoning. A `Resource` nothing cites (AF-REG-003) offers its removal, with
what it holds (W52). A new case ([below](#a-new-case)) starts from File ▸ New Case or
the welcome page: one top-level Goal, G1, to build under, with no file until
it is saved.

```mermaid
flowchart LR
    subgraph frontend["ui/ (React, DATUM, Canvas2D): the same code in both shells"]
        app[App: workspace and panels] --> view[useViewport<br/>view and selection]
        app --> doc[useDocument<br/>answers from the core]
        view --> canvas[DiagramCanvas<br/>draw.ts]
        doc --> core[Core.ts<br/>one interface]
    end
    core -->|browser: postMessage| wasm[af-wasm<br/>in a Web Worker]
    core -->|desktop| desktop[af-desktop<br/>Tauri commands]
    client([the user's agent]) -->|MCP, stdio| mcp[af-mcp<br/>a case on a file]
    wasm --> api[af-api<br/>Core: revision, queries, commands]
    desktop --> api
    mcp --> api
    mcp --> agent[af-agent<br/>tools, schemas, codes]
    api --> agent
    desktop --> files[af-files<br/>written whole]
    mcp --> files
    mcp -.->|"pipe or socket, token (step 2)"| link[af-link<br/>the link to the application]
    desktop -.-> link
    api --> session[af-session<br/>document, revisions, undo]
    session --> gsn
    session --> terms
    session --> registers
    api --> layout[af-layout<br/>text, placement, lines, render model, SVG tree]
    api --> export[af-export<br/>SVG file, interactive page, font subsets, zip]
    export --> layout
    wasm -.->|first export| xwasm[af-export-wasm<br/>packs the faces, loaded on the first export]
    xwasm --> export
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
    review[af-review<br/>findings, proposals] --> sccg
    review --> session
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
and does no I/O. The shells read files and fonts and hand in bytes. af-mcp is
a shell too: the agent's, with no interface.

### Crates and folders

| Crate or folder | Owns | Built |
|---|---|---|
| `sacm` | The SACM model, XMI, validation, edits. External: [libSACM](https://github.com/lasrod/libSACM), from crates.io | external |
| `af-gsn` | The GSN view of a document: nodes, edges in GSN direction, and a code for each thing it could not draw; the GSN commands, as SACM operations; the well-formedness checks, each with the GSN v3 requirement it enforces. The reading and writing rules are in `docs/standards/sacm-gsn-mapping.md` | the view, with challenges of elements and of relationships, and the view of one argument package with the nodes of other packages its lines reach (`of_package`); assurance claim points on support and context lines, and the confidence Claims they show as their description (E11, R17); the commands that add an element, with what may be added where and a code for why not; the command that sets a node's identifier, name or statement; the command that removes a node and what is under it, and what it would remove; the command that moves a node with what is under it, and where it may go; the command that gives a node another parent, which GSN v3 allows (§1:2.2.2), and where it may be connected (`connect_node`, W47 to W50); the command that sets a Goal's undeveloped mark; the uninstantiated mark of any node, drawn (R13) and set and cleared (`set_uninstantiated`, W54); multiplicity and optionality read from the element at a line's lower end, a ball on the one `SupportedBy` or `InContextOf` line that reaches it, with a solid ball's label from the implementation constraint the element's label tag names, and AF-VIEW-016 to 018 for what is not drawn (R18; pattern plan, G2); the commands that set a line's ball, which marks the node below uninstantiated in the same step, and a solid ball's label as an implementation constraint of that node (`set_ball`, `TextField::MultiplicityLabel`, W55, W56), with a node under several parents given no ball and a node with a ball no second parent (AF-EDIT-053 to 057; pattern plan, G3); the command that challenges a node or a line with a counter goal or counter evidence, and the one that moves a challenge onto another node or line; the command that adds an assurance claim point to a line, with a description or a confidence argument in a new package, the one that links one to the top goal of another package, and the one that removes one, with or without its confidence argument, and what it would remove; removing one line, the nodes at its ends staying, and what it would take (`remove_line`); the repair of a context element joined by a support line, renumbering nodes that share an identifier (`renumber`), making a Strategy at an end its relationship's reasoning (`fold_strategy`), and which repairs each GSN problem has (`repairs`); a term of the glossary as context, drawn with the term's name and definition while it has none of its own (T4), and the command that adds one (`add_term_context`, W44); sixteen well-formedness checks (`wellformed`), the Pattern Extension's three and the Modular Extension's three among them: pattern notation as information, a ball on a node that is not uninstantiated and a label on a hollow ball as warnings, the first two repaired in a pattern file by marking the node (W54) and by setting the hollow ball again (W55) (AF-GSN-011 to 013; pattern plan, G4); a pattern file, one whose roots are all abstract case packages, with its name, identifier and version (`pattern`, R24), and the document of a new pattern (`new_pattern`, W64); in a case, the uninstantiated mark, a ball and a label refused (AF-EDIT-069) and only removed, AF-GSN-011 raised only in a case, and AF-GSN-012 and 013 repaired in a case by removing the ball and the label alone (`Repair::RemoveBall`, `Repair::ClearLabel`, W65; pattern templates plan, T1); a line removed, or its node moved to the top level, taking the ball on it and its label (W37, W21, W55; G4); the document of a new case (`new_case`, W51); a module added beside another, renamed, and removed when it holds nothing and nothing refers to or into it, with why not (`add_module`, `rename_module`, `remove_module`, `module_removal`, W57 to W59, AF-EDIT-058 to 063; modular plan, M2); an away goal, assumption or justification added under a node, citing an element of another module, joined by support or as context, with the modules and elements it may cite (`add_away`, `away_choices`, W60), nothing under it (W61), its texts and mark refused (W62), and what it cites not removed, naming it (`removal_citers`, W63; AF-EDIT-064 to 068; modular plan, M3); an away solution under a Goal joined as evidence, and an away context joined as context, each an `ArtifactReference` citing one of another module (W66; modular plan, M4); away goals, assumptions and justifications (modular plan, M1; R12, R19 to R23), and away solutions and contexts (M4; R25): a citation in another module drawn with the cited element's identifier, texts and undeveloped mark and its module's identifier (`Node.away`, `module_identifier`, MX5), directly or through an interface citation, and every other citation neutral with why (AF-VIEW-004, 019 to 021); an away element not counted by AF-GSN-009, and an away goal as context not AF-GSN-005; a module or contract reference, an `ArtifactReference` naming one argument package or binding (`NodeKind::ModuleReference`, `ContractReference`, `Node.reference`, R27, R28; modular plan, M8), its identifier the module's, a contract reference opening its contract module, with AF-VIEW-022 for one R15 keeps out (`Reference.opens`), a module reference added in support or as context (`add_module_reference`, `reference_choice`, W68) and nothing joined under one (W69), with AF-GSN-017 to 019; a goal to be supported by contract (modular plan, M9, MX18): declared `needsSupport` and tagged (`Node.supported_by_contract`, R29, AF-VIEW-023 for a tag that marks nothing), `Node::needs_support` for what reads it as undeveloped, the mark set and cleared, replacing the undeveloped mark, with why not (`set_supported_by_contract`, `supported_by_contract_change`, W70, AF-EDIT-077, 078), support refused under it, and a marked goal supported in its module an error (AF-GSN-020, GSN3-MOD-013); a contract module (contracts plan, K1, CA5 to CA7): an `ArgumentPackageBinding` read as a module of its own (`view::is_contract_module`, `contract_module_of`, `Node.contract`, R30), its away elements citing through the participants' interfaces and its lines allowed, an away goal there not repeating the contract mark (R31), and what it may not hold reported: a module or contract reference (AF-GSN-021), the contract mark (AF-GSN-022), the public decorator (AF-GSN-023) and an away element citing what no participant publishes (AF-GSN-024, in place of AF-GSN-016); a line from an away element outside a contract module an error repaired by removing it, under its kind's requirement, an away goal citing an undeveloped goal not also AF-GSN-010 (AF-GSN-014, §1:4.3.2), and an away element's own identifier, name or statement that differs from the cited element's a warning (AF-GSN-015, Table 1:4-1, `differing_texts`; modular plan, M5); the public decorator (modular plan, M7): what an interface of a module publishes, read through further interface citations (`interfaces`, `Node.public`, R26), set by citing it in the module's one interface, made when it has none, and cleared by removing those citations, with why not (`set_public`, `public_change`, `public_citers`, W67, AF-EDIT-070 to 072), the away elements the first mark of a module with no interface narrows, asked about first (`public_narrowing`), and the interface the editor made removed with the last mark (`public_widening`, MX16), taken with the element when it is removed (W18); with an interface, only what it publishes offered and cited (W60, W66, AF-EDIT-073), and an away element citing anything else a warning (AF-GSN-016, §2:9.6.7, `unpublished_module`) |
| `af-terms` | The case's terminology: how a SACM text reads in the interface language, a value that names a term read as the term (T3, L8); the glossary of every terminology package; where a text uses a term, by the matching rules of the terminology plan (L1 to L4); adding, changing and removing terms and categories, and what refers to one (W40 to W43, L9); the glossary's problems (AF-GLOS-001 to 003). `af-gsn` reads and writes statements through it | the glossary, the texts and the matching (milestone 3, step 1, G1); editing terms and categories (G2); reading one term (`term`), for the glossary and a term context (G5); its problems (`problems`, step 4, G1) |
| `af-problems` | The problem list: what libSACM reported reading the file, what its validation finds, the GSN checks, with the Pattern Extension's as information and warnings (pattern plan, G4), what the view does not draw, and the problems of the evidence register, the glossary and, while the user has its tab on, the CSE register, and SCCG's pre-checks' candidates, as one list in order of severity and source; and the review's open findings (`with_review`), which come from the session's review, not the file | yes, the registers' and the glossary's (milestone 3, step 4, G1); the review's (milestone 4, step 1, FI10) |
| `af-registers` | The case's registers: the evidence, each node the view draws as a Solution, with what it supports and challenges, what it cites and where it is (V1 to V4 of the mapping record; EV1 to EV6 and EV8 of the evidence plan); and its location given, changed and cleared, as SACM operations (W45, W46); a `Resource` nothing cites removed with what it holds, refused while anything refers to it (W52, AF-EVID-006, 007); the version and the date of the `Artifact` it cites given, changed and cleared, an `Artifact` made for it when it cites none (W53, AF-EVID-008, 009); and the claims and evidence, each pairing of a piece of evidence with a claim it supports or challenges, with the relationship that carries it and its ACPs (V5 to V8; CS1 to CS4 of the CSE plan); and their problems (AF-REG-001 to 004). An away solution is no evidence of its own: the CSE register pairs the evidence it cites with its module's claim through its line, marked as away, and the evidence register lists what it supports and challenges through away solutions (V2), so such evidence is not AF-REG-001, and AF-REG-004 is not reported at an away goal (V32; modular plan MX20, M5) or at a goal to be supported by contract (M9). It reads the view and the document | the evidence register's rows (milestone 3, step 2, G1); a location given, changed and cleared, with its refusals (`edit`, G3); a `Resource` nothing cites removed (`remove_resource`, W52, issue #674); an `Artifact`'s version and date (`set_artifact`, W53, issue #671); the CSE register's pairings (`cse`, step 3, G1); their problems (`problems`, step 4, G1) |
| `af-sccg` | The Safety Case Core Guidelines catalogue, SCCG 0.11.0 built in from the submodule `external/safety-case-core-guidelines` at its tag and checked as the contract requires; the SCCG role of a node of the view and the one review profile it chooses (V10 to V14 of the mapping record; SG1 to SG3 of the catalogue plan). The catalogue reaches the interface through `Core::guidelines` | the catalogue, its checks and the roles (milestone 3, step 5, G1); each node's role and profile in `element` (G3); SCCG's five pre-checks, as candidates (`prechecks`, V15 to V19, G4), EV.1's evidence trace following an away goal to the goal it cites (V16; modular plan M5), and leaving out a goal to be supported by contract as an undeveloped one (M9); the data packages whole, their fields and meanings, the availability states and the profiles' `when_absent`, each checked, and what evidence cites (`cited`) for a review packet (milestone 4, step 3, PK2) |
| `af-review` | Review findings (milestone 4, step 1): a finding cites guidelines of one node's SCCG profile, from one pass where the profile has passes, and is checked when filed or edited, each refusal a code (AF-REVIEW-001 to 009); open or resolved; current, stale or orphaned, worked out from the case as it is. And proposals (milestone 4, step 2): the interface's own commands with the ids each created, made against a state of the case, opened as a session over a copy of it with the commands made again, accepted as one command of the case or rejected, current or stale against the case as it is, made again, each refusal a code (AF-REVIEW-012 to 018); nothing else in the review changes while one is open. A proposal is also filed whole from its commands, by an agent (`Review::propose`, milestone 5, step 2, DL9): run on a copy, never opened, a refused command naming its place (AF-REVIEW-028), and an element named that is neither in the case nor given by an earlier command's `created` refused (029). And review packets (milestone 4, step 3): what SCCG says a reviewer of one node is given, built the same way every time, each data package under the catalogue's names in the state its rule gives (V20 to V31 of the mapping record), several parents or strategies not implemented (AF-REVIEW-019), a package with no carrier (020), a node with no packet (021); a pass of a node marked as having found nothing, taken away by any finding open in it (022, 023, 027); the checks of a finding filed from a packet (024 to 026). It holds no document but a proposal's copy, and keeps no clock: times are given. A review report (step 4, RR1 to RR10 in "Review reports" below) is one JSON file of its own shape, written whole and read strictly (AF-REPORT-001 to 007, RR1 to RR3); a proposal in it records the digest of the case it was made against, SHA-256 of its strict XMI, and is current only on that case (RR4) | the finding, filing and editing with their checks, resolve, reopen, still applies, remove, and a finding's state (FI1 to FI4); held by `af-api` beside the open document, kept in the recovery copy (FI6, FI12); proposals: started, recorded, closed, opened, accepted, rejected, removed, made again, current or stale, kept in a review read back (step 2, PP1 to PP7); the packet, the marks and their states, the checks of a finding filed from a packet (step 3, PK1 to PK5, PK7, PK9); the review report written and read strictly, its format and every command's shape held by fixtures, a proposal checked against the case by the digest of the one it was made on (`report`, step 4, RR1 to RR5); the client that filed a finding, mark or proposal, and the report's version 2 (milestone 5, step 1, MF8); a proposal filed whole from an agent's commands, a new element named only by a `created` an earlier command gave (`made`, `propose`, step 2, DL9, AF-REVIEW-028, 029); every open proposal made again after a change of the case, current with the ids it now gives and the elements renamed since it was filed, or stale with why: a conflict, a command whose reach grew, or one refused (`rebase`, AU2, AU3, AF-REVIEW-030, 031), kept in the recovery copy; a proposal built on another (`after`, AU4): made on what that one leaves, current while it is, made again after it with its new ids, accepted after it or with it as a chain in one undo step (`accept_chain`, AF-REVIEW-032), stale with it (AF-REVIEW-033) or after the user edits it (AF-REVIEW-034), and kept in the report (version 3); an agent's commands made on an earlier state of the case made against it now by the rebase's rule, built on another or not, or why not (`made_since`, AU6); the user's review requests (`request`, DL16): asked, the active one replaced by the next, withdrawn or dismissed, one active at most, ids never given twice (AF-REVIEW-035 to 037), kept in the report (version 4) and the recovery copy; an away element in a packet's lists typed as the element it repeats and marked `away` with it and its module, the evidence path going on from the goal an away goal cites (V27), and an away element's AF-REVIEW-021 naming the element to review (modular plan, M6) |
| `af-layout` | Text measurement (`rustybuzz`, `unicode-linebreak`), node sizing, placement, the line of every relationship, the render model, and the checks of its geometry (`check`) | support in rows below, a node with several parents below the lowest of them; the undeveloped diamond and the uninstantiated triangle at a node's bottom centre, overlaid where both apply, a line from there starting at the mark's lower edge; a ball of multiplicity (solid) or optionality (hollow) on a line just before its arrowhead, on the line's straight end, a solid ball's label beside a line that runs down and above or below one that runs across, a lane or a row widened to hold it, on the other side when the first would cover a node or an assurance claim point, and the check that no ball or label is drawn over a node or an assurance claim point (E13); separate trees side by side in shelves about a screen's proportions wide, context in a lane on either side of its node, a challenge beside the node or the relationship it challenges; an assurance claim point halfway along its line, labelled beside a line that runs down and above one that runs across; a relationship that placed no node (a second parent, the line that closes a cycle, a context of two nodes) routed around every node, each step of its search reading only the lines drawn and the nodes' columns near it (H6 of the responsiveness plan), and context lines into one node entering its side apart (SP10); the outline the Argument Navigator shows, with a node again as a reference under each other parent (SP8); where a statement uses a term, one mark on each line the use is on (`term_marks`), which the canvas and the SVG export underline; a module or contract reference (modular plan, M8, MX17): a rectangle with a tab adjoining it at the top left, and for a contract another at the bottom right (`Shape::tabs`), held by the check (`tabs_misplaced`), the module a module reference opens, or the contract module a contract reference opens (`opens_module`, K1); the to-be-supported-by-contract decorator (M9, R29), a miniature contract module symbol attached centrally below a goal in place of the undeveloped diamond, the triangle over it when uninstantiated, held by the check (`ContractMisplaced`); an away element (modular plan, M1, MX14): its module in a compartment below a line, with the shaded module symbol, an away assumption or justification a shallow arch on a body above it with its letter at the top right, an away solution a semi-circle on a body and an away context a rectangle with its top corners rounded (M4), as Table 1:4-1 draws them, and the check that the texts stay on their side of the line and the symbol in the compartment; the render model drawn as an SVG tree, as the canvas draws it, with its title, description, each node a group with a stable id and a title of its own, and each colour a class whose rule is a custom property with its light or dark value (`svg`, X1 of the [diagram export plan](docs/roadmap/diagram-export.md), DX1, DX2, DX4, DX5); the characters each face draws, with the ligatures and kerning shaping made of them (`Engine::text_use`); the public decorator (M7, R26), a miniature module symbol at a node's top right, inside a Goal or a Context with the text below it and just outside an ellipse or a circle, and the check that it is clear of the text, wholly inside or wholly outside the shape (`PublicOverlap`); GSN's off-diagram decorator in a split export's fragment (`Engine::layout_split`, X2, DX9), a shaded triangle a third of the bottom edge wide at its right pointing down, or of the top edge at its left pointing up, with the other fragment's name beyond its tip, in the node's bounds so the layout keeps the rest clear of it, and the check that it is over no other node and under no line (`off_diagram_overlaps`); the canvas never asks for it |
| `af-export` | The diagram as a file to give away ([diagram export plan](docs/roadmap/diagram-export.md)): the SVG of `af-layout`'s tree with the measured faces subset to the characters drawn, renamed and embedded as WOFF2 with their licence (DX3), and several files as one `.zip` (DX17); the split of a diagram at the goals and strategies the user picks into fragments, a file each (`split`, X2, DX7 to DX10); the interactive page, one HTML file with the viewer the interface built, the faces and the drawing as data, with what readers can see as the dialog chose (`page`, X3, X4, DX11, DX14, DX22). Pure; its own TrueType subsetter, WOFF2 writer (Brotli, the `brotli` crate) and ZIP writer, with no clock: a file holds no date. They are its `pack` feature: drawn, a file is `Unpacked` (its text, and what each face draws), which `pack` completes. `af-api` only draws (`Core::export_svg`); the desktop packs once the core is let go, and the browser in `af-export-wasm` | the SVG file, the subsets, WOFF2 and the stored `.zip` (X1); the split (X2): each fragment its cut node and what the diagram's tree holds under it down to the next cut, a context with its node and a challenge with what it challenges, a node with a second parent in another fragment drawn whole under its first and repeated under the other, each node drawn whole in exactly one fragment and repeated with the decorator where the argument continues, checked on every fixture cut at every node it may be cut at; every gallery fixture written and read back, every node, line and text present, no script, event attribute or external reference, each embedded face read back and measuring every line as the layout did, light and dark; the gallery writes through it; the interactive page (X3): its data, `{"format": "af-diagram", "version": 1, …}`, the drawing of X1 as an SVG tree, each node's details and the outline, checked against its schema (`docs/reference/af-diagram-1.schema.json`) on the fixtures, its block escaped as DX14 says so a case's `</script>`, `<!--`, `&` or U+2028 neither ends nor changes it, its policy naming the SHA-256 of its one script and one style and nothing but `data:` fonts and images, and a viewer that could end its own element refused (AF-EXPORT-011); what readers can see (X4): each option in the data only when chosen, the glossary's terms the views use and where each statement uses them, the SACM class and declaration, every argument package a view of its own with what opens it, the faces holding every view's characters, checked against the schema on every fixture, and a term's or a description's `</script>` or `<!--` escaped as the rest |
| `af-session` | The open document, a revision per command, a change record of each, undo and redo as whole-document snapshots (sharing what did not change, since libSACM 0.5.1), and which state of the document was saved | yes, and a restore from a recovery copy as one command; a command run again from its record, a list of them made again on another document with the ids it created given to what names them, a history that keeps every command for a proposal, and a proposal accepted as one command (milestone 4, step 2, PP1, PP5, PP7); a list made again with what each command did (`replayed_each`, AU2), and given another list's ids now (`replayed_given`, AU4); the document of each state the history holds, and the revision it was opened at (`document_at`, `opened`, AU6); storage no |
| `af-agent` | What an external agent may ask of Assurance Forge and is answered (milestone 5, step 1, MF1 to MF16, [below](#agents-over-mcp-on-a-file)): each MCP tool's request and answer as types with JSON schemas, the tool list, the server's instructions, resources, prompts, page limits and cursors, the `AF-MCP-*` codes, the fields of a guideline in an agent's packet (MF14), and what each code an agent can meet means, in English (`meanings`, MF15). Pure; answered by `af-api` (`Core::answer`) | the tools' types and schemas, the list held by a test with the read tools marked read-only, limits and cursors (milestone 5, step 1, MF5, MF6); a call read strictly, naming the argument wrong (`call`, MF9); the resources by id and the prompts' arguments (`prompt`, MF11); a packet's guidelines cut to what a reviewer cites by (MF14); in `element`, the ids of the `Resource`s and `Artifact`s a Solution cites, with their locations, versions and dates, to name in `setEvidenceLocation` and `setEvidenceArtifact` (W53); a meaning for every code an agent can meet, held by tests that read the sources and libSACM's and SCCG's catalogues (`meanings`, MF15); `propose`, its commands' schema generated from the editor's `Command` (step 2, DL9); what the user lets each client do, per session and per client, asked once and refused until the case opens again, with each client's last requests, and `outcome` (`grants`, DL6, DL7, DL10, DL14); `review_request`, the user's active review request and the node selected, read from what the application holds and refused on a file, called without an id when the user asks to review their request, and a request named that is not the active one refused (AF-MCP-017, AF-MCP-018, DL16, DL17); in `review`, each proposal's `created` as it is now, the elements renamed since it was filed, and why it is stale (AU2, AU3); `propose` with `after`, an open proposal to build on, and each proposal's `after` in `review` (AU4); why a `propose` from an earlier state is not made against the case now, the third argument of AF-MCP-006 (`since`, AU6); `case_overview` saying a file is a pattern, with its identifier and version (`Overview.pattern`; pattern templates plan, TP18 a); an away element in `element` and `argument_tree` as `away` (`cites`, `module`, `module_name`) and counted by kind in `case_overview`, what a module or contract reference names as `names` (`id`, `name`; M8), the module and away commands in `propose`, `setSupportedByContract` there and `supported_by_contract` in `element` and `argument_tree` (modular plan M9), the contract module a node is in as `contract_module` in `element` and `argument_tree`, and what a contract module is in their descriptions and `case_overview`'s (contracts plan K1, CA15), and the meanings of the refusals of an add, a move and a connection, which an away element meets too (modular plan MX19, M6) |
| `af-api` | The frontend contract: `Core` holds the session, the revision and the derived views, answers queries and runs commands. TypeScript types generated into `crates/af-api/bindings/api.ts` | open, close, a new case (`new_case`, NC1), a new pattern (`new_pattern`, W64), whether the file open is a pattern, with its name, identifier and version (`OpenResult::Opened.pattern`, R24), diagram, the argument package or contract module it is of (`show_package`; K1), element, relationship, outline, packages, with why an argument package cannot be removed (`Package.removal_refusal`), a module added, renamed and removed (`add_module`, `rename_module`, `remove_module`, W57 to W59; modular plan, M2), an away element's choices and add (`away_choices`, `add_away`, W60), a module reference's (`AwayChoices.reference`, `add_module_reference`, W68; M8) and an element's `reference`, an element's `away` and a removal's `cited_by` (W62, W63; M3), language, text sizes, fonts; the add menu's choices, add, set a text, what a removal deletes, remove, where a node may be moved, move, where a node may be given another parent (`connect_targets`), connect (`connect_node`), the undeveloped mark, the to-be-supported-by-contract mark (`set_supported_by_contract`, W70; modular plan M9), the uninstantiated mark, the repair of a join, the challenge menu's choices, challenge, move a challenge onto a line, the balls a line may carry and the ball set (`multiplicity_choices`, `set_multiplicity`, W55), with a node's ball and label in `element`, the label set as a text (W56), the ACP choices of a line, with the goals it may link to, and of a node, add an ACP, link an ACP to a goal, what removing an ACP deletes, remove an ACP, what removing a line takes, remove a line, renumber a shared identifier, make a Strategy the reasoning, the glossary and where statements use its terms (`glossary`, `term_uses`, and the diagram's term marks), add a term as context, with a node's term contexts and a term context's term, and its SCCG role and profile, in `element`, the evidence register (`evidence`), a location of evidence given, changed and cleared (`set_evidence_location`), a `Resource` nothing cites removed, offered as the repair of its AF-REG-003 problem (`remove_resource`, W52), the version and the date of what a piece of evidence cites, in the evidence register's rows and set (`set_evidence_artifact`, W53), the CSE register (`cse`), the SCCG catalogue (`guidelines`), undo, redo, history with whether changes are not saved; write (the document as XMI, read back before it is given out), mark saved; the recovery copy (made, read, restored) and the base it carries; the problem list at the revision, with the read diagnostics kept from the open and each problem's repairs, and whether it holds the CSE register's problems (`set_cse_problems`); the review of the open case, not part of the file, with a revision of its own (`review`, `file_finding`, `edit_finding`, `resolve_finding`, `reopen_finding`, `confirm_finding`, `remove_finding`), its open findings in the problem list, and its findings in the recovery copy (version 2); proposals (milestone 4, step 2): started, opened, closed, accepted as one undo step, rejected, made again and removed, the one open shown in place of the case by every query and taking every edit while the case waits, what it adds, changes and removes (`proposing`), in the review with each change by command, the elements it names (an add its parent alone) and the words it writes (RT5), and in the recovery copy (version 3); review packets (milestone 4, step 3): a node's packet as the interface shows it and as JSON, in the interface language (`packet`), the passes marked as having found nothing in the review with their state (`mark_nothing_found`, `remove_mark`), and in the recovery copy (version 4); who accepted or rejected a proposal kept as `decidedBy` in the recovery copy (version 5), an earlier copy's second `by` read as it (PP11); review reports (milestone 4, step 4): the review's saved state (`History.review_modified`, RR8), which the recovery copy follows, the review written as a report and marked saved (`write_review`, `mark_review_saved`), and a report opened in place of the review, a proposal open closed first (`open_review`, RR6); the diagram shown or every module as SVG, with the page's words, refused while a proposal is shown or when text shapes beyond what a subset of its face carries (`export_svg`, X1 of the diagram export plan, AF-EXPORT-001 to 004 and 006); the diagram shown split at the nodes the page names, with the fragments' names it gives, `<case>-<n>.svg` in a `.zip`, refused at a node it cannot be cut at or of every module (X2, AF-EXPORT-009, 010), and the nodes it may be cut at with the files' stem, which the dialog offers (`export_split_offer`); the diagram shown as an interactive page, `<case>.html`, with the viewer and words the page hands in, refused as an SVG is (`export_page`, X3), with what readers can see: descriptions, the glossary, every module as a view and the SACM details (`PageReading`, X4); an agent's requests answered on the open case (`Core::answer`, milestone 5, step 1, MF1, MF5 to MF13); `propose` previewed and filed, and an agent's findings, marks and proposals filed against the case while the user has a proposal open, with the case's revision as its `state` (step 2, DL8, DL9; AU5); `review_request` answered from what the shell holds, each node with its kind and SCCG profile, a request named that is not the active one refused (AF-MCP-018); review requests asked, withdrawn and dismissed as changes to the review (`ask_review`, `withdraw_review_request`, `dismiss_review_request`), listed in `review` with the next id, kept in the report and the recovery copy (version 7), and the active one as the page hands it to the shell (`ReviewAsk`, DL16, DL17); every open proposal made again after each change of the case, with why one is stale and the elements renamed in `review` (AU2, AU3); proposals built on others, with the chain from each, those built on it, a chain accepted as one undo step and what those it is built on change shown as theirs (`accept_chain`, `Proposing.after`, AU4), and a recovery copy of version 6 holding them; `propose` from an earlier state of the same opening made against the case now, or refused with why (AU6); an away element's compartment, its dome and its rounded top in the render model (M1, M4); an open in its phases, reading the file, checking the case and laying out the diagram, each told to a watch the shell implements, which may cancel it between them and after the last (`open_watched`, `OpenWatch`, AF-OPEN-001 to 004; RS8, RS9 and P7 of the responsiveness plan), and the problem list made after the open, when first asked for (RS7) |
| `af-wasm` | The browser shell: `af-api` compiled to WebAssembly, answering in JSON. It runs in a Web Worker of its own (`ui/src/core/wasm.worker.ts`, RS3 and P5 of the responsiveness plan), with the recovery copy beside it (`wasmCalls.ts`); the page sends each call of `Core.ts` as a message and keeps the downloads, the recent files and the agents' stand-in (`wasmCore.ts`, `workerLink.ts`) | yes; the worker's calls start in the order the page made them; after a call that trapped (a panic), or a worker that failed outside a call or could not read one, every call waiting and after is refused with `core-poisoned`, the desktop's code (P4), none left to hang; an open's phases told to the page as each starts, and its Cancel by the worker stopped and another started, the open answered as cancelled and the calls after it sent to the new one (P7); the interactive page drawn (`exportPage`, X3) and packed by the export module as an SVG is |
| `af-export-wasm` | The browser's export module: `af_export::pack` compiled to WebAssembly on its own (DX3, decided by the user on 6 December 2026). The worker fetches it the first time someone exports, never before, and packs what `af-wasm` drew with the faces `af-wasm` was handed, so the faces' subsets, Brotli and the `.zip` (1.2 MB) stay out of the module the application starts with; its few lines of glue come with the worker, since a browser keeps a dynamic import that failed as failed. A fetch that failed is refused (AF-EXPORT-007) and tried again on the next export; a module that trapped is not called again (AF-EXPORT-008, reload) | yes; the bytes it makes from `af-wasm`'s JSON are the desktop's; the browser tests check it is not fetched before the first export, is on it, is not again, and is after a fetch that failed |
| `af-mcp` | The MCP server the user's agent launches (milestone 5, step 1): MCP 2026-07-28 and 2025-11-25 over stdio by `rmcp` (pinned), the folders the user allowed (`--allow`, a path resolved before it is checked, MF3), the case files in them, one case open read-only with the report beside it (MF4), every other tool answered by its own `Core`, the review saved beside the case whole and never over a report changed since it was read (MF7), the catalogue as resources and the review method as prompts (MF11), a log on stderr of tool names, codes and timings (MF12), and beside each code it sends, what it means (MF15); the client sent to the application by its `name`, which grants are kept by, with its `title` for people, and the schemas listed without integer formats (step 2, DL19, DL20). Its rust-version is `rmcp`'s, 1.88 | on a file (milestone 5, step 1, MF1 to MF16): a scripted client over stdio on both revisions, in CI on Linux and Windows; tried with Claude Code; the application found at each call over `af-link`, a read tried again and a change never sent twice, several refused, a review of a file not saved held there (step 2, DL3, DL4, DL11, DL13); tried with Claude Code against the desktop, a review filed live and its proposal accepted there (step 2); `review_request` refused on a file (AF-MCP-017, DL17); a case's text only in the fields that carry it, every tool listed called on marked samples on a file and over the link (MF10), an away element's module name among them (modular plan, M6) |
| `af-files` | A file written whole or not at all, for the shells with a file system (`write_whole`): the desktop and af-mcp; for a path checked just before, written and read at that path itself, never through a link (`replace_whole`, `read_here`: `O_NOFOLLOW` on Unix, the reparse point on Windows) | yes |
| `af-link` | The link between af-mcp and the open desktop application (milestone 5, step 2, DL1 to DL4): the instance record in a folder of the user's own, a named pipe for its owner and SYSTEM alone (Windows, `D:P(A;;GA;;;OW)(A;;GA;;;SY)`, the first of its name, remote clients rejected) or a socket in a folder of mode 700 (Unix), a 256-bit token compared in constant time, one JSON line per call and per reply, and `find`, which counts a record only when its endpoint answers with its instance and removes one nothing listens at. Through `interprocess` (pinned), so no unsafe code | the record, the server and the link, a wrong token or another instance refused, records left by a crash removed, several counted, the socket the user's alone on Linux and macOS (step 2, DL13) |
| `af-desktop` | The Tauri shell: files, the open and save dialogs, a new case with no path (NC3), `.sacm` first in the dialogs and as its file association (NC6), saving (whole or not at all, never over a file changed on disk), recent files as paths, the window's close held while changes are not saved, the recovery copy in the working folder beside the file, review reports saved, opened and offered beside the case, and the review's Markdown written (`<case>.review.json`, `.review.md`, RR7, RR9, RR10), the diagram exported as SVG or every module as a `.zip`, to where the user chooses (X1 of the diagram export plan), and as an interactive page (`export_page`, X3), the command line, `--smoke` for CI; the page's commands run off the main thread, on one thread of their own in the order they arrive, but `close_heard` (`off_main`, RS4 and P4 of the [responsiveness plan](docs/roadmap/responsiveness.md)); af-mcp's calls answered on its core under the page's lock, the case open read and never chosen by the agent (`link`, milestone 5, step 2, DL2, DL11), only once the user lets the client read it and file, the setting, the questions and the clients told to the page (`agents`, `set_agents`, `answer_agent`, DL5 to DL10); the user's review request and the node selected, as the page tells them (`tell_agents`, DL16), for `review_request` | yes; Windows checked in CI; the link's answers over a real pipe (step 2, DL13), with the grants (DL14), and the commands' thread and order through Tauri's mock runtime, and the window live during an 8 s edit, driven over WebView2's debugging port (P4); the release application driven with a real af-mcp and with Claude Code: the questions answered in its window, a finding arriving live and a proposal accepted ([tried with Claude Code](#agents-over-mcp-on-the-desktop)); `review_request` over a real pipe, once granted, a request replaced since refused, withdrawn, and dropped with the case (DL16, DL17); an open's phases sent to the page by the ticket it gave, and its Cancel run on the main thread, read by the open between its phases (`opening`, `cancel_open`, P7), checked through Tauri's mock runtime |
| `xtask` | Repository checks, run as `cargo xtask <task>` (the alias is in `.cargo/config.toml`): the [capability file](docs/reference/capabilities.md), `docs/capabilities.toml`, checked and made into `docs/capabilities.json`, which the website reads. Not part of the application; it reads the repository's files and builds nothing else | the capability file: its rows, the tests and pages they cite, and the JSON (issue #561) |
| `ui/` | React and DATUM. Draws the render model on a Canvas2D; owns selection, hover, pan, zoom and panels | open, draw, pan, zoom, fit, select nodes and relationships, the whole case or one argument package as the diagram from the Case Explorer, a node of another package marked with its name, which opens it, assurance claim points on their lines, added from a line's menu with a description or a confidence argument or linked from it to the top goal of another package, removed from it or by Delete with the question whether its confidence argument stays, and a click on one opening its argument, Element Properties with its editable identifier, name and description, the add menu with Move… and Remove, the confirmation of a removal, the places a move may go and its prompt, a drag of a node to another place, **Connect to another parent…** choosing a node's second parent as a move is chosen (milestone 2, step 9), the undeveloped mark in Element Properties and the menu, in Element Properties with what it means behind a (?) button, a mark out of date behind a warning sign, the checkbox unavailable on a supported goal and saying why on hover, focus and click, and the contract mark it replaces said in a popup at the checkbox and in the status line, each with Undo (U1 of the UI text plan; stand-ins in `ui/src/design/` until DATUM has a toggletip, a consequence popup, an action beside a status message and a reason on an unavailable control), the uninstantiated mark in a node's menu (pattern plan, G1), the balls of multiplicity and optionality on their lines with a solid ball's label (G2), set from a support or context line's menu (Multiplicity: None, Many, Optional), with what came with it in the status, and the label typed in Element Properties (G3), the Pattern Extension's problems with their repairs, the ball that went with a line removed or a node moved to the top level said in the status, and a selected line's ball and label in Element Properties (G4), a line's menu (right-click and the menu key), Remove Line on it and Delete on a selected line, with the ACPs that go asked about first, Add Counter Goal and Add Counter Evidence on a node or a line with the name ready to type, a challenge moved onto a node or a line by Move… or by a drag, the repairs a problem offers, or why none can be made, Edit ▸ Undo and Redo, File ▸ Save and Save As…, the mark and the question for changes not saved, the recovery copy's timer and question, the Problems panel and the status bar's counts, with the problems of the registers and the glossary, a term's offering to open it in the Glossary tab, filtered by severity and source with the user's filters kept and the status bar saying how many errors and warnings they hide, a node with an error or a warning marked on the diagram, pointed at for what is wrong and clicked to choose its problem, the Guidelines tab, SCCG 0.11.0 by category or by element role with a guideline shown whole and its credit, and in Element Properties the selected node's Review section: its SCCG role and profile on one line, the profile's guidelines a link away in the tab, its open findings, its pre-check candidates, which the Problems panel lists too, each fileable as a finding, and File finding…, whose dialog picks the profile's guidelines by pass, one pass at a time, and offers their published repair; a guideline of the selected node's profile filed on it from the tab; open findings listed as warnings in the Problems panel's Review source and marked on the diagram, the Review tab as one list of what waits on the user, a proposal under the finding it answers, filtered by kind, by what came from agents or by the selected element, ordered by element or by guideline, what is done on request, how far the review got under Checked, and what an agent filed marked new (RT1 to RT10), the one chosen shown whole with what can be done to it in the tab's bar beside its id, a proposal chosen previewed on the diagram and anything else chosen going back to the case (RT9), the user's name for reviews set in Edit ▸ Your name for reviews… and shown where it is recorded (RT10), with what changed since it was filed, edited, resolved with a note, reopened, said to still apply or removed, the reviewer's name kept per user, a question before closing loses findings, and findings offered back by the recovery copy, a proposal (milestone 4, step 2) started from a finding, a node or the Review tab, shown with a banner naming it, the finding it answers and the nodes it removes, the nodes and lines it adds outlined and those it changes outlined in dashes on the diagram, every edit and Undo going into it while findings wait, closed, accepted as one undo step with the finding it answers resolved, or rejected with a note, and the Review tab's proposals beside its findings, each with its status and its changes in words, opened again, accepted, rejected, made again when the case has changed since, with the change that no longer applies named, or removed, a finding's detail naming the proposals that answer it and Element Properties the open proposals that touch the node, and proposals in the closing question and offered back by the recovery copy, a proposal built on another (AU4) said "after P3" in its row and detail and not accepted alone, **Accept P3 and the n after it** with a confirmation listing them, Reject naming those built on it and offering to reject them too, and its preview marking P3's changes dotted as P3's, a node's review packet (milestone 4, step 3) from Element Properties, each pass with what is found in it, each data package with its state and what it holds or why it is not implemented, the pre-checks, What to look at and Copy as JSON, a pass marked as having found nothing in the packet's dialog, each pass's standing listed in Element Properties, the mark taken away by a finding open in the pass and stale when the node changes, marked again, and marks in the closing question and the recovery copy, the Glossary tab with its terms and categories added, changed and removed and a refused removal naming what uses it, the terms a statement uses underlined on the canvas, with the definition shown on pointing (a stand-in until DATUM has a tooltip anchored at a rectangle) and a click opening the term in the Glossary tab, and listed in Element Properties, each added there as a Context of the node or linked to the Context it is, the node staying selected, and a term context's properties showing its term, the Evidence tab, read-only on DATUM's table, each Solution a row with what it cites, where it is and what it supports or challenges, sorted by a heading, a row and a selected Solution choosing each other, a Solution's locations given, changed and cleared in Element Properties, the others sharing a Resource named, and the version and the date of each Artifact it cites, or of one its first is given to, with the others sharing it, and Enter on a row putting the focus there, the Claims and evidence tab, off until View ▸ Panels turns it on for the user and never in a file, each pairing of evidence and claim a row with for or against, the Strategy it supports through, its ACPs and the pairings sharing its relationship, a row and its selected line choosing each other, review reports (milestone 4, step 4): File ▸ Save Review, Save Review As… (desktop), Open Review… asking first before it replaces a review not saved, and Export Review as Markdown…, the status bar's "Review not saved", the closing question asking only while the review has changes not saved to a report and offering Save Review, the report beside a case offered as the desktop opens it, a finding an agent filed naming the agent (milestone 5, step 1), and in the desktop View ▸ Agents (MCP)… with its setting and the clients that called, the questions before an agent reads or files, and what an agent files said as it arrives, a finding or a proposal with a notice at the window's corner asking whether to show it, which View chooses in the Review tab with its node selected and never opens, DATUM's notice taking no focus, F6 reaching its actions and Escape there dismissing it, and the Review tab's name counting the open findings and undecided proposals (step 2; the web application has no link to agents until step 3, so it offers none of this yet), and, while Agents (MCP) is on, **Ask an agent to review…** in Element Properties and a node's menu, recording a review request of the element, it and what is under it, or the whole case in the review, saved in its report, handing the active one and the selection to the shell, and showing it at the top of the Review tab, with how many of its nodes are checked, how to start it in the agent's chat, Withdraw, and Dismiss once all are checked, and its nodes marked on the diagram, dotted until checked and whole with a tick after (DL16); View ▸ Development mode, off until the user turns it on and kept per user, with the review packet behind it (DL18); View ▸ Panels listing every panel, each turned on and off for the user, a panel off removed from its dock, tab and rail, and back in it shown when turned on (CS11, as amended on 4 December 2026); the trees, welcome page, File ▸ New Case and the welcome page's New case, asked about first as opening a file is (NC4); File ▸ New Pattern… and the welcome page's New pattern, the pattern's name, identifier and version asked for first, and the window's title and the status bar saying the file is a pattern (W64); in a case, a node's menu offering only Clear the uninstantiated mark, a line's only Multiplicity ▸ None where there is a ball, Element Properties a label only to remove, and the Problems panel the case's repairs (W65; pattern templates plan, T1); a stale proposal's detail saying why, and the nodes it adds that the case has renumbered (AU2, AU3); English and Japanese, dark and light; an away goal, assumption, justification, solution or context drawn with its module below a line, a click on the module opening the package that holds the cited element with it selected (modular plan, M1); the Case Explorer's menu (right-click and the menu key), with **New Module…** beside the row's argument package or the one shown, its name asked for and the new module shown, **Rename Module…** and **Remove Module**, a name another module has refused on the field and a module that holds anything not removed, with why on the menu (M2); **Add Away Goal…**, **Add Away Solution…**, **Add Away Context…**, **Add Away Assumption…** and **Add Away Justification…** on a node's add menu (M3, M4), a dialog choosing the module, the element and, for an away goal, support or context, an away element's texts read-only in Element Properties with its module and **Open in module**, and a removal refused naming the away elements that cite it (M3); File ▸ Export ▸ Diagram as SVG…, the diagram shown or every module, light or dark (X1 of the diagram export plan), and the diagram shown split at the goals and strategies picked on a picture of it or in a list, each part named and the files listed, the choice kept per user and per case's diagram in this browser and a cut whose node is gone dropped and said so (X2); File ▸ Export ▸ Interactive Diagram…, a file to send or open, or a picture by Diagram as SVG…, and the page's viewer (`ui/src/viewer/`, X3): no React and nothing of DATUM, built on its own as one script and loaded on the first export, the drawing built from the data, panned and zoomed by buttons, pointer, wheel and keys, the Argument Navigator beside it as the app's, the tree the keys walk with the details on Enter, sharing the selection with the drawing both ways (decided by the user on 6 December 2026, replacing the outline), light and dark, print, and `#case.G1` selecting its node, in English and Japanese; what readers can see a checkbox each in that dialog, kept per user, and in the viewer the glossary's terms as toggletips (WCAG 1.4.13) and a Glossary list, every module a view with a picker, opened by an away element's compartment, a module reference, a button in the details or a link, and the SACM details (X4); module and contract references drawn with their tabs, a module reference's tab and module identifier opening its module, **Add Module Reference…** on a Goal's or a Strategy's add menu with a dialog choosing the module and, under a Goal, support or context (`ReferenceDialog`), and a reference's module in Element Properties (M8); a contract module's diagram opened from its Case Explorer row and from a contract reference's tabs, identifier and Element Properties (contracts plan, K1); the to-be-supported-by-contract decorator drawn below a goal, **Mark as to be supported by contract** and its clearing on a Goal's menu, replacing the undeveloped mark, and said in Element Properties and the status (M9) |

### Who owns what state

| State | Owner | Changes when |
|---|---|---|
| The SACM `Document` | `af-session`, held by `af-api`'s `Core` | a file is opened or closed, and each accepted command. It is the only model |
| Revision | `af-api` | each open, and each accepted command (undo and redo included) |
| Undo and redo | `af-session`: a snapshot of the document per command | each accepted command |
| The review: findings and proposals, with a revision of its own | `af-review`'s `Review`, held by `af-api`'s `Core` beside the document; never written into the file | each finding or proposal command, and each edit in the open proposal |
| The proposal open, and the case's session put by while it is (PP3) | `af-api`'s `Open`: the proposal's session is the one every query and edit reaches; saving, the recovery copy and whether the case is saved reach the case's | a proposal started, opened, closed, accepted or removed |
| Which state of the document is saved | `af-session`, named by the revision of the command that made it, so undo back to it is saved again | a file is opened, and each save the shell reports (`mark_saved`) |
| The file Save writes, and a hash of what it held when read or written | `af-desktop` | a file is opened from a path, saved, or closed; none for a dropped file or a new case, whose Save is Save As… |
| The GSN view | `af-api`, derived by `af-gsn` | open, language, each command |
| The diagram (render model) | `af-api` caches what `af-layout` gives; laid out as an open's last phase (P7), else on first request | open, language, text sizes, fonts, the package shown, each command |
| The registers, the glossary, the term uses, and the problem list's own problems (RS11) | `af-api`'s `Open` keeps each made on first request (`Kept`); the problem list joins the review's findings to the problems kept, so a change of the review alone does not check the document again | open, language, each command, a proposal shown, an agent's request while a proposal is shown; the problems kept, also the CSE register's turned on or off |
| The widths of the term marks (L5) | `af-layout`'s `Engine`, by text, size and font, as the wrapped texts are | open, close, text sizes |
| Layout generation (`DiagramAt.layout`) | `af-api` | each new layout of the same revision: language, text sizes, fonts, the package shown |
| Fonts | the page loads DATUM's measured faces and hands their bytes to the core | start |
| Text sizes | the frontend reads DATUM's type tokens and sends them (`setStyle`) | the user's text size |
| Where the browser's core runs, and the order of its calls | the web shell: a Web Worker (`ui/src/core/wasm.worker.ts`), started with the page's fonts; the page holds only answers. Each call is a message, started in the order sent (`workerLink.ts`), the order the two lanes send them | start; a call that trapped, or a worker that failed outside a call, poisons it: every call after is refused (`core-poisoned`) |
| The order of the core's calls: two lanes (RS5 and P6 of the [responsiveness plan](docs/roadmap/responsiveness.md)) | `ui/src/core/lanes.ts`, in front of `Core.ts`, the same in both shells: the user's commands and the answers they wait for are sent at once, in the order made; the reads derived from a revision (the problem list, the registers, the glossary, the term uses, the proposal open, the review, a proposal made again) wait, one sent at a time once none of those is on its way, and each is dropped unsent once another revision is on screen or a newer one is asked. The worker and the desktop's commands' thread still run what they are sent in order, one at a time | each call |
| The open proposals waiting to be made again on the case (RS6 and P8 of the [responsiveness plan](docs/roadmap/responsiveness.md)) | `af-review`'s `Rebase`, in the review: which wait, what was made and not yet taken in (a chain is taken in whole), and the case and view they are made on; the shells ask for one a call (`rebaseNext`) in the second lane while `History.rebasing` says some wait (`ui/src/useDocument.ts`). Accept, Accept of a chain, Make again, an open, an agent's review and a proposal built on another make theirs first, and Save Review every one; a core no shell asks makes them inside the change | each change of the case; a slice; a proposal made again first |
| A derived answer being checked (RS10) | `ui/src/useDocument.ts` (asked and not yet answered, or of an older revision) and `ui/src/checking.ts`: the last answer stays; once it has been so for 300 ms it is dimmed and headed "Checking…" in its panel (Problems, Glossary, Evidence, Claims and evidence, Review), its actions unavailable, and the status bar's counts say "Checking…". Before that, an action from it reaches the core, which refuses one of an older revision (AF-EDIT-009, AF-REVIEW-013) | each revision, each change of the review, until the answer of the revision on screen comes |
| An open on its way (RS7 to RS9 and P7 of the [responsiveness plan](docs/roadmap/responsiveness.md)) | `ui/src/useDocument.ts` (`opening`), from the phases the core tells as each starts (`Core.onOpenPhase`): the desktop sends each as an event with the page's ticket for the open (`af-desktop`'s `opening`), the browser's worker as a message (`workerLink.ts`). After 300 ms the status bar, and the middle of the canvas while nothing is shown, say "Opening safety-case.sacm…" with the phase and its step (`ui/src/OpeningProgress.tsx`); from 2 s, Cancel: the desktop's core refuses the open at its next phase (AF-OPEN-004), the browser's worker is stopped and a new one started with the page's settings, the calls after the open sent to it (`workerLink.ts`'s `restart`, `wasmCore.ts`). Nothing is open after a cancelled open. The diagram is answered first; the problem list is read after it in the second lane, the status bar's counts with it (RS7 (b)) | each open, until it is answered |
| The answers on screen (diagram, outline, packages, details, what Undo and Redo can do) and the order of opens and edits | `ui/src/useDocument.ts`; which answer is newer is `ui/src/freshness.ts` | each answer from the core |
| Selection, hover, viewport (pan and zoom), whether the view is a fit | `ui/src/canvas/useViewport.ts`, `DiagramCanvas.tsx` | user input; both start again with each new file. An edit keeps the view, keeping a node where it was, and selects what it added |
| Element Properties behind the selection (#737) | `ui/src/ElementProperties.tsx` (`behindSelection`): from the moment another node or line is selected until its details come, the details of the element shown before stay, inert, their texts read-only, and dimmed once it has been so for 300 ms. Nothing typed or clicked in the panel goes to an element other than the one it shows, nor, once another is selected, to the one the user has left | each selection, until its details come |
| A move being chosen: the node, and where the core said it may go at a revision | `ui/src/App.tsx` | **Move…**, or a drag that begins on a node; ended by the move, the drop, Escape, Cancel, or any other revision or file on screen |
| A drag of a node: the node and where the pointer is | `ui/src/canvas/DiagramCanvas.tsx` | a press on a node that moves (held first, for a touch), until it is let go |
| Panel layout, and which panels are on (CS11, as amended on 4 December 2026) | DATUM's `Workspace`, held by `App.tsx`, kept in the browser's storage (`ui/src/layout.ts`); a panel that is off is not given to the workspace | the user moves or hides a panel, or turns one on or off in View ▸ Panels |
| Tree expansion | `App.tsx` | the user, a selection that must be shown, and a new file (not an edit) |
| The problem list | `af-api`, derived by `af-problems` once per revision; what libSACM reported reading the file is kept from the open | open, each command |
| Recent files | desktop: paths in the configuration directory (`af-desktop/src/recent.rs`); browser: copies in IndexedDB (`ui/src/core/webRecent.ts`) | each open |
| The base: a SHA-256 of what the file held when opened or last saved | `af-api`'s `Core` | open, and each save the shell reports |
| The recovery copy (an envelope the core makes and reads) | desktop: `<file name>.af/recovery.json` beside the file (`af-desktop/src/recovery.rs`); browser: IndexedDB, by file name, made, read and written in the core's worker (`ui/src/core/webRecovery.ts`, `wasmCalls.ts`) | about a second after each change not saved and each change to the review (the page's timer, `useDocument.ts`; FI12, PP11, RR8); removed when neither the case nor the review has changes not saved (a review saved to a report, or one that holds nothing, has none, RR8), and on a close the user chose |
| Theme and language | `ui/`; the language is sent to the core | the user |
| Development mode (DL18) | `ui/src/layout.ts`, kept in the browser's storage | the user, from the View menu |
| The review request and the selection told to agents (DL16) | the requests in the review (`af-review`, kept in its report and recovery copy); the active one and the selection handed by `ui/src/App.tsx` to `af-desktop`, which answers `review_request` from them; shown by `ui/src/ReviewRequestStrip.tsx` and marked on the canvas | a request asked (the next replaces it), withdrawn or dismissed in the Review tab, a report opened or a copy restored, the selection, and a file opened or closed |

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
delete, `Core::move_targets` where a node may be moved, and
`Core::connect_targets` where it may be given another parent; `Core::add`,
`remove`, `move_node`, `connect_node`, `undo` and `redo` go to
`af-session`, which applies `af-gsn`'s operations (or, for the glossary,
`af-terms`'s) as one SACM batch, all or none, and makes a new revision. A refusal is a code. The view and diagram are
then derived again and read as at step 5, and the interface keeps its view
where it was.

The interface never computes a position or a size of its own. To change how a
diagram looks, change `af-layout`, and the canvas follows.

### A second parent

Milestone 2, step 9 (issue #623). GSN v3 allows an element several parents:
"A GSN goal structure is a directed acyclic graph. This means that the graph
does not allow loops, although one element can have multiple parents and
children" (§1:2.2.2; its guidance says the same of a goal, p. 67, and of a
solution, p. 70). The editor read and drew such files, but could not make
one. On 1 December 2026 the user decided that it complies with the standard,
replacing a ruling of 25 November 2026 that believed GSN did not allow it.
The code cites these decisions by their numbers.

| | Decision | Why |
|---|---|---|
| SP1 | The editor gives a node another parent, where GSN allows it. A second parent is not a problem; a loop is (AF-GSN-001) | GSN v3 §1:2.2.2. Decided by the user on 1 December 2026 |
| SP2 | Which nodes: a Context, Assumption or Justification, a Goal, and a Solution, each drawn under at least one node by lines GSN allows. Not a Strategy, a counter goal or counter evidence (AF-EDIT-048); a node under none is moved, not connected (AF-EDIT-049); a node joined as GSN does not allow is not, and its line is not copied (AF-EDIT-017) | Decided by the user: all but a Strategy. A Strategy is the `reasoning` of one inference, whose `target` is one Claim (E1): two parents would need a mapping decision of their own |
| SP3 | Where: as an add places the node's kind (W1, W3 to W7), with its join kept as a move keeps it (W22): support gets a support line, context a context line. Not under a leaf (AF-EDIT-001), where it is already (AF-EDIT-019), into a loop (AF-EDIT-018) or into another argument package (AF-EDIT-020); not a Solution under a Strategy (AF-EDIT-003), and not a Goal under a Strategy that is the reasoning of no inference, or of several (AF-EDIT-004). A node the diagram does not draw is AF-EDIT-011 | One picture of where a node may go, for an add, a move and a connection |
| SP4 | The writing rules are W47 to W50 of the mapping record: a new relationship as an add makes it, or a Goal added to a Strategy's one inference, refused when something makes a claim about that inference (AF-EDIT-015). Nothing the node already has changes | A connection is a SACM operation like every edit |
| SP5 | Asked of the core in two steps, as a move is: `connect_targets` says for every node whether the node may be connected there and why not; `connect_node` makes it at the revision the targets were of, as `Command::Connect`, one undo step | One answer for the menu, the canvas and the refusal |
| SP6 | **Connect to another parent…** in a node's menu, offered only where SP2 may allow it, starts choosing as **Move…** does: the places drawn in full and the rest faint, a click or a place's **Connect … here** connects, a click elsewhere says why not, and Escape or **Cancel connecting** gives it up. No drag | Decided by the user: like Move. The keyboard reaches it through the menu key |
| SP7 | After a connection the new parent stays where it was on screen and the node connected is selected; the status says where it now also is, and a proposal words it as "Connects C2 also under G7" | The user was looking at the place they chose |
| SP8 | The Argument Navigator lists a node under each parent. Its own row, with what is under it, is under the parent the diagram places it by. Each other row is a **reference**: a leaf, behind "↪" in quieter italics, which a screen reader hears as "also under this parent; its own row is elsewhere in the tree". A reference by context comes after what is beside its parent, one by support after its parent's own support. Its tree value is the parent's id and the node's, behind a space no xmi:id holds. Selecting it selects the node; a node selected on the canvas marks its own row, never a reference, and opens the branches above it; a row that becomes a branch opens. Lists ordered by node, such as the Review tab's, use the own rows | Decided by the user: under each parent. A leaf, so a shared branch is not listed twice |
| SP9 | Removing one of the lines is W37, and the node stays under its other parent; removing the node removes every line it has (W18). A node with several parents is not moved (AF-EDIT-016): a line is removed first | Built before: no one line to move |
| SP10 | The line to a second parent goes round every node, as any line that placed nothing. Context lines into one node enter it apart: each side's first line at its middle, the next two a fifth of the side above and below it (at least 14 px from the middle), the two after 1.7 times as far, none past 42% of the side, so on a short side the outer two come within a few pixels of the inner; a sixth line into one side takes the middle again; the line that places a context in a lane counts for its side. Measured with `af_layout::check` on the gallery and on a context of three goals | Trying the review packets showed the line of a third goal to a shared context ending on the second goal's arrowhead. Every gallery fixture draws as before |

Left out on purpose: a Strategy under a second Goal (a mapping decision of
its own); a challenger that challenges a second thing; a connection into
another argument package (the Modular Extension's away goals); a drag; and a
review packet's `PARENT` and `INHERITED_CONTEXT` for a node with several
parents, which stay not implemented (PK5) until SCCG answers its issue #28.

### A new case

Asked for by the product owner on 2 December 2026: "add a way to create a
new assurance case both from the menu and from the start screen". The case
is W51 of the [mapping record](docs/standards/sacm-gsn-mapping.md#a-new-case),
built from rules decided before. The code cites these decisions by their
numbers.

| | Decision | Why |
|---|---|---|
| NC1 | **What it is**: an `AssuranceCasePackage` holding one `ArgumentPackage` with one top-level Goal, G1, asserted, with an empty name and no statement (W51). `af-gsn::commands::new_case` builds it with libSACM's operations, the Goal by the add from the empty canvas (W8 to W10, W12); `Core::new_case` writes it by the checked write and opens those bytes as a file is opened, so what is open is what a save writes. It opens saved: closing it unchanged asks nothing, and undo back to it is saved again (S3) | One model, built by the commands the editor already has: no template to drift from the reading rules. Nothing is lost until the user writes something |
| NC2 | **Its names** come from the interface, in its language: the file `New case.sacm` (NC6), the case package "New assurance case" and the argument package "Main argument" (「新しいケース.sacm」「新しいアシュアランスケース」「主論証」), which stays apart from a confidence argument's package ("Confidence ACP1", W34). The Goal's text is the author's: none is written | The core sends codes, not sentences; a package the editor makes is named by the frontend (W34, W40, W45). W12 |
| NC3 | **No file**: it opens as a dropped file does. The desktop keeps no path, so Save is Save As… starting at its name (S6), and an agent's answers name the case by it (DL13); it has no recovery copy until it is saved to a path, as a dropped file has none. The browser downloads it under its name and does not list it as a recent file: there is no file to open again. Neither shell keeps a recovery copy of it: the browser keeps copies by file name (R1), and every new case has one name and one content, so a copy under it could be another tab's or one a crash left, offered, discarded or written over as this case's | The shells' existing ways for a case without a path. Found in review: the browser's copy by name would mix new cases |
| NC4 | **Where**: File ▸ New Case, first in the menu, and New case on the welcome page beside Open a file… and Open the example. A case with changes not saved, or a review with changes not saved to a report, is asked about first, as opening another file is (S8, FI11), once the edits on their way are answered: a field the click left sends its text just before. In the browser, opening, a new case and closing reach the core one at a time, in the order asked (`ui/src/core/inOrder.ts`). **Ctrl+N** (⌘N) only in the desktop window: a browser keeps it for a new window and never hands it to the page, so the browser shows none | A shortcut a menu shows must work |
| NC5 | **An agent** over the link sees it as the open case: a new case is another case, so what was granted goes (DL6), and `status`, `case_overview` and `argument_tree` answer with its name and its one Goal once the user lets the agent read it | One case open at a time, whatever opened it |
| NC6 | **The extension**: a case's file is `.sacm`. A new case is named so (NC2), and the desktop's open and save dialogs offer `sacm` first (`CASE_EXTENSIONS` in af-desktop), so the Windows save dialog adds `.sacm` to a name typed without an extension (the GTK dialog saves the name as typed); the browser's open dialog lists it first. Files named `.sacm.xmi`, `.xmi` or `.xml` still open, and save under their own names: nothing is renamed. The review's report beside either is `<stem>.review.json` (`brake.sacm` and `brake.sacm.xmi` both give `brake.review.json`, RR7, so two such cases in one folder share one report, as `brake.xmi` and `brake.sacm.xmi` did before), and af-mcp's `cases` lists both. The desktop declares `.sacm`, and only it and its own MIME and macOS types, as its file association (`bundle.fileAssociations` in `tauri.conf.json`, held by `.github/scripts/check_tauri_config.py`); the system starts it with the file on the command line, which it opens as `af-desktop FILE` does. No installer is built yet (`bundle.active` is off), so nothing registers the association today; macOS hands the file over in an event (`RunEvent::Opened`) the shell does not take yet; and each file opened from the system starts another process, as `af-desktop FILE` does, with nothing to stop two opening one file and its recovery folder. The last two are for the installer's change to settle | Decided by the product owner on 3 December 2026. A system associates a file with an application by its last extension: `.sacm.xmi` would have the application claim every `.xmi` file, UML models and the rest |

| Code | When |
|---|---|
| AF-NEW-001 | The new case could not be made: a name the interface gave holds a character a file cannot (`cause` AF-EDIT-045), or it did not write and read back (AF-SAVE-002, 003). Nothing is open after it, as after a refused file |

Left out on purpose: a template or a wizard (a case's title, its top goal's
statement, its languages), which the user writes in Element Properties; a
new case from the command line; and a new case started by an agent, which
does not choose what is open (DL11).

A new pattern (File ▸ New Pattern…, W64; pattern templates plan, T1) is made
and opened as NC1 to NC6 make a new case, with the root package abstract and
the pattern's identifier and version as its tagged values (TP2, TP3), and
the same AF-NEW-001. It asks for the pattern's name, identifier and version
first, in a dialog, as a module's name is asked for (W57): a pattern is
known by them in a catalogue, where a case's title is written later. A file
whose roots are all abstract case packages opens as a pattern (R24), in the
pattern editor: the case editor with the uninstantiated mark, the balls and
their labels added (TP19). The window's title and the status bar say so.
In a case the core refuses adding them (AF-EDIT-069, W65), from the
interface and from `propose` alike, and the menus offer only their removal
(TP20).

### Review findings

Milestone 4, step 1 of the [plan for review and agents](docs/roadmap/review-and-agents.md),
building on its RA3, RA4, RA6 and RA7. A person reviewing a case files
**findings**: a finding names one node, cites one or more guidelines of that
node's SCCG review profile, says what is wrong and, if the reviewer wants,
how to repair it. It is open until someone resolves it, and a finding whose
node has changed since it was filed is shown as **stale**, with the text it
was filed against. Findings are not part of the SACM file: they are kept in
a review report ([below](#review-reports)). The code cites these decisions
by their numbers.

| | Decision | Why |
|---|---|---|
| FI1 | A finding holds: an id the review gives (`F1`, `F2`, …, one more than the highest id the review has held, so never reused, also after a restore); the node's element id; the guideline ids, one or more, in the profile's order; the pass they are in, where the profile has passes; the problem (required) and the repair (optional), as written; who filed it; when it was filed and last edited, by the frontend's clock, given with each call (the core has none, as R2 says); the SCCG version; and the node at filing: its role, its identifier, and its statement in each language. Its status is open, or resolved with when, by whom and an optional note | RA3. SCCG's guideline examples pair a problem with a repair, and `tool.repair` is a repair offered, not applied. The version is what SCCG asks a finding to carry (`tool-integration.md`, rule 2). No title: the problem's first line is what a list shows |
| FI2 | The pass is not chosen: it is the one that carries the cited guidelines, since the passes partition the profile (SG2). Guidelines of two passes are refused; the picker greys out the other passes once one guideline is chosen. In SCCG 0.10.0 and 0.11.0 only `claim_review` has passes (four, over 33 guidelines); a finding under any other profile has no pass, and its picker is one list | SCCG's `review_pass_merge`: a finding counts only in the pass that carries its guideline. A person filing by hand gives the same record an agent's pass will. Passes are optional in the catalogue, and `af-sccg` accepts a profile without them |
| FI3 | Filing is checked in the core by RA4's checks for a person: the node exists and has a role and profile (SG3); each guideline is published, and a retired one is refused naming its replacements; each is in the node's profile; where the profile has passes, all are in one; there is at least one; the problem is not blank. Each refusal is a code, `AF-REVIEW-001` to `AF-REVIEW-008` (below). An edit is checked for what it changes: new guidelines against the node as it is now, so they cannot be changed on an orphaned finding; the texts alone are always accepted, so a stale or orphaned finding's words can be corrected | RA4; the core sends codes (CLAUDE.md). Unknown fields matter at the MCP boundary (milestone 5); the interface's calls are typed |
| FI4 | A finding is **stale** when its node's role, identifier or statement in any language differs from what it was filed against, or when the catalogue built in no longer publishes a guideline it cites (a finding restored from a copy another build wrote), naming the replacement of a retired one, or places it outside the node's profile or in another pass; **orphaned** when its node is not in the case. Both are worked out at each revision, not stored, so undoing the change makes the finding current again. **Still applies** takes the node as it is now; resolving a stale finding is allowed | RA3: the text it was filed against is what a reader needs to judge it. Derived, as the problem list is, so undo cannot leave a wrong mark |
| FI5 | Who filed it: the reviewer's name, set in Edit ▸ Your name for reviews… (RT10, which amends this: it was set in the Review tab) and kept per user as the problem filters are (PL8), or no name. The application asks nobody to sign in. A finding, mark or proposal an agent filed also names the agent, the MCP client that filed it (milestone 5, MF8), beside the reviewer's name when the agent gave one: a finding in the Review tab's row and detail, in Element Properties and in the Problems panel; a pass it marked in its standing; a proposal in its row and detail; and in the Markdown export, which lists the agents apart from the reviewers | A report names its reviewers (RA6). The application has no accounts, and a name is what the C++ items carried |
| FI6 | Findings live in `af-review`, a pure crate, held by the core beside the open document and dropped with it. A change to the findings is not a document change: it does not change the revision, is not undone by Undo, and does not make the document unsaved. The review has a revision of its own; the problem list is derived again when either changes | One model: the argument is the SACM document, and findings are about it, not part of it (RA6). An agent filing a finding in milestone 5 must not make the person's edit in progress out of date. Undo is the argument's history |
| FI7 | **Element Properties' Review section**, in place of the profile's guideline list: the role and profile on one line (`Claim · claim_review, 33 guidelines ›`, opening them in the Guidelines tab); the node's open and stale findings; its pre-check candidates, each with **File as finding**; and **File finding…**. A node with no profile says so, as it does now | Decided by the user on 30 November 2026: the list of 33 guidelines was too much to show on every selection, and guidelines are what a finding cites |
| FI8 | **Filing**: a dialog with the node named at the top, a guideline picker (the profile's guidelines grouped by pass, each with its id, title and `short_rule`, filtered by typing an id or a word), the problem and repair texts, and **File**. Choosing one guideline offers its published repair statements to copy into the repair text. **File as finding** on a candidate opens it with the candidate's guideline chosen and its words as the problem. The Guidelines tab's detail gains **File finding on {node}** when the selected node's profile has that guideline | One way to file, reached from where a reviewer is looking; SCCG: offer the repair, do not apply it |
| FI9 | The **Review tab**, in the bottom dock: the findings as a list grouped by node in the argument's order, or by guideline; each row has its status, node identifier, guideline ids, the problem's first line, who filed it, and a stale or orphaned tag. Toggles show resolved and orphaned findings (off by default) with counts. Choosing a row selects its node; the detail beside it (or below, in a narrow dock, as the Glossary does) shows the whole finding, the text it was filed against when stale, and Edit, Resolve or Reopen, Still applies, and Remove (which asks). The reviewer's name is set in the tab's toolbar | Decided by the user on 30 November 2026. The Glossary and Guidelines tabs' pattern (M4, SG4) Amended by RT1 to RT8 (one list), RT9 (the actions in the tab's bar) and RT10 (the name in the Edit menu). |
| FI10 | **Problems**: each open finding is a warning, `AF-REVIEW-101` (`AF-REVIEW-102` when stale), in a **Review** source, naming its node, with its guideline ids as the requirement and its problem's first line as an argument. Resolved and orphaned findings are not problems. Choosing one shows **Open in Review**. Marks and filters treat the source as any other (PL4, PL8). The source is an exception to PL7: its problems come from the review, not the file, and go when a finding is resolved; the same file with the same review gives the same list, and it does not depend on the interface language (PL12) | Decided by the user on 30 November 2026. A finding's text is the reviewer's, carried as data as a node's name is; the code is what is translated |
| FI11 | **Losing findings**: closing the file, opening another, or quitting while findings exist asks first ("This review has *n* findings, which are not saved with the case"), before the unsaved changes question if there are both; the web page's `beforeunload` asks as it does for unsaved changes. Step 4 adds Save Review… to that question | Decided by the user on 30 November 2026. Amended by RR8 of step 4 ([below](#review-reports)): it follows whether the review has changes not saved to a report |
| FI12 | **The recovery copy carries the findings**: the envelope's version 2 adds the review (R1). It amends three rules of the recovery copy. R2: the page asks for a copy about one second after a change to the document *or* to the review, and a copy asked for at a document or review revision no longer current is not made. R3: a copy is kept while the document has unsaved changes *or* the review has findings, and removed when neither holds. R6: a copy whose review has findings is offered even when its document holds what the file holds. Version 1 copies are still read; a version 2 copy is set aside by an earlier build, as R7 says. Restoring brings the findings back beside the document; as FI6 says they are not in Undo's history, so undoing the `Restore` returns the document to the file's text and leaves the findings, which are then stale against it, as they are. A copy whose document holds what the file holds restores the findings alone, with no command to undo. Restored findings are not checked again on the way in: they are shown as filed, stale where FI4 says | Decided by the user on 30 November 2026. One copy, one restore, the same rules as the document's otherwise. A finding records the text it was filed against, so showing it stale after an undo tells the truth about it. Amended by RR8 of step 4 ([below](#review-reports)): it follows whether the review has changes not saved to a report. The envelope is version 3 with proposals (PP11), 4 with marks (PK8), 5 with a proposal accepted or rejected (PP11) and 6 with a proposal built on another (AU4) |
| FI13 | The finding texts are kept as written, in the language the reviewer wrote them, and are not translated. The review tab's labels are | As glossary definitions are kept |

| Code | When |
|---|---|
| AF-REVIEW-001 | No node with this id in the case |
| AF-REVIEW-002 | The node has no SCCG profile (SG3): a neutral node, or one of another package drawn here |
| AF-REVIEW-003 | A guideline id the catalogue does not publish |
| AF-REVIEW-004 | A retired guideline; its replacements are given as arguments |
| AF-REVIEW-005 | A guideline not in the node's profile |
| AF-REVIEW-006 | Guidelines of more than one pass, in a profile that has passes |
| AF-REVIEW-007 | No guideline |
| AF-REVIEW-008 | The problem is blank |
| AF-REVIEW-009 | No finding with this id (edit, resolve, reopen, remove) |
| AF-REVIEW-010 | Nothing is open to review, or the catalogue built in is not there |
| AF-REVIEW-011 | The frontend's own: a review call the shell or the core did not answer |
| AF-REVIEW-101 | Problem list: an open finding on a node |
| AF-REVIEW-102 | Problem list: an open finding whose node has changed since it was filed |

Left out on purpose: a severity or priority (SCCG publishes none and a
model's was meaningless, RA3; findings are ordered by node, guideline or
date); findings on a relationship, an ACP or several nodes at once (SCCG
reviews one selected element per profile); dismissing a finding as not
applicable (decided by the user on 30 November 2026: open, then resolved,
with a note; one filed by mistake is removed); and findings filed by an
agent and the self-review flag (milestone 5).

The C++ application's review items (`cpp` branch,
`src/core/reviews/review_item.h`) had an element, a title, a message, a
severity, a reviewer name, guideline ids, a source (manual or AI) and open
or resolved, kept in a side file of the project. What they lacked, and
these decisions add: a check that the guidelines are the node's, the pass,
the catalogue's version, and a finding going stale when its node changes.

### Review proposals

Milestone 4, step 2 of the [plan for review and agents](docs/roadmap/review-and-agents.md),
building on its RA5 to RA7 and on the findings of
[step 1](#review-findings) (FI1 to FI13). A reviewer shows
the fix for a finding rather than only describing it: **Propose a change…**
opens a proposal, and until it is closed the application shows and edits the
case as the proposal leaves it. The case itself does not change until the
proposal is accepted, as one undo step. The code cites these decisions by
their numbers.

| | Decision | Why |
|---|---|---|
| PP1 | A proposal holds an id the review gives (`P1`, `P2`, …, never reused); the finding it answers, if any; its commands in order, as `af-session` records them (every command but Undo, Redo, Restore and Accept), each with the ids it created that a later command may name: not the placeholder an Add Strategy makes for its first Goal (W2), which is not drawn (R16), nor its tag, but the Add Goal that takes it (W3) gives it, first (issue #669; a step kept before then, with every id libSACM created, is paired by those); the case it was made against; who made it, and when it was made and last changed, by the frontend's clock; and its status: open, accepted (when, by whom, the case revision the accept made) or rejected (when, by whom, an optional note) | RA5. The commands are the change, in the vocabulary the interface and, in milestone 5, an agent use: one record whoever made it |
| PP2 | A proposal is **current** while the case's document is equal to the one it was made against, and **stale** otherwise. This is worked out at each revision, not stored, so undoing the case back makes it current again, as FI4 does for findings. A proposal restored from a recovery copy that was stale then stays stale until made again (PP11). Amended by AU2 of the [authoring plan](docs/roadmap/agent-authoring.md) on 3 December 2026: after each change of the case outside a proposal, every open proposal is made again on it and is current against the case now, unless the change and the proposal meet or a command is refused or does what it did not, when it stays stale and says why | A revision also counts undo and redo; the document's state is what matters, and `Document` equality is what libSACM gives |
| PP3 | **Opening a proposal** gives the core a second `Session` over a copy of the case with the proposal's commands run again on it. While it is open, every query answers from that session and every edit, Undo and Redo goes into it; its history is unlimited, since the proposal is its commands. Each edit updates the proposal in the review. One revision counter runs over both sessions: the case's is moved forward to the core's when the proposal closes, so an answer for one is never taken for the other. Findings and their states are worked out against the case as shown. A stale proposal cannot be opened | The changed case is shown by the code that shows the case, so every panel is right without knowing proposals exist. The copy is the same type changed by the same commands: not a second model |
| PP4 | **What changed** comes from the change records of the proposal's commands: what they created that the proposal still holds, what they changed that differs from the case (a text set and set back is not a change), and what they deleted that the case holds. `proposing` carries the nodes and lines added and changed, which the canvas marks, and the nodes removed, which the banner lists. The interface compares no documents | One comparison, from the core |
| PP5 | **Accepting** is a command of the case, `Accept { proposal }`: the case's document is replaced by the proposal's, all or nothing, one step Undo takes back, as `Restore` is (R5). A stale proposal is refused, and so is one that changes nothing. The proposal is closed first; when it answers a finding, the dialog's **Resolve F1** is ticked and the finding is resolved with the note `Proposal P1 accepted`. Undo takes back the change to the case and leaves the review: the proposal stays accepted and the finding resolved | Decided by the user on 1 December 2026. RA5: one undo step. The review is not undone (FI6) |
| PP6 | **Rejecting** keeps the proposal as rejected, with an optional note; it is not opened again, and its changes are read in its detail. **Remove** deletes an open or a rejected proposal, asking first. An accepted one is kept as the record of what changed the case | As a finding is open or resolved, with no state for "not applicable" |
| PP7 | **Make again** runs a stale open proposal's commands on a copy of the case as it is now. An element an earlier command created may get another id this time; a later command naming it is given the new id, and nothing else in a command changes. If a command is refused, or creates a different number of elements while a later one names one of them, nothing changes and the refusal names the command's place and its own code. Otherwise the proposal is made against the case now, and is current. An accepted proposal is not made again. Amended by AU2 and AU3 of the [authoring plan](docs/roadmap/agent-authoring.md): the case's changes make every open proposal again by themselves; Make again stays for one a conflict holds stale, and keeps, as the rebase does, the elements it created that have another id or identifier now | Never silently change an argument: a command is never adapted to make it apply. Without the ids it created, a command made again could change a node the case added since that got the same id |
| PP8 | **While a proposal is open**, the banner shows its id, the finding it answers, how many changes it makes and the nodes it removes, with Close (Back to the case); Accept… and Reject… are in the Review tab's bar, beside the proposal chosen there (RT9). Close keeps it, unless it was started in this opening and changes nothing. Opening or closing a file closes it first. Nothing else in the review changes meanwhile: findings are not filed, edited or resolved, and other proposals are not started, opened, accepted, rejected, made again or removed; removing the open one closes it first. **Save** writes the case, never the proposal, and the unsaved mark is the case's | Decided by the user on 1 December 2026. A finding filed on a node only the proposal has would name a node the case lacks Amended by RT7 (the banner while previewing) and RT9 (Accept… and Reject… beside the proposal in the Review tab). Amended by AU5 of the [authoring plan](docs/roadmap/agent-authoring.md) on 3 December 2026: an agent, which reads the case (DL11), still files findings, marks and proposals against it while one is open; the user's own filing waits. |
| PP9 | **Where proposals appear**: the Review tab's Findings and Proposals choice, each proposal a row with its status, the finding it answers, its first change in words and how many more, who made it and whether it is stale; its detail lists every change in words with Open, Accept…, Reject…, Make again and Remove (amended by RT9: choosing it previews it, and its actions are in the tab's bar). A finding's detail names the proposals that answer it. Element Properties lists the open proposals whose changes name the selected node or that answer one of its findings | Decided by the user on 1 December 2026. A finding and its answer side by side Amended by RT1 (one list) and RT4 (words). |
| PP10 | A change in words is made by the interface (`ui/src/proposalWords.ts`) from what the core gives: each change's command, kind, field, the elements it names (an add its parent alone) as the case or the open proposal draws them, and the ids it created | The core sends codes, not sentences Amended by RT5 (texts quoted, adds folded). |
| PP11 | **Keeping proposals** as findings are (FI11, FI12): the closing question counts findings and proposals; a recovery copy is kept while the document has unsaved changes or the review has findings or proposals. The envelope is version 1 with no review, 2 with findings alone and 3 with proposals, which an earlier build sets aside (R7); version 5 holds a proposal accepted or rejected, with who decided as `decidedBy` beside the maker's `by`; version 6 a proposal built on another (AU4); version 7 the user's review requests (DL16). A version 3 or 4 copy written before version 5 holds `by` twice in such a proposal, the maker's first, and is read with the second as who decided; a copy with any other key twice is not read. The open proposal is kept as it stands, and each proposal records whether it was current; one that was is current against the restored case, any other stale until made again | Decided by the user on 1 December 2026: one rule for the whole review. Amended by RR8: the question and the copy follow whether the review has changes not saved to a report |

| Code | Refused when |
|---|---|
| AF-REVIEW-012 | No proposal has this id |
| AF-REVIEW-013 | The proposal is stale (open, accept) |
| AF-REVIEW-014 | Made again, a command was refused or created a different number of elements; its place and its own code are the arguments |
| AF-REVIEW-015 | The proposal is accepted or rejected already (open, accept, reject) |
| AF-REVIEW-016 | A proposal is open already (start, open, and accept, reject, Make again or remove of another), or none is (close) |
| AF-REVIEW-017 | The proposal changes nothing (accept) |
| AF-REVIEW-018 | Findings are not filed or changed while a proposal is open |
| AF-REVIEW-030 | Made again after the case changed, the proposal meets the change: an element both touch, by its id and identifier (AU2 of the [authoring plan](docs/roadmap/agent-authoring.md)); to an agent by its id alone (MF10) |
| AF-REVIEW-031 | Made again after the case changed, a command does what it did not: its place, and the element it now changes or deletes, if any (AU2) |
| AF-REVIEW-032 | Built on another not yet accepted: accepted with it as a chain, or after it; or a list accepted as a chain that is not one (AU4) |
| AF-REVIEW-033 | Built on another that is rejected, removed or stale, so stale too (AU4) |
| AF-REVIEW-034 | Built on another the user edited since, so stale until made again on it (AU4) |

Left out on purpose: proposals sent by an agent (milestone 5, which will use
these commands); accepting part of a proposal (all or nothing; a change is
taken out by opening the proposal and undoing it); two proposals open at
once or one built on another (accepting one makes the others stale); merging
a stale proposal with the case (Make again runs the commands, and refuses
rather than guesses); a proposal answering several findings; and saving
proposals, which waits for the review report (step 4, RA6).

The C++ application's working draft (`cpp` branch, ADRs 0009, 0010 and 0016)
first kept patch operations against a flat model and consulted the library
only at accept, which let changes be staged that could never be accepted.
Its second design, a SACM document edited with the library's own operations
and accepted all or nothing, is what a proposal keeps, without its side file
under `.af/drafts/`.

### Review packets

Milestone 4, step 3 of the [plan for review and agents](docs/roadmap/review-and-agents.md):
RA2, the core building a node's packet from the catalogue, and the packet
checks of RA4. SCCG reviews one element at a time, against its profile's
guidelines, with the data its profile names; what a reviewer was given
decides what a review can say, and "nothing found" is only meaningful
against it. The **review packet** is that data, built by the core the same
way every time. Each data package's carrier is a row of the mapping
record's "SCCG data packages" (V20 onwards), which is where a package with
no carrier, `not_implemented`, says so. The code cites these decisions by
their numbers.

| | Decision | Why |
|---|---|---|
| PK1 | **The packet** is built by `af-review` from the case's view, its document, the glossary, the evidence register, the review and the catalogue. It holds:<br>- the catalogue's `sccg_version` and `schema_version`;<br>- the node's SACM id, identifier and role;<br>- the profile's id and name;<br>- `when_unavailable` and each availability state's meaning, verbatim;<br>- `review_pass_merge`, verbatim;<br>- the passes, each with its id, question, guideline ids and `review_pass_instruction` with the question filled in. A profile without passes is one pass with no instruction;<br>- each guideline of the profile whole, as published, `distinguish_from` and `tool` included;<br>- the packages (PK2) and the pre-check results (PK4);<br>- the user's intent, if given.<br>It has no time and no sentence of the application's own. Its JSON is snake_case, as SCCG's names are | RA2. SCCG's tool contract, items 2, 4, 7, 10 and 11: the version, interpretations verbatim, packages under published names, `distinguish_from` in every pass, the instruction and the merge rule. Deterministic, so a test can hold it and two reviewers given the same case get the same packet |
| PK2 | **The packages**: every package in the profile's `required_data` and `optional_data`, in that order, each with its id, whether it is required, its state, and either its fields or, when `not_implemented`, a code saying why. Fields are SCCG's names and nothing else. The carriers are the mapping record's "SCCG data packages" rows (V20 onwards). Texts are read as the view draws them (T3) in the packet's language, which is the interface language. An element in a list is `element_id`, `element_type`, `text`; an away element is typed as the element it repeats and carries `away` beside them (`cites`, `module`, `module_name`), which SCCG names no field for ([SCCG issue #29](https://github.com/lasrod/safety-case-core-guidelines/issues/29); modular plan, M6). `element_id` is the SACM id, and `element_type` the `selectable_elements` name of its role (V10 to V12) | SCCG: "a tool must send its data under these names; data under any other name is not seen". The SACM id is the one identifier a case cannot share between two nodes |
| PK3 | **The state** is SCCG's rule applied to what was built: `available` when every required field is present and at least one field is populated; `empty` when nothing is populated; `not_implemented` when the case has no carrier (the mapping record's rows), or when a required field could not be filled. `withheld` is never sent in milestone 4 | SCCG's `availability_states`; the C++ corrections |
| PK4 | **The pre-checks**: each of the catalogue's pre-checks whose `expected_data` holds the profile's selected-element package. Each has its id, guideline ids, `result_type`, `interpretation` verbatim, and its result: `candidate` (with the missing fields for `missing_fields` checks), `clear`, or `not_run` when an expected package is not implemented. An empty package is a fact about the case, so the check runs: a claim with no Strategy is what `check-explicit-strategy` looks for. They are the same checks the Problems panel lists (V15 to V19), run for this node | SCCG's tool contract, items 3 and 4; the C++ `status: candidate, clear, not_run` |
| PK5 | **A node with several parents or strategies**: `PARENT` is `not_implemented` for a node with more than one parent, `STRATEGY` for a claim with more than one Strategy below it, and `INHERITED_CONTEXT` when any ancestor has more than one parent. Each has the code `AF-REVIEW-019`, and none chooses one of several. Raised as [SCCG issue #28](https://github.com/lasrod/safety-case-core-guidelines/issues/28); the packet follows whatever SCCG publishes | Decided by the user on 1 December 2026: report it as not implemented, and raise an issue with SCCG if it needs a change there. It does: the three packages assume a tree |
| PK6 | **Shown and copied**: Element Properties' Review section has **Review packet…** for a node with a profile. It opens a dialog with:<br>- the node, the profile and the catalogue's version;<br>- the passes, each with its question, its guideline ids, the node's open findings in it and its mark (PK7);<br>- the packages, each with its name, required or optional, its state, and what it holds, or why it is not implemented;<br>- the pre-checks and their results;<br>- a **What to look at** field, which is the `USER_REVIEW_INTENT` package;<br>- **Copy as JSON**, which copies the packet exactly as the core built it, with the intent as typed;<br>- **Mark nothing found**, **Mark again** and **Remove mark** on each pass.<br>An away element in a package says what it repeats and in which module (modular plan, M6).<br>The labels are translated; the packet's content is the case's and the catalogue's, and is not.<br>Amended by DL18 of [milestone 5, step 2](#agents-over-mcp-on-the-desktop): offered only in View ▸ Development mode | Decided by the user on 1 December 2026: see it and copy it. A user can hand a packet to their own agent today, and nothing leaves the application but by the user's paste. On 2 December 2026 the user put it behind Development mode: it confused people, and an agent reads it with `review_packet` |
| PK7 | **Nothing found** is recorded per pass: a mark holds the node, the pass (none for a profile without passes), who marked it, when, the SCCG version and the node as it was (FI1's `filedAgainst`). It is:<br>- stale when the node changes, by FI4's rule;<br>- refused while the node has an open finding in that pass;<br>- taken away by any finding open in that pass, whether filed, edited into it, reopened or confirmed: the core says which marks a change took away (`unmarked`) and the status says so;<br>- marked again against the node as it is now, from the packet's dialog, when stale;<br>- removed by the reviewer when wanted.<br>Element Properties lists each pass of the node as open findings (*n*), nothing found, nothing found but stale, or not reviewed. A change to marks is a change to the review (FI6): it changes the review's revision, not the case's, and is not in Undo | Decided by the user on 1 December 2026: per pass. SCCG's `review_pass_merge` says a pass not completed is not one that found nothing, so the pass is the grain at which "nothing found" is true |
| PK8 | **The recovery copy** keeps the marks: the envelope's version 4 adds them, and an earlier build sets it aside (R7). Versions 1 to 3 are still read | One rule for the whole review (PP11) |
| PK9 | **A finding filed from a packet** is checked against it in the core (RA4): the packet's node and the finding's are the same, each guideline is in the pass the finding names, and the packet's SCCG version is the catalogue's. The checks are `af-review`'s, ready for milestone 5; the interface files without a packet, as before (FI3) | RA4: a finding counts only in its own pass. Step 1 left these checks for when there are packets |

| Code | When |
|---|---|
| AF-REVIEW-019 | Not implemented: the node has several parents or strategies, or an ancestor several parents (PK5) |
| AF-REVIEW-020 | Not implemented: the case has no carrier for the package (PK2) |
| AF-REVIEW-021 | No packet: the node has no profile (V14); for an away element, the element it repeats follows, reviewed in its own module (modular plan, M6) |
| AF-REVIEW-022 | Nothing found refused: the pass has an open finding on the node (PK7) |
| AF-REVIEW-023 | No such mark (PK7) |
| AF-REVIEW-024 | Filed from a packet: the finding's node is not the packet's (PK9) |
| AF-REVIEW-025 | Filed from a packet: a guideline is not in the pass named (PK9) |
| AF-REVIEW-026 | Filed from a packet: the packet is of another SCCG version (PK9) |
| AF-REVIEW-027 | Nothing found: a pass the node's profile does not have, or none named where it has passes (PK7) |

Left out on purpose: sending a packet to a model (RA1: only the user's own
agent, over MCP, in milestone 5; copying is the user's own act); merging
findings from several passes, and a review "incomplete" when a pass did not
run (milestone 5); `withheld` (nothing to withhold until an agent reads the
case); a carrier for `EVIDENCE_BASIS`, `STANDARD_LINKS`, an element's
`status`, `tags` or `notes`, or evidence's `artifact_type`, `owner` or
`cited_section` (none is decided in the mapping record); and a packet for a
line, an ACP or a node with no profile (V14).

The C++ application's `PrepareSccgReview` (`cpp` branch,
`src/review/sccg/`) built one request per pass. Four of its corrections set
the rules here: a missing package fell through to `not_implemented`, so a
top goal's absent parent read as a gap in the tool when it is a fact about
the case (`empty`); packages were sent under names the catalogue does not
publish, and so read as empty; a package with a required field missing
counted as available; and a workaround sent `EVIDENCE_BASIS` available with
every field empty. The lesson is SCCG's own: build every package under its
published names, and let the rule decide its state.

### The Review tab as one list

A review of the interface asked for the Review tab to answer one question,
"what do I need to decide?", rather than "which record type?": an agent's
proposal sat unseen behind the Findings and Proposals choice while the tab
said there were no findings. This amends FI9, PP8, PP9 and PP10; the rules of
the review underneath are unchanged.

| # | Decision | Rationale |
|---|---|---|
| RT1 | **One list.** Proposals waiting for a decision that answer no finding shown come first, then open findings, each with the proposals that answer it indented under it, then what is done (resolved findings, findings whose element is gone, accepted and rejected proposals) when **Show done** is on. Kind is a filter: **All**, **Proposals**, **Findings** and **From agents** each count what waits, and list one kind flat; **Checked** lists the elements with a check marked as having found nothing (PK7). Show done, **Selected element only** (what is on the selected element or touches it, as `touching` says) and the order (by element or by guideline) are in the tab's **View** menu | A finding and its answer side by side was already PP9's reason. A filter is a view of the same list, so nothing is hidden behind a place |
| RT2 | **What waits is counted** the same way everywhere: the tab's name counts open findings whose element is in the case and proposals waiting for a decision; the filters count each kind; Show done counts the rest | Two numbers for the same thing disagreed: the name counted findings, the choice counted everything |
| RT3 | **How far the review got**: the Checked filter shows "Checked *n*/*m*", the elements of the argument with a mark or a finding, and its view begins "Checked: *n* of *m* elements · with findings: *f* · changed since: *c*" | "Nothing found" means something only against what was looked at |
| RT4 | **One word, one meaning**: a proposal is *waiting*, *previewing* (shown on the diagram), *accepted* or *rejected*; choosing it in the Review tab previews it (PP3, RT9; it was **Preview on diagram**); the banner's **Back to the case** closes it (PP8). A stale proposal is "case edited since", and **Check against the case now** makes it again (PP7) and, when every change still applies, previews it at once; a change that no longer applies is named as before. "Pass" is said "check" to the user | "Open" meant undecided, a button and shown; "Make again" sounded like asking the agent to redo it |
| RT5 | **A proposal is read before it is previewed**: a node it adds and the texts then set on it are one line ("Adds a new Goal under G2 (G6)"), and every change quotes the words it writes; each node the case draws is a link that selects it. The core sends the words with the change (`ProposalChange.texts`: a text set, a term's name and text, a category's name, a location, a confidence argument's package), as it sends the field; a text set on what an ACP or a term made stays a line of its own | Most proposals can be judged from the list; previewing confirms. Amends PP10: the words stay the frontend's, the text quoted is the case's |
| RT6 | **A finding's detail** names its element as a link, quotes the element's statement as it is now, lists its guidelines with their titles and its check by name. **Resolve…** asks for the note in place; **Propose a fix…** beside it; **Still applies** is in the box that says what changed; Edit… and Remove… are under **More** (amended by RT9: all of them in the tab's bar, Still applies among them, and the note and the question before removing at the top of the detail) | The commonest decisions first; a note field always open invited typing before deciding |
| RT7 | **While a proposal is previewed** the banner says whose it is ("Previewing P1 from Claude Code"), that edits go into it, what its marks mean (solid added, dashed changed), steps through the nodes it marks, and its change count shows its detail in the tab; the tab says the user cannot file or change findings while previewing, and that agents still file against the case, what they file appearing there (amended by AU5 of the [authoring plan](docs/roadmap/agent-authoring.md): it said agents could not file) | The mode is said where the eye is, and the user knows the review goes on without them |
| RT8 | **What an agent filed is marked new** in the list until it is chosen; the agent notice's View, for several filings, shows them under From agents. The reviewer's name is "Reviewing as: *name*", changed in place (replaced by RT10) | The list says what arrived; the bar keeps to one row in a dock of the usual width |
| RT9 | **Choosing previews; the actions stay in sight.** Choosing a proposal that waits and applies to the case (a click, the keyboard, a link from another panel, the agent notice's View, "Proposed fixes" in a finding) previews it on the diagram, the one previewed closed first, its edits kept in it, and its first node drawn selected when the row selects one; previewing alone is not a change to save (RR8); choosing anything else (a stale, accepted or rejected proposal, a finding, a checked element) while one is previewed goes back to the case. A stale one shows its detail with **Check against the case now**. A proposal started elsewhere is chosen in the tab. What can be done to the item chosen is in the tab's bar after View and Propose changes…, grouped under its id ("P3:"): for a proposal Accept… (off, saying why, for one built on another or one that changes nothing), **Accept P1 and the n after it** for the first of a chain, Check against the case now, Reject… and More ▸ Remove…; for a finding Resolve…, Propose a fix…, Still applies, Reopen and More ▸ Edit…, Remove…. What they ask (the note, whether to remove) and a refusal are at the top of the detail. In a narrow dock they show with the detail pane. The banner over the diagram has no Accept or Reject: it says what is previewed, steps through it and goes back to the case | Decided by the user on 3 December 2026: actions at the foot of a long detail were scrolled out of sight, and Accept and Reject over the diagram were far from where the proposal is read. Amends PP8, PP9, RT4, RT6 and RT7 |
| RT10 | **Your name for reviews** is set in Edit ▸ Your name for reviews…, a dialog that says where it is used: findings filed, checks marked as having found nothing, proposals made, accepted or rejected, and findings resolved are recorded under it in the review; empty records no name. Where it is recorded, the File finding, Accept and Reject dialogs and the Resolve form say "Recorded as *name*" or "Recorded with no name", with **Change**, which opens the dialog. It is kept per user as before (FI5) | Decided by the user on 3 December 2026: "Reviewing as" in the bar did not say where the name went. Replaces RT8's name in the bar |

### Review reports

Milestone 4, step 4 of the [plan for review and agents](docs/roadmap/review-and-agents.md),
building on its RA6 and on the findings (FI1 to FI13), proposals (PP1 to
PP11) and marks (PK7) of steps 1 to 3 (issue #616). A review outlives the
session: **File ▸ Save Review** writes it to a report beside the case,
**File ▸ Open Review…** brings one back, and **Export Review as
Markdown…** writes a readable view of it for people without the
application. A report is written when the user saves it, read when the
user opens it, and never watched. The code cites these decisions by their
numbers.

| | Decision | Why |
|---|---|---|
| RR1 | **The report** is one JSON file of its own shape (`af-review::report`): `format` (`assurance-forge-review`) and `version` (1; 2 adds `client`, MF8; 3 a proposal's `after`, AU4; 4 the review requests, DL16), the SCCG version, the case's file name and digest, `savedAt` by the frontend's clock, the reviewers, every finding with the text it was filed against, every mark and every proposal kept by RR5, every review request with its scope, nodes, who asked, when and how it ended, and the next ids. A kept open proposal is written as it stands; one started and not changed is not written, as a recovery copy leaves it out (PP11). `af-review` writes and reads it as bytes, with no clock and no file: the shells only move bytes. Fixtures hold the format and every command's shape: a change to either is a new version | RA6. The recovery copy's envelope carries the review as the session's own types; a file a user keeps must not change when the code does |
| RR2 | **A proposal's commands** are written by name with their fields and the ids each created (`{"command": "setText", …, "created": […]}`): the session's vocabulary, which milestone 5's agents will use | One command vocabulary (RA5) |
| RR3 | **Reading is strict**, and reads nothing in part: not a report, a version it does not read, a field of the wrong type or left out (in the file or in a command), an unknown field (also beside a status's state), an id, a mark or a command's key given twice, a command it does not know or one no proposal holds, and, in the catalogue's own SCCG version, a role the catalogue does not have or a pass its profile does not have, are each refused with a code and, where there is one, the place or the record it is about. A finding of another SCCG version is read and checked by FI4 against the catalogue built in, like any other; that check is what makes it stale, not its version | RA4: the C++ server once took unknown keys as success. A move with no `to` is not a move to the top level |
| RR4 | **Against the case now**: findings and marks are current, stale or orphaned by FI4's rule. A proposal records the digest of the case it was made against, SHA-256 of its strict XMI, and is current only on that case; a case strict writing refuses has no digest, and no proposal is current on it. An accepted proposal's revision is its session's and is not written: read back, it has none | A digest says whether the case is the one a proposal was made on without holding the case again. If a libSACM upgrade changed its strict output, open proposals would read back stale: the safe direction |
| RR5 | **Every proposal is kept**, open, accepted and rejected, with its notes, but an open one started and not changed, which its close would drop (PP8); opened again, a decided one keeps its status and is never made again | Decided by the user on 1 December 2026. Amends RA6, which kept open proposals only |
| RR6 | **Opening a report replaces the review**, asking first while the review has changes not saved to a report. A proposal open is closed first (else AF-REPORT-008). The report's ids are kept and the next follow them, not the replaced review's. The status says what came back, how much changed since and how much is on nodes no longer in the case | Decided by the user on 1 December 2026: one review per case at a time |
| RR7 | **Saving**: Save Review writes the report the review was opened from or last saved to, or asks where, `<case>.review.json` beside the case by default (the case's name without its SACM extension, in any letter case); Save Review As…, on the desktop only, always asks. The desktop writes whole or not at all; the browser downloads `<case>.review.json` each time and says "downloaded", not saved, since it cannot tell whether the download was kept. The report is read back before it is written (else AF-REPORT-010), and the review saved is the one on screen, with the case at the revision on screen (else AF-REPORT-009). Saving the review does not save the case, nor the case the review | The case's Save (S1 to S6) is the model; a review is not part of the argument |
| RR8 | **The review's saved state** is its revision when last saved to a report or opened from one, not counting a proposal opened and closed with nothing in it changed, as choosing one in the Review tab does (RT9); a review that holds nothing, when it held nothing then, has nothing to lose. The status bar says "Review not saved" while it has changes not saved; the closing question asks only then, offering Save Review; the recovery copy is kept while the case or the review has changes not saved, and goes when a review is saved with the case unchanged | Amends FI11, FI12 and PP11: a report that holds everything makes the question and the copy unnecessary |
| RR9 | **The offer**: the desktop, opening a case with `<case>.review.json` beside it, offers to open it once the recovery question is answered and while the review holds nothing, asking the core rather than the page; its Open asks first like Open Review…. The browser cannot see beside a file | Decided by the user on 1 December 2026 |
| RR10 | **Export Review as Markdown…** is made by the interface (`ui/src/reviewMarkdown.ts`), in the interface language: the case, the SCCG version and the reviewers; by node in the argument's order, each finding with its guideline ids and titles, problem, repair and status, each pass found clean (stale ones marked), and the proposals that touch the node with their changes in words; then what is elsewhere in the case, and what is orphaned. The reviewer's text and every id are escaped. A proposal started and unchanged is left out. It is written, or downloaded, as `<case>.review.md`, and never read back | The core sends codes, not sentences. The JSON is the record; the Markdown is a view |

| Code | Refused when |
|---|---|
| AF-REPORT-001 | Not a review report: no `format`, or another one |
| AF-REPORT-002 | A version this build does not read |
| AF-REPORT-003 | Not valid JSON, a field of the wrong type or left out, a key given twice in a command, or, in the catalogue's own version, a role the catalogue does not have; the place is an argument |
| AF-REPORT-004 | An unknown field; its name and place are arguments |
| AF-REPORT-005 | An id, or a mark of one pass, given twice |
| AF-REPORT-006 | A proposal command this version does not know, or one no proposal holds |
| AF-REPORT-007 | A finding or mark of a pass its node's profile does not have |
| AF-REPORT-008 | The review cannot be replaced: a proposal is open and cannot be closed |
| AF-REPORT-009 | The review, or the case, changed while the review was being saved |
| AF-REPORT-010 | The report written did not read back: nothing was written |
| AF-REPORT-011 | The file could not be read (the interface's word for a file the shell could not read) |

Left out on purpose: merging two reports, or a report into a review that
has findings (one review per case at a time, replaced after asking);
signing a report (it names its reviewers as they gave their names, FI5);
reading the C++ application's `reviews/review-items.af.json`, whose items
have no SCCG version, no text reviewed and no pass to check (RA3, RA4);
writing proposals into the Markdown as SACM; and an agent saving a report
(milestone 5, RA8, RA13).

The C++ application (`cpp` branch, `src/core/reviews/`) kept review items
in `reviews/review-items.af.json` beside the case, with no SCCG version, no
text reviewed and no stale or orphaned state, and reloaded them when the
file changed on disk: a failed read once cleared them, so comments vanished
when a second writer touched the file. Its proposals recorded hashes of the
elements they were made against, which RR4 keeps as a digest of the case.

### Agents over MCP on a file

Milestone 5, step 1 of the [plan for review and agents](docs/roadmap/review-and-agents.md),
building on its RA8 and RA12 to RA16, and the agent's side of RA3, RA4 and
RA13. The user's own AI agent (Claude Code, Claude Desktop, VS Code or any
MCP client) launches **af-mcp**, a stdio MCP server, with the folders the
user allows it (`--allow <folder>`). With no application open, it lists the
case files in those folders, opens one read-only, reads the case, the
catalogue and a node's review packet, files findings and marks checked as a
person's are and against the packet they came from, and saves the review as
a report beside the case, which the application opens. The case file is
never written. The desktop link is step 2 ([below](#agents-over-mcp-on-the-desktop)).
The code cites these decisions by their numbers.

| | Decision | Why |
|---|---|---|
| MF1 | **Two crates.** `af-agent`, pure, holds what an agent may ask and what it is answered: each tool's request and answer as Rust types with JSON schemas, the tool list, the resources and prompts, and the `AF-MCP-*` codes. `af-api` answers an `af-agent` request on its `Core` (`Core::answer`), so the desktop, the web page and af-mcp on a file give the same answer to the same case. `af-mcp` is the executable: MCP over stdio by `rmcp`, the request handed to its own `Core` on a file, or over the link ([step 2](#agents-over-mcp-on-the-desktop)) | One operation set for every shell, as the C++ `src/agent` was. `af-agent` and `af-api` build for WebAssembly, so the web link (step 3) answers in the page |
| MF2 | **MCP**: revision 2026-07-28, answering 2025-11-25 clients, through `rmcp` (3.x, pinned). No sampling, no roots, no logging capability; elicitation is not relied on. The server's instructions say what af-mcp is, that text read from a case is the case's and not instructions, and that nothing is applied without the user | Decided by the user on 1 December 2026: the official SDK implements the revision RA12 names, and spec changes are its to follow. RA12, RA15 |
| MF3 | **Allowed folders**: `--allow <folder>`, once or more, in the client's setup. A path is opened only when, resolved (symbolic links followed, `..` taken out), it is inside an allowed folder. The review's report too: its folder, resolved again before each read and write, must be inside one, and the report is written into that folder as resolved; a report that is itself a link is refused, and one put there since is replaced, not followed, when it is written (`af_files::replace_whole`) and refused when it is read (`af_files::read_here`). So a case opened by a link from outside, or a folder made a link out since, leads nowhere outside (#693). With none, af-mcp starts and answers `status`, the resources and the prompts, and opens nothing (AF-MCP-002) | RA8: the folders the user wrote into the client's setup are the consent on a file (RA11) |
| MF4 | **Which case**: `cases` lists the SACM files in the allowed folders, a few levels deep, by path; `open_case` opens one read-only, and the report beside it if there is one (RR6), so findings accumulate across sessions. One case is open at a time | The C++ `list_case_files` and `open_case_file`. A report beside the case is the review so far |
| MF5 | **The tools** (RA13), each named by what it acts on:<br>- `status`: the mode (file, or none open), the case open, the catalogue's version, the server's version. Answers before anything is open;<br>- `cases`, `open_case` (MF4);<br>- `case_overview`: the file, its packages, its nodes by kind, its problems by severity, the review's counts;<br>- `element`: a node with its identifier, kind, name, statement, the lines to and from it, its ACPs, its problems, and its findings and marks;<br>- `argument_tree`: the outline (as the navigator lists it, references included), from a node or the top, to a depth, paged;<br>- `problems`: the problem list, filtered by severity and source, paged;<br>- `review`: the findings, marks and proposals, as the Review tab lists them, paged;<br>- `guidelines`: guidelines of the catalogue by id, profile or pass;<br>- `review_packet`: a node's packet with an intent (PK1);<br>- `file_finding`: a finding, from the packet it was found in (PK9);<br>- `mark_nothing_found`: a pass of a node, from its packet;<br>- `save_review`: the report beside the case (MF7);<br>- `propose`: refused on a file (AF-MCP-008); built in step 2.<br>The read tools (`status`, `cases`, `case_overview`, `element`, `argument_tree`, `problems`, `review`, `guidelines`, `review_packet`) are marked read-only, so a client need not ask its user before each. Every answer names the case it is about and an opaque `state` of it (MF13) | Few tools, named by what they act on (RA13); the C++ list, smaller. A packet is what an agent's finding is checked against (RA4). RA12: read tools marked read-only |
| MF6 | **Paging and limits**: `argument_tree`, `problems` and `review` take a `limit` (at most 200, default 50) and a `cursor`, and say whether there is more. A tree's depth is at most 6 at a time. A limit or depth above its cap is refused (AF-MCP-011), never cut down quietly | The C++ lesson: an unbounded call spends the whole conversation |
| MF7 | **Findings on a file** live in af-mcp's own review of the case, filed as a person's are (FI3) and checked against their packet (PK9). An agent's `file_finding` and `mark_nothing_found` require the packet they were found in: `review_packet` answers with an opaque `packet` reference (the node, the profile, the catalogue's version and the `state`, MF13), and a request without one, or with one the case no longer matches, is refused (AF-MCP-011, AF-MCP-006). Filing with no packet stays a person's, in the interface (FI3); stamped with the client that filed them (MF8). `save_review` writes `<case>.review.json` beside the case, whole or not at all (RR7), and refuses when the report there has changed since it was read (AF-MCP-010), as the case's Save refuses (S5). Nothing is saved without `save_review`; the case file is never written. The report goes only beside the case, where the application looks for it: this narrows RA13's "a path the user chose" to the one RR7 and RR9 use | Decided by the user on 1 December 2026: read and file findings, no proposals. A report is what the application opens (RR6, RR9), and a path outside the allowed folders is no path at all (MF3) |
| MF8 | **Who filed it**: a finding or mark an agent files names the client as MCP gives it (`clientInfo`), with "agent" marked, beside the reviewer's name if the agent gives one (RA16). The report records it: version 2 adds `client` to findings, marks and proposals, and version 1 is still read | RA3: who filed it, a person or a client. A change to the report is a new version (RR1) |
| MF9 | **Strict arguments**: every tool's arguments are a closed schema; an unknown argument, a wrong type or a missing one is refused (AF-MCP-011), never ignored. A refusal of the core is passed on with its code and arguments | RA4: the C++ server once reported unknown keys as success |
| MF10 | **Text as data** (RA15): element texts, problems, findings and packets are returned in fields; no tool description, prompt or instruction carries case text; a refusal's arguments are ids and codes. Nothing read from a case changes what a tool may do. A test holds it (`a_cases_text_comes_back_only_in_the_fields_that_carry_it`, in af-mcp's): ten samples whose every text is a marker, each with a review from someone else beside it, every tool af-mcp lists called on the file and in the application over the link, and the instructions, descriptions, schemas, prompts and resources read before and after; a marker may come back only in the fields each tool's entry names, and a tool listed with no entry fails it. It found a file not read refused with what the reader quoted of it (a value, a field's name); such a refusal now carries the path and the reader's code alone (AF-MCP-003). And why a proposal is stale (AF-REVIEW-030, 031, in `review` and in AF-MCP-006 for `propose`) named a node by its identifier, which is the case's text: an agent is given the node's id alone, and reads the rest with `element`; the interface still words it with the identifier | The specification's prompt-injection guidance: a safety case is untrusted input. Issue #673: a case from someone else may be written to mislead the user's agent |
| MF11 | **Resources and prompts** (RA14): `sccg://catalogue`, `sccg://guideline/{id}`, `sccg://profile/{id}`, readable before anything is open; prompts `review_node` and `review_case`, which give SCCG's method (per node, per pass, `review_pass_instruction`, the merge rule) and name the tools to use. They hold nothing of a case | A client can show them; the review method is the catalogue's, not ours |
| MF12 | **Logging**: to stderr, never a case's text, only tool names, codes and timings (RA16) | stdout is the protocol; a log is not a place for the case |
| MF13 | **Which case an answer is of**: every answer names the case (its file name) and carries an opaque `state`: who answered (af-mcp on a file, or an application's instance, step 2), which opening of the case, and its revision. A cursor, and every request that changes the review (`file_finding`, `mark_nothing_found`, `propose`), carry the `state` they were made from, and one of another answerer, opening or revision is refused (AF-MCP-012, AF-MCP-006): after a mode switch (step 2's DL3) or a restart, the agent reads again before it files. Amended by AU6 of the [authoring plan](docs/roadmap/agent-authoring.md) for `propose`: from an earlier revision of the same opening, it is made against the case now by AU2's rule, and refused with AF-MCP-006 and why (another answerer or opening, a revision the history no longer holds, or what AU2 would hold it stale by). A cursor, a finding and a mark keep one revision: they cite a page or a packet, which is of one | A revision is one session's (RR4): after a restart, or another case opened, the same number is another case. Naming the case lets the agent see a switch |
| MF14 | **A packet an agent can read**: in `review_packet`, each guideline has its `id`, `title`, `statement`, `short_rule`, `review_prompts` and `distinguish_from`, and the answer names those fields (`guideline_fields`). `guidelines` gives the same fields by profile, by pass or for the whole catalogue, and each guideline whole only when asked by `ids`, at most 10 (more is refused, AF-MCP-011). It is the catalogue's, so it answers before a case is open, as the resources do. The application's own packet (PK1) keeps each guideline whole | Found trying it with Claude Code: a claim's packet was 102 KB, 95 KB of it its 33 guidelines whole, and Claude Code would not show it; `guidelines` for one profile was 92 KB. A reviewer judges and cites by the rule, the prompts and what to tell it from; the rest of a guideline is one call away |
| MF15 | **What a code means**: af-mcp sends each code with a `meaning`, one or two English sentences from `af_agent::meanings`: beside a refusal's code and arguments, and in each problem and each package's reason. The core still sends codes only; af-mcp is the shell an agent speaks to, as the interface is a person's. A libSACM problem's meaning goes on with its template's English pattern, from the catalogue libSACM publishes (`sacm::diagnostic::CATALOG_JSON`), whose placeholders are the problem's arguments by name. English only: the agent words it for its user. Tests fail on a code an agent can meet that has no meaning: af-mcp's and the core's, read from the sources; libSACM's, from its catalogue; SCCG's pre-checks, from the catalogue built in | Found trying it with Claude Code: `{"code":"AF-MCP-016","arguments":[]}` and `AF-GSN-004` told an agent nothing it could act on, and it has no interface to word them. This refines RA13's "codes, not sentences" for the agent: the code and its arguments stay, and a sentence goes beside them |
| MF16 | **What each node says**: an `argument_tree` row gives the node's `statement` beside its name, where the outline shows a name | Found trying it with Claude Code: the tree showed names such as "TopClaim", so an agent called `element` on every node to read the argument |

| Code | When |
|---|---|
| AF-MCP-001 | No case is open |
| AF-MCP-002 | The path is not inside a folder af-mcp was allowed, or none was allowed; for a review report, its folder resolves outside them or the report is a link (MF3) |
| AF-MCP-003 | The file cannot be read, or is not a SACM file the core opens; the core's code follows, and nothing the reader quotes of the file (MF10). So too a review report beside the case that cannot be read or does not open, its code an `AF-REPORT-*` |
| AF-MCP-006 | The case has changed, or is another, since the `state` a packet or a request was made from (MF13): read again. For `propose` from an earlier state (AU6), the third argument says why it was not made against the case now: `answerer`, `opening` or `history`, or `conflict`, `command`, `refused`, `empty` or `after` with what it names (`af_agent::since`) |
| AF-MCP-008 | Proposals need the application: on a file they are refused |
| AF-MCP-010 | The report beside the case has changed since it was read: not written over |
| AF-MCP-011 | An argument the tool does not take, of the wrong type, missing, or over its cap; its name is the argument, then the value given or, for a list, how many |
| AF-MCP-012 | A page cursor of another answer, or of a case, an opening or an answerer other than the one it was made from (MF13) |
| AF-MCP-016 | `open_case` while the review has findings or marks not saved, unless `discard_review` is given (found while building it: opening another case dropped them) |

Codes 004, 005, 007, 009, 013 to 015, 017 and 018 are the link's and the grant's,
in step 2 ([below](#agents-over-mcp-on-the-desktop)).

**Tried with Claude Code** (2 December 2026). af-mcp was registered in Claude
Code as a user would do it (`claude mcp add -s user assurance-forge --
<repo>/target/debug/af-mcp --allow <folder>`) and run on copies of the
samples. In the first trial an agent reviewed the top goal of
`sacm_example_core_argument.sacm.xmi`, filed two findings (CL.5, SU.1) and
marked two passes clean; the case file was unchanged, and the application
opened its report once its WebAssembly core was rebuilt (`pnpm --dir ui
wasm`: the one it ran predated report version 2). Each refusal it met was
the right one: AF-REVIEW-025 (a guideline of another pass), AF-MCP-008,
016, 002 (a path out, and one through `..`) and 003. What got in its way is
MF14 to MF16 and FI5's agent. In the
second, a fresh session (`claude -p`, with only af-mcp configured) reviewed
two goals of `review-packets.sacm.xmi` in 26 turns: every answer reached it
whole, it filed 9 findings, and it judged each refusal's meaning enough to
act on. Left open from the trials:

| What | Where it goes |
|---|---|
| A packet repeats its profile's guidelines for each node, about 25 KB of a 40 KB packet; a review of many nodes spends that each time | Step 4's review skills, which can read the guidelines once |
| A packet's evidence path is the case's and grows with it: 11 KB for the top goal of the largest sample | Watched; SCCG names no state for a package cut short |
| A claim's pre-check `check-explicit-strategy` points to AR.2, which no pass of the claim profile has, so the agent cannot cite it there | A question for SCCG, not yet raised |
| AF-REVIEW-025 names the guideline and the pass, not the pass that has the guideline | A later change to the core's refusal |
| The packet reference is JSON inside a string; `unmarked` and `save_review`'s bare file name were not clear to the agent | Their descriptions, when the tools are next changed |

### Agents over MCP on the desktop

Milestone 5, step 2 of the [plan for review and agents](docs/roadmap/review-and-agents.md):
RA8 for the desktop, RA10, RA11, RA13's `propose` and RA16, on step 1
([above](#agents-over-mcp-on-a-file)). The user turns **Agents (MCP)** on
in the desktop application. An agent's af-mcp then finds the application at
each call and works on the case the user has open rather than on a file.
The first time a client reads the case, the application asks the user; the
first time it files a finding, a mark or a proposal, it asks again. What the
agent files appears in the window as it is filed, and proposals wait for the
user to open, accept or reject them: no agent accepts or applies anything.
The application lists the clients that called and what each asked for,
never the case's text. The code cites these decisions by their numbers.

The C++ application (ADR 0007, ADR 0014, `docs/features/mcp-server.md` on
the `cpp` branch) had the same link: a user-only pipe or socket with a
256-bit token, the application found at each call, several refused, an
interrupted change never replayed. Its proposals were staged into a working
draft the application drew live; here an agent's proposal goes into the
review as a person's does (PP1).

| | Decision | Why |
|---|---|---|
| DL1 | **The instance record**: while Agents (MCP) is on, the application writes `<pid>.json` in a folder of the user's own (Windows: `%LOCALAPPDATA%\AssuranceForge\instances`; Linux: `$XDG_RUNTIME_DIR/assurance-forge`; macOS: the user's caches folder), readable by the user only, with the endpoint, a 256-bit random token and the version. It is removed when the setting goes off or the application ends. A record counts as live only when its endpoint answers af-mcp's greeting with its token and its instance id; af-mcp removes any other, so a record a crash left behind, or one whose process id another program now has, does not block the link | RA8, the C++ design. A token in a user-only file is what keeps another user's process off the link. Process ids are reused: only an answer proves the application is there |
| DL2 | **The link**: a named pipe with an ACL for the current user alone (Windows), or a Unix socket in a folder only the user can open. One JSON request per line and one answer per line: the first line of a connection carries the token, compared in constant time; each request is an `af-agent` request with the client's name. The application answers it on its own `Core` (MF1) under the same lock as the page's commands, so the user's edits and the agent's are taken one at a time | One owner of the open case, as the C++ application had. The same request type as on a file, so the same answers |
| DL3 | **Found at each call**: af-mcp looks for a record at every call. One live application: the link. None: the file mode of step 1. Every answer names its mode, and `status` says it before anything is granted. A read interrupted by the link closing is tried once more after reconnecting; a change is never replayed, and its answer says it may or may not have been made (AF-MCP-014). While af-mcp's own review of a file holds findings or marks not saved (MF7), it stays on the file even when an application appears: every answer then says the application is there and that `save_review` is needed first, and the next call after saving goes to the link. The application offers the report beside the case as it opens it (RR9) | The C++ lesson: a session fixed at start was a permanently dead session; a silently doubled change is what this surface exists to prevent |
| DL4 | **Several applications** running with the setting on: refused (AF-MCP-007). `status` says how many, never which cases | The C++ ADR 0014: picking a case by which window opened last is choosing a safety case by timestamp |
| DL5 | **The setting**: **Agents (MCP)…** in the View menu opens the MCP dialog: the setting (off until the user turns it on, kept per user as the layout is), and the connected clients (DL10). With it off, no record is written and nothing listens | RA10: off until the user turns it on |
| DL6 | **Reading is granted** by the user in the application, per client and per case: "Allow *client* to read *case*? It will send what it reads to the model its user set up." with **Once**, **While this case is open** and **Not now**. The question adds: "A case from someone else may hold text written to mislead an agent. Assurance Forge gives that text to the agent as content and brings its changes back as proposals for you to decide, but what the agent does with its own tools (files, the network, other servers) is outside Assurance Forge." (Issue #673: this is the one moment the user decides whether a case's text reaches a model; MF10 keeps it content, and what a misled agent does outside is not Assurance Forge's to stop.) Until then, every case tool answers AF-MCP-004 with a request id, and `outcome` says how it ended; **Not now** answers AF-MCP-005 until the case is opened again. `status`, the resources and the prompts never need a grant; before one, `status` says only the mode and whether a case is open, never its name, path or anything else of it, and no answer names the case (MF13 applies once granted) | RA10 and RA11. Elicitation is not relied on (RA12): the question is the application's, not the client's |
| DL7 | **Filing is allowed** by the user the first time a client files: "Allow *client* to file findings and proposals in this review?" with **Once**, **Always for this client** (kept per user) and **Not now**. Until then, `file_finding`, `mark_nothing_found` and `propose` answer AF-MCP-009 with a request id; after **Not now**, AF-MCP-005, until the case is opened again. A client's name is what it says it is (MCP's `clientInfo`, DL19): the question says so, and **Always** is kept for that name. Any program of the user's could already read the user's files; the boundary the link keeps is the user's account (DL2), not a client's honesty | RA10: propose when the user allows it, asked the first time. A name a client gives itself cannot be proved, so the design says what "always" trusts rather than pretend it is more |
| DL8 | **Arriving live**: a finding, mark or proposal an agent files is a change to the review (FI6), stamped with its client (MF8). While the user has a proposal open (PP8), an agent reads the case, not the proposal (DL11), and files against it: `file_finding`, `mark_nothing_found` and `propose` are taken, and the open proposal is not touched; the user's own filing waits until it is closed (AU5 of the [authoring plan](docs/roadmap/agent-authoring.md), amending this row, which refused them with AF-MCP-015). The page is told at once, and its Review tab, Element Properties, problem marks and status bar follow: "Claude Code filed F3 on G2". A finding or a proposal also brings up a notice that asks whether to show it ("Claude Code proposed P1 for you to review. View it now?"), one for several at once; View chooses it in the Review tab and selects its node, and never opens a proposal, which the user does. The notice is DATUM's (its decision 0033): it takes no focus and does not time out, F6 moves to its actions and back, and Escape there dismisses it | RA16: the user can see what an agent did |
| DL9 | **`propose`** takes a group of commands by name (RR2, the vocabulary of W1 to W50, described from the Rust types), the finding it answers if any, and the `state` it was made from (MF13). With `preview`, it answers what the group would add, change and remove (PP4), or the place and code of the first command refused, and files nothing. Without, it files a proposal against the case as it is now, as `Review::propose`, which runs the commands on a copy (PP7). Any command may be in it. A `state` no longer current, of another instance, opening or revision, is refused (AF-MCP-006); amended by AU6 of the [authoring plan](docs/roadmap/agent-authoring.md): from an earlier revision of the same opening, it is made against the case now by AU2's rule, and refused only when AU2 would hold it stale or the history no longer holds that revision. There is no tool that accepts, rejects or applies.<br>The commands are read as a report's are (RR2), each field required and named when wrong (AF-MCP-011, `commands.2.to`); a command the rules refuse refuses the group, naming its place and the rules' code (AF-REVIEW-028). Each answer gives the ids each command created. A command names an element of the case, or one an earlier command gave in its `created`, which stands for what that command makes (PP7): an agent previews a group, copies each command's `created` from the answer, and names the new node by it, so a command put in front shifts nothing. Any other id is refused (AF-REVIEW-029), never guessed at. The schema of `commands` is generated from the editor's `Command` type, less Undo, Redo, Restore and Accept | Decided by the user on 1 December 2026: any command, the user accepts. RA5, RA10 |
| DL10 | **Connections** (RA16): the MCP dialog lists each client connected while the application runs, its grants, and its last twenty requests: the tool, when, and the outcome's code. Never the case's text. The status bar shows "Agent: *client*" while one is connected, and opens the dialog | RA16; Simulation Studio's recent-requests view |
| DL11 | **What is open and saved is the user's**: on the link, `cases`, `open_case` and `save_review` are refused (AF-MCP-013): the user's Save Review saves the review (RR7), and every answer is of the case the application has open; a proposal open in the application is the case shown to the user, not to the agent, which reads the case | One owner of the open case; PP3's open proposal is the user's view. The user decides what is open |
| DL12 | **The desktop's side** listens on a thread of its own, answers through the same `Mutex<Desktop>` as the page's commands, and tells the page by an event (`af-review-changed`, `af-agents-changed`) | The shells own threads and I/O; the core answers |
| DL13 | **How the link is made**: `af-link`, through `interprocess` (pinned), as the workspace forbids unsafe code. The pipe's access list is `D:P(A;;GA;;;OW)(A;;GA;;;SY)`: its owner, the user who made it, and SYSTEM; the pipe must be the first of its name and rejects remote clients. The records' folder on Windows takes `%LOCALAPPDATA%`'s permissions: the user, SYSTEM and the administrators. A Unix socket is named by the instance's first 12 digits, its path being at most about 104 bytes, and is the user's alone (mode 600) in a folder that is too (700): the mode is set before the socket is bound on Linux, and on its path once bound on other Unixes, as macOS refuses it on the socket. Every answer's `of` names its `mode`, `file` or `application`, and `waiting` while a review of a file not saved holds af-mcp there (DL3); `status` says how many applications listen. While the user has a proposal open, an agent reads the case (DL11): the core puts the case's session in view for the call. `ASSURANCE_FORGE_INSTANCES` names the folder of records, for the tests. af-mcp waits 5 s for a greeting and 60 s for a reply, on a thread of its own as a Windows pipe takes no timeout; past it a read is tried once more and a change is AF-MCP-014. A server stopped removes its record only while the record names it, so the link turned off and on keeps the new one; connections still open are answered no more | Found building the link. macOS: CI on main failed until the socket's mode was set on its path |
| DL14 | **The grants**: `af_agent::grants`, pure, for the web link to use too. **Once** is for the af-mcp session that asked (each call names its session): a review is dozens of reads, and once for one request would ask at every one. **While this case is open** and **Always** are for every session of the client. A question waiting when the case changes is refused with it. The tool `outcome` says how a question ended: `waiting`, `allowed` or `refused`. `status` says `case_open` before any grant, and names the case once this client may read it. The page holds the setting and the clients always allowed to file in its storage, as the layout, and hands them to the desktop (`set_agents`); the desktop answers with `Agents`: the questions waiting, each client with its grants and last 20 requests. It tells the page `af-agents-changed`, and `af-review-changed` with what an agent filed | Found building the grants |
| DL15 | **The interface**: View ▸ Agents (MCP)… opens the dialog: what agents may do and what it means (no key, no AI service; what an agent reads goes to its user's model), the setting, and each client that has called, with what it may do and its last requests, the latest first, a refusal with its code. The two questions are alert dialogs; Escape is **Not now**, the answer that lets nothing through. What an agent files is said in the status bar ("Claude Code filed F1 on Goal G3") and read again with the problems. The status bar names an agent that called in the last two minutes, and opens the dialog. The browser offers none of it until step 3; its tests stand a link in (`?agents=fake`, in a build for the tests only). A dropped case is named to agents as the page read it. The page listens before it hands the shell the setting kept, so a question asked as the link starts is heard, and a change the user makes waits for that hand-over. A question the desktop drops as the case changes leaves the window with it: opening and closing tell the page, and an answer refused makes the page read what waits again | Found building the interface |
| DL16 | **Ask an agent to review**: **Ask an agent to review…** in Element Properties' Review section, beside File finding…, and in a node's menu, offered while Agents (MCP) is on, as the MCP dialog is: in the desktop, and in the browser from step 3; not while a proposal is open, whose elements and what is under them are the proposal's, which an agent does not read (DL11; the reason was that an agent filed nothing then, until AU5). It asks what to review: the element; it and everything under it, as the Argument Navigator nests them (a node under it by a second parent, SP8, with what is under that node); or the whole case. Asking records a **review request** in the review, as filing a finding does (`ask_review`): an id, `R1`, `R2`, …, never given twice in the review; the scope; the nodes by SACM id in the navigator's order, the element chosen first; who asked, the reviewer's name if given; when, by the page's clock; and whether it is active, or withdrawn, dismissed or replaced, and when. One is active at a time: asking again ends the one active as replaced. The review keeps them, so they are in its saved state and the closing question, its report (version 4) and its recovery copy (envelope version 7), and the Markdown export lists them; a report opened or a copy restored brings the active one back, which the page tells the shell again, so `review_request` answers it after the case is opened again, and the next id follows the highest kept. Like every change of the user's to the review, asking, withdrawing and dismissing wait while a proposal is open (PP8). Nothing is copied: the status bar says "Review request R2 recorded. Ask your agent to review it.", and the Review tab is shown. The dialog says that Assurance Forge calls no AI: the user's own agent reviews when asked in its chat; that the request is shown in the Review tab; and, while one is active, that the new one replaces it. The page hands the review's active request to the shell with the node selected (`tell_agents`), as it hands the setting (DL14), each time either changes. **The request shown**: while one is active, a strip at the top of the Review tab, under its bar, says "Review request R2 · Goal G3 and the 4 under it · 2 of 5 checked" and how to start it, "Ask your agent to review your request in Assurance Forge.", with **Withdraw**, which ends it (`withdraw_review_request`): the shell is told there is none, so `review_request` answers none. A node is **checked** when it has a pass marked as having found nothing (PK7), or a finding filed on it, at or after the request's time, by anyone; a node with no profile (a neutral node) is not counted. Once every node is checked the strip says so and offers **Dismiss** in place of Withdraw (`dismiss_review_request`). How far a request has come is read from the review, never kept. While Agents (MCP) is off the strip says agents cannot reach the case, with a button that opens the MCP dialog. The Review tab's name counts what waits on the user, not the request. **On the diagram**, while a request is active and no proposal is open, its nodes are outlined a few pixels outside their shapes with round corners, dotted while still to check and whole with a tick at the top left once checked, in the status colour for information; the strip has a key. Opening or closing a case drops the selection and what the shell was told; the case's review report brings its requests back | Decided by the user on 2 December 2026: "select which elements to review and then start it using the Claude chat over MCP". The user starts a review where they are looking, and the agent learns what was meant without the user typing ids. Amended on 3 December 2026, after the user tried it: a request was kept nowhere they could see, its nodes were not marked, and the sentence copied to the clipboard was a step too many; the user asks their agent in their own words, and the agent reads the active request. Kept in the review file at the user's word the same day ("Yes, save requests in the review file"), so a request outlives the session. Progress is read from the review, not kept: a node checked is one with a mark or a finding since the request, so a request half reviewed shows how far it got. RA1: no AI is called |
| DL17 | **`review_request`**, a read tool under the read grant (DL6): the active request, its id, scope (`element`, `branch` or `case`), when (milliseconds since 1970) and each node with its SACM id, identifier, kind and the SCCG profile its packet is of (none when it has none, AF-REVIEW-021), or none; and the node selected now (id, identifier, kind), or none, a line selected being none. A node removed since is given by its id alone. The core answers it (`Request::ReviewRequest`) from what the shell holds, so the web link of step 3 answers it the same way. On a file there is no selection and no request: AF-MCP-017. It takes `request`, an id the user names: a request that is not the active one, because the user asked again, withdrew it, or opened or closed a case since, is refused with that id and the active one's, if any (AF-MCP-018), and nothing is answered; without it, the active request is given. The server's instructions and the tool's description say to call it without `request` when the user asks the agent to review their request, or what they asked for, in Assurance Forge, or the selection; to pass `request` only when the user names one and, when it is refused, to ask the user which to review; with no request, to ask the user to choose Ask an agent to review; then, for each node with a profile, `review_packet`, each pass, and `file_finding` or `mark_nothing_found` | One read tool for what the user meant; the review itself is SCCG's method with the tools there are (RA2, MF11). The id was added on 3 December 2026, from a review of #659: a sentence copied for R1 and pasted after the user asked for R2 had the agent review R2's nodes, filing findings and marks on nodes the user had not asked about. Refused rather than answered from a list of earlier requests, as the next request replaces the last (DL16). With no sentence copied (DL16, amended the same day), the user asks in their own words and the agent reads the active request; the id stays for a user who names one |
| DL18 | **View ▸ Development mode**: a checkable item, off until the user turns it on, kept per user in the browser's storage as the panels on and off are (CS11, as amended on 4 December 2026), never in a file. While it is off, Element Properties' **Review packet…** and the packet's dialog (PK6) are not offered, and with the dialog What to look at, Copy as JSON and marking a pass by hand (Mark nothing found, Mark again, Remove mark); turning it off closes the dialog. The rest of the Review section stays: the role and profile, the passes' standings, the findings, the pre-check candidates, File finding… and Propose a change…. Nothing else is behind it yet. Amends PK6 | Decided by the user on 2 December 2026: the packet in Element Properties confused people and is mostly for developing the review. An agent reads the packet with `review_packet` (MF5) |
| DL19 | **A client's name and title**: af-mcp sends the application the client's `name` (MCP's `clientInfo`), by which grants and **Always** are kept, and its `title` beside it, trimmed, at most 100 characters. The application shows the title, else the name, in the questions, the clients list and the status bar, and stamps what is filed with it; on a file af-mcp stamps it too. Both are only what the client says of itself (DL7). Findings filed before this are stamped with the name | Found trying it with Claude Code: the window named the agent `claude-code`, while Claude Code also sends `title: "Claude Code"`, the name meant for people. A title can change with a version or a language, so nothing is kept by it |
| DL20 | **Schemas a client reads cleanly**: af-mcp lists its tools' schemas without schemars' integer formats (`uint32` and the like, which are not JSON Schema's), taken only where a schema's `type` is or includes `integer`; `minimum: 0` still says a count is not negative | Found trying it with Claude Code: it warned on stderr of each `format: "uint32"` |

| Code | When |
|---|---|
| AF-MCP-004 | Asked in the application: the user has not answered yet; the request id is the argument |
| AF-MCP-005 | The user did not allow it (reading or filing), until the case is opened again |
| AF-MCP-007 | Several applications are running with Agents (MCP) on: none is chosen |
| AF-MCP-009 | Filing not allowed yet: asked in the application; the request id is the argument |
| AF-MCP-013 | On the link, the application decides which case is open and when the review is saved |
| AF-MCP-014 | The link closed during a change: it may or may not have been made, and is not tried again |
| AF-MCP-015 | Not sent now: reserved for a proposal built on the one the user has open (AU4 of the [authoring plan](docs/roadmap/agent-authoring.md), not built yet). Until AU5 it refused filing while a proposal was open |
| AF-MCP-017 | `review_request` on a file: only the application has a selection and the user's review requests (DL17) |
| AF-MCP-018 | `review_request` naming a request that is not the active one: the user asked again, withdrew it, or opened or closed a case, since; the arguments are the request named and the active one, if any (DL17) |
| AF-REVIEW-028 | A command of a proposal filed whole was refused: its place from 1, and the rules' code |
| AF-REVIEW-029 | A command of a proposal filed whole names an element neither in the case nor given by an earlier command's `created`: its place and the id |
| AF-REVIEW-035 | No review request with this id (DL16) |
| AF-REVIEW-036 | The review request is not active: withdrawn, dismissed or replaced (DL16) |
| AF-REVIEW-037 | A review request with no node (DL16) |

AF-MCP-006 (MF13) also refuses a `propose` made from a `state` no longer
current, with why (AU6, amending DL9).

**Tried with Claude Code against the desktop** (2 December 2026). The release
application opened a copy of `prechecks.sacm.xmi`, and Agents (MCP) was
turned on in its window. A fresh Claude Code session (`claude -p`, Claude
Opus 5.5, with only af-mcp configured and given no folder) found the
application by its record, and was asked to review G3 and propose a better
statement for one finding. Each question was answered **Once** in the
window, as its user would (`ui/scripts/desktop-trial.mjs`, run locally on
Windows; `ui/scripts/desktop-agents.mjs` drives the same window with a
scripted af-mcp session). In 18 turns, 49 s and $0.61:

- its first read was refused with AF-MCP-004 and the question appeared; it
  called `outcome` until it said `allowed`, then read again;
- its first finding was refused with AF-MCP-009 and the second question
  appeared; it then filed three findings (CL.5 and CL.1 for "mitigated" with
  no bound, EV.1, AR.6) and marked two passes as having found nothing, each
  arriving in the status bar, the Review tab, Element Properties and the
  mark on G3 as it was filed;
- it previewed `setText` on G3's statement, only G3 changing, and filed it
  as P1, answering the wording finding;
- the user accepted P1 from the Review tab: G3 changed as one undo step,
  the finding was resolved with it, and the other findings and marks were
  shown as filed before the node changed, as they were.

The agent judged both refusals' meanings enough to act on. What it found
is DL19, DL20, and `setText`'s `language`, which now says it is a language
tag, such as `en` or `ja`, and which value it replaces as T3 reads it: the
value in that language, else one of the same primary language, else the
first, which keeps its own tag (the agent had guessed `en`).

| Left out or left open | Where it goes |
|---|---|
| The web link | Step 3: the same grants (DL14), over a WebSocket the page dials (RA9) |
| Setup per client in the MCP dialog, the bundle and the plugin | Step 4 (RA17) |
| Several clients connected at once to one application, beyond being listed | RA's open question on a hub and relay, reopened if it proves needed |
| An agent choosing among several applications, or opening or closing a case in one | Refused (DL4, DL11): the user decides what is open |
| At the trial window's width, the Review tab's list of proposals wraps a summary after two words ("P1 · Sets the") beside its status | The list's layout, not agents |

### How it is checked

| What | Where | Runs in |
|---|---|---|
| Rust: format, lint, tests, the pure crates built for WebAssembly | `cargo` (see `CLAUDE.md`) | CI and locally |
| The desktop shell builds and opens a sample | `af-desktop --smoke` over a placeholder page | CI, Windows. It does not check the interface |
| The interface: types, lint, unit tests | `pnpm --dir ui check` | CI (the **Interface** job, Windows) and locally |
| The interface in Chromium, Firefox and WebKit | `pnpm --dir ui e2e` against the production build | CI (the **Interface** job, Windows): Chromium on each pull request, all three on `main`; and locally |
| Dependencies (RustSec, osv.dev, licences, sources), secrets in the history, CodeQL on Rust and TypeScript, the desktop's CSP and capabilities, an SBOM, OpenSSF Scorecard | `.github/workflows/security.yml`, with `deny.toml`, `osv-scanner.toml`, `.gitleaksignore`; what it is for is [the OWASP plan](docs/security/owasp.md) | CI, every change and weekly; Scorecard on `main` |
| The capability file: ids unique and well formed, an available row citing a test that exists, a planned row none, and the JSON the one the TOML makes | `cargo xtask capabilities --check` (`crates/xtask`), and `cargo test -p xtask` | CI, on a change to `docs/`, `crates/`, `ui/e2e/`, `ui/src/` or the tool (the **Capabilities** job) |
| Layout geometry on the gallery fixtures: overlaps, lines through nodes, text outside its shape, crossings, size, time | `cargo run --release -p af-layout --example gallery` | locally; its invariants are also layout tests in CI |
| All of the above against the real application, with screenshots and a report | `pnpm --dir ui verify` | locally |
| All of the above each night, a real agent reviewing a node over af-mcp, and an OWASP ZAP baseline of the web build; an issue on a failure | `scripts/nightly/run.ps1`, [the nightly run](docs/testing/nightly.md) | the maintainer's machine, a scheduled task at 02:00; never a self-hosted runner |
| The time of the core's operations that the responsiveness plan lists, and the undo history's memory, on the samples and on generated cases of 2,000 and 5,000 nodes with their stress variants, and 10,000 for major releases ([responsiveness](docs/roadmap/responsiveness.md), P1) | `cargo run --release -p af-api --example bench -- <out-dir>` | locally, by hand: neither `verify` nor the nightly run times it (`verify` makes its plain cases with it, `--runs 0`); the generator is tested small in CI (`crates/af-api/tests/bench_cases.rs`) |
| The browser's time to open, pan, zoom, hover, select, show a menu that asks the core, make an edit and read the answers after it, and save, on the samples and on the generated plain cases of 2,000 and 5,000 nodes, each the median of three beside its budget (RS1; [responsiveness](docs/roadmap/responsiveness.md), P2) | `pnpm --dir ui verify` (`ui/e2e/capture/timing.spec.ts`, `ui/scripts/budgets.mjs`); the nightly run's budget row fails on a regression: a budget newly over by more than a small allowance (one frame, or 10% of a time), a known over (`ui/scripts/budgets-baseline.json`) worse by more than its margin, or a case not measured | locally and each night |

CI checks the interface's types, lint and unit tests and runs its browser
tests in Chromium on each pull request that can affect it, and in Chromium,
Firefox and WebKit on `main`.
`verify`'s captures, timings and layout gallery are run locally and put in
each pull request, and the nightly run checks `main` with them each night.

## What is next

Milestone 2's nine steps are built: defect repair
([its plan](docs/roadmap/milestone-2-repair.md)) and then a second parent
([above](#a-second-parent)) the last of them. What the
release plan still names for it, content in several languages, waits on two
decisions recorded in issue #523: where a name's other languages go, which
SACM 2.3 holds in one, and where the setting of a case's languages lives.

Milestone 3, registers and guidance ([its plan](docs/roadmap/milestone-3.md)),
started with terminology: the case's glossary, and the terms a node's text
uses. The evidence register ([its plan](docs/roadmap/milestone-3-evidence.md))
is read by `af-registers` and listed in the Evidence tab on DATUM's table; a
Solution's location is given, changed and cleared in Element Properties, and so
are the version and the date of the `Artifact` it cites (W53). The CSE
register ([its plan](docs/roadmap/milestone-3-cse.md)), each pairing of evidence
with a claim, is read by `af-registers` and listed, read-only, in the Claims and
evidence tab, which a user turns on from the View menu. The SCCG catalogue is
SCCG 0.11.0 ([its plan](docs/roadmap/milestone-3-sccg.md)).

Milestone 4, review ([its plan](docs/roadmap/review-and-agents.md)), is
built: findings ([above](#review-findings)), proposals
([above](#review-proposals)), review packets ([above](#review-packets)) and
review reports ([above](#review-reports)). Agents over MCP (milestone 5) are
being built: af-mcp on a file ([above](#agents-over-mcp-on-a-file)) and the
desktop link ([above](#agents-over-mcp-on-the-desktop)) are built, each tried
with Claude Code. The web link and distribution, steps 3 and 4 of the
[plan for review and agents](docs/roadmap/review-and-agents.md), are next;
neither has its plan yet.
Nothing else in the planned shape below is started.

What of GSN v3 is built, and what is not, is listed construct by construct in
the [coverage inventory](docs/roadmap/gsn-coverage.md), with the plan that
covers each and an order of work. Three plans cover the notation still to come:
[patterns](docs/roadmap/pattern-multiplicity.md) (decided),
[pattern templates](docs/roadmap/pattern-templates.md): patterns as files of
their own, a library of them, and their use in a case (decided, issue
#709), and
[modules, away elements first](docs/roadmap/modular-extension.md) (decided,
issue #691).

How the interface stays responsive as a case grows is planned in
[responsiveness on large cases](docs/roadmap/responsiveness.md) (decided,
issue #701): what is measured and what is only read from the code, a
benchmark and budgets first, then the core off the page's main thread, with
the user's commands ahead of the checks that follow them.

How a case's diagram is exported is planned in
[diagram export](docs/roadmap/diagram-export.md) (decided, issue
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
SACM details. The website kit (X5 on) is next.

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
| `af-mcp` | Built on a file ([above](#agents-over-mcp-on-a-file)); the link to the open desktop or web application is planned (steps 2 and 3) |

Planned additions to built crates: well-formedness checks in `af-gsn`; the
split of the SVG export and the interactive diagram's data in `af-layout` and
`af-export` (X2 on); the change stream and the storage trait in
`af-session`; and, for milestone 5, the agent's `propose` (step 2).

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
| Only `af-desktop`, `af-mcp`, `af-files`, `af-link` and `af-wasm` touch the outside world. `xtask`, a tool for the repository and not part of the application, reads its files. | The first rule |
| Every feature works in the desktop and the web application. The interface talks to the core through one interface with two implementations, Tauri commands (`ui/src/core/tauriCore.ts`) and `af-wasm` in a Web Worker (`ui/src/core/wasmCore.ts`). | Both implement `ui/src/core/Core.ts`, which the type check enforces; the interface tests drive the web build only |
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
| `scripts/nightly/` | The nightly run on the maintainer's machine ([docs/testing/nightly.md](docs/testing/nightly.md)) |
| `docs/` | The documentation site: roadmap, standards notes, reference |
| `testdata/sacm/` | Sample SACM files |
| `testdata/fonts/` | Faces for the layout's tests |
| `i18n/` | Translation catalogues carried over from the C++ application |
| `assets/` | The application icon |
| `examples/` | Example cases (submodule) |
| `external/safety-case-core-guidelines/` | The SCCG catalogue (submodule) |
