# SACM sample cases

Assurance cases in SACM 2.3 XMI, for tests and for trying the application.

| File | Elements | What it is |
|---|---:|---|
| `sample.sacm.xmi` | 24 | A minimal case with a terminology package and an artifact package. |
| `sacm_example_core_argument.sacm.xmi` | 24 | A small braking argument with one argument package and nothing else. |
| `assurance-forge-example.sacm.xmi` | 47 | The welcome page's example: a braking argument with every GSN element and mark the editor supports (each node kind, an undeveloped Goal, a counter goal of a line and counter evidence of a Goal, an ACP with a description and one with a confidence argument in a second package), with descriptions in English and Japanese. Written by hand on 2026-11-28; `crates/af-gsn/tests/example.rs` holds it to that. |
| `open-autonomy-safety-case.updated.v2.sacm.xmi` | 465 | The Open Autonomy Safety Case, in English. |
| `oasc-ja.sacm.xmi` | 581 | A variant of the same case, with English and Japanese text. |
| `safety-case-sanitized-strict.sacm.xmi` | 1,090 | The largest case: 15 argument packages. |
| `gallery-shared-support.sacm.xmi` | 31 | Layout gallery: a goal and evidence supporting more than one parent, at different depths. |
| `gallery-attachments.sacm.xmi` | 43 | Layout gallery: a goal and a strategy with several contexts, assumptions and justifications, and a context of two goals. |
| `gallery-long-text.sacm.xmi` | 23 | Layout gallery: long names and a long statement, identifiers with no break opportunity, a URL. |
| `gallery-japanese.sacm.xmi` | 23 | Layout gallery: statements in Japanese and English, Japanese mixed with Latin terms, one statement only in English. |
| `gallery-roots-and-cycle.sacm.xmi` | 25 | Layout gallery: two roots, a cycle of three goals, and a goal that supports itself. |
| `terms.sacm.xmi` | 29 | Written by hand on 2026-11-28 for terminology: two terminology packages, terms with names, values, definitions in English and Japanese, categories and a source, an expression, a Japanese term, statements that use them (the longest term, word boundaries, case, Japanese) a statement that is a term (`ExpressionLangString`) an ACP description that uses one, and a term as context (C1, of the hazard, on G2; L7). `crates/af-terms/tests/glossary.rs` holds it to that. |
| `evidence.sacm.xmi` | 53 | Written by hand on 2026-11-30 for the evidence register: evidence citing an `Artifact` and a `Resource` with a URL, a relative path, a location in English and Japanese, a `Resource` two pieces of evidence share, two `Resource`s and an `href`, evidence that cites nothing, a location that is a term (`ExpressionLangString`), counter evidence of a goal, of a line and of that challenge, an `Artifact` whose name is a term, a Solution by its recorded type linked to nothing, and three references that are not evidence (one reached by nothing, a Context, a term context). `crates/af-registers/tests/evidence.rs` holds it to that. |
| `cse.sacm.xmi` | 40 | Written by hand on 2026-11-30 for the CSE register: one evidence relationship carrying two pieces of evidence and an ACP, evidence for a goal under another goal, a Solution under a Strategy (its type recorded, R1), counter evidence of a goal and of a line, evidence linked to nothing, and a Context. `crates/af-registers/tests/cse.rs` holds it to that. |
| `challenges.sacm.xmi` | 47 | Written by hand for the layout: context on both sides of a goal, and a challenge of a claim, of a context, of a line of support, of a line of context, of an inference with a Strategy and of another challenge. |
| `problems-registers.sacm.xmi` | 45 | Written by hand on 2026-11-30 for the problems of the registers and the glossary: evidence for nothing, with no location and with an `href`, Resources nothing cites, named and not, two terms with one text, terms with no definition, acronyms in English and Japanese, a claim with nothing under it, an undeveloped one and one only challenged. `crates/af-problems/tests/registers.rs` holds it to that. |
| `no-problems.sacm.xmi` | 4 | Written by hand on 2026-11-30: one undeveloped Goal, a case with no problem of any kind. |
| `review-packets.sacm.xmi` | 63 | Written by hand on 1 December 2026 for SCCG review packets (milestone 4, step 3), a small AEB argument: a top claim with a context, an assumption and two terms; a Strategy with a justification; a claim supported directly by evidence and challenged by a counter goal; a context of two goals; a claim developed through two Strategies, with a sub-claim under both; evidence versioned, dated and located, a whole report, and a live wiki page; and a claim supported directly by a sub-claim with nothing below. Each node has a short name apart from its identifier; statements in English and Japanese. `crates/af-review/tests/packets.rs` holds it to that. |
| `prechecks.sacm.xmi` | 36 | Written by hand on 30 November 2026 for SCCG's pre-checks: a claim decomposed through a Strategy, one supported directly by a sub-claim, one directly by evidence, one with nothing below and one undeveloped; evidence precise and versioned, a whole report with nothing controlled, a live wiki page, the same captured, evidence citing nothing, and evidence whose text states its revision. `crates/af-sccg/tests/prechecks.rs` holds it to that. |
| `pattern.sacm.xmi` | 32 | Written by hand on 3 December 2026 for the pattern plan's G2 and the layout gallery: the 99-command example, a Goal over every command of the desktop shell, a Strategy over each command with the list as its context, and below it an uninstantiated Goal on a solid ball labelled "one per command (99)", with a second constraint that is not the label; under that, a context on a labelled ball, a sub-goal with evidence on a ball without a label, and an undeveloped, uninstantiated goal on a hollow ball; labels in English and Japanese. `crates/af-gsn/tests/multiplicity.rs` holds it to that. |
| `pattern-file.sacm.xmi` | 34 | Written by hand on 5 December 2026 for the pattern templates plan's T1: `pattern.sacm.xmi`'s 99-command example as a pattern file, its root `AssuranceCasePackage` abstract (TP2) and named "Argument over each command", with its identifier `argument-over-each-command` and version `1.0` as tagged values (TP3). It opens in the pattern editor, reads strictly with no diagnostic, and raises no AF-GSN-011. `crates/af-gsn/tests/pattern_file.rs` holds it to that. |
| `multiplicity.sacm.xmi` | 68 | Written by hand on 3 December 2026 for R18: multiplicity as another tool may write it. Balls drawn (labelled, unlabelled beside a constraint no tag names, hollow, the same value twice, on a concrete element, on a context line) and what is kept and not drawn: an unknown value (and its label, with no ball to go beside), two values that disagree, an element no line reaches, one only a cited line reaches, one two lines reach, a tag on a relationship, two labels, a label on a hollow ball, one naming another element's constraint, one naming a constraint with no text, and one where no ball is; and none for an assurance claim point's description that carries the tag. `crates/af-gsn/tests/multiplicity.rs` holds it to that. |
| `modular.sacm.xmi` | 52 | Written by hand on 4 December 2026 for away elements (modular plan, M1; R19 to R23) and the layout gallery: a vehicle module whose goal cites claims of a braking module as away goals (one `asCited`, one `asserted` of an undeveloped goal, one through the braking module's interface), away assumptions and away justifications (`asCited` and as their kind, one with its recorded role); and four citations that are not away elements, one of its own package, one declared as another kind, one that names nothing and one of another file. Extended on 5 December 2026 (M4; R25): two away solutions citing the braking module's test report, one through its interface, an away context citing its operating conditions, and an `ArtifactReference` citing a goal, which is no away element. Extended on 5 December 2026 (M7; R26): the braking module's interface cites every element the vehicle module cites, so each is public and drawn with the public decorator. Statements in English and Japanese. `crates/af-gsn/tests/away.rs` holds it to that. |
| `modular-checks.sacm.xmi` | 29 | Written by hand on 5 December 2026 for the GSN checks of away elements (modular plan, M5): a vehicle module whose away goal, citing the braking module's goal, is developed here by a goal and a context (AF-GSN-014 twice); an away solution with an identifier and a statement of its own that differ from the cited solution's (AF-GSN-015); and an away context that repeats its context's name and statement exactly (no problem). `crates/af-gsn/tests/away_checks.rs` holds it to that. |
| `modular-public.sacm.xmi` | 38 | Written by hand on 5 December 2026 for the public decorator and the narrowing by interfaces (modular plan, M7; R26, W67, AF-GSN-016): a braking module whose interface publishes a goal and an assumption, not its other goal, its solution or its context; a steering module with no interface; and a vehicle module citing a published goal directly (no problem), a published assumption through the interface (no problem), the unpublished goal and the unpublished solution (AF-GSN-016 under GSN3-MOD-003 and 004), and the steering goal (no problem); the vehicle module's own interface lists its away assumption as a dependency, so that is public too and its decorator clears its letter. Statements in English and Japanese. `crates/af-gsn/tests/public.rs` holds it to that. |
| `modular-references.sacm.xmi` | 34 | Written by hand on 6 December 2026 for module and contract references (modular plan, M8; R27, R28, W68, W69, AF-VIEW-022) and the layout gallery: a vehicle module whose goal is supported by a module reference to the braking module (with a description of its own) and has the steering module as context, a strategy with the braking module as context, and a goal supported by a contract reference to a binding of the two; the braking and steering modules, and the binding, empty: since K1 of the contracts plan the contract reference opens it as an empty contract module (R30). It reads strictly with no diagnostic and no GSN problem. |
| `modular-contract.sacm.xmi` | 22 | Written by hand on 6 December 2026 for the to-be-supported-by-contract decorator (modular plan, M9; R29, W70) and the layout gallery: a vehicle module whose top goal is argued over its functions, the braking goal to be supported by contract, the steering goal undeveloped, and a pattern goal both to be supported by contract and uninstantiated (Table 1:4-1's combined mark, AF-GSN-011); and a braking module, with its evidence, that a contract will later name. Statements in English and Japanese. `crates/af-gsn/tests/contract.rs`, `crates/af-layout/tests/layout.rs` and `ui/e2e/contract.spec.ts` hold it to that. |
| `modular-contract-checks.sacm.xmi` | 24 | Written by hand on 6 December 2026 for the checks of the mark (modular plan, M9): a goal to be supported by contract that is supported in its module (AF-GSN-020 under GSN3-MOD-013); the tag on an assumption, on an asserted goal and, saying `false`, on a goal declared `needsSupport` (AF-VIEW-023 each, the last drawn undeveloped); and an away goal citing a goal of the braking module to be supported by contract, which shows its mark. Statements in English and Japanese. `crates/af-gsn/tests/contract.rs` and `ui/e2e/contract.spec.ts` hold it to that. |
| `contract.sacm.xmi` | 43 | Written by hand on 6 December 2026 for contract modules (contracts plan, K1; R30, R31) and the layout gallery: a vehicle module whose braking goal is supported by a contract reference, a steering goal to be supported by contract, and an interface publishing the braking goal and the assumption it is made under; a braking module with its evidence and context, and an interface publishing its goal and context; and the contract module between the two interfaces, its participants, beside them in the case: an away goal citing the vehicle's braking goal, supported by an away goal citing the braking module's goal, each in the context of an away assumption or context, every citation through an interface (GSN v3 Figure 2:9-1, Table 1:4-2). Statements in English and Japanese. It reads strictly with no diagnostic and writes back unchanged, and has no GSN problem. `crates/af-gsn/tests/contract_module.rs`, `crates/af-layout/tests/layout.rs`, `crates/af-api/tests/` and `ui/e2e/contract-module.spec.ts` hold it to that. |
| `contract-checks.sacm.xmi` | 30 | Written by hand on 6 December 2026 for what a contract module may not hold (contracts plan, K1; CA6, CA7): a system module holding a vehicle, a braking and a steering module and the contract between the vehicle and braking interfaces; the contract has an away goal published by the system module's interface (AF-GSN-023 under GSN3-MOD-012), one citing the steering module, which takes no part (AF-GSN-024 under GSN3-MOD-003), and an away solution citing braking evidence its interface does not publish (AF-GSN-024 under GSN3-MOD-004, in place of AF-GSN-016). Statements in English and Japanese. `crates/af-gsn/tests/contract_module.rs` and `ui/e2e/contract-module.spec.ts` hold it to that. |

"Elements" counts every element with an id, descriptions included.

## Where they come from

The five `gallery-*` files were written on 2026-11-22 by `make_gallery.py`
(`python -I testdata/sacm/make_gallery.py testdata/sacm`) for the layout
gallery (`cargo run -p af-layout --example gallery`). They use only the
encodings of the reading rules in `docs/standards/sacm-gsn-mapping.md`, and
each reads strictly with no diagnostics. Change the script and run it again
rather than editing them by hand.

`challenges.sacm.xmi` was written by hand in SACM 2.3 XMI on 2026-11-21, since
no converted case has a counter relationship. The rest of this section is
about the other five.

They were written by the C++ application in its own dialect of SACM, and were
converted once, on 2026-11-15, with that application's library
(`sacm_cli export`, on the `cpp` branch). The originals are on the `cpp` branch
under the same names with the extension `.xml`.

The conversion applied the C++ library's recorded rules:

- An element's statement became its first description (SACM 2.3 clause 8.9).
- A name given in several languages kept the first as the name. The others are
  in a tagged value with the key `sacm.import.name`, because a SACM name holds
  one language (clause 8.6).

Three changes were then made to the text of each file, none of which changes
its content: `xsi:type` became `xmi:type`, and the `xmi:version` attribute and
the unused `xsi` namespace declaration were removed.

Two English-only variants of the Open Autonomy case were not kept. Their content
is the English text of `oasc-ja`.

## Known state

- **Many elements have two descriptions**, the statement and a note about it.
  SACM 2.3 allows one, and libSACM reports the second as a warning
  (SACM-MULT-001). Where the note should go is not decided.
