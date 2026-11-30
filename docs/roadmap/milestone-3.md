# Milestone 3: registers and guidance

**Authority: plan.** This page says what milestone 3 holds, in what order its
steps come, and what was decided for all of them. Each step gets a page of
its own, as milestone 2's did. It is short-lived: when the last step is done,
what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

## The outcome

The third milestone of the [Phase 0 release plan](rust-rebuild-phase-0.md#releases):
"Evidence and CSE registers, per-case terminology with term detection, the
SCCG guideline catalogue, the full problem list." Milestone 2 (Edit) is built
but for content in several languages, which waits on the decisions recorded
in #523.

What it needs from libSACM, the Artifact and Terminology models, is in sacm
0.4.0: the element kinds of SACM 2.3 clauses 10 and 12, their validation
(SACM23-TERM-*, SACM23-ART-*), and the operations that make and change them
(`CreateTerminologyPackage`, `CreateTerm`, `CreateCategory`,
`CreateExpression`, `CreateArtifactPackage`, `CreateArtifact`,
`CreateResource`, `SetLocation`, `SetValue`). Nothing waits on libSACM.

The C++ application's capabilities are the reference for behaviour
([capability matrix](../reference/cpp-capability-matrix.md)): AF-ENG-008
(evidence register), AF-ENG-009 (CSE register), AF-ENG-010 and AF-ENG-011
(terminology, term detection, promotion to context), AF-METH-001 (the problem
list and its attention model) and AF-METH-002 (the SCCG guideline catalogue).

## The steps

| Step | What | Waits on |
|---|---|---|
| 1 | **Terminology** ([its plan](milestone-3-terminology.md)): the case's glossary (a `TerminologyPackage`, its terms and categories) shown and edited, the terms a node's text uses found, underlined and shown, and a term added as context | Nothing |
| 2 | **Evidence register** ([its plan](milestone-3-evidence.md)): each piece of evidence, its kind and location, and what it supports; located on the diagram, given a location | A table in DATUM |
| 3 | **CSE register** ([its plan](milestone-3-cse.md)): each pairing of a claim with its evidence, read only at first (M3), and optional: off until a user turns it on (CS11) | A table in DATUM; step 2 |
| 4 | **The full problem list** ([its plan](milestone-3-problems.md)): problems marked on the diagram's nodes, filters, and the problems of the registers and the glossary, mostly information, and no CSE problem while its tab is off | Steps 1 to 3, for their problems |
| 5 | **The SCCG guideline catalogue** ([its plan](milestone-3-sccg.md)): SCCG 0.11.0 built in, browsed by category and element role, each node's profile, and the deterministic pre-checks in the problem list | Nothing (M5) |

## Decisions

| | Decision | Why |
|---|---|---|
| M1 | Terminology comes first | Decided by the user on 28 November 2026. It is built from DATUM's existing parts, while the registers wait on a table |
| M2 | The registers wait for a table in DATUM, which DATUM's owner was asked for on 28 November 2026; the application does not build one | DATUM is the interface's one design system, and a missing part is raised there, not made in the application |
| M3 | The CSE register is read-only at first: it lists the pairings and writes nothing. Where an assessment (owner, criteria, status, notes) is stored is decided in its step | Decided by the user on 28 November 2026. SACM 2.3 has no field for an assessment; the C++ application wrote `assuranceForge.cse.*` tagged values, which other tools keep but do not understand |
| M4 | The glossary and the registers are tabs of the bottom dock, beside Problems. Choosing a row shows its element on the diagram, as choosing a problem does | Decided by the user on 28 November 2026. The diagram stays in view while a register is read |
| M5 | The SCCG catalogue is SCCG 0.11.0, and comes last | Decided by the user on 30 November 2026. The earlier decision (28 November) waited for 0.11.0; it came the same day as 0.10.0 was built in, and the pin moved to it |

## Out of scope

- AI review and agents (milestones 4 and 5).
- Assessments in the CSE register until its step decides where they live (M3).
- The C++ application's project file, audit log and register assessments kept
  outside SACM (AF-ENG-001, AF-ENG-016): a case is its SACM files (Phase 0).
