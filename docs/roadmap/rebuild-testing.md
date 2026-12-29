# Rebuilding the samples by hand: finding what a user cannot make (plan)

**Authority: plan, decided.** This page says how the samples in
`testdata/sacm/` are rebuilt from an empty case using only the edits the
interface offers, so that a construct a user cannot make, or an edit that
makes something else, is found by a test and not by the user. The user
decided RB1 to RB8 on 15 December 2026, accepted as proposed. Once it is
built, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and [`docs/testing/`](../testing/nightly.md), and this page is removed.

Written on 15 December 2026 against `main` at `a6f017b8`. Tracked in
issue #1328.

## The need

Every diagram in the samples should be one a user could make, change,
connect and delete by hand, without an agent. Nothing checks that today:

- About 120 browser tests in `ui/e2e` add, connect, move and remove, each
  a few nodes at a time. None builds a sample from nothing and compares the
  result with it.
- `crates/af-session/tests/replay.rs` replays recorded commands and checks
  that the result is the same each time. It does not derive the commands
  from a file.
- Several samples, `architecture.sacm.xmi` among them, were written by
  hand, so nothing shows that the editor can make them.

Reading the code for `architecture.sacm.xmi` already finds constructs no
edit makes:

| Construct in the sample | Why no edit makes it |
|---|---|
| A contract reference (`ref_contract`) | Left out on purpose: `commands/module_reference.rs` leaves contract references "to the files that hold them" |
| A context drawn from another module (`ctx_steering`, its source in `pkg_environment`) | Connect refuses a line between packages (`Refusal::OtherPackage`) |
| A module of modules' interface citing its inner module's interface (`api_platform_SnG1`, a promotion) | Make Public (W67) cites only the node's own package; built since, as Public in (W107, #1361) |
| A description of an argument package or of the case, and the case's own name | No command sets them |
| An away element citing an interface's citation rather than the element (outside a contract module) | W60 cites the element; R20 reads both the same, so this is a difference of form that the mapping record must rule on |

Some of these are limits decided on purpose, and some are gaps. The method
below finds them all, and the user decides which is which.

## Decisions

| | Decision | Why |
|---|---|---|
| RB1 | The first step rebuilds in the core only. Browser replay, the pass that changes every element, and the friction agent are later steps of this plan, built once the core rebuild runs | Decided by the user on 15 December 2026. The core rebuild finds what no edit can make, in seconds and without a browser; the later steps find what the interface does wrong |
| RB2 | A sample is rebuilt from an empty case by `Session` commands, and only by those the interface issues. The list of those commands is kept with the harness, and a test fails when a command in it is not called from `ui/src/core/` | "Without MCP or AI": a command only an agent's `propose` reaches is not one a user can make |
| RB3 | What the commands are is derived from the file, in the order a user would work: modules, then each module's top goals, then down each argument, then away elements, public marks, contract modules, ACPs, and the texts in each language | A plan that follows the argument is what a user does. It also makes the first refusal the one that matters |
| RB4 | The rebuilt case is compared with the sample by meaning: element kinds, texts by language, declarations and flags, the lines the view draws, citations read through to what they cite, ACPs. Identifiers, ids, order and the form of a relationship are not compared where the mapping record says two forms mean the same | Ids and order differ in any case made by hand |
| RB5 | Where two forms might mean the same and the mapping record does not say so, the harness reports the difference, and the user rules on it. The ruling goes into the mapping record, never only into the harness | AGENTS.md: never invent a GSN to SACM mapping |
| RB6 | A gap is known when it is listed, with the user's ruling, in `testdata/rebuild/gaps.toml`: the sample, the construct, the code of the refusal or the difference, and either `deliberate` with its decision or `gap` with its issue. The test fails on a gap not listed, and on a listed one that no longer occurs | A gap found once stays found; a gap closed is taken off the list in the change that closes it |
| RB7 | Gaps are filed under one tracking issue with a checklist. A gap gets an issue of its own only when it is scheduled | The issue debt rule: more than eight unscheduled defects pause features |
| RB8 | Before a sample's result is trusted, a case the editor made itself (the `new-case` and `contract-module-edit` flows, saved) is rebuilt with no gap | A harness that reports gaps on its own output is wrong, not the editor |

## Steps

### 1. The core rebuild

- A crate `af-rebuild`, with no I/O of its own: derive the plan from a `Document`
  (RB3), replay it on a `Session` (RB2), compare (RB4), and answer a
  report of each construct: rebuilt, refused with its code, or different.
- `cargo xtask rebuild <sample>…` writes the report as Markdown, for a
  person to read and for a pull request.
- A test over every sample in `testdata/sacm/` against
  `testdata/rebuild/gaps.toml` (RB6), run in CI with the workspace.
- RB8's check first; then `architecture.sacm.xmi`, `modular-large`,
  `contract-table`, `multiplicity`, `defeat`, `oasc-ja` and the sanitized
  case, which between them hold every construct the samples use.
- The user rules on the first gap list; the tracking issue gets its
  checklist (RB7).

For a Goal reached only from another module, the rebuild adds it under
its parent and uses **Move to Module…** before adding anything below it.
The existing support line stays in place (W105). If a challenge of that
line starts in the other module, the rebuild moves the counter-goal to its
own module too.

The sanitized safety case also shares a justification between modules.
The rebuild moves that leaf to the other parent’s module, connects it
there, then moves it back with both lines intact. These edits reproduce
the seven support lines and one context line tracked under #1360. They
need no new editing command or rule for comparing cases.

Extended on 24 December 2026 to every other sample but those named below,
and to the glossary, pattern files, choices, multiplicity labels and what a
report covers. A gap found since the first list is `proposed-gap` or
`proposed-deliberate` with why, which the test accepts and prints and
`cargo xtask rebuild` lists last, until the user rules. A test fails on a
sample that is neither rebuilt nor left out with a reason.

| Not covered yet | Why |
|---|---|
| `contract-checks`, `cross-module-checks`, `defeated-problems`, `export-reading`, `modular-checks`, `modular-contract-checks`, `nested-modules-mixed`, `problems-registers`, `public-problems` | Each exists to hold faults, which the editor refuses by design |
| `linked-case`, `linked-steering` | Linking a file needs the shell that opens the other one |
| A pattern's copy or use inside a case (TP14) | Reported as not planned; none of the rebuilt samples is made by it |
| The name of a package of evidence, and the description of an interface or an Artifact | Not compared |

### 2. The same edits as gestures

Built on 24 December 2026: every sample is made by hand and compared, but
those listed below; the pattern files in the pattern editor.

Each command of the plan is turned into its gesture: a menu item, a click on
the canvas, a field typed in Element Properties or the Glossary tab, the Case
Explorer's menu, a dialog. The case starts from the welcome page's New case,
a pattern file from its New pattern… Saved, it is compared by meaning with
the case step 1's commands made; a difference is an interface defect. Then
undo gives the new case and redo the same case, and what was saved, opened
and saved again, is the same file.

- `af_rebuild::gestures` makes the script of a sample: its commands by the
  ids of the rebuilt case, whether each changed anything, and what each made.
  The example `gestures` answers it as JSON and compares two files.
- `ui/e2e/gestures.ts` makes a command's gesture and fails when it takes
  another number of undo steps than the command, or makes an element of
  another id. `ui/e2e/rebuild.spec.ts` runs a sample.
- A command a case offers no gesture for is in `NOT_IN_A_CASE` with why.
  A test fails on a command with no gesture at all, and on one listed
  that needs no listing.
- To make C2 of `evidence`, select G2, open the Glossary tab, choose the
  term and add it as context. G2 does not use the term in its statement,
  so it is absent from Element Properties. The gesture works in either
  language and makes one undo step.
- On each pull request `assurance-forge-example`, the welcome page's example,
  in Chromium: two modules, two languages, challenges, ACPs, no gap. In
  [the nightly](../testing/nightly.md) every sample driven.

Where the interface asks for something else than the plan's command, the
gestures follow the interface:

| Command | By hand |
|---|---|
| A module's second top Goal | The canvas offers none beside a top Goal (#1453, MB2): it is added under that Goal and moved to the top level, two undo steps |
| A category and its name | The Glossary tab adds it under a name of its own, typed over: two undo steps |
| A term's categories | One undo step each |
| A pattern's parameters | Declared after its texts: Pattern Properties offers Declare once a text uses the token (W79) |
| Undo all | Undo keeps 100 edits (`af_session::HISTORY`): a longer case is undone and redone by up to so many at a time as it is built |

| Not driven yet | Why |
|---|---|
| The cases with a multiplicity or an uninstantiated mark: `defeat`, `marks-on-shared-lines`, `modular-contract`, `multiplicity`, `pattern`, `pattern-acps` | A case offers only to take either away (W65); step 1 makes them by the same commands in a case, which no gesture does |
| A drag | Each command has a menu item, which is used |
| Whether an edit raises a problem it should not | Not checked |

Found by it: a module that drew another module's top Goal offered no Goal of
its own on its empty canvas (#1624, fixed), so `architecture` and
`safety-case-sanitized-strict` could not be made.

### 3. Changing, not only building

Built on 24 December 2026 in the core (`af_rebuild::changes`), over each
sample as its file has it. Each element is changed by one edit and changed
back by the opposite edit, made as a user would make it. Undo is not used: it
returns to a kept copy of the case (S4 of
[what must hold after any edit](../testing/properties.md)) and so shows
nothing of the edit. Three things are held, by meaning (RB4):

- **Alone:** the edit changed what it names, and what the mapping record says
  changes with it, and nothing else.
- **Back:** the opposite edit gives the case there was, but for what the
  record says the first one took, such as a line's ACP or description. The
  elements of each kind are counted too, as an element nothing draws would
  be left in the file unseen.
- **Told:** what a removal lists beforehand is what goes, and a place offered
  for a move or a connection takes the node, or refuses it with the code said
  beforehand.

| Changed | And back |
|---|---|
| Identifier, name and statement in each language, including ACP descriptions | The text it had |
| Each further node description with one plain value per language, in file order | The original text in that language, with the statement and other descriptions unchanged |
| Case, module and contract module names where present | The original name |
| Their descriptions in each language with one value, or a new English description where absent | The previous value, or clear the new description |
| Glossary and category names, term names, text, sources and definitions in each language with one value | The previous value |
| Clear a term's categories where assigned | The original set of categories |
| Pattern identifier, version, translated topics and participant text with one plain value per language | The previous value |
| Undeveloped, public and defeated marks; a ball | The mark or ball it had |
| Two elements added under each node, a counter goal, an ACP on each line | Removed |
| The node moved to another parent, to the top level, to two other modules | Moved or connected back |
| A line's first description with one plain value per language, once per relationship | The previous value |
| Defeat on the first line of each relationship, including a challenge of another line | The previous declaration and defeat mark (W87, W88) |
| Each support or context line removed | Drawn again by Connect |
| Each location, version, date, owner and status of evidence | The one it had |
| Each node removed | Not made again: judged by what was listed |

`ONE_WAY` says why the editor refuses the opposite of some edits, and the
test's `NO_WAY_BACK` how many there are in each sample. The cases the editor
made itself (RB8) are changed as well, one with a public goal among them.
Pull requests leave out the largest sample, whose 246 nodes take most
of the time; the nightly takes it too. For a person to read, one sample or
all:

```bash
cargo run --release -p af-rebuild --example changes -- modular.sacm.xmi
```

The first run made some 11,000 edits and asked for 15,000 places in the 49
samples. No edit changed anything the record does not name. It found one
limit nobody had ruled on: a line removed in a contract module could not be
drawn again. Connect now draws it (#1629, W47).

A module without a name is skipped for renaming because W58 refuses an
empty name on the way back. W102 permits adding and clearing a missing
description. The modular sample checks both of its case languages and
both initially undescribed modules, once each across the work shared
between threads.

Removing a challenge or a neutral line on its own must give AF-EDIT-039
(W37). In the case with a challenge of a challenge, the check also marks
the support defeated and clears the first challenge’s defeat in separate
edits. Each is reversed. The outer challenge has no challenger of its own.

In `defeat.sacm.xmi`, X1 and CH4 are already defeated without a challenge
against them. The editor clears each mark but refuses to put it back
(AF-EDIT-118), as recorded for both in the sample gap list (DF6).

Whether an edit raises a problem it should not is still open. The interface's
own gestures for these edits are the other browser tests' to check.

### 4. Friction (later)

In the nightly run, the user's own agent drives the interface alone, never
af-mcp, with a goal such as "make this diagram from this picture". It
records each refusal, each construct it found no way to make, and each
step that took many gestures. A person reads the record; nothing is filed
from it on its own.

## What is not done here

| Left out | Why |
|---|---|
| Making the gaps found buildable | Each is its own change, scheduled from the tracking issue |
| Layout | A rebuilt case is laid out by the same layout as the sample; `af_layout::check` already covers it |
| Comparing pixels | The comparison is of meaning (RB4); the layout gallery covers the drawing |
