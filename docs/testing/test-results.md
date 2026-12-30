# The test results the security case cites

Evidence in the [security case](../assurance/security-1-0.sacm) points to a
result that passed, not to the code of a test (decided by the maintainer on
25 December 2026, SD17 of the [security plan](../roadmap/security-1-0.md)). The
results are on pages made for a reader who does not know the code:
[the development version](../assurance/results/main.md),
[the weekly checks](../assurance/results/weekly.md),
[release 0.8.0](../assurance/results/0.8.0.md), for what only a release can
show, and [release 0.10.0](../assurance/results/0.10.0.md), for the evidence the
case holds to that release.

Releases [0.5.0](../assurance/results/0.5.0.md) and
[0.7.0](../assurance/results/0.7.0.md) were cited before, and their pages are
kept.

## How a page is made

`docs/assurance/checks.toml`, written by hand, says what each check looks at.
`cargo xtask results record <page> <commit>` looks each one up in the CI runs of
that commit, and records nothing unless every one ran and passed, and every run
of the commit has ended. Checks can also be asked for by name: the page then
holds those alone, and the command says what is wrong with one that is refused.
A result is read from the runs CI makes by itself. A check that no such run has
says `by_hand`, and is read from the one CI run that somebody started by hand on
that commit: its result says so, and a commit with two such runs is refused. So
is a check that also ran by itself. The same run tried again is taken, and its
result says "Run again"; a run that somebody deleted on GitHub leaves no trace. For a release, start that run once,
before recording its page: `gh workflow run ci.yml --ref <tag>`.
A page keeps the words a check had when its result was recorded. The command
lists the checks whose file has changed since the commit, so that somebody reads
their words against the earlier file. What is found wrong with a result later is
added to its page as a correction.
When a check moves to another job, an older page can no longer be recorded again
with it: the record already signed is what is kept.
A check that is gone keeps its entry with `only = "retired"`, for the signed pages
that have its result; no page recorded later has it.

The record behind each page, `<page>.json` beside it, is made and signed on
GitHub, not on a person's computer (#1666). The commit needs a CI run that was not
cancelled: when merges come close together, only the newest has one
([when CI runs what](../architecture/checks.md#when-ci-runs-what)). When every run of
the commit has ended:

1. Start the workflow **Test results** on `main`:
   `gh workflow run results.yml -f page=main -f commit=<commit>`. For a page
   that holds chosen checks, add `-f checks="<evidence> <evidence>"`, among
   them each one that has a correction for the page.
2. Read its summary: it names the checks whose file has changed since the
   commit, whose words are to be read against the earlier file.
3. Get its two artifacts, `record` and `signature`, with `gh run download`. Put
   `<page>.json` in `docs/assurance/results/`, and the signature,
   `attestation.json`, beside it as `<page>.sigstore.json`.
4. Run `cargo xtask results`, which makes the page, and
   `cargo xtask results verify`. Commit and push them.
5. Have the security case open the new pages:
   `cargo run -p af-api --example evidence_links -- <that commit>`.
   A test fails while the case opens other pages than these.

`cargo xtask results record <page> <commit>` does the first step on a person's
computer, to see whether it would succeed. Its record is not signed.

## How the security case changes

`docs/assurance/security-1-0.sacm` is the case itself, not made from anything
(the maintainer's decision of 30 December 2026). It is changed in Assurance
Forge: an agent proposes, a person accepts or rejects, and the saved case and its
review, `security-1-0.review.json`, are committed as they were saved.

The one thing changed outside the application is where its evidence is:
`evidence_links`, above, moves the addresses to another commit and touches
nothing else. A digest in the review then no longer matches the case, so a
proposal still open there reads as made on an earlier case. Moving evidence is
to be done in Assurance Forge instead (#1375), and the command then goes.

## Recording a weekly page

A page holds results for **one commit**. The two weekly workflows run on
different days. To include all three checks, use a Monday run of **Security**
on `main` for the five fuzzing jobs. While that commit is still the tip of
`main`, start **Properties** once on `main`. Check the full commit ID on
both runs. Let every run finish, then use **Test results** as above with
`page=weekly`, that commit and no selection of checks.

The two Properties checks use `by_hand`. If Properties already ran on its
schedule at that commit, the recorder refuses to substitute a manual run.
If the commits differ or a second manual run was started, wait for a fresh
scheduled Security run at a new commit. The previous signed page remains
in place until its replacement is reviewed.

The Windows check requires the monitor's control run and a run with the
interface that ships. The idle test on the development page cannot supply
either result. The Linux timing check covers work in the core. It does
not measure when a window responds to the user. Adding a check to the
list alone gives the security case no new evidence.

## Checking a page

The signature shows that a record is, to the last character, one this workflow
made on GitHub from `main`. With the
[GitHub CLI](https://cli.github.com/), in a clone of the repository:

```bash
gh attestation verify docs/assurance/results/main.json \
  --bundle docs/assurance/results/main.sigstore.json \
  --repo lasrod/assurance-forge \
  --cert-identity https://github.com/lasrod/assurance-forge/.github/workflows/results.yml@refs/heads/main \
  --source-ref refs/heads/main \
  --predicate-type https://in-toto.io/attestation/test-result/v0.1 \
  --deny-self-hosted-runners
```

The `page` at the start of the file must be the page you mean: `gh` does not look at that.
`cargo xtask results verify` does, for every page, and compares what the
signature says with the record. That the page says what
its record says is held by a test. What was found wrong later is added to the
page by hand, from `checks.toml`, and is not signed.

What the signature does not show:

- **That the checks were good ones**, or the program that made the record.
  `cargo xtask results` and the libraries it is built with are trusted, as `main`
  had them. Whoever may change `main` may change them.
- **That there is no newer record.** An earlier one of the same page keeps its
  signature. The page says which commit it is of and when it was made.

The statement that is signed has the form of in-toto's Test Result, with one
difference: its subject is the record, and the commit tested is under
`configuration`.

## What a page holds, and why

No standard we know of is written for a page that a safety case cites. What a
page holds was chosen on 25 December 2026 from these, each read at its source:

- **ISO/IEC 17025:2017**, 7.8.2 and 7.8.3: what a laboratory's test report holds.
- **ISO/IEC/IEEE 29119-3**, 7.4: the headings of a software test completion
  report. Its preview gives the headings only; the text under them was not read.
- **in-toto Test Result** predicate, v0.1: what a machine-readable result holds.
- **NIST SP 800-218 (SSDF) 1.1**, PO.3.3 and PW.8.2: tools make the artifacts, and
  results are documented.
- **SCCG** EV.4 to EV.8: what a safety case needs of its evidence.

| What a page has | Asked for by |
|---|---|
| A title, an identification of the report, the day it was made, and a marked end | 17025 7.8.2.1 a, d, j |
| The exact version tested | 17025 7.8.2.1 g; SCCG EV.7, EV.8 |
| When each check ran, and on which system | 17025 7.8.2.1 i, 7.8.3.1 a |
| What was checked, and a link to what does the checking at that version | 17025 7.8.2.1 f; in-toto `configuration` |
| What counts as a pass | 17025 7.8.3.1 b; SCCG EV.5 |
| The result | 17025 7.8.2.1 m; in-toto `result`; SSDF PW.8.2 |
| What it does not show | SCCG EV.5, EV.6 |
| A check that had failed before it passed, and what was found wrong later | 17025 7.8.2.1 n; 29119-3 7.4.3 |
| How all the commit's other checks ended, but those of pull requests, and which passed only when run again, so that nobody takes a choice of passes for the whole | 29119-3 7.4.2; in-toto `failedTests` |
| That the results are of this version alone | 17025 7.8.2.1 l |
| Who did the testing, and that nobody independent did | 17025 7.8.2.1 b |
| The run on GitHub | in-toto `url`; SCCG EV.4 |

## What a page does not have

- **A person's approval** (17025 7.8.2.1 o). Nobody signs a page. The case's own
  review and acceptance are still to come (G1.8.5).
- **A signature on the page itself.** The signature is on its record, and a test
  holds the page to that. A page without a signed record does not have the
  section "Where these results come from".
- **Residual risks** (29119-3 7.4.7). They are in the case's Residual risk
  module and the [threat model](../security/threat-model.md).

This follows the standards' lists where they fit. It is not a claim to meet any
of them: ISO/IEC 17025 is for accredited laboratories, which this project is not.
