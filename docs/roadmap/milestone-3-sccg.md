# Milestone 3, step 5: the SCCG guideline catalogue

**Authority: plan.** This page says how the Safety Case Core Guidelines (SCCG)
catalogue is loaded and shown, which deterministic checks it brings to the
problem list, and in what order it is built. It is short-lived: when the last
goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and the mapping record, and this page is removed.

Review against the catalogue, by a person or by the user's own AI agent, is
the next two milestones' ([its plan](review-and-agents.md)); this step is the
catalogue they read.

## The outcome

The application carries SCCG 0.11.0, read from the catalogue's one published
file. A **Guidelines** tab of the bottom dock browses its 45 guidelines by
category and by element role, each with its rule, rationale, review prompts,
examples, repair and the guidelines it is told apart from. Element Properties
shows the selected node's review profile and the guidelines it is reviewed
against. SCCG's five deterministic pre-checks run on the case without any
model and list their candidates in the Problems panel, as information. The
catalogue's attribution and licence are shown where it is.

It is the fifth step of [milestone 3](milestone-3.md). The C++ application's
loader (AF-METH-002 in the
[capability matrix](../reference/cpp-capability-matrix.md)) is the reference
for what the contract requires; its interface never got past a picker of
guideline ids.

### Done when

1. The catalogue is SCCG 0.11.0 (`schema_version` 3.1.0), read from
   `dist/sccg.full.json` of the submodule pinned to its release, and a
   catalogue of another contract major is refused.
2. The Guidelines tab lists every published guideline by category and by
   element role; choosing one shows all it says; a retired guideline is not
   listed, and its id is named by what replaced it.
3. Element Properties shows the selected node's element role, its review
   profile and that profile's guidelines, or that SCCG has no profile for it.
4. The five pre-checks run at every revision, each as its `fires_when` says
   and only where the case has the data it reads, and their candidates are
   listed as information with their guideline ids.
5. The attribution (CC BY 4.0, its copyright and link) is shown in the
   Guidelines tab, and in the repository's third-party notices.
6. It works in the desktop and the web application, in English and
   Japanese, with browser tests in Chromium, Firefox and WebKit.

### Out of scope

| Left out | Why |
|---|---|
| Review: findings, proposals, a reviewer person or agent | Milestones 4 and 5 ([plan](review-and-agents.md)) |
| Translating the catalogue's content | SCCG is published in English only. The tab's own words are translated; the guidelines are shown as published |
| The catalogue's suggested checks, markers and thresholds beyond the pre-checks | `tool.suggested_checks`, `tool.markers` and `tool.thresholds` are prompts to look, not findings; they go to a reviewer with the guideline (milestone 4) |
| Choosing or loading another catalogue | One catalogue, built in. A later version arrives by moving the submodule |
| Authoring guidance while writing | `authoring_guidance` is for an agent writing an argument (milestone 5) |

## What SCCG says a tool does

Read on 30 November 2026 from SCCG 0.10.0, and checked against 0.11.0, whose only change is AR.2's pre-check (SG1) (`tool-integration.md`, `docs/`,
`schemas/`, and `dist/sccg.full.json`):

- **One file.** `dist/sccg.full.json` is sufficient on its own and carries
  every key of the per-concern files. A tool checks the contract's major
  version only.
- **Roles, not notations.** Each GSN element maps to one `element_role`:
  Goal `claim`, Strategy `strategy`, Solution `evidence`, Context `context`,
  Assumption `assumption`, Justification `justification`, a counter claim
  `challenge`. The role chooses the one `review_profile`, with no user
  choice. An undeveloped element keeps its role: its packages carry an
  `undeveloped` field, which the pre-checks read.
- **Retired guidelines.** AR.3, SU.9 and RD.6 are retired, each with what
  replaced it. They are never cited.
- **Pre-checks** are deterministic candidates with an `interpretation` to
  carry with them. A check that answers another question than its
  `fires_when` must not use its id.
- **Credit.** The catalogue is CC BY 4.0, © 2026 Jesper Brännström: credit,
  a link to the licence, and changes indicated.

## Decisions

| | Decision | Why |
|---|---|---|
| SG1 | The submodule moves to the tag `0.10.0` (97bd90b), made on 30 November 2026; then to 0.11.0 (6309510), released the same day, which narrows AR.2's pre-check to sub-claims as V15 already read it. Its contract is 3.1.0 still. Amended 19 December 2026 (G7 of [the 0.12 plan](sccg-0.12.md)): the submodule's `dist/sccg.full.json` must be the attested release file of the tag at its gitlink; `cargo xtask sccg-verify` verifies it in CI, and `testdata/sccg/release/` records the release's `SHA256SUMS` and `manifest.json` for the offline tests | Decided by the user on 30 November 2026. A tag is what a review record can cite |
| SG2 | `af-sccg` builds the catalogue in, from the submodule's `dist/sccg.full.json`, at compile time. It reads it once and refuses a contract major other than 3, and what the C++ loader refused: a profile without exactly one `selected_element` package, passes that do not partition their profile, a `review_pass_instruction` without `{question}` once, no `retired_guidelines`, a guideline both retired and published, a retirement or a `distinguish_from` naming an unknown id. A refusal fails the build's tests, not a user's session | A pure crate does no I/O; built in, it works offline in both shells. 232 KB. The C++ application's release packages once shipped without the catalogue; built in, they cannot |
| SG3 | A node's role is read from the view by SCCG's own table: its kind, and for a counter goal (a Goal drawn with a challenge line from it) `challenge`. Counter evidence (a Solution that challenges) keeps `evidence`, whose packages it fills; SCCG lists only the counter claim as a challenge. An undeveloped node keeps its role. A neutral node, a citation, and a node of another package drawn in this one have no role here, and no profile: they are reviewed where they belong | One mapping, the catalogue's, as SCCG asks; the view already says what a node is (R1 to R16). The roles of counter evidence and of nodes drawn elsewhere are our reading, recorded in the mapping record |
| SG4 | The Guidelines tab: a tab of the bottom dock, a tree of the guidelines by category or by element role, and the chosen guideline's detail beside it; `distinguish_from` and `replaced_by` are links | Decided by the user on 30 November 2026. As the Glossary tab (M4) |
| SG5 | Element Properties gains a section for the selected node: its role, its profile, the profile's guidelines (each opening in the Guidelines tab), and the pre-check candidates for it | Decided by the user on 30 November 2026. The reader of a node asks what it is reviewed against |
| SG6 | The pre-checks are a problem source of their own, **Guidelines**: information, never marked on the diagram, filterable as the others (PL8). Each is worded as a candidate with its guideline id and carries its `interpretation` | Decided by the user on 30 November 2026. SCCG: a candidate, not a finding; they work without any model |
| SG7 | A pre-check runs only on data the mapping record gives a carrier for. One whose fields have none is not run, and says so where the checks are listed (not reported as passing). All five run (V15 to V19): `check-explicit-strategy` on sub-claims only, as 0.11.0 publishes it; `check-evidence-control-attributes` on location, an `Artifact`'s version and date, and the text, owner and status having no carrier (decided by the user on 30 November 2026) until #1416 gave them one (V38, 24 December 2026) | SCCG: `not_implemented` is never a finding. The mapping record says which SACM data each field is read from, as for every other reading |
| SG8 | The catalogue's content is shown in English, as published; the tab's labels are translated | SCCG publishes English only; a translation of our own would be a second catalogue |
| SG9 | The attribution is the catalogue's `document` block, shown in the Guidelines tab's footer with the licence link, and recorded in the repository's third-party notices | CC BY 4.0's condition, and what the tool contract asks. The application has no About box yet; when it has, the attribution goes there too |

## The pieces

| Piece | Where |
|---|---|
| The catalogue, its checks of itself, roles and profiles | `crates/af-sccg` (new) |
| The pre-checks, from the view and the document | `crates/af-sccg` (`prechecks`), read by `af-problems` |
| The mapping of each pre-check's fields | `docs/standards/sacm-gsn-mapping.md` |
| The contract and both shells | `af-api`, `af-wasm`, `af-desktop` |
| The Guidelines tab, the Element Properties section, the problem words | `ui/` |

## The goals

- [x] **G1.** The catalogue (SG1 to SG3): the submodule at its release,
      `af-sccg` with its refusals tested against altered copies of the file,
      the role of each node kind, and `Core::guidelines` through both shells.
      CI checks the submodule out.
- [x] **G2.** The Guidelines tab (SG4, SG8, SG9): both orders, the detail,
      links, the attribution in the tab and the third-party notices, both
      languages, browser tests.
- [x] **G3.** The element section (SG5): role, profile and guidelines of the
      selected node, opening in the tab.
- [x] **G4.** The pre-checks (SG6, SG7): each `fires_when` implemented and
      tested on cases that fire it and cases that do not, and on its
      guideline's `examples` where they are text the check reads (fires on
      the bad, silent on the good), the mapping rows, the Guidelines problem source and filter, and
      the candidates in the element section.
