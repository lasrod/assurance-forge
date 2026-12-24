# Milestone 3, step 2: the evidence register

**Authority: plan.** This page says what the evidence register lists, where
a piece of evidence's location is read and written, and in what order it is
built. It is short-lived: when the last goal is done, what it decided is
folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and the mapping record, and this page is removed.

## The outcome

The Evidence tab of the bottom dock lists each piece of evidence in the
case: its identifier, what it says, what it cites, where it is, and what it
supports or challenges. Choosing a row shows its Solution on the diagram, and
selecting a Solution chooses its row. A Solution is given a location, which
is changed or cleared there, in one undo step each.

It is the second step of [milestone 3](milestone-3.md). The C++
application's evidence register (AF-ENG-008 in the
[capability matrix](../reference/cpp-capability-matrix.md)) is the reference
for behaviour; this step is the part of it the milestone names: "each piece
of evidence, its kind and location, and what it supports; located on the
diagram, given a location".

### Done when

1. Every node the view draws as a Solution (R1, R9) is one row, counter
   evidence included and marked as such; a file with none says so.
2. A row shows the identifiers of what it supports and of what it
   challenges, or that it is linked to nothing; what its reference cites; and
   each location it has.
3. Choosing a row shows its element as choosing a problem does (M4), opening
   the whole case when the package shown does not draw it; selecting a
   Solution on the diagram chooses its row.
4. A location is given, changed and cleared; the file stays valid and writes
   strictly; each is one undo step, and a refusal is a code.
5. It works in the desktop and the web application, in English and
   Japanese, with browser tests in Chromium, Firefox and WebKit.

### Out of scope

| Left out | Why |
|---|---|
| Owner, type, maturity, controlled environment and notes | SACM 2.3 has a field for few of them; the C++ application wrote `assuranceForge.evidence.*` tagged values. Decided with the assessments of step 3 (M3). The owner, and an approval status, came first (W112, #1416). The version and the date, which SACM 2.3 gives an `Artifact` (§12.7), are given in Element Properties since issue #671 (W53), and its name (§8.6), beside EV7's location, since issue #1362 (W100) |
| Adding, linking, unlinking and removing evidence from the register | The diagram does these (W4, W18, W37), and DATUM's table has no control in a cell |
| Opening a location, the canvas's link badge, the link in the SVG export | EV12: its own step, with a spike |
| Browsing for a file | The web application gets no path from a file input; a root for relative paths is decided with opening |
| The register's problems: evidence linked to nothing, evidence with no location, a Resource nothing cites | Step 4 |
| The claim–evidence pairings | Step 3 |
| A second location given on one piece of evidence | Every location a file holds is read, shown and changed; the editor gives only the first |

## What SACM says

Read on 29 November 2026 from SACM 2.3 clauses 11.9, 11.15, 11.16 and 12.1
to 12.14 (formal/23-05-08), and libSACM 0.5.0:

- **Evidence.** An `ArtifactReference` cites "artifacts that provide
  supporting evidence, context, or additional description" (§11.9) through
  `referencedArtifactElement:ArtifactElement[0..*]`; an `AssertedEvidence`
  makes it evidence for a Claim (§11.15), or against one with `isCounter`
  (§12.1). Which references are Solutions is the view's (R1, R9).
- **Its kind.** An `Artifact` has a `version` and a `date` (§12.7); "a
  diagram, a plan, a report" appear in its Semantics, with no attribute.
  There is no kind of evidence in SACM.
- **Its location.** "location: Base::MultiLangString (composition) - the
  path or URL specifying the location of the Resource" (§12.10). Only a
  `Resource` has one, and the machine-readable model (ptc/22-03-13) omits it;
  libSACM follows the text (`SetLocation`, `CreateResource::with_location`).
- **Artifact and Resource.** An `Artifact` and the `Resource` that holds it
  are joined only by an `ArtifactAssetRelationship`, whose meaning is its
  name (§12.1, §12.14). A reference may cite a `Resource` directly (§11.9).
  A `Resource` lives only in an `ArtifactPackage`, which is a root or in an
  `AssuranceCasePackage` or another `ArtifactPackage` (§12.2).
- **The samples.** Four files have an `ArtifactPackage`, holding only
  `Artifact`s (the OASC case 27, `oasc-ja` 26, the sanitized case 56,
  `sample` 2). None has a `Resource` or a `location`. 22 `ArtifactReference`s
  are reached by no relationship, drawn neutral (R11).

## Decisions

| | Decision | Why |
|---|---|---|
| EV1 | A row is a node the view draws as a Solution | R1 and R9 already say what a Solution is; deriving it again would drift |
| EV2 | Counter evidence is listed, one row each, and what it challenges is shown as challenged | Decided by the user on 30 November 2026. SACM calls it evidence (§12.1, `isCounter`) and GSN v3 §1:6.3.5 counter evidence; hiding it hides evidence against the case |
| EV3 | An `ArtifactReference` reached by nothing is not a row: it stays an AF-VIEW-003 problem | Decided by the user on 30 November 2026. R11: the file calls it neither evidence nor context. The C++ application listed it as evidence linked to nothing |
| EV4 | The columns: identifier; the evidence (its name, else its statement); what it cites; its location (truncating); what it supports and challenges | The facts the milestone names, each readable from the file with no convention of the editor's |
| EV5 | The evidence's kind is what its reference cites: the class and name of each `referencedArtifactElement` (an `Artifact`, a `Resource`, a term, an `href`, an id of nothing), or that it cites nothing. A type typed in by the user waits for the assessments' decision | Decided by the user on 30 November 2026. §12.7 has no kind; what is cited is what real files carry. The C++ application's `assuranceForge.evidence.type` and an `ArtifactGroup` were not chosen: a vendor tag other tools do not understand, and meaning read into groups made for other purposes |
| EV6 | A location is read from each `Resource` the reference cites directly, in the order cited, as T3 reads a text (L8 for an `ExpressionLangString`) | Decided by the user on 30 November 2026. What §11.9 and §12.10 state outright; reading through an `ArtifactAssetRelationship` would guess what a relationship whose meaning is its name means |
| EV7 | A first location is written to a new `Resource` the reference cites directly, with the location as its one value and an empty name, in the `ArtifactPackage` of the first `Artifact` the reference cites, else the file's first `ArtifactPackage`, else a new one in the first `AssuranceCasePackage` named as the interface says ("Evidence", 証拠). The existing citations are kept | Decided by the user on 30 November 2026. The fewest elements, standard SACM, and EV6 reads it back. A copied name would go stale (W12); a package is named by the frontend, as W40 names a glossary |
| EV8 | A `Resource` that several pieces of evidence cite is changed for all of them, and the row says which others cite it | It is one thing in the world (§12.10); a copy would fork it silently |
| EV9 | Clearing a location removes the `location`, never the `Resource` | The `Resource` may hold a description or properties written for it |
| EV10 | A location is typed in Element Properties of the selected Solution; Enter on a row moves the focus there | Decided by the user on 30 November 2026. DATUM's table is read-only; a row already selects its node (M4), and the field works from the diagram too |
| EV11 | The core sends rows in document order; the frontend sorts them | DATUM's table reports a sort and the product makes it; the order is presentation |
| EV12 | Opening a location is not in this step: it is a later step of its own, with a spike. **Replaced on 11 December 2026** by [clickable solutions](clickable-solutions.md) (CS1 to CS10, #1038): an `http` or `https` address opens, in four places; everything else stays text | Decided by the user on 30 November 2026. A location arrives inside a file the user may not have written; a local path handed to the system can run a program; a URL makes a request from the machine; the web application cannot open a local path. The C++ application opened whatever was written. Until then a location is shown in full and can be copied |
| EV13 | A crate of its own, `af-registers`, with the evidence in `evidence` and the edit in `edit` | `ARCHITECTURE.md` plans it; step 3 adds the pairings; it is built and tested without the rest |

EV2 to EV7, EV10 and EV12 become rows of the mapping record, with their
evidence, in the goals that build them.

## The pieces

| Piece | Where |
|---|---|
| The rows, their locations, the location's edit and its refusals | `crates/af-registers` (new), on `af-gsn`, `af-terms` and libSACM |
| The command and its undo step | `af-session` |
| The contract and the two shells | `af-api`, `af-wasm`, `af-desktop` |
| DATUM's table, wrapped | `ui/src/design/` |
| The Evidence tab, the location field, both languages | `ui/` |
| A sample with Resources, locations in two languages, a shared Resource, counter evidence and evidence that cites nothing | `testdata/sacm/evidence.sacm.xmi` |

## The goals

- [x] **G1.** Reading the evidence (EV1 to EV6, EV8): `af-registers`, the
      sample, the mapping rows, and `Core::evidence` through both shells. No
      interface, so it does not wait on DATUM. The rows are V1 to V4 of the
      mapping record; the sample is `testdata/sacm/evidence.sacm.xmi`.
- [x] **G2.** The Evidence tab, read-only, on DATUM's table, packed and
      wrapped: its columns, sorting, the empty case, choosing a row and
      selecting a Solution both ways, both languages, browser tests, and the
      sanitized case's rows in `verify`. The tab is `ui/src/panels/EvidencePanel.tsx`;
      a row is chosen by the canvas's selection, so the two cannot disagree; the
      sort is kept by the application while the tab is not shown; a row with
      nothing in the sorted column goes last in either direction. The browser
      tests are `ui/e2e/evidence.spec.ts`; `verify` captures the sanitized
      case's 64 rows (`app-8a`, `app-8b`).
- [x] **G3.** Writing a location (EV7, EV9): the edit, the session command,
      its refusals, a strict write and one undo step each. W45 and W46 of the
      mapping record, `af_registers::edit::set_location`, refused with
      AF-EVID-001 to 005; `Core::set_evidence_location` through both shells.
      With none named, the only `Resource` cited is the one changed. Clearing
      removes the value shown, empties it where removing it would move an id,
      and removes the location when nothing else in it reads. The frontend
      words the codes; the field comes with G4.
- [x] **G4.** The location field in Element Properties, Enter on a row, the
      note on a shared `Resource`; browser tests; the gap notes in
      `docs/standards/sacm-gsn-metamodel-gaps.md`. A Solution has an Evidence
      section: a field for each location it has, else one empty field, which
      writes to the first `Resource` it cites or to a new one; the others
      sharing a `Resource` named under its field; and what it cites. Enter or
      a double click on a row of the Evidence tab puts the focus in the first
      location, through another package's diagram too. The browser tests are
      in `ui/e2e/evidence.spec.ts`.
