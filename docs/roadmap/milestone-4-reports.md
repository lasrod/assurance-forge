# Milestone 4, step 4: review reports

**Authority: plan.** This page says what a review report is, how a review is
saved to one and opened from one, and how what it holds is checked against
the case when it comes back. It is short-lived: when the last goal is done,
what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

It is the fourth and last step of milestone 4 in the
[plan for review and agents](review-and-agents.md). It builds RA6 (findings
and proposals live in the session, and are kept by saving a review report
beside the case). It builds on:
- the findings of [step 1](milestone-4-findings.md) (FI1 to FI13);
- the proposals of step 2 (PP1 to PP11, in
  [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-proposals));
- the packets and marks of [step 3](milestone-4-packets.md) (PK1 to PK9).

## The outcome

A review outlives the session. **File ▸ Save Review** writes the review to a
report beside the case, `<case>.review.json`. **File ▸ Open Review…** brings
a report back, and on opening a case the desktop application offers the
report beside it. Coming back, each finding and mark is current, stale or
orphaned against the case as it is now. Each open proposal is current or
stale, which Make again then settles.

**File ▸ Export Review as Markdown…** writes a readable report for people
who do not have the application: by node, each finding with its guidelines,
problem and repair, the passes found clean, and each proposal's changes in
words. The JSON is the record; the Markdown is a view of it.

The closing question changes. It now asks only when the review has changes
that are not in a report, and it offers to save them.

### Done when

1. A report is written and read back with nothing lost:
   - every finding;
   - every mark;
   - every proposal, open, accepted or rejected;
   - the reviewers, the SCCG version, the node texts reviewed;
   - the case each proposal was made against, by digest.

   A test holds the format to a fixture, so a change to it is seen.
2. Reading a report refuses, with a code:
   - a file that is not one;
   - a version it does not know;
   - an unknown field;
   - an id given twice.

   It never reads one in part.
3. Opened on a case, the report's findings and marks are current, stale or
   orphaned (FI4), and its open proposals current or stale (PP2), against
   the case as it is now. An accepted proposal is kept as a record and is
   never made again.
4. Save Review, Save Review As…, Open Review… and Export Review as Markdown…
   work in the desktop and the web application, in English and Japanese.
   Saving is whole or not at all.
5. The closing question, the recovery copy and the window's mark follow
   whether the review has changes not saved to a report.
6. The desktop application offers the report beside a case it opens.
7. There are browser tests in Chromium, Firefox and WebKit, and the desktop
   is driven where the session allows.

### Out of scope

| Left out | Why |
|---|---|
| Merging two reports, or a report into a review that has findings | Decided by the user on 1 December 2026: one review per case at a time, replaced after asking (RR6) |
| Signing a report, or proving who wrote it | A report names its reviewers as they gave their names (FI5); the application asks nobody to sign in |
| Reading the C++ application's `reviews/review-items.af.json` | Its items have no SCCG version, no text reviewed and no pass, so a finding read from one could not be checked (RA3, RA4). A person can file them again |
| Writing proposals into the Markdown as SACM | The Markdown is for people; the JSON carries the commands |
| An agent saving a report | Milestone 5 (RA8, RA13) |

## What the C++ application did

It kept review items in `reviews/review-items.af.json` beside the case
(`cpp` branch, `src/core/reviews/`), and proposals in
`reviews/proposals/*.json`.

The review items:
- had no SCCG version, no text reviewed and no stale or orphaned state;
- had a format version that was matched exactly;
- were reloaded when the file changed on disk. A failed read once cleared
  them, so comments vanished when a second writer touched the file.

The proposals recorded hashes of the elements they were made against, which
is the idea kept here (RR4).

The rebuild's lesson (RA6) is that a file beside the case that the
application keeps in step with the session is a second model. A report is
written when the user saves it, read when the user opens it, and never
watched.

## Decisions

| | Decision | Why |
|---|---|---|
| RR1 | **The report** is one JSON file. Its fields are:<br>- `format` (`assurance-forge-review`) and `version` (1);<br>- the catalogue's `sccg_version`;<br>- the case it was saved with: its file name, and a digest of its document;<br>- `savedAt`, by the frontend's clock;<br>- the reviewers named in it;<br>- the findings (FI1, with the text each was filed against);<br>- the marks (PK7);<br>- the proposals (PP1), with the digest of the case each was made against;<br>- the next ids.<br>`af-review` writes and reads it, as bytes; the shells only move bytes. Its shape is its own, not the session's types: a fixture test holds it, and a change to it is a new version | RA6. The recovery copy's envelope already carries the review (FI12, PP11), but as the session's own types; a file a user keeps must not change when the code does |
| RR2 | **A proposal's commands** are written by name with their fields (`{"command": "setText", "node": …, "field": "statement", …}`), the vocabulary of W1 to W46 that milestone 5's agents will use. A fixture test holds every command's shape. A command the version does not know is refused on reading | One command vocabulary (RA5), and the same names the interface already gives (PP10) |
| RR3 | **Reading is strict**:<br>- a file whose `format` is not the report's is refused;<br>- so is a `version` it does not know, an unknown field, a duplicate id, a mark or finding of a pass its profile does not have, and a proposal command it cannot read.<br>Each refusal is a code with the place in the file, and nothing is read in part. A finding citing a guideline the catalogue built in no longer publishes is read, and is stale (FI4) | RA4: the C++ server once took unknown keys as success. All or nothing, as the recovery copy's read is |
| RR4 | **Against the case now**:<br>- findings and marks are current, stale or orphaned by FI4's rule, from the text each was filed against. Orphaned ones are counted and listed apart (RA6);<br>- an open proposal is current when the digest of the case it was made against is the case's digest now, and stale otherwise, until made again (PP7). The digest replaces the document that PP2 compares, which a report does not hold;<br>- an accepted or rejected proposal keeps its status. An accepted proposal's revision (PP1) means nothing outside its session, so it is not written | RA6: "its proposals are checked again". A digest of the document, as the recovery copy's base is (R1), says whether the case is the one the proposal was made on, without holding the case again |
| RR5 | **Every proposal is kept**: open, accepted and rejected, with their notes. Opened again, an accepted one stays accepted and is never made again; a rejected one stays rejected. This amends RA6, which kept open proposals only | Decided by the user on 1 December 2026: the report is the record of what changed the case and what was turned down |
| RR6 | **Opening a report replaces the session's review**, asking first when the session's review has changes not saved to a report. It does so after closing an open proposal (PP8). The report's ids are kept, and the next ids follow them. The status says how many findings and proposals came back, and how many of them are stale or orphaned | Decided by the user on 1 December 2026: one review per case at a time |
| RR7 | **Saving**:<br>- **Save Review** writes to the report the review was opened from or last saved to. The first time, it asks for a path like Save Review As….<br>- **Save Review As…** asks for a path, `<case>.review.json` beside the case by default.<br>- The desktop writes whole or not at all (S3).<br>- The browser downloads `<case>.review.json` each time, and says "downloaded", as a case's save does.<br>Saving a review does not save the case, and saving the case does not save the review | RA6: beside the case. The case's Save (S1 to S6) is the model; the two files are saved apart because a review is not part of the argument |
| RR8 | **The review's saved state** is the review's revision (FI6) when it was last saved to a report or opened from one, as a document's saved state is its revision. It amends three rules:<br>- FI11 and PP11: the closing question asks only while the review has changes not saved to a report, and offers **Save Review** beside the case's Save.<br>- R3 as FI12 and PP11 amended it: a recovery copy is kept while the document or the review has changes not saved, and not merely while the review holds findings.<br>- The window's mark shows unsaved changes to the case. The status bar adds "review not saved" for the review's | A report that holds everything is what makes the question and the copy unnecessary; one saved-state rule for both files |
| RR9 | **The offer**: when the desktop application opens a case and `<case>.review.json` is beside it, it asks "A review of this case is beside it. Open it?". It asks after the recovery copy's question, and only when the session's review is then empty. The browser cannot see beside a file, so there it is Open Review… only | Decided by the user on 1 December 2026 |
| RR10 | **Export Review as Markdown…** is made by the interface, in the interface language, from the review answer: the case, the SCCG version and the reviewers; then, by node in the argument's order, each finding with its guideline ids and titles, problem, repair and status, each pass found clean, and the proposals that touch the node with their changes in words (PP10). Orphaned findings come last. It is written or downloaded as `<case>.review.md`. The Markdown is never read back | The core sends codes, not sentences. A readable report is a view; the JSON is the record |

### The codes (RR3, RR6)

| Code | When |
|---|---|
| AF-REPORT-001 | Not a review report: no `format`, or another one |
| AF-REPORT-002 | A version this build does not read |
| AF-REPORT-003 | Not valid JSON, or a field of the wrong type; the place is an argument |
| AF-REPORT-004 | An unknown field; its name and place are arguments |
| AF-REPORT-005 | An id given twice |
| AF-REPORT-006 | A proposal command this version does not know |
| AF-REPORT-007 | A finding or mark of a pass its node's profile does not have |
| AF-REPORT-008 | The review cannot be replaced: a proposal is open and cannot be closed |
| AF-REPORT-009 | The review, or the case, changed while the review was being saved: nothing was saved |
| AF-REPORT-010 | The report written did not read back: nothing was written (as S1 for the case) |
| AF-REPORT-011 | The file could not be read (said by the interface for a file the shell could not read) |

## The pieces

| Piece | Where |
|---|---|
| The report: written, read, checked, the commands by name, digests | `crates/af-review` |
| The review's saved state, `saveReview` (bytes), `openReview` (bytes), the rules of RR8 | `af-api` |
| Save and open dialogs for a review, the file beside a case, the offer | `af-desktop` |
| Download and file input for a review | `ui/src/core/` (web) |
| The File menu's items, the Markdown, the closing question's Save Review, the offer, the status | `ui/` |

## The goals

- [x] **G1.** `af-review` (RR1 to RR5):
  - the report written and read;
  - the fixture of its format and of every command's shape;
  - every refusal made to fire and made not to;
  - findings, marks and proposals current, stale and orphaned against a
    changed case.
- [x] **G2.** The core and the shells (RR6 to RR9):
  - the review's saved state, and the closing question's, the recovery
    copy's and the status's rules;
  - saving and opening in both shells;
  - the desktop's dialogs and its offer;
  - the bindings.
- [x] **G3.** The interface (RR6 to RR10):
  - File ▸ Save Review, Save Review As…, Open Review… and Export Review as
    Markdown…;
  - the questions and the status;
  - browser tests in both languages, and the desktop driven where the
    session allows.
