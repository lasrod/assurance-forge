# Test results: the weekly run

<!-- Made by `cargo xtask results` from docs/assurance/checks.toml and docs/assurance/results/weekly.json. Do not edit. -->

What was checked of Assurance Forge, and what came out, for a reader of its security case.

| | |
|---|---|
| What was tested | Assurance Forge, the weekly run, at commit [5d1da651](https://github.com/lasrod/assurance-forge/commit/5d1da6514d235eeee2600cdf888ef751c73776a4) |
| Report | weekly-5d1da651, made on 25 December 2026 |
| Results in this report | 1, all passed |
| All the automatic checks of this commit, but those of pull requests | 57 passed, none failed, 5 not needed and skipped |
| Who did the testing | The project itself, automatically, on GitHub's computers. No independent tester took part |

The results are of this commit alone, and say nothing of a later version. A result is copied here only when GitHub says that the check ran and passed. The report holds checks the security case cites, and may leave some of them out.

## Ten minutes of random input made none of the five readers fail

**Passed** on 21 December 2026, on Linux.

**What was checked.** Five parts of the program read what others may have written: a case file, a review report, a recovery copy, an agent's request and a message over the connection for agents. Each was fed changed and random input for ten minutes, while a tool watched its use of memory.

**What counts as a pass.** None of them crashes, misuses memory, takes more than 30 seconds for one input or uses more than 2 GB.

**What this does not show.** Ten minutes each is a sample. It does not show that no input exists that would make one fail.

**To look closer.** The run on GitHub: [Fuzzing (xmi_open)](https://github.com/lasrod/assurance-forge/actions/runs/50734856946/job/156556775174), [Fuzzing (review_report)](https://github.com/lasrod/assurance-forge/actions/runs/50734856946/job/156556775724), [Fuzzing (recovery_copy)](https://github.com/lasrod/assurance-forge/actions/runs/50734856946/job/156556775186), [Fuzzing (mcp_arguments)](https://github.com/lasrod/assurance-forge/actions/runs/50734856946/job/156556775190), [Fuzzing (link_lines)](https://github.com/lasrod/assurance-forge/actions/runs/50734856946/job/156556775136). What does the checking: [.github/workflows/security.yml](https://github.com/lasrod/assurance-forge/blob/5d1da6514d235eeee2600cdf888ef751c73776a4/.github/workflows/security.yml).

## Where these results come from

The record behind this page, [weekly.json](weekly.json), was made on GitHub's computers from what GitHub says of the runs, and signed there. Anyone can check that it has not been changed since: [how to check a page](../../testing/test-results.md#checking-a-page).

---

End of the report. GitHub keeps the full log of a run for 90 days. This page stays.
