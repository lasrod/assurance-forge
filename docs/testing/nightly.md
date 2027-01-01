# The nightly run

CI checks `main` after its merges, with the browser tests in three browsers. The
nightly run adds what CI leaves out, on GitHub's own runners, and opens an
issue when something fails. Two checks need the maintainer's machine, and
are run there by hand before a release.

| Check | Where | When |
|---|---|---|
| [ZAP's baseline](#the-zap-baseline) of the web build | GitHub, [`nightly.yml`](https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/nightly.yml) | each night at about 03:17 in Japan |
| `verify`'s captures, timings and layout gallery, with the generated cases | GitHub, the same workflow | each night |
| [The samples made by hand](#the-samples-made-by-hand), each command as its gesture | GitHub, the same workflow | each night |
| The [Release workflow](../architecture/distribution.md)'s dry run: every package built and checked as a release's, with nothing published | GitHub, `release.yml`, an hour before; the nightly run waits for it and reports it | each night |
| The timings checked against [the budgets](#the-budget-row) | the maintainer's machine, `run.ps1 -BeforeRelease` | before a release |
| [A real agent's review](#the-real-agent-run) | the maintainer's machine, the same run | before a release |

Decided by the user:

- On 23 December 2026, the nightly run moved from a scheduled task on the
  maintainer's machine to GitHub, as each night there used the maintainer's
  Claude usage and repeated what CI had run. The task stays off.
- On 3 December 2026: never a self-hosted GitHub runner, as the repository is
  public and any pull request could run its code there; and no API key
  anywhere in the repository or CI, so the real agent stays on the
  maintainer's machine, on the maintainer's own Claude usage.

## On GitHub

The workflow has three jobs that check, one that waits for the release's dry
run, and one that reports. On a failure it opens an
issue labelled `nightly`, or comments on the one open; the first green run
after a failure says so there. It never closes an issue: close it once the
cause is understood.

The run's page shows ZAP's report and the timings beside their budgets, and
keeps two artifacts for 14 days: `zap` (`zap.html`) and `verify`
(`index.html` with the screenshots, `report.md`, the gallery, and traces of
what failed), and `gestures` (the traces and saved files) when a sample made
by hand failed. The timings are **for information**: a shared runner is another
machine each night, so a figure over its budget does not fail the run. One
not measured does.

Start it by hand with `gh workflow run nightly.yml`. A pull request that
changes the workflow or ZAP's rules runs it too, and opens no issue.

### The samples made by hand

`ui/e2e/rebuild.spec.ts` with `AF_E2E_REBUILD=all`, in Chromium: each sample
made from an empty case by the gestures a user makes, saved, and compared by
meaning with the case the core's commands make
([the rebuild plan](../roadmap/rebuild-testing.md), step 2). CI makes one
small sample on each pull request. A failure names the command, and the
gesture that did not do what it does; one sample by itself:

```bash
cargo build -p af-rebuild --example gestures   # AF_GESTURES_BIN when the target is elsewhere
pnpm --dir ui build:e2e
cd ui && AF_E2E_REBUILD=modular.sacm.xmi npx playwright test rebuild --project=chromium
```

The same job first changes each element of every sample and changes it back
(step 3 of the plan), with the largest sample CI leaves out:

```bash
cargo test --release -p af-rebuild --test changes
```

## On the maintainer's machine

Before a release, in about half an hour and about 0.35 USD of Claude usage:

```powershell
powershell -File scripts\nightly\run.ps1 -BeforeRelease -NoIssue
```

Without `-BeforeRelease` the script runs everything, CI's checks and the
browser tests among them, in three to four hours. The rest of this page
describes that full run; `-BeforeRelease` leaves out fmt, clippy, test,
wasm32, deny and the browser tests. A step it cannot run, as the agent's
review without Claude Code, fails: nothing else runs it.

`scripts/nightly/run.ps1` runs these, in this order. Each step has a time limit; a step
that fails does not stop the steps that do not need it.

| Step | What | Limit |
|---|---|--:|
| checkout | Its own checkout, `C:\development\af-nightly`, reset to `origin/main` (cloned the first time), cleaned but for `ui/node_modules`, the SCCG submodule updated. Never the working checkout: one the script did not clone is refused, as `.git\af-nightly` is not in it | 15 min |
| ui-install | `pnpm --dir ui install --frozen-lockfile`, DATUM from npm among the rest, and Playwright's three browsers | 30 min |
| fmt, clippy | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` | 10, 60 min |
| test | `cargo test --workspace`, af-mcp's stdio tests among them | 90 min |
| wasm32 | The pure crates built for `wasm32-unknown-unknown`, as `cargo xtask check core` builds them | 30 min |
| deny | `cargo deny check`, when cargo-deny is installed | 15 min |
| verify | `pnpm --dir ui verify`: the WebAssembly core built again, `pnpm check`, the browser tests in Chromium, Firefox and WebKit, the generated cases of 2,000 and 5,000 nodes, the captures with the browser's timings, and the layout gallery. Each of its checks is a row of the summary. The e2e steps are not run a second time on their own | 150 min |
| budgets | The browser's timings beside the responsiveness budgets (below), from verify's report | 2 min |
| af-mcp, agent | af-mcp built, then a real agent's review (below) | 15, 25 min |

The whole run stops starting steps after 220 minutes, and no step runs past
that; a step not run for want of time fails, as the night did not check it.
A scheduled task stops the run at 4 hours.

So that the machine stays usable if the maintainer is up, the run is at
**BelowNormal** priority (its children inherit it), with
`CARGO_BUILD_JOBS=4`, `--test-threads=4` and two Playwright workers.
As it has no retries and shares the machine, the browser tests wait longer
than Playwright's 5 seconds for an expectation and 30 for a test: 15 and
60 (`AF_E2E_EXPECT_TIMEOUT`, `AF_E2E_TEST_TIMEOUT`). CI sets them too, to
20 and 120, as its runner's browser at times stops answering for ten
seconds or more (#1377); Firefox waits 20 for an expectation in any run
(#1202, #1248). A wait that a test
sets itself is lengthened as the expectations' is, three times here, and a
test's own time as much, so it still outlasts its waits: they are written
`wait(…)` and `testTime(…)` (`ui/e2e/waits.ts`), or `exactly(…)` for a
bound the test asserts (an edit answered at once), the lint flags one
written bare, and unset, as on a developer's machine, each is the time
written (#1207). Each of
the first three nights had Firefox take over 5 seconds to open a sample
in a test or two, a different one each night, while the machine was
otherwise busy (#1183). It
builds into its own `CARGO_TARGET_DIR` (`C:\development\af-nightly-target`),
so it never locks or invalidates the working checkout's build, nor the
af-mcp that a Claude session has registered. Playwright's servers use their
own ports (4194, 4195; the browser tests' server with the hosting's headers
4207), set by `AF_E2E_PORT`,
`AF_CAPTURE_PORT` and `AF_E2E_WORKERS`, so a preview left on 4174 by another
checkout cannot stop the run. It needs more than 20 GB free: a full disk once
truncated the WebAssembly build without an error.

When a browser test times out, check which row the failure snapshot shows
as selected. A worker can answer after the test has moved to another row.
For example, the Repair focus test in `ui/e2e/dialog-focus.spec.ts` selects
`AF-GSN-004` directly and waits for the context repair before
checking focus. A longer timeout cannot bring back the previous row's action.

When testing a held key, count the time between repeats in the page.
The canvas treats 600 ms without a repeat as a lost key release. On a
busy machine a round trip to the test runner can take that long.
`ui/e2e/canvas-keyboard.spec.ts` advances the browser clock between
presses and checks the selection at each one.

Each night runs the steps of the commit it tests: when the reset changed
`run.ps1`, the checkout's new copy runs the rest.

### The budget row

`node ui/scripts/budgets.mjs <the run's verify folder>` sets each of
verify's timings beside its budget from
[the responsiveness plan](../roadmap/responsiveness.md#budgets) (RS1),
and writes `budgets.md` beside `summary.md`. The row fails on a
**regression only**, the user's decision on 4 December 2026:

- a figure within its budget goes over by more than the **allowance**: one
  frame for hover and selection, 10% of the budget for a time (opening,
  the menus, an edit and the reads after it, Save, and panning's and
  zooming's paint intervals and worst frames), the user's decision the
  same day;
- a known over gets worse than its baseline figure by more than the
  margin, 50%;
- a case was not measured: its test failed, ran out of time or did not run
  (each case is written as not measured before the timings start, and only
  its own finished test replaces that).

The known overs are in `ui/scripts/budgets-baseline.json`. None is left of the
eighteen of 4 December 2026
([responsiveness, P2](../roadmap/responsiveness.md#measured-in-the-browser-p2)),
so any budget missed is a regression. A figure recorded there is the highest
median any of its day's runs had, all on this machine in use. The report
still shows every over, each known one marked known with its baseline
figure. The margin is 50% because re-runs of the same commit came 10 to
45% apart, and up to 80% under heavier use: on a baseline already the
day's worst, a known over fails only on a step beyond that noise, such as
half again its time. The row is skipped when verify wrote no report.

A known over within its budget on a night is named among the "known overs
within tonight", and does not fail the row. When a fix (P3 to P9) brought
it there, the fix's change removes its entry, so the baseline only
shrinks, by hand and reviewed; a quiet night alone is no reason to, as the
baseline's figures are a loaded day's worst.
It does not ratchet itself: the nightly run's checkout is not where the
baseline is kept, and a figure at the edge of its budget would move in and
out of the file from one night to the next. `node ui/scripts/budgets.mjs
<verify folder> --record` writes a new baseline from a report's overs, for
a deliberate new start only.

The timings are noisy on a machine in use, so each is the **median of three
runs**, as the plan decides: one slow run does not fail a budget. The
plan's numbers are the budgets as written: a figure over one by no more
than the allowance is shown as "over, within the allowance", and does not
fail the row. Where a budget is "worst" (an edit's worst,
the problem list current after an edit), it is the slowest step's median,
not the slowest single run. The long task on the main thread is reported,
not checked, until the core is off it (P5).

The generated cases are made by the native bench (`--runs 0 --variants
plain`) into `C:\development\af-nightly-target\responsiveness-cases`,
outside the checkout, and reused while the generator is unchanged: the
first night spends five to ten minutes making them.

### The real-agent run

`scripts/nightly/agent-run.mjs` copies `testdata/sacm/prechecks.sacm.xmi`
into a folder of the run's own and starts Claude Code headless:

```text
claude -p <the prompt> --model sonnet --mcp-config <the run's mcp.json> --strict-mcp-config
       --allowedTools mcp__assurance-forge --tools "" --setting-sources project
       --disable-slash-commands --no-session-persistence --max-budget-usd 2
       --output-format stream-json --verbose
```

The MCP configuration starts the freshly built af-mcp with `--allow` that
folder alone, and an empty folder for `ASSURANCE_FORGE_INSTANCES`, so a
desktop application the maintainer has open is never found. The agent has
no built-in tool and none of the maintainer's own MCP servers or settings.
It is asked to open the case, review node G3 against SCCG through its review
packet, assess every guideline of each pass, and save the
review. Nothing it starts outlives it.

It passes when, checked by a scripted MCP client of the run's own, not by
what the agent says:

- claude exits 0, within 15 minutes and 40 turns (`num_turns` of its result),
  and its result is not an error;
- the review report beside the scratch case exists and reads. An unknown
  assessment code, a repeated assessment of a guideline on one node or an
  incomplete `cannot_judge` fails the check. Open findings count in the
  pass that now contains the cited guideline;
- each pass of G3's packet names at least one guideline. Every guideline
  needs an open finding, an assessment (including `cannot_judge`), or
  coverage by the pass's nothing-found mark (#1397, L6c);
- the case file is unchanged;
- no refusal came back but `AF-MCP-006` (a state read again) and the
  review's own (`AF-REVIEW-*`), which tell the agent what to correct: those
  are listed, not failed.

The transcript (`agent/transcript.jsonl`), the MCP configuration, the prompt,
the review saved and `result.json` (turns, time, cost, tools called,
refusals) stay in the report. **Cost**: one node of one case, capped at
2 USD by `--max-budget-usd`, on the maintainer's Claude subscription; a
review of one node with proposals cost 0.61 USD in milestone 5's trial. The
model is `sonnet` (`-AgentModel` changes it).

### The ZAP baseline

On GitHub alone, the production build is served by `vite preview` on `127.0.0.1:4196` with
the headers the hosting sends (`AF_PREVIEW_HEADERS=1`, from
`deploy/web/_headers`: SD16, [web hosting](../security/web-hosting.md)),
and ZAP's baseline (`ghcr.io/zaproxy/zaproxy`, one version by its digest, `zap-baseline.py`)
runs in Docker against it, reaching it as `af-nightly.localhost`, a
name Vite's preview lets in. Its passive scan reports headers and content
findings. Over plain HTTP the browser ignores HSTS, which only the
deployment's own scan can show (SR15). The header rules those headers
answer (a missing CSP, anti-clickjacking header, `nosniff`, permissions
policy, or COOP, COEP or CORP, #1203) are FAIL rules
(`scripts/nightly/zap-rules.tsv`, passed as `-c`), so a header the file
loses fails the run. ZAP is told to make no
requests of its own (`-silent`), as its add-on update at the start has no
time limit and hung two nights (#1473): its rules are the image's. The scan takes under a minute and is stopped after 10.
ZAP's other warnings are reported as
**warned** and do not fail the run; a FAIL rule, or a scan that could not
run, does.

The maintainer's machine does not scan: GitHub's run does it each night.

## Where the reports go

`C:\development\af-nightly-reports\<date>-<time>-<sha>\`, outside every
checkout, the last 14 runs kept:

| | |
|---|---|
| `summary.md`, `summary.json` | Each step, its result (passed, failed, warned, skipped), time and detail, and the last lines of each failure's log |
| `nightly.log` | What the run did, step by step |
| `logs/` | Each step's output |
| `verify/` | `pnpm verify`'s report, `report.md` and `index.html` with the screenshots |
| `budgets.md` | The browser's timings beside the responsiveness budgets: each within, over newly, a known over or worse than its baseline |
| `agent/` | The agent's transcript, its result and the review it saved |

`last-result.json` beside the runs says how the last one ended.

## When it fails

The run opens an issue labelled `nightly` (the label is made if absent),
titled "Nightly run failed on <date> (<sha>)", or comments on the `nightly`
issue already open. The text is each step's name, result and time,
and nothing of its output, which may hold folders of the machine. After a failure, the first green run
comments that it passed. The run never closes an issue: close it once the
cause is understood.

To read a failure: open the issue for which step failed, then that run's
`summary.md` on the machine, and the step's log in `logs/`. A browser test's
trace is under `verify/traces/` (`pnpm exec playwright show-trace`). For the
agent, `agent/result.json` says which check failed and `agent/transcript.jsonl`
what it did.

## Running it

```powershell
# What it would do, and whether everything it needs is here. Builds nothing.
powershell -File scripts\nightly\run.ps1 -DryRun

# A run now, by hand (hours). -Ref tests another branch of origin, which
# posts nothing when its copy of the script is another one;
# -Skip leaves steps out; -NoIssue keeps it off GitHub.
powershell -File scripts\nightly\run.ps1 -Ref main -Skip deny -NoIssue

# A scheduled task, daily at 02:00. Off since the run moved to GitHub.
powershell -File scripts\nightly\register.ps1
powershell -File scripts\nightly\register.ps1 -At 03:30
powershell -File scripts\nightly\register.ps1 -Unregister

# A task registered under another name (register.ps1 -TaskName):
# the dry run is told the same name.
powershell -File scripts\nightly\run.ps1 -DryRun -TaskName 'AF nightly'

# Whether it is registered, when it ran last and how that ended (0 passed, 1 failed).
Get-ScheduledTask -TaskName 'Assurance Forge nightly'
Get-ScheduledTaskInfo -TaskName 'Assurance Forge nightly'
```

**Nothing runs here each night unless the maintainer registers the task**,
from their own session: no script and no agent registers it for them. The
runs of 4, 8 and 11 December 2026 were all started by hand, as the task had
never been registered (#1183). `-DryRun` says whether it is in its plan's
`Schedule` line, read only: the task by `-TaskName` (register.ps1's name
unless given), or else one that starts `scripts\nightly\run.ps1` under
another name, when it runs next and how its last run ended; or "not
registered … nothing runs each night". The task runs Windows PowerShell 5.1 by
its own path, so `register.ps1` may be run from PowerShell 7 too.

The task runs as the maintainer, **only while they are logged on**; a locked
session counts, and Playwright runs headless then. It does not start on
battery power, Task Scheduler's default, kept: a laptop left unplugged
misses the night. Running whether logged on
or not would need the password stored with the task, or an S4U logon, which
cannot read the Windows credential store that `gh` signs in from. It wakes
the computer where the power plan allows wake timers, does not start while a
run is still going, and does not make up a start missed while the computer
was off (`-CatchUp` does). The desktop application is not driven: it needs
an unlocked session, and CI builds it and opens a sample on Windows.

It needs: git, Rust with the `wasm32-unknown-unknown` target, wasm-pack,
Node and pnpm, `gh` signed in, Claude Code signed in, and, for its optional step, cargo-deny. `-DryRun`
checks each.
