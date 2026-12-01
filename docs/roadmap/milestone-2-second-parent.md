# Milestone 2, step 9: a second parent

**Authority: plan.** This page says how the editor gives a node another
parent, how the Argument Navigator lists a node that has several, and in what
order it is built. It is short-lived: when the last goal is done, what it
decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and the mapping record, and this page is removed.

## The outcome

GSN v3 allows an element several parents. §1:2.2.2: "A GSN goal structure is
a directed acyclic graph. This means that the graph does not allow loops,
although one element can have multiple parents and children." Its guidance
says the same of a goal (p. 67: one "may also form part of the supporting
argument of other parent goals") and of a solution (p. 70). A context shared
by two goals, such as a test plan both rely on, is the common case.

Until now the editor could not make one. A file that had one was read and
drawn (W18, the gallery's `gallery-shared-support`), but an element was
added under one node and moved from one node, and on 25 November 2026 a
second parent was ruled out, believing GSN did not allow it. On 1 December
2026, shown the text above, the user decided that the editor complies with
the standard: a node can be connected to another parent. A second parent is
not reported as a problem, since GSN allows it; a loop still is (AF-GSN-001).

Tracked in issue #623. It comes before milestone 4's step 4 (review reports), because trying the
review packets showed it missing.

### Done when

1. A Context, an Assumption or a Justification is connected to another Goal
   or Strategy; a Goal to another Goal or Strategy; a Solution to another
   Goal. Only places GSN allows are offered, and a place that is not says
   why.
2. In every sample, each node that can be connected goes to each place it
   may, and the file stays valid, reads back with the node under both
   parents and no new finding, and writes strictly.
3. A connection adds one line: the node, its text, what is under it and its
   first parent are as they were. It is one undo step.
4. The Argument Navigator lists the node under each parent.
5. It works from the menu and the keyboard, in the desktop and the web
   application, in English and Japanese, with browser tests in Chromium,
   Firefox and WebKit.

### Out of scope

- **A Strategy under a second Goal.** In SACM a Strategy is the `reasoning`
  of one inference, whose `target` is one Claim (E1). Two parents would be
  one reasoning on two inferences, which the reading rules do not draw as one
  node. It needs a mapping decision of its own.
- **A counter goal or counter evidence that challenges a second thing**, and
  a connection into another argument package (the Modular Extension's away
  goals).
- **Moving a node that has several parents.** It stays refused
  (AF-EDIT-016): there is no one line to move. A line is removed (W37), and
  the node moved then.
- **A drag.** Decided with the user: the menu, as Move, is enough for now.
- **Review packets.** A node with several parents keeps `PARENT` and
  `INHERITED_CONTEXT` not implemented (PK5) until SCCG answers its issue
  #28.

## Decisions

| | Decision | Why |
|---|---|---|
| SP1 | The editor gives a node another parent, where GSN allows it. A second parent is not a problem; a loop is | GSN v3 §1:2.2.2, and its guidance pp. 67 and 70. Decided by the user on 1 December 2026, replacing the ruling of 25 November 2026 |
| SP2 | Which nodes: a Context, Assumption or Justification, a Goal, and a Solution, each already drawn under at least one node. Not a Strategy, a counter goal or counter evidence (AF-EDIT-048). A node under none is moved, not connected (AF-EDIT-049) | Decided by the user: all but a Strategy (see "Out of scope"). A node with no parent has nothing to keep, and **Move…** is the edit for it |
| SP3 | Where: as an add places the node's kind (W1, W3 to W7), with its join kept, as a move keeps it (W22): what is reached by `SupportedBy` gets a support line, what is reached by `InContextOf` a context line. Not under a node it is under already (AF-EDIT-019), not under itself or what is under it, which would be a loop (AF-EDIT-018), not into another argument package (AF-EDIT-020), and not a Solution under a Strategy (AF-EDIT-003) | The rules of an add and a move, so one picture of where a node may go. §1:2.2.2 forbids the loop |
| SP4 | The writing rules are W47 to W50 of [the mapping record](../standards/sacm-gsn-mapping.md#connecting-a-node-to-another-parent): a new relationship as an add makes it, or the node added to a Strategy's inference | A connection is a SACM operation like every edit; nothing the node already has is changed |
| SP5 | Asked of the core in two steps, as a move is: `connect_targets` says, for every node, whether the node may be connected there and why not; `connect_node` makes it, at the revision the targets were of | One answer for the menu, the canvas and the refusal |
| SP6 | From the menu: **Connect to another parent…** starts choosing. The canvas draws the places the node may be connected to in full and the rest faint; a click on a place connects it, and a click on another says why not and keeps the choice open. A place's own menu offers **Connect … here**. Escape, or **Cancel**, gives it up. The prompt is beside the zoom controls | Decided by the user: like Move (M3, M4). The keyboard reaches it through the menu key (WCAG 2.5.7) |
| SP7 | After a connection the new parent stays where it was on screen, and the node connected is selected | As M5: the user was looking at the place they chose |
| SP8 | The Argument Navigator lists a node under each of its parents. The row under the parent the diagram places it by (its first) is the node, with what is under it. Each other row is a **reference**: a leaf, marked in words and by a sign as the same node shown elsewhere. Selecting a reference selects the node; a node selected on the canvas marks its own row, and opens the branches above it | Decided by the user: under each parent. A reference is a leaf so a shared branch is not listed twice, and a large case's tree stays its size |
| SP9 | Removing one of the lines is W37, as now; the node stays under its other parent. Removing the node removes every line it has (W18) | Already built: nothing new to decide |
| SP10 | The line to a second parent is drawn without passing through a node, measured by `af_layout::check` on the gallery and on a case with a context of three goals. Measured, it passed through none: it ran above the row, crossing the line into the goal between, which no route there avoids. What was wrong was its end: it entered the context's side where the line from the goal between did, one arrowhead on the other. A context line into a node another context line already enters now enters a quarter of its height above the middle, then below, then further out; the first still enters the middle | Trying the review packets sample showed the line of a third goal to a shared context running back over the second goal |

## Settled in building

- **The reference row** (SP8). It shows the node's text behind "↪", quieter and in italics, with the identifier in its column. A screen reader hears "also under this parent; its own row is elsewhere in the tree": the diagram places a node under its deepest parent, not always its first. A reference by context comes after what is beside the parent (its context and what challenges it), and one by support after its own support, so that it sits where the line runs. Its tree value is the parent's id and the node's, so it stays the same as rows come and go.

## The pieces

| Piece | Where |
|---|---|
| The rules: where a node may be connected, and the SACM operations | `af-gsn` (`commands::connect_targets`, `commands::connect_node`) |
| The command, as one revision and one undo step | `af-session` (`Session::connect_node`) |
| The contract: `ConnectTargets`, `connect_targets`, `connect_node` | `af-api`, `af-wasm`, `af-desktop` |
| The outline's reference rows | `af-layout` (`outline`), `ui/src/outline.ts` |
| The line to a second parent | `af-layout` (`route`) |
| The places drawn, and the click | `ui/src/canvas`, as the move's |
| The menu items, the prompt and the status | `ui/src/App.tsx`, `ui/src/useDocument.ts` |

## The goals

- [x] **G1.** The rules and the command in the core, with tests on fixtures
      and on every sample, each refusal among them; the mapping rows decided.
- [x] **G2.** The contract, both shells, and the connection from the menu in
      both languages, with browser tests.
- [x] **G3.** The navigator's reference rows, with unit and browser tests.
- [x] **G4.** The line to a second parent (SP10), with the gallery's report
      before and after.
