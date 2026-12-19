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

This page describes the runner, the first of L9's five PRs, the
seeded cases with their answer keys, the second
([below](#the-seeded-cases-and-their-keys)), and the scorer with its
verdict, the third ([below](#the-score-and-the-verdict)). The judging and
the baseline run follow in the last two.

## Running it

```bash
node scripts/eval/review-eval.mjs all <out> --baseline <sha> --candidate <sha> \
  --model claude-sonnet-5-5 [--cases <path[#ID+ID],...>] [--runs 5] [--concurrency 2] \
  [--budget-usd 1] [--timeout-minutes 15] [--seed n] [--expect-sccg 0.11.0,0.12.x]
```

The stages can also run one at a time: `build`, then `run`, then `report`,
each with the same arguments. `all` runs the report only when the build and
the run succeeded.

Before the report scores a run with findings on a seeded case, the judges
rule on them ([below](#the-judging)):

```bash
node scripts/eval/judge-findings.mjs <out> --model claude-opus-5-5 [--concurrency 2] [--estimate]
node scripts/eval/review-eval.mjs report <out> --baseline <sha> --candidate <sha> ...
```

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
  - A pass whose saved review neither files a finding nor marks nothing
    found for it (`incomplete`: the reviewer slipped, as when it called a
    tool by a name it does not have) gave no result to compare, and is run
    again the same way. A pass still incomplete then fails the run and the
    report with its outcome, as any pass that did not complete does; it is
    never read as having found nothing (#1428).
  - A pass left that way whose reviewer's final answer gives a guideline
    of the pass as its id followed by the code, on a line that names a
    package the pass's packet sent partial, or required and not
    implemented
    (`CL.5: cannot_judge, DIRECT_CONTEXT partial`, or a table row; the
    code anywhere else is not read, and the packet is read again to check
    the package) is recorded `cannot-judge`: a result, not a slip. Under SCCG 0.12 the pass reviewer leaves a pass
    unmarked when a guideline could not be judged on the data supplied,
    since Assurance Forge does not yet record that assessment (#1397,
    L6a). It is kept, never run again, and does not block the verdict. It
    counts as a pass not closed in M5, its guidelines are kept in the
    pass's `cannotJudge`, and the report lists it ("Passes left open, a
    guideline not judged", and its row).
  - Each run going on runs each such pass once more; a pass that fails
    again waits for the next run going on, which someone starts by hand.
  - A pass run again keeps the attempts set aside before it in its entry
    (`earlier`: each one's outcome, seconds, turns and cost), so a retry
    never hides a slip. The report counts them per side ("Attempts run
    again"). M5 counts each incomplete attempt as a pass not closed, and
    M7 adds its time, turns and cost to the pass that replaced it.
  - A session stopped before its first event names no model or version,
    so it pins nothing.
  - Any other outcome is a result of the review and is kept: `not-saved`,
    `timed-out`, `over-budget` and `over-turns`.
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
- the candidate reports a 0.12 release, 0.12.0 or a later patch such as
  0.12.2 (`0.12.x`).

When the two commits are the same (the self-comparison), both must report
0.11.0. `--expect-sccg` overrides the versions expected; a version ending
in `.x` takes any release of that minor version.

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
  ids or passes of a case. A pass's guidelines may differ only as the two
  catalogues do: the run reads each build's
  `external/safety-case-core-guidelines/dist/sccg.full.json` (refusing one
  that is missing or names another version than its af-mcp reports) and,
  for each pass of the profile each node is reviewed under, what the
  candidate's added and removed. That profile is the one the node's packet
  names, as af-mcp reports it, never one inferred from the node's kind: a
  counter goal is a goal reviewed under `challenge_review`, not
  `claim_review`. Both sides must review a node under the same profile.
  The candidate's pass must review the baseline's guidelines less
  those removed, plus each added one once; any other difference is
  refused, and a node under a profile neither catalogue has may not
  differ at all. Where the catalogues changed nothing in a pass, its
  guidelines must be the same in the same order; where they changed it,
  they are compared as a set; a pass that reviews a guideline twice is
  refused on either side. An added guideline the baseline reviews already is no
  difference: Forge 0.4 reviews SU.1 on a Context, an Assumption and a
  Justification itself on SCCG 0.11 (#1040), and 0.12 lists it there, so
  across 0.11.0 and 0.12.0 the plans differ by EV.10 and SU.7 alone. The
  second dry run of this change found that. Nothing is written down per release, so 0.12.1, or any
  later one, is compared by the same rule. With one release on both sides
  (the self-comparison) nothing may differ.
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

The report reads only the units the manifest plans. It refuses to compare when
a pin fails, the run stage has not finished, or a planned unit has no
record or a damaged one, and it counts the sessions that did not complete.

The report stage is also the scorer: it scores the findings against the
answer keys, writes `score.json` and puts the verdict in `report.md`
([below](#the-score-and-the-verdict)). A run with no keyed case has no
verdict, and says so.

## What it writes

| Path | What |
|---|---|
| `builds.json`, `builds/<sha>/` | Each commit's worktree, target folder, af-mcp and its hash, its submodule commit, and the SCCG and Assurance Forge versions it reports |
| `manifest.json` | The pins (see below), the plan and the order, written first and then by each stage |
| `cases/<case>-<hash>/` | Each case's folder, frozen |
| `prompt-template.txt` | The prompt template, as hashed in the manifest |
| `runs/<case>-<hash>/<node>-<hash>/<side>/run<k>/record.json` | One unit, its folders named by the case path and node identifier made safe, with the first 8 digits of each name's SHA-256 so that two names never share one. For each pass: its outcome, seconds, turns, notional cost, model, Claude Code version, tools called, refusals, whether the case changed, and the findings and marks it saved, read by the report reader |
| `runs/…/pass-<id>/` | That pass's `transcript.jsonl` (stream-json), `claude-stderr.log`, `mcp.json`, `agents.json`, `prompt.txt`, and the scratch case with its saved review under `case/` |
| `report.md`, `report.json` | The report, with the verdict section |
| `score.json` | The score: each measure, the verdict, each defect's runs, the clean nodes, each judged finding with each judge's answer (`judged`), the judges' agreement (`judging`), and the findings of cases with no key (`unjudged`). Removed when a later report refuses to score |
| `judging/manifest.json` | The judges' pins, written before their first session: the model, the SHA-256 of their system prompt and of the kept catalogue it holds |
| `judging/findings/<item>.judge<k>.json` | One judge's ruling on one finding (judge 3 only on a split): the SHA-256 of its prompt, the system prompt and the catalogue, the model, the billing, the time and cost, and its answer |
| `judging/spot-check.html`, `spot-check.json` | The maintainer's spot-check pack, written by the report, and which side and run each of its items is |

**`manifest.json` pins** (`pins` holds those the arguments give, compared
by every stage):

- both commits, with their submodule commits as recorded and as checked out;
- the SCCG and Assurance Forge versions each af-mcp reported, and its hash;
- the hash and tool list of each commit's `pass-reviewer.md`;
- the model asked for and the models seen;
- the billing observed (`billing`, and `billingSourcesSeen`: each session's `apiKeySource` as a known label);
- `claude --version` before and after the run;
- the hash of the prompt template and of each case, and of the answer key
  of each case that has one (`keys`);
- the date, the seed, the concurrency, the number of runs, and the budget
  and time limit per session;
- the plan: each commit's nodes, passes and guidelines, and the units in
  their order.

## The score and the verdict

`scripts/eval/score.mjs` scores every unit's findings against the answer
keys of the seeded cases, and decides "as good or better" as the
maintainer decided it on 18 December 2026 (#1397). The report stage calls
it.

**It refuses, and writes no `score.json`** (removing one an earlier report
wrote), while any of these holds: a pin failed; the run stage has not
finished; a planned unit has no record, a damaged one or another unit's; a
planned pass has no result or did not complete; a key the manifest pins
is not the file it hashed, or the frozen copy of its case is not; a finding
sits on a node the case does not have. A failed session is never scored as
a miss: the run is completed first, by running it again. `report.md` then
says "No verdict" and why, and the stage exits 1.

**Matching is the judges'** (#1429, decided by the maintainer on 19
December 2026; [the judging](#the-judging)). Two blind Opus judges say
which planted defect, if any, each finding states, and a third breaks a
tie. A finding counts for a defect only once settled: the two agree, or
the majority of three names it. One with no majority is unresolved, never
counted as found. A finding on a clean node never states a defect, even
one below it: a finding there is false (M3), as the keys say, and the
judges say only whether it is upheld or refuted. The match words of
19 December's quick run, which counted a finding for a defect by one word
of its `match`, made M1 sit at 99 % on both sides: generic words (`scope`,
`path`, `conditions`) matched findings about other problems, and a finding
that paraphrased the key matched nothing.

**`sinceBy`.** On a node of `countOn`, a finding counts as on the node only
where that side's release reviews the defect there under some guideline (a
pair with `since` no later than the side's release, by major.minor, so
0.12.1 is 0.12). Above, it counts where the side can find the defect at all
(`since`). A node of `countOn` that the side does not review the defect on,
but that is above another of them (a goal over its Solution, where 0.12
added SU.7 or EV.10), counts as above for that side. So a baseline finding
on such a goal finds the defect (M1) but is not on its node (M4), and cites
the right guideline (M2) only with one its plan reviews there: the baseline
is never penalised for a guideline it lacked. A defect that only one side's release can find at all is scored
apart (none of the 49 is). A defect with `reading: "D5-changed"` is scored
apart too, and counts neither for nor against either side.

**The measures,** per defect and run, run `k` of a case being run `k` of
each of its nodes:

| | Measure | How | Compared |
|---|---|---|---|
| M1 | Defects found (the headline) | A finding states it | margin 5 points lower |
| M2 | Found citing the right guideline | A finding that states it cites, on a node of `countOn`, a guideline of a pair its side reviews there; above, the defect's guideline or one of `also` that its side's plan reviews on that node | interval only: no margin was decided |
| M3 | False findings per clean node | Every finding on a clean node, per run; and the share of them the judges refuted, of those ruled | margin 0.10 more; the share is reported |
| M4 | Found on the right node | A finding on a node of `countOn` states it, not only one above | margin 5 points lower |
| M5 | Coverage | Each side's passes closed, each incomplete attempt run again counted as a pass not closed; with per-guideline assessments (D3), the share of the planned guidelines assessed | not compared |
| M6 | Run-to-run agreement | Per defect, the share of pairs of runs that agree on found or missed | secondary |
| M7 | Time, turns and notional cost per pass | Each side's mean, a pass's own with its incomplete attempts run again | flagged over 1.25 times the baseline's |

**The comparison** is by non-inferiority. A paired bootstrap draws the
defects (for M3 the clean nodes) with replacement, then each drawn
defect's runs on each side with replacement, 10,000 times, and gives the
90 % interval of new minus old. Its seed is the manifest's, each measure
drawing from a stream of its own, and is recorded in `score.json`. Per
measure, with δ its margin:

- **better** when the lower bound is above 0;
- **as good** when the lower bound is at or above -δ;
- **worse** when the upper bound is below -δ;
- **inconclusive** otherwise. Inconclusive is never a pass.

For M3, where fewer is better, the signs are flipped. The verdict is **as
good or better** only when M1, M3 and M4 each are; **worse** when any is
worse; **inconclusive** otherwise. Each defect found in at least 4 of 5
runs on one side and at most 1 of 5 on the other is always listed, whatever
the verdict.

**A/A.** When the baseline and the candidate are one commit, the
self-comparison, two batches of the baseline are compared with each other.
There is no verdict: for M1, M3 and M4 the report says whether the interval
lies within the margin on both sides of 0, that is whether the margin is
wider than the noise between runs.

**Judged.** Every finding on a seeded case is in `score.json`'s `judged`,
with its ruling and each judge's answer. One that states no planted
defect, on a planted, clean or other node, is upheld or refuted; only one
on a clean node counts in M3. The findings of a case with no key (tier T3)
are listed as `unjudged` until T3 is built.

## The judging

`scripts/eval/judge-findings.mjs` runs the judges and
`scripts/eval/judging.mjs` holds what they are given and how their answers
are read; the scorer reads them through it.

- **Two blind Opus judges** by the model's full id, and a third where they
  split, each one `claude -p` session per finding on the Claude plan (no API key; a session whose init
  event reports another billing source, or another model, stops every
  session), with no tool and no MCP server, started outside any project.
  No session starts between 01:30 and 03:00.
- **Blind.** A judge never sees the side, the commit, the run, the
  finding's id or the guidelines it cites: only the finding's problem and
  repair, the case as a tree from its frozen copy with the node marked, and
  the defects it may name. The material is the same for both sides, and
  for all three judges.
- **The shortlist.** A finding on a node of a defect's `countOn`, or above
  one, is asked which of those defects it states, or none. The match words
  only shortlist: the defects whose nodes it is on or above and whose
  `match` it uses; with none of them, every defect whose nodes it is on or
  above. The judge reads each one's `say`, guideline and nodes. A finding on
  a clean node, or on a node with no defect on or below it, is asked only
  whether it is upheld or refuted. Kept as decided after the review of
  #1431: a finding whose words shortlist one defect is not asked about the
  others it reaches, so one that states another of them in other words is
  ruled none. In the three-case sample 18 findings were narrowed so and 12
  of them ruled none; none of those read as a hidden defect.
- **Upheld or refuted.** A finding that states no defect is upheld (a real
  problem a careful reviewer applying SCCG would accept) or refuted
  (false). The judges read the guidelines of the kept SCCG release the keys
  were written against (`sccg-written-profiles.json`), never the
  submodule's.
- **The ruling.** Judges 1 and 2 naming the same defect, or both none
  with the same verdict, rule. Any other answer is a split (on the defect,
  or on upheld or refuted), and goes to a third judge with the same prompt
  (decided by the maintainer on 19 December 2026). The majority of the
  three is the ruling: the defect two of them name, or none with the
  verdict two of those saying none give. With no majority (all three
  differ on the defect, or the two saying none differ on the verdict) the
  finding is unresolved: never counted as found nor as false. Whether the
  side may count the defect on that node is the scorer's (`sinceBy`), not
  the judges'. The agreement `report.md` gives is of judges 1 and 2.
- **Stored per finding**, each record written whole, after
  `judging/manifest.json`: the model, the SHA-256 of the finding's prompt,
  of the system prompt and of the catalogue, the billing source, and the
  answer. A start with another model, system prompt or catalogue is
  refused.
- **Going on.** A finding judged on the same prompt, system prompt and
  model is never judged again; one whose inputs changed (its key's
  shortlist, its case) is. Judges 1 and 2 run first, then the third on
  the splits they left, in the same start. `--estimate` says how many
  sessions are still to run and starts none; `--cases` judges a sample of
  the cases.
- **Fail closed.** The score refuses while any finding on a seeded case
  lacks a judgement it needs as pinned, of judges 1 and 2 and, on a split,
  of the third: a missing record, one of
  another prompt, system prompt or model, one off the plan, one that gave
  no judgement, or one whose answer is not in the form asked.

**The spot check.** The report writes `judging/spot-check.html`, a page
for the maintainer with 12 rulings: up to 4 the third judge broke a tie on,
settled or unresolved, drawn at random; for each defect the new version
stopped finding, a finding of the old one that the judges say states it;
up to 3 rulings a judge was unsure of; then rulings drawn at random from
each side in turn, with the manifest's seed. Each item shows the node's
neighbourhood in the case as a tree, the finding, the defects the judges
were asked about and each judge's answer and reason. The page names no
side; `spot-check.json` does. If the maintainer overturns more than 2 of
them, the judged measures are marked unreliable.

**The verdict section of `report.md`:**

1. the verdict, or the A/A check;
2. one row per measure: old, new, difference, interval, margin, verdict;
3. the defects that flipped;
4. each defect's k of n per side, with the right guideline and the right
   node, regressions first;
5. recall by category (AR, CL, EV, LF, RD, SU);
6. what is scored apart;
7. the pins: commits, SCCG versions, model, Claude Code version, runs, the
   bootstrap and its seed, the margins, and each key's hash.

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

## The seeded cases and their keys

Tier T1 is ten small GSN cases written for the eval, in
`testdata/review-eval/<case>/<case>.sacm.xmi`, one folder each, so that a
pass's scratch copy holds its own case alone. Their answer keys are in
`testdata/review-eval-answers/<case>.answers.json`, a folder no session is given.

| Case | Nodes | Planted | Clean | Mostly |
|---|---|---|---|---|
| `tram-braking` | 18 | 4 | 4 | claim wording |
| `infusion-pump` | 15 | 4 | 3 | claim wording |
| `warehouse-forklift` | 17 | 5 | 3 | claim structure |
| `level-crossing` | 12 | 5 | 0 | the path to evidence |
| `harbour-ferry` | 17 | 6 | 0 | claim sufficiency |
| `field-tractor` | 14 | 5 | 0 | claim reasoning |
| `hospital-lifts` | 22 | 3 | 4 | strategies |
| `lane-keeping` | 17 | 8 | 2 | evidence |
| `haul-trucks` | 16 | 3 | 5 | context and assumptions |
| `delivery-drone` | 26 | 6 | 4 | justifications |
| **All** | **174** | **49** | **25** | |

- **Planted defects.** 49 nodes carry exactly one defect each, written from
  SCCG 0.12.0's `examples.bad` for its guideline. Every one of the 46
  guidelines is planted at least once; EV.4, SU.4 and SU.7 twice. 23 may
  be counted on more than one node, a claim and its evidence for most.
  The AR and LF ones that span the argument: AR.5 (a parent, its strategy
  and its children), LF.1 (a strategy and its parent), and LF.3, LF.4,
  LF.5, LF.7 and AR.8 (a claim and what supports it).
- **Clean nodes.** 25 were written from `examples.good` and are listed as
  clean: a finding there is false.
- **The others.** Every other node (top goals, their context and
  strategies, and most Solutions) is written as cleanly as the judges could
  make it: a finding there is counted as a stray finding.
- **Nothing gives a defect away.** The nodes' identifiers are G1, S1, Sn1
  and so on, the cases carry no comments, and no text names a guideline.
- **Evidence as Forge cites it.** Every Solution cites an Artifact, with
  its name and, where the case wants them, its version and date, and a
  Resource with its location, as Forge's evidence sections write them (made
  with Forge's own commands, `set_evidence_artifact` and
  `set_evidence_location`), so each Solution's packet carries its
  EVIDENCE_ITEM as a real case's does. A location is a file in the case's
  own `evidence/` folder, with a fragment for the section or table it
  cites: a one-page PDF that names the document (54 files), and for
  `lane-keeping`'s Sn8 a zip of logs. A reviewer cannot read them (af-mcp's
  `cited_file` answers AF-MCP-044 for both) and judges the evidence by what
  the case says of it, as the judges did. The planted evidence defects
  show in those fields where that is how they show: `lane-keeping`'s Sn1
  cites a PDF with no fragment (EV.4), Sn2 a Confluence page and Sn9 a wiki
  page with no version or date (EV.8, EV.7), Sn5 a working file with no
  version (EV.2), Sn8 the archive (EV.4, as D5 reads it), and
  `level-crossing`'s Sn1 a report with no version or section (EV.1). The
  clean evidence gives a version, a date and a fragment.
- **Constructs Forge reads.** Goal, Strategy, Solution, Context,
  Assumption and Justification, as `docs/standards/sacm-gsn-mapping.md`
  maps them, written as Forge writes them (the identifier a tagged value,
  no name; the evidence in an artifact package). `crates/af-api/tests/review_eval_cases.rs`
  opens each case and checks that each node the key names has a review
  packet, that every Solution cites an artifact and a location, and that
  the only problems are SCCG's pre-checks on nodes a planted defect is
  counted on: no AF-REG-002, or any other.

**A key** is the challenge trial's `planted-defects.json`, extended. Each
defect has:

- `id`, `title`, `node` (its SACM id, the node it is planted on) and
  `kind`;
- `guideline`, and `also`, the other guidelines a finding may cite and
  still be counted as finding it;
- `countOn`, the SACM ids a finding about it may sit on, its node first
  among them;
- `match`, a regular expression of the words that mark a finding as about
  the defect: words that describe the defect, never the node's own. It
  has one form, `\b(?:one|two|stem\w*)\b`: one group, bounded on both
  sides, that holds every alternative, none of them empty, with a stem
  spelled out (`simulat\w*`). A bare alternation hits inside other words
  (`van` in "relevant", `rain` in "training"), so `keys.test.mjs` refuses
  any other form. Since #1429 it only shortlists the defects the judges are
  asked about, applied as written, ignoring case; so no generic word
  (`scope`, `path`, `conditions`, `narrow`, `threshold`, `number` and the
  others of `GENERIC_WORDS` in `keys.mjs`) may stand alone as an
  alternative, though one may be part of a phrase (`evidence path`,
  `narrow sample`), and `keys.test.mjs` refuses one that does. A word that
  matches nothing leaves the finding's shortlist at every defect it is on
  or above, so the lists err wide. A finding that only quotes a node would
  otherwise be shortlisted by it. `keys.test.mjs` fails when a match finds a word in
  what a node the defect counts on, or a clean node of the case, says: its
  description, and a Solution's artifact name, version, date and location;
- `sinceBy`: for each node in `countOn` and each guideline (`guideline` and
  `also`) reviewed on that node's kind, the first release whose profile
  reviews it there, `0.11` or `0.12`. It is computed from what the
  baseline reviews, kept in `testdata/review-eval-answers/sccg-baseline-profiles.json`
  (the passes af-mcp at the baseline commit plans on SCCG 0.11.0: its
  profiles, with SU.1 on a Context, an Assumption and a Justification, as
  Forge adds it), and the profiles of the release the keys were written
  against, their `sccg` (0.12.0), kept beside them in
  `testdata/review-eval-answers/sccg-written-profiles.json` and frozen with
  them. The submodule is never read for it: when main moves to 0.12.1 or
  0.13, the keys stay right, and only a guideline the new release retires
  shows, as one no longer in the catalogue. The scorer counts a finding on
  a side only under a pair that side's release reviews;
- `since`, the earliest release in `sinceBy`: the first in which a reviewer
  can find the defect at all. Four defects are found from 0.11 under one
  pair and from 0.12 only under another, SU.7 or EV.10 on a Goal:
  `harbour-ferry`'s D6 and `lane-keeping`'s D6 (SU.7 on a Goal, found from
  0.11 on the Solution), `delivery-drone`'s D6 (SU.7 in its `also`) and
  `level-crossing`'s D4 (EV.10, found from 0.11 as CL.3 or EV.3);
- `reading`: `unchanged`, or `D5-changed` for a defect that rests on a
  reading of EV.4 or EV.1 that 0.12 changed (D5). One is: `lane-keeping`'s
  Sn8, a whole archive of logs, which SCCG 0.12 counts as a precise
  citation;
- `say`, what a reviewer should say, and `source`, the example it was
  written from.

The key also lists `clean` (with `cleanFrom`, the good example each was
written from) and `others`; every node of the case is in exactly one of
the planted, the clean and the others.

**Never seen by a reviewer.** The run copies a case's whole folder into
each pass's scratch folder, so the keys are kept apart, and the run refuses
a case whose folder holds a `*.answers.json` (as it creates the manifest, and
again in every copy). The manifest pins each key's hash. A case's path is
named from the repository's root with forward slashes however `--cases`
wrote it, and a case in `testdata/review-eval/` with no key is refused:
it would run and never be scored.

**Checked by two AI judges.** `scripts/eval/judge-keys.mjs` runs two
independent Opus judges per case (`claude -p`, the model by its full id,
no tool and no MCP server, on the Claude plan through
`scripts/lib/claude-session.mjs`, whose billing check stops a session
billing an API account at its init event). Each reads the case (each
Solution with its evidence section), its key and the guidelines of the
release the key was written against, from the copy kept in
`sccg-written-profiles.json` (each guideline's title, statement, the GSN
elements it applies to, its review prompts and its bad, problem and good
examples, with the profiles), never from the submodule, which moves to
later releases. A key whose `sccg` is another release is refused. Each
record holds the kept catalogue's version and the SHA-256 of its bytes
(`catalogueVersion`, `catalogueSha256`) beside those of the key and case.
Each judge answers per defect whether it is there,
whether it is its guideline's problem, whether a careful reviewer would
flag it and whether the match words fit, and lists any other node that is
defective by mistake. What both judges flagged was fixed and the check run
again until both passed every case. Their answers are in
`testdata/review-eval-answers/judging/round-<n>/`, with the model and the
billing source each reported:

- **Round 1**, all ten cases: six passed with both judges. Both flagged a
  node the key called clean or other in four: `delivery-drone`'s S5 (its
  breakdown narrowed "people" to two kinds of crowd zone),
  `haul-trucks`' G2 (localization "on the haul roads" dropped the ramps
  and loading areas), `warehouse-forklift`'s S2 (its breakdown did not
  support its parent's latency claim) and, by one judge, `lane-keeping`'s
  G5 ("acceptably controlled", unbounded). Each was rewritten, and
  `delivery-drone`'s D2 and D3 now count a finding on the Solution beside
  them.
- **Round 2**, those four: three passed; one judge still found S5's
  breakdown left out a person the camera does not see outside a crowd
  zone. A third child goal now argues the camera's detection there, D6
  counts a finding on SIM-09, and G2 names its criterion.
- **Round 3**, `delivery-drone`: both passed.
- **Round 4**, all ten cases, after every Solution was given its cited
  artifact and location and every match rewritten: nine passed. Both
  judges found `field-tractor`'s Sn6, fallback tests with the position fix
  available, would draw a finding about the unanswered challenge of D5;
  D5 now counts a finding on Sn6 and accepts LF.5, EV.5 and RD.3.
- **Round 5**, `field-tractor`: both passed.
- **Round 6**, the four keys whose `sinceBy` changed when the baseline's
  own SU.1 was counted (`delivery-drone`, `field-tractor`, `harbour-ferry`,
  `haul-trucks`): all passed with both judges.
- **Round 7**, all ten cases, again: until then a record hashed the key
  and case when its session ended, so it could vouch for a file edited
  while the judge ran. A record now holds the SHA-256 of the very bytes its
  prompt was built from (`hashedAt: "prompt"`), and the check counts only
  such records. A session that gave no judgement (stopped because another
  failed the billing or model check, timed out, crashed, or answered no
  JSON) is kept as `outcome: "no-judgement"` with its reason and no
  `hashedAt`: it is neither a pass nor a failure. A judgement that fails
  still blocks.
  Eight passed. One judge each failed two: `tram-braking`'s Sn2, the
  safety tests under a claim of "safe and secure", would draw a finding
  about D3's missing security evidence, so D3 now counts on Sn2 and
  accepts EV.5 and LF.2; and `lane-keeping`'s D6 is also an irrelevant
  premise (no lane departure says nothing of the time limit), so it
  accepts LF.2. D1's `say` was brought up to date with its cited report.
- **Round 8**, those two: both passed with both judges.
- **Round 9**, all ten cases, now judged against the kept 0.12.0 catalogue
  with its version and hash in each record, after the keys and their
  folder were renamed (`*.answers.json`, `testdata/review-eval-answers/`)
  and every match was checked for its bounded form: eight passed. Both
  judges found `delivery-drone`'s G3, "acceptably controlled", unbounded
  (CL.5); it now claims the residual risk is within AC-DD-01, as its
  sibling G2 does. One judge found `level-crossing`'s S1 listed the
  barrier drive, a component, among safety functions, overlapping G5; it
  now names failure handling in the controller and fault handling in the
  barrier drive.
- **Round 10**, those two: both passed with both judges.
- **Round 11**, all ten, after every `match` was tightened for #1429 (19
  December 2026): every defect passed all four questions with both
  judges. One judge of each of three cases called a node clearly defective
  that the key lists as neither planted nor clean: `delivery-drone`'s G5,
  `infusion-pump`'s Sn2 and `lane-keeping`'s G4. Since #1429 such a node no
  longer needs fixing: a finding there that states no defect is judged
  upheld or refuted, and counts as false only on a clean node. So a judge's
  call of a clearly defective node blocks a key only when the key lists the
  node clean, and the judge's own verdict word is not read.

Each judge also lists minor, arguable points: in the twenty judgements of
the files as frozen, none clear and 55 minor, most often EV.5 on
evidence that says what it covers but not why that suffices, AR.2 or AR.5
on a strategy that names its breakdown but not why it is complete, and
EV.7 on Solutions that give a version and date but no owner or approval
status.
They were left: the eval compares two versions on the same cases, and
such stray findings fall on both.

**Frozen.** `testdata/review-eval-answers/frozen.json` holds the SHA-256 of
each case and key, written by `node scripts/eval/freeze-keys.mjs` once the
judges passed them. `scripts/eval/keys.test.mjs`, in CI's Scripts job
(which checks out the SCCG submodule for it), fails unless:

- each key names nodes of its case, of the kind it says, and guidelines of
  the submodule's catalogue reviewed on that kind, with `since`, `sinceBy`
  and `reading` right (a key says which release it was written against,
  and holds for a later one while its guidelines and profiles do);
- no match finds a word in what a node it counts on, or a clean node, says;
- the keys together plant every guideline of the release they were
  written against (its guideline list is kept in
  `sccg-written-profiles.json`). A guideline a later release in the
  submodule adds is listed apart, as a test diagnostic and a todo, not a
  failure, so the bump is not blocked by it. It is not measured until a
  planted defect for it is written, judged by two judges and frozen, with
  the keys moved to that release: a release that adds a guideline needs
  that before the eval can say anything about it;
- every key, every file in each case's folder (the case and the files it
  cites), the baseline's profiles and those the keys were written against
  are the files `frozen.json` froze, so
  any later edit shows in review beside a new freeze;
- two Opus judges on the plan, judges 1 and 2 of one round, passed each
  case and key as frozen and as they are, by the hashes of the bytes their
  prompts were built from, the kept catalogue's among them, of the release
  the key names: every defect answered yes on all four questions
  (present, the guideline's problem, would be flagged, match words fit) and
  no clean node clearly defective. Judges of different rounds never pair,
  and any judgement of those same bytes that did not pass fails the check;
- no case folder holds a key.

The runner checks the same hashes. Before it writes a new output folder's
manifest, it refuses a run when any pinned key, any file of a pinned
case's folder or either kept profile file is not in `frozen.json` or
differs from it, and when a file `frozen.json` froze in a pinned case's
folder, or either profile file, is gone: a key is only scored as it was
judged and frozen.

To change a case or a key, change it, run the judges on it again, and
freeze again, all in one reviewed change. The judges write into a new
`judging/round-<n>/` after the highest there, or the `--out` given, and
refuse a folder that already holds a judgement or a `summary.json`: a
rerun never overwrites earlier records.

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
- `scripts/eval/score.mjs`: the score, the statistics and the verdict
  section.
- `scripts/eval/judging.mjs`: what the judges of the findings are given,
  their answers and their ruling; `scripts/eval/judge-findings.mjs` runs
  them, and `scripts/eval/spot-check.mjs` makes the spot-check pack.
- `scripts/eval/keys.mjs`: reading and checking the answer keys;
  `scripts/eval/freeze-keys.mjs` freezes them, and
  `scripts/eval/judge-keys.mjs` runs their judges.
- `scripts/lib/claude-session.mjs`: starting Claude Code with Windows
  quoting, reading its stream-json, and the scripted MCP client. It is
  shared with the nightly's [agent run](nightly.md#the-real-agent-run).
- `crates/af-api/tests/review_eval_cases.rs`: the seeded cases open in
  Forge with no problem but those planted.
- `scripts/**/*.test.mjs`: their tests. `scripts/eval/af-mcp.test.mjs`
  needs a real af-mcp and is skipped without one: run it with
  `AF_MCP=<target>/debug/af-mcp` set.
