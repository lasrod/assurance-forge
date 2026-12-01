# Milestone 4, step 3: review packets

**Authority: plan.** This page says what a node's review packet is, how the
core builds it from the catalogue and the case, how a person sees it and
copies it, and how a reviewer records that a pass of a node found nothing.
It is short-lived: when the last goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and the mapping record, and this page is removed.

It is the third step of milestone 4 in the
[plan for review and agents](review-and-agents.md). It builds RA2 (the core
builds a node's packet, deterministically, from the catalogue) and the packet
checks of RA4. It builds on the findings of
[step 1](milestone-4-findings.md) (FI1 to FI13) and on the proposals of
step 2 (PP1 to PP11, in
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-proposals)).

## The outcome

SCCG reviews one element at a time, against its profile's guidelines, with
the data its profile names. What a reviewer was given decides what a review
can say: a finding is a judgement on that data, and "nothing found" is only
meaningful against it. The **review packet** is that data, built by the core
the same way every time.

**Review packet…**, in Element Properties' Review section, shows the
selected node's packet:
- its profile and the catalogue's version;
- each pass with its question and guidelines;
- each data package with whether it is available, empty or not implemented,
  and what it holds;
- the pre-check results.

**Copy as JSON** puts the packet on the clipboard, so a user can give it to
their own agent by hand until milestone 5 connects one. A reviewer who has
worked through a pass and found nothing marks it **Nothing found**. Element
Properties then shows each pass of the node as having open findings, nothing
found, or not reviewed.

### Done when

1. The core builds the packet of any node with a profile. The packet has:
   - the profile, and its passes with SCCG's `review_pass_instruction`
     filled;
   - `review_pass_merge` and `when_unavailable`, verbatim;
   - each guideline whole, with its `distinguish_from` notes;
   - every package the profile names, under SCCG's field names, in the state
     SCCG's `available` rule gives it;
   - the node's pre-check results with their interpretation.

   Two packets of the same case, node, language and intent are equal.
2. A test holds every field the core sends to the catalogue's published
   names, and every package's state to the rule, on the samples.
3. Each package's carrier is a row of the mapping record, and a package with
   no carrier is `not_implemented` with its reason, never `empty`.
4. The packet is shown and copied as JSON in the desktop and the web
   application, in English and Japanese.
5. A pass of a node is marked as nothing found, and the mark is:
   - shown;
   - stale when the node changes;
   - refused while the pass has an open finding on the node;
   - removed when one is filed;
   - kept in the recovery copy.
6. The core checks a finding filed from a packet against it (RA4): the node
   is the packet's, and each guideline is in the pass named. No surface
   files from a packet until milestone 5.
7. There are browser tests in Chromium, Firefox and WebKit.

### Out of scope

| Left out | Why |
|---|---|
| Sending a packet to a model | RA1: only the user's own agent, over MCP, in milestone 5. Copying is the user's own act |
| Merging findings from several passes, and a review "incomplete" when a pass did not run | Milestone 5, where an agent runs the passes. A person files findings one at a time (FI2) |
| `withheld`, a package the user chooses not to share | Nothing to withhold until an agent reads the case. The state is understood when read back |
| A carrier for `EVIDENCE_BASIS`, `STANDARD_LINKS`, an element's `status`, `tags` or `notes`, or evidence's `artifact_type`, `owner` or `cited_section` | None is decided in the mapping record (V3, V17, V18). Each is reported as having no carrier, as SCCG's rule asks |
| A packet for a line, an ACP, or a node with no profile | SCCG reviews a selected element with a profile (V14) |

## What the C++ application did

Its `PrepareSccgReview` (`cpp` branch, `src/review/sccg/`) built one request
per pass, with the profile, the guidelines, the packages and the pre-checks
(AF-AI-006 of the [capability matrix](../reference/cpp-capability-matrix.md)).

Four of its corrections set the rules here:
- A missing package fell through to `not_implemented`, so a top goal's
  absent parent read as a gap in the tool, when it is a fact about the
  case: it is `empty`.
- Packages were sent under names the catalogue does not publish (`intent`,
  `review_items`), and so were read as empty.
- A package with a required field missing counted as available.
- A workaround sent `EVIDENCE_BASIS` available with every field empty.

The lesson is SCCG's own: build every package under its published names,
and let the rule decide its state.

## Decisions

| | Decision | Why |
|---|---|---|
| PK1 | **The packet** is built by `af-review` from the case's view, its document, the glossary, the evidence register, the review and the catalogue. It holds:<br>- the catalogue's `sccg_version` and `schema_version`;<br>- the node's SACM id, identifier and role;<br>- the profile's id and name;<br>- `when_unavailable` and each availability state's meaning, verbatim;<br>- `review_pass_merge`, verbatim;<br>- the passes, each with its id, question, guideline ids and `review_pass_instruction` with the question filled in. A profile without passes is one pass with no instruction;<br>- each guideline of the profile whole, as published, `distinguish_from` and `tool` included;<br>- the packages (PK2) and the pre-check results (PK4);<br>- the user's intent, if given.<br>It has no time and no sentence of the application's own. Its JSON is snake_case, as SCCG's names are | RA2. SCCG's tool contract, items 2, 4, 7, 10 and 11: the version, interpretations verbatim, packages under published names, `distinguish_from` in every pass, the instruction and the merge rule. Deterministic, so a test can hold it and two reviewers given the same case get the same packet |
| PK2 | **The packages**: every package in the profile's `required_data` and `optional_data`, in that order, each with its id, whether it is required, its state, and either its fields or, when `not_implemented`, a code saying why. Fields are SCCG's names and nothing else. The carriers are below, each a row of the mapping record (V20 onwards). Texts are read as the view draws them (T3) in the packet's language, which is the interface language. An element in a list is `element_id`, `element_type`, `text`. `element_id` is the SACM id, and `element_type` the `selectable_elements` name of its role (V10 to V12) | SCCG: "a tool must send its data under these names; data under any other name is not seen". The SACM id is the one identifier a case cannot share between two nodes |
| PK3 | **The state** is SCCG's rule applied to what was built: `available` when every required field is present and at least one field is populated; `empty` when nothing is populated; `not_implemented` when the case has no carrier (PK2's table), or when a required field could not be filled. `withheld` is never sent in milestone 4 | SCCG's `availability_states`; the C++ corrections |
| PK4 | **The pre-checks**: each of the catalogue's pre-checks whose `expected_data` holds the profile's selected-element package. Each has its id, guideline ids, `result_type`, `interpretation` verbatim, and its result: `candidate` (with the missing fields for `missing_fields` checks), `clear`, or `not_run` when an expected package is not implemented. An empty package is a fact about the case, so the check runs: a claim with no Strategy is what `check-explicit-strategy` looks for. They are the same checks the Problems panel lists (V15 to V19), run for this node | SCCG's tool contract, items 3 and 4; the C++ `status: candidate, clear, not_run` |
| PK5 | **A node with several parents or strategies**: `PARENT` is `not_implemented` for a node with more than one parent, `STRATEGY` for a claim with more than one Strategy below it, and `INHERITED_CONTEXT` when any ancestor has more than one parent. Each has the code `AF-REVIEW-019`, and none chooses one of several. Raised as [SCCG issue #28](https://github.com/lasrod/safety-case-core-guidelines/issues/28); the packet follows whatever SCCG publishes | Decided by the user on 1 December 2026: report it as not implemented, and raise an issue with SCCG if it needs a change there. It does: the three packages assume a tree |
| PK6 | **Shown and copied**: Element Properties' Review section has **Review packet…** for a node with a profile. It opens a dialog with:<br>- the node, the profile and the catalogue's version;<br>- the passes, each with its question, its guideline ids, the node's open findings in it and its mark (PK7);<br>- the packages, each with its name, required or optional, its state, and what it holds, or why it is not implemented;<br>- the pre-checks and their results;<br>- a **What to look at** field, which is the `USER_REVIEW_INTENT` package;<br>- **Copy as JSON**, which copies the packet exactly as the core built it.<br>The labels are translated; the packet's content is the case's and the catalogue's, and is not | Decided by the user on 1 December 2026: see it and copy it. A user can hand a packet to their own agent today, and nothing leaves the application but by the user's paste |
| PK7 | **Nothing found** is recorded per pass: a mark holds the node, the pass (none for a profile without passes), who marked it, when, the SCCG version and the node as it was (FI1's `filedAgainst`). It is:<br>- stale when the node changes, by FI4's rule;<br>- refused while the node has an open finding in that pass;<br>- removed when a finding is filed in that pass, the status saying so;<br>- removed by the reviewer when wanted.<br>Element Properties lists each pass of the node as open findings (*n*), nothing found, nothing found but stale, or not reviewed. A change to marks is a change to the review (FI6): it changes the review's revision, not the case's, and is not in Undo | Decided by the user on 1 December 2026: per pass. SCCG's `review_pass_merge` says a pass not completed is not one that found nothing, so the pass is the grain at which "nothing found" is true |
| PK8 | **The recovery copy** keeps the marks: the envelope's version 4 adds them, and an earlier build sets it aside (R7). Versions 1 to 3 are still read | One rule for the whole review (PP11) |
| PK9 | **A finding filed from a packet** is checked against it in the core (RA4): the packet's node and the finding's are the same, each guideline is in the pass the finding names, and the packet's SCCG version is the catalogue's. The checks are `af-review`'s, ready for milestone 5; the interface files without a packet, as before (FI3) | RA4: a finding counts only in its own pass. Step 1 left these checks for when there are packets |

### The carriers (PK2)

Each row becomes a rule of the mapping record's new section, "SCCG data
packages". "No carrier" is `not_implemented`. A field that is optional and
has no carrier is left out, which the availability rule allows.

| Package | Field | Read from |
|---|---|---|
| `SELECTED_*` | `element_id`, `element_type`, `text` | The node (PK2) |
| | `undeveloped` | The undeveloped mark (R3), for the packages that publish it |
| | `status`, `tags`, `notes` | No carrier |
| `PARENT` | all | The one node with a `SupportedBy` or `InContextOf` line to it, or for a challenge the node or line it challenges (a line names the node it leaves). `relationship_type` is `SupportedBy`, `InContextOf` or `Challenges`, as GSN names them. None (a top goal): `empty`. Several: PK5 |
| `CHILDREN` | `child_elements`, `relationship_types` | The nodes its `SupportedBy` lines reach, in the argument's order, then those that challenge it (`Challenges`): a challenge is part of what is below a claim, and SU guidelines ask whether challenges are visible |
| `DIRECT_CONTEXT` | `context_elements`, `assumptions`, `justifications` | The nodes its `InContextOf` lines reach, by kind; a term context (T4) is a Context |
| `INHERITED_CONTEXT` | `ancestor_context`, `ancestor_assumptions` | The Contexts and Assumptions of each ancestor up the `SupportedBy` lines, nearest first. PK5 when the ancestors are not one chain |
| `STRATEGY` | all | For a claim, the one Strategy its `SupportedBy` lines reach; otherwise its parent when that is a Strategy. `strategy_context` is the Strategy's `InContextOf` nodes. None: `empty`. Several: PK5 |
| `EVIDENCE_ITEM` | `element_id`, `element_type`, `text` | For evidence, the node itself. For any other node, `not_implemented`: one item per node is evidence's own package, and a claim's evidence is in `EVIDENCE_PATH` |
| | `location` | Its locations, as the evidence register reads them (V4) |
| | `version`, `date` | A cited `Artifact`'s, as V18 reads them |
| | `artifact_type`, `owner`, `status`, `cited_section` | No carrier (V3, V17, V18) |
| `EVIDENCE_PATH` | `path_elements`, `evidence_items` | The nodes on the `SupportedBy` paths from the node down to Solutions, in the argument's order from the node, as V16 walks them; the Solutions reached |
| `EVIDENCE_BASIS` | all | No carrier |
| `PROJECT_GLOSSARY` | `terms` | Each term of the glossary the packet's texts use (L1 to L4), as `term` and `definition` |
| `STANDARD_LINKS` | all | No carrier |
| `CHANGE_HISTORY` | `prior_findings` | The review's findings on the packet's elements, each with its id, guideline ids, status and problem |
| | `proposal_history` | The review's proposals whose changes name the packet's elements, each with its id, status and changes as the core gives them (PP10) |
| | `review_comments`, `baseline` | No carrier: a person's remark is a finding here, and the session keeps no baseline |
| `USER_REVIEW_INTENT` | `review_intent` | What the user typed in What to look at, or the caller's intent. No profile of SCCG 0.11.0 names this package, so it is sent only when an intent is given, after the profile's packages and as optional |

### The codes (PK5, PK7, PK9)

| Code | When |
|---|---|
| AF-REVIEW-019 | Not implemented: the node has several parents or strategies, or an ancestor several parents (PK5) |
| AF-REVIEW-020 | Not implemented: the case has no carrier for the package (PK2) |
| AF-REVIEW-021 | No packet: the node has no profile (V14) |
| AF-REVIEW-022 | Nothing found refused: the pass has an open finding on the node (PK7) |
| AF-REVIEW-023 | No such mark (PK7) |
| AF-REVIEW-024 | Filed from a packet: the finding's node is not the packet's (PK9) |
| AF-REVIEW-025 | Filed from a packet: a guideline is not in the pass named (PK9) |
| AF-REVIEW-026 | Filed from a packet: the packet is of another SCCG version (PK9) |
| AF-REVIEW-027 | Nothing found: a pass the node's profile does not have, or none named where it has passes (PK7) |

## The pieces

| Piece | Where |
|---|---|
| The data packages whole (fields, meanings), the availability states, `data_rationale` and `when_absent` parsed, and a catalogue refused whose profile names a package it does not publish | `crates/af-sccg` |
| The packet, its packages and states, the pre-checks for one node, the marks, the checks of a finding filed from a packet | `crates/af-review`; what evidence cites is read by `af-sccg`'s pre-checks, as V18 reads it (`cited`) |
| The mapping record's "SCCG data packages" rows | `docs/standards/sacm-gsn-mapping.md` |
| `packet(node, intent)`, `markNothingFound`, `removeMark`, the marks in `review`, the envelope's version 4 | `af-api`, both shells, the TypeScript bindings |
| Review packet…, its dialog, Copy as JSON, Nothing found, the passes in Element Properties | `ui/` |

## The goals

- [x] **G1.** `af-sccg` and `af-review` (PK1 to PK5, PK7, PK9):
  - the catalogue's packages whole;
  - the packet of each role's node on the samples, every field held to the
    catalogue's names and every state to the rule, PK5's three cases each
    tested;
  - the marks and their checks, and the checks of a finding filed from a
    packet, each code made to fire and made not to;
  - the mapping record's rows.
- [x] **G2.** The core and the shells (PK6 to PK8): `packet`, the marks in
  the review and their calls, the envelope's version 4 read and written, the
  wasm and desktop calls, the bindings.
- [x] **G3.** The interface (PK6, PK7):
  - Review packet… and its dialog;
  - Copy as JSON;
  - What to look at;
  - Nothing found and its removal;
  - the passes in Element Properties;
  - browser tests in both languages, and the desktop driven where the
    session allows.
