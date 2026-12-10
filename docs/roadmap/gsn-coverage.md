# GSN v3 coverage

**Authority: inventory.** This page lists every construct of GSN Community
Standard v3 (SCSC-141C, May 2021) and says how far the Rust tool supports it,
what carries it in SACM 2.3, what the C++ application did, and which plan
covers it. It decides nothing: a mapping is decided in the
[mapping record](../standards/sacm-gsn-mapping.md) and a step in its plan.
Read on 3 December 2026 against main at 2f3848a, with each status checked in
`crates/` and `ui/src`, not only in the documents. The Plan column was
updated on 5 December 2026, when every construct missing with no plan was
given one (each plan page says who settles each of its decisions), and the
blocked ones were written up below. The same day the user decided DF2, CA4,
MX21, MX22, SF1, GM1 and ST1 one by one, and accepted the plans' other
decisions as a set: every plan named below is decided.

## How to read it

| Status | Means |
|---|---|
| **Built** | Read, drawn as GSN and made by the editor, with tests |
| **Partly** | Part of it is built; the row says which part and what is missing |
| **Stricter** | Built, but checked more strictly than GSN asks; the row says how |
| **Read** | Read from the file and drawn with no view code, but not as the GSN construct names it or not made by the editor; the row says which |
| **Read for review** | Not drawn; read only into what a review packet holds |
| **Kept** | Kept in the file, but drawn without what the construct adds (neutral, without its decorator, or not at all), with a view code saying so |
| **Not built** | Nothing reads or makes it as GSN |
| **Nothing to build** | GSN asks nothing more of the tool; the row says why |
| **Blocked** | SACM 2.3 cannot carry it; the row of the [gap report](../standards/sacm-gsn-metamodel-gaps.md) is named |

The SACM column cites the mapping record: its mapping table (`[M]`, `[N]`,
`[G]`), its attribute table, and its reading (R, E, T, V) and writing (W)
rules. "None recorded" means the record has no row. The C++ column cites the
[capability matrix](../reference/cpp-capability-matrix.md) (AF-*) and the
[conformance matrix](../reference/cpp-gsn-v3-conformance-matrix.md)
(GSN3-*). The plans are this site's roadmap pages; "no plan yet" means none.

Tests named below are in `crates/af-gsn/tests/` unless a path is given.

## Core GSN (Part 1, §1:2)

| Construct | Rust tool | Evidence | SACM carrier | C++ | Plan |
|---|---|---|---|---|---|
| Goal | Built | R2, W1, W8; `view.rs` `r2_to_r5_and_r7_a_claim_is_drawn_by_its_declaration`, `commands.rs` | `Claim` [M] | Supported (GSN3-CORE-001) | Milestone 2, done |
| Strategy | Built: added alone and its Goals under it, a Strategy at an end of a relationship repaired | R8, E1, W2, W3, W39; `commands.rs` `w2_…`, `w3_…`, `fold.rs` | `ArgumentReasoning`, an inference's `reasoning` [M] | Supported (GSN3-CORE-002) | Done |
| Solution | Built | R9, W4 | `ArtifactReference` with `AssertedEvidence` [M] | Supported (GSN3-CORE-003) | Done |
| Context | Partly: built as an `ArtifactReference`; a Claim reached as context is drawn by its declaration, an `asserted` one as a Goal (R6), an `axiomatic` one as a Justification (R5), so a Context written as a Claim cannot be told from either | R10, W5, R6; `view.rs` `r9_to_r11_…`, `r5_and_r6_…` | `ArtifactReference` with `AssertedContext`; as a Claim, none [N] ("Context, undecidable by design") | Partial (GSN3-CORE-004) | Nothing to build: R6 waits for a file that needs it |
| Assumption | Built | R4, W6 | `Claim`, `assumed` [M] | Supported (GSN3-CORE-005) | Done |
| Justification | Built | R5, W7 | `Claim`, `axiomatic` [M] | Supported with a tag of its own (GSN3-CORE-006) | Done |
| SupportedBy | Built: added with each node, removed alone, repaired | E1 to E3, W1 to W4, W37; `remove_line.rs` | `AssertedInference`, `AssertedEvidence`, ends swapped [M] | Supported (GSN3-CORE-007) | Done |
| InContextOf | Built | E4, W5 to W7, W27 | `AssertedContext`, ends swapped [M] | Supported (GSN3-CORE-008) | Done |
| Undeveloped decorator, on a Goal | Built | R3, W26, W11, AF-GSN-010; `repair.rs` | `needsSupport` (attribute table) | Supported (GSN3-CORE-009) | Done |
| Undeveloped decorator, on a Strategy (Table 1:2-1) | Blocked: AF-EDIT-021 refuses it | W26 | None: gap row 15 | Offered on goals and strategies (GSN3-CORE-009) | [Blocked](#blocked-by-sacm-23): the user decides later (gap row 15) |
| Element identifier, unique (§1:2.1.2) | Built: read, given, changed, renumbered, checked | T1, W10, W15, W38, AF-GSN-009; `view.rs` `t1_the_gsn_identifier_tag_wins_over_the_sacm_id`, `wellformed.rs` `nodes_sharing_an_identifier_are_reported_once` | `assuranceForge.gsn.identifier` tagged value (T1) | Partial (GSN3-CORE-010) | Done; unique per module since MX22 of the [modular plan](modular-extension.md) (decided 5 December 2026, built in M11 on 6 December 2026) |
| More than one top goal | Built | W8; trees side by side in `af-layout` | A `Claim` nothing reaches | Supported (GSN3-CORE-013) | Done |
| A directed acyclic graph; several parents (§1:2.2.2) | Built: cycles reported and repaired; a second parent given | AF-GSN-001, W47 to W50; `connect.rs`, `wellformed.rs` `nodes_that_support_each_other_are_one_cycle_…` | Relationships as above | Cycles partial (GSN3-CORE-014) | Done (milestone 2, step 9) |
| Only the connections GSN permits | Built: the menus offer them, the file is checked, each problem has its repairs | W1 to W14, AF-GSN-002 to 008, W27, W37, W39; `wellformed.rs`, `repairs.rs` | n/a | Supported (GSN3-CORE-015) | Done |
| Statements written as GSN asks (§1:2.3: a goal a proposition) | Not built as a check; SCCG's guidelines and review ask it of a person | `af-sccg`, `af-review` | n/a | Absent (GSN3-CORE-011) | [Statement form plan](gsn-statement-form.md): review, not the core, and an SCCG pre-check when SCCG publishes one (ST1, decided 5 December 2026) |
| Context in scope below its node (§1:2.2.10, §1:2.2.11) | Read for review | V24 (`INHERITED_CONTEXT`) | n/a | n/a | Done for review |
| Off-diagram decorator (§1:2.2.20) | Built in render: a split SVG export (#454), at the goals and strategies the user picks, kept per user and case; never on the canvas | X2, DX7 to DX10; `af-export` `split.rs`, `tests/split.rs`, `af_layout::check`'s `off_diagram_overlaps`, `ui/e2e/export.spec.ts` | None: export only (decided 2026-09-19); gap row 14 | Absent (GSN3-CORE-012) | Done ([diagram export plan](diagram-export.md) X2, 6 December 2026) |

## Pattern Extension (§1:3)

| Construct | Rust tool | Evidence | SACM carrier | C++ | Plan |
|---|---|---|---|---|---|
| Uninstantiated decorator (Table 1:3-2) | Built: drawn; set and cleared from a node's menu in a pattern file, only cleared in a case (AF-EDIT-069); reported as pattern notation in a case (AF-GSN-011) | R13, W54, W65; `uninstantiated.rs`, `wellformed.rs`, `pattern_file.rs` | `isAbstract` (attribute table) | Drawn, not edited (AF-PAT-001, AF-PAT-009) | Done ([pattern plan](pattern-multiplicity.md) G1, G4; [pattern templates plan](pattern-templates.md) T1) |
| Undeveloped and uninstantiated together | Built: drawn overlaid | R13 | `needsSupport` and `isAbstract` | Drawn (AF-PAT-002) | Done (pattern plan G1) |
| Multiplicity (Table 1:3-1) | Built: read, drawn, set from the line's menu with its label in a pattern file, only removed in a case (AF-EDIT-069); checked (AF-GSN-011, 012), a case's AF-GSN-012 repaired by removing the ball; goes with its line (W37, W21) | R18, E13, W55, W56, W65; `multiplicity.rs`, `set_multiplicity.rs`, `ball_with_line.rs`, `pattern_file.rs` | None in SACM 2.3 (gap row 16); decided: `isAbstract`, an `ImplementationConstraint` and a tag (PT3) | None (AF-PAT-003) | Done (pattern plan G2 to G4; pattern templates plan T1) |
| Optionality | Built, as multiplicity; a label on it is a warning (AF-GSN-013), repaired in a case by removing the label alone | As multiplicity | As multiplicity (PT3, PT4) | None (AF-PAT-004) | Done (pattern plan G2 to G4) |
| Choice, with its "m of n" | Not built: a recorded `Choice` type is not used (AF-VIEW-001) | R1 | None [N], gap row 9; decided: an `ArgumentReasoning` with tags named as SACM 2.4's `Join` (PT10) | Kept as foreign XML; its cardinality absent (GSN3-PAT-005, 006) | Pattern plan G5 |
| Pattern definition and catalogue (§1:3.4) | Partly built: a pattern file, made by File ▸ New Pattern… and known by its abstract root package, with its identifier and version (T1) | R24, W64; `pattern_file.rs` | None: gap row 13; decided: an abstract root `AssuranceCasePackage` and two tags (TP2, TP3) | Absent (AF-PAT-007) | [Pattern templates plan](pattern-templates.md): T1 built; T2, T3, T6 to come |
| Template argument and instantiation data reference (§1:3.5) | Not built | — | None: gap row 17 | Absent (AF-PAT-005, 006) | Out of the [pattern templates plan](pattern-templates.md) (TP16), its later step |
| Instantiating a pattern | Built from a pattern file, one level of balls: Use pattern… on a Goal or the empty canvas, each parameter and ball answered, previewed, one undo step; the pattern copied into the case, read only | W80, W81, R35; `use_pattern.rs` (af-gsn, af-session, af-api), `use-pattern.spec.ts` | `abstractForm` (§8.2), named as the way (PT13) | Absent (AF-PAT-010) | [Pattern templates plan](pattern-templates.md), decided: T4 done; a ball under a ball T7, then T8 to T10 |

## Modular Extension (§1:4)

| Construct | Rust tool | Evidence | SACM carrier | C++ | Plan |
|---|---|---|---|---|---|
| Module, and its argument view | Partly: each argument package is a diagram of its own, opened from the Case Explorer; the module symbol drawn in an away element's compartment (M1); a module added, renamed and, when empty, removed from the Case Explorer (M2) | A5, A6 of the [ACP plan](milestone-2-acps.md); `of_package` in `crates/af-gsn/src/view.rs`, tested by `package_view.rs` `a_package_draws_its_nodes_and_marks_the_ones_its_lines_reach_elsewhere`; W34, W51; W57 to W59, `crates/af-gsn/tests/module.rs`, `ui/e2e/modules.spec.ts` | `ArgumentPackage` [M] | Packages edited, no module notation (AF-STD-016, AF-MOD-001) | Done for a second module ([modular plan](modular-extension.md) M2); the symbol in an away element (M1, MX14) and as a module reference (M8) |
| A module holding modules (§1:4.1.3) | Built: a module made inside a module of modules from the Case Explorer, renamed and removed when empty; a node refused in a package that holds modules (AF-EDIT-086) and a module in one that holds an argument (AF-EDIT-087); a module of modules with no argument opens its architecture view (K3), from its row and from a module reference naming it; a mixed file drawn as it is with SACM-PKG-001. In the whole case a nested package is drawn as its elements | R32, W75, W76; `view.rs` `a_nested_package_is_drawn_as_its_elements`, `crates/af-gsn/tests/nested_modules.rs`, `ui/e2e/nested-modules.spec.ts` | A nested `ArgumentPackage` (§11.4) | Packages only | Modular plan MX21 (decided 5 December 2026: a package holds an argument or modules, not both), M10 (built 6 December 2026); its architecture view in the [contracts and architecture plan](modular-contracts.md) (CA9, K3) |
| Away goal | Read: drawn with the cited goal's identifier, texts and undeveloped mark and its module in a compartment, which opens it; directly or through an interface citation; a citation that is no away element drawn neutral with its code (AF-VIEW-004, 019 to 021). Added from the add menu, by support or as context; its texts read-only; nothing under it; what it cites not removed (M3) | R12, R19 to R23, W60 to W63; `crates/af-gsn/tests/away.rs`, `away_add.rs`, `ui/e2e/away.spec.ts`, `away-add.spec.ts` | `Claim` with `isCitation` and `citedElement`, `asCited` or as its kind [M] | Supported (AF-MOD-003) | Read in modular plan M1; added in M3 (built) |
| Away assumption, away justification | Read, as an away goal: a shallow semi-ellipse on a body and its compartment, with its letter at the top right; added as context, as an away goal is | R19, W60 to W63 | `Claim` [M] | Supported (AF-MOD-006) | Read in modular plan M1; added in M3 (built) |
| Away solution | Read: a semi-circle on a body and its compartment, with the cited solution's identifier and texts, directly or through an interface citation. Added under a Goal, joined as evidence; its location, version and date the cited one's; not a row of the evidence registers | R25, W66 | `ArtifactReference` [M] | Supported (AF-MOD-004) | Modular plan M4 (built) |
| Away context | Read: a rectangle with its top corners rounded on its compartment, with the cited context's identifier and texts. Added under a Goal or a Strategy, joined as context | R25, W66 | Contested in the GSN ecores, left preserved [G]; in a SACM file an `ArtifactReference` citation (MX7) | Supported (AF-MOD-005) | Modular plan M4 (built) |
| A relationship between nodes of two packages, as real files have (8 of 49 in `oasc-ja`, 23 of 128 in the large case) | Read: drawn as one argument, the node of the other package marked with its name in a package's diagram; never made by the editor (AF-EDIT-020) | A5, A6; W22, W48 | Legal SACM; no GSN construct | Not built (AF-MOD-002) | Modular plan MX12: kept as it is |
| Module reference | Built: an `ArtifactReference` naming one argument package, drawn as a rectangle with a tab at the top left and the module identifier, which opens the module; added under a Goal in support or as context and under a Strategy as context; nothing under it; AF-GSN-017 and 019 | R27, W68, W69; `crates/af-gsn/tests/references.rs`, `crates/af-layout/tests/layout.rs` `mx17_…`, `ui/e2e/references.spec.ts` | `ArtifactReference` with `referencedArtifactElement` [M] | Not built (AF-MOD-007) | Modular plan M8 (built) |
| Contract reference | Read: drawn with its two tabs and the binding's name; opens its contract module from either tab, its identifier and Element Properties (R30), except one an assurance case package's interface or binding holds (AF-VIEW-022); not added by the editor; AF-GSN-017 and 018, and AF-GSN-021 inside a contract module | R28; as a module reference; `crates/af-gsn/tests/contract_module.rs`, `ui/e2e/contract-module.spec.ts` | `ArtifactReference` naming an `ArgumentPackageBinding` [M] | Not built (AF-MOD-008) | Modular plan M8 (read); opened with the [contracts plan](modular-contracts.md)'s K1 (built); added with K2 |
| Contract module (§1:4.7) | Read: a binding is a diagram of its own, opened from its Case Explorer row ("Contract module") and from a contract reference; its citations away elements through the participants' interfaces, lines from them allowed; an element of its own drawn by the ordinary rules with SACM-PKG-001; an away goal there does not repeat the contract mark (R31). A module or contract reference (AF-GSN-021), the contract mark (AF-GSN-022) and the public decorator (AF-GSN-023) in one are errors; an away element citing what no participant publishes a warning (AF-GSN-024); a goal its top away goal cites that is supported in its own module an error (AF-GSN-026), and support through it that goes round too (AF-GSN-025, K4). Built: made from the Case Explorer between two or more modules with an interface each, given away elements in its diagram from the participants' interfaces as Table 1:4-2 joins them, renamed and removed when empty; what it may not hold refused (AF-EDIT-080 to 085, W71 to W74). A contract reference is followed by EV.1 and a packet's evidence path | R30, R31, W71 to W74; `crates/af-gsn/tests/contract_module.rs`, `contract_edit.rs`, `crates/af-layout/tests/layout.rs` `k1_…`, `ui/e2e/contract-module.spec.ts`, `contract-module-edit.spec.ts` | `ArgumentPackageBinding` [M] | Not built (AF-MOD-008) | [Contracts and architecture plan](modular-contracts.md), K1 and K2 (built 6 December 2026); what it holds decided (CA4, 5 December 2026), the rest decided as a set (5 December 2026) |
| Contract as a table (§1:4.7.1, Table 2:9-1) | Built: a contract module shown as its contract table in place of its diagram (Diagram \| Table beside the zoom controls), derived and read-only: its participant modules with their interfaces; the goals matched, each goal requiring support with the goal addressing it, a goal at the top that nothing addresses said so and counted; the context and solutions it holds consistent; the away element references between its participant modules, resolved or not published, counted. A row opens its element in the diagram. An agent reads every contract module's table in `case_overview` | "The contract table" of the mapping record; `crates/af-gsn/tests/contract_table.rs`, `crates/af-api/tests/agent.rs` `k5_…`, `ui/e2e/contract-table.spec.ts` | None needed: derived from the `ArgumentPackageBinding` and its participants | Not built | [Contracts plan](modular-contracts.md) K5 (CA14, built 7 December 2026) |
| Module interface (§1:4.6) | Kept; its citations are what the module publishes | R15, R26 | `ArgumentPackageInterface` (§11.6); GSN Metamodel v2.2 disables it, gap row 10 | Read for the public decorator; one made when a module has none (W67) | Modular plan M7 (built) |
| Public decorator; private is its absence (§1:4.7.4) | Drawn at the node's top right: inside a Goal or Context, outside an ellipse or circle | R26, W67 | A citation in an `ArgumentPackageInterface` of its module (MX16) | Built: set and cleared from the node menu; with an interface only what it publishes is cited (AF-EDIT-073), and AF-GSN-016 warns of anything else | Modular plan M7 (built) |
| To be supported by contract | Built: drawn below the goal in place of the undeveloped mark, combined with the uninstantiated mark; set and cleared from a Goal's menu, replacing the undeveloped mark; refused on a supported goal and a counter goal, and support refused under a marked goal (AF-EDIT-077, 078); a marked goal supported in its module an error (AF-GSN-020); EV.1 and AF-REG-004 treat it as undeveloped. In a contract module an error (AF-GSN-022), not repeated by an away goal there (R31); not yet refused by the editor (CA7, K2) | R29, W70; `crates/af-gsn/tests/contract.rs`, `crates/af-layout/tests/layout.rs` `mx18_…`, `ui/e2e/contract.spec.ts` | `needsSupport` and a TaggedValue `assuranceForge.gsn.supportedByContract` = `true` (attribute table) | Not built (AF-MOD-012) | Modular plan M9 (built) |
| Architecture view, module relationships, interface connectors (§1:4.4, §1:4.5) | Built: derived and read-only, the whole case's from its Case Explorer row and each module of modules' from its own (and its menu, for a mixed one); module and contract symbols in the full form with identifier and description; one line per pair of symbols, support, context or composite either way (Table 1:4-4), read through away elements, direct relationships, module references and contracts, at the level shown, an ACP's confidence argument not drawn; an interface connector labelled with the interface where a relationship goes through it; a click on a symbol opens its module, or a module of modules' architecture view; exported as SVG and in the interactive page | `crates/af-gsn/tests/architecture.rs`, `crates/af-layout/tests/architecture.rs` (`connectors_misplaced`), `crates/af-api/tests/core.rs`, `crates/af-api/tests/export.rs`, `ui/e2e/architecture.spec.ts` | Derived, nothing stored; SACM 2.4 draft §15.3 (gap row 11) | Built (AF-MOD-010) | [Contracts and architecture plan](modular-contracts.md), K3, decided (5 December 2026), built 6 December 2026 |
| Away goals not developed in their module, and the cross-module checks (§1:4.3.2, §2:9.4.2) | Built: a line from an away element (AF-GSN-014, error), an away element's own text that differs from the cited element's (AF-GSN-015, warning), each under its kind's requirement; a citation that names nothing or another file drawn neutral with its code (AF-VIEW-019, 020). Circular support across modules, followed through away elements, module and contract references and contracts (AF-GSN-025, error), and a goal a contract's top away goal cites that is supported in its own module (AF-GSN-026, error), both under GSN3-MOD-014; two modules supporting each other through separate branches are no problem, and a circle within one package stays AF-GSN-001 | `wellformed.rs`, `crates/af-gsn/tests/away_checks.rs`, `cross_module.rs`, `ui/e2e/away-checks.spec.ts`, `cross-module-checks.spec.ts` | n/a | Partial: an unresolved citation, an away goal argued here (GSN3-MOD-014 absent) | Modular plan M5 (built); [contracts plan](modular-contracts.md) K4 (built 6 December 2026) |
| Identifiers unique per module (§1:4.2.2) | Built: AF-GSN-009, W15's refusal and W38's renumbering count one module, so a file numbered per module opens with no problem; W10 still numbers above every identifier in the file; where the whole case shows two modules' nodes with one identifier (the diagram, the Argument Navigator, the problem list, the registers, an agent, the export), each is `[Module]G1` (§2:9.6.4) | T1, W10, W15, W38, AF-GSN-009; `crates/af-gsn/tests/identifiers.rs`, `crates/af-api/tests/identifiers.rs`, `crates/af-layout/tests/layout.rs`, `ui/e2e/identifiers.spec.ts` | n/a | Whole file | Modular plan MX22 (decided 5 December 2026), M11 (built 6 December 2026) |
| Modules in separate files (§2:9.7.1) | Not built | — | A `citedElement` `href` (libSACM ADR 0040) | Not built (#454: one file) | [Module files plan](modular-files.md): linked files, read-only (SF1, decided 5 December 2026) |

## Confidence Argument Extension (§1:5)

| Construct | Rust tool | Evidence | SACM carrier | C++ | Plan |
|---|---|---|---|---|---|
| ACP on SupportedBy and InContextOf (Table 1:5-1) | Built: added with a description, a goal in this module or a confidence argument, linked to a goal, removed; a circular confidence argument refused (AF-EDIT-034, AF-EDIT-122) and reported (AF-GSN-035, #954) | E11, W33 to W36, R17; `acps.rs` | `Assertion.metaClaim` (gap row 5) | Supported with tags of its own (AF-ACP-001, 002) | [ACP plan](milestone-2-acps.md), done |
| ACP on a Solution or a Context (§1:5.2.2, Table 1:5-2) | Blocked: the menu says it comes with SACM 2.4 (AF-EDIT-030) | W33 | None: gap row 7 (SACM24-83) | Supported with tags of its own (AF-ACP-005) | [Blocked](#blocked-by-sacm-23): the user decides later (gap row 7) |
| ACP identifier (§1:5.2.3) | Built: the confidence Claim's identifier, `ACP1` | W34, A4 | The Claim's identifier (T1) | Supported (AF-ACP-003) | Done |
| `ACP1[Module]` when the argument is elsewhere | Built | E11's label; `af-layout` | The Claim's package | Not drawn (AF-ACP-009) | Done |
| Confidence argument as text, or a goal in another module (§1:5.2.3) | Built | R17, W34, W36 | A description `Claim`; a `Claim` in another `ArgumentPackage` | Supported (AF-ACP-008) | Done |
| Confidence argument as a goal in the local argument (§1:5.2.3) | Built: Add ACP with Goal in This Module makes a top goal `ACPn` in the line's package; Link ACP to offers the top goals of the line's own package too, but the one whose argument holds the line (AF-EDIT-034); removing the ACP keeps or deletes a goal it made, with what is under it | E11, W34 to W36; `acps.rs` `w34_a_local_goal_is_a_top_goal_of_the_lines_package`, `w35_a_local_goal_made_for_its_acp_is_kept_or_deleted_with_it`, `w36_a_line_may_name_a_top_goal_of_its_own_package`; `ui/e2e/acps.spec.ts` | A `Claim` in the line's `ArgumentPackage` | Supported (AF-ACP-008) | [ACP plan](milestone-2-acps.md#later-goals-decided) A9, A10, G7, decided (5 December 2026), built 9 December 2026 (AF-ACP-101) |
| Risk and confidence arguments told apart | Built: a confidence argument is the Claim an ACP names and what is under it, a confidence module a package whose top goals all are; said in Element Properties, on the Case Explorer's row and by `element` over MCP | R38; `acps.rs` `a11_*`, `core.rs`, `agent.rs`, `ui/e2e/acps.spec.ts` | None needed: derived from `metaClaim` (A11, decided 5 December 2026); the C++ tag kept and not read | A tag of its own (AF-ACP-010) | [ACP plan](milestone-2-acps.md#later-goals-decided) A11, G8, decided (5 December 2026), built 9 December 2026 |

## Dialectic Extension (§1:6)

| Construct | Rust tool | Evidence | SACM carrier | C++ | Plan |
|---|---|---|---|---|---|
| Counter goal, counter evidence (§1:6.2.2) | Built | W30, W31, R9; `challenge.rs` | `isCounter` on `AssertedInference`, `AssertedEvidence` (gap row 4) | Supported (AF-DIA-001, 002) | [Challenges plan](milestone-2-challenges.md), done |
| Challenges, of an element, a relationship or a challenge (Table 1:6-2) | Built, and moved | E5, W29, W32; `challenge.rs`, `view.rs` `e5_…` | As above | Supported (AF-DIA-003, 004) | Done |
| Defeated, on a Goal, Assumption or Justification | Built: drawn with the cross, as the declaration it replaced or its recorded type (neutral, AF-VIEW-002, with neither); marked and cleared from its menu where a challenge targets it (G6); a warning where none does (G7, AF-GSN-034); said by af-mcp, the review packet, the claims register and the Navigator (G8) | R7, W87, W88, V34; `crates/af-gsn/tests/defeat.rs`, `defeat_commands.rs` | `defeated` (gap row 1; SACM 2.4 beta 1 replaces it with `isDefeated`) | Not built (AF-DIA-005) | [Challenges plan](milestone-2-challenges.md#defeat-decided) DF2, DF3, G5, G6 and G8 built, G7 decided (5 December 2026) |
| Defeated, on SupportedBy or InContextOf | Built: drawn as the line it is, with the cross on its first edge; marked and cleared from its menu where a challenge targets it (G6); a warning where none does (G7, AF-GSN-034); said by af-mcp, the review packet and the claims register (G8) | E5a, W87, W88, V34; `crates/af-layout/tests/defeat.rs`, `crates/af-gsn/tests/defeat_commands.rs` | `defeated` on the relationship (gap row 2) | Not built (AF-DIA-005) | [Challenges plan](milestone-2-challenges.md#defeat-decided) DF1, DF4, G5, G6 and G8 built, G7 decided (5 December 2026) |
| Defeated, on a Strategy, Solution or Context | Blocked | — | None: gap row 3 | Not built (AF-DIA-006) | [Blocked](#blocked-by-sacm-23): the user decides later |
| In doubt | Nothing to build: GSN v3 defines Defeated as its one status (§1:6.2.4); "in doubt" is what an unresolved challenge means (§1:6.3.8) | — | n/a | Not built (AF-DIA-007) | None needed |

## Deprecated extensions (Annex 2:A)

Strategy choice, criterion, constraint, stakeholder, problem and model are
"considered by the standard as deprecated … their use is discouraged"
(2:A.1, 2:A.2). None is built, none has a SACM carrier, and a recorded type of
one would not be used (AF-VIEW-001). Not planned: the standard replaces each
with a context, or a strategy choice with the pattern's choice.

## Across the notation

| Construct | Rust tool | Evidence | Plan |
|---|---|---|---|
| SVG export (one geometry with the canvas) | Built: File ▸ Export ▸ Diagram as SVG…, the diagram shown or every module, light or dark, the faces subset and embedded; the gallery writes through it | `crates/af-layout/src/svg.rs`, `crates/af-export` | [Diagram export plan](diagram-export.md) X1, built; the split in X2; its interactive sibling (issue #564) in X3 to X7, all built: the page (X3, X4), the website kit (X5), the website's files (X6), and evidence locations, problems and review findings, each offered and off by default (X7) |
| GSN Metamodel files (`gsn_:` types) | Opened read-only, built 9 and 10 December 2026 (GF-1): read tolerantly with every GSN class declared a subclass of its SACM class, drawn by its class (R1 extended), the ends of SupportedBy and InContextOf swapped in memory with their `href`s, never edited or saved over (AF-OPEN-005, AF-EDIT-126, AF-SAVE-013), in both shells and over MCP. The GSN attributes (undeveloped, uninstantiated, isPublic, toBeSupportedByContract, isMany, isOptional) drawn by value; a Context, a Choice and an AwayContext drawn neutral with their text and lines (AF-VIEW-028 to 030) | R1; `crates/af-api/src/gsn_metamodel.rs`, `crates/af-gsn/src/metamodel.rs`, `crates/af-api/tests/gsn_metamodel.rs`, `ui/e2e/gsn-metamodel.spec.ts` | [GSN Metamodel files plan](gsn-metamodel-files.md): read-only first, imported later (GM1, decided 5 December 2026) |

## What is missing

Every row above that is not Built, except four that need nothing more: a
Context written as a Claim and "in doubt" (Nothing to build), the context in
scope below a node (Read for review), and the relationships between packages,
which the modular plan keeps as they are (MX12).

| Missing | Kind | Plan |
|---|---|---|
| Choice | Not built | Pattern G5 |
| A second module made in the editor; the module symbol (AF-MOD-001) | Built: a module added, renamed and removed (M2); the symbol in an away element (M1) and as a module reference (M8) | Modular M2, M8 |
| A module holding modules drawn as one | Made and kept apart from an argument (M10); drawn as its architecture view (K3) | Modular MX21 (decided), M10 (built); contracts and architecture K3 (built) |
| Cross-module checks | Not built | Modular M5 |
| Public decorator, interfaces | Built: drawn, set and cleared; one interface per module edited, several read | Modular M7 |
| Module and contract references | Built: read, drawn and opened; a module reference added. A contract reference is not added | Modular M8; contracts K1 (opened), K2 |
| To be supported by contract | Not built | Modular M9 |
| Identifiers unique per module | Built: per module, `[Module]G1` where two are shown together | Modular MX22 (decided), M11 (built) |
| Modules in separate files | Not built | [Module files plan](modular-files.md) (decided) |
| Contract modules, architecture view | Contract modules read and drawn (K1), made and edited (K2); the architecture view built (K3) | [Contracts and architecture plan](modular-contracts.md) (decided) |
| A goal of the local argument made or linked as an ACP's confidence argument | Built, 9 December 2026 | ACP plan A9, A10, G7 |
| Risk and confidence arguments told apart (AF-ACP-010) | Built, 9 December 2026 | ACP plan A11, G8 |
| Defeated decorator on claims and relationships | Drawn (G5), marked and cleared (G6), the warning where no challenge targets it (G7), said to agents, reviewers and the outline (G8), 9 December 2026 | Challenges plan, Defeat (decided) |
| Pattern definitions, templates, instantiation | A pattern file, its description and parameters built (T1 to T3), and its use in a case (T4); the library and a ball under a ball not built | [Pattern templates plan](pattern-templates.md), decided; template arguments (§1:3.5) after it |
| Statement form checked | Not built | [Statement form plan](gsn-statement-form.md) (decided) |
| GSN Metamodel files read | Opened read-only (GF-1, built 9 and 10 December 2026), with the GSN attributes and the Context, Choice and AwayContext drawn; the import (GF-2) not built | [GSN Metamodel files plan](gsn-metamodel-files.md) (decided) |
| Undeveloped Strategy; ACP on Solution or Context; defeat of Strategy, Solution or Context | Blocked | None: [blocked by SACM 2.3](#blocked-by-sacm-23), the user decides later |

## Blocked by SACM 2.3

Three constructs GSN v3 defines have no place in SACM 2.3, so the tool does
not offer them and does not invent a place for them. **Each stays blocked
until the user decides how to proceed**; no plan builds them. What would
unblock each, and the ways forward, are in the gap report's
["Blocked in Assurance Forge"](../standards/sacm-gsn-metamodel-gaps.md#blocked-in-assurance-forge-and-what-would-unblock-each);
the standards feedback is tracked in issue #200.

| Blocked | Why | What would unblock it |
|---|---|---|
| The undeveloped mark on a Strategy (gap row 15) | A Strategy is an `ArgumentReasoning`, which has no `assertionDeclaration` to hold `needsSupport` | Nothing yet: SACM 2.4 beta 1 drops `needsSupport` altogether, so the RTF needs to hear of it; or a tag of our own |
| An ACP on a Solution or a Context (gap row 7) | Both are `ArtifactReference`s, which have no `metaClaim` | SACM 2.4's `Claim.subject` (SACM24-83, in beta 1), as the ACP plan decided (A2); or a tag of our own now |
| Defeat of a Strategy, a Solution or a Context (gap row 3) | None of them is an `Assertion`, so none has `defeated` | SACM 2.4's `isDefeated` on every argument element (beta 1); for a Strategy, possibly the defeat of the inference it is the reasoning of, as its challenge is carried (W29) |

## Recommended order of work

1. **Pattern G1 to G4.** Decided by the user on 3 December 2026, with a
   need in hand (issue #670, the security case's 99 commands). G1 is small
   and retires AF-VIEW-005 for nodes.
2. **Modular M1 to M3.** Decided by the user on 3 December 2026. The largest gap against
   the C++ application, which drew and added away goals; other tools write
   citations today. M1, which only reads and draws, is built (4 December
   2026); M2, which makes a second module, is built (4 December 2026);
   M3, which adds away elements, is built (4 December 2026).
3. **Modular M4 to M6.** Away solutions and contexts, the checks, and what
   an agent sees. M4, M5 and M6 are built (5 December 2026).
4. **SVG export, with the off-diagram decorator.** Milestone 1 named the
   export, and the decorator is decided (#454) and waits only for it.
   Planned in the [diagram export plan](diagram-export.md), with the
   interactive export for documentation sites after it. The user decided on
   5 December 2026 that it comes here, after modular M4 to M6 (DX24). The
   SVG export (X1, 5 December 2026) and its split with the off-diagram
   decorator (X2, 6 December 2026) are built.
5. **The defeated decorator** (challenges plan, G5 drawn, G6 marked and cleared, G7 a warning where no challenge targets it and G8 said to agents and reviewers, all on 9 December 2026); its carrier
   decided by the user on 5 December 2026 (DF2). The challenges are built and defeat is half of what they are
   for. SACM 2.4 beta 1 moves defeat to `isDefeated`, and the decided
   carrier moves with it.
6. **The ACP plan's G7 and G8.** Small: a local confidence goal (G7), and
   risk and confidence arguments told apart without a carrier (G8), both
   built 9 December 2026.
7. **Pattern G5 (choice), then modular M7 to M9.** Each has its decisions
   already decided.
8. **Modular M10 and M11** (a module holding modules, identifiers per
   module), MX21 and MX22 decided by the user on 5 December 2026. Both are
   built (6 December 2026).
9. **Contract modules and the architecture view** (K1 to K5), after M7 to
   M10; what a contract module holds decided (CA4). K1 to K4 are built
   (6 December 2026), K5 on 7 December 2026.
10. **GSN Metamodel files, read-only** (GF-1); the import (GF-2) after
    libSACM#170, reading preserved content by value (GM1, decided; GM6's
    LIB-EDIT-016 is in sacm 0.7.0). **Modules in separate files**
    as linked, read-only files (SF-1 to SF-4; SF1, decided).
11. **Statement form** (ST1, decided): the SCCG issue (SS-1) costs little
    and can go at any time; the pre-check when SCCG publishes it.

Pattern definitions, a library of patterns and their instantiation are
planned in the [pattern templates plan](pattern-templates.md) (decided);
template arguments with instantiation data (§1:3.5) need a carrier neither
metamodel has (gap row 17) and come after it. The blocked constructs wait for
the user's decision.
