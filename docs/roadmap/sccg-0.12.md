# SCCG 0.12.0: contract 4.0.0 (#1397)

Status: **done**, 24 December 2026, on SCCG 0.12.2, with the review-quality
gate dropped as a condition (L9, below): there is no sign that reviews got
worse, and that they are as good as on 0.11.0 is not proven. Decided on 18
December 2026; the page is as planned from here. SCCG 0.12.0 was released that day
(tag commit b6ab371c), with contract `schema_version` 4.0.0. Forge builds in
0.11.0 (contract 3.1.0) from `external/safety-case-core-guidelines` and
refuses any major but 3 (`crates/af-sccg/src/catalogue.rs:18,373`). The
sources are SCCG's `tool-integration.md` ("Changes in contract 4.0.0",
"Changes in content 0.12.0"), its `conformance/README.md`, and #1397 with its
comments (SCCG #43, #44, #51, #52, #53).

Found while planning:

- `af-sccg-review-eval` exists only on the `cpp` branch
  (`src/eval/sccg_review_eval.cpp`). It reads `sccg.full.json` from
  `AF_SCCG_DIST_DIR` and refuses any contract major but its own, and that
  branch's submodule is at 0.10.0. The paper's baseline depends on it (D8).
- The release checks out: `gh attestation verify` on its `sccg.full.json`
  passes with the signer workflow and `--source-ref refs/tags/0.12.0`. The
  file's SHA-256 is the same as the tag's `dist/sccg.full.json` and as
  `SHA256SUMS`.
- 0.12.0 retires and moves no guideline. The profiles only gain guidelines:
  - `claim_review`: EV.10 and SU.7;
  - `strategy_review` and `evidence_review`: EV.10;
  - the assumption, justification and context profiles: SU.1;
  - `context_review` also gains `CHANGE_HISTORY` (optional), and the claim
    and justification profiles gain `CONFIDENCE_OF` (required).
- Moving the submodule alone breaks the packets as well as the loader: the
  new required `PARENT` and `STRATEGY` fields and `CONFIDENCE_OF` would come
  out as `not_implemented`, and EV.10 would be reported `clear` without
  running. So the first PR is larger than a bump.

## 1. What changes

### G1 The loader (`af-sccg`)

- Accept major 4: `CONTRACT_MAJOR` (catalogue.rs:18). The test refusing
  4.0.0 (`tests/catalogue.rs:98`) refuses 5.0.0 instead.
- `partial` joins `AVAILABILITY_STATES` (catalogue.rs:22).
- New keys read into `Catalogue` (catalogue.rs:25–45): `when_partial`,
  `value_types`, `item_types`, and `review_result` (`instruction`,
  `assessment_codes`, `pass_states`, `review_states`).
- New per-package keys read into `DataPackage` (catalogue.rs:226–239):
  `field_types`, `max_items`.
- New checks, each a `CatalogueError`:
  - every `max_items` key is a list field;
  - `review_result` holds the four assessment codes;
  - every type a `field_types` entry names is a value type or an
    `item_types` id.
- `review_profile_diagram_layout` was never read; nothing to remove.
- The doc comments naming 0.11.0 (catalogue.rs:13, lib.rs:4) and
  `THIRD-PARTY-NOTICES.md:24` are updated.

### G2 Packets (`crates/af-review/src/packet.rs`)

- **PARENT** (`parent()` :656–678) has one field, `parent_elements`: every
  parent from `parents()` (:1214), in argument order. Today `parents()` gives
  edge order, so it sorts by `view.nodes` index.
  - Each parent carries `relationship_type`, and `module` in a case with
    modules.
  - A challenge's parent is the element it challenges.
  - `line_to_parent_defeated` (:1246) becomes a `line_defeated` mark on each
    parent.
- **STRATEGY** (`strategy()` :794–834) has one field, `strategy_elements`.
  Each carries `strategy_context`, sent even when it is empty.
- **AF-REVIEW-019 is retired** (`SEVERAL`, :28; PK5; V21, V24, V25), with
  its meaning and `PacketDialog.tsx:61`.
- **INHERITED_CONTEXT** (`inherited_context()` :741–790) walks every upward
  path, breadth first.
  - Each item gets `distance`, the fewest links up, and `through`, the
    selected node's parents that reach that ancestor.
  - Items are ordered nearest first, then in argument order.
  - A cycle ends the walk.
  - At the top of a confidence argument, each ACP's `from` end stands in for
    a parent (V33).
- **cites and module** (`element()` :582–606):
  - An away element, or a module or contract reference, gets a top-level
    `cites` (and `module`) in place of the nested `away.cites`.
    `module_name` stays as a Forge field.
  - `element_type` is always a string. `type_of` gives `null` today for a
    reference or an unresolved away element (:591, :633); it sends the GSN
    name instead, such as "GSN Module Reference".
  - `EVIDENCE_PATH` elements carry `module`.
- **Size limits**: each list is cut at the catalogue's `max_items`, in the
  field's published order.
  - `Availability` (:139) gains `Partial`.
  - `PacketPackage` gains `omitted: {field: count}`.
  - `Packet` carries `when_partial` verbatim, beside `when_unavailable`
    (:52).
  - Pre-checks still run on the whole case.
- **Field types**:
  - a term's `definition` is `""` when it has none (:1055; `af-terms` holds
    an `Option`);
  - a proposal's `summary` (:1155–1163 sends none) is decided in D7;
  - `prior_finding` already matches (:1076).
- **CONFIDENCE_OF** is a package built from `acp_of()` (:550). Each
  `assurance_claim_point` carries `relationship_type`, `from` and `to`.
  `Selected.acp_of` (:76–83, V33) goes. Forge's ACPs are always on a
  relationship, so `from` is always present.
- **GSN Confidence Argument**: an ACP's description, refused today with
  AF-REVIEW-040 (lib.rs:109; V14), gets role `justification` and type
  `GSN Confidence Argument`. Lane L7, decision D4.
- **Payload schema**: the packet tests check each package's `data` against
  `dist/data_package_payloads.schema.json` at `definitions/<id>` (D6).

### G3 Pre-checks (`crates/af-sccg/src/prechecks.rs`; V15–V19)

- **AR.2, counter claim** (`supported_by_claim` :142–152): only a child
  whose role is `Claim` counts. A counter goal linked by supported-by no
  longer makes the claim fire; an away Goal still counts. Fixture:
  `ar2-supported-by-a-counter-claim`.
- **EV.1** (`reaching_evidence` :174–216) already follows only
  `SupportedBy`, so `ev1-evidence-attached-as-context` passes.
  - **New**: an away goal whose cited element is not in the case, or a
    reference to a module that is not drawn (AF-VIEW-022), makes the claim
    not a candidate. Today it is one (doc comment :170–172).
  - This reverses part of V16's decision of 6 December (D5). Fixture:
    `ev1-citation-not-available`.
- **EV.4** (:107, `located_within` :345, `PORTIONS` :443–452):
  - Drop `item.cites &&`.
  - A file path in the text counts, as EV.10 defines a path (it needs a
    separator); a location counts with or without one.
  - A file is precise unless its extension is a document's (pdf, doc, docx,
    odt, rtf, md, txt, html, htm, ppt, pptx); a document still needs a `#`
    fragment (`points_within` :421 is kept).
  - The `PORTIONS` allow-list and the named-folder rule go, which changes
    Forge's own tests `an_archive_or_a_repository_is_a_whole_for_ev4` and
    `a_document_a_bare_file_name_or_a_folder_is_a_whole_for_ev4`
    (tests/prechecks.rs:320, 367). See D5. Fixtures: `ev4-*`.
- **EV.7** (:113): drop `item.cites &&`. Evidence citing nothing is a
  candidate unless its text states an attribute. Fixtures:
  `ev4-no-artifact-named`, `ev7-draft-with-version`.
- **EV.8** (:125–130):
  - Add `&& !item.date`.
  - The markers come from the catalogue, so `page` leaving and `web page` /
    `team page` arriving need no code.
  - The `?page=` / `#page=` handling (#1000) stays.
  - The wording in `ui/src/i18n/candidates.ts:22` (en, ja) becomes "no fixed
    version or date".
- **EV.10, new: `check-evidence-restated`**:
  - It reads an evidence element's text and finds the three signals exactly
    as `fires_when` defines a token, a path, an identifier and a number.
  - Its thresholds come from EV.10's `tool.thresholds`.
  - It needs:
    - wording in `candidates.ts` (en, ja);
    - a meaning in `af-agent/src/meanings.rs`;
    - a new mapping row, V36;
    - Information severity through `af-problems/src/lib.rs:520–529`.
- **Until G3 lands** (L3, built), `precheck_results` (packet.rs:1315–1374) reports a
  pre-check `af-sccg` does not implement as `not_run`, never `clear`
  (`af_sccg::prechecks::IMPLEMENTED`, in L1).

### G4 Profiles: the stopgaps of #1024 and #1040 go

SCCG now publishes SU.1 in the assumption, justification and context
profiles, and `CHANGE_HISTORY` in `context_review`. These go:

- `review_profile`'s addition of SU.1 and `CHALLENGE_PASS`
  (`crates/af-review/src/challenge.rs:75–126`);
- `reviewed_catalogue` (`crates/af-api/src/agent.rs:3366–3445`), so the
  resources serve the catalogue as published;
- the matching patches at `af-api/src/agent.rs:3485`, `af-api/src/lib.rs:5892`
  and `:7850–7862`;
- the `CHANGE_HISTORY` addition (packet.rs:35–36, :407–417);
- their text in PK1 and V29.

`challenged()` keeps reading SU.1 from the profile. A guard test checks that
the catalogue gives SU.1 and `CHANGE_HISTORY` wherever Forge relies on them.

### G5 review_result

- **The instruction**: `review_result.instruction` is sent verbatim, with
  the four codes and their meanings, in every packet. It goes in a new
  `review_result` block that `of_pass` and `passes_only` keep.
- **One guideline per finding**: `Finding.guidelines`
  (`crates/af-review/src/lib.rs:252`) is a list today.
  - New filings cite one guideline. This affects `checked()` (:1274–1318),
    FI1, FI3, RA3 and PK9's `check_from_packet` (packet.rs:307).
  - Saved findings: D1 and D2.
- **Coverage per guideline**: the pass-level `Mark` (lib.rs:375–391, PK7)
  becomes, or gains, one assessment per guideline: `no_finding`,
  `not_applicable`, or `cannot_judge` with the package and its state (D3).
  A completed pass assesses each of its guidelines once.
- **Result export, optional**: `af_review::result` builds a
  `review_result.schema.json` object for one node and profile.

### G6 Conformance fixtures

- A test reads `external/safety-case-core-guidelines/conformance/{cases,generated}/*.json`
  and writes each case as SACM XMI, in the style of `citing()` in
  `crates/af-sccg/tests/prechecks.rs:561`, with node order as argument
  order:
  - modules as `argumentPackage`s;
  - `cites` as citations;
  - `cites_module` as module or contract references;
  - `acps` as `metaClaim`s.
- It compares:
  - `prechecks`: only the checks in `covers`, exactly;
  - `packets`: state, `omitted`, ids, `order: exact`, `details`;
  - `ambiguous` cases: either answer.

  It also checks every package of every node against the payload schema.
- What Forge does not yet match is listed in
  `testdata/sccg/conformance-gaps.toml`, each entry with its ruling. The test
  fails on an unlisted gap and on a listed one that has gone, as
  `testdata/rebuild/gaps.toml` works.
- Cases with CAE nodes are listed there as out of scope; Forge is GSN.

### G7 Verifying the release

- `cargo xtask sccg-verify` does four things:
  1. reads the submodule's tag;
  2. downloads `sccg.full.json` and `SHA256SUMS` with `gh release download`;
  3. runs `gh attestation verify --repo lasrod/safety-case-core-guidelines
     --signer-workflow lasrod/safety-case-core-guidelines/.github/workflows/release.yml
     --source-ref refs/tags/<tag>`;
  4. checks the SHA-256 against `SHA256SUMS` and the submodule's
     `dist/sccg.full.json`.
- CI runs it when `external/safety-case-core-guidelines` changes
  (`ci.yml:68` already detects the path).
- It is recorded as an SG1 amendment in `docs/roadmap/milestone-3-sccg.md`.

## 2. Where each group shows

| Group | An agent over MCP (`cargo xtask mcp-reference` each time) | The user | Tests |
|---|---|---|---|
| G1 | `guidelines` and `sccg://` resources give 0.12.0: EV.10, SU.7, `review_result` | The Guidelines panel at 0.12.0; a claim reviewed against 35 guidelines | `af-sccg/tests/catalogue.rs`: major 4 read, 5 refused, new refusals; guideline counts in `af-review/tests/packets.rs` and `af-api/tests` |
| G2 | `review_packet`: `parent_elements`, `strategy_elements`, `distance` and `through`, `cites` and `module`, `partial` with `omitted` and `when_partial`, `CONFIDENCE_OF` instead of `element.acp_of`. AF-REVIEW-019 leaves the meanings | The packet dialog (development mode) lists several parents and strategies, says "via S1, 2 links up" and "Partial: 12 left out"; no AF-REVIEW-019 | `packets.rs`: several parents, shared evidence, a cycle, the ACP stand-in, cuts, schema check of every package; `af-mcp/tests/stdio.rs` |
| G3 | `problems` and the packets' pre-checks: `check-evidence-restated` and its meaning; changed results on Solutions | Problems (Information): EV.10, more EV.4 and EV.7 on Solutions citing nothing, EV.8's wording | `af-sccg/tests/prechecks.rs`: each of the six readings and EV.10; `af-problems/tests`; `candidates.test.ts` |
| G4 | `sccg://profile/*` exactly as published; no `challenge` pass | Nothing visibly changes | The #1024 tests reworded to "from the catalogue"; a guard test |
| G5 | `review_packet.review_result`; `file_finding` with one guideline; per-guideline assessments (D3) in `review`, `element` and `review_changes`; the skill and `pass-reviewer.md`; the server instructions | The finding dialog picks one guideline; older findings tagged; pass rows show "7 of 9 assessed"; the Review tab; the Markdown export | `findings.rs`, `reports.rs` (v14), `af-api/tests/recovery.rs` (v17), `af-agent/tests/tools.rs`, e2e for the dialog |
| G6 | — | — | The harness; the gaps file shrinks with G2 and G3 |
| G7 | — | — | An xtask test with a recorded download; the CI job |

## 3. Lanes

Each lane is one PR that leaves main green. Sizes include tests: S is under
300 lines, M 300–800, L 800–2,000, XL more.

1. **L1, submodule and loader (M–L), first and alone.**
   - The submodule moves to 0.12.0; G1.
   - The smallest part of G2 that keeps the required packages available:
     `parent_elements`, `strategy_elements` (several of each, so
     AF-REVIEW-019 stops firing for them), and `CONFIDENCE_OF` from `acp_of`
     (`acp_of` stays until L2).
   - Every package marked `available` or `empty` is true to contract 4.0.0
     (review of #1411): `INHERITED_CONTEXT` items carry `distance` and
     `through` along one chain of parents, and at the top of a confidence
     argument from each assurance claim point's `from` end; `STRATEGY`
     items carry `line_defeated`; `cites` on an away element and a module
     or contract reference, `module` on `EVIDENCE_PATH` items in a case of
     modules; a proposal's `summary` (D7); `PARENT` is `not_implemented`
     (AF-REVIEW-020) when a parent has no node, never short.
   - G2's size limits: each list cut at the catalogue's `max_items` in its
     order, the package `partial` with `omitted`, and `when_partial` on the
     packet; the pre-checks still read the whole case.
   - G3's readings of the five pre-checks Forge runs (AR.2, EV.1, EV.4,
     EV.7, EV.8), tested on SCCG's conformance cases for them
     (`crates/af-sccg/tests/conformance.rs`, which L4 replaced), so the packet and the Problems
     panel give the same results.
   - EV.10's pre-check, which Forge does not run yet, reported `not_run`.
   - A nothing-found mark whose pass's guidelines differ in the current
     catalogue is stale (R1).
   - The counts and fixtures the new content changes.
   - **L1b, SCCG 0.12.2 (S–M)**, built 19 December 2026: the submodule moves
     from 0.12.0 to tag `0.12.2` (ad6a7f99), contract 4.0.0 unchanged.
     `gh attestation verify` passes on its `sccg.full.json` with the signer
     workflow and `--source-ref refs/tags/0.12.2`, and the file's SHA-256,
     `740cbd3ca062d9074e8b28ee29d4bad7fc18e4ab89dd64c4510ab78c07b24085`, is
     the release's `SHA256SUMS`, its `manifest.json` and the tag's
     `dist/sccg.full.json`.
     - 0.12.1: `evidence_review` requires `INHERITED_CONTEXT` and
       `justification_review` may send it, by the same walk as other nodes;
       `CHILDREN` holds only supported-by children, so a challenger leaves
       it (V22 reversed) and is seen in its own packet, where what it
       challenges is its `PARENT`.
     - 0.12.2: EV.10's letter is ASCII, as Forge read it; a URL's host is
       no file, in any token holding `//`, and Forge's list of host
       domains is SCCG's seven (`info` and `biz` dropped; V17, V36).
     - `EVIDENCE_PATH` now holds every node walked that reaches evidence
       by any way down, one back through the selected claim on a cycle
       included, as 0.12.1's `scale-cycles-50` reads it.
     - Conformance: 122 of 137 items passed on 0.12.0, with 15 gaps; 132
       of 140 pass on 0.12.2, with 8. Every `sccg` gap is gone. Three are
       now L2a's (evidence of several parents, AF-REVIEW-019), three L7's,
       one a defect (#1416, closed on 24 December 2026), one out of
       scope (CAE).
     - The eval's candidate is any 0.12.x release (`--expect-sccg`
       `0.11.0,0.12.x`).
2. **After L1, in parallel:**
   - **L2, packets (L)**: the rest of G2. If it grows, split it in two, one
     after the other:
     - L2a: INHERITED_CONTEXT over several parents (every path, so
       AF-REVIEW-019 leaves; L1 already sends `distance` and `through`
       along one chain and from the ACP stand-in, and cuts lists at their
       `max_items`).
       - Built 19 December 2026: every path up is walked, breadth first
         from each parent in `PARENT`'s order, each ancestor once from
         each, so a cycle ends it and the node is never its own ancestor.
         An item's `distance` is the fewest links to an ancestor it is on,
         `through` every parent whose way up reaches one (V24). A
         confidence claim above the node with claim points on several
         lines goes on up each `from` end. AF-REVIEW-019 is retired: no
         case needs it. Its meaning, its words in the packet dialog and
         the dialog's three `packetSeveral` strings went with it.
       - Conformance: 135 of 140 items pass, with 5 gaps (was 132 with
         8); the three L2a gaps (`shared-evidence-two-scopes` Sn1,
         `scale-shared-50` SnShared twice) are gone.
       - Read where SCCG is silent: a context attached to two ancestors
         takes the fewer links and the parents of both (no case attaches
         one item to two).
       - R5: the walk reads the case once (nodes, parents and context
         lines indexed), so on a generated 5,000-node case where every
         claim has two parents and nearly all are ancestors of the one
         reviewed, its whole packet takes 48-50 ms in a release build,
         against 45-50 ms on main, which sent AF-REVIEW-019 there; without
         the index it took 170-380 ms. The bench times no packet.
     - L2b: the field types and the schema check (L1 already sends
       `cites`, and `module` on `EVIDENCE_PATH`).
       - Built 19 December 2026: `af-review`'s tests check every package
         of every packet against `dist/data_package_payloads.schema.json`
         at `definitions/<id>` (D6): every node of the 58 samples that
         read, in English and Japanese (1,990 packets), every node of every
         conformance case (1,680), and a history with findings and
         proposals. The checker is `boon` 0.6.1, a dev-dependency only
         (MIT or Apache-2.0; seven crates in all, no HTTP client; it
         passes `cargo deny check` and builds on Rust 1.85). `jsonschema`
         was not taken: its default features bring reqwest, which
         `deny.toml` bans in Forge's crates; `boon` has none to turn off.
       - Two kinds of packet failed, and are fixed: `element_type` was
         `null` for a module or contract reference, a choice and a node
         whose kind the file does not say (R7), in every list (CHILDREN,
         PARENT, EVIDENCE_PATH, DIRECT_CONTEXT, INHERITED_CONTEXT,
         `strategy_context`); it is now `GSN Module Reference`, `GSN
         Contract Reference` (as SCCG's own cases type them), `GSN Choice`
         and `""`. An away element whose element the case does not hold is
         typed by the kind it is drawn as. A term with no definition sent
         `null`; it sends `""`. No other field failed.
       - Conformance: 135 of 140 items pass, with 5 gaps, as before; no
         gap was L2b's.
       - Read where SCCG is silent: `""` for a node of unknown kind, as
         `selectable_elements` names none, and `GSN Choice`, which
         `selectable_elements` does not name either.
   - **L3, pre-checks (S–M)**: G3's EV.10 alone, `check-evidence-restated`
     (L1 runs the other five by 0.12.0's readings).
     - Built 18 December 2026: `af_sccg::prechecks` runs it (V36), and
       `IMPLEMENTED` holds all six, so no packet reports `not_run`. The
       eight `ev10-*` cases pass and their gaps are gone. Each language's
       statement is read apart, so a translation does not count numbers
       twice; a letter is ASCII's, as SCCG's oracle reads it; a URL's host
       is no file path, as V17 reads it (SCCG's wording reads it as one).
       None of the samples, the example projects or `docs/assurance/`
       holds a candidate, so no problem count changed.
     - Known gap: a path in Japanese text is found when a space, a
       full-width bracket or ideographic punctuation is around it, not when
       prose runs into it (`試験はtests/edit.rsで確認`); asked of SCCG in
       its issue #60 (V36).
   - **L4, conformance harness (L)**: G6, starting with a full gaps list.
     It merges early, and L2 and L3 then remove entries.
     - Built 18 December 2026: `crates/af-review/tests/conformance.rs`
       compares all 59 cases (54 written, 5 generated) by 137 items, each
       pre-check a case covers and each packet expectation. 114 pass;
       `testdata/sccg/conformance-gaps.toml` lists the other 23. L3 has 8
       (EV.10 is not run) and L7 has 3 (an ACP on an element, with its
       description). One is a defect: an evidence item's owner has no
       carrier (#1416). Ten are `sccg`: packages a profile does not name,
       `omitted` leaving out cut fields, a challenger missing from
       CHILDREN, and a Strategy supported by a module reference. One is
       `out-of-scope` (CAE).
     - L2a and L2b have none yet. The cases of several parents ask
       INHERITED_CONTEXT of evidence, which `evidence_review` does not name.
       The schema check (D6) is L2b's.
     - It fixed one defect: `EVIDENCE_PATH` is nearest first, then in
       argument order (V27), so a cut keeps the nearest.
     - Where a case's modules interleave (`scale-modules-10`), each module's
       nodes are written together. Argument order there is the case's order
       within each module.
   - **L5, stopgaps (S)**: G4. It merges before L2, since both touch
     packet.rs:407–417.
     - Built 18 December 2026: `review_profile`, `CHALLENGED_TOO`,
       `CHALLENGE_PASS`, `reviewed_catalogue` and the `CHANGE_HISTORY`
       addition are gone. The review, the packet, the `guidelines` tool, the
       `sccg://` resources and `Core::guidelines` read each profile as
       published (`af_sccg::profile_of`). Two tests in
       `af-review/tests/packets.rs` guard it: the catalogue gives SU.1 and
       `CHANGE_HISTORY` where Forge relies on them, and a profile without
       them gives a packet without them. No conformance gap moved: the
       stopgaps had added nothing to 0.12.0's profiles.
   - **L8, attestation (S)**: G7.
     - Built 19 December 2026: `cargo xtask sccg-verify`
       (`xtask::sccg_verify`) finds the tag at the gitlink from the SCCG
       repository's tags rather than the submodule's, which a shallow
       checkout lacks; downloads the release's `sccg.full.json`,
       `SHA256SUMS` and `manifest.json`; verifies the attestations of the
       submodule's `dist/sccg.full.json` and of the two lists that give its
       hash; and checks the SHA-256 against both lists and the downloaded
       file, and the manifest's tag and commit against the tag and the
       gitlink.
     - The recorded download is `testdata/sccg/release/` (the two lists),
       written by `--record` once all of that passes; without it the
       command fails while they are not the release's. Offline,
       `af-sccg/tests/release.rs` compares the catalogue built in, and
       `xtask/tests/sccg_verify.rs` the gitlink and the submodule's file,
       with them, in every `cargo test`.
     - CI's **SCCG release** job runs the command when the submodule, the
       recorded release, the command or `ci.yml` changes, and on main, with
       the job's own token: no secret is added.

   L2 and L3 both touch `meanings.rs` and the mapping record, in different
   rows.
3. **L6, review_result (XL, after D1–D3)**, in order:
   - L6a (S): the instruction and codes in the packet, the skill and the
     pass reviewer; it can merge any time after L1. Built: every packet,
     a pass's and `passes_only` too, carries `review_result` with the
     instruction verbatim and the four assessment codes with their
     meanings. The tools, prompts, server instructions, skill, pass
     reviewer and challenger say one guideline per finding (D1) and how
     each code is recorded until L6b and L6c. Gaps those lanes close:
     - `file_finding` and `amend_finding` still take a list, `guidelines`,
       and do not refuse more than one; the words ask for a list of one
       (L6b; closed by L6b, below);
     - `no_finding` and `not_applicable` are recorded only for a whole
       pass, by `mark_nothing_found`, when every guideline of it is one of
       them (L6c);
     - `cannot_judge` is not recorded: the reviewer leaves the pass
       unmarked and says in its answer which guideline, and the package
       that stopped it with its state (L6c, `assess`). A pass so left reads
       "not reviewed" in the interface until then, and its node stays
       "being checked" (RP2 of the review-progress plan): a review request
       holding it does not finish (RP10) until L6c records the
       assessment. **Cancel review** (RP4, RP9) ends such a request and
       keeps what was filed, claiming nothing about the pass. Marking the
       pass nothing found by hand would record a clean result for a
       guideline nobody judged, so nothing suggests it. No sample case gives
       a packet a `partial` package or a required one `not_implemented`
       today; a crafted case (a claim with 31 contexts, `DIRECT_CONTEXT`
       partial) made a real Sonnet pass reviewer leave its wording pass
       open with "CL.5: cannot_judge";
     - the review eval records such a pass `cannot-judge`, and the
       nightly's agent check accepts it, both from the agent's answer
       (`scripts/lib/assessments.mjs`), until L6c records it;
   - L6b (M): one guideline per filing, and how older findings are shown.
     Built (ARCHITECTURE's FI16): `file_finding` and `amend_finding` take
     `guideline`, one id, in place of `guidelines`; the core refuses more
     than one with AF-REVIEW-060 in a filing, the check before an agent's,
     an edit and an amendment (D1). The finding dialog is one choice,
     native radios across the passes. A finding saved citing several is
     read and written back as it is: the store keeps the list, so neither
     the report (v13) nor the recovery copy takes a new version. The
     Review tab, Element Properties and the Markdown export tag it "before
     SCCG 0.12"; an edit or an amendment keeping several is refused with
     AF-REVIEW-060, and the dialog says what it cites and chooses none until
     the user does (D2). The eval and the nightly read the saved review, so
     they are unchanged: a finding there cites a list of one;
   - L6c (L): per-guideline assessments, the interface, and the nightly's
     agent check. Built (ARCHITECTURE's PK10): the review holds one
     assessment per guideline of a node, `no_finding`, `not_applicable` or
     `cannot_judge` with the package that stopped it (D3); `finding` is an
     open finding of the guideline. An agent records them with `assess`,
     and `mark_nothing_found` stays `no_finding` for each guideline of the
     pass not assessed otherwise. The gaps listed under L6a are closed. The
     report takes no new version: it holds `assessments` only where there
     are some, as the decisions of a change are held, and a build before it
     refuses such a file by its unknown field rather than drop them. The
     recovery copy is version 19, as an earlier build would drop them
     without a word. The refusals are AF-REVIEW-068 to 074;
   - L6d (S–M): the result export, if wanted. Not built: nobody has asked
     for it.
4. **L7, the Confidence Argument (M–L)**, after L2 and D4.
   - Built 23 December 2026: an ACP's description has the role
     `justification` and the type `GSN Confidence Argument` (V14), so it has
     a packet, takes findings, marks, assessments and a review request, and
     Element Properties shows its Review section. AF-REVIEW-040 is left for
     one thing, an outline asked from a description. The skill reviews one
     by its own packet; AD8 stands: it is no premise of its line's ends.
   - A review request of the whole case, or of a branch, takes the
     descriptions on its lines, and the Review tab and the Overview count
     them (#1595).
   - An open finding on a description is marked on the diagram (#1595).
   - The three conformance gaps stay: that case's ACP is on an element,
     which SACM 2.3 has no carrier for (E11).
5. **L9, the review-quality eval on main (L–XL)**, independent (D8): does
   SCCG 0.12 review as well as or better than 0.11? Claude Code reviews the
   same cases over af-mcp on two commits, the parent of #1411's merge (SCCG
   0.11) and 0.12, with no API key ([the review eval](../testing/review-eval.md)).
   Five PRs:
   1. **The runner** (`scripts/eval/review-eval.mjs`): builds, pins, one
      session per pass, the report reader for both report shapes, and a
      pilot that measures the time and cost. Merged (#1415).
   2. **The seeded cases and their keys**: about 50 planted defects and 25
      clean nodes from SCCG 0.12.0's bad and good examples, keys drafted by
      an agent, checked by an AI judge, and frozen by hash before any run;
      a CI check that the keys name real nodes and guidelines. Built: ten
      cases in `testdata/review-eval/`, 49 planted defects covering all 46
      guidelines and 25 clean nodes, the keys in
      `testdata/review-eval-answers/`, passed by two Opus judges each and
      frozen ([the review eval](../testing/review-eval.md#the-seeded-cases-and-their-keys)).
      Every Solution cites an artifact and a location as Forge's evidence
      sections do; each key gives the release from which each node and
      guideline is reviewed (`sinceBy`), from 0.11.0's profiles and the
      kept 0.12.0 catalogue, which the judges also read; every match is
      one word-bounded group; the run refuses a key or case not as frozen,
      and compares two releases' plans by what their catalogues add and
      remove under the profile each packet names, so 0.12.1 needs no
      change.
   3. **The scorer and its statistics.** Built
      ([the review eval](../testing/review-eval.md#the-score-and-the-verdict)):
      the report stage matches each finding to the keys as the challenge
      trial does (on a node of `countOn` or above one, with a word of
      `match`), respecting `sinceBy` and scoring D5's changed readings
      apart; M1 to M7; a seeded paired bootstrap over defects, then runs,
      with a 90 % interval and the decided margins; the verdict per measure
      and overall; the A/A check; and `score.json`. It refuses while any
      unit is not completed. Findings about no planted defect are left
      unjudged for the fourth PR.
   4. **Judging and the spot-check pack.** Built
      ([the review eval](../testing/review-eval.md#the-judging)), with
      #1429 as the maintainer decided it on 19 December 2026: two blind
      Opus judges decide which planted defect, if any, each finding
      states, the match words only shortlisting (none of them a generic
      word alone), and whether a finding that states none is upheld or
      refuted; a split goes to a third blind judge and the majority of
      the three rules, with no majority unresolved, never found; the
      maintainer's spot-check pack has 12 rulings, a sample of the
      tie-broken among them, each with its node's neighbourhood as a tree. Records per finding,
      by the prompt's hash, resumable; the score fails closed without
      them. M3 gives the refuted share. Decided on 19 December 2026
      (#1441): M3 counts only the clean-node findings the judges
      refuted, and its margin is relative, new at most 1.10 times old,
      the old floored at 0.10 per clean node.
   5. **The docs, the self-comparison, then the baseline run.**
      Made cheaper as the maintainer decided on 19 December 2026 ("a
      cheaper deciding eval"; [the review eval](../testing/review-eval.md#the-deciding-run)):
      only the 106 keyed nodes of the 174, 3 runs and 2 more only for the
      items whose runs leave an undecided measure (decided then at 95 %,
      so the error stays under 5 %), and the 0.11 side reused from the
      quick run. Batched judging (one session per judge per node, run and
      side) was built and measured, and is not adopted: its rulings agree
      with the per-finding ones on 90.2 % of the sample, below the 92.7 %
      at which two per-finding judges agree. Estimated at 160 to 180 USD
      and 5.5 to 6 hours (110 to 120 USD and 3 hours batched). The
      deciding run was not made (below).

   Decided by the maintainer on 18 December 2026 (#1397):
   - **The bar.** 0.12 is as good as 0.11 only if, at 90 % confidence, it
     finds no more than 5 points fewer planted defects, raises no more than
     0.10 more false findings per clean node (since 19 December, #1441: no
     more than 10 % more refuted findings per clean node), and files on the right node no
     more than 5 points less often. Inconclusive means more runs, never a
     pass. The baseline is first compared with itself, to check that the
     margins are wider than the noise.
   - **The answer keys** are drafted by an agent from SCCG 0.12.0's
     examples, checked by an AI judge and frozen by hash; the reviewing
     agent never sees them.
   - **The model.** Sonnet by its full id for every run, and one Opus run
     on the planted cases to confirm the verdict.
   - **The gate.** A quick run after L1, a full run after L2 and L3, the
     deciding run after L6c. "Worse" or "inconclusive" blocks calling 0.12
     done and reopens D1, D2 or D5.
   - **Taken as recommended:** T1 seeded, T2 the challenge trial's planted
     case, T3 sampled real cases; 5 runs per node and 5 more where the
     commits differ, 3 for T3; two blind Opus judges, then 10 to 15 spot
     checks by the maintainer, each with its diagram; D5's changed
     readings scored apart; a night task of its own after the nightly, two
     sessions at once, a cost cap per session.

   **The gate was dropped as a condition by the maintainer on 24 December
   2026.** The deciding run was not made: it would cost 160 to 180 USD
   notional, and by the simulation even two identical versions would seldom
   pass M3, half the time only at about 35 runs a side ([the review
   eval](../testing/review-eval.md#the-deciding-run)). What stands in its
   place is the targeted tests on the 106 nodes with a known answer:

   | | 0.11.0 | 0.12.2, each guideline assessed (L6c) |
   |---|---|---|
   | Runs | 2 | 1 |
   | Planted defects found, citing a guideline the key accepts | 97 of 98 | 48 of 49 |
   | The same, citing the key's own guideline | 89 of 98 | 44 of 49 |
   | Findings per run | 388 | 314 |
   | Findings per run on clean nodes | 45 | 38 |

   - **Read as:** no sign of harm. D1, D2 and D5 stand.
   - **Not shown:** that 0.12 is as good as 0.11. The newest reviews are one
     run, and nobody has judged whether their findings are right. That is
     #1614, in small parts, and holds up nothing.

## 4. Decisions for the maintainer

Answered on 18 December 2026:

- **D3: (a)**, coverage per guideline, with `mark_nothing_found` kept as
  shorthand.
- **D4: (a)**, an ACP's description is reviewed as SCCG publishes it.
- **D8: no C++.** The C++ application is being left, so `af-sccg-review-eval`
  on `cpp` is not migrated. The baseline runs on main: a new eval in the
  Rust workspace, or a run through af-mcp and a headless agent. Which one is
  to be designed (L9).
- **D1: (a)**, a new finding cites one guideline. **D2: (a)**, saved
  findings citing several are read as they are and shown as from before
  SCCG 0.12; an edit chooses one. **D5: (a)**, SCCG's readings of EV.4 and
  EV.1 are followed. All three as recommended, decided before a study: the
  evals on 0.12.0 show whether Forge reviews as well as or better than on
  0.11.0, and a decision is reopened if they show it does not.
- **D6 and D7 are engineering choices**, taken as recommended unless the
  study shows otherwise. D6: the tests check each packet against SCCG's
  published schema with a test-only library. D7: a proposal's `summary` in
  a packet is the proposal's own `why`.

The options as first written:


- **D1 New findings cite one guideline.** Recommended: (a).
  - (a) `file_finding` and `amend_finding` take one `guideline` in place of
    `guidelines`; a list of more than one is refused with a new code. The
    finding dialog becomes a single choice.
  - (b) Accept a list, and have the core split it into one finding per
    guideline.
  - (c) Keep the list. Forge's findings are then not SCCG results.
- **D2 Saved findings with several guidelines.** Recommended: (a).
  - (a) Read them as they are, keeping the list, and show them as citing N
    guidelines from before SCCG 0.12. An edit must choose one.
  - (b) Split them on load into new findings. That changes the ids that
    proposals, citations and requests refer to.
  - (c) Keep only the first guideline.
- **D3 Coverage per guideline.** Recommended: (a).
  - (a) Store one assessment per guideline (`no_finding`, `not_applicable`,
    or `cannot_judge` with the package and its state) through a new tool,
    `assess`. `mark_nothing_found` stays as shorthand for `no_finding` on
    every guideline of a pass. The interface shows "n of m guidelines
    assessed".
  - (b) Keep the pass marks only.
  - (c) As (a), without the shorthand.
- **D4 An ACP's description gets a packet**, as SCCG now publishes it (role
  `justification`, type `GSN Confidence Argument`), and AF-REVIEW-040 is
  retired. Element Properties of an ACP then gets a Review section, designed
  first. Recommended: (a), as published; the alternative, (b), keeps
  refusing it and records that Forge does not review it.
- **D5 SCCG's readings where they overturn Forge's own**: EV.4 for archives
  and bare file names, and EV.1 for a module that is not available (against
  V16). Recommended: (a), follow SCCG, so the pre-check ids reported are
  SCCG's; the alternative, (b), keeps Forge's stricter reading as a listed
  gap.
- **D6 Checking the payload schema**: recommended, a dev-dependency only
  (`jsonschema` without default features, or `boon`), checked against
  `deny.toml` and kept out of the wasm build. The alternative is
  hand-written shape checks.
- **D7 A proposal's `summary`**: recommended, its `why` where it has one,
  otherwise `""`, so the core writes no sentence.
- **D8 The baseline eval.** Recommended: (a) for 0.12.0, then (b) as the
  follow-up.
  - (a) Migrate `af-sccg-review-eval` on `cpp` to contract 4 and the new
    packet shapes, keeping its record format.
  - (b) Run the paper's baseline on main through af-mcp and a headless
    agent, as `scripts/nightly/agent-run.mjs` does, with no provider call in
    Forge (RA1).

## 5. Risks

- **R1 Saved review files.**
  - Findings record `sccg_version` 0.11.0. They read fine: 0.12.0 retires
    and moves no guideline, so they stay current.
  - Nothing-found marks are stale only by node and pass (lib.rs:615–645), not
    by catalogue, so a 0.11.0 mark on a claim's structure or sufficiency pass
    would wrongly cover EV.10 or SU.7. L1 makes such a mark stale.
  - Report v14 and recovery v17 are written only when they hold assessments.
- **R2 The paper's baseline** (safety-case-core-guidelines-paper#15) depends
  on an eval main does not have (D8). Its record format and catalogue path
  must not change silently.
- **R3 The nightly.**
  - Its checkout updates the submodule (`run.ps1:499`).
  - Under D3 (a), `agent-run.mjs:178–186` checks every guideline of each
    pass, not one finding or mark per pass.
  - The agent run's budget cap may get tight; run it by hand before L6c
    merges.
- **R4 Problems.** EV.4, EV.7 and EV.10 add Information rows on existing
  cases and samples. Expected counts change in tests, in e2e and in the
  `docs/af` kits.
- **R5 Performance.** INHERITED_CONTEXT on every path, and cut lists, change
  a packet's cost on cases of 5,000 nodes. L2 measures it with the bench.
- **R6 The MCP schema.** Renaming `file_finding.guidelines` breaks prompts
  written against it. The new refusal code's meaning names `guideline`.
