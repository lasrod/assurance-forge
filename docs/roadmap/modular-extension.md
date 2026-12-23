# Modules: away elements first

**Authority: plan, decided.** This page says how Assurance Forge
carries GSN's Modular Extension in a SACM 2.3 file, away elements first: what
the diagram draws, what the editor writes, and what another tool reads. Each
decision below gives the options, the recommended answer and the reasons;
the user decided all of them as recommended on 3 December 2026 ("go with
the recommendations for the modular plan"), MX16's change to the attribute
table included. M1 to M11 are built. MX21 and MX22, and
the goals M10 and M11, were added on 5 December 2026, and the user decided
MX21 and MX22 the same day: see [Later decisions](#later-decisions-decided). The
[mapping record](../standards/sacm-gsn-mapping.md) gets each row with the
goal that builds it, and what this page
decides is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
when the goals are done.

Tracked in issue #691. The [Phase 0 plan](rust-rebuild-phase-0.md) puts
"modules and contracts" after milestone 5; the
[coverage inventory](gsn-coverage.md) lists what of the extension is built.

## The need

- **The C++ application had away elements.** It cited a goal, an assumption
  or a justification of another argument package from the add menu, and drew
  it with its module (AF-MOD-003 and AF-MOD-006 of the
  [capability matrix](../reference/cpp-capability-matrix.md); GSN3-MOD-003,
  006 and 007 of the [conformance matrix](../reference/cpp-gsn-v3-conformance-matrix.md)).
  The Rust tool draws the same file's away goal as a neutral shape with
  AF-VIEW-004 (R12), and cannot add one.
- **Other tools write them.** The ACEditor sample in libSACM's corpus
  (`third_party/corpus/aceditor-hbs-default.sacm2`) holds three `Claim`s with
  `isCitation="true"`, a `citedElement` and `assertionDeclaration="asCited"`,
  with no text of their own. Two cite a claim of another package, and one of
  them supports a claim of its own package: an away goal in all but name.
- **Real files split arguments across packages without citations.** In
  `oasc-ja` 8 of 49 relationships, and in the large sanitized case 23 of
  128, have a `source` in one argument package and a `target` in another
  (counted on main at 2f3848a). The ACP plan already draws these
  (A5 and A6 of [its plan](milestone-2-acps.md)), and the editor refuses to
  make new ones (AF-EDIT-020): "a relationship across packages is the Modular
  Extension's, which is not built" (W22, W48). This page is where that
  extension is planned.
- **Packages already are modules here.** A Case Explorer row opens one
  package's diagram (A5), an ACP's confidence argument is "a goal in a
  separate module" (W34, W36), and the mapping table maps a GSN Module to an
  `ArgumentPackage` [M]. What is missing is GSN's way of saying that a
  claim of one module is used in another.

## What the standards say

Read on 3 December 2026 from GSN Community Standard v3 (May 2021), SACM 2.3
(`formal/23-05-08`, extracted from the copy in libSACM's `third_party`), the
mapping record and libSACM 0.5.0.

**GSN v3, Part 1, §1:4.**

- **Modules.** "Goal structures can be partitioned into separate, but
  interrelated, modules" (§1:4.1.1); "a module may contain one or more
  arguments and may contain other modules" (§1:4.1.3). "Each argument module
  has its own namespace for identifiers … Element identifiers must be unique
  within a single argument module" (§1:4.2.2).
- **Away elements** (Table 1:4-1, page 33). An away goal "repeats a claim
  presented in another argument module", drawn as a goal with "a bisecting
  line in the lower half", the lower part holding "a miniature shaded module
  element symbol". An away solution "repeats a reference to evidence items",
  an away context "a reference to context", an away assumption and an away
  justification theirs, the last two "typically used only in Contract
  Modules". For all of them: "the element has an identifier which is the
  {element identifier} of the referenced element in the module in which it
  was originally declared. The <element statement> contains an exact
  repetition of the text of the referenced element. The {module identifier}
  is the identifier of the module in which the referenced element occurs."
- **Where they go** (Table 1:4-2, page 36). SupportedBy adds
  "goal-to-away_goal, goal-to-away_solution, goal-to-module_reference,
  goal-to-contract_reference, strategy to away_goal"; InContextOf adds
  "goal-to-away_goal, goal-to-away_context, goal-to-away_assumption,
  goal-to-away_justification, goal-to-module_reference" and the same from a
  strategy. Lines *from* an away goal are listed only "in a Contract module".
- **Not developed here.** "Away goals cannot be (hierarchically) decomposed
  and further supported by sub-elements within the current argument module;
  rather, decomposition needs to occur within the referenced argument module"
  (§1:4.3.2), except in a contract module. "By making the relationship to the
  away goal the author is asserting not only the inference of support for the
  parent goal, but also that the context in which the away goal is declared
  is consistent with the context and assumptions in scope for the parent
  goal" (§1:4.3.4). An away goal can stand in for a justification
  (§1:4.3.8, Figure 1:4-5).
- **Module and contract references** (Table 1:4-1, page 34) point "to the
  totality of the argument contained in the referenced argument module",
  and cannot be used within a contract module.
- **The public decorator** "indicates that the element is publicly visible in
  one or more interfaces of the module and can be referenced as an away
  element" (page 34). "All elements that appear in an interface of the module
  are public and should be rendered with the public decorator in all views"
  (§2:9.6.2). GSN v3 has no private decorator: an element is private by not
  being in an interface, and a contract module's contained modules are
  "private to the containing contract module" (§1:4.7.4).
- **To be supported by contract** (page 35): on a goal only, "mutually
  exclusive with the 'to be developed' annotation", not in a contract module.
- **Interfaces** (§1:4.6). "The default interface publishes all public goals
  and relevant context together with all goals and references requiring
  external support" (§1:4.6.2). Away elements are among a module's
  dependencies (§1:4.6.3, item 6).
- **Which elements may be cited.** Sharing the whole argument "enables any
  reader to make reference to any element of the argument, though the author
  can indicate which elements are intended to be referenced by application of
  the public decorator" (§2:9.2.2). With interfaces, "an away-goal reference
  can only be made to a goal that exists in an interface that is directly
  visible to the module in which it is declared" (§2:9.6.7), and "the module
  identifier cited in the away goal should be" that of the interface that is
  visible.
- **Checks a tool should make.** "Where cross-references are made between
  modules using 'away' references, a confirmation is required that these
  referenced elements exist in the referenced module … It is anticipated that
  suitable tool support will enforce the validity of these cross references"
  (§2:9.4.2, step 3).

**SACM 2.3.**

- **Citation** (§8.2): every `SACMElement` has `isCitation` ("whether the
  SACMElement cites another SACMElement") and `citedElement:SACMElement[0..1]`
  ("a reference to another SACMElement that the SACMElement cites"), with the
  constraint `self.citedElement <> null implies self.isCitation = true`.
  libSACM checks it (SACM-CITE-001) and edits both (`SetFlag`,
  `SetReferences` on `ReferenceEnd::CitedElement`).
- **`asCited`** (§11.8): "because the Assertion is cited, the
  AssertionDeclaration should be transitively derived from the value of the
  AssertionDeclaration of the cited Assertion". Annex C: "An asCited Claim
  indicates that a Claim cites another claim and is hence supported by the
  cited Claim", drawn (Figure C11) with "Cited Pkg [Cited name]". Annex D,
  Figure D5: "An optional identifier of the cited package where the cited
  claim is located, can be written before the cited claim identifier."
  libSACM warns when an `asCited` Assertion is not a citation of an Assertion
  (SACM-CITE-002).
- **Packages** (§11.1): "The packaging of structured arguments into
  'modular' argument packages is enabled through ArgumentPackages … It is
  also possible within a package to cite elements contained within other
  argument packages (through ArtifactReference)." An `ArgumentPackage` is an
  `ArtifactElement` (§11.3), so an `ArtifactReference` may reference one
  (§11.9): the mapping record's "Modules are modelled as Artifacts".
- **Interfaces** (§11.6): an `ArgumentPackageInterface` "resides insided [sic] the
  ArgumentPackage to which it refers. It refers to ArgumentationElements
  using isCitation=True that reside within the same ArgumentPackage as
  itself"; it "cites only a subset of those claims that are intended to be
  mapped / used … by other ArgumentPackages". GSN Metamodel v2.2 disables it
  (gap row 10).
- **Bindings** (§11.5): "one ArgumentPackage may contain a claim that
  needsSupport … An ArgumentPackageBinding can be used to record the mapping
  by means of containing a structured argument linking ArgumentElements that
  cite the claims in question." Annex E draws a binding's claims supporting a
  claim of another package through interfaces.
- **libSACM 0.5.0** reads, writes, validates and edits interfaces and
  bindings (ADR 0039; its D-IFACE-CITE decision: an interface's children must
  be citations, a binding's citations or `AssertedRelationship`s, Error
  SACM-PKG-001; an interface's citation of an element outside the package it
  implements, Warning). A `citedElement` may be an `href` into another file
  (ADR 0040), kept and written, never resolved: "Cross-file type and locality
  checks are the application's."

**The mapping record** already has the classes: Module `ArgumentPackage`,
ContractModule `ArgumentPackageBinding`, ModuleReference and
ContractModuleReference `ArtifactReference`, AwayGoal, AwayAssumption and
AwayJustification `Claim` "carry `isCitation`/`citedElement`", AwaySolution
`ArtifactReference`, all [M]; AwayContext "contested, left preserved" [G]
(decided 2026-07-20). Its attribute table maps `isPublic` to a TaggedValue and
`toBeSupportedByContract` to `needsSupport` and a TaggedValue, without naming
a key. What it does not say is how a SACM 2.3 file is **read** as GSN: R12
draws every citation neutral, "away elements (GSN3-MOD-003) come with
modules", and the undeveloped mark section leaves "the away goal and the
elements of the modular extension" to be "decided with modules".

**Other tools.** ACEditor writes a citation as above, `asCited` and without
text. `sysmini-quan.assurancecase` in the same corpus types an element
`gsn_:AwayGoal`, a GSN Metamodel class, which the Rust tool does not read as
GSN (libSACM keeps such a class only when the application declares it, ADR
0044). The C++ application wrote a `Claim` with `isCitation` and
`citedElement`, declared as its kind: none for a goal, `assumed`, and for a
justification `axiomatic` with the tag `assuranceForge.gsn.role` =
`Justification`, as it wrote any Justification. It copied no text, and derived
the module identifier from the cited element's package on reading
(`src/core/element_factory.cpp` and `src/sacm_adapter/document_edit.cpp` on
`cpp`; `tests/test_away_goal.cpp`).

## Options for an away goal

Four ways to say "G1 is supported by G7 of module B", against what another
tool reads, strict mode and the problem list.

| | Option | Another SACM tool reads | Strict mode | Problem list |
|---|---|---|---|---|
| A | **A citation**: a `Claim` in module A with `isCitation`, `citedElement` = G7, supporting G1 by an `AssertedInference` of module A | A claim of A that cites G7 of B, and supports G1. One that follows citations reads G7's text and, with `asCited` (MX3), its state | Legal SACM 2.3 (§8.2) | libSACM's SACM-CITE-001 and 002 if malformed |
| B | **An `ArtifactReference`** in A whose `referencedArtifactElement` is G7, as evidence for G1 (§11.1's last sentence) | Evidence for G1 that is an argument element: G7 as an artifact, not as a claim | Legal | R9 draws it as a Solution today: evidence, which an away goal is not |
| C | **A relationship straight to G7**: an `AssertedInference` of A whose source is G7 of B | G7 supports G1: what real files do (MX12) | Legal | None; the ACP plan draws it as one argument across two packages (A6) |
| D | **A binding**: an `ArgumentPackageBinding` citing G1 and G7, with the inference inside it (§11.5, Annex E) | SACM's contract between two packages | Legal; libSACM checks its contents (SACM-PKG-001) | GSN's contract module, not its away goal |

**Recommended: A**, which the mapping record already names [M], the C++
application wrote and ACEditor writes. B reads an argument element as
evidence. C is the form GSN draws only by the line, with no element saying
which module the claim is from; it stays readable (MX12). D is GSN's
contract module, a later plan (MX1).

## Decisions

Decided by the user on 3 December 2026, each as its row recommends.

| | Question | Options | Recommended, and decided | Why |
|---|---|---|---|---|
| MX1 | **What the first steps cover** | (a) away goals, assumptions and justifications, then away solutions and contexts, with what is needed to have a second module; (b) the same and the public decorator, module and contract references, and to-be-supported-by-contract; (c) all of §1:4, contract modules and the architecture view included | (a) as M1 to M6, then (b)'s rest as M7 to M9; (c)'s contract modules and architecture view in plans of their own | Away elements are what the C++ application had and other tools write. Contract modules need bindings drawn as diagrams of their own, and the architecture view a view of modules; each is a step of its size |
| MX2 | **The carrier** | A to D above | A: in the citing module, a `Claim` (away goal, assumption, justification) or an `ArtifactReference` (away solution, context, MX7) with `isCitation` and `citedElement` | Above |
| MX3 | **An away Claim's declaration** | (a) `asCited`; (b) the cited element's own, copied (`asserted`, `assumed`, `axiomatic`), as the C++ application wrote; (c) always `asserted` | Write (a). Read (a), and (b) when it agrees with the cited element's kind: an `asserted` citation of a Goal, `assumed` of an Assumption, `axiomatic` of a Justification. A type R1 records on the away Claim (`assuranceForge.gsn.role` = `Justification`, or `sacm.import.assertionDeclaration` = `justification`) agrees only with an `axiomatic` Claim, so a citation of a Justification that carries one is (b). Any other declaration is drawn neutral with a code | §11.8 defines `asCited` for exactly this: the state is the cited element's, so it never goes stale. Annex C and D draw an `asCited` Claim with "Cited Pkg [Cited name]", GSN's module compartment. ACEditor writes it. (b) copies the state, which goes stale when the cited goal is marked undeveloped. (c) shows other tools an asserted claim with no support. R7 draws an `asCited` Claim neutral today: it gets its kind from the cited element when it is a citation (R12's replacement), and stays neutral otherwise |
| MX4 | **An away element's identifier and text** | (a) none of its own: the identifier (T1), name (T2) and statement (T3) drawn are the cited element's, read at every revision; (b) copied when it is made; (c) copied and kept in step by every edit of the cited element | (a). Its own text, if a file gives one, is kept and not drawn; when it differs from the cited element's, a GSN check warns | Table 1:4-1 asks for "an exact repetition of the text" and the referenced identifier: read through, it is exact by construction. A copy is a second place the claim is written, and goes stale the moment either is edited (the C++ application's reason, `DoesNotCopyTheCitedGoalStatement`). T4 reads a term context's text the same way. The cost is in "What another tool reads" below |
| MX5 | **The module identifier drawn** | (a) the package's name; (b) its name, else its id, and its id when another argument package has the same name; (c) a tagged value | (b), for the away element's compartment, the A6 mark and an ACP's `[package]` label alike. An away element read through an interface citation (MX9) names the interface by the same rule, not the package that holds the element | "The module identifier must uniquely identify an argument module" (GSN v2 §2.5.2.6, which the C++ application cites); §1:4.6.6 asks the same of the identifiers in an interface. (b) is the C++ application's rule (`ArgumentPackageIdentifier`), and the A6 mark's with the duplicate case added. Nothing is stored |
| MX6 | **What may be cited** | (a) any element of the right kind in another argument package of the file; (b) only public ones (MX16); (c) the public ones when that package has an interface, and any otherwise | (c). Before M7 no package the editor writes has an interface, so (c) is (a). On 6 December 2026 the user considered (b), "always", and then asked that the standard decide: it requires public elements only where interfaces are used, so (c) stands | §2:9.2.2: sharing the whole argument "enables any reader to make reference to any element of the argument, though the author can indicate which elements are intended to be referenced by application of the public decorator": an indication, not a requirement. §2:9.6.7: "In case 4, an away-goal reference can only be made to a goal that exists in an interface that is directly visible to the module in which it is declared" (case 4 of §2:9.6.5: "An away-goal may be included"). §1:4.7.3, of a contract module: its references "must be made using away elements … and can only be made to elements that exist in module interfaces that have been made visible to it". Table 1:4-1: public "indicates that the element is publicly visible in one or more interfaces of the module and can be referenced as an away element". No sentence of v3 requires public elements where no interface is used. A file with interfaces says which the author meant |
| MX7 | **Which kinds repeat which** | Away goal: a node drawn as a Goal; away assumption: an Assumption; away justification: a Justification; away solution: a Solution; away context: a Context. Not: a counter goal or counter evidence, a placeholder (R16), an ACP's description (R17), a neutral node, a Strategy, a relationship, or a citation that is not in an interface (MX9) | As listed. An away goal may also be joined as context (§1:4.3.8, in place of a justification) | Table 1:4-1. A counter goal challenges; repeated as support, it would argue for what it argues against. The C++ application offered goals only for an away goal after it drew one where the other module states only an assumption (its AF-MOD-003 correction). An away context is an `ArtifactReference` citing a Context, which the editor writes as an `ArtifactReference` (W5): the contested GSN ecore type (the AwayContext row) is a GSN Metamodel question this SACM reading does not meet. A Claim reached as context is drawn by its declaration, and cited as the kind it is drawn as: an `asserted` one is a Goal (R6), repeated by an away goal; an `axiomatic` one a Justification however it is reached (R5), repeated by an away justification. A Context written as a Claim cannot be told from these, so it is cited as one of them |
| MX8 | **What goes under an away element** | (a) nothing: it is a leaf, as a Solution is, and a file with a line from it is a GSN problem; (b) context allowed | (a), outside a contract module | §1:4.3.2 and Table 1:4-2: decomposition "needs to occur within the referenced argument module", and lines from an away element are listed only in a contract module |
| MX9 | **A citation of a citation** | (a) an away element cites the element itself; a file's away element that cites a citation in an interface (§11.6) of the element's package is read through to the element for its kind, identifier and text, and keeps the interface as the module it names (MX5); (b) chains refused | Write (a). Read (a), at most through interface citations, each once; a citation of an ordinary away element (a signpost), or a chain that returns, is neutral with a code | §2:9.6.7: "the module identifier cited in the away goal should be" that of the interface that is visible, so the compartment names the interface, while what is repeated is the element's. The C++ application refused a citation of a citation, "a signpost rather than … the argument it points to" (`DoesNotOfferACitationOfACitation`) |
| MX10 | **Other files** | (a) one file: a `citedElement` that is an `href` into another file is kept, drawn neutral with a code; (b) other files opened and read | (a) | "One case is one SACM file" (Phase 0). libSACM resolves no `href` (ADR 0040, D9), and the shells hand the core bytes, not paths. The C++ application cited within one file (#454). Cases split across files are a plan of their own |
| MX11 | **Identifiers** | (a) an away element carries the cited element's identifier (MX4); W10 gives it none, and AF-GSN-009 does not count it; identifiers stay unique in the whole file; (b) identifiers unique per module (§1:4.2.2), W10 and AF-GSN-009 per argument package | (a); (b) is an open question below | Table 1:4-1: the identifier is the referenced one, so it is shared by design. Unique in the whole file is stricter than §1:4.2.2 and breaks nothing a file holds today |
| MX12 | **A relationship between two packages, as real files have** | (a) as now: drawn as one argument, the node in the other package marked with its name in a package's diagram (A6); made by the editor only by Move to Module… (W105, amended by the maintainer on 18 December 2026, #1359), every other change of parent refused (AF-EDIT-020); not a problem; (b) read as an implied away element; (c) reported as a GSN problem | (a) | (b) draws an element the file does not hold, which D3 and "never invent a mapping" forbid. (c) would put 23 problems on the large case for a form SACM allows and GSN does not name. A repair that turns one into an away goal is an open question |
| MX13 | **Removing what an away element cites** | (a) refused while any away element cites it, directly or through interface citations (MX9), naming them; (b) removed with its away elements, listed first; (c) removed, the citations left to name nothing | (a) | W19 already refuses (AF-EDIT-015: "a citation"). A new code names the away elements, so the user can remove them first. An interface citation an away element reads through is refused the same way (MX16). (b) changes another module's argument from this one; (c) leaves claims that cite nothing (SACM-REF-001) |
| MX14 | **How it is drawn** | GSN's shapes (Table 1:4-1): the element's shape with a bisecting line and the module symbol and identifier below it; a solution as a semicircle on a rectangle; context, assumption and justification as the table draws them. The compartment names the module as MX5 says, the interface when the citation goes through one (MX9). A click on it opens the diagram of the package that holds the cited element, the one an interface implements, with that element selected, as the A6 mark does. In the whole case, the away element and the element it cites are two nodes | As listed, in `af-layout`'s one geometry | Users work in GSN. One geometry for the canvas and the SVG export. The whole case draws what the file holds: the citation is an element of its own |
| MX15 | **Having a second module** | (a) a command to add an argument package beside the shown one, name it and rename it, and remove one that holds nothing; (b) the same, and moving a branch into a new module, leaving an away goal behind | (a) in M2; (b) an open question | Today a package is made only for a confidence argument (W34) or a new case (W51). (b) is a move across packages and a new element in one undo step, which needs its own rules |
| MX16 | **The public decorator** (M7) | (a) a `TaggedValue`, as the attribute table says; (b) a citation of the element in an `ArgumentPackageInterface` of its module | (b): public means some interface of its package cites it. Set from the node's menu, which offers it only in a case of more than one module (with one, nothing could cite it): a citation in the package's interface, one made when it has none, refused when it has several; cleared by removing that citation. A public element's removal lists its citations in interfaces and removes them with it. Clearing it, and removing the element, are refused while an away element cites one of those interface citations, directly or through further interface citations (MX9), naming the away elements as MX13 does. Decided by the user on 6 December 2026, "warn, and switch back": (1) before the first public mark of a module with no interface, which gives it one and so narrows it (MX6 c), the editor says the module will then publish only its public elements and names the away elements in other modules that cite another of its elements and would then be AF-GSN-016; the user confirms or cancels. With none affected nothing is asked, and the status says the module now shares only its public elements. An agent's `setPublic` cannot be asked: `propose` (and its preview) names those away elements in `unpublished`. (2) Clearing the last public mark of an interface the editor made (unnamed, with the id it gives one, holding nothing else and named by nothing) removes that interface in the same undo step, so the module shares everything again, and so does removing the last public element (W18), its confirmation saying so; a named interface, one with another id, or one holding anything else, is the file's and stays | §2:9.6.2: "All elements that appear in an interface of the module are public and should be rendered with the public decorator in all views. All public elements are available to reference from any argument that has visibility of an interface in which they are published"; Table 1:4-1: the decorator "indicates that the element is publicly visible in one or more interfaces of the module and can be referenced as an away element"; SACM 2.3 §11.6 carries interfaces as citations, so another SACM tool reads which elements are published without a key of ours. The attribute table's TaggedValue is for a GSN Metamodel `isPublic` attribute exported to pure SACM; this would amend that row, with this evidence |
| MX17 | **Module and contract references** (M8) | (a) an `ArtifactReference` whose `referencedArtifactElement` is exactly one `ArgumentPackage` (module) or `ArgumentPackageBinding` (contract), reached by `AssertedEvidence` (support) or `AssertedContext` (context), read before R9 and R10; (b) not read | (a) | Mapping table [M]; §11.3 makes a package an artifact. No sample has one, so no file draws differently. A contract reference names a binding the view does not draw yet (R15): drawn, and opening it waits for contract modules |
| MX18 | **To be supported by contract** (M9) | (a) `needsSupport` and a TaggedValue, as the attribute table says; the key `assuranceForge.gsn.supportedByContract` = `true` was proposed here, since the table named none, and is in the attribute table since M9; (b) a binding that cites the goal | (a): drawn instead of the undeveloped mark, set from the node's menu on a Goal, refused on a goal with support and in a contract module | Attribute table, for `needsSupport` and a TaggedValue; the key is this page's. §11.5's own example is a claim that `needsSupport` resolved by a binding, which is (b) when the contract is known; GSN's decorator says it is "as-yet-undisclosed". Mutually exclusive with undeveloped, so the one declaration slot is enough with the tag saying which |
| MX19 | **What an agent sees over MCP** | Each node in `element` gets `away`, absent or `{cites, module, module_name}` (snake_case, as every field an agent reads is; this row said `moduleName` until M6, corrected as decided by the user on 5 December 2026); the outline marks it; the new commands reach `propose`; every new code gets its English meaning in `af_agent::meanings` | As listed | MF15: an agent reads what the diagram shows. An agent asked to use another module's claim proposes an away goal, not a copy |
| MX20 | **Registers and review** | An away element has no SCCG role or profile; the evidence register lists the cited Solution, not the away solution; the CSE register pairs the cited evidence with the local claim through the away solution's line, marked as away | As listed | V14: "a node drawn from elsewhere is reviewed where it belongs". The away solution says the cited evidence supports this claim, which is a pairing; the evidence itself is one row, where it is |

## Later decisions (decided)

**Authority: decided by the user on 5 December 2026**, as recorded in the
[mapping record](../standards/sacm-gsn-mapping.md). Each part of them says
who settles it: **the standard** (cited) or **decided by the user**. Read from GSN v3 (§1:4.1.3, §1:4.2.2,
§1:4.6.5, §1:4.6.6, §2:9.2.2, §2:9.5.1 and its footnote 5, §2:9.6.4,
§2:9.6.7) and SACM 2.3 (§11.4), with libSACM's SACM23-VAL-012 and its
decision D-PKG-HOMOG.

**What the standards say.**

- **GSN.** "A module may contain one or more arguments and may contain other
  modules" (§1:4.1.3). The modular extension "defines two views": the
  argument view, and "the Architecture view, which shows the modules and
  contracts that the module contains and the inter-module relationships"
  (§2:9.5.1, footnote 5). "In the case of a module containing both argument
  and other modules", sharing it means "sharing both the argument view and
  the architecture view" (§2:9.2.2). An away goal may cite only a goal in
  "an interface that is directly visible to the module in which it is
  declared": a goal of a contained module is reached through the containing
  module's interface, which promotes it, and the away goal names the
  containing module (§1:4.6.5, §2:9.6.7).
- **GSN on identifiers.** "Each argument module has its own namespace for
  identifiers, thus two elements with the same element identifier can exist
  in different argument modules. Element identifiers must be unique within a
  single argument module" (§1:4.2.2). An interface's identifiers "must be
  unique", made so "by including the relevant module identifier, or by
  introducing an alias" (§1:4.6.6), written as `[Applications]G:swSafReq1Satisfaction`
  (§2:9.6.4).
- **SACM 2.3.** "ArgumentPackages elements can also be nested", with the
  constraint "If an ArgumentPackage has nested ArgumentPackages, then it is
  only allowed to contain ArgumentPackages" (§11.4). libSACM reports a plain
  package that holds a plain package and anything else as SACM-PKG-001, an
  Error (SACM23-VAL-012); a contained interface or binding does not count
  (D-PKG-HOMOG). So **a GSN module with both an argument and modules has no
  direct SACM 2.3 form**: gap row 19 of the
  [gap report](../standards/sacm-gsn-metamodel-gaps.md), added with this
  section.

| | Question | Options | Recommended | Who | Why |
|---|---|---|---|---|---|
| MX21 | **A module holding modules** | (a) An argument package that holds argument packages is a module whose contained modules are drawn in its architecture view ([contracts and architecture plan](modular-contracts.md), CA9), opened from its Case Explorer row; New Module… on its row adds a module inside it. A package holds either an argument or modules: the editor refuses to add a node to a package holding modules, or a module to a package holding nodes, with codes. A file that mixes them is drawn as it is (both views), with libSACM's SACM-PKG-001 in the problem list. (b) The argument of a module that holds modules goes into a contained package tagged as its argument view. (c) Mixing written anyway | (a), decided | **The standard** for the two views (§2:9.2.2, footnote 5 of §2:9.5.1) and for what SACM 2.3 can hold (§11.4); **Decided by the user on 5 December 2026** for (a) | (b) invents a tag to stand for a GSN containment SACM forbids; (c) writes invalid SACM. (a) loses only the mixed form, which the standard's own Figure 2:9-4 uses: the author moves the argument into a contained module, which GSN allows (§1:4.1.3) |
| MX22 | **Identifiers per module** (the open question below) | (a) Unique in the whole file, as now (MX11); (b) the checks per module: AF-GSN-009, W15's refusal and W38's renumbering count within one argument package; W10 keeps numbering above every identifier in the file, so the editor never makes a duplicate itself; where a list or a diagram shows nodes of several modules and two share an identifier, it is shown as `[Module]G1` (§2:9.6.4), with the module identifier of MX5; (c) fully per module, W10 numbering each package from 1 | (b), decided | **The standard** that two modules may each have a G1 (§1:4.2.2); **Decided by the user on 5 December 2026** for (b) | Today a file from a tool that numbers per module gets AF-GSN-009, and its repair renumbers nodes the standard allows (the open question). (b) stops that without making new duplicates: the whole-case diagram, the Argument Navigator, the problem list, the registers and an agent all still tell nodes apart. (c) makes every new module start at G1, so the whole case shows duplicates by default |

### Decided by the user

**Q-MX21. A module with both an argument and modules.** GSN allows it
(§1:4.1.3, §2:9.2.2); SACM 2.3 does not (§11.4, gap row 19). Decided on
5 December 2026: **(a)**.

- (a) **Recommended.** A package holds either an argument or modules; the
  editor refuses to mix them, and a file that mixes them is drawn as it is.
- (b) The argument goes into a contained package tagged as the module's
  own argument view.
- (c) Mixed packages written anyway, invalid SACM 2.3.

**Q-MX22. Identifiers per module.** GSN lets two modules each have a G1
(§1:4.2.2); the tool today requires identifiers unique in the whole file.
Decided on 5 December 2026: **(b)**.

- (a) Keep whole-file uniqueness.
- (b) **Recommended.** Check uniqueness per module, keep numbering new
  nodes across the file, and show `[Module]G1` where two shown nodes share
  an identifier.
- (c) Fully per module: each new module numbers from G1.

### The goals (decided)

- [x] **M10.** A module holding modules (MX21): the Case Explorer's row
      opens its architecture view once that view is built (CA9), its argument
      view when it has an argument; New Module… inside a module; the two
      refusals; W57's change in the mapping record.
      Built on 6 December 2026: R32, W75 and W76 of the mapping record, W57
      and W9 amended, and AF-EDIT-086 and 087. An argument package that
      holds an argument package is a module of modules (R32), its content
      counted as libSACM's SACM-PKG-001 counts it (a contained interface or
      binding is no content). With nothing else, its Case Explorer row is
      "Modules" and opens no view: chosen, the status says it holds modules
      and no argument, until the contracts plan's K3 drew its
      architecture view (6 December 2026), which that row now opens. New Module… on that row adds a module inside it
      (`addModuleInside`, W75); on any other module's row New Module
      Inside… does, unavailable with "Holds an argument" where AF-EDIT-087
      refuses it. A node added to a package that holds modules is refused
      with AF-EDIT-086 (a Goal from its canvas, an add under a node, an
      away element, a module reference, a term as context, a counter goal or
      counter evidence, an ACP described there): the add menu leaves each
      out, and its canvas opens no menu and says why in the status. A module
      added beside or inside a package that holds an argument, and an ACP's
      confidence argument whose package would go there, are refused with
      AF-EDIT-087 (W76). With the whole case shown, a Goal from the canvas
      goes into the first package that holds no modules (W9). A file that
      mixes them is drawn as it is: its row is "Argument and modules" and
      opens its argument, and SACM-PKG-001 is in the problem list. What
      reads modules was checked for nesting: interfaces through contained
      modules (§1:4.6.5), AF-EDIT-076 and AF-GSN-019, contract participants
      and the nearest holder (CA3), `element` and `argument_tree` needed no
      change; a module reference naming a module of modules does not open,
      the SVG export of every module and the interactive page (X4) have no
      view of one, the away dialog leaves it out (a citation through its
      interface is read as before), the modules the away and reference
      dialogs list carry `holdsModules`, and `case_overview` names each
      package with its id
      and the package that holds it, so an agent can name one. `cases`
      lists files and needed no change. Renamed and removed as any module
      (W58, W59): one that holds modules only once empty (AF-EDIT-061).
      `propose` takes `addModuleInside`. Fixtures
      `nested-modules.sacm.xmi` and `nested-modules-mixed.sacm.xmi`. In
      English and Japanese, Chromium, Firefox and WebKit.
      Proposed with M10, not decided: R32, W75 and W76 as numbered, and the
      codes and their words; a command of its own rather than an option of
      `addModule`; any content but a package, interface or binding counted
      as an argument, as libSACM counts it; a mixed package's elements
      edited, moved, joined and removed as any, only a new node refused; the
      canvas fallback skipping a module of modules; an ACP's description
      refused as a node and its argument as a module; a module reference
      naming a module of modules not opening; New Module Inside… shown on
      every other module's row, unavailable where refused; the rows'
      "Modules" and "Argument and modules", and the status in place of a
      view; the away dialog leaving out a module of modules with no
      argument; `case_overview`'s package names.
- [x] **M11.** Identifiers per module (MX22): AF-GSN-009, W15 and W38 per
      argument package, the `[Module]` form where two shown nodes share an
      identifier, tests of a file numbered per module opening with no
      AF-GSN-009.
      Built on 6 December 2026: T1, W10, W15 and W38 of the mapping record
      amended, and its "Identifiers per module" built. A node's module is
      the one that holds it, nearest first: an argument package, or a
      contract module (R30). AF-GSN-009 reports nodes of one module that
      share an identifier; W15 refuses an identifier another element of
      the node's module has (AF-EDIT-013), a drawn node's or an element's
      tagged identifier or SACM id, as before but within the module; W38
      renumbers only nodes of one module, and refuses nodes of two
      (AF-EDIT-040), still numbering above every identifier in the file as
      W10 does. Where the whole case shows two nodes of different modules
      with one identifier, each is shown as `[Module]G1` (§2:9.6.4) with
      the module identifier of MX5: in the diagram and its SVG export and
      interactive page, the Argument Navigator, the problem list, the
      evidence and CSE registers, a relationship's ends, a removal's list,
      a review finding's node and an agent's node references and tree.
      Element Properties edits the identifier itself. What looks a node
      up was checked: an agent, the review and the interface name a node
      by its SACM id; the interactive page's links (DX21) already name a
      node shared by two modules by its SACM id; so no lookup by
      identifier was left to refuse, and no code is new. Fixture
      `modules-numbered-per-module.sacm.xmi`. In English and Japanese,
      Chromium, Firefox and WebKit.
      Proposed with M11, not decided: a module's nodes counted by the
      module nearest them, so a module inside another numbers on its own
      and a contract module is a module of its own; W15's namespace holding
      the elements of the module only, so another module's elements, and
      an element in no argument package (an artifact), are not counted;
      `[Module]` only in the whole case, since a package's diagram already
      marks a node of another package with its name (A6); every node drawn
      told apart, a neutral one too, but an away element and a module or
      contract reference, which name their module otherwise and keep their
      identifier; nodes of one module that share an identifier not given
      `[Module]` among themselves (that is AF-GSN-009); the `[Module]` form
      in the agent's `identifier` rather than a field of its own; a review
      finding's stored identifier, and a proposal's conflict arguments,
      left as the identifier itself.

## The codes

Numbered when built, each with its English meaning in `af_agent::meanings`
(MF15).

| Code | When |
|---|---|
| AF-VIEW-004, meaning narrowed | A citation that is not an away element: of an element of its own argument package, or not a node element |
| A view code | A citation that names nothing, an element the view does not draw, a kind no away element repeats (MX7), an ordinary away element, or a chain that returns (MX9) |
| A view code | A citation by `href` into another file (MX10) |
| A view code | An away Claim whose declaration is neither `asCited` nor its cited element's kind (MX3) |
| Edit codes | The element chosen is not in another argument package of this file, or is not of the kind (MX6, MX7); support or context under an away element (MX8); the text, identifier or undeveloped mark of an away element, which are the cited element's (MX4); removing an element away elements cite, directly or through interface citations, naming them (MX13); clearing the public decorator of such an element (MX16); a module's name empty or another package's (MX5, MX15); removing a module that holds anything or that anything refers into (MX15) |
| AF-GSN-014 (M5) | An away element with a line from it outside a contract module (§1:4.3.2), error |
| AF-GSN-015 (M5) | An away element's own text or identifier that differs from the cited element's (Table 1:4-1), warning |
| AF-GSN-016 (M7) | An away element citing an element that no interface of its package publishes, when that package has one (§2:9.6.7: "an away-goal reference can only be made to a goal that exists in an interface that is directly visible to the module in which it is declared"), warning |
| AF-GSN-017 (M8) | A `SupportedBy` or `InContextOf` line from a module or contract reference (Table 1:4-2 lists none), error |
| AF-GSN-018 (M8) | A contract reference as context (Table 1:4-2: goal-to-contract_reference under SupportedBy only), error |
| AF-GSN-019 (M8) | A module reference naming the module that holds it, or one that holds that, or one whose module references lead back to either (§1:4.3.7), error |
| AF-GSN-020 (M9) | A goal to be supported by contract that is supported in its module (§1:4.3.2), error under GSN3-MOD-013 |

## What another tool reads, as decided

"G1 is supported by G7 of module B", written as MX2 to MX4 decide:

| | Reads |
|---|---|
| A SACM 2.3 tool that follows citations | G1 of A, supported by a claim of A that cites G7 of B and takes its state from it (`asCited`): G7's argument used in A |
| One that ignores citations | G1 supported by a claim with no text, declared `asCited`. Only a copied text (MX4 b) would give it words, at the cost of a copy that goes stale; no encoding in SACM 2.3 gives both |
| A tool that reads only GSN Metamodel files | Nothing of this file, under any option: Assurance Forge writes SACM types (mapping record, "Recording the original GSN type") |
| Assurance Forge, from a file the C++ application wrote | Away goals, assumptions and justifications as away elements: their declarations agree with the cited element's kind (MX3 b), an away justification's being `axiomatic` with the role tag R1 reads |
| Assurance Forge, from ACEditor's sample | Not opened today: the file is in EMF's XMI dialect, which libSACM reads only in tolerant mode (ADR 0044), and the application reads strictly. Written in SACM 2.3 XMI, its two cross-package citations read as away goals and its citation within its own package as neutral, with AF-VIEW-004 |

## The pieces

| Piece | Where |
|---|---|
| The away reading (R12's replacement, MX3, MX7, MX9, MX10) and its codes; module identifiers (MX5); the GSN checks; R and E rows for MX17 and MX18 | `af-gsn` (`view`, `wellformed`) |
| The away shapes, the module compartment and its click target, the public and contract decorators, in one geometry | `af-layout` |
| The commands: an away element, a module added, renamed and removed, public, the references, to-be-supported-by-contract; their refusals | `af-gsn` (`commands`), `af-session` |
| The SCCG role and the registers (MX20) | `af-sccg`, `af-registers` |
| The contract, the agent's view and the meanings | `af-api`, `af-agent` |
| The add menu's away choices with the module and element to cite, the Case Explorer's module commands, Element Properties' read-only texts with "Open in module", both languages | `ui/` |
| The mapping record's rows (R12 replaced, new R, E and W rows, the AwayContext note, the attribute table's `isPublic` row and its `toBeSupportedByContract` key), the gap report's row 10, a fixture and the gallery's | `docs/standards/`, `testdata/sacm`, `crates/af-layout/examples/gallery.rs` |

## The goals

As decided:

- [x] **M1.** Away goals, assumptions and justifications read and drawn
      (MX2 to MX5, MX7 to MX11, MX14), with a fixture
      `testdata/sacm/modular.sacm.xmi`: two modules, an away element of each
      kind declared `asCited` and declared as its kind, one declared
      otherwise, a citation within its own package, one that names nothing,
      one by `href`, and one through an interface. Tests in
      `crates/af-gsn/tests/away.rs`: each R and E row, D4 (every element
      once) on every sample, AF-GSN-009 not counting away elements; the
      gallery's `modular` fixture held by `af_layout::check`. AF-VIEW-004
      narrowed. Built on 4 December 2026: R12 and R19 to R23 of the mapping
      record, with AF-VIEW-019 to 021; the open question of the undeveloped
      mark answered there and confirmed by the user on 4 December 2026 (the away goal shows the cited goal's); the
      identifiers of MX5 used by the A6 mark and an ACP's label too; and an
      away goal as context not reported as AF-GSN-005 (§1:4.3.8).
- [x] **M2.** A new module (MX15 a): add, rename and remove an empty
      argument package from the Case Explorer, each one undo step, with
      their refusals; the W rows; browser tests in Chromium, Firefox and
      WebKit, desktop and web. Built on 4 December 2026: W57 to W59 of the
      mapping record, with AF-EDIT-058 to 063; the Case Explorer's menu
      (New Module…, Rename Module…, Remove Module); the commands
      `addModule`, `renameModule` and `removeModule`, which `propose`
      takes. A new module goes beside the Case Explorer row's argument
      package, else the one shown; a name is refused when another argument
      package or interface has it as its name or id, so MX5 always draws
      it.
- [x] **M3.** Adding an away goal, assumption or justification from the
      add menu: a module, then an element of it (MX6, MX7), joined as W1, W3
      and W5 to W7 join their kinds, one undo step; texts read-only in
      Element Properties (MX4); removal of a cited element refused naming
      the away elements (MX13). Tests of every refusal leaving the document
      as it was, and of a write read back strictly with no diagnostic.
      Built on 4 December 2026: W60 to W63 of the mapping record, with
      AF-EDIT-064 to 068; the add menu's Add Away Goal…, Add Away
      Assumption… and Add Away Justification…, and a dialog choosing the
      module, the element and, for an away goal, support or context
      (§1:4.3.8); the command `addAway`, which `propose` takes. Nothing is
      added, moved or connected under an away element (MX8), and its
      undeveloped mark is refused with AF-EDIT-067 rather than AF-EDIT-021.
      A held place under a Strategy becomes the away goal, as it becomes a
      Goal (W3). The dialog was rebuilt the same day, for cases of tens of
      modules and hundreds of elements: a Module select whose first entry
      is All modules, a filter on identifier, name or statement, and a
      table of the elements of the kind (with their module when every
      module is shown); a module with nothing of the kind is listed and
      says so.
- [x] **M4.** Away solutions and away contexts (MX7), read, drawn and added.
      Built on 5 December 2026: R25 and W66 of the mapping record, with no
      new code (AF-VIEW-004 narrowed again, AF-VIEW-019 and AF-EDIT-064 to
      068 reused): an `ArtifactReference` with `isCitation` citing a node
      drawn as a Solution or a Context of another package, directly or
      through an interface, is the kind it cites, with no declaration; the
      fixture's vehicle module cites the braking module's test report (once
      through its interface) and operating conditions. An away solution is
      drawn as a semi-circle on a body, an away context as a rectangle with
      its top corners rounded, each on its compartment (Table 1:4-1). The
      add menu offers Add Away Solution… under a Goal, joined as evidence
      (W4), and Add Away Context… under a Goal or a Strategy (W5), in the
      order of Table 1:4-1; the M3 dialog chooses the module and the
      element. An away solution's location, version and date are refused
      as the cited one's (AF-EVID-001), and it is no row of the evidence or
      CSE registers until MX20's pairing (M5).
- [x] **M5.** The GSN checks (above) in the problem list, each with its
      requirement; the registers and SCCG (MX20). Built on 5 December
      2026: AF-GSN-014 and 015 in `af-gsn`'s `wellformed`, and V32 of the
      mapping record with V1 and V14 amended, with the fixture
      `testdata/sacm/modular-checks.sacm.xmi`. Each check names the
      requirement of its away element's kind, GSN3-MOD-003 to 007, as the
      C++ application did. AF-GSN-014 is reported per line, after the
      leaf rules: a line from an away solution, context, assumption or
      justification is AF-GSN-002 or 003, which hold in a contract module
      too, so it is in practice an away goal's; it is repaired by removing
      the line. "Outside a contract module": a contract module is an
      `ArgumentPackageBinding`, whose elements the view does not draw yet
      (R15), so today every away element drawn is outside one; the check
      already leaves out one held in a binding, for K1 of the
      [contracts plan](modular-contracts.md). An away goal citing an
      undeveloped goal is not also AF-GSN-010, whose repair W62 refuses.
      AF-GSN-015 compares each text
      the away element gives (its identifier tag, its name, each value of
      its statement in that value's language), trimmed, so it is the same
      in every interface language, with what the cited element draws (a
      term context's term's label and definition where it has none, T4),
      and says which differ (`differs`). W62 sets none of an away
      element's own text; its repair, wanted in #742 and built on 17
      December 2026, clears it, so that only the cited element's remains
      (W95, `clearAwayText`). The CSE register pairs the Solution an away solution cites
      with the claim of the away solution's module, on the away solution's
      line, after that Solution's own pairings, marked "Away, from" the
      module its compartment names. The evidence register lists the
      Solution once (V1), with what it supports and challenges through
      each away solution marked "away, in" that solution's module (V2,
      decided on 5 December 2026), so one used only through away
      solutions is not evidence for nothing (AF-REG-001). EV.1's evidence
      trace follows an away goal to the goal it cites (V16, decided by the
      user on 5 December 2026). An away goal is not reported as a claim with nothing under it
      (AF-REG-004). SCCG gives an away element no role, as M1 and M4
      already did (V14). A removal refused for away elements (AF-EDIT-068)
      names each by its identifier and module, and, where two would read
      the same, its SACM ID too, which Element Properties shows.
- [x] **M6.** What an agent sees (MX19), with MF10's marked samples
      covering the new fields. Built on 5 December 2026: `element` and
      each `argument_tree` row give an away element `away`, with `cites`,
      `module` and `module_name` (snake_case, as every other field an
      agent reads; kept so by the user on 5 December 2026), and `case_overview` counts the away elements by the
      kind they repeat (`away`, absent when there are none); `element`'s
      description says what `away` is. The commands of M2 to M4
      (`addModule`, `renameModule`, `removeModule`, `addAway` for all five
      kinds) reach `propose` with their schemas and descriptions, and
      `propose`'s description says to cite another module's element with
      `addAway` rather than copy it. Every code of M1 to M5 had its
      meaning; the refusals of an add, a move and a connection, which an
      away element meets too (AF-EDIT-001 to 006, 011, 015 to 020), now
      have theirs. A review
      packet marks an away element in its lists (a claim's children, its
      context, its evidence path): typed as the element it repeats, with
      `away` beside SCCG's three fields, which name no away element
      (SCCG issue #29); its `EVIDENCE_PATH` goes on from the goal an away
      goal cites, as V27 says V16 walks (kept by the user on 5 December
      2026, in line with the EV.1 decision; SCCG issue #29), so the glossary and history
      of the packet cover the elements it reaches there (V28, V29). `review_packet` on an away
      element is refused with AF-REVIEW-021 and, after the node's id, the
      id of the element it repeats, where it is reviewed (V14). The agent
      reads no register, so the registers' away marks of M5 do not reach
      it. MF10's marked samples hold `modular.sacm.xmi`: the module's name
      may come back only in `away.module_name`. The packet's dialog, in
      Development mode (PK6), says of an away element what it repeats and
      in which module, in English and Japanese.
- [x] **M7.** The public decorator (MX16), and MX6's narrowing by
      interfaces with its GSN check. Built on 5 December 2026: R26 and W67
      of the mapping record, W18, W60, W63 and W66 amended, and its
      `isPublic` row, which now names the interface's citation instead of
      a `TaggedValue`. An element is public when an interface of its
      module cites it, directly or through a contained module's interface
      (§1:4.6.5), as R20 reads through them; an away element an interface
      lists is public too (§1:4.6.3 item 6). The decorator is one geometry
      in `af-layout`, drawn by the canvas and the gallery SVG and held by
      `af_layout::check`: inside a Goal's or a Context's top right, the
      text moved down to clear it, and just outside an ellipse's or a
      circle's, which have no room there (Table 1:4-1, "where this is not
      practical"); unshaded, so it is not read as an away element's
      shaded symbol. The node menu's Make public and Clear the public
      mark (`setPublic`, which `propose` takes) are offered on what an
      away element may repeat (MX7) and on anything public; a strategy, a
      counter goal or counter evidence, a held place and an away element
      are not offered (AF-EDIT-070). The interface made for a module with
      none has no name and the id `<package>_interface`, so MX5 draws
      every module as before; clearing the last citation leaves the
      interface in place. Element Properties says Public; a removal lists
      the citations in interfaces that go with the element; a clearing
      refused names the away elements that cite through the interface
      (AF-EDIT-072), in the menu and in `propose`'s refusal. With an
      interface, the add-away dialog lists only what it publishes and
      says so, and an away element citing anything else is refused
      (AF-EDIT-073) and, read from a file, warned of (AF-GSN-016, under
      GSN3-MOD-003 to 007 by kind, with the module's identifier as its
      argument `module`; no repair). `element` and `argument_tree` give
      `public`. `modular.sacm.xmi`'s interface now publishes every element
      the vehicle module cites; `modular-public.sacm.xmi` is the check's
      fixture. In English and Japanese, Chromium, Firefox and WebKit.
- [x] **M8.** Module and contract references (MX17). Built on 6 December
      2026: R27, R28, W68 and W69 of the mapping record, W59 and W38
      amended, and AF-VIEW-022. An `ArtifactReference` naming exactly one
      `ArgumentPackage` (or `ArgumentPackageBinding`) is read after R12 and
      R1 and before R9 to R11, however a line reaches it, as a module (or
      contract) reference: a rectangle with a tab adjoining it at the top
      left (and, for a contract, an equal one at the bottom right; Table
      1:4-1), one geometry in `af-layout`, drawn by the canvas and the
      gallery SVG and held by `af_layout::check` (a tab that does not
      adjoin its rectangle is reported). Its identifier is the module
      identifier of what it names (MX5); its name and statement are its
      own, the statement the module description of §2:5.2.6. A click on a
      module reference's tab or module identifier opens the module's
      diagram, and Element Properties has Open module; a contract
      reference does not open (AF-VIEW-022: its binding is not drawn yet,
      R15). The add menu's Add Module Reference… under a Goal (support or
      context) and a Strategy (context only) opens a dialog choosing the
      module and the join; the parent's module is not listed, and one that
      holds it, or whose module references lead back to it, is listed as
      one that cannot be named (AF-EDIT-076).
      Nothing goes under a reference and it is not challenged
      (AF-EDIT-074); its identifier is refused (AF-EDIT-075). `propose`
      takes `addModuleReference`; `element` and `argument_tree` give
      `names` (the module or contract's id and identifier). The GSN
      checks AF-GSN-017 (a line from a reference), 018 (a contract
      reference as context) and 019 (a module reference naming its own
      module or one that holds it), each an error under GSN3-MOD-008 or
      009; CA7 (no reference inside a contract module) is the contracts
      plan's, noted and not built. The SCCG gives a reference no role, as
      an away element (MX20). EV.1's evidence trace and a packet's
      `EVIDENCE_PATH` follow a module reference into its module, as they
      follow an away goal (M5): from the goals the module's interface
      publishes (M7), or else its top goals, those no node of the module
      supports, one cycle-guarded walk (V16, V27; decided by the user on
      6 December 2026). A contract reference is not followed: its goal
      has no evidence through it, as one under an away goal whose
      citation cannot be read has none. No contract reference is added: its
      contract module waits for K2. `modular-references.sacm.xmi` is the
      fixture. In English and Japanese, Chromium, Firefox and WebKit.
      Proposed with M8, not decided: the menu item's wording and its
      dialog; a Strategy offered context only; the tab a third of the
      width by 12 px; the module identifier as a link besides the tab; a
      reference reached as the target of a relationship (AF-GSN-017) and
      one reached by nothing read as a reference; an interface is no
      module; a contract's identifier its name unless a module or another
      contract has it; AF-EDIT-074 also refusing a challenge, and
      AF-EDIT-076 also refusing a module that holds the parent's;
      AF-GSN-019 counting an ancestor module and both joins, and
      following a chain of module references, by either join, as
      AF-EDIT-076 does; a reference
      moved or connected keeping its evidence or context, one under no
      parent not moved; no SCCG role; the choice folded into the away
      choices of the add menu.
- [x] **M9.** To be supported by contract (MX18). Built on 6 December
      2026: R29 and W70 of the mapping record, W26 and V13, V16 and V20
      amended, the attribute table's `toBeSupportedByContract` row naming
      the key `assuranceForge.gsn.supportedByContract` = `true`, and
      AF-VIEW-023. A Goal declared `needsSupport` whose tag says `true` is
      drawn with Table 1:4-1's decorator, a miniature contract module
      symbol attached centrally immediately below it, in place of the
      undeveloped diamond, and with the uninstantiated triangle over it as
      the combined mark: one geometry in `af-layout`, drawn by the canvas
      and the gallery SVG and held by `af_layout::check`
      (`ContractMisplaced`). An away goal shows the cited goal's mark, as
      it shows the undeveloped one. A tag that marks nothing is kept and
      said (AF-VIEW-023). A Goal's menu has Mark as to be supported by
      contract and Clear the to-be-supported-by-contract mark
      (`setSupportedByContract`, which `propose` takes); the mark replaces
      the undeveloped one, and Mark as undeveloped replaces it, each said
      in the status. Element Properties says it. A supported goal is not
      marked, and nothing goes in support under a marked one, added, moved
      or connected (AF-EDIT-077, §1:4.3.2); a counter goal is not marked
      (AF-EDIT-078); an away goal's mark is the cited goal's (AF-EDIT-067).
      A marked goal supported in its module is an error under GSN3-MOD-013
      (AF-GSN-020), with no repair. SCCG's EV.1, the CSE register's
      AF-REG-004 and a packet's `undeveloped` read it as they read the
      undeveloped mark. `element` and `argument_tree` give
      `supported_by_contract`; the interactive page's data (X3) gives
      `supportedByContract`, and its viewer says it. CA7 (not in a contract module) waits for
      the contracts plan's K1: no contract module is drawn. Fixtures
      `modular-contract.sacm.xmi` and `modular-contract-checks.sacm.xmi`.
      In English and Japanese, Chromium, Firefox and WebKit.
      Proposed with M9, not decided: R29 and W70 as numbered; the tag read
      only when every value says `true`, and AF-VIEW-023 for one that
      marks nothing; the symbol 32 px wide with its tabs a third of it,
      18 px high with 4 px tabs; AF-EDIT-077 refusing support under a
      marked goal (away goals, module references, moves and connections
      included, context allowed) as well as the mark on a supported goal;
      AF-GSN-020 counting a contract reference's support; a counter goal
      refused (MX7); the switch between the two marks both ways, a stray
      tag deleted by marking the goal undeveloped, and a counter goal's
      tag not drawn (AF-VIEW-023); the menu item offered
      on every Goal it may mark, in a case of one module too, and not
      shown where it is refused, as the undeveloped item; the page's
      `supportedByContract` optional in format version 1, as pages
      written before have none; SCCG's
      `undeveloped` true for it; the agent's tree row saying it only when
      true.

## Out of scope

| Left out | Why |
|---|---|
| Contract modules: an `ArgumentPackageBinding` drawn and edited as a diagram, away goals developed inside it (§1:4.3.2, §1:4.7) | A plan of its own (MX1): the [contracts and architecture plan](modular-contracts.md), decided. Read and drawn since its K1 (R30, 6 December 2026); edited in its K2 |
| The architecture view, module relationships and interface connectors (§1:4.4, §1:4.5) | A view derived from the modules, with no carrier needed; a plan of its own: the [contracts and architecture plan](modular-contracts.md), decided |
| Editing interfaces beyond the public decorator: several interfaces, aliases (§2:9.6.4) | MX16 covers the one interface a package has; promotion from contained modules (§1:4.6.5) was built on 23 December 2026 (W107, #1361) |
| Cases split across files (§2:9.7.1) | MX10; planned in the [module files plan](modular-files.md), decided |
| Moving a branch into another module | MX15 |
| Reading GSN Metamodel files (`gsn_:AwayGoal`) | The Rust reader reads SACM 2.3; a GSN-namespace reader is its own step, which would map the away classes as MX2 and MX3 say: the [GSN Metamodel files plan](gsn-metamodel-files.md), decided |

## Open questions

- **Identifiers per module.** §1:4.2.2 lets two modules each have a G1.
  W10 and AF-GSN-009 keep identifiers unique in the whole file (MX11). A
  file from a tool that numbers per module gets AF-GSN-009 today, and its
  repair renumbers nodes the standard allows. Whether AF-GSN-009 should
  count per argument package once modules are built. Answered by MX22,
  decided by the user on 5 December 2026: per argument package. Built in
  M11 (6 December 2026).
- **Turning a direct relationship into an away element.** MX12 reads the
  relationships real files have between packages. A repair could offer to
  replace one with an away goal in the target's module citing the source,
  but which module the away goal belongs in is the author's choice.
- **The undeveloped mark of a cited goal.** Chosen with M1's drawings and confirmed by
  the user on 4 December 2026 ("Yes and yes"): the away goal shows it, as it shows the cited goal's
  identifier and text. With `asCited` its state is the cited goal's,
  `needsSupport` included, and without the mark the citing module would show
  a supported claim that is not. Recorded in the mapping record's "Away
  elements".
- **`asCited` and libSACM.** SACM-CITE-002 warns on an `asCited` Assertion
  that is not a citation of an Assertion. An away solution or context is an
  `ArtifactReference`, which has no declaration, so the warning does not
  reach it; to be checked with libSACM's maintainer that nothing else does.
