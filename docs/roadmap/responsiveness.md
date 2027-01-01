# Responsiveness on large cases

**Authority: plan, decided.** This page says what
is known about how Assurance Forge behaves as a case grows, what to measure
first, and how the interface should stay responsive while the core works:
which work runs in the foreground, which in the background, and what the
user sees while either runs. Each decision below gives the options, the
recommended answer and the reasons; the user decided all of them as
recommended on 4 December 2026 ("go with the recommendations for the
performance plan"). P1, the native bench, and P2, the browser's timings
beside the budgets, are built; their first tables are
[below](#measured-by-the-native-bench-p1) and
[after it](#measured-in-the-browser-p2). P3, the fixes of RS11 and of
H6, is built ([measured below](#the-fixes-measured-p3)). libSACM 0.5.2
took H9, the undo history's memory, away
([measured below](#libsacm-052-measured)), and 0.5.3 made a removal cost
about what it removes ([measured below](#libsacm-053-measured)). P4 to P8
are built too, and [hover](#hover-measured) is drawn in the frame the pointer
moved in. P9 is not needed: every budget is met to 5,000 nodes. What is built is described in
[how state is kept](../architecture/state.md) (P10).

Tracked in issue #701. Written on 4 December 2026 against `main` at
`524d9b3b`, from the code, the local verification reports and the plans and
pull requests named below. No benchmark was run to write it: every number
here comes from an earlier measurement, named with its source. The native
bench's numbers (P1) were added the same day, and the hot spots ranked
again from them.

## The need

The question raised: certain activities take a long time when the case is
large. Can the user's experience improve, by running them in the background,
or, where the user must wait, by showing that they are waiting? The tool goes
live soon.

Earlier pages raised the same concern for single operations, each left open:

- **Routing cost** ([milestone 1](milestone-1-diagram.md), "Wide trees" and
  "Routing cost"): each routed line searches every node's keep-off zones; a
  case with many second parents "would cost much more".
- **What a rebase costs** ([a case built by an agent](agent-authoring.md),
  open questions): every open proposal is made again at each change of the
  case, about 8 ms a proposal, 0.4 s for fifty.
- **Sending the whole view after every change**
  ([desktop shell spike](../spikes/desktop-shell.md) and
  [canvas spike](../spikes/canvas.md)): "fine below thousands of nodes", to
  become "what changed" for large cases.

No issue reports a slow operation in the Rust tool by name. This page treats
the concern as a requirement for the release: name what is slow, measure it,
set budgets, and give the interface a way never to freeze.

## What is known

### The samples

The largest sample is **the large case**,
`testdata/sacm/safety-case-sanitized-strict.sacm.xmi`: 160 KB, 1,090 SACM
elements, drawn as 271 nodes and 231 edges, 64 pieces of evidence, and 162
SACM-MULT-001 warnings in its problem list (#589). The next is `oasc-ja`
(128 KB, 581 elements, 87 nodes, Japanese). No sample is larger, so nothing
above 271 nodes has ever been opened in the application.

### Measured

| Measure | Value | Source |
|---|--:|---|
| Open to first paint, the large case, Chromium, median of 3 | 140 to 390 ms over 29 runs, 217 ms in the latest | `ui/verification/<commit>/report.md`, 24 to 30 November 2026 (local, not committed); budget 1.5 s ([milestone 1](milestone-1-diagram.md#budgets)) |
| Open to first paint, `oasc-ja` | 248 ms in the latest | the same |
| Panning the large case: paint interval, mean (worst) | 16.7 ms (16.8 ms) at a 16.7 ms display interval; worst 33 ms in 3 of 29 runs | the same |
| First layout, native release, DATUM's faces | 46 ms the large case, 40 ms `oasc-ja` | the layout gallery in the same reports |
| SACM validation and the GSN view, native release, the large case | 0.6 ms and 0.3 ms | #529 |
| A change of the case with fifty open proposals, native release, the large case | about 0.4 s, against 2 ms with none: 8 ms a proposal | #665; [agent authoring](agent-authoring.md), G1 |
| The recovery copy (the checked write), native release, the large case | about 8 ms | [recovery plan](milestone-2-recovery.md), R8 |
| Canvas 2D at 1,496 and 7,496 nodes: frame interval while panning | at the display rate | [canvas spike](../spikes/canvas.md) |
| A first layout at 7,496 nodes, WebAssembly (the spike's plain layout, not today's) | 0.8 to 1.5 s; after editing one node, 32 to 93 ms, most of it JSON | [canvas spike](../spikes/canvas.md) |

Before P2, `pnpm --dir ui verify` measured two things: opening three
samples, and panning the large case, in Chromium. Since P2 it times the
sequence of [Step one](#step-one-measure) on the samples and on generated
cases of 2,000 and 5,000 nodes, and sets each time beside its budget
([below](#measured-in-the-browser-p2)). It still does not time the review,
the desktop application, Firefox or WebKit, the stress variants in the
browser, or 10,000 nodes.

### Measured by the native bench (P1)

`cargo run --release -p af-api --example bench -- <out-dir> --fonts <DATUM's
measured faces>`, on 4 December 2026: a release build on one thread, on an
AMD Ryzen 9 8945HS (8 cores, 16 threads, 31 GB) under Windows 11, **a
machine in use**. Two runs make the table:

- **The samples, 2,000 and 5,000 nodes**: at `1a66fc1f`, the median of 3
  runs each on a fresh core. The run was cut to 3 from the plan's 5 to end
  within minutes.
- **10,000 nodes, partial**: at `bef6d7e9`, one run. Its statements
  repeated every 500 nodes, so the whole column is a lower bound, not a
  measurement of a case with its own text in every node. The layout
  measures a text once, so its first diagram timed far fewer texts than a
  real case has (1.3 s; about 6.5 s by the 2,000 and 5,000 nodes of unique
  text, inferred); what reads or matches the text (the term uses, the
  problem list, the writes) may be understated too, by an amount not
  measured. 10,000 nodes is run for major releases only, by the user's
  decision of 4 December 2026: making its cases took 44 minutes and timing
  them once 10 more, and its undo history alone held 3.3 GB with libSACM
  0.5.0.
- **An edit and the page's reads**: timed whole, on one revision, with
  the code of `edaf7891`, the median of 5 runs, at the samples and 2,000
  nodes. At 5,000 and 10,000 nodes the row is the sum of its parts'
  medians from the runs above (marked "sum"); at 2,000 nodes that sum was
  49 ms against 50 timed whole, and 928 against 914 with the glossary.

Times are in milliseconds, native: in the browser each is slower, and P2
measures that and sets it beside the budgets; a native time is not checked
against them. "An edit and the page's reads" is a text set and, on its
revision, what the page reads after it (`useRead`): the diagram again, as
JSON, the outline, the packages, the history, the problem list, the
evidence register, the glossary, the term uses and the review. The timings
run under the counting allocator that measures the memory, one atomic add
an allocation more than the application makes.

**The plain case**, a tree of Goals, Strategies and Solutions with
context, beside the samples:

| Operation (the public call of `Core`) | Large case | `oasc-ja` | 2,000 | 5,000 | 10,000, partial |
|---|--:|--:|--:|--:|--:|
| Open (`open`: read, validation, view, problem list) | 10 | 6.0 | 79 | 275 | 748 |
| First diagram (`diagram_ref`) | 32 | 28 | 1,185 | 3,293 | 1,294, repeated text |
| The diagram as JSON | 0.65 | 0.23 | 5.6 | 15 | 29 |
| Outline | 0.19 | 0.06 | 1.4 | 4.8 | 9.4 |
| Problem list, after an edit | 1.8 | 0.98 | 16 | 73 | 280 |
| Evidence register | 0.23 | 0.07 | 1.5 | 4.8 | 11 |
| CSE register | 0.14 | 0.05 | 1.2 | 3.3 | 8.2 |
| Glossary | 0.02 | 0.01 | 0.19 | 0.56 | 1.2 |
| Term uses | 0.02 | 0.08 | 0.29 | 0.78 | 1.7 |
| Review (no findings) | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| Add menu (`add_choices`) | 0.00 | 0.00 | 0.02 | 0.03 | 0.02 |
| Move… targets | 0.24 | 0.08 | 6.0 | 23 | 82 |
| Connect… targets | 0.19 | 0.05 | 4.1 | 20 | 87 |
| Removal preview | 0.22 | 0.06 | 1.0 | 3.4 | 11 |
| Add | 2.9 | 1.1 | 21 | 75 | 177 |
| Text set | 1.6 | 1.1 | 12 | 44 | 92 |
| Undo | 0.25 | 0.10 | 3.7 | 16 | 30 |
| Redo | 0.26 | 0.09 | 2.9 | 17 | 28 |
| Diagram after an edit (text sizes cached) | 4.3 | 0.82 | 12 | 34 | 61 |
| Checked write (`write`) | 9.9 | 5.7 | 79 | 250 | 474 |
| Recovery copy | 9.7 | 5.6 | 74 | 281 | 463 |
| **An edit and the page's reads** | 8.1 | 2.7 | 50 | 178, sum | 485, sum |

**The stresses**, one at a time, on the same tree; the plain case's time
in brackets:

| Stress | Operation | 2,000 | 5,000 | 10,000, partial |
|---|---|--:|--:|--:|
| 500 glossary terms, used in every statement | Term uses | 166 (0.29) | 491 (0.78) | 708 (1.7) |
| | Diagram after an edit (the term marks) | 548 (12) | 1,426 (34) | 2,709 (61) |
| | Problem list | 190 (16) | 505 (73) | 1,107 (280) |
| | An edit and the page's reads | 914 (50) | 2,503 (178), sum | 4,672 (485), sum |
| 200 second parents, each beside its first (before H6's fix; [after it](#the-fixes-measured-p3)) | First diagram | 13,723 (1,185) | 48,753 (3,293) | 191,650 |
| | Diagram after an edit | 12,792 (12) | 45,632 (34) | 193,227 (61) |
| 50 open proposals | Add, text set, undo or redo | 6,131 to 6,415 (3 to 21) | 17,483 to 17,992 (16 to 75) | 37,050 to 38,803 (28 to 177) |
| | Review | 682 | 2,951 | 6,430 |
| | Open, with its review report | 332 (79) | 1,203 (275) | 3,146 (748) |
| | Recovery copy | 290 (74) | 1,127 (281) | 2,468 (463) |
| 100 open findings, 50 duplicate identifiers | Problem list | 52 (16) | 210 (73) | 808 (280) |
| | Open, with its review report | 171 (79) | 443 (275) | 1,574 (748) |
| Japanese text | First diagram | 1,468 (1,185) | 3,589 (3,293) | 1,641, repeated text |

The second parents of the variant each join a Solution to the Goal after
its own, the usual shared evidence. A line across the diagram costs far
more: the bench's probe, 500 nodes with ten second parents half the
outline away, lays out in 5.9 s, and every diagram after an edit takes as
long. (Two hundred such lines on 500 nodes ran for more than 18 minutes
and were stopped; on a larger case a line that long gives up its search
past `MAX_GRID` points and is cheaper.) These are the times before H6's
fix; after it the probe lays out again after an edit in about 0.1 s (its
first diagram, with every text measured, in 0.34 s), and the variant at 2,000
and 5,000 nodes in 70 and 119 ms ([below](#the-fixes-measured-p3)).

**Memory** (MB), the bytes live, counted by a global allocator, with
libSACM 0.5.0 (since 0.5.1 an undo step shares what did not change:
[measured below](#libsacm-052-measured)):

| Case | The document as read | One undo step (a clone) | The undo history after 100 edits | The review, with 50 proposals |
|---|--:|--:|--:|--:|
| Large case | 1.8 | 0.9 | 93 | |
| `oasc-ja` | 1.0 | 0.6 | 55 | |
| 2,000 nodes | 9.4 | 6.5 | 647 | 6.4 |
| 5,000 nodes | 31.5 | 16.5 | 1,634 | 16.1 |
| 10,000 nodes, partial | 63.0 | 32.9 | 3,257 | 32.1 |

**Making the cases** with the core's commands (each node an add and a
text set): 2,000 nodes in 44 s, 5,000 in 4.9 minutes, 10,000 in 21.5
minutes, the Japanese text again as long; all the cases of 10,000 nodes in
44 minutes, holding 3.3 GB at the end (the generator's own core keeps the
100 undo steps too). Each command costs in proportion to the case, so
making one costs with its square.

### The fixes, measured (P3)

Each fix is a commit with a test that its answer equals the old one, and
the native bench's numbers before and after, run back to back on the same
machine, in use, with DATUM's measured faces: the median of 3 runs, 1 at
5,000 nodes, in milliseconds, on the cases P1 made (`--reuse`).

**H6, routing lines to a second parent** (5 December 2026). Where the time
went, found by laying out the 2,000-node case with 200 second parents with
the parts of a step's cost turned off one at a time (`af-layout`'s
`routing` example; not an answer anyone sees): 9.2 s a layout, and 45 ms
with the two costs a step adds for running along another line (`shared`)
and down another node's column (`zoned`) both left out, so more than 99%
of the time was in them. Each step of each routed line's search read every
run of every line drawn before it (27,000 at 5,000 nodes, most of them the
twelve pieces of a placed line's curve) and every node's two columns
(10,000 there), and reckoned the same step again from each
direction it was come to. The fix files the runs and the columns in a grid
of cells, so a step reads only those near it, in the order they were
drawn, and adds the same terms in the same order; and reckons each step's
cost once a search. The index is made when a layout routes its first line,
so a case that routes none does not pay for it. Every line is where it
was, to the bit: the test lays out every sample and a generated case with
many second parents both ways, the old reckoning kept under `cfg(test)`,
and the `routing` example's digest of the diagram is the same before and
after on the samples, the probe and the cases below.

| Case | Operation | Before | After |
|---|---|--:|--:|
| The probe: 500 nodes, 10 second parents half the outline away | First diagram | 4,656 | 341 |
| | Diagram after an edit | 4,624 | 106 |
| | An edit and the page's reads | 4,701 | 110 |
| 2,000 nodes, 200 second parents beside their first | First diagram | 10,895 | 1,072 |
| | Diagram after an edit | 10,461 | 70 |
| | An edit and the page's reads | 10,386 | 121 |
| 5,000 nodes, the same | First diagram | 39,899 | 2,681 |
| | Diagram after an edit | 37,492 | 119 |
| | An edit and the page's reads | 38,043 | 253 |
| 2,000 nodes, plain | Diagram after an edit | 13 | 11 |
| 5,000 nodes, plain | Diagram after an edit | 45 | 29 |

The plain cases route no line, so their difference is the machine's; their
first diagrams were 988 and 989 ms at 2,000 nodes, 2,419 and 2,449 at
5,000. Before: `34860c47`; after: the fix's branch. What is left of H6 is
the search itself, about 0.3 ms a line beside its first parent and 10 ms
a line half the outline away: 200 second parents still add some 60 ms at
2,000 nodes and 90 at 5,000 to every layout (the `routing` example, warm:
62 against 10, and 115 against 29). 10,000 nodes was not run again.

**The fixes of RS11** (5 December 2026), one commit each, each with a test
that its answer equals the old one: the old routine is kept under
`cfg(test)` behind a switch (`af_gsn::commands::reference`,
`af_terms::reference`, `af_api::reference`), and the test compares both
ways on every sample in `testdata/sacm`, on a generated case of 300 nodes
with second parents, shared identifiers, challenges and a second module
(`af-gsn`), and on the bench's own variants made at a tenth of their
stresses (`af-api`'s `same_answers`). Each was broken on purpose and its
test seen to fail.

- **H4, the lookups.** Move… and Connect… looked up each place by
  searching every node: an index of the view's nodes (`Nodes`). A removal
  ordered what goes by searching it for each node listed, and the core
  listed each node by searching the view: a map of children and an index
  (`ordered`, `Listed`); removing the top Goal of the 5,000-node case took
  1.4 s. Each problem's repairs read the whole case again, a shared
  identifier's renumbering most (the nodes, every identifier taken, whose
  each is): one `Repairs` for the list makes that once (`Numbering`). The
  line menu is linear and needed no fix.
- **H5, the matching.** The matcher tried every term at every character:
  it then tried only the terms that start with the character there, in the
  same order; since 26 December 2026 it looks the place up among them, as
  a pattern's parameters all start with `{`, and goes from one to the
  longest it starts with that can be used there, as terms may each start
  the next. A diagram's term marks made a shaper (five faces parsed) for
  each node and measured every mark again at every edit: one `TermMarker`
  a diagram, and the widths kept by text, size and font until the cache is
  dropped. One matcher shared by the term uses, the marks and the
  glossary's problems was **not built**: a matcher is made in 0.2 ms and
  the glossary read in 0.5 ms at 5,000 nodes, so sharing it saves under
  1 ms a revision.
- **The answers kept per revision.** The evidence and CSE registers, the
  glossary and the term uses are kept, as the diagram is, until the view is
  made again (`Kept` in `af-api`'s `Open`). The review is **not kept**: it
  is made in under 3 ms at 5,000 nodes and depends on the proposals open
  and the review as well as the document. A session test (an edit, a
  finding, the CSE setting, the language there and back, undo, redo, a
  proposal with an agent's requests, closed) compares every read after
  each step, twice, with a core that makes each again.
- **The problem list kept by source.** The document's problems are kept
  with those answers; a change of the review makes only its own part, and
  the list's form, again. Dropped also when the CSE register's problems
  are turned on or off.
- **A register read only while it is shown.** The page read the Evidence
  register (540 KB of JSON at 5,000 nodes) at every new diagram: now only
  while its view shows, as the Workspace measures it, or while a Solution
  is selected, whose locations Element Properties edits (CS11 already kept
  the CSE register to its tab). The glossary is still read at every
  diagram: under 1 ms, and the hover definitions and Element Properties use
  it wherever its tab is.

The native bench, the median of 3 runs, before at `6f040ad0` (the bench
with the line menu, the reads again and a finding filed added) and after
at `529833bf`, not back to back: the machine was in use, and operations no
fix touched moved by up to a third between the runs.

| Case | Operation | Before | After |
|---|---|--:|--:|
| 2,000 nodes, plain | Move… targets | 6.5 | 2.5 |
| | Connect… targets | 5.7 | 1.7 |
| | Removal preview of the top Goal | 149 | 15 |
| | The problem list | 24 | 17 |
| | A finding filed and the problem list | 23 | 1.7 |
| | An edit and the page's reads | 88 | 61 |
| | The page's reads again | 5.6 | 2.5 |
| 5,000 nodes, plain | Move… targets | 29 | 8.1 |
| | Connect… targets | 27 | 5.1 |
| | Removal preview of the top Goal | 1,452 | 56 |
| | The problem list | 119 | 92 |
| | A finding filed and the problem list | 123 | 9.8 |
| | An edit and the page's reads | 284 | 231 |
| | The page's reads again | 23 | 8.8 |
| 2,000 nodes, a glossary of 500 terms | The term uses | 229 | 12 |
| | Diagram after an edit | 729 | 35 |
| | The problem list | 256 | 44 |
| | A finding filed and the problem list | 272 | 3.8 |
| | An edit and the page's reads | 1,305 | 128 |
| | The page's reads again | 225 | 4.7 |
| 5,000 nodes, the same | The term uses | 560 | 28 |
| | Diagram after an edit | 1,441 | 80 |
| | The problem list | 494 | 119 |
| | A finding filed and the problem list | 470 | 11 |
| | An edit and the page's reads | 2,220 | 322 |
| | The page's reads again | 404 | 12 |
| 2,000 nodes, 100 findings and 50 shared identifiers | The problem list | 190 | 36 |
| | A finding filed and the problem list | 175 | 15 |
| | An edit and the page's reads | 225 | 93 |
| 5,000 nodes, the same | The problem list | 326 | 109 |
| | A finding filed and the problem list | 340 | 40 |
| | An edit and the page's reads | 501 | 268 |

In the browser (`ui/e2e/capture/timing.spec.ts` alone, Chromium, the
plain cases, after the fixes, the machine in use), against P2's run of
4 December: Move… at 5,000 nodes 56 ms (132), Connect… 72 ms at 2,000
nodes (80) and 141 at 5,000 (185), Remove 94 at 2,000 (102) and 206 at
5,000 (240), a line's menu 108 at 5,000 (159), an edit's median 116 ms at
2,000 (104; 178 in the baseline) and 278 at 5,000 (342; 627 in the
baseline). Five known overs of `ui/scripts/budgets-baseline.json` are
within now and are taken out: Connect… and Remove at 2,000 nodes, Move…
at 5,000, the edit's median at 5,000 and the slowest edit at 2,000.
Connect…, Remove and a line's menu at 5,000 nodes are still over, by the
page's own work: the core answers them in 5 to 56 ms natively.

What the bench could not measure as planned:

- **Duplicate identifiers** are refused by the editor's command
  (AF-EDIT-013), so the variant sets them with libSACM's own edit
  (`SetContent` on the identifier's tagged value) on the written case, as
  another tool would leave a file.
- **"200 second parents across the diagram"**: lines half the diagram long
  do not finish at size; the variant's are beside their first, and the
  probe above times long ones.
- **The undo history** of the proposals variant is not measured (each of
  the 100 edits makes the 50 proposals again), nor at 10,000 nodes any but
  the plain case's (each held gigabytes with libSACM 0.5.0); every other
  case's step was then one clone of its document.
- **Five runs**: three at 2,000 and 5,000, one at 10,000; five for an
  edit and the page's reads at the samples and 2,000.

### libSACM 0.5.2, measured

On 5 December 2026 Assurance Forge moved from libSACM 0.5.0 to 0.5.2. Two
of its changes are for this page: in 0.5.1 a `Document`'s clone shares
everything with the original and an edit copies only what it changes, so
an undo step holds about what it changed (LIB-EDIT-027), in exchange for
slower element lookups and `xmi::write` on large documents; in 0.5.2
`xmi::read` takes about half the memory and a quarter less time
(LIB-PERF-001), and validation and a strict write's schema check walk the
elements once (LIB-PERF-003). What libSACM reads, writes and refuses is
unchanged: every file in `testdata` and the bench's plain cases of 2,000
and 5,000 nodes, read strictly and written by each version, as the save
writes and as a proposal's digest writes (RR4), give the same bytes, so no
digest moves.

The native bench without `--fonts`, on the user's Mac (Apple M2, 8 cores,
macOS), a quiet machine: both versions built once, at `daf36c9f` and at
`17efd43a` (0.5.2 alone), then run in turn, 0.5.0, 0.5.2, 0.5.0, 0.5.2, on
the same cases (`--reuse`), each run 5 times at every size
(`--runs-large 5`); and the review's fix below, at `cd50c1dd`, run twice
the same way on the proposals' cases. Each value is the median of the 10
times, in milliseconds. (A first pair, run as the plan's bench runs, one
time at 5,000 nodes, gave the same picture.)

| Case | Operation | 0.5.0 | 0.5.2 |
|---|---|--:|--:|
| 2,000 nodes, plain | Open | 48.0 | 42.4 |
| | Add | 5.77 | 3.33 |
| | Text set | 5.16 | 1.89 |
| | Undo | 1.58 | 1.59 |
| | Redo | 1.32 | 1.57 |
| | Checked write | 42.3 | 37.9 |
| | An edit and the page's reads | 27.3 | 25.6 |
| 5,000 nodes, plain | Open | 148 | 141 |
| | Add | 18.0 | 10.9 |
| | Text set | 14.9 | 6.14 |
| | Undo | 5.23 | 4.91 |
| | Redo | 3.97 | 4.86 |
| | Checked write | 115 | 104 |
| | Recovery copy | 115 | 102 |
| | An edit and the page's reads | 90.7 | 92.7 |
| | Move… targets | 2.91 | 3.52 |
| | Connect… targets | 1.76 | 2.07 |
| | Line menu | 2.25 | 2.74 |
| | Removal preview of the top Goal | 11.0 | 13.6 |
| | Problem list | 48.2 | 54.2 |

With 50 open proposals:

| Case | Operation | 0.5.0 | 0.5.2 | 0.5.2 and the fix |
|---|---|--:|--:|--:|
| The large case | Open, with its review report | 20.0 | 25.4 | 7.0 |
| | Recovery copy | 17.7 | 23.5 | 5.3 |
| | Review | 0.36 | 0.48 | 0.49 |
| | The rebase, one proposal a slice | 181 | 85 | 85 |
| | Its longest slice | 3.79 | 1.83 | 1.84 |
| 2,000 nodes | Open, with its review report | 152 | 177 | 52 |
| | Recovery copy | 144 | 165 | 41 |
| | Review | 2.54 | 2.95 | 2.91 |
| | The rebase, one proposal a slice | 1,952 | 803 | 792 |
| | Its longest slice | 42.3 | 16.6 | 16.0 |
| 5,000 nodes | Open, with its review report | 417 | 477 | 158 |
| | Recovery copy | 359 | 422 | 105 |
| | Review | 7.29 | 7.59 | 7.49 |
| | The rebase, one proposal a slice | 5,112 | 2,433 | 2,414 |
| | Its longest slice | 111 | 50 | 50 |
| | An edit and the page's reads | 102 | 101 | 101 |

Memory, MB:

| Case | What | 0.5.0 | 0.5.2 |
|---|---|--:|--:|
| The large case | The undo history after 100 edits | 92.7 | 0.7 |
| 2,000 nodes | The undo history after 100 edits | 647 | 0.7 |
| | The review, with 50 proposals | 6.6 | 0.1 |
| | The document as read | 9.4 | 9.0 |
| 5,000 nodes | The undo history after 100 edits | 1,634 | 0.9 |
| | The review, with 50 proposals | 16.6 | 0.1 |
| | The document as read | 31.5 | 22.4 |

**Faster.** Every command: an add 40% less, a text set 60% less, as its
undo step no longer copies the case. The rebase of 50 proposals and its
longest slice take half the time or less, each slice copying the case and
its view (P8). Without proposals the open is 4 to 12% faster and the
checked write 9 to 10% (up to 19% on the other cases), the read's gain
larger than the write's loss. And H9 is gone: the undo history after 100
edits holds under 1 MB at every size measured, 7 to 9 KB an edit, where it
held 1.6 GB at 5,000 nodes. The history at 10,000 nodes was not run
again.

**Slower.** What looks elements up, at 5,000 nodes: Move… 21%, Connect…
18%, a line's menu 22%, the removal preview of the top Goal 23%, the
problem list 12% (6 ms more, to 54 ms); each of the others is under 15 ms.
Redo is 19 to 22% slower on the plain cases (13 to 23% over all), and undo,
which does the same work, is not; why is not known. The review read with
50 proposals is 3 to 36% slower, at most 0.4 ms more. libSACM's
own calls, timed on the 5,000-node case alone (the median of 21, the same
Mac), 0.5.0 against 0.5.2: a strict read 91.7 ms against 71.5, a strict
write 10.5 against 11.5, `Document` equality 7.0 against 8.5, a clone 2.6
against 0.003.

**The review's fix.** With 50 proposals, 0.5.2 alone made the open with
its report 14 to 27% slower and the recovery copy 15 to 32% (60 ms more
each at 5,000 nodes): `Review::kept`, which the copy calls, and the open's
count of stale proposals compared every proposal's case with the case in
full, 50 comparisons each 1.5 ms slower. Both now compare each distinct
case once (`Review::case_now`, as the review read already did), so they are
a third of what they were on 0.5.0. Checked by a test that opens a report
and restores a copy holding one stale and one current proposal
(`crates/af-api/tests/proposals.rs`); each was seen to fail with its fix
broken.

An edit and the page's reads are no slower natively (2% more on the plain
case at 5,000 nodes, 0 to 11% less on the other cases). Whether any budget
of P2 moves in the browser is not known: the browser was not run.

### libSACM 0.5.3, measured

On 6 December 2026 Assurance Forge moved from libSACM 0.5.2 to 0.5.3. Two
of its changes are for this page: `xmi::write` and validation are faster
(LIB-PERF-004), and deleting an element costs about what it removes, not
the size of the document (LIB-PERF-005). What libSACM reads, writes and
refuses is unchanged: every file in `testdata/sacm` and the bench's plain
cases of 2,000 and 5,000 nodes, its Japanese case and its case with 50
proposals at 5,000, read strictly and written by each version as the save
writes, give the same bytes.

The native bench without `--fonts`, on the user's Mac (Apple M2, 8 cores,
macOS), quiet: both versions built once, at `5619d27b` (0.5.2) and
`1f511eee` (0.5.3 alone), then run in turn on the same cases (`--reuse`),
each 5 times at every size (`--runs-large 5`). A first pair, run while the
Mac was under other load, is not counted. Each value is the median of the
5 times, in milliseconds.

| Case | Operation | 0.5.2 | 0.5.3 |
|---|---|--:|--:|
| 2,000 nodes, plain | Open | 30.4 | 28.8 |
| | Add | 3.45 | 2.90 |
| | Text set | 2.00 | 1.61 |
| | Undo | 1.69 | 1.36 |
| | Redo | 1.68 | 1.35 |
| | Problem list | 11.6 | 10.5 |
| | Checked write | 37.7 | 35.0 |
| | An edit and the page's reads | 25.7 | 24.3 |
| 5,000 nodes, plain | Open | 80.4 | 75.5 |
| | Add | 10.8 | 9.36 |
| | Text set | 6.37 | 5.21 |
| | Undo | 5.17 | 4.21 |
| | Redo | 5.07 | 4.12 |
| | Removal preview of the top Goal | 15.1 | 14.5 |
| | Problem list | 51.1 | 47.9 |
| | Checked write | 98.1 | 91.1 |
| | Recovery copy | 99.3 | 92.1 |
| | An edit and the page's reads | 89.9 | 85.1 |
| 5,000 nodes, 50 proposals | Open, with its review report | 108 | 97.7 |
| | The rebase, one proposal a slice | 2,570 | 2,210 |
| | Its longest slice | 53.1 | 46.8 |

The bench does not remove. A probe run beside it (not kept) timed
`Core::remove` on a fresh core, each the median of 5 to 7 runs on the
bench's plain cases, and libSACM's own calls on the same documents:

| Case | Operation | Elements deleted | 0.5.2 | 0.5.3 |
|---|---|--:|--:|--:|
| 2,000 nodes | Remove a Solution | 4 | 6.7 | 2.6 |
| | Remove a Goal with a subtree | 7 | 8.8 | 2.9 |
| | Remove the top Goal | 7,093 | 2,875 | 112 |
| | `validation::validate` | | 2.7 | 1.8 |
| | `xmi::write` | | 4.3 | 2.8 |
| 5,000 nodes | Remove a Solution | 4 | 19.8 | 8.3 |
| | Remove a Goal with a subtree | 7 | 26.0 | 9.2 |
| | Remove the top Goal | 17,728 | 21,786 | 675 |
| | `validation::validate` | | 7.5 | 4.7 |
| | `xmi::write` | | 12.5 | 8.2 |

**Faster.** A removal: 60 to 65% less for a node or a small subtree, and
removing the top Goal of the 5,000-node case, everything in it, takes
0.7 s where it took 22 s (2.9 s and 0.11 s at 2,000). On every case of
the bench, an add 9 to 19% less, a text set, undo and redo 13 to 21%; the
checked write and the recovery copy up to 8%, the open up to 10%, the
problem list up to 16%, an edit and the page's reads up to 6%; the rebase
of 50 proposals and its longest slice 12 to 18%. The memory held is the
same to the byte. A strict read alone is about the same (2 to 4% less).

**Slower.** Nothing above noise: on the 5,000-node glossary case the open,
the problem list and the removal preview of the top Goal 3% more, and an
edit and the page's reads 4%.

### libSACM 0.6.0, measured

On 9 December 2026 Assurance Forge moved from libSACM 0.5.3 to 0.6.0. It
is a release of limits and checks, not of speed: validation stops at
64 MiB of findings (SACM-SEC-004, LIB-SEC-012), a read counts 160 bytes for
each diagnostic it keeps (`SACM-SEC-003/kept-text`, LIB-SEC-022), the
`Display` of a diagnostic or a refusal escapes control and format
characters (LIB-SEC-014), and setting or deleting with many holders takes
linear time (LIB-SEC-013). What libSACM reads, writes and reports is
unchanged here: every file in `testdata/sacm` and the bench's twelve
generated cases and its probe, read strictly by each version, give the same
diagnostics, the same validation findings and the same bytes written
strictly.

The native bench without `--fonts`, on the user's Mac (Apple M2, 8 cores,
macOS): both versions built once, at `b9de0bba` (0.5.3) and `fce37c42`
(0.6.0 alone on it, before this branch was rebased onto serde 1.0.230), then run in turn on the same cases (`--reuse`, the cases of
the 0.5.2 run), each 5 times at every size (`--runs-large 5`). A first
pair is not counted: its 0.5.3 run was disturbed, a third slower on one
whole case, and the 0.6.0 run after it was not. Each value is the median
of the 5 times, in milliseconds. (Each `bench.json` names `b9de0bba`: the
bench reads the commit checked out when it runs, not the one built.)

| Case | Operation | 0.5.3 | 0.6.0 |
|---|---|--:|--:|
| 2,000 nodes, plain | Open | 29.1 | 29.1 |
| | Add | 3.26 | 3.28 |
| | Text set | 1.97 | 1.98 |
| | Undo | 1.68 | 1.68 |
| | Redo | 1.68 | 1.68 |
| | Problem list | 12.0 | 12.0 |
| | Checked write | 35.5 | 35.0 |
| | An edit and the page's reads | 26.1 | 26.0 |
| 5,000 nodes, plain | Open | 77.1 | 77.2 |
| | Add | 10.4 | 10.5 |
| | Text set | 6.14 | 6.21 |
| | Undo | 5.10 | 5.12 |
| | Redo | 5.09 | 5.12 |
| | Removal preview of the top Goal | 34.2 | 34.7 |
| | Problem list | 52.9 | 52.9 |
| | Checked write | 90.8 | 90.7 |
| | Recovery copy | 92.4 | 91.8 |
| | An edit and the page's reads | 91.4 | 91.3 |
| 5,000 nodes, 50 proposals | Open, with its review report | 99.9 | 99.9 |
| | The rebase, one proposal a slice | 2,520 | 2,530 |
| | Its longest slice | 51.3 | 55.7 |

**The same.** Across the bench's 16 cases, every operation over half a
millisecond is within 5% either way, rounded, in the pair counted, but for
seven. On
the 5,000-node case with 50 proposals: the longest slice of the rebase 9%
more (1% less in the pair not counted), the diagram as JSON 10% (3% more),
and the add menu, the evidence register and the term uses, each under
3 ms, 6 to 12% (6 to 11% in the other pair too). On the 2,000-node case
with findings and duplicates, a finding filed and the problem list 6%
(3% less), and the line menu 6%, 0.91 to 0.97 ms (the same). The rebase as a whole, and that case's open and problem list,
are the same. The memory held is the same to the byte.

### libSACM 0.7.0, measured

On 9 December 2026 Assurance Forge moved from libSACM 0.6.0 to 0.7.0. It
adds a limit and an edit: a read counts 240 bytes for each element
preserved content keeps and 96 for each attribute
(`SACM-SEC-003/kept-content`, LIB-SEC-023), and
`edit::DiscardPreservedContent` (LIB-EDIT-016) removes an element's
preserved content, which Assurance Forge does not use yet. What libSACM
reads, writes and reports is unchanged here: every file in `testdata/sacm`
(50) and the bench's twelve generated cases and its probe, opened by the
core and written by its checked save, give the same bytes and the same
problem list on each version, and read strictly and tolerantly by each
version they give the same diagnostics, validation findings and bytes
written.

The native bench without `--fonts`, on the user's Mac (Apple M2, 8 cores,
macOS 26): both versions built once, at `3637075a` (0.6.0, `main`) and
`ddf4a196` (0.7.0 alone on it), then run in turn on the cases of the 0.6.0
run (`--reuse --runs-large 5`), four pairs, the second two with 0.7.0
first. The first pair is not counted: its 0.6.0 run started at a load of
19.7, straight after the builds. Each value is, for each version, the
median of its three runs counted, each itself the median of 5 times, in
milliseconds. During the last two pairs the load average over a minute
was 1.8 to 3.2 (median 2.2), the bench itself the only busy process; the
0.7.0 run of the second pair was disturbed on its last cases, which the
median over three leaves out.

| Case | Operation | 0.6.0 | 0.7.0 |
|---|---|--:|--:|
| 2,000 nodes, plain | Open | 29.5 | 29.5 |
| | Add | 3.46 | 3.46 |
| | Text set | 2.17 | 2.18 |
| | Undo | 1.88 | 1.90 |
| | Redo | 1.88 | 1.88 |
| | Removal preview of the top Goal | 12.9 | 13.7 |
| | Problem list | 12.1 | 12.1 |
| | Checked write | 35.1 | 35.1 |
| | An edit and the page's reads | 26.3 | 26.3 |
| 5,000 nodes, plain | Open | 78.2 | 79.4 |
| | Add | 11.1 | 11.5 |
| | Text set | 6.81 | 7.03 |
| | Undo | 5.81 | 6.01 |
| | Redo | 5.77 | 5.98 |
| | Removal preview of the top Goal | 34.7 | 37.5 |
| | Problem list | 50.8 | 51.8 |
| | Checked write | 91.2 | 93.3 |
| | Recovery copy | 92.0 | 93.4 |
| | An edit and the page's reads | 91.4 | 93.8 |
| 5,000 nodes, 50 proposals | Open, with its review report | 102 | 105 |
| | The rebase, one proposal a slice | 2,690 | 2,800 |
| | Its longest slice | 56.2 | 56.7 |

**Slower: the removal preview of the top Goal**, 5 to 12% on every case
and in every pair (34.7 to 37.5 ms at 5,000 nodes, 12.9 to 13.7 at
2,000). libSACM 0.7.0 reworked the delete's plan, which the preview runs,
to share it with the discard. The preview of a single node's removal,
under 2.5 ms, is 1% less to 6% more.

**The same otherwise.** Of the 322 operations over half a millisecond
across the 16 cases, 289 are within 5% either way, rounded. Of the other
33, 16 are the previews of the top Goal's removal above. Thirteen are on
the 5,000-node case with 50 proposals, 5 to 10%: a text set, undo, redo
and the add, the review, and the registers, menus and removal preview
under 5 ms. That case moved as much between 0.5.3 and 0.6.0. The other
four, each 6 to 7%, are under 12 ms: the outline of the 5,000-node
Japanese case, the add menu of the 5,000-node glossary, the diagram as
JSON of the 5,000-node findings case, and the removal preview of the
2,000-node Japanese case. The memory held is the same to the byte.

### Measured in the browser (P2)

`pnpm --dir ui verify` (`ui/e2e/capture/timing.spec.ts`), on 4 December
2026 at `64131268`, in Playwright's headless Chromium, the production build
made with `--mode e2e`, a window of 1440 × 900 at a display interval of
16.7 ms, on the machine of P1's table, **under load**: another agent's
Playwright run (Chromium and Firefox, four workers) went on through it,
with a `cargo test` of libSACM and the user's development servers. The
generated cases are the native bench's plain tree, made with the core's
own commands. Each value is the median of three runs, in milliseconds; a
time runs from the input event the page received to the first animation
frame that shows the answer. Over its budget in bold.

| Measure | Budget (RS1) | Large case, 271 nodes | 2,000 nodes | 5,000 nodes |
|---|---|--:|--:|--:|
| Open to first paint | 1.5 s; 3 s at 5,000 | 109 | **2,058** | **5,180** |
| Open to the problem list and registers | (none: RS7 lets them come after) | 127 | 2,080 | 5,270 |
| Panning: paint interval, mean (worst); run 2, at fit | the display interval, +10%; worst 50 | 17.2 (33) | 16.7 (17) | **18.5** (33) |
| Zooming: the same | the same | 16.9 (33) | **19.6** (33) | **31.8** (50) |
| Hover shown | the next frame | **2 frames**, 22 ms | **2 frames**, 44 ms | **2 frames**, 76 ms |
| Selection shown | the next frame | 1 frame, 17 ms | 1 frame, 24 ms | 1 frame, 31 ms |
| The node's menu (the add menu) | 100 | 18 | 42 | 87 |
| Move… (its targets shown) | 100 | 18 | 39 | **132** |
| Connect… | 100 | 28 | 80 | **185** |
| Remove of a Goal with nodes under it (its question shown) | 100 | 24 | **102** | **240** |
| A line's menu | 100 | 23 | 53 | **159** |
| An edit to its diagram on screen: median of the fifteen (add, removal, undo, redo, text set) | 100; 300 at 5,000 (the 10,000's) | 40 | **104** | **342** |
| An edit: the slowest step's median (the add) | 300, to 2,000 nodes | 53 | 167 | 533 (no budget) |
| The problem list and registers current after an edit: the slowest step's median | 1 s; 3 s at 5,000 (the 10,000's) | 53 | 167 | 533 |
| Save (a download in the browser) | 1 s | 43 | 161 | 424 |
| The longest task on the main thread in an edit (checked since P5) | 50 | 0 | 163 | 529 |

The samples alone opened in 35 ms (the core sample) and 82 ms
(`oasc-ja`), and panned and zoomed at the display interval. In all, 13
budgets were over and 44 within, the zoom at 5,000 nodes counted over. The zoom at 5,000 nodes is over by the
display interval measured at rest (16.7 ms), as `verify` measures it now;
this first run took the interval during the wheel events, which a slow
paint lengthens (18.2 ms in one run), and called it within.

Read from the table:

- **Opening** is over at 2,000 and 5,000 nodes: 1.6 and 1.4 times the
  native open and first diagram (1.26 and 3.57 s), and one task on the
  main thread for nearly all of it (1.9 and 4.8 s): nothing is drawn and
  no input handled meanwhile (H1; P5, P7).
- **An edit** at 2,000 nodes is at its budget (a median of 104 ms against
  100; 50 natively for an edit and the page's reads), and at 5,000 over
  the 300 ms set for 10,000 nodes. Each edit is one task on the main thread
  as long as itself (H3; P3, P5). The problem list and the registers are
  current in the same frame as the diagram: the page reads them before it
  next draws, so "current" waits for nothing more.
- **The menus that ask the core** are within to 2,000 nodes but Remove,
  and over at 5,000 nodes but the add menu: the lookups of H4, and
  Remove's preview of what goes with the Goal.
- **Hover** is drawn one frame late at every size, the large case too:
  the pointer's move arrives at the start of a frame, and the page draws
  its answer only in the frame after (by the code: React renders a
  hover, a continuous event, after the frame it came in; a click is
  drawn before the next frame). It is the page's own work, not the core's.
- **Save** is within at every size; the recovery copy is not timed apart
  (it is the same checked write, a second after each change, on the main
  thread until P5).

**Panning and zooming were measured again (run 2)** after the review
found the first run's wrong: each run started where the last had left the
view and moved it one way only, so the diagram went off the canvas, which
does not draw what is off it, and later runs timed a canvas nearly empty.
Now each run starts at fit (Shift+1), the whole case on screen, and moves
one way and back by turns of a quarter of a second, staying near fit. The
row above is run 2's, on the branch after the review, under more load than
the first (the user's development server of another project busy
throughout; the edit's median at 2,000 nodes was 160 ms, at 5,000 627).
At fit the whole case is drawn each frame, so the figures rose: zooming
over at 2,000 nodes, panning and zooming over at 5,000. Drawing was not
counted a hot spot, on the spike's evidence (below the hot spots); these
figures, taken under load, say it should be measured again on a quiet
machine before P3 to P9 are ordered. The other rows are the first run's.

Run again to see the noise (the numbers above are the first run's):
`verify --quick` at `64131268`, under the same Playwright run, and the
timings alone after it, under a `cargo test --workspace` of another
session at up to 100% of the processor, with no other Playwright run (the
5,000 nodes once more after a fix to bringing a node into view). Most
medians were 10 to 45% higher (open at 5,000 nodes 7.3 and 7.5 s, an
edit's median at 2,000 nodes 100 and 142 ms), and the same budgets were
over but three near their line: the edit's median at 2,000 nodes (100 ms
once, within), Move… at 5,000 nodes (92 ms once, within) and the add menu
at 5,000 nodes (110 and 131 ms, over); Connect… at 2,000 nodes was 101 ms
once, and hover took three frames at 5,000 nodes once. No quieter hour
came while this was written: the machine was in use throughout.

### The core in a worker, measured (P5)

P2's timing spec (`ui/e2e/capture/timing.spec.ts`) at 5,000 nodes alone,
on 5 December 2026, in Playwright's headless Chromium, the production build
made with `--mode e2e`, on the machine of P1's table with other sessions at
work on it: main at `141714ab` (the core on the page) and this branch (the
core in its worker), each run with the same spec, one after the other. Each
value is the median of three, in milliseconds; "longest task" is the
longest task on the page's main thread from the input to the answer shown,
of the three runs.

| Measure | Main: the core on the page | P5: the core in a worker |
|---|--:|--:|
| Open to first paint | 7,325 | 4,900 |
| The longest task during the open | 7,206 | 173 |
| An edit to its diagram on screen: median of the fifteen | 340 | 199 |
| An add, to its problem list and registers current | 417 | 346 |
| The longest task in an edit | 434 | 64 |
| Save (a download) | 251 | 222 |
| The longest task in a Save | 247 | 0 |
| The menus that ask the core: the add menu, Move…, Connect…, Remove, a line's | 70, 77, 75, 136, 96 | 67, 63, 113, 128, 106 |
| Hover, selection shown | 2 frames, 1 frame | 2 frames, 1 frame |

The core's work is off the main thread: the open's one task of 7 s is
gone, the edit's of 300 to 430 ms and Save's are gone. **The check as
written is not quite met**: 12 of the fifteen edits still had a task of 50
to 64 ms, and the open one of 97 to 173. They are the page's own work, not
the core's: the diagram's JSON parsed on the page (about 40 ms at 5,000
nodes, from a profile of one add) and React drawing the panels, the Case
Explorer's tree with every one of its 5,000 rows in the page (H10: DATUM's
`Tree` renders every row, not only those in view). They are left to H10
and P9. The branch run again after the review's fixes (Save in two calls,
the rebase onto P4), with the machine busier (every figure 20 to 30%
slower, the open 6.3 s to first paint): every edit had a task of 58 to
86 ms, the open one of 75 to 248, Save none.

Two things in the spec counted Playwright's work as the page's, and both
are off now. Its trace (`trace: 'retain-on-failure'` in the capture
configuration) takes a snapshot of the page after each action, on the
main thread: at 5,000 nodes each was a task of 300 to 500 ms, as long as
an edit's, so P2's "longest task" figures above were partly the trace's.
And an `expect` on a locator not met at its first look takes an ARIA
snapshot of the page, 20 s at 5,000 nodes; with the core in a worker a
menu opens a moment after the click, so the first look missed it. The
spec runs without the trace and waits with `waitFor`. With the trace on,
main's edits had tasks of 200 to 420 ms and the branch's of 300 to 470 ms,
nearly all of them the trace's.

The latency fell too, against the cost of sending each answer across:
answers cross as the core's JSON text, which the page parses, because the
same answers copied as objects (structured clone) took longer than the
page's own parse, and an edit was then slower than on main.

### Where each operation runs, read from the code

Until P5, in the browser every core call was a synchronous WebAssembly
call on the page's main thread, wrapped in a promise: while it ran, nothing
was drawn and no input was handled. Since P5 the core runs in a Web Worker
of its own (`ui/src/core/wasm.worker.ts`), each call a message, started in
the order the page sent them (`ui/src/core/wasmCore.ts`). Since P6 the page
sends them in two lanes, the same in both shells (`ui/src/core/lanes.ts`):
the user's commands and their answers at once, the derived reads one at a
time once none of those is on its way. In the desktop
application the page calls Tauri commands (`ui/src/core/tauriCore.ts`).
Until P4, 106 of `af-desktop`'s 113 commands were not `async`, and Tauri ran
them on the application's main thread; the page waited on a promise and kept
drawing, but the window could not be moved, resized or closed. Since P4 every
command but `close_heard` runs on one thread of its own, in the order the
page sent them (`crates/af-desktop/src/off_main.rs`). Every command and every
call from an agent over `af-link` takes the one `Mutex<Desktop>`, so an
agent's call and the page's wait for each other
(`crates/af-desktop/src/link.rs`, `af-link`'s thread per connection).

| Operation | When it runs | What it costs, from the code |
|---|---|---|
| **Open** | A file is chosen | `xmi::read` (strict) and validation, the GSN view, the whole problem list, then, on the page's first `diagram()`, the layout and the whole render model as JSON. The first paint also waits for the problem list, the outline, the packages and the recovery copy's lookup (`useDocument.ts`, `show`). Since P7 the open is in three phases, the read, the view and the layout, and the problem list is read after the first paint (RS7 (b)) |
| **An edit** (any command, undo and redo included) | Each command | The command clones the document for its undo step (`af-session`, `step`), a clone that since libSACM 0.5.1 shares what the command does not change (LIB-EDIT-027); every open proposal is made again on the case (`Core::changed`, AU2) before the answer; then the view is derived again and the diagram, the problem list and the review's states are dropped (`Core::derive`) |
| **The edit's answers** | After each edit | The page reads the diagram (a whole new layout: text measurements are cached, placement and routing are not; the whole render model as JSON), the outline, the packages, the history and the element added, then the problem list. Each new diagram also makes it read the glossary, the term uses, the proposal open and the review, whether or not their tabs are shown (`useRead` in `document/reads.ts`); the CSE register waits for its tab (CS11), the evidence register for its view or a Solution selected (P3). The core keeps the diagram, the problem list, the registers, the glossary and the term uses for their revision (`Core::diagram_ref`, `Core::problems`, `Kept`), but the edit has just dropped them, so each is made again once; the proposal open and the review are kept by nothing and derived again at every read |
| **Layout** | First `diagram()` of a revision, a language, a text size, the package shown | Sizing is cached per text (cleared by a text size change); placement is linear; each routed line searches a grid of up to 200,000 points around every node, each step reading the lines drawn and the nodes' columns near it from an index (`af-layout/src/route.rs`; H6); each place tried for an assurance claim point or a ball's label reads only the nodes, lines and marks near it from an index of the same kind (`af-layout/src/layout.rs`; #858) |
| **The problem list** | Each revision, and each change of the review | Validation, ten GSN checks, the view's codes, the evidence register's, the glossary's and (when on) the CSE register's problems, SCCG's five pre-checks, the review's open findings with their states, and each GSN problem's repairs, from what they read of the case made once for the list (P3). When only the review changed, the document's problems are kept and only the review's made again (P3) |
| **Term matching** | Three times a revision: the diagram's term marks, `term_uses`, the glossary's problems; and in packets | `Matcher::find` tries, at each character, the terms that start with it (P3); the marks' widths are kept between diagrams |
| **The registers** (evidence, CSE, glossary) | Each read | Linear, with the indexes libSACM keeps (`referrers` is indexed) |
| **Menus that ask the core** | The add menu, Remove, Move…, Connect…, the start of a drag, a line's menu | Move and connect targets test every node, each looked up in an index (`onto`, P3). A removal orders and lists what goes through a map and an index (P3). Removal previews of a problem's repairs use the plan only (`line_removable`), cheap by design |
| **Save** | File ▸ Save | The checked write: XMI written, read back strictly and compared (`checked_xmi`). Desktop: an `async` command; browser: in the core's worker since P5, the page downloading what it wrote |
| **The recovery copy** | About a second after each change not saved (`RECOVERY_DELAY`) | The same checked write, and the review as JSON; browser: in the core's worker since P5, then IndexedDB from there |
| **Undo and redo** | Each | A swap of whole-document snapshots: cheap. The history keeps 100 of them (`HISTORY`), which since libSACM 0.5.1 share what did not change between them |
| **Drawing, pan, zoom, hit testing** | Each frame, each pointer move | Only what is in view is drawn; hit testing walks every node. In the page alone, never the core |
| **The panels** | Each answer | The Argument Navigator and the Glossary (DATUM's `Tree`), Evidence and CSE (DATUM's `Table`), the Problems list. Whether they render only the rows in view is not known |
| **An agent's call** | Each MCP tool | On a file: `af-mcp`'s own core in its own process, timed in its log (MF12). Over the link: the desktop's core, under the page's lock; with a proposal shown, each answer derives the case's view again (`Core::answer`) |
| **Search** | Not built | |

### The hot spots, ranked by evidence

Ranked again from P1's numbers (native, release); the first table's ranks
are kept as their names (H1 to H10). Ranked again on 5 December 2026,
after H6's fix ([measured above](#the-fixes-measured-p3)) took it from
first to seventh, and again the same day after RS11's fixes took H5 and
H4 to the last ranks, and after libSACM 0.5.2 took H9 there
([measured above](#libsacm-052-measured)).

| Rank | | Hot spot | Evidence | Measured or inferred |
|--:|---|---|---|---|
| 1 | H2 | **The rebase of open proposals inside every edit** | Fixed (P8): made again after the answer, one proposal a slice; at 5,000 nodes an edit 121 ms and a slice up to 568. Before, 50 open proposals: every edit, undo and redo 6.1 s at 2,000 nodes, 17.5 s at 5,000, 38 s at 10,000 (120, 350 and 760 ms a proposal, against 8 ms at the large case). The review read 0.7, 3.0 and 6.4 s; the open with its report 0.3, 1.2 and 3.1 s | Measured, native only |
| 2 | H1 | **Opening a large case**: the first layout measures every text | Open and first diagram 1.3 s at 2,000 nodes and 3.6 s at 5,000, natively; in the browser (P2) 2.1 and 5.2 s to first paint, over the budgets of 1.5 and 3 s, nearly all of it one task on the main thread; about 7 s at 10,000 natively, inferred from those, the run there having repeated its text. Japanese text adds 9 to 24% to the first layout | Measured, native and browser; 10,000 inferred |
| 3 | H3 | **Every edit derives and reads everything again** | An edit and the page's reads: 61 ms at 2,000 nodes and 231 at 5,000 natively after P3 (88 and 284 before); in the browser an edit's median of 116 and 278 ms, against 100 and 300, each one task on the main thread. The edit itself derives the view (its undo step no longer copies the case since libSACM 0.5.1: a text set 6 ms at 5,000 nodes, 15 before); the problem list (17 and 92 ms) is still the largest read, made once a revision | Measured, native and browser |
| 4 | H6 | **Routing lines to a second parent**, again at every layout, and every edit lays out again | Fixed in part (P3): the steps of a line's search read only what is near them. 200 second parents beside their first: every layout 70 ms at 2,000 nodes and 119 at 5,000, against 11 and 29 without (12.8 and 46 s before). Ten lines across a 500-node diagram: 0.1 s after an edit, 0.34 s for the first diagram (5.9 s before). What is left is the search itself, about 0.3 ms a line nearby and 10 ms a line across | Measured, native only |
| 5 | H7 | **The recovery copy and Save** | 79, 250 and 474 ms at 2,000, 5,000 and 10,000 nodes: within 1 s natively; on the browser's main thread a second after each pause until P5, in the core's worker since | Measured, native only |
| 6 | H8 | **The desktop's main thread and lock** | Fixed (P4): the commands run off the main thread. Before, an edit of 8 s (the 2,000-node case with 50 proposals) held the window's thread 8 s; after, it answered within 1.6 ms throughout. The lock is kept: the page's commands still wait for an agent's call, off the main thread now | Measured, the desktop application |
| 7 | H4 | **Lookups that grew with the square of the case** | Fixed (P3): Move… 2.5 and 8 ms, Connect… 1.7 and 5 at 2,000 and 5,000 nodes; removing the top Goal's preview 15 and 56 ms (149 and 1,452 before); the problem list with 50 shared identifiers 36 and 109 ms (190 and 326). In the browser Connect…, Remove and a line's menu are still over at 5,000 nodes (141, 206 and 108 ms): the page's work, not the core's | Measured, native and browser |
| 8 | H5 | **Term matching** | Fixed (P3): 500 terms, the term uses 12 and 28 ms (229 and 560 before), a diagram after an edit 35 and 80 ms (729 and 1,441), the page's reads again 4.7 and 12 ms (225 and 404) | Measured, native only |
| 9 | H9 | **Memory**: the undo history keeps a whole clone of the document an edit | Fixed by libSACM 0.5.1 (LIB-EDIT-027, [measured above](#libsacm-052-measured)): a clone shares what did not change, and the history after 100 edits holds 0.7 MB at the large case and 2,000 nodes and 0.9 MB at 5,000. Before, 93 MB, 650 MB, 1.6 GB and 3.3 GB at 10,000, against WebAssembly's 4 GB; the review with 50 proposals held one more copy (6, 16 and 32 MB), now 0.1 MB. 10,000 nodes not run again | Measured, native only |
| 10 | H10 | **Panels with thousands of rows** | DATUM's `Tree` renders every row: at 5,000 nodes the Case Explorer holds 5,000 rows in the page (P5's measures, the ARIA snapshot of the page). With the core in a worker, the page's own work after an edit is still a task of 50 to 64 ms, this among it. Not known for `Table` | Read from the page; not timed apart |

Not hot spots, on the evidence: validation and the view (under 1 ms at
1,090 elements); the add menu (under 0.1 ms at 10,000 nodes), the removal
preview (11 ms), the outline and the registers (11 ms), all measured by
P1; libSACM's lookups of what refers to an element (indexed);
the problem list's repairs (checked by plan, not by a trial removal);
drawing and panning (at the display rate to 7,496 nodes in the spike,
though not at fit from 2,000 nodes in P2's run 2, under load); a
text edit (committed once, not at each keystroke).

## Budgets

Budgets are what the measurements are checked against. They follow the
usual limits of response time: about 0.1 s feels immediate, about 1 s keeps
the user's train of thought, and past that the user needs to see progress
and, past a few seconds, a way out.

Decided (RS1), on the development machine, in Chromium, and in the desktop
application once it is driven over WebView2's debugging port, as P4 is
checked:

| Measure | Budget | Sizes |
|---|---|---|
| Panning and zooming | Mean at the display interval; worst frame 50 ms | Every size |
| Hover, selection and anything else the page answers alone | The next frame | Every size |
| The page's main thread busy at once (a long task) | 50 ms, during the scripted edits | Every size, once the core is off it (P5) |
| An edit: from the command to its diagram on screen | Median 100 ms, worst 300 ms | To 2,000 nodes; a median of 300 ms at 10,000 |
| A menu that asks the core (add, Remove, Move…, Connect…, a line's menu) | 100 ms | To 10,000 nodes |
| The problem list, the registers and the review current after an edit | 1 s after the last edit | 2,000 nodes; 3 s at 10,000 |
| Open to first paint | 1.5 s (milestone 1's budget) | The large case and 2,000 nodes; 3 s at 5,000; 6 s at 10,000 |
| Save, and the recovery copy | 1 s; the recovery copy never on the main thread | To 10,000 nodes |
| Progress shown | From 300 ms after the user acted | Anything the user waits for |
| Cancel offered | From 2 s, where cancelling is safe (RS8) | Open |

## Step one: measure

Nothing is changed for speed before it is measured. Two harnesses, one
native and one in the browser, run on the same cases.

**The cases.** The large case and `oasc-ja`, as now, and synthetic cases of
2,000, 5,000 and 10,000 nodes, generated by the core's own commands (a new
case, then adds), so that each is a file the editor would write. 10,000
nodes is run for major releases only (the user's decision of 4 December
2026): its cases take most of an hour to make. Each size
has stress variants, one condition at a time:

| Variant | What it stresses |
|---|---|
| Plain | A tree of Goals, Strategies and Solutions, with context, about the large case's shape |
| A glossary of 500 terms, used throughout | Term matching (H5) |
| 200 second parents across the diagram | Routing (H6) |
| 50 open proposals | The rebase (H2) |
| 100 open findings and 50 duplicate identifiers | The problem list's review states and repairs (H3, H4) |
| Japanese text | Text shaping (`oasc-ja` opens slower than the larger English case) |

**Native.** An example of `af-api`, as the layout gallery is one of
`af-layout`:
`cargo run --release -p af-api --example bench -- <out-dir>`, with
`--release-sizes` for 10,000 nodes. It writes the
synthetic cases to `<out-dir>`, and times each public operation of `Core`
on each case: open, the first diagram, the problem list, each register, the
review, an add, a text set, an undo, a redo, Move… and Connect… targets, a
removal preview, the checked write and the recovery copy. It reports the
median of five, and the memory the undo history holds after 100 edits. It
writes a Markdown table and a JSON file. It checks no budget: native numbers
tell where the time goes, the browser's are what the user feels.

**In the browser.** The capture spec's `timing` test grows to open each
synthetic case and run one scripted sequence: an add under a Goal, a text
set, undo, redo, Move… targets, a removal, Save. For each step it records
the time from the command to its diagram on screen, the time until the
problem list is of the revision on screen, and the long tasks on the main
thread (`PerformanceObserver`, `longtask`, which Chromium reports).
`pnpm --dir ui verify` writes them into its report beside the budgets, each
row passed or over.

Built as P2 (`ui/e2e/capture/timing.spec.ts`): the plain generated cases
of 2,000 and 5,000 nodes, made by the native bench (`--runs 0 --variants
plain --reuse`) and kept between runs; the open, panning and zooming at
every case, and at the large case, 2,000 and 5,000 nodes the sequence:
hover and a selection, the node's menu and an add from it, the Solution
added removed with Delete, undo and redo of that, a text set (the Goal's
name), the menus Move…, Connect…, Remove (it asks first) and a line's, and
Save. A time runs from the input event the page received to the first
animation frame that shows the answer; "current" waits for the problem
list, the evidence register, the glossary and the term uses to be of the
revision on screen (the review carries its own revision, so it is not
waited for). The stress variants are timed natively only: in the browser
their edits run for seconds to minutes each (P1), which would make
`verify` hours long.

**Every night.** (Since 23 December 2026 before each release instead: [the nightly run](../testing/nightly.md) moved to GitHub, where the timings are not checked.) The nightly run (`scripts/nightly/run.ps1`, merged in #699)
runs `verify`. It gets a row for the budgets, failed when a median is over
its budget, and the native bench's table in its report folder. A budget is
a median of three, so one slow run on a machine in use does not fail it.
Built as P2: the `budgets` row. It fails on a **regression only**, the
user's decision on 4 December 2026: a figure within its budget that goes
over by more than a small allowance, a known over more than 50% worse than
its baseline figure, or a case not measured. The allowance, the user's
decision the same day, is one frame for hover and selection and 10% of
the budget for a time (opening, the menus, an edit and the reads after it,
Save, the paint intervals and worst frames of panning and zooming): a
figure on its line, such as zooming's worst frame at 5,000 nodes (50 ms
of 50), does not fail a night for a millisecond. The budgets stay as
written: an over within the allowance is shown as "over, within the
allowance". The known overs
are named with their figures in `ui/scripts/budgets-baseline.json`, each
the highest median of that day's runs; the report shows them all, marked
known. A known over that comes within is named, and does not fail: the
change with the fix that brought it within removes it, by hand (the
baseline does not ratchet itself), so it only shrinks
([the nightly run](../testing/nightly.md#the-budget-row) says why 50%).
The native bench's table
is not in the nightly run yet: the bench is run by hand ([commands](../engineering/commands.md#the-cores-speed)), and
timing it each night would add about ten minutes; it is for the user to
decide.

## Not blocking the interface

### The options

| | Option | What it gives | What it costs |
|---|---|---|---|
| A | **Make the work cheaper** where it runs now: indexes for the lookups of H4, one term matcher a revision (H5), the core caching each answer for its revision, reading a register only while its tab is shown, the problem list's sources kept apart so a change of the review does not validate the document again | The same results sooner, in both shells, with nothing new to learn | No ceiling: a case large enough still freezes the browser's page; open shows nothing while it runs |
| B | **The core in a Web Worker** in the browser, and the desktop's commands `async`, run off the main thread | The page never freezes: it pans, animates progress and takes input while the core works. `ui/src/core/Core.ts` is already asynchronous in every method, so the interface does not change | A worker to start with the fonts and the WebAssembly; answers copied as strings (they are JSON already); the test hooks and the browser's recovery copy move with the core; one core still does one thing at a time |
| C | **Two lanes in front of the core**: the user's commands and the answers they wait for first; the problem list, the registers, the review and the rebase after, each tagged with its revision and skipped when a newer revision has come | An edit never waits behind a check; stale work is never started | Needs B to matter in the browser; a background call already running still delays the next edit by its own length |
| D | **Work in slices**: long background work (the rebase, a large problem list) done a bounded number of items a call, the shell asking for the next slice when nothing else waits | A check gives way to an edit within one slice; progress can be counted | A resumable state in the core for each sliced job; only worth it where a single call is over about 50 ms at the target sizes |
| E | **Incremental derivation**: from a command's change record, derive only what it touched (placement of untouched branches, problems of untouched nodes, register rows) | The largest gain at 10,000 nodes | The hardest to get right: an incremental result that differs from a whole one is a silent error in an assurance tool. Each needs a test that compares it with the whole result |
| F | **A second core for checks**, in its own worker, kept in step by replaying each command | Checks in parallel with editing, cancelled by stopping the worker | Two copies of the case in memory, and two that can drift apart; against the spirit of one model |

**Recommended: A, then B with C, then D where the measurements show a
background call over 50 ms.** E is deferred until a measurement shows a
budget A to D cannot meet, layout first. F is not recommended.

A comes first because it is cheap and helps both shells at once, and
because the code already shows quadratic work and answers read for nothing.
B and C are what make the interface never freeze, whatever the size; B
alone would only move the freeze from the page to the queue. D is the
smallest change that keeps C honest for the two jobs already known to be
long: the rebase and, at 10,000 nodes, possibly the problem list.

### Within the rules

- **The core stays pure.** The worker belongs to the web shell, as the
  WebAssembly host does now; the desktop's threads belong to `af-desktop`.
  No crate down to `af-api` gets a thread or a clock. Slices are counted in
  items, never in time. Progress and an interruption, where needed, come in
  through traits the shells implement, as the rules allow.
- **One model.** The worker holds the only document; the page holds answers,
  as it does now. Nothing is copied back to the page as a model.
- **Desktop and web.** Both shells get the same lanes behind `Core.ts`; they
  differ only in where the core runs, a worker or a thread.

### What stays synchronous

A command and its undo step are made in one call to the core: applied all
or none, a new revision, the step recorded (`af-session`, `step`). Commands
run in the order the user gave them (`ui/src/core/inOrder.ts`), Undo
included: an Undo asked for while an edit is on its way runs after it, and
takes it back. The edit's own answers (its diagram, the element it added)
are in the foreground lane: the user waits for them, within the edit's
budget.

Everything derived from the revision is in the background lane. Every
answer carries a revision, but not always the same one: `Outline`,
`History`, `Glossary`, `EvidenceRegister`, `CseRegister`, `TermUses` and
`Proposing` carry the case's; `Review` carries the review's own, which goes
up only when its findings or proposals change; `Problems` carries both.
Before P6 the page checked only some of them: the diagram by
`ui/src/review/freshness.ts`, the outline and the problem list in
`ui/src/document/useDocument.ts`, against the revision on screen; the registers and
the review were shown as the latest answer asked for (`useRead`). Built
(P6): each derived read is asked with the case's revision on screen, and
dropped before it is sent if another revision is on screen by its turn, or
if its asker has asked again since: a change of the review asks the
problem list and the review again, so the review's revision needs no tag
of its own. The problem list is shown only if it is of the revision on
screen, as before; a register or the review that comes of an older revision
is shown, but stays marked as being checked until the answer of the
revision on screen comes (RS10), so nothing in it can be acted on.

An action taken from an older answer is refused by the core, but by two
different guards. A repair, like every edit command, carries the case's
revision and is refused as out of date (AF-EDIT-009). Accept carries no
revision: it names the proposal, and is refused while the proposal is
stale (AF-REVIEW-013), which today the rebase inside every edit keeps
true. Once the rebase runs in the background (RS6), that guard holds only
if Accept first makes its proposal again on the case as it is, in the
same call, and refuses it as stale if that run says so. RS6 requires this.

### The recommended shape

```mermaid
flowchart LR
    subgraph page["the page (main thread)"]
        ui[React, the canvas] --> lanes[Core.ts<br/>two lanes, by revision]
    end
    lanes -->|browser: postMessage| worker[Web Worker<br/>af-wasm: the one core]
    lanes -->|desktop: invoke| thread[af-desktop<br/>the commands' thread, the one core]
    agent([the user's agent]) -->|MCP| mcp[af-mcp] -->|af-link| thread
```

## What the user sees

All text is the frontend's, in English and Japanese; the core sends codes
(for an open's phase, for instance), never sentences. DATUM's `ProgressBar`,
inline in the status bar, and its `Button` with `loading` are the pieces.

| Situation | What the user sees |
|---|---|
| An edit within its budget | Nothing new: the diagram changes and the status bar says what was done ("Goal G12 added"), as now |
| An edit still running after 300 ms | The status bar: "Applying…", with an indeterminate bar. The canvas still pans and zooms; commands given meanwhile wait their turn, in order |
| Checks after an edit (background) | After 300 ms only, so a fast check never flickers: the status bar's problem counts read "Checking…". The Problems panel keeps the last list, in the secondary text colour, with "Checking…" in its bar, its repairs unavailable until the list is current. The Evidence, Claims and evidence and Glossary tabs do the same. The diagram's problem marks stay until the new list replaces them |
| Proposals being made again (background) | Each open proposal in the Review tab reads "Checking against the case…"; its Accept is unavailable until it is current or stale |
| Opening a file | After 300 ms: "Opening safety-case.sacm…" in the status bar, and in the middle of the canvas while nothing is shown, with the phase: "Reading the file", "Checking the case", "Laying out the diagram" ("Step 2 of 3"). From 2 s, Cancel. A cancelled open leaves nothing open, and the status bar says "Opening safety-case.sacm was cancelled" |
| Saving | After 300 ms: "Saving safety-case.sacm…", indeterminate; Save unavailable meanwhile; no Cancel, as a save is whole or nothing |
| An agent's call over the link | As now. The user's commands go first |

For assistive technology, the progress bar has its role and value; the
status bar's change to "Opening…" and its end are announced politely.
"Checking…" is not announced: it comes after every edit, and saying it each
time would be noise.

## Decisions

Decided by the user on 4 December 2026, each as its row recommends.

| | Question | Options | Recommended | Why |
|---|---|---|---|---|
| RS1 | **The budgets** | The table in [Budgets](#budgets); or milestone 1's budgets alone (open and pan) | The table | An edit, a menu and the checks after an edit have no budget today, and they are what a user meets most |
| RS2 | **The cases measured** | (a) the samples only; (b) and synthetic cases of 2,000, 5,000 and 10,000 nodes generated by the core's commands, with the stress variants; (c) and real large cases from users | (b) now, (c) when one is offered | No sample is over 271 nodes. Generated cases are files the editor writes, need no large file in the repository, and stress one thing at a time |
| RS3 | **Where the browser's core runs** | (a) the main thread, as now; (b) a dedicated Web Worker | (b) | The only way a long call cannot freeze the page. `Core.ts` is asynchronous already |
| RS4 | **Where the desktop's commands run** | (a) as now, 98 of 105 on the main thread; (b) every command `async`, its core call on a blocking thread, the same lock | (b), built as one thread for the commands, in the order they arrive (P4) | The window's frame stays live during a long call. The lock still orders the page's commands and an agent's. Built (P4): `async` commands start on Tauri's runtime before any of their code runs, so two the page sent one after the other could take the lock in either order; the main thread hands each command to one thread as it arrives instead, which keeps today's order |
| RS5 | **The order of work** | (a) one queue, in the order asked, as now; (b) two lanes: the user's commands and their answers first, derived answers after, dropped when a newer revision has come | (b), the order of commands kept within the first lane | An edit never waits behind a check, and no check runs for a revision no longer shown |
| RS6 | **The rebase of open proposals (AU2)** | (a) inside every change of the case, as now; (b) after the change's answer, in the background, one proposal a slice; Accept, Make again and an agent's answer about a proposal make that one again first, in the same call, Accept refusing it as stale (AF-REVIEW-013) if that run says so, since Accept carries no revision; (c) only at Accept and when a proposal is shown, as AU2's fallback says | (b) | AU2's rule is kept: every open proposal is made again after every change, only not before the edit's answer. (c) would show a proposal as current that is not |
| RS7 | **What an open waits for** | (a) as now: the problem list before the first paint; (b) the diagram first, the problem list after as a background answer, the status bar's counts arriving with it | (b) | P8 of [the problem list](milestone-1-problems.md) is kept: one count, the list's; it only arrives after the diagram. A user sees the case sooner |
| RS8 | **What can be cancelled** | Open, an edit, Save, a check | Open alone. In the browser, by stopping the worker and starting a new core: safe, as the case open before was given up first (the page asks about its changes, and its recovery copy goes, R3). On the desktop, by an interruption the shell sets, which the core reads between an open's phases, and since #1681 as it lays out the diagram | An edit is all or none and has Undo; a save is whole or nothing; a check is superseded by itself. A worker cannot be interrupted while it runs, but can be stopped |
| RS9 | **Progress** | (a) an indeterminate bar alone; (b) an open's phases as codes through a trait the shell implements, the bar counting them | (b) | A phase says what is slow, in the user's words and in a report. libSACM's read is one call, so its phase is indeterminate |
| RS10 | **An answer being checked** | (a) emptied until the new one comes; (b) the last one kept, marked as being checked, its actions unavailable | (b) | The panel does not jump after every edit, and nothing from an older revision can be acted on |
| RS11 | **The fixes of option A** | Each found by the code: indexes for H4; one term matcher a revision, shared, and a faster match (H5); the answers the core keeps for no revision (registers, glossary, term uses, review) kept per revision, as the diagram and the problem list already are; registers read only while their tab is shown; the problem list kept by source | Each, with a test that its answer equals the old one, and the bench before and after | Cheap, safe, and in both shells |
| RS12 | **Incremental layout and problems (E)** | Now, or when a budget is missed at 5,000 nodes after A to D | When missed | The riskiest change, for a gain not yet shown to be needed |
| RS13 | **The undo history's memory** | (a) 100 whole snapshots, as now; (b) fewer for a large case; (c) snapshots that share what did not change, in libSACM | Measured first (P1); (c) if it is too much, since it keeps every step | Measured by P1: too much. Each step is a whole clone, 6.5 MB at 2,000 nodes and 33 MB at 10,000; 100 of them hold 650 MB and 3.3 GB, near WebAssembly's 4 GB. So (c). Done in libSACM 0.5.1 (LIB-EDIT-027), taken in with 0.5.2: 100 edits hold 0.9 MB at 5,000 nodes ([measured above](#libsacm-052-measured)) |

## The codes

Numbered when built; none reaches an agent, so none needs a meaning in
`af_agent::meanings` unless an agent can meet it.

| Code | When |
|---|---|
| `AF-OPEN-001` to `AF-OPEN-003` | An open's phase (RS9): reading the file, checking the case, laying out the diagram (`af_api::contract::OpenPhase`) |
| `AF-OPEN-004` | A refusal: an open the user cancelled (RS8). The desktop's core answers it; in the browser the worker is stopped and the page answers it in the core's words (`ui/src/core/wasmCore.ts`) |
| `AF-OPEN-005` | Not a refusal: the file opened is a GSN Metamodel file, open read-only (GF-1, [GM1 b](gsn-metamodel-files.md)); `OpenResult::Opened.read_only` and `History.read_only` carry it |
| `AF-OPEN-006` | A refusal: a GSN Metamodel file with a SupportedBy or InContextOf, its ends all elements, that libSACM will not turn round to SACM's direction (GF-1, #1027), with the line's id (`relationship`) and libSACM's code (`code`); an agent meets it in AF-MCP-003, the line's id and libSACM's code after it, and has its meaning |
| `AF-OPEN-007` | Not a refusal: the desktop opened the file through a link into another folder, and the case cites files by relative references, which are read from the link's folder (S4 of the [save plan](milestone-2-save.md), #1901). Said once in the status bar as the file opens, by the way the recovery copies beside it are; no agent meets it |

## The pieces

| Piece | Where |
|---|---|
| The generated cases and the native bench | `crates/af-api/examples/bench.rs` |
| The browser's timings and budgets | `ui/e2e/capture/timing.spec.ts`, `ui/scripts/budgets.mjs`, `ui/scripts/verify.mjs`; the reads' revisions in the test hook (`ui/src/testHook.ts`) |
| The nightly budget check | `scripts/nightly/run.ps1`, its `budgets` row ([the nightly run](../testing/nightly.md#the-budget-row)) |
| The fixes of RS11 | `af-gsn` (`commands`), `af-sccg` (`prechecks`), `af-terms` (`Matcher`), `af-api` (caches, `convert`), `af-problems`, `ui/src/document/useDocument.ts` |
| The worker and the lanes | `ui/src/core/` (a worker core beside `wasmCore.ts`), `crates/af-wasm` |
| The desktop's threads | `crates/af-desktop` |
| The rebase in slices | `af-review` (`proposal`), `af-api` |
| An open's phases and its interruption | `af-api` (traits), `af-wasm`, `af-desktop` |
| What the user sees | `ui/src/App.tsx`, the status bar, the Problems, register and Review panels, both languages |

## The goals

In order; each is small and checked on its own.

- [x] **P1.** The native bench (RS2): the generated cases and every
      operation of [Step one](#step-one-measure) timed at each size and
      variant, the undo history's memory with it. Its first table is
      recorded on this page, with the hot spots ranked again
      (`crates/af-api/examples/bench.rs`; 10,000 nodes partial, and run for
      major releases only).
- [x] **P2.** The browser's timings at size in `verify` and the budgets
      beside them (RS1); and the nightly run's budget row, once #699 is
      merged. Checked by a budget made too small on purpose failing the
      row, then restored. Its first table is
      [recorded above](#measured-in-the-browser-p2)
      (`ui/e2e/capture/timing.spec.ts`, `ui/scripts/budgets.mjs`; the
      nightly run's `budgets` row). The break check, the row run as
      `run.ps1` runs it: on the samples' timings alone it passed (10
      within, 0 over); with the open's budget to 2,000 nodes set to 30 ms
      it failed, naming the two opens over; restored, it passed again. (The
      review then made a case missing from the timings fail the row, so the
      samples alone fail it now.) On the whole first run it fails, 12 over;
      with Save's budget to 2,000 nodes at 30 ms, 14, the two Saves named;
      restored, 12. After the user's decision (regressions only, above),
      checked again through the row as `run.ps1` runs it, on run 2's
      timings with the baseline: it passed (17 known over, none new);
      with Save at 2,000 nodes five times as long (1.32 s against 1 s) it
      failed, "over newly"; with the open at 5,000 nodes 1.6 times as long
      (10.6 s, baseline 7.47 s) it passed, within the margin, and 1.8
      times (12.0 s) it failed, "worse than the baseline"; restored, it
      passed. And a case made to fail (`oasc-ja` throwing at its start,
      the samples run alone): the core sample's timings kept, `oasc-ja`
      and the cases not run "not measured", the row failed naming them;
      restored, both samples measured. The allowance, checked the same
      way: Save at 5,000 nodes set to 1,095 ms passed (over, within the
      allowance of 1,100) and to 1,105 ms failed, "past the allowance";
      the large case's selection at 2 frames passed and at 3 failed.
- [x] **P3.** The fixes of RS11, each a commit with a test that its answer
      equals the old one, and P1's numbers before and after
      ([measured above](#the-fixes-measured-p3)): H6, the routing of lines
      to a second parent; H4's indexes; H5's match and term marks; the
      registers, the glossary and the term uses kept per revision; the
      problem list kept by source; the Evidence register read only while
      it is shown. Not built, as not worth it: one matcher shared a
      revision, and the review kept.
- [x] **P4.** The desktop's commands off the main thread (RS4). Checked in
      the desktop application, driven over WebView2's debugging port: the
      window moves and the page pans during an agent's long call.
      Built as one thread that runs the commands in the order the main
      thread receives them (`crates/af-desktop/src/off_main.rs`, RS4 as
      built), the one lock kept. `close_heard` alone stays on the main
      thread: it pairs with the window's close, which the main thread
      handles, and queued behind a long call it would let a second click
      on the close button close the window without asking. The window's
      close no longer reads the case or waits for the lock: every close is
      held for the page (`close_wants_asking`), which asks from the history
      read after the calls on their way (`guardSettled`) and closes at once
      when nothing would be lost, so an edit still running, or queued and
      not yet holding the lock, is asked about (a test queues one behind a
      command held on a gate, and failed with the lock read instead).
      Checked so: a case saved, an edit of 6 s, the window
      sent its close 1.9 s in: the question about the case's changes came
      at 6.2 s and the window stayed; with no edit, the window closed 64 ms
      after. A panic in a command answers `core-poisoned`, the code
      the commands after it give, where it ended the application. The window's end
      (`Destroyed`) still waits for the lock, to remove the recovery copy
      the user gave up. Tests: the commands through Tauri's own dispatch on
      its mock runtime (`crates/af-desktop/tests/off_main.rs`): run on the
      commands' thread, in the order sent behind a long call, `close_heard`
      not held by it, an unknown command and a panic refused; each test
      seen to fail with the dispatch broken, and none timed by the clock. The check, release builds with
      the interface built in, one fresh process each, on the 2,000-node case
      with 50 open proposals and its review: one edit (Set text), which
      makes the 50 proposals again, about 8 s; meanwhile the canvas panned
      70 times by the mouse over CDP, and the window's thread was sent
      `WM_NULL` every 50 ms and moved by 60 px. With P4: 7.8 s, every pan
      moved the diagram, the worst frame 12 ms, the window answered all 125
      pings within 1.6 ms and moved 3 ms after it was asked. Before (main):
      8.1 s, the page panned too (WebView2 draws and takes CDP's input in
      its own processes), but the window's thread did not answer for 8.0 s,
      the whole edit. The mouse itself was not used, the user being at the
      machine; an agent's long call takes the same lock from af-link's
      thread, which was off the main thread before.
- [x] **P5.** The browser's core in a Web Worker (RS3), `Core.ts`
      unchanged, the recovery copy with it. Checked by no long task over
      50 ms on the main thread during P2's sequence at 5,000 nodes, and the
      browser tests in Chromium, Firefox and WebKit.
      Built as a module worker (`ui/src/core/wasm.worker.ts`) holding
      af-wasm and the recovery copy (`wasmCalls.ts`, IndexedDB from the
      worker); the page sends each call as a message, in the order it
      makes them, one queue as before (`workerLink.ts`), and keeps what
      only a page can do: the downloads, the recent files (their bytes are
      copied to the worker to open) and the agents' stand-in
      (`wasmCore.ts`). Save is two calls, as before in order: written and
      checked in the worker, downloaded by the page, then marked saved in
      the worker and its copy removed; a change that came between is not
      marked saved (AF-SAVE-006), as it is not in the download, and nothing
      is marked saved for another case opened meanwhile (the review's
      revision starts again with each case). A call that
      traps in the WebAssembly (a panic, its stack run out) poisons the
      core: no call reaches it again, and the page is told at once and
      refuses the calls on their way, those waiting on IndexedDB too. A worker that fails outside a call, or cannot
      read one, ends the link. Either way every call waiting and after is
      refused with `core-poisoned`, the desktop's code (P4), none left to
      hang. The menu key's own contextmenu event,
      which Windows sends on the key's release and which could now come
      before the key's menu had opened, no longer replaces it
      (`DiagramCanvas.tsx`). [Measured above](#the-core-in-a-worker-measured-p5):
      the open's task of 7.2 s and the edits' of 300 to 430 ms are gone;
      12 of the fifteen edits still had a task of 50 to 64 ms (58 to 86
      in a run on a busier machine), the page's own parse and render, left
      to H10 and P9. Browser tests: the 14 specs that reach the core, the
      files, the recovery copy, the recent files, the agents' stand-in and
      the test hooks (open, save, recovery, welcome, new case, reports,
      editing, agents, pattern file, menu, ask review, drawing, review,
      interaction): 122 tests, all passed in Chromium, Firefox and WebKit
      (two skipped by design in Firefox and WebKit).
- [x] **P6.** The two lanes (RS5) and the answers being checked (RS10):
      "Checking…" in the status bar and the panels, actions unavailable
      while it shows. Browser tests with a build that slows the background
      answers, as `slowTexts` slows a text's.
      Built as two lanes the page schedules (`ui/src/core/lanes.ts`), in
      front of `Core.ts` in both shells, so the desktop and the browser
      behave alike and neither shell changed: the worker and the desktop's
      commands' thread still run what they are sent one at a time, in
      order, which keeps P4's lock and order and P5's poisoning, saves
      tied to their opening and recovery copy as they were. The first lane
      is every call but seven reads: sent at once, in the order made. The
      second is the problem list, the evidence and CSE registers, the
      glossary, the term uses, the proposal open and the review: one sent
      at a time, in a task after the page's own work, so a command's
      answers asked as soon as it is answered go first; a read is dropped
      unsent once another revision is on screen or its asker has asked
      again. An open's problem list, which the first paint waited for until
      RS7 (b), was read in the first lane (`awaited`, gone with P7). The recovery copy and
      Save stay in the first lane: they are writes, not answers; the copy
      of a recent file the browser keeps is in neither, as no one waits
      for it. While a derived answer is asked and not yet answered, or is
      of an older revision, it is kept; once that has lasted 300 ms its
      panel says "Checking…" and its text takes the secondary colour (first
      faded, below the contrast text needs: #1264), its actions unavailable
      and looking so (Problems: the repairs; Glossary: add, remove and a
      term's categories, its texts still typed; Evidence: a row's
      location opened from the register, the fields in Element
      Properties still typed, as the glossary's; Claims and evidence;
      Review: what its bar and its dialogs do to a finding or a proposal,
      and a proposal's preview, a finding chosen still going back to the
      case), and the status bar's counts say
      "Checking…", in English and Japanese. Within those 300 ms an action
      reaches the core, which refuses one of an older revision, as before:
      a repair carries its revision (AF-EDIT-009), and Accept refuses a
      stale proposal (AF-REVIEW-013). Made unavailable at once, every
      button would flicker after every edit. A problem list that could not
      be read again stays marked, as a register does. The review is
      checked from the moment a change to it is answered, not only once
      the problem list brings its new revision. A field's text follows a
      newer answer even when the text is the same (`TextProperty`'s `of`),
      and a text is compared with the one it will stand at, the one on its
      way, else the one last applied, else the one shown (one written
      again after another is sent is sent; the text before, typed back,
      is), and Escape and a refused single line put that one back, since
      the answer that held a text set and taken back at once may now be
      dropped unseen.
      Checked by `ui/src/core/lanes.test.ts` (order within the first lane,
      one derived read at a time behind it, a command sent at once while a
      read is on its way, reads dropped by revision and by asker, a failed
      call freeing its lane) and `ui/e2e/lanes.spec.ts`, in a build whose
      every derived read holds the worker for 1 s (`slowChecks`): an edit
      made while revision 2's checks run waits only for the one read
      already sent (about 1 s), and is on screen while revision 3's are
      still being made; revision 2's other four reads are never sent; the
      problem list is kept, quieter and said to be "Checking…", the status
      bar's counts too, its repair unavailable and a click on it doing
      nothing, and the repair is made once the list is current; a quick
      check shows neither; a glossary text set and taken back at once
      shows the text taken back; one set and typed back at once is
      applied, and so is one written again after another is sent; Escape
      and a refused single line over a text no answer shows yet put that
      text back, and leaving the field then sends nothing; and a review
      changed is said to be checked at once, a finding chosen while it is
      closing the proposal open. In Chromium, Firefox and WebKit, the
      first five run twice. Each was seen to fail with its part broken:
      the lanes off (four reads of revision 2 sent before the second
      edit), the drop off (two sent after it), the problem list's checking
      ignored, its repair left available, "Checking…" shown at once, each
      of the field's new rules taken out, the review not marked when it
      changes, and a finding chosen while it is checked doing nothing.
      The problem list kept after a read that failed has no browser test:
      the build has no way to fail a read. The Chromium specs of the panels, the problems,
      the registers, the glossary and the terms, the review, the findings
      and proposals, editing, the agents, recovery, open, save and a new
      case passed but four that fail on `main` as well (86d052e0): three
      of `undeveloped-repair.spec.ts`, whose checkbox is read back before
      its answer comes, and the long list's mark in
      `problem-marks.spec.ts`.
- [x] **P7.** An open's phases, its progress and its Cancel (RS7 to RS9),
      in both shells and both languages. Browser tests with a slowed open;
      the desktop checked as P4 is.
      Built in the core as `Core::open_watched` (`af-api`), which tells an
      `OpenWatch` the shell implements each phase as it starts, reading the
      file (`AF-OPEN-001`: the strict read and its validation), checking the
      case (`AF-OPEN-002`: the GSN view) and laying out the diagram
      (`AF-OPEN-003`: the first layout, made by the open where the core has
      its fonts, so that the page's first `diagram()` finds it), and asks
      it between them and after the last whether the user cancelled; a
      cancelled open closes the case and is refused with `AF-OPEN-004`, a
      revision of its own, nothing open. The open no longer makes the
      problem list: the page shows the diagram, the outline, the packages
      and the history, then reads the list in the second lane, and the
      status bar's counts come with it, "Checking…" until then (RS7 (b);
      `awaited` is gone). A list that could not be read says so, in the
      counts and the Problems panel, where before the open failed. The browser's worker posts each phase to the
      page as it starts; Cancel stops the worker and starts another
      (`workerLink`'s `restart`): the open, and a new case or pattern on
      its way, are answered cancelled at once, the new core is given the
      language, the style and the CSE setting the page gave the old, and
      every other call on its way or made meanwhile is sent to it after
      them, in order. On the desktop each open the page asks for carries a
      ticket of the page's making (`x-open-ticket`, or the open dialog's
      and the recent file's `ticket`); its phases come back as the event
      `af-open-phase`, the file chosen in the open dialog named in it, and
      `cancel_open` runs on the main thread (`ON_MAIN`, beside
      `close_heard`), not behind the open, recording the ticket the open
      reads between its phases (`crates/af-desktop/src/opening.rs`; each
      ticket kept until its open ends, so one Cancel does not undo
      another). The page also cancels the open on its own side: whatever
      of it is still to come, the file it is fetching or reading or the
      answers it is reading after, is dropped, and the core closes what it
      may have opened. A phase is shown only of the open the page last
      sent, and only while that open is of its latest request: not one
      given up by File ▸ Close, nor an older open's while the next file
      waits behind it (the worker numbers the opens as they arrive and
      tells each phase with its open's number; the desktop sends the
      ticket). Only the desktop's open dialog's open is first heard of by
      its phases. The
      page (`ui/src/shell/OpeningProgress.tsx`) shows nothing for 300 ms; then
      "Opening safety-case.sacm…" with DATUM's progress bar, its value the
      phase's step, in the status bar and, while no case is shown, in the
      middle of the canvas with the phase under it ("Step 2 of 3"); from
      2 s, Cancel, in the middle of the canvas while the open is shown
      there, else in the status bar. A cancelled open leaves nothing open,
      the welcome shown, and the status bar says "Opening safety-case.sacm
      was cancelled". When Cancel disappears, focus returns to the
      chosen welcome action or recent file, or to **Open a file…** if
      the open started elsewhere. The open and its end are announced politely. The
      bar has its role and value. In English and Japanese. A new case or
      pattern, made by the core in an instant, is not watched.
      Checked by `crates/af-api/tests/open_phases.rs` (the phases in order
      and the questions between them, the watched open answering and
      drawing as the plain one, no layout phase without the fonts, a
      refused file ending in its first phase, a Cancel at each question
      refused with nothing open and the next open opening),
      `crates/af-desktop/tests/open_cancel.rs` on Tauri's mock runtime, as
      P4's tests (a Cancel answered on the main thread while the open is
      held in its second phase, the open then refused with nothing open
      and no phase after; a Cancel sent while the open waits behind a long
      call ending it after its first phase; another open's ticket leaving
      an open alone, its three phases sent in order),
      `ui/src/core/workerLink.test.ts` (the phases heard; a restart
      answering the open and sending the rest after the new start, in
      order; a new start that fails refusing everything; the browser
      core's Cancel replaying the settings), `lanes.test.ts` (Cancel held
      by no lane), `wasmWorker.test.ts` (the phases posted before the
      answer) and `ui/e2e/open-phases.spec.ts`, in a build that holds the
      worker in each phase of an open (`slowOpen`): the three phases shown
      in order, in the middle of the canvas and in the status bar, with
      their step, nothing before 300 ms and Cancel only from 2 s; the
      diagram drawn before the problem list is read, the counts
      "Checking…" until it comes; a fast open showing nothing; Cancel
      stopping the worker, the welcome shown within a phase's time, the
      status bar saying so, and the next open opening in the new core;
      Cancel while the page still fetches the file (held by the test)
      leaving the welcome when the bytes come; a case closed while another
      opens leaving the welcome, the other's later phases showing nothing;
      a file chosen while another opens showing its own three phases
      alone; and the same in Japanese. In Chromium, then that spec in Firefox and
      WebKit. Each was seen to fail with its part broken: the
      check after the last phase taken out (a Cancel during the layout
      opened the case), `cancel_open` run off the main thread (queued
      behind the open), restart not sending the calls on their way, Cancel
      held in a lane, the worker telling no phase; and in the browser,
      the problem list read before the first paint, Cancel doing nothing,
      the progress shown at once, Cancel offered at 1 s, the phase never
      moving on, a Japanese phase worded otherwise, Cancel left to the
      core alone, a phase making a progress for any open, and either
      filter of the phases (the open's number, the request) taken out; one Cancel
      replacing another's, and a held call that cannot be copied after a
      restart. A problem list that cannot be read has no browser test: the
      build has no way to fail a read.
      The open to its first paint, before (`daf36c9f`) and after, is the
      same within what the machines measure: the gain is the problem list,
      no longer made before the first paint. Natively (the bench on a
      Mac with 8 hardware threads, the open, the first diagram and its JSON, two
      runs each, alternated), 912 and 920 ms before, 912 and 907 after at
      2,000 nodes, and 2,332 and 2,349 before, 2,298 and 2,290 after at
      5,000: the 11 and 48 ms of the problem list. In the browser
      (`timing.spec.ts`, Chromium, the median of three, on a Windows PC
      while other agents built on it), 3,597 and 1,888 ms before,
      2,767 and 1,942 after at 2,000 nodes, and 6,067 and 5,152 before,
      8,274 and 5,632 after at 5,000: runs of one build differ by more
      than the change. What P7 changes is what the user sees meanwhile:
      the phase from 300 ms, and Cancel from 2 s.
- [x] **P8.** The rebase in the background, one proposal a slice (RS6).
      Checked by an edit with fifty open proposals within the edit's budget
      at the large case, and the rebase tests unchanged.
      Built in the review (`af-review`'s `Rebase`): a change of the case
      marks every open proposal but the one open as waiting and is
      answered; `rebaseNext` makes one again a call, after a slice of its
      own that copies the case and its view and one for each change since
      a case they were made against. The shells ask for it in the second
      lane while the history of the revision on screen says some wait
      (`History.rebasing`), dropped unsent once another revision is on
      screen; the core keeps what is made and starts again from the case
      as it is. A proposal built on another is taken in with its whole
      chain, so a chain is never judged on two cases; the review's
      revision moves once, when none waits, if any proposal's state
      moved, as it did inside the change. What needs a proposal made
      again makes it, and those it is built with, first, in the same call:
      Accept (refused as stale, AF-REVIEW-013, if that run says so),
      Accept of a chain, Make again, an open, an agent's review and a
      proposal built on another, an agent's on the case even while the
      user previews a proposal; Save Review and af-mcp's save make every
      one first, and the page then reads the review and the problem list
      again, as nothing else asks once none waits. Until made again a proposal is shown as last judged, on
      the case before the change that set it waiting while the session's
      history holds it (`Session::state_before_last`), with `checking`,
      one built on another naming what that one made as it last did, and
      a reason held only while it is stale; once the rebase has lasted 300 ms each says "checking
      against the case" in the Review tab, its detail "Checking against
      the case…", in English and Japanese, and its preview, Accept, Accept
      of a chain and Make again wait for it (Reject and Remove do not). The
      review is read again once none waits, and the recovery copy kept
      again, as one kept while they waited records them as not current
      (PP11). Accept and open next has the one it opens next made again
      first (`settleProposal`), and the review read then too (#1926). A core no shell asks (af-mcp
      on its own, the tests) makes them inside the change, as before. The
      review read compares each distinct case a proposal was made against
      with the case once (`CaseNow`), not about three times a proposal;
      what a proposal leaves is kept only for those built on it; and a
      slice borrows the case rather than copying it. The numbers below were
      measured before that last change and the review's own fixes.
      Measured by the native bench, the medians in ms, before and after,
      the cases reused:

      | | the large case, 50 proposals | 2,000 nodes, 50 proposals | 5,000 nodes, 50 proposals |
      |---|--:|--:|--:|
      | add, before / after | 408 / 1.4 | 5,440 / 25 | 18,966 / 121 |
      | text set | 385 / 0.93 | 5,303 / 13 | 16,900 / 69 |
      | undo | 408 / 0.21 | 6,437 / 3.5 | 17,753 / 26 |
      | redo | 428 / 0.20 | 5,457 / 2.8 | 17,047 / 26 |
      | an edit and the page's reads | 456 / 5.6 | 6,066 / 74 | 25,540 / 197 |
      | the review read | 43 / 0.76 | 681 / 9.1 | 4,342 / 41 |
      | the rebase after, every slice | – / 388 | – / 8,601 | – / 20,538 |
      | its longest slice | – / 12 | – / 253 | – / 568 |

      The rebase's total is the same work as before, now after the
      answer; at 2,000 nodes it was 5,838 ms in a run on a quieter
      machine. A slice at 5,000 nodes is about 310 ms a proposal: an edit
      made while one runs waits for it, as for any read already sent
      (RS5). Checked by `crates/af-api/tests/rebase_slices.rs`: after each
      of six changes (an accept, edits, an add, an undo and a redo) the
      slices make every proposal as the rebase inside the change does,
      with the same review revisions, also with changes made between
      slices; a chain is taken in together; Accept is refused as stale
      after its proposal is made again, and an accept of one waiting is
      made; Make again, an open, an agent's review and a proposal built
      on another make theirs first; and the report is written once all
      are made. The rebase's other tests (AU2 to AU4, PP7, PP11) are
      unchanged and pass. Browser tests (`ui/e2e/rebase.spec.ts`, a build
      whose every derived read holds the worker for 0.8 s): an edit is on
      screen before any proposal is made again, each saying it is being
      checked, the one chosen not previewed and its Accept unavailable; a
      newer edit takes over; once made, the proposal on the G3 edited is
      stale and the others current and previewed; with the page's clock
      held, a preview and an Accept asked before the proposal is made
      again are refused as stale for the one on G3, and the other is made
      current first, previewed and accepted; and Save Review while they
      are made again saves them made again (the browser's Save no longer
      refuses the review as changed when making them moves its revision,
      nor when it moved and the page has not yet read it); and the
      recovery copy kept while they wait is kept again, each current, once
      they are made. In Chromium, Firefox and WebKit, run twice. Each was
      seen to fail with its part broken: the slices off, the open's and
      Accept's run first left out, Save Review before its fix, and the
      copy not kept again. In the core tests, each proposal is shown as
      last judged after each of the six changes, and one built on another
      names what that one made while both wait; each was seen to fail with
      the case it was judged on not recorded, and with what the one built
      on leaves read on the case as it is.
- [x] **P9.** Not needed (23 December 2026): every budget is met to 5,000
      nodes, and the nightly run fails on one missed. The goal was: slices for any other background call P1 or P2 finds over
      50 ms at 10,000 nodes, and incremental work (RS12) where a budget is
      still missed. Only if needed; planned then.
- [x] **P10.** What is built folded into the architecture: the state
      table's lanes and the worker, the rules unchanged. It is in
      [how state is kept](../architecture/state.md), beside `ARCHITECTURE.md`.

### Hover, measured

Hover was drawn two frames after the pointer moved, at every size, on every
night to 22 December 2026: React leaves what a pointer's move sets to a task
after the frame. The canvas now draws it at once when what is under the pointer
changes (`ui/src/canvas/DiagramCanvas.tsx`). The median of three, on 23 December
2026 in Chromium, against the night of the 22nd:

| | Before | After |
|---|---|---|
| The large case | 2 frames, 30 ms | 1 frame, 14 ms |
| 2,000 nodes | 2 frames, 26 ms | 1 frame, 11 ms |
| 5,000 nodes | 2 frames, 29 ms | 1 frame, 16 ms |

## Out of scope

| Left out | Why |
|---|---|
| Starting the application (WebAssembly, fonts) | Not a function of the case's size |
| A core with threads of its own | Against the rule that the core is pure; the shells give the parallelism |
| Progress for an agent's call over MCP | MCP's progress notifications are optional; the agent's own client shows its waiting |
| Search | Its budget is in [its page](../architecture/find.md): 100 ms at 10,000 nodes |
| SVG export | Not built |

## Open questions

- **How large real cases are.** 10,000 nodes is an assumption. A user's
  largest real case would set the top size better.
- **Japanese text.** `oasc-ja`, with a third of the large case's nodes,
  opened slower in the latest report. Whether shaping is the cause is for P1.
  P1: not in the core. Natively `oasc-ja` opens in 6 ms and lays out in
  28, against 10 and 32 for the large case, and Japanese text adds 9 to
  24% to a first layout. What makes it slower in the browser is outside the
  core (loading the Japanese faces, perhaps), for P2 to find. P2: not
  slower now. In the browser `oasc-ja` opened in 82 ms against the large
  case's 109 (medians of three; 120 and 135 in a run under more load); the
  first open of each, with the page just started, was the slowest (197 and
  326 ms), which the median leaves out.
- **DATUM's `Tree` and `Table` at thousands of rows.** If they render every
  row, that is a gap for DATUM, raised there, not worked around here.
- **WebKit.** Tauri uses it on macOS and Linux; no measurement exists.
- **Cancel in the browser without stopping the worker** would need shared
  memory, which needs the page served with cross-origin isolation. Not
  proposed; noted in case another reason brings it.
- **The diagram as JSON at 10,000 nodes.** The spike found it most of an
  edit's cost; sending only what changed is option E's, if P1 shows it.
  P1: natively 29 ms at 10,000 nodes, 6% of an edit and its reads; P2
  measures it in the browser.
