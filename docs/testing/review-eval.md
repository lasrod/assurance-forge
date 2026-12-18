# The review-quality eval

Does Assurance Forge review as well on SCCG 0.12 as it did on 0.11, or
better? The eval answers that for the SCCG 0.12 work ([lane L9](../roadmap/sccg-0.12.md),
#1397). Claude Code reviews the same cases over af-mcp on two commits, and
the reviews are compared:

- the **baseline** is the parent of #1411's merge (SCCG 0.11);
- the **candidate** is 0.12.

It runs on the maintainer's machine, on their own Claude plan. There is no
API key, and Assurance Forge calls no provider (RA1). It never runs in CI;
only the tests of its pure parts do (the **Scripts** job,
`node --test "scripts/**/*.test.mjs"`).

This page describes the runner, the first of L9's five PRs. The seeded
cases and their answer keys, the scorer, the judging and the verdict follow
in the next four.

## Running it

```bash
node scripts/eval/review-eval.mjs all <out> --baseline <sha> --candidate <sha> \
  --model claude-sonnet-5-5 [--cases <path[#ID+ID],...>] [--runs 5] [--concurrency 2] \
  [--budget-usd 1] [--timeout-minutes 15] [--seed n] [--expect-sccg 0.11.0,0.12.0]
```

The stages can also run one at a time: `build`, then `run`, then `report`,
each with the same arguments. `all` runs the report only when the build and
the run succeeded.

- **`--dry-run`** runs every stage without a model. A scripted MCP client
  stands in for each session: it opens the case, reads the packet, marks the
  pass as having found nothing and saves. This checks the harness in about a
  minute, most of it the build. It does not check a review.
- **`--cases`** takes paths from the repository root. Each path may name its
  nodes by identifier after a `#`, such as
  `testdata/sacm/sacm_example_core_argument.sacm.xmi#cl_top+ar_1+ev_1`.
  Without a `#`, every node with a review profile is reviewed. A path named
  twice is one case with the nodes of both (`a.xmi#G1,a.xmi#G2`); named
  whole and by node, it is refused.
- **`--model`** must be a model's full id, as the stream-json `init` event
  gives it (`claude-sonnet-5-5` on 18 December 2026), never an alias such as
  `sonnet`. An alias can move to a newer model between two nights. Every
  stage of a real run needs it, the build and the report too, because each
  checks it against the manifest's pin.
- **`<out>` is outside any project.** Claude Code reads `CLAUDE.md` and
  `.claude/` from the folders above the one a session starts in. The run
  therefore refuses an `<out>` inside a git checkout, or below a `CLAUDE.md`,
  a `CLAUDE.local.md` or a `.claude/` folder other than the user's own.
  Otherwise the reviewers would read Assurance Forge's development
  instructions.
- **The manifest comes first.** On a new `<out>`, the first thing written
  is `manifest.json` with the arguments' pins and each case's hashes. Every
  stage then compares its arguments with those pins before it writes
  anything, and refuses a difference: another commit, case, node list,
  number of runs, model, limit, concurrency, seed, expected SCCG version or
  prompt, or a dry run on a real one. The build refuses a build that is
  not the one pinned. The run refuses `builds.json` when it is not the
  pinned build, a Claude Code version other than the pinned one, and a plan
  other than the pinned one. The run stage alone never starts an `<out>`;
  the build does. To change any of these, use a new `<out>`.
- **Fail closed.** A tool error (a JSON-RPC error, an answer with no
  result), a packet with no passes, a pass with no guidelines, and a review
  report or record missing a field that is counted stop the stage or are
  counted as failures. None is read with a default.
- **Written whole.** Every file is written to `<file>.tmp` and then renamed,
  so a kill never leaves a file cut short. A record that still does not
  read, or is not its unit's, is set aside as `record.json.damaged-<time>`
  and its unit is run again. The report counts it as missing.
- **Stopping and going on.** A unit whose `record.json` exists is not run
  again, so a run stopped part way goes on where it stopped.
  - A unit's `record.json` is written after each pass, so an interruption
    loses at most the pass under way. A unit folder is never deleted: a
    finished pass is kept as recorded, and an unfinished one is set aside.
    A unit the harness fails part way through keeps the passes it
    finished, and the others are recorded as `error`.
  - A pass's session is run again when it did not start, was stopped
    before its first event (both `not-started`), or ended in an error of
    claude's own (`no-result`, `error`: the plan's limit, the network).
    The earlier attempt is kept beside it as `pass-<id>.attempt-<time>`.
  - A pass the harness failed to check afterwards (`check-failed`: its
    client or the report reader failed) keeps its session. Only the check
    is repeated, on the saved review. The session is run again only when
    that review is gone.
  - A session stopped before its first event names no model or version,
    so it pins nothing.
  - Any other outcome is a result of the review and is kept: `incomplete`,
    `not-saved`, `timed-out`, `over-budget` and `over-turns`.
- **The exit code** is 0 only when the pins hold and every session
  completed; 1 otherwise or when a stage is refused, and 2 on a usage error.
- **The night.** Do not run it between 01:30 and 03:00, when the
  [nightly run](nightly.md) runs.

`<out>/builds/<sha>/src` is a git worktree of the repository. Remove it with
`git worktree remove --force <out>/builds/<sha>/src` once the eval is done.

## What it does

### build

Each commit gets a worktree of its own under `<out>/builds/<sha>/`, with its
SCCG submodule checked out, and af-mcp is built there into a target folder
of its own. One commit compared with itself is built once.

Each af-mcp is then asked for its `status`. The run stops unless:

- the baseline reports `sccg_version` 0.11.0;
- the candidate reports 0.12.0.

When the two commits are the same (the self-comparison), both must report
0.11.0. `--expect-sccg` overrides the versions expected.

The first build that passes pins each commit's build in the manifest: its
submodule commit, the versions it reports, the hashes of af-mcp and of
`pass-reviewer.md`, and the session's tools. A build run again must match
those pins before `builds.json` is written.

### run

**The cases, frozen.** On a new `<out>`, each case's folder is hashed
(file by file, with their paths, leaving out `.git` and every saved
review), the hashes are pinned in the manifest, and the folder is then
copied once into `<out>/cases/`. Every pass copies its case from there,
and the check that a session left the case unchanged compares against it.
Every later stage checks both the checkout and the copy against the pinned
hash, and refuses either one changed: a branch switch or an edit in the
checkout since the run began, even after a plan that failed, is never used.

**The plan.** A scripted client of each commit opens the case and lists
every node of its tree. `argument_tree` lists at most six levels below its
start, so the client asks again from each row at the deepest level. On
OASC, a single call at the default depth gave 15 of its 88 rows. The run
logs the rows and the nodes planned for each case. It reads each node's passes from that commit's packet
(`review_packet` with `passes_only`). A unit is one node's review on one
commit in one run.

- A node is skipped only when its packet is refused as one there is none
  of: `AF-REVIEW-021` (no SCCG profile: a neutral node, a choice, an away
  element, a module or contract reference) or `AF-REVIEW-040` (an ACP's
  description). Any other refusal stops the run.
- A packet with no passes, a pass with no guidelines, or a pass without an
  id beside others stops the plan; it is never planned as one pass.
- The run refuses to start when the two commits plan different nodes, SACM
  ids, passes or guidelines of a case.
- The plan is pinned in the manifest before the first session, and a run
  going on must plan the same, unit for unit.

**One session per pass.** Each pass of a unit is one `claude -p` session,
run as the review skill runs its pass reviewers: one after another, never
two of one node at once.

- The session is that commit's own pass reviewer:
  `distribution/claude-code/agents/pass-reviewer.md`, given as
  `--agents <file> --agent pass-reviewer`. Its prompt is the agent's body.
  Its tools are the agent's tools, plus `open_case` and `save_review`.
- The prompt says which case to open, gives the node's identifier, its
  SACM id and the pass (all that the skill gives a reviewer), and asks for
  `save_review` at the end.
- Each pass reviews its own scratch copy of the case's folder, so the
  files the case cites beside it and the cases it links can be read. The
  copy leaves out every saved review (`*.review.json`), so each review
  starts with none. A folder over 64 MB is refused. The pass saves its own
  review beside its copy. The review read afterwards is the one af-mcp's
  `open_case` names for the case, never another case's.
- A unit that fails in the harness itself is recorded with an `error`
  outcome, and the other units go on. When the run ends early, every
  session still running is killed with its children, af-mcp included. The skill's reviewers do not see each other's findings
  either: a packet leaves out what the review under way has filed (MF17).

**The protections.** These are the nightly agent run's:

- af-mcp is allowed only the pass's own scratch folder (`--allow`);
- `ASSURANCE_FORGE_INSTANCES` is an empty folder, so a desktop
  application the maintainer has open is never found;
- `--strict-mcp-config`, `--tools ""` (no built-in tool),
  `--disable-slash-commands`, `--setting-sources project` and
  `--no-session-persistence`;
- `--max-budget-usd` per session, and a time limit after which the
  session is killed with its children;
- `DISABLE_AUTOUPDATER=1`, so Claude Code stays the same version for the
  whole run;
- **the Claude plan only, never the API.** Every variable that would bill
  the API is removed from the environment of each session, af-mcp and the
  scripted clients: `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, any other
  `ANTHROPIC_*`, and `CLAUDE_CODE_USE_BEDROCK`, `_VERTEX` and `_FOUNDRY`.
  The manifest's `environmentRemoved` lists the names removed, never their
  values. No option lets them through. The shared spawn code does this, so
  the nightly's agent run gets the same protection, and the judges (L9's
  fourth PR) will too.

**The order.** The units of each commit are shuffled, and the two commits
then alternate, so drift in the model over a night falls on both alike. The
seed is in the manifest. `--concurrency` units run at once: 2 by default,
4 at most.

**The pins.** The run refuses to compare when:

- either commit reports another SCCG version;
- `claude --version` differs before and after the run;
- a session's model, from its stream-json `init` event, is not the one
  asked for (the run stops at the first one);
- the sessions ran on several Claude Code versions;
- a session's `apiKeySource`, from its `init` event, is not `none`. Removing
  the variables does not stop a `claude` logged in to a Console or API
  account from billing per token, so the account is checked, not only
  claimed. A session that reports another source is killed at its `init`
  event, before its first turn, and the run stops. The manifest's `billing`
  line is written only after the check passes, from what the sessions
  reported. The pilot's sessions all reported `none`. The nightly's agent
  run records it too (`billingSource`), and fails on any other value.

The run also fails when a planned unit ends with no record, for example
when even its failure could not be written.

The result's `modelUsage` also lists the small model Claude Code uses for
its own background work (`claude-haiku-5-5`). The review is the main
model's, and only that one is pinned.

### report

`report.md` and `report.json` give, per commit:

- the sessions' outcomes;
- the time, turns and notional cost per pass;
- the findings and the guidelines they cite;
- the passes marked as having found nothing;
- every pass on a row of its own.

Scores against the answer keys come with the scorer (L9's third PR). The
report reads only the units the manifest plans. It refuses to compare when
a pin fails, the run stage has not finished, or a planned unit has no
record or a damaged one, and it counts the sessions that did not complete.

## What it writes

| Path | What |
|---|---|
| `builds.json`, `builds/<sha>/` | Each commit's worktree, target folder, af-mcp and its hash, its submodule commit, and the SCCG and Assurance Forge versions it reports |
| `manifest.json` | The pins (see below), the plan and the order, written first and then by each stage |
| `cases/<case>-<hash>/` | Each case's folder, frozen |
| `prompt-template.txt` | The prompt template, as hashed in the manifest |
| `runs/<case>-<hash>/<node>-<hash>/<side>/run<k>/record.json` | One unit, its folders named by the case path and node identifier made safe, with the first 8 digits of each name's SHA-256 so that two names never share one. For each pass: its outcome, seconds, turns, notional cost, model, Claude Code version, tools called, refusals, whether the case changed, and the findings and marks it saved, read by the report reader |
| `runs/…/pass-<id>/` | That pass's `transcript.jsonl` (stream-json), `claude-stderr.log`, `mcp.json`, `agents.json`, `prompt.txt`, and the scratch case with its saved review under `case/` |
| `report.md`, `report.json` | The report |

**`manifest.json` pins** (`pins` holds those the arguments give, compared
by every stage):

- both commits, with their submodule commits as recorded and as checked out;
- the SCCG and Assurance Forge versions each af-mcp reported, and its hash;
- the hash and tool list of each commit's `pass-reviewer.md`;
- the model asked for and the models seen;
- the billing observed (`billing`, and `billingSourcesSeen`: each session's `apiKeySource` as a known label);
- `claude --version` before and after the run;
- the hash of the prompt template and of each case (the answer keys
  come with the seeded cases);
- the date, the seed, the concurrency, the number of runs, and the budget
  and time limit per session;
- the plan: each commit's nodes, passes and guidelines, and the units in
  their order.

## The report reader

`scripts/eval/normalize.mjs` reads both shapes of the saved review report
into one:

- **pass marks**, before SCCG 0.12's review_result: a finding cites a list
  of guidelines, and a pass that found nothing has a mark;
- **per guideline**, once L6 lands: one guideline per finding (D1), and an
  assessment for each guideline of a pass (D3). This reader is written
  from SCCG 0.12.0's review_result and is provisional until L6c fixes the
  report's shape. L6 corrects it in `READERS` alone.

Both readers fail closed: a report without its `findings` or `marks` list,
a finding without its id, node, pass, guidelines, problem or state, and an
assessment code the reader does not know are refused, and the pass is
recorded `check-failed`.

Each finding comes out with `guidelines` (always a list) and `guideline`
(its one guideline, or null when it cites several, as a finding saved
before 0.12 may; D2). A finding its reviewer withdrew (state `withdrawn`,
report version 11 on) is not counted as a finding and covers no pass.

## The pilot, 18 December 2026

The pilot ran one small case, `testdata/sacm/sacm_example_core_argument.sacm.xmi`,
on three nodes:

- `cl_top`, a goal with four passes;
- `ar_1`, a strategy with one pass;
- `ev_1`, a solution with one pass.

Both sides were origin/main at `bd89d85c` (SCCG 0.11.0), since #1411 had
not merged. Each node was reviewed once, two sessions at once, with
`claude-sonnet-5-5` on Claude Code 2.1.322. All 12 sessions completed, with
no refusals and no case changed. The figures below are from the runner as
merged. An earlier run of the same pilot, before the review fixes, gave
13.0 s, 5.8 turns and 0.062 USD per pass.

| Node, pass | Seconds (baseline, candidate) | Turns (baseline, candidate) | Notional USD (baseline, candidate) | Findings, by guidelines cited (baseline; candidate) |
|---|---|---|---|---|
| `cl_top` wording | 10.5, 11.1 | 5, 5 | 0.045, 0.047 | CL.5; CL.5 |
| `cl_top` structure | 10.5, 9.0 | 5, 5 | 0.046, 0.045 | nothing found; nothing found |
| `cl_top` sufficiency | 15.0, 14.1 | 6, 6 | 0.060, 0.058 | SU.1, SU.2; SU.1, SU.2+RD.3 |
| `cl_top` reasoning | 13.2, 13.1 | 5, 5 | 0.049, 0.051 | LF.5; LF.5 |
| `ar_1` (one pass) | 14.4, 12.5 | 6, 5 | 0.051, 0.046 | AR.2, SU.2; AR.2+SU.1 |
| `ev_1` (one pass) | 18.3, 16.0 | 9, 7 | 0.075, 0.067 | EV.7+EV.8, EV.4, EV.5+EV.6, EV.2; EV.4+EV.7+EV.8, EV.5+EV.6 |

**Per pass:** 13.1 s on average (median 13.2), 5.8 turns, and 0.053 USD
notional. All 12 sessions together came to 0.64 USD notional and 84 s of
wall time.

**The notional cost** is Claude Code's `total_cost_usd`, what the tokens
would cost at API prices. On the maintainer's plan the sessions count
against the plan's limits instead.

**Run-to-run variation** shows even here. Both sides were the same commit,
yet the baseline filed 10 findings and the candidate 7. `ev_1` got four
findings in one review and two in the other, with the guidelines grouped
differently. `cl_top`'s structure pass found nothing in both reviews here,
but AR.6 in both reviews of the earlier run. That noise is why the design
compares many runs with statistics, and first compares the baseline with
itself.

**The full eval, projected.** About 4,000 sessions at these figures would
come to 210 to 250 USD notional. Two at once, they would take about 7 hours
of wall time, so they fit in one or two nights. T1's small seeded nodes may
run shorter than this, and T3's real cases longer.

## The files

- `scripts/eval/review-eval.mjs`: the stages.
- `scripts/eval/eval-lib.mjs`: the arguments, the pins, the order and the
  pass reviewer's definition.
- `scripts/eval/normalize.mjs`: the report reader.
- `scripts/lib/claude-session.mjs`: starting Claude Code with Windows
  quoting, reading its stream-json, and the scripted MCP client. It is
  shared with the nightly's [agent run](nightly.md#the-real-agent-run).
- `scripts/**/*.test.mjs`: their tests. `scripts/eval/af-mcp.test.mjs`
  needs a real af-mcp and is skipped without one: run it with
  `AF_MCP=<target>/debug/af-mcp` set.
