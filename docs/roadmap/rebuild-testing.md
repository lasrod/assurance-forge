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

### 2. The same edits as gestures (later)

Each command of the plan turned into its gesture: a menu item, a drag, a
field typed in Element Properties, the Case Explorer's menu. Saved, the
file is compared with step 1's result, which must be the same; a
difference is an interface defect. After each step: undo all gives the
empty case, redo all the same case, save and open again change nothing,
and the edits made raise no problem they should not. One small sample on
each pull request in Chromium; all samples in the nightly.

### 3. Changing, not only building (later)

On each rebuilt case, for each element: remove it and undo, change its
text, take a line away and put it back, move it under another parent. The
same checks after each. A fixed seed, and a cap per sample, keep it within
the nightly's time.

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
