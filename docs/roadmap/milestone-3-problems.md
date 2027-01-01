# Milestone 3, step 4: the full problem list

**Authority: plan.** This page says which problems the registers and the
glossary raise, how the diagram marks problems, how the Problems panel
filters them, and in what order it is built. It is short-lived: when the last
goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

**Amended on 15 December 2026** by the [filters plan](problem-filters.md):
PF1 to PF5 replace the source filters of PL8, and PF6 and PF7 remove
AF-REG-004 and with it PL2: SCCG's EV.1 pre-check reports a claim with
nothing under it, and GSN's AF-GSN-037 a counter goal.

## The outcome

The problem list gains three sources: the evidence register, the glossary,
and the claims and evidence (CSE) register, the last only while a user has
its tab on. Their problems are mostly information: what is missing is
information, and what contradicts itself is a warning. The panel filters by
severity and by source, each user's filters kept as the layout is. The
diagram marks each node that has an error or a warning the filters show, and
clicking the mark chooses that problem in the Problems panel.

It is the fourth step of [milestone 3](milestone-3.md), after the glossary
([step 1](milestone-3-terminology.md)), the evidence register
([step 2](milestone-3-evidence.md)) and the CSE register
([step 3](milestone-3-cse.md)), which each left their problems to this step.
The problem list of milestone 1 ([its plan](milestone-1-problems.md), P1 to
P8) is what it extends. The C++ application's problem list and attention
model (AF-METH-001 in the
[capability matrix](../reference/cpp-capability-matrix.md)) is the reference
for behaviour.

### Done when

1. The evidence register, the glossary and the CSE register raise the
   problems of the table below, each a code with its arguments (P5), worded
   in English and Japanese, and listed in the Problems panel.
2. While the Claims and evidence tab is off, no CSE problem is listed or
   counted anywhere (CS11), and turning it on or off changes the list at
   once, with no edit; a case with no glossary raises no glossary problem.
   The list is the same in either interface language.
3. Each node with an error or a warning the panel's filters show has a mark
   in its worst severity; turning a kind off takes its marks away; clicking
   a mark chooses that problem in the Problems panel, opening the panel.
4. The panel filters by severity and by source, each with its count; the
   filters stay as each user left them; the tab and the status bar keep
   counting the whole list (P8).
5. It works in the desktop and the web application, in English and
   Japanese, with browser tests in Chromium, Firefox and WebKit.

### Out of scope

| Left out | Why |
|---|---|
| Dismissing or ignoring a problem, one occurrence of a term included | Decided by the user on 30 November 2026 (PL7). A case is its SACM files; the C++ application kept ignored terms in a side file |
| Marks for information, and marks on lines | PL4: the diagram marks what needs action; a problem about a line marks the nodes it names |
| A problem about an assessment (owner, status, an assessment whose subject is gone) | M3: there are no assessments yet. The C++ application's one register problem, `RegisterAssessmentOrphaned`, was of its own stored assessments |
| Repairs for the new problems | The registers and the Glossary tab edit what they report. A repair is added where a problem has one obvious fix, in a later step |
| Text search in the panel | Not asked for. The panel's list is the problem list of one case |
| The SCCG catalogue's checks | Step 5 |

## What the C++ application did

Read on 30 November 2026 from the `cpp` branch (`src/core/problems/`,
`src/ui/panels/problems_panel.cpp`, `src/ui/gsn/gsn_badges.cpp`, and the
sources that report through them):

- **Marks.** One badge per node, centred on its top edge, coloured and
  shaped by the node's worst problem (error a cross, warning "!", information
  "i"), with no count. Its tooltip gave the number of problems and the worst
  one's message; a click selected that problem in the panel, opened it and
  reset the filter to All. Lines had no problem mark. Problems with no
  element, and those of import and export, marked nothing.
- **Filters.** One row of exclusive buttons with counts: All, Validation,
  Review, Warnings, Info. There was no text search, no sorting and no
  grouping.
- **No attention state.** Nothing was marked seen, acknowledged or dismissed.
  A problem went when what it reported was fixed. The one exception was an
  ignored term occurrence, kept per project in
  `analysis/ignored-terminology.af.json`.
- **Terminology.** `TerminologyTermMissingValue` (error),
  `TerminologyTermDuplicateDefinition` (warning, the same value and
  description), `TerminologyTermMissingDescription` (warning),
  `TerminologyTermMissingCategory` and
  `TerminologyTermMissingExternalReference` (information),
  `TerminologyAmbiguity` (warning, a text with several meanings), and
  `TerminologyUndefinedAcronym` (warning: two or more characters, all
  capitals, digits, `_` or `-`, matched by no term).
- **Registers.** One problem, `RegisterAssessmentOrphaned`, for a stored
  assessment whose subject had left the argument. It did not depend on the
  CSE tab being shown.

## Decisions

| | Decision | Why |
|---|---|---|
| PL1 | Three sources join the four of P1, in this order after them: **Evidence**, **Glossary**, **Claims and evidence**. Each is derived at every revision from the view and the document, as the others are | The registers and the glossary read the same view (EV13, L4, CS10); P6 puts the argument's own sources first |
| PL2 | The CSE source is computed only while the user has the Claims and evidence tab on: the frontend tells the core, as a setting of the session, never of the file. While it is off, its problems are in no list or count. Changing the setting derives the list again at the same revision, and the frontend reads it again | CS11: nothing names the register while it is off. Filtering in the frontend would leave the core's counts (P8) naming it. The list is kept once per revision today, so a setting that changes it must make it again |
| PL3 | Severity: what is missing is information; what contradicts itself, or cannot be read as the user meant, is a warning; none of these is an error. The rules are the table below | Decided by the user on 30 November 2026. A register's gaps are not defects in the argument, and the C++ application's warnings for them were noise on cases that keep no such records |
| PL4 | The diagram marks each node with an error or a warning, and since 24 December 2026 (#1595, decided by the maintainer) each ACP's description with one, beside its square on the side its label is not: on a node, one mark on the top right corner of its shape (on an ellipse or a circle, on its curve there), 16 px on screen from 50% and nearer, shrinking to 8 px by 25% so that far out it does not cover the nodes, in the node's worst severity, as the panel marks it (a cross in a circle for an error, a triangle for a warning). A problem the panel's filters show marks the nodes it names that the diagram draws, so turning a kind off takes its marks away; information marks nothing; lines have no mark. The mark covers no GSN notation: a public node's decorator (#1022) and a defeated node's cross (#1035), which reach the same corner, each keep 2 px from its ink, and the mark gives way, down the outline above the middle of the side or else up from the corner, clear of an away element's letter, of the middle of the side, where a line of context arrives, and of every line that meets the node, as the layout draws it; the cross is never shortened | Decided by the user on 30 November 2026. The C++ application's shapes. Its place, the middle of the top edge, covered the arrowhead of the line of support that arrives there; the top right, on the curve of a round shape, was confirmed by the user on 30 November 2026. Information marks would cover a case that records no locations. Following the filters was decided by the user on 30 November 2026: a case with many warnings of one kind (the large case's 162 SACM-MULT-001) covered the diagram, and the filters are how a user quiets a kind |
| PL5 | Clicking a mark chooses the node's worst problem the filters show in the Problems panel (the first in list order), and opens the panel; pointing at it shows how many there are and that problem's words, with the stand-in the glossary uses until DATUM has a tooltip anchored at a rectangle | A mark is only of what the panel shows (PL4), so the problem it chooses is always in the list; the C++ application reset its filter to All instead |
| PL6 | The marks are drawn by the canvas over the layout's geometry, from the node's bounds; they are not in the SVG export | The export is the argument, and a problem is the editor's state at a revision. The layout makes the geometry once; a mark adds none to it |
| PL7 | A problem cannot be dismissed. It goes when what it reports is fixed; filters hide whole kinds | Decided by the user on 30 November 2026. Every user sees the same list for the same file, and nothing outside the file is kept about it |
| PL8 | The panel filters by severity (errors, warnings, information) and by source: argument (GSN), file (SACM and read), diagram, evidence, glossary, and claims and evidence while that tab is on. Each is a toggle with its count of the whole list; all are on at first. A source is offered while it has problems or is off. The choice is the user's, kept as the layout is, as what is turned off | Decided by the user on 30 November 2026. Two filters combine, which one row of exclusive buttons could not. Source names say where to look, not which crate found it |
| PL9 | The tab's title and the status bar count the whole list, whatever the filters (P8). While a filter hides some, the panel says how many it shows of how many; the status bar counts hidden errors and warnings across that same list, including ones with no diagram mark, and opens the panel | One count everywhere; a hidden problem is not a fixed one |
| PL10 | Glossary problems are raised only in a case with a glossary: a term, or a `TerminologyPackage` of its own though it is empty (decided by the maintainer on 27 December 2026, #1804; until then, only one with a term). A case with no glossary at all has none | A case that keeps no glossary is not asked to. Without one, every capitalised word would be an undefined acronym |
| PL11 | Evidence linked to nothing is reported once, by the evidence register. The CSE register's "evidence for nothing" is that problem, and is not raised twice | One fact, one problem. The evidence register is always on, so the problem does not wait for the CSE tab |
| PL12 | The list does not depend on the interface language: a rule that reads text reads every language's value of it | PL7: every user sees the same list for the same file. T3 falls back to another language's text, so "none in this language" is not "none" |
| PL13 | A problem about a term (AF-GLOS-001, AF-GLOS-002) offers **Open in Glossary** above the list while it is chosen, which opens the term there as a term on the canvas does (L5). Choosing it, or one about a `Resource` (AF-REG-003) or an `Artifact` (AF-REG-005), selects nothing, as the diagram draws none of them; any other shows the first node it names (P7) | The term is fixed where it is edited. Opening it on choosing would take the dock from the list as the arrows pass it, so it is an action, as a repair is |

### The rules (PL3)

| Code | Source | Severity | Raised when | Names |
|---|---|---|---|---|
| AF-REG-001 | Evidence | Warning | A node drawn as a Solution supports and challenges nothing (V2 is empty), and is the source of no relationship in the file, drawn or not, itself or through an away solution that cites it (V32; modular plan MX20, M5): it is evidence for nothing | The node |
| AF-REG-002 | Evidence | Information | A piece of evidence has no location: its reference cites no `Resource` with a location (EV6) and no other document (`href`) | The node |
| AF-REG-003 | Evidence | Information | A `Resource` that nothing in the file refers to, by any reference libSACM knows (an evidence's citation, an `ArtifactAssetRelationship`, a tagged value), under the conditions of AF-REG-005 (W52, #1407, #1409) | The `Resource`, by its name when it has one |
| AF-REG-005 | Evidence | Information | An `Artifact` that nothing in the file refers to, as AF-REG-003 asks of a `Resource` (#1380), that takes no part in how modules link: no citation, held by a plain `ArtifactPackage`, in no interface or binding at any depth, and in no package one names; and that no other file may cite unseen: none in a file that names anything by an `href`, into another file or an `XPointer` into itself; an interface or binding naming nothing by an `href` links none (W103) | The `Artifact`, by its name when it has one |
| AF-GLOS-001 | Glossary | Warning | Two or more terms have the same text (L2), so an occurrence of it (L3) could be any of them. One problem per text | Every term with that text |
| AF-GLOS-002 | Glossary | Information | A term has no definition in any language: its `description` is empty or absent (L2, PL12) | The term, by its label, else its id |
| AF-GLOS-003 | Glossary | Information | A node's statement, in any of its languages, has an acronym that no term's text is and no occurrence (L3) covers and no term too long to be looked for (over 1,000 characters) contains: a run of two or more ASCII capital letters, digits, `_` and `-`, with at least one letter, not beginning or ending with `_` or `-`, and with no other letter or digit on either side, Han, hiragana and katakana excepted; but not the number of a document of the case, which the name of an `Artifact` or a `Resource` has: its last part after a `-` two digits or more, or a digit with a version after it, which is then part of the number (`FIT-07`, `CL-4.2`: a document `SIL-2.1` leaves the level `SIL-2` to be defined, #1804). A last part of two digits or more is no level, so it is the document whatever version follows: a document `FIT-07.1` is also what `FIT-07` and `FIT-07.2` name; one digit alone must be followed by the document's own version (`CL-4.2`, not `CL-4.3`) | The node, and the word |
| AF-REG-004 | Claims and evidence | Information | A node drawn as a Goal has no `SupportedBy` line from it and is not marked undeveloped: a claim with no evidence and no argument below it. A challenge, and context, are not support, nor is a defeated line (DF4 of the challenges plan, 9 December 2026) | The Goal |

- AF-REG-001 is a warning, not information: the file says the node is
  evidence, and it is evidence for nothing, which cannot be what was meant.
  An `ArtifactReference` that the file does not call a Solution and that
  nothing reaches stays AF-VIEW-003 (EV3).
- AF-REG-002 counts an `href` as a location: it says where the evidence is,
  in another document.
- AF-REG-003 is information because clearing a location keeps its `Resource`
  (EV9), which may hold a description of its own. It offers the
  `Resource`'s removal as its repair (W52, issue #674), refused while
  anything refers to it or to what it holds.
- AF-REG-005 is AF-REG-003 for an `Artifact` (#1380, decided by the
  maintainer on 18 December 2026, point 5): removing a Solution never
  removes what it cites, which another Solution may cite too (W101), so an
  `Artifact` the last citer leaves is reported, with its removal as the
  repair (W103), refused as W52's is. Information, as AF-REG-003. It takes
  the next code never used: AF-REG-004 was retired (#1329) and is not
  reused. It says what this file knows: "Nothing in this file cites the
  artifact …", never that nothing cites it, as another file may cite it
  by reference, which is not read from here (modular-files SF5). Its
  repair's status adds that such a file then names nothing. A file that
  names anything by `href` raises none: into another file, or an `XPointer`
  into itself, which libSACM never evaluates; nor does an `Artifact` that
  takes part in how modules link: a citation, one in an interface or
  binding, or one in a package an interface or binding names (W103,
  AF-EVID-015). An interface Make Public writes
  in the same file links none, so a one-file modular case keeps it. AF-REG-003
  follows the same rule for a `Resource` (W52, AF-EVID-016, #1407, #1409).
- AF-GLOS-003 is the C++ application's rule, but information, as a guess.
  Each word is reported once per node. A word that is the GSN identifier of
  a node of the case ("G1") is not an acronym. Full-width letters are not
  read: a Japanese statement's ASCII acronym is found between its kana and
  kanji ("ASIL-Dを満たす" gives `ASIL-D`).
- AF-REG-004 is the CSE register's question: a claim no evidence or
  sub-argument answers. An undeveloped Goal says so itself (GSN3-CORE-009).
  A Goal whose only support is a Strategy with nothing below it is not
  reported here: the Strategy is, as AF-GSN-008. Whether evidence is reached
  further down is the SCCG catalogue's review (step 5), not this rule's.
  An away goal is not reported, nor a node of another package drawn in the
  one shown: an away goal is supported in the module it cites, and nothing
  goes under it here (AF-GSN-014; modular plan MX20, M5).

## The pieces

| Piece | Where |
|---|---|
| The rules of the evidence register and the CSE register | `crates/af-registers` (`problems`) |
| The glossary's rules | `crates/af-terms` |
| The new sources joined into the list, and the CSE setting | `crates/af-problems`, `af-api` |
| The setting through both shells | `af-wasm`, `af-desktop` |
| The words, the filters, the marks | `ui/` |
| A sample with each problem | `testdata/sacm/problems-registers.sacm.xmi` |

## The goals

- [x] **G1.** The new problems (PL1 to PL3, PL10 to PL13): the rules of
      the table in the core, the CSE setting through both shells and the list
      made again when it changes, their words in both languages, and their
      rows in the Problems panel. The sample, and tests that each rule fires;
      that a case without a glossary, and a session with the tab off, raise
      none; that turning the tab on and off at one revision changes the
      list; and that the list is the same in both languages.
- [x] **G2.** The filters (PL8, PL9): severity and source toggles with
      counts on DATUM's parts, kept per user; the panel's "showing n of m";
      browser tests in three browsers.
- [x] **G3.** The marks (PL4 to PL6): drawn on the canvas, pointed at and
      clicked; in the dark theme; at small zoom; in `verify`'s captures; the
      desktop.
