# What a change affects: evidence to look at again (plan)

**Authority: plan, decided.** This page sets out the first part of #1375
and #1489: a user opens a file that says what changed in the product, and
the Assurance Overview shows which evidence needs another look and which
goals rest on it. On 22 December 2026 the maintainer asked for this page and
its screenshots, saw them, and agreed the same day: one decision for each
report (WC7, WC8), and what a report covers kept in the case file (WC2). The
rest of WC1 to WC11 is built as proposed here. Step 1 is built: what each
report covers is recorded in the case and edited in Element Properties. Step 2
is built in the core (`af-changes`), and step 3 shows it in the Overview.
Step 4 keeps what is decided of each report in the review, and step 5 lets an
agent suggest it.

Written on 22 December 2026 against `main` at `94a68f22`.

## The need

A test report can be available, correct and passed, and still be about last
month's design. Nothing in a safety case shows that today: the file has not
changed, so nothing looks wrong. A reviewer compares the change with every
piece of evidence by hand.

## The example

The braking example (`assurance-forge-braking-example.sacm.xmi`) argues
about design baseline 4.2. Baseline 4.3 changes the brake control unit and
nothing else.

| Report | What it covers | With baseline 4.3 |
|---|---|---|
| FIT-07, TT-12, DFA-03, FMEA-BRK-12, CL-4.2 | The brake control unit, among others | Look at again |
| HARA-BRK-01 | The operating conditions | Not affected |
| RR-31 | Issue 5 of the FMEA, which is the same issue | Not affected |
| FR-118, INV-118 | Nothing in the case says | Not known |

Five reports, cited by ten Solutions, need another look. Fourteen goals rest
on them, G1 among them. What each report covers is made up for the example,
as its documents are. `testdata/demo/braking` has the documents to read, with
the case and the change file ([the guide](../user-guide/what-changed.md)).

## What it says, and what it never says

- **Look at again**, never "wrong" or "no longer supported". A person may
  find that a report still holds.
- **Not known** is its own answer. Evidence for which nothing says what it
  covers is never shown as unaffected.
- **Not affected** is said only where the case says what the evidence covers
  and the file says that all of it is the same.
- No score, and nothing that says the case is safe.

## Decisions

| | Question | Decision | Why |
|---|---|---|---|
| WC1 | What is a dependency? | A report depends on the things it examined, each at a version: "FIT-07 covers the brake control unit, 4.2". Here such a thing is called an **input**: a component, a requirement, a set of conditions | It is what an engineer can say of a report without judging the argument |
| WC2 | Where is it kept? | In the SACM file. The input is an `Artifact` with its `version` (SACM 2.3 §12.7). The dependency is an `ArtifactAssetRelationship` (§12.14) from the report's `Artifact` to the input's | SACM has a place for it, and another tool keeps it. It is a fact about the evidence, not a review's judgement |
| WC3 | How is it told from another relationship? | A `TaggedValue` `assuranceForge.dependsOn` = `true` on the relationship, and `assuranceForge.input` on the input's `Artifact`, holding the key the change file uses | §12.14 leaves the meaning to the relationship's name and description, which are free text. A program must not guess from those |
| WC4 | Does GSN show it? | No. It is in Element Properties, beside the evidence's version and date: **Covers** | GSN has no symbol for it, and the maintainer ruled on 9 December 2026 against new marks on the diagram |
| WC5 | What is a change file? | A small JSON file: the name of what is proposed, and each input's key and version. The user opens it; nothing is fetched | Any tool or CI job can write it. No data leaves the machine |
| WC6 | What is compared? | The version the case records for an input with the file's, as text. Another version is a change; the same is not; an input the file does not name is not known | The case already says what its evidence was made for, so no second baseline has to be kept. No rule reads one version as newer than another |
| WC7 | What is marked? | Each report with a changed input, once, with the Solutions that cite it and the goals above them, through away goals, module references and contracts into other modules. An away goal in context counts too, as it stands in place of a justification. What rests on another file is said to be not known. The goals are said to **rest on it**, and are no task of their own | One decision for each report, not one for each goal above it |
| WC8 | What can the user decide? | For each report: **Still valid**, with a reason, or **Needs an update**. The first takes its marks away; the second keeps them. An update is of the evidence, or of a claim it supports: "every design change up to baseline 4.2 was assessed" stays true in 4.3, and no longer says enough | The reason is what a later assessor asks for, and says which of the two is to be updated |
| WC9 | Where is the decision kept? | In the review file, with who, when, the report's version and the input's versions it was about. Another version of either asks again. The case is never changed by it | As RW2 and CA-7: the case holds the argument, not the bookkeeping of reviewing it |
| WC10 | How does it end? | New evidence, or the claim reworded, is put in the case as any edit, the evidence with the version it covers. The file then finds nothing changed for that evidence | No command moves a baseline by itself (#1375) |
| WC11 | What may an agent do? | Read what is affected, look into a report, and propose a decision with its reason, which a person accepts or not. One the change file open does not ask for waits in a list of its own, to be read and dismissed | As for findings: nothing an agent files decides anything |

## The change file

```json
{
  "format": "assurance-forge-changes",
  "version": 1,
  "name": "Design baseline 4.3",
  "madeAt": "2027-02-09",
  "inputs": [
    { "key": "brake-control-unit", "version": "4.3", "note": "New processor and its software" },
    { "key": "hydraulic-backup", "version": "4.2" }
  ]
}
```

The whole file for the example is
`testdata/changes/braking-baseline-4.3.changes.json`. It names what did not
change too: an input it leaves out is not known. A field it does not define is
passed over, so a tool may add its own.

A file with a key twice, an unknown format or a later version is refused,
as a review report is.

## On the screen

With a change file open, the Overview starts with what changed: the inputs,
the reports to look at again, and what is not known. The module pictures
show it, with a switch back to the review:

- evidence to look at again: filled;
- the goals and strategies that rest on it, and the lines between: outlined
  in the same colour;
- evidence nothing is known about: dashed, with a question mark;
- what rests on that, and on nothing to look at again: dotted, so that a gap
  shows all the way up;
- all else: faint.

A report opens to its decision where it is listed. Closing the file brings
the Overview back as it was. The page of a large case is its table, with a
column for this.

## What this does not do

- It does not find what a report covers. A person records it; an agent may
  propose it from the report.
- It does not read a requirement's text or a limit's number. A force limit
  that drops from 150 N to 130 N is an input with another version.
- It connects to no CI service, requirements tool or test tool, and stops no
  release. The file is where those join later (#577).
- It is not the recommended review of #941, which is about changes in the
  case itself. This is about changes outside it.

## Steps

Each is a pull request of its own.

1. **Dependencies in the case** (built): read, recorded in the mapping record,
   edited in Element Properties, and in the braking example.
2. **The change file and what it affects** (built), in the core, with tests over the
   example.
3. **The Overview** shows it (built).
4. **Decisions** (built), kept in the review file, and in its Markdown.
5. **Agents** (built) read it and suggest a decision, MF27 of
   [an agent on a file](../architecture/agents-on-a-file.md).

Steps 1 to 4 make the demonstration for the event in February 2027. Step 5
is worth having for it, and is the first to leave out.

## Open questions

1. **A report or a use of it?** The FMEA is cited four times, once for who
   was in its team, which no change to a component affects. Decided by
   the maintainer on 22 December 2026: one decision for each report. One for
   each citation is looked at again only if that proves too coarse in use.
2. **The standard's text.** Answered: §8.12, §12.7 and §12.14 were read before
   step 1 was built, and allow WC2 and WC3. What is written is V37 and W106 of
   [the mapping record](../standards/sacm-gsn-mapping.md).
3. **The version as text.** "4.2" and "v4.2" are not the same to WC6. Proposed:
   keep it so, as a wrong "the same" is worse than a needless look.
