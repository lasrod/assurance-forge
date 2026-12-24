# Claims supported by evidence: a register an assessment can work from (plan)

**Authority: plan, decided in stages.** This page says what the Claims and
evidence tab becomes, so that it serves an assessment of claims supported by
evidence (CSE) as AVSC-D-04-2025 describes one, and in what stages. The user
decided CA-1 to CA-9 on 15 December 2026, accepted as proposed: stage 1 is
to be built; stage 2 is built only once stage 1 is in use and the user asks
for it. They amend CS1, CS5, CS7 and CS8 of
[the CSE register](milestone-3-cse.md). Once built, what they decided is
folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and the mapping record, and this page is removed.

Written on 15 December 2026 against `main` at `a6f017b8`. Tracked in
issue #1330.

## The need

The tab lists one row per line from a claim to a piece of evidence (CS1).
It records no assessment, and choosing a row whose line the module shown
does not draw opens the whole case (CS7), a view the Case Explorer now
reaches only from the file's row's menu (#1304). Its purpose is an
assessment of claims supported by evidence, which it does not support.

## What AVSC-D-04-2025 asks

*AVSC Best Practice for Assessment of ADS-DV Safety Case Claims Supported by
Evidence (CSE)*, SAE ITC, October 2025, read on 15 December 2026. Its text
is copyrighted and may not be reproduced; what follows is a summary, by
section.

- **A CSE** is a claim to which evidence is attached directly, at any level
  of the case, whatever else supports it (§3.6, §4). The unit judged is the
  claim with all of its evidence.
- **Two assessments.** Evidence criteria judge how each piece of evidence is
  managed: its owner, how recently it was reviewed, whether it is kept
  under control, its maturity. They are not about the claim, and need no
  expert in it (§3.8, §6.1, §6.2). Claim criteria judge whether the
  evidence supports the claim, for the process or design it specifies and
  for its implementation (§6.1, §6.3).
- **The criteria are defined before the assessment**, by each organisation,
  for one claim or for many. The document's ratings are examples only (§6.1).
- **The argument** for a CSE is at least the documented link between claim
  and evidence, at best a justification narrative written by the claim's
  owner (§4, §6.3).
- **Roles:** a safety case owner, a claim owner and an evidence owner, with
  independence between development and assessment; the evidence owner is
  not the assessor of the same CSE (§5, §5.1).
- **Outcome:** the safety case owner gives each CSE a status, such as
  adequately or insufficiently supported, or assessed with findings, and
  reports what should improve (§6.3, §6.4). A change to the system, a
  schedule, or a suspicion triggers a new assessment; a newer version of a
  piece of evidence need not (§7.1).
- **Out of its scope:** choosing which claims to assess, and the case's
  structure and completeness (§1). The editor's problem list and the review
  cover those.

## Decisions

| | Decision | Why |
|---|---|---|
| CA-1 | Built in two stages. Stage 1 makes the register one an assessor can work from; stage 2 records an assessment in Assurance Forge, and is built only once stage 1 is in use and the user asks for it | Decided by the user on 15 December 2026. Few cases follow the practice (CS11); an assessor can work from a good register in their own tools before the editor keeps their records |
| CA-2 | A row is a claim: a node drawn as a Goal that a line of support joins to a Solution, directly or through a Strategy (CS3), or that counter evidence challenges (CS2). Its evidence is listed in the row, each piece marked for or against, with the Strategy it supports through. Amends CS1 and CS5 | §3.6: the claim, with its evidence, is what is assessed |
| CA-3 | A row also shows the argument the case gives for it: the Justifications in its context and its Strategy's, and the ACPs on its evidence lines, by identifier | §6.3: the argument is what the assessor judges. In GSN it is a Justification or a confidence argument at an ACP (§1:5) |
| CA-4 | Choosing a row selects its Goal in the module that draws it, shown if it is not; never the whole case. Selecting the Goal, or one of its evidence lines, on the diagram chooses its row. Amends CS7 | Decided by the user on 15 December 2026. Every other panel shows an element where it belongs |
| CA-5 | The register is exported as a CSV file, a row per claim and its evidence, with each element's SACM id, so a row can be found again. Desktop: saved where the user chooses; web: downloaded | A spreadsheet is where an assessment without the editor's records is kept; the ids let stage 2 read one back |
| CA-6 | The tab stays optional and off by default (CS11). Its (?) names AVSC-D-04-2025; no text of the document is shipped | CS11; the document's licence forbids reproducing it |
| CA-7 | Stage 2 keeps an assessment in the review file beside the case, never in the case: per claim, a rating for each of the two kinds of support, a status, a rationale, who assessed it and when; per piece of evidence, a rating, a rationale, who and when. Who is the reviewer's name (FI5). Amends CS8: the argument stays in the case, as a Justification or an ACP's confidence argument, as CS8 said; the judgement of it does not | Decided by the user on 15 December 2026. A rating, a status and an assessor are about the case, as a review finding is, and every user who opens the case would otherwise carry them. The cost: another SACM tool does not see them |
| CA-8 | Stage 2's criteria and rating scales are a file of their own, the organisation's, chosen before an assessment starts and named in it. The editor ships neutral scales, none of AVSC's | §6.1; CA-6 |
| CA-9 | Stage 2's evidence ratings start from what the case says: SCCG's EV.7 fields (owner, version, status, date, location) and the version, date, owner and status Element Properties gives an evidence's `Artifact` (W53, W112). A rating is set by a person; an agent may propose one with its reasons, as it files a finding, which a person accepts or not | §6.2: the evidence criteria are about control, which EV.7 already reads. Nothing an agent files changes anything until a person accepts it |

## Stage 1

1. **The interaction**: the `datum-ui-experts:ui-interaction-designer`
   proposes the row's layout, a claim with several pieces of evidence and
   its argument, in DATUM's table.
2. **The rows** (CA-2, CA-3): `af-registers::cse` reads claims, with their
   evidence and argument, from the same view; the contract, both shells,
   and the mapping record's V5 to V9 amended. Tests on
   `testdata/sacm/cse.sacm.xmi` and the modular samples.
3. **The tab** (CA-4, CA-6): rows, choosing and selecting both ways, in its
   module, English and Japanese, unit and Chromium tests, the
   accessibility audit and the design review.
4. **The export** (CA-5), in the desktop and the web application.

Each with a changelog fragment, and `docs/capabilities.toml` updated.

Step 1 was proposed on 16 December 2026 and its eight questions answered on
17 December 2026, each as the designer recommended (#1330). Steps 2 to 4
were built on 17 December 2026: `af-registers::cse::claims` (V35 of the
mapping record), the tab in `ui/src/panels/CsePanel.tsx` and the CSV in
`ui/src/panels/cseExport.ts`. The table cell that lists a row's items, one per
line, is DATUM's to build (lasrod/datum-ui#261); until it is, the items are
lines of one text box. Step 3 had its accessibility audit and design
review on 17 December 2026; what they found that DATUM's cell would settle
(the list's semantics, a hanging indent, an item's selected look) is on
#261.

How CA-2 and CA-5 read where a piece is in more than one row: a piece that
several claims rest on, such as a challenge of a line under a Strategy that
several claims are above, is a piece of each of their rows (V35), and the
tab's bar counts it once, as one line of the diagram. The CSV has a line for
it in each row, since each line names its claim. A defeated line is listed
and counted neither for nor against, and a challenge of a challenge counts
in neither, as the PR for #1330 records.

## Stage 2, once asked for

Built from CA-7 to CA-9 and these questions, answered first:

- Which statuses, and whether "assessed with findings" makes review findings.
- What marks an assessment as made against an older case: which changes to a
  claim or its evidence make it stale, and which do not (§7.1 leaves a newer
  version of evidence out).
- How the independence of §5.1 is shown: the assessor's name beside the
  evidence's owner, warned when they are the same.
- The report: what it holds, and its format.
- How a counter pairing is assessed (CS8 left it open: GSN puts no ACP on a
  challenge).

## What is not done here

| Left out | Why |
|---|---|
| Choosing the claims to assess | Out of AVSC's scope (§1, footnote 7); a row per claim lets the assessor choose |
| Reading owners and review dates from a document system | An organisation's own; CA-9 reads what the case says |
| Assessing a claim's decomposition | The review and SCCG do it; AVSC leaves it out (§1) |
