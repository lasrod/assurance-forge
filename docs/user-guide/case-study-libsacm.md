# Case study: libSACM's security case

[libSACM](https://github.com/lasrod/libSACM) is a Rust library for OMG SACM 2.3.
Its security assurance case is written in Assurance Forge as a GSN argument
held as a SACM 2.3 file, and was reviewed there twice by AI agents, on
2026-12-10 (request R1) and 2026-12-11 (request R2). This page shows how that
went: the reviewers did not only read the case, they opened each piece of
evidence at a pinned commit, found claims that were false, and the findings
became fixes with tests.

Every number and id below is from libSACM's own records, linked at the commit
that merged them, [`1ab1adb`](https://github.com/lasrod/libSACM/commit/1ab1adb7cae3375f3dd20a11c966b56b107b248b):

| What | File |
|---|---|
| The case | [`docs/security/assurance.sacm`](https://github.com/lasrod/libSACM/blob/1ab1adb7cae3375f3dd20a11c966b56b107b248b/docs/security/assurance.sacm) |
| The record of both reviews | [`docs/security/assurance-forge-review-2026-12-10.md`](https://github.com/lasrod/libSACM/blob/1ab1adb7cae3375f3dd20a11c966b56b107b248b/docs/security/assurance-forge-review-2026-12-10.md) |
| The evidence index | [`docs/security/evidence.md`](https://github.com/lasrod/libSACM/blob/1ab1adb7cae3375f3dd20a11c966b56b107b248b/docs/security/evidence.md) |
| The loop, as libSACM states it | [`docs/security/README.md`](https://github.com/lasrod/libSACM/blob/1ab1adb7cae3375f3dd20a11c966b56b107b248b/docs/security/README.md#how-the-security-case-is-kept) |
| The independent check of the records | [`docs/verification/0126-security-records.md`](https://github.com/lasrod/libSACM/blob/1ab1adb7cae3375f3dd20a11c966b56b107b248b/docs/verification/0126-security-records.md) |

## The workflow

One round, as libSACM ran it. The tool names are those of
[af-mcp](../reference/mcp.md), which the agents worked through.

1. **Write the case at a high level.** A node states its claim in a line.
   Each Solution links one section of the evidence index at a pinned commit;
   the tests, rows and dated facts stay in that section.
2. **Ask for a review.** In Assurance Forge the maintainer chose **Ask an
   agent to review** for the whole case. An agent reads the request with
   `review_request`.
3. **Reviewer agents work through every node.** For each node a reviewer
   reads its `review_packet` and works through its passes (structure,
   wording, sufficiency, reasoning) against the Safety Case Core Guidelines
   0.11.0. R1 used four agents; R2 used five in parallel, one per branch of
   the argument.
4. **They open the evidence.** For each Solution the reviewer opened the
   linked file at the pinned commit and asked whether it shows what the goal
   above it claims. They also read code, tests, workflows and repository
   settings to test a claim.
5. **They file what they find.** Each problem is a finding (`file_finding`)
   that cites its guidelines and proposes a repair. A pass that found nothing
   is marked (`mark_nothing_found`). In a second review, an earlier finding
   that still applies is cited (`cite_finding`), and one that does not is
   said so with a reason (`no_longer_applies`), for the user to resolve.
6. **Sort each finding.** A planner agent confirmed each finding in the
   repository and sorted it: a change to the case, to a work product, to the
   repository, or nothing, with the reason written in the record.
7. **Fix, tests first.** A change to the repository gets a requirement and a
   failing test before the fix.
8. **Revise the case by proposals.** The agent files the changes with
   `propose`; nothing changes the case until the user accepts. The revised
   case cites the commit that holds the fixes.
9. **Review again.** The next review reads each earlier finding against the
   revised case and looks for new ones.

## The numbers

| | R1, 2026-12-10 | R2, 2026-12-11 |
|---|---|---|
| Case reviewed | 52 nodes | 76 nodes |
| Reviewer agents | 4 | 5, one per branch |
| New findings | 82 (F1 to F82), on 45 nodes | 37 (F83 to F119), on 33 nodes |
| Passes marked as having found nothing | 45, on 25 nodes | 61, on 35 nodes |
| Earlier findings marked no longer applying, each with a reason | | 70 |
| Earlier findings cited again | | 12 |
| Findings that showed a gap outside the case | 9 | see below |
| Revision of the case | Proposals P6 to P18 | Proposal P19, 111 changes |

- **R1.** Nine of the 82 findings showed that the library, the CLI, CI or the
  docs did less than the case claimed. Each was fixed or documented under a
  requirement. The other 73 were about the argument.
- **R2.** The planner confirmed all 37 new findings as real. Three showed a
  statement of the case to be false as written (F93, F109, F119).
- **The case now.** 84 nodes: 30 goals, 30 Solutions, 12 contexts,
  5 assumptions, 4 strategies and 3 justifications. Each Solution links its
  own section of the evidence index.

The record's
[Review R2](https://github.com/lasrod/libSACM/blob/1ab1adb7cae3375f3dd20a11c966b56b107b248b/docs/security/assurance-forge-review-2026-12-10.md#review-r2-2026-12-11)
section lists every finding with its verdict and what changed.

## What the review found

Three examples from R2, in the record under
[How the findings were worked](https://github.com/lasrod/libSACM/blob/1ab1adb7cae3375f3dd20a11c966b56b107b248b/docs/security/assurance-forge-review-2026-12-10.md#how-the-findings-were-worked).

### A false claim, found in its own evidence (F119)

| | |
|---|---|
| Claim | Goal G27: an integer overflow on input fails tests and fuzzing |
| Check | The reviewer opened the link of Solution Sn28, the workflow `.github/workflows/fuzz.yml` |
| What was wrong | The file set no overflow checks. Its weekly property-test job ran `cargo test --release`, and a release build wraps on overflow silently. The claim was false for that build |
| Fix | The job sets `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS: "true"`, and every `cargo fuzz run` passes `--debug-assertions` (requirement LIB-QA-044) |
| Test | `lib_qa_044_every_test_and_fuzz_build_checks_overflow` reports any test or fuzz build without the checks |
| What stays | Release builds still wrap on overflow (F117). The maintainer accepted that as a residual risk |

The evidence is now under
[Overflow checks](https://github.com/lasrod/libSACM/blob/1ab1adb7cae3375f3dd20a11c966b56b107b248b/docs/security/evidence.md#overflow-checks).

### What the threat model did not say (F84, F93, F95, F99, F102)

Five findings traced a weakness of the case to the threat model, the work
product under it. All five were fixed in the threat model under requirement
LIB-SEC-031.

| Finding | The reviewer found | The threat model now |
|---|---|---|
| F84 | It did not say how its threats were found | States its method |
| F93 | Justification J2 said the library shares no mutable state. The source has a process-wide revision counter, `static NEXT: AtomicU64` in `crates/sacm/src/model/revision.rs`, so J2 was false | Lists the shared state and what it holds |
| F95 | Assumption A2 trusted dependencies it did not name | Names the dependencies on the input path |
| F99 | It requires that no document is changed silently on load or save, and no goal argued that | Cites the requirements behind the rule; the case gained goal G28 |
| F102 | The accepted risks were spread over four files | Has one [Residual risk](https://github.com/lasrod/libSACM/blob/1ab1adb7cae3375f3dd20a11c966b56b107b248b/docs/threat-model.md#residual-risk) section |

The test
`lib_sec_031_the_threat_model_says_how_threats_were_found_and_what_risk_remains`
holds the change. In the case, J2 now says "no document state", with a new
context C12.

### One link, the wrong file (ten findings)

- **Pattern.** Ten findings (F29, F90, F92, F103, F104, F105, F106, F114,
  F115, F116) had one shape: a Solution's single link reached the wrong file,
  or too little of the evidence. Sn3 linked `limits.rs`, while the tests
  goal G17 rests on are in `xmi_read.rs`. Sn24 linked a directory of 170
  files.
- **Cause.** Once the nodes were short, nothing named the exact tests.
- **Fix.** The evidence index: one section per Solution, with its tests,
  requirements and dated facts. Each of the 30 Solutions links its own
  section at a pinned commit (requirement LIB-SEC-024).
- **Test.** `lib_sec_024_each_solution_links_one_evidence_section` fails if a
  Solution links anything else.

## What it took from people

libSACM has one maintainer. In these two reviews the maintainer:

- started each review request in Assurance Forge, and directed the agents;
- allowed the agents to read the case and to file in the review, which
  Assurance Forge [asks its user](../reference/mcp.md#1-what-af-mcp-is)
  before a client does either;
- decided each proposal that revised the case, P6 to P19: eleven accepted
  and three rejected (P13, P14, P17). One accepted proposal, P16, was a
  cleanup: the agent had filed two proposals again while the first copies
  were still open, and accepting both duplicated 18 nodes;
- saved the case and the review in the application by hand after each
  accepted proposal;
- accepted five residual risks the findings brought out, on 2026-12-11. Each
  is in the threat model's Residual risk section with its reason.

The maintainer, not Assurance Forge, saw that the case had grown far too
detailed after R1: agents had written the work products into the nodes.
That led to proposal P18, which shortened every node, and to issue
[#1033](https://github.com/lasrod/assurance-forge/issues/1033).

## What Assurance Forge learned

Both reviews also tested Assurance Forge on a real case. Seven issues were
filed. The four from R1 are closed; the three after it were open on
2026-12-11.

| Issue | What | State |
|---|---|---|
| [#996](https://github.com/lasrod/assurance-forge/issues/996) | Arrows to the same Solution made the diagram unreadable | Closed |
| [#997](https://github.com/lasrod/assurance-forge/issues/997) | A reviewer could not correct or withdraw a finding it had filed | Closed |
| [#998](https://github.com/lasrod/assurance-forge/issues/998) | R1 filed 21 near-identical findings on evidence locations on a moving branch (`blob/main`); a pre-check could flag them before review | Closed |
| [#999](https://github.com/lasrod/assurance-forge/issues/999) | Building a subtree in one proposal needed a preview per level to learn the new ids | Closed |
| [#1033](https://github.com/lasrod/assurance-forge/issues/1033) | Agents write the work products into the case: authoring guidance and a check against over-detail are needed | Open |
| [#1040](https://github.com/lasrod/assurance-forge/issues/1040) | Review packets of context nodes omit their prior findings | Open |
| [#1045](https://github.com/lasrod/assurance-forge/issues/1045) | Agents over MCP need the user to save after every accept | Open |

Also seen in R2, with no issue filed:

- A finding filed by one reviewer removed the nothing-found mark another
  reviewer, working in parallel, had set on the same pass.
- Only a Solution can carry a link, so a context names its work product in
  its text.

## Limits

- **Reviewers and author are alike.** AI agents wrote the case and AI agents
  reviewed it. No independent human has reviewed the case or the code.
- **A review of the argument, not of the code.** The guidelines test whether
  the argument holds and whether its evidence shows what it is cited for.
  Code was read only to test a claim.
- **The revised case has not been reviewed again.** The case after P19 is
  the next request.
- **The findings are not yet resolved in Assurance Forge.** The verdicts are
  a planner agent's. In the saved review all 119 findings were still open
  when the record was written: the maintainer resolves them.
- **One point is still open.** F32: no check fails when a dependency is
  added.
- **Two checks were left out** as out of proportion: tests that would list
  the library's process-wide state (F93) and the CI jobs with a write scope
  (F109). Both lists are dated readings in the evidence index.
- **The reviewers made slips.** The R1 reviewers' own summary counted 84
  findings where the saved review holds 82, and three slips stayed in the
  saved text of the findings; none changes what its finding found.
