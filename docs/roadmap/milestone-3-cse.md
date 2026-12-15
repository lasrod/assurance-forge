# Milestone 3, step 3: the CSE register

**Authority: plan.** This page says what the CSE register lists, what a row
is about, where its assessment will be kept, and in what order it is built.
It is short-lived: when the last goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and the mapping record, and this page is removed.

**Amended on 15 December 2026** by the [CSE assessment plan](cse-assessment.md):
CA-2 replaces CS1 and CS5 (a row is a claim), CA-4 replaces CS7 (a row
selects its Goal in its module), CA-7 replaces CS8 in part; and by the
[filters plan](problem-filters.md), PF7, for CS11's last sentence.

## The outcome

An optional tab of the bottom dock lists each pairing of a claim with the
evidence for or against it: the claim, the evidence, whether the evidence
supports or challenges the claim, the Strategy it supports through, the
assurance claim points (ACPs) of the pairing's relationship, and the other
pairings that share that relationship. Choosing a row selects the pairing's
line on the diagram, and selecting that line chooses its row.

The register comes from a practice that few cases follow, so it is never
pressed on anyone (CS11). It is off until a user turns it on from View ▸
Panels, and while it is off nothing in the interface, the problem list or a
file says anything of it.

It is the third step of [milestone 3](milestone-3.md), on DATUM's table and
on the evidence register of [step 2](milestone-3-evidence.md). The C++
application's CSE register (AF-ENG-009 in the
[capability matrix](../reference/cpp-capability-matrix.md)) is the reference
for behaviour. As M3 decided, this step is read-only. It decides where an
assessment will be kept, and builds no editing of one.

### Done when

1. Each pairing of a piece of evidence (V1) with a claim it supports or
   challenges (V2) is one row, counter evidence marked as against; a file
   with none says so.
2. A row shows its claim and its evidence, by identifier and by what they
   say; the Strategy it supports through; the identifiers of the ACPs of
   its relationship; and the other pairings of that relationship.
3. Choosing a row selects its line, opening the whole case when the package
   shown does not draw it; selecting the line on the diagram chooses its row.
4. It works in the desktop and the web application, in English and
   Japanese, with browser tests in Chromium, Firefox and WebKit.
5. Where an assessment will be kept is in the mapping record, marked as
   decided and not built, with what it leaves open.
6. The tab is off until a user turns it on from the View menu, and stays as
   each user left it; while it is off, no tab, menu label, problem or count
   names it, and opening and saving a file leave it as it was.

### Out of scope

| Left out | Why |
|---|---|
| Editing an assessment: owner, criteria, status, notes | M3: read-only first. CS8 decides where it will go; what an assessment holds, and the status's carrier, are decided when it is built |
| Adding, linking or unlinking evidence from the register | The diagram does these (W4, W18, W37), and DATUM's table has no control in a cell |
| Adding an ACP from the register | The line's menu does it (W33 to W36); choosing a row selects the line |
| The C++ application's project-file assessments and their import | A case is its SACM files (Phase 0) |
| The register's problems: a claim with no evidence, evidence for nothing | Step 4 |

## What SACM and GSN say

Read on 30 November 2026 from SACM 2.3 §11.10, §11.13 to §11.15
(formal/23-05-08), libSACM 0.5.0, GSN v3 §1:5, and the reading rules of the
mapping record:

- **A pairing.** An `AssertedEvidence` makes `ArtifactReference`s evidence
  for what it targets, such as a `Claim` (§11.15). With `isCounter` set
  (§11.13) it is evidence against that target. The view draws it as
  `SupportedBy` from the target to each source (E3), or as a challenge from
  each source to the target, a node or a line (E5).
- **Through a Strategy.** A Solution under a Strategy is a source of an
  `AssertedInference` whose `reasoning` is the Strategy (E1): the claim it
  supports is the inference's target, and the inference is the relationship
  every premise of the Strategy shares. A `reasoning` on an
  `AssertedEvidence` is not drawn (E8).
- **Shared relationships.** A relationship has `source[1..*]` and
  `target[1]` (§11.13), so one relationship can carry several pairings:
  several pieces of evidence for one claim, or the premises of one Strategy.
  Whatever is said about the relationship is said about all of them.
- **An assessment.** SACM 2.3 has no assessment. Every `Assertion`, each
  asserted relationship among them, has `metaClaim:Claim[0..*]` (§11.10):
  claims about the assertion, which the editor already reads and writes as
  ACPs on a line (E11, W33 to W36). GSN v3 §1:5 puts an ACP on the line
  between a goal and its solution to argue confidence in that evidence. An
  `Assertion`'s `assertionDeclaration` (§11.10) is `asserted`,
  `needsSupport`, `assumed`, `axiomatic`, `defeated` or `asCited`.
- **What GSN refuses.** An ACP is not on a challenge (W33, AF-EDIT-029), so a
  counter pairing has no ACP.

## Decisions

| | Decision | Why |
|---|---|---|
| CS1 | A row is a pairing of a piece of evidence (V1) with what it supports or challenges (V2): each `SupportedBy` line ending at a Solution, and each challenge line starting at one | Decided by the user on 30 November 2026. The view's lines say what a file's relationships mean (E1 to E5); deriving pairings from the relationships again would drift from what the diagram draws |
| CS2 | Counter evidence is listed, marked as against, and what it challenges, a node or a line, is its claim | Decided by the user on 30 November 2026. As EV2: SACM calls it evidence (§11.13) and GSN v3 §1:6.3.5 counter evidence; hiding it hides evidence against the case |
| CS3 | A Solution under a Strategy pairs with the inference's target, the Goal, and the row names the Strategy it supports through | §11.13: what a relationship supports is its target; the Strategy is its reasoning (E1). A Goal is what is claimed; the Strategy is how |
| CS4 | A row's subject is the relationship that carries its pairing. Rows that share a relationship each name the others | Decided by the user on 30 November 2026. What is judged is the support, and one relationship can carry several pairings (§11.13). The C++ application did the same |
| CS5 | The columns: claim (identifier, then its name or statement); evidence (identifier, then its name or statement); for or against, with the Strategy; the ACPs of its relationship, which the diagram draws on the relationship's first line; the pairings it shares its relationship with | What a reader needs to find and judge the support, each read from the view with no convention of the editor's |
| CS6 | The core sends the rows in document order; the frontend sorts them | As EV11 |
| CS7 | Choosing a row selects its line, the one ending at its evidence; selecting a line on the diagram chooses its row | Decided by the user on 30 November 2026. The line is the support being judged, and Element Properties shows its relationship and the canvas its ACPs |
| CS8 | An assessment, once editable, is a confidence `Claim` in the `metaClaim` of the pairing's relationship: an ACP on its line, written as W34 writes one. This step shows each pairing's ACPs and builds no editing | Decided by the user on 30 November 2026. Standard SACM (§11.10) and GSN v3 §1:5, read by any SACM tool and already written by the editor. The C++ application's `assuranceForge.cse.*` tagged values were not chosen: other tools keep them without understanding them |
| CS9 | The tab is named "Claims and evidence" (主張と証拠), and its register the CSE register in the documents | A reader of the tab need not know the abbreviation |
| CS10 | The pairings are read by `af-registers` (`cse`), beside the evidence, from the same view | EV13: the crate holds the registers. The two registers answer different questions of one line: the evidence register says what a line reaches (V2), a Strategy for a Solution under one; the CSE register says what is claimed, the Goal above that Strategy (V6) |
| CS11 | The register is optional and off by default. View ▸ Claims and evidence turns it on and off for the user, remembered as the layout is, in the user's own settings and never in a file. While it is off there is no tab, and nothing else names it: no problem, count or prompt. It writes nothing to a file; an assessment is written only when a user writes one, as an ACP (CS8), which is plain GSN. Problems that only this register raises, if step 4 adds any, show only while it is on.<br>**Amended on 4 December 2026**: View ▸ Panels lists every panel, Claims and evidence among them, and the "Optional panels" section is gone. A panel checked is in its dock with its tab, whichever tab is chosen and whether or not its dock is open; unchecked, it is removed, tab and rail, and checked again it comes back in its dock, shown and chosen. Each panel's on or off is kept per user as the layout is, never in a file; Claims and evidence is off until the user turns it on, the others on, and a user who had turned it on keeps it on. Opening something in a panel that is off (a term, a finding, a problem) turns it on. The diagram is the centre, not a panel, and cannot be removed | Decided by the user on 30 November 2026: the CSE register comes from a standard that few cases follow, and must not feel enforced on those that do not. A setting of the case would be stored in the case, and so imposed on everyone who opens it. Amended by the user on 4 December 2026: "The view list is now based on which panels that are currently highlighted and viewed. Normally the view list in the menu would be used to fully remove panels. I think we should change that and allow hiding panels fully. Then the 'optional panels' are also becoming unnecessary and instead the 'Claims and Evidence' should just be off by default." |

CS8 leaves four things to the step that builds it, recorded in the mapping
record with it:

- What an assessment's status is, and where it goes: the confidence Claim's
  `assertionDeclaration` is the nearest standard carrier, but reading
  `needsSupport` or `defeated` as an assessment status would be a mapping of
  its own.
- Where an owner goes: SACM 2.3 has a `Participant` (§12.13), joined to an
  argument element by nothing standard.
- How a counter pairing is assessed: GSN puts no ACP on a challenge (W33).
- How pairings through one Strategy are told apart: they share the
  inference, and so its ACPs (CS4).

## The pieces

| Piece | Where |
|---|---|
| The pairings, from the evidence rows, the view's lines and its ACPs | `crates/af-registers` (`cse`) |
| The contract and the two shells | `af-api`, `af-wasm`, `af-desktop` |
| The CSE tab, both languages | `ui/` |
| A sample with a relationship carrying several pairings, a Solution under a Strategy, an ACP on an evidence line, and counter evidence of a node and of a line | `testdata/sacm/cse.sacm.xmi` |

## The goals

- [x] **G1.** Reading the pairings (CS1 to CS4, CS10): `af-registers::cse`,
      the sample, the mapping rows, and `Core::cse` through both shells. No
      interface. The mapping record gains the reading rows and CS8's rule,
      marked decided and not built, with what it leaves open. The rows are V5
      to V9; the sample is `testdata/sacm/cse.sacm.xmi`.
- [x] **G2.** The CSE tab (CS5 to CS7, CS9, CS11), on DATUM's table: off by
      default and turned on from the View menu, remembered per user; its
      columns, sorting, the empty case, choosing a row and selecting a line
      both ways, both languages, browser tests, the desktop, and the
      sanitized case's rows in `verify`.
