# GSN to SACM 2.3 mapping

!!! note "Paths in this page"
    Source and fixture paths such as `libs/sacm/...` name files of the C++
    implementation, on the [`cpp` branch](https://github.com/lasrod/assurance-forge/tree/cpp).
    The mappings and the evidence for them hold for any implementation.

Real-world SACM interchange files are usually **GSN models built on SACM**, not
plain SACM. GSN defines its own concrete classes whose supertypes are SACM
classes, so `xsi:type="gsn_:Goal"` denotes an element that *is a* SACM `Claim`.
Reading such a file therefore involves a transformation, and this page records
what that transformation does and on what evidence — so the decisions stop being
made one at a time.

## Version skew — read this before changing anything here

The three specifications involved move independently, and the GSN metamodel is
the one lagging:

| | Version | Date | Covers |
|---|---|---|---|
| GSN Community Standard | **v3** (SCSC-141C) | current | ACP, Dialectics/Challenge, Choice cardinality |
| GSN **Metamodel** Specification | **v2.2** | July 2021 | GSN Community Standard **v2** only |
| OMG SACM | **2.3** (`formal/23-05-08`) | 2023 | — |

**The metamodel does not cover GSN v3.** Anything v3 introduced — ACP,
Dialectics, Challenge, Choice "m of n" — has no interchange representation, and
v2.2's OCL actively *forbids* the SACM features that would express some of it
(`isCounter = false`, `assertionDeclaration = asserted`).

Two consequences for this library:

- A mapping decision justified only by v2.2 must not be allowed to block GSN v3
  or SACM 2.3 usage. Where v2.2 constrains something that SACM 2.3 permits and
  GSN v3 needs, **the constraint is the stale artifact, not our behaviour.**
- Gaps we hit are tracked in `docs/sacm/sacm-gsn-metamodel-gaps.md` for reporting
  to the SCSC ACWG, rather than being worked around silently in the reader.

## Sources

| Source | Status | Licence |
|---|---|---|
| [GSN Metamodel Specification v2.2](https://scsc.uk/file/gc-main/GSN_metamodelV2-2-1210.pdf) (SCSC ACWG, July 2021) | Normative for GSN | CC-BY-4.0 |
| [Relationship of GSN to SACM](https://scsc.uk/file/gc-main/GSN-and-SACM-v1-1083.pdf) + Annex A ETL rules | Informative, marked legacy (Metamodel V1) | No inline licence — paraphrase only |
| `scsc.acwg.gsn/2.0` ecore (SystemsAssuranceGroup/SACM) | Machine-readable form of v2.2 | No repo licence — study only |
| `acwg.org/3.0/gsn` ecore (wrwei/SACM) | Older revision | Apache-2.0 |
| OMG SACM 2.3 `formal/23-05-08`, `ptc/22-03-13` | **Normative for SACM** | OMG terms |

Fixtures under `libs/sacm/tests/data/sacm23/interop-*` are authored from the v2.2
specification, not copied from tool output.

## Namespaces

Watch the version numbering — it is inverted:

| Namespace | Revision | Notes |
|---|---|---|
| `http://scsc.acwg.gsn/2.0` | **Current** (v2.2 spec) | Adds `AwayAssumption`, `AwayJustification`; spells `Choice` |
| `http://acwg.org/3.0/gsn` | Older | Spells `ChoiceNode`; has the dropped `refersToExternalMaterial` |
| `http://org.eclipse.acme/1.0/gsn` | Legacy ACME tooling | |

All three are accepted on import. See `libs/sacm/src/io/name_tables.cpp`.

## Two things that are not obvious

**Relationship endpoints are reversed.** GSN's `SupportedBy` runs
conclusion→premise; SACM's `AssertedInference` runs premise→conclusion. SACM 2.3
clause 11.14: *"the truth of Claim A — the source — is said to infer the truth of
Claim B — the target."* The v2.2 OCL confirms the GSN direction by constraining
`SupportedBy.source` to `Goal`/`Strategy`. **The reader swaps them on import.**
Without the swap every inference in the argument points the wrong way — a silent
reinterpretation of the safety argument, not a formatting detail.

**Strategy is a node in GSN, an annotation in SACM.** `ArgumentReasoning` hangs
off a relationship via `reasoning` rather than connecting elements directly, so
`Goal ← Strategy ← subgoals` collapses in pure SACM to one `AssertedInference`
carrying an `ArgumentReasoning`. GSN's node-like usage is still legal SACM
because `ArgumentReasoning` extends `ArgumentAsset`.

## Mapping table

`[M]` evidence-backed mapping · `[N]` evidence-backed *absence* of a mapping ·
`[G]` genuine gap needing a project decision.

| GSN construct | SACM 2.3 | | Basis |
|---|---|---|---|
| Goal | `Claim` | [M] | v2.2 Fig 2; ecore |
| Strategy | `ArgumentReasoning` | [M] | v2.2 Fig 2; see note above |
| Solution | `ArtifactReference` | [M] | v2.2 Fig 2 |
| Assumption | `Claim` | [M] | ecore. Pure-SACM export: `assertionDeclaration = assumed` |
| Justification | `Claim` | [M] | ecore. Pure-SACM export: `assertionDeclaration = axiomatic` |
| Module | `ArgumentPackage` | [M] | ecore |
| ContractModule | `ArgumentPackageBinding` | [M] | ecore — *not* ArgumentPackage |
| ModuleReference, ContractModuleReference | `ArtifactReference` | [M] | v2.2: "Modules are modelled as Artifacts". Its `referencedArtifactElement` is the one `ArgumentPackage` or `ArgumentPackageBinding` (modular plan MX17; read by R27 and R28, written by W68) |
| AwayGoal, AwayAssumption, AwayJustification | `Claim` | [M] | ecore. Away\* carry `isCitation`/`citedElement` |
| AwaySolution | `ArtifactReference` | [M] | ecore |
| SupportedBy | `AssertedInference` **(endpoints swapped)** | [M] | v2.2 OCL + SACM 11.14 + real files |
| InContextOf | `AssertedContext` **(endpoints swapped)** | [M] | same |
| **Context** | *none — preserved* | [N] | See below |
| **Choice** / ChoiceNode | *no SACM 2.3 class*: an `ArgumentReasoning` as the inference's `reasoning`, as a Strategy is, tagged `assuranceForge.gsn.role` = `Choice` (R37, E14, W83 to W85) | [G] | Decided 3 December 2026, [pattern plan](../roadmap/pattern-multiplicity.md) PT10 (b); built as its G5 on 9 December 2026; [below](#choice--no-sacm-equivalent) |
| **AwayContext** | *none — preserved* | [G] | Contested in the ecores; see below. In a SACM file an `ArtifactReference` citing a Context is read as one (R25, MX7) |
| Choice "m of n" cardinality | *no SACM 2.3 feature*: the label is the choice's statement; "m of n" is a `TaggedValue` `upperBound` = m, named as SACM 2.4's non-normative `Join` names its attribute (R37, W84) | [G] | GSN v3 concept, no metamodel exists. Decided with PT10 (b); built with G5 |
| Multiplicity and optionality (v3 Table 1:3-1) | *no SACM feature*: the lower element, abstract, tagged `assuranceForge.gsn.multiplicity` = `many` or `optional`, its label an `ImplementationConstraint` of it (R18, E13) | [G] | Decided 3 December 2026, [pattern plan](../roadmap/pattern-multiplicity.md) PT2 to PT5; [below](#multiplicity-and-optionality-r18-e13) |
| **Off-diagram decorator** (v3 §1:2.2.20) | *none — an SVG export split, not model data* | [N] | Decided 2026-09-19; see below |
| ACP, Challenge, Defeated (v3) | partial — see gap report | [G] | v3 has no published metamodel. Challenge/Defeat/ACP work on `Claim` and `AssertedRelationship` (both are `Assertion`s) but **not** on `Solution`, `Context` or `Strategy`, which extend `ArgumentAsset` directly and so have neither `metaClaim` nor `assertionDeclaration`. SACM 2.4 is removing both. See `sacm-gsn-metamodel-gaps.md`. Defeat's carrier on a Claim and a relationship: [below](#defeat-defeated-and-a-tag-for-what-it-replaced-decided-2026-12-05) (decided 2026-12-05) |

### Context — undecidable by design

v2.2 §2.1: *"context elements may be either of type Axiomatic Claim or of type
ArtifactReference. **The type of the Context element is determined by the nature
of its content.**"* The specification's own examples turn on meaning — "The
contractors for this project are BTR construction" is a Claim; "System design
description (Ref Y)" is an ArtifactReference.

There is no property to switch on. The older `refersToExternalMaterial` flag that
some tooling used was dropped from the current metamodel. So the library
preserves Context and diagnoses it rather than picking one, because picking would
be reinterpreting the argument. A tool with a human in the loop can resolve it;
a parser cannot.

<a id="choice--no-sacm-equivalent"></a>

### Choice — no SACM equivalent

v2.2 models it as an `ArgumentAsset` purely *"to enable its connection to
multiple SupportedBy relationships"*, and the class has no attributes. Its "m of
n" semantics arrived in GSN v3, which has no metamodel yet.

**The carrier (decided 3 December 2026, built 9 December 2026).** The
[pattern plan](../roadmap/pattern-multiplicity.md)'s PT10 (b): a choice is
an `ArgumentReasoning`, the `reasoning` of the one `AssertedInference` from
its alternatives to the Goal above it, as a Strategy is (E1), with a
`TaggedValue` `assuranceForge.gsn.role` = `Choice`. Its label, "1 of 3", is
its statement, and "m of n" also writes `upperBound` = m. The evidence:

- GSN v3 Table 1:3-1: "A solid diamond is the symbol for Choice. The
  optional label next to the diamond indicates the cardinality … If no
  label is included then the cardinality can be any value from one to the
  number of supporting elements." Figure 1:3-1 draws G1 over a diamond
  labelled "1 of 3" to G2, G3 and G4, the line from G1 into the diamond
  with no arrowhead.
- GSN v3 §2:8.1.5: the choice symbol is "used to represent alternative
  lines of argument used to support a particular goal"; §2:8.1.7 annotates
  it "e.g. '1 out of n' or '2 out of 3'". Annex 2:A deprecates strategy
  choice in favour of the solid diamond.
- SACM 2.3 §11.13: an inference has one `target` and
  `reasoning:ArgumentReasoning[0..1]`; no class or feature of 2.3 is a
  choice.
- SACM 2.4 beta 1 §15.1: a `Join` "can be used in a structure like a
  Strategy (from GSN)", its attributes tagged values (§15.1.3), and "for
  Patterns, the Join specifies a set of choices"; an `upperBound` alone is
  "a single number" (§15.1.1). The `Join` is in the non-normative package,
  so the names are alignment, not conformance; moving to 2.4 would change
  the class and keep the names.

A label that is a parameter ("{m} of 3") or any other text stays text, with
no bound. What another tool reads: a SACM 2.3 tool shows a reasoning whose
statement is "1 of 3" between G1 and its alternatives, and, if it shows
tagged values, the role and the bound; one that ignores them reads a
Strategy so worded, which is what GSN v3's deprecated strategy choice
was.

Two combinations GSN v3 allows were decided by the maintainer on 13
December 2026 (pattern plan G5-Q1 and G5-Q2). A ball on the line into a
choice (§2:8.1.6: for each of n items, choose m of the alternatives) is
the choice's, its tag and label on the choice's `ArgumentReasoning` and
the choice abstract, as a ball on the line into a Strategy is the
Strategy's (E13, W91); `AF-EDIT-113` is retired. A choice with a
Strategy above or below it stays refused (`AF-EDIT-112`): each
alternative is written as a Goal, with its own Strategy below it where it
has one.

### AwayContext — contested, left preserved (decided 2026-07-20)

Both published ecores declare `ArgumentAsset` (no concrete equivalent), while the
v2.2 prose and the ACWG transformation rules say `ArtifactReference`. Retyping
evidence on a 2-versus-2 split is not something to do silently.

**Decision: leave it preserved and diagnosed.** Revisit only if a corrected
metamodel settles it, or if real files show the ambiguity actually costs us
something. Recorded here so it is a standing decision rather than an oversight
someone "fixes" later without the context.

**In a SACM file** (modular plan MX7, read since M4, 5 December 2026). The
question above is of the GSN Metamodel's `AwayContext` class, which a SACM
file does not hold. There an away context is an `ArtifactReference` with
`isCitation` citing a node drawn as a Context in another package (R25), the
class the editor writes a Context as (W5), and the editor adds one so
(W66). A Context written as a `Claim` cannot be told from a Goal, an
Assumption or a Justification, so it is cited as the one it is drawn as
(R19). Reading GSN Metamodel files, where the ecore type matters, is the
[GSN Metamodel files plan](../roadmap/gsn-metamodel-files.md).

### Off-diagram — an export split, not model data (decided 2026-09-19)

GSN v3 §1:2.2.20 makes an off-diagram decorator normative. The public v2→v3 changes
deck (`https://scsc.uk/file/gc-main/GSNv2-to-v3_changes-1092.pdf`, 04/05/2021,
slides 27–28) introduces it as *"'off diagram' notation to link separate diagrams
that illustrate fragments of a goal structure"*, records §1:2.2.20 as an *"added
normative part of the standard saying that off-diagram decorator need to be distinct
from the GSN elements"*, and says the standard *"recommends a preferred off-diagram
symbol"*. The accompanying figure draws the same goal `G5` twice, once as the bottom
element of diagram y and once as the top element of diagram x, each occurrence
labelled with the other diagram's name.

*Fragments of a goal structure* is the reading that settles it: one argument, drawn in
several pieces because it does not fit on one. **The decision (#454): off-diagram is an
SVG export concern.** When an export is split across several SVG files, the decorator
marks where each piece continues, and the "diagram" it names is the other file.

- **Nothing is stored in SACM or the project.** SACM models argument content, not its
  presentation, and has no diagram construct; this reading does not need one. The
  model, authoring, validation and interchange columns of GSN3-CORE-012 are therefore
  `n/a`, and only rendering remains.
- **The canvas does not draw it.** It shows the whole argument and has no pages to
  split. The decorator appears only in split exports, which is what report creation
  (`AF-ENG-004`) needs.
- **It is not an `ArgumentPackage`.** A package is a GSN **Module**, and a goal in
  another module is reached through an Away Goal (GSN3-MOD-003), which cites within one
  SACM file. Reading "diagram" as "package" would answer a Core requirement with the
  Modular extension's semantics.

GSN Metamodel v2.2 still has no class for the decorator (gap row 14 in
`sacm-gsn-metamodel-gaps.md`), which matters to tools exchanging split diagrams and not
to this one, since an export split is regenerated rather than exchanged.

### Defeat — `defeated`, and a tag for what it replaced (decided 2026-12-05)

GSN v3 defines Defeated as "a status that may be assigned to elements and
relationships" (§1:6.2.4), drawn as a cross on an element (Table 1:6-1) or a
relationship (Table 1:6-2). SACM 2.3 holds it as the `defeated` literal of
`AssertionDeclaration` (§11.8), on a Claim (§11.11, Annex C Figure C10) and on
any `AssertedRelationship` (Figures C18, C26, C34).

- **A relationship** is declared `defeated`. This is SACM 2.3's own form (the
  standard; [challenges plan](../roadmap/milestone-2-challenges.md#defeat-decided)
  DF1). A relationship may hold another declaration first (`needsSupport`,
  `assumed`, `axiomatic` or `asCited`, drawn by E6 with AF-VIEW-008), which
  `defeated` would replace. It is recorded in the same tag as a Claim's
  (below), and Clear Defeat restores it. **Decided by the user on 5 December 2026 (accepted as a set)** (DF1), following
  DF2, so the tag means the same on a Claim and on a relationship.
- **A Goal, an Assumption or a Justification** is declared `defeated`, and a
  `TaggedValue` `assuranceForge.gsn.declaration` records the declaration it
  replaced: `asserted`, `needsSupport`, `assumed` or `axiomatic`. Clearing the
  defeat restores that declaration and removes the tag. **Decided by the user
  on 5 December 2026** (DF2 a), over keeping the declaration with a tag saying
  defeated (another tool would see no defeat) and over waiting for SACM 2.4.
  The declaration is one slot, which also tells a Goal from an Assumption and
  a Justification, and whether a Goal is undeveloped ("`undeveloped` occupies
  the declaration" below). With the tag, the kind and the mark survive the
  defeat. A tool that ignores the tag sees a defeated Claim of no kind.
- **SACM 2.4 beta 1** (`ptc/26-05-28`) drops `defeated` and adds
  `ArgumentConcept.isDefeated : Boolean` on every argument element. With the
  move to 2.4, the tag's declaration is restored and `isDefeated` is set.
- **Not covered:** defeat of a Strategy, a Solution or a Context, which SACM 2.3
  cannot hold (gap row 3; blocked, for the user to decide later).

**Decided by the user on 5 December 2026 (accepted as a set)**, the rest of the plan:

- **Reading a defeated Claim** (DF3, R7's replacement): with the tag, or a type
  R1 records, it is drawn as that declaration or type would draw it (R2 to R5),
  with the cross. Without either, it is drawn neutral with the cross, and
  AF-VIEW-002 narrows to "defeated, kind unknown". Principle 1 above: a Claim's
  shape comes from what it declares.
- **Reading a defeated relationship** (DF4, E5a's replacement): drawn as E1 to
  E5 draw it, with a cross on its first edge, where E5 puts a challenge and E11
  an ACP (§1:5.3.3, §1:6.3.12). AF-VIEW-011 is retired.
- **What may be marked** (DF5): a node drawn as a Goal (a counter goal too), an
  Assumption or a Justification; a line drawn as SupportedBy, InContextOf or a
  challenge, on its first edge (W29's rule). Not an away element, a neutral
  node, a placeholder (R16) or an ACP description (R17).
- **Only after a challenge** (DF6): offered on what a challenge targets
  (§1:6.3.7, §1:6.3.11; SACM §11.8, "defeated by counter-evidence and/or
  argumentation"). A file's defeated element that no challenge targets is a
  warning, AF-GSN-034 (G7, [below](#the-warning-of-df6)).
- **An away element** shows the cited element's defeat and is not defeated on
  its own (DF7; `asCited`, §11.8).
- **A defeated goal's undeveloped mark** (DF8) is drawn from the tag; commands
  that write the declaration (W11, W26) are refused on a defeated goal.

R7 and E5a were replaced as above by the plan's G5, built 9 December 2026,
with DF8's refusals (AF-EDIT-116): a command that would write a defeated
Claim's declaration, or change a defeated relationship's sources or target,
is refused until the defeat is cleared. Mark Defeated and Clear Defeat are
W87 and W88 ([below](#marking-and-clearing-defeat)), built 9 December 2026
with the plan's G6.

### A contract module holds citations and relationships (decided 2026-12-05)

A GSN contract module is an `ArgumentPackageBinding` (mapping table). GSN v3
lets it hold goals, strategies and justifications of its own (Table 1:4-2,
§1:4.7.2). SACM 2.3 §11.5's OCL requires every element of a binding to be a
citation, and libSACM accepts citations and `AssertedRelationship`s only
(D-IFACE-CITE; anything else is SACM-PKG-001, an Error).

**Decision: a contract module holds away elements and the relationships between
them, nothing else.** Its own goals, strategies and justifications are refused
with a code. A file whose binding holds them is drawn as it is, with libSACM's
error. **Decided by the user on 5 December 2026**
([contracts and architecture plan](../roadmap/modular-contracts.md) CA4 a),
over a companion package tagged as the binding's and over waiting for SACM 2.4.
The gap is row 18 of `sacm-gsn-metamodel-gaps.md`.

**Decided by the user on 5 December 2026 (accepted as a set)**, the rest of that plan:

- **Where a new binding is held** (CA3): beside its participants' modules, in
  the argument package that holds them all, or in the case's
  `AssuranceCasePackage` when they are at the top. Not in an
  `AssuranceCasePackageBinding` (§11.5's prose), which binds peer
  `AssuranceCasePackage`s (§9.4) that a case in one file does not have.
  libSACM accepts a binding in a package (D-PKG-HOMOG).
- **Its participants** are the interfaces of the modules it relates, at least
  two (§11.5 and its OCL; GSN §1:4.7.1, §1:4.7.3).
- **Reading a binding** (CA5, R15's replacement for bindings): a contract
  module, a diagram of its own. Its citations are away elements (R19 to R23,
  through the participants' interfaces); lines from them are allowed
  (Table 1:4-2); its relationships are SupportedBy and InContextOf. An element
  of its own that is no citation is drawn by R2 to R11, with libSACM's
  SACM-PKG-001 kept; only an element of unknown kind is neutral. Built in the
  plan's K1 (6 December 2026) as R30 and R31, which replace R15 for bindings.
- **Module relationships** (CA10) are derived and stored nowhere. ModuleSupportedBy
  runs from M1 to M2 when a node of M1 has a SupportedBy line to an away
  element of M1 citing an element of M2, to a node of M2, or to a module
  reference naming M2; ModuleInContextOf likewise for InContextOf
  (§1:4.5.2, §1:4.5.4, Table 1:4-4). An ACP's confidence argument is not one.

### Confidence arguments (decided 2026-12-05)

GSN v3: "The corresponding argument could be located in a paragraph of
accompanying text, a goal in the local argument, or a goal in a separate
module" (§1:5.2.3). "An Assurance Claim Point (ACP) can be used in GSN to
indicate that a confidence argument is associated with an assertion in a risk
argument" (§1:5.1.1). The standard has no notation that marks an argument as
risk or confidence, and SACM 2.3 has no kind of argument.

- **A goal of the local argument** (A9): Add ACP's third choice makes a new
  `Claim` in the line's package, numbered `ACPn` as W34 numbers one, a top goal
  beside the argument the line is in, named by the relationship's `metaClaim`.
  Link ACP to (W36) also offers the top goals of the line's own package, except
  one whose argument holds the line, directly or through a confidence argument
  within it (AF-EDIT-034, #949). Removing the ACP keeps or
  deletes such a goal as the user chooses (A10, as W35 does for a package).
- **Risk and confidence told apart** (A11): derived, nothing stored. A
  confidence argument is a `Claim` an ACP's `metaClaim` names, with what is
  under it; a confidence module is an argument package whose top goals all
  are. The C++ application's `assuranceForge.argumentPackage.purpose` tag is
  kept and not read. Built 9 December 2026 (G8): R38.

**Decided by the user on 5 December 2026 (accepted as a set)** ([ACP plan](../roadmap/milestone-2-acps.md#later-goals-decided)
A9 to A11). W34, W35 and W36 changed with its G7, built 9 December 2026: the
goal A9 makes is tagged `assuranceForge.gsn.acp` = `goal`, which is how W35
tells it from a goal linked (proposed with G7).

The tag `assuranceForge.gsn.acp` is this project's own, on the confidence
`Claim` W34 makes, and no mapping of GSN: the standard and SACM say nothing of
who an argument was made for.

| Value | On | Read by |
|---|---|---|
| `description` | the text of an ACP in the line's package | R17, which draws it as the ACP |
| `goal` | a goal made for an ACP in the line's package (A9) | W35 (A10), a move to another module, V16 |
| `argument` | a goal made for an ACP in a module of its own | V16 |

`goal` and `argument` count only while an ACP names the goal, and W36 deletes
either when it links the goal. `argument` was decided by the maintainer on 27
December 2026 (#1827); a goal made before it has none, and is read as a goal
linked. A value not listed here is kept as any tagged value is, and not read.

### A module holding modules (decided 2026-12-05)

GSN v3: "A module may contain one or more arguments and may contain other
modules" (§1:4.1.3). SACM 2.3: "If an ArgumentPackage has nested
ArgumentPackages, then it is only allowed to contain ArgumentPackages" (§11.4;
libSACM SACM23-VAL-012, with a contained interface or binding exempt,
D-PKG-HOMOG).

**Decision: an argument package holds either an argument or modules.** A
package that holds argument packages is a module whose contained modules are
drawn in its architecture view (§2:9.5.1, footnote 5). The editor refuses to
add a node to a package that holds modules, and a module to a package that holds
nodes. A file that mixes them is drawn as it is, with libSACM's SACM-PKG-001.
**Decided by the user on 5 December 2026**
([modular plan](../roadmap/modular-extension.md) MX21 a), over a contained
package tagged as the module's own argument and over writing mixed packages.
The gap is row 19.

**Built 6 December 2026 (modular plan M10):** R32, W75 and W76, W57 and W9
amended, and AF-EDIT-086 and 087. Since the architecture view was built
(contracts plan CA9, K3, 6 December 2026), a module of modules that holds no
argument opens its architecture view from its Case Explorer row ("Modules")
and from a module reference naming it; a mixed one opens its argument there,
and its architecture view from the row's menu. See [The architecture
view](#the-architecture-view-ca9-to-ca11-k3).

### Identifiers per module (decided 2026-12-05)

GSN v3: "each argument module has its own namespace for identifiers … Element
identifiers must be unique within a single argument module" (§1:4.2.2).

**Decision.** Uniqueness is checked per argument package: AF-GSN-009, W15's
refusal of an identifier another element has, and W38's renumbering count the
nodes of one package. W10 still numbers a new node above every identifier in
the file, so the editor never makes a duplicate itself. Where nodes of several
modules are shown together and two share an identifier, they are shown as
`[Module]G1`, the form §2:9.6.4 uses, with the module identifier of MX5.
**Decided by the user on 5 December 2026** (modular plan MX22 b), over keeping
whole-file uniqueness and over numbering each module from G1.

**Built on 6 December 2026** (modular plan M11), with T1, W10, W15 and W38
amended. A node's module is the one that holds it, nearest first: an argument
package, or a contract module (R30); a module inside another numbers on its
own. Where the whole case shows two nodes of different modules with one
identifier, each is shown as `[Module]G1`: in the diagram and its exports, the
Argument Navigator, the problem list, the registers and an agent's answers. A
package's diagram needs no such form: its nodes are of one module, and one of
another carries its package's name (A6 of the ACP plan). An away element and
a module or contract reference are not told apart by it: they name their
module otherwise (MX14, R27, R28). What the user edits
is the identifier itself (T1); nothing of the form is stored. Proposed with
M11: these choices, recorded in the plan's M11.

### Citations into another file (decided 2026-12-05)

A `citedElement` may be an `href` into another file (XMI 2.5.1 §7.10.2;
libSACM ADR 0040), which R21 draws neutral today.

**Decision: the open file is the case, and the files it cites are opened beside
it, read-only.** The desktop resolves the `href`'s relative URI in the open
file's folder and asks the user before reading. The web application asks the
user to pick the file. Each opening needs the user's consent. An away element
whose `href` names an element of a linked file is read as an away element (R19
to R23). Only the open file is edited and saved. **Decided by the user on
5 December 2026** ([module files plan](../roadmap/modular-files.md) SF1 b),
over one file only and over several files edited together.

**Decided by the user on 5 December 2026 (accepted as a set)**, the rest of that plan:

- **Finding a linked file** (SF2): the `href`'s document part is a URI relative
  to the open file (XMI 2.5.1 §7.10.2). An absolute one is kept as it is.
  Built on 9 December 2026 (the plan's SF-1): an absolute one, or one with a
  scheme, is never read (AF-LINKED-004); a relative one is read, with the
  user's consent, from the open file's folder, its percent-escapes decoded.
- **Reading through** (SF3, R21's replacement): an away element whose `href`
  names an element of a linked file is read as R19 to R23 read one in this
  file. A linked file that is missing, unreadable or lacks the id keeps R21's
  neutral drawing, with AF-VIEW-020 or a code that says which. Built on
  9 December 2026 (the plan's SF-2): R21 now reads it, with AF-VIEW-026 for a
  file that could not be read and AF-VIEW-027 for an id it does not hold.
  AF-GSN-015 compares its own texts with the linked file's element; AF-GSN-024
  does not count one in a contract module, as whether a linked module takes
  part in a contract is not decided.
- **Writing a citation** (SF4) into a linked file: `AddReference::new_href`
  with a URI relative to the open file. Built on 9 December 2026 (the
  plan's SF-3, W60 and W66 extended): the away element is the same `Claim`
  declared `asCited` or `ArtifactReference` as W60 and W66 write, with
  `isCitation`, and its `citedElement` is the `href` `part#id` alone, where
  `part` is the document part the case already cites the file by and `id`
  the element of that file, never its interface's citation of it. It reads
  back by R21 as SF-2 reads one. Only an element of a module of a file
  read, of the kind, and with an interface one it publishes (MX6), is cited.
- **Saving elsewhere** (SF8): on the desktop, each relative `href` is
  rewritten so that it names the same file from the new folder, or the save
  is refused when it cannot. The web application rewrites nothing, and Save As
  names the files that must sit beside the case. Built on 9 December 2026:
  only an `href`'s document part changes, its type and fragment kept, in
  every end (`SetReferences` with the end's ids and hrefs); one a proxy or
  an expression holds, which no edit rewrites, refuses the save
  (AF-SAVE-012) rather than being left to name another file.
- **Review and recovery** (SF6) record each linked file's SHA-256; a proposal
  is current only while they match, as well as the open file's (RR4).
  Built on 9 December 2026: the digest is of the file's bytes as read, and
  the files are recorded by their `href`'s document part, beside the case's
  digest in the report and the recovery copy; no
  copy of another author's module is kept. Nothing of the mapping changes.

### GSN Metamodel files — read-only first, imported later (decided 2026-12-05)

Files typed with the GSN Metamodel's classes (`gsn_:Goal` and so on, in the
three namespaces above) are read with libSACM's tolerant read, each GSN class
declared a subclass of its SACM class in the mapping table (libSACM ADR 0044,
D3). Context, Choice and AwayContext have no SACM class and stay preserved.

**Decision: such a file is first opened read-only**, drawn, checked and
reviewed, never saved over. **It is imported later**: written as a new SACM 2.3
file after the user has decided each Context, choice and away context, once
libSACM offers LIB-EDIT-016 (discarding a declared subclass; in sacm 0.7.0 as
`edit::DiscardPreservedContent`) and reads preserved content by value
([libSACM#170](https://github.com/lasrod/libSACM/issues/170), in sacm
0.7.1, taken on 10 December 2026). A Strategy marked undeveloped (v2.2's
`Strategy.undeveloped`) refused the file until 24 December 2026; its mark is
now carried by R39's tag (#1636). It is not written
back as a GSN Metamodel file. **Decided by the user on 5 December 2026**
([GSN Metamodel files plan](../roadmap/gsn-metamodel-files.md) GM1 b, then c).

**Decided by the user on 5 December 2026 (accepted as a set)**, the rest of that plan:

- **R1 is extended** (GM3): a GSN class declared as a subclass
  (`SacmElement::subclass()`) is a recorded GSN type, as
  `sacm.import.extensionType` is. A `gsn_:Assumption` is an Assumption
  whatever its declaration says, since v2.2 pins every declaration to
  `asserted`. The GSN attributes held with it are read by the attribute table.
  A Strategy's `undeveloped` is drawn from the attribute held with it. Context,
  Choice and AwayContext are drawn neutral with a code. Built with GF-1
  (below).
- **Importing** (GM5) asked the user to decide each Context (as W5 writes
  one, or as a Claim), each choice (as pattern plan PT10) and each away
  context (as MX7). It refuses a file with any GSN attribute the attribute
  table does not map, a Strategy's `undeveloped` among them. **Replaced by
  the maintainer on 13 December 2026** (#1176): every Context is imported as
  W5 writes one, drawn as a Context, and no Context is asked about. A Claim
  cannot be drawn as a Context in SACM 2.3: R5 draws an axiomatic Claim as
  a Justification and R6 an asserted one as a Goal, so the Claim would
  change the argument drawn.

**Built 9 and 10 December 2026 (GF-1).** `af_api::gsn_metamodel` reads a
file that names a GSN namespace tolerantly, every class of the mapping table
declared a subclass of its SACM class in all three namespaces, and opens it
read-only when an element was read as one (`AF-OPEN-005`). On the
`Document` so read, each `SupportedBy` and `InContextOf` whose ids all name
elements has its ends swapped by one SACM operation (`SetReferences` of
`source` and `target`, each with its end's cross-document references,
`href`), since v2.2 has them from the conclusion to the premise (v2.2
§2.1.1, SupportedBy and InContextOf: "a source is a Goal or a Strategy");
the swap is in memory, and the file is never written (`AF-SAVE-013`), nor
any edit made on it (`AF-EDIT-126`, for a person and for an agent's
`propose`; the problem list offers no repair). One whose ids all name
elements and that libSACM will not turn round refuses the file, rather than
draw the premise supporting the conclusion: `AF-OPEN-006`, naming the line
and libSACM's code of why (#1027), not the strict read's refusal of the GSN
classes. A file is a candidate only when it declares a GSN
namespace (`xmlns`), not when a tag records a GSN type (R1). Findings filed
on it are kept in the recovery copy, which holds the review alone; a copy
that holds changes to a case is not restored onto it (`AF-RECOVER-006`), and
a copy of it found for an editable file of the same name offers its review
alone, the document left as it is (#1027). R1
draws each element by its declared GSN class (above). Since sacm 0.7.1,
which reads preserved content by value
([libSACM#170](https://github.com/lasrod/libSACM/issues/170)), the view
(`af_gsn::metamodel`) also reads, never changing the document:

- **The GSN attributes**, those v2.2 Figure 2 gives each class, by the
  attribute table below: a Goal's `undeveloped` is R3's decorator, its
  `toBeSupportedByContract` R29's, which excludes it (both set, R29's alone,
  as `needsSupport` with the tag reads); a Strategy's `undeveloped` is drawn
  from the attribute alone, as decided above; `uninstantiated` of a Goal,
  Strategy, Solution or Context is R13's decorator; `isPublic` of a Goal,
  Solution or Context is R26's; a `SupportedBy`'s or `InContextOf`'s
  `isMany` or `isOptional` is R18's ball on its line, and both at once no
  ball, with AF-VIEW-016. An attribute is read as an XML Schema boolean; one
  that is not, or not of its element's class, is not drawn, and libSACM's
  SACM-XMI-003 names it as a Warning; libSACM names one that is drawn too,
  as Information (#1023, below). An away element shows what it cites (R19). An
  undeveloped Strategy is not reported as supporting nothing (AF-GSN-008):
  GSN v3 Table 1:2-1 puts the mark on a Strategy for that.
- **A Context, a Choice and an AwayContext**, which have no SACM class, are
  each a neutral node with its id as identifier (T1), its `name` (T2), its
  description in the language shown (T3), and its code: AF-VIEW-028,
  AF-VIEW-029, AF-VIEW-030. A Context's `isPublic` and `uninstantiated` are
  drawn. It is a node of the module that holds it.
- **Their lines.** A `SupportedBy` or `InContextOf` with an id that names no
  element, such as one of those three, is left as read, in GSN's direction,
  and drawn so: from each source, the conclusion, to the target, the premise
  (`af_gsn::metamodel::in_gsn_direction`, which the reader asks too). An end
  that is neither a node nor one of those is not placed (AF-VIEW-009). Its
  details tell its ends as SACM names them, the conclusion as the target;
  each conclusion of one with more than one source is told as a target
  (`RelationshipDetails.other_targets`, #1027), never as a premise.
  libSACM still reports each such id as naming no element (SACM-REF-003).
- **A Claim read as an away class that is no citation** (an AwayGoal,
  AwayAssumption or AwayJustification without `isCitation`) is drawn
  neutral with AF-VIEW-001, not by R2 to R11: its declaration, which v2.2
  pins to `asserted`, cannot say which it is, and R2 would draw an away
  assumption as a Goal (principle 3).
- **A Strategy at the ends of `SupportedBy`**, as v2.2 has every Strategy, is
  reported with AF-GSN-007, as in any SACM file: the mapping table makes a
  Strategy the reasoning of an inference, and its fold (above) is an edit,
  refused on a read-only file. The import (GM5) is where it is folded.

**Which findings mark a node (decided by the maintainer on 18 December
2026, #1023).** The general rule: **a finding about the file's format,
whose consequence the reader fully accounts for in what it draws, is
Information. A finding about the argument, or about content that is lost or
not drawn, keeps its severity.** On a file open read-only as a GSN Metamodel
file, these are therefore Information (`af_problems::gsn_metamodel_problems`),
listed in Problems with their element and line, shown by the filters, and
marking no node (PL4). Each check but the first reads what the view drew,
never its rules:

- SACM-XMI-010 in every form (`xsi-type`, and `-on-name`, `-on-name-value`,
  `-on-text`, `-on-text-value`, `-on-proxy`): each is read as `xmi:type`,
  and nothing is lost;
- SACM-XMI-003/subclass-type-kept, when the view draws the element as its
  GSN class (`af_gsn::metamodel::draws_class`): a node of the kind R1
  gives the class, an away element of it for an away class, a module or
  contract reference node, a line of a SupportedBy's or InContextOf's
  kind, and for a Module or ContractModule a node drawn in it;
- SACM-XMI-003/attribute-kept, when the attribute is one the attribute table
  reads, a boolean on its own class, and the node or line it is held with
  is drawn with that decoration or ball
  (`af_gsn::metamodel::draws_attribute`);
- SACM-REF-003/preserved-target, when the reference is a SupportedBy's or
  InContextOf's end that the view draws as a line into a Context, Choice
  or AwayContext it draws: the node says why with its own code
  (AF-VIEW-028 to AF-VIEW-030).

Everything else keeps libSACM's severity, as content not drawn: an element
drawn neutral, such as an away element whose citation does not resolve
(AF-VIEW-004, AF-VIEW-019 to AF-VIEW-021) or an away class that is no
citation (AF-VIEW-001, AA1 of `gsn-metamodel-attributes.xmi`), or not drawn
at all; an attribute the view does not read, reads as no boolean, or drew
otherwise (a Goal's `undeveloped` that R29 clears, by the attribute or by
SACM's tag; a line's `isMany` beside its `isOptional`; the ball of a line
not drawn, or another tag's); a reference to a Context that is no line drawn
into it (a line's reasoning, what an away element cites). So do the
file-level notes (SACM-XMI-015, SACM-XMI-017) and the kept elements
(SACM-XMI-003/element-kept). AF-GSN-007, about the argument, stays an
Error. libSACM and the codes are unchanged; the same findings of any other
file keep their severity.

`crates/af-api/tests/gsn_metamodel.rs`, `af-mcp`'s `stdio.rs` and
`ui/e2e/gsn-metamodel.spec.ts`, on `testdata/sacm/gsn-metamodel.xmi` and
`testdata/sacm/gsn-metamodel-attributes.xmi`.

**The import built 13 December 2026 (GF-2, #1176).**
`af_gsn::metamodel::import` makes the document read into a SACM 2.3 case on
a copy, by SACM operations, using only what this record says, with the
maintainer's decisions of 13 December 2026 on #1176:

- **Each class with a SACM class** loses its subclass and the attributes
  held with it (`DiscardPreservedContent`, LIB-EDIT-016), each attribute
  first carried by the attribute table: `undeveloped` of a Goal as
  `needsSupport` and of a Strategy as R39's tag, `toBeSupportedByContract` as `needsSupport` and R29's tag
  (both set, R29's alone, as GF-1 reads them), `uninstantiated` as
  `isAbstract`, `isPublic` by W67, a line's `isMany` or `isOptional` as R18's
  tag on the element at its lower end. **A SupportedBy whose premise is a
  Solution** (an `ArtifactReference`) is made an `AssertedEvidence` with
  the line's id, name and ends, as the editor writes a Solution under a Goal
  (E3), so that the imported case draws and is edited as one made here:
  kept as the `AssertedInference` the mapping table gives a SupportedBy,
  R11 would draw the Solution neutral (**decided by the maintainer on 13
  December 2026**). A line with a Solution and another premise is refused;
  so is any line made again, this one and those to a Context, a choice or an
  away context, that holds more than its ends and its name: a `metaClaim`,
  which is its assurance claim point (E11), or a `gid` among them. An Assumption is declared `assumed`
  and a Justification `axiomatic` (mapping table, "Pure-SACM export"), and
  each Strategy is folded into the inference above it by W39.
- **A Context** is made as W5 writes one, an `ArtifactReference` drawn as a
  Context (R10), with its `xmi:id`, name, descriptions, `isPublic` and
  `uninstantiated` (GM5 as replaced, above). Each
  InContextOf to it becomes an `AssertedContext` from it to its node, with
  the line's id and name.
- **A choice** is PT10 (b): an `ArgumentReasoning` with its id, name and
  descriptions, tagged as a choice, `upperBound` = m for an "m of n" label
  (W84), the reasoning of one `AssertedInference`, the line into it with
  its id, from its alternatives to the Goal above it. A ball on the line
  into it is the choice's (G5-Q1), and the choice abstract by it; on a line
  out, the alternative's. One line in from a Goal and lines out to Goals
  only, else refused. Its lines out become that one inference, as W39 makes
  the lines below a Strategy the one above it: their ids and names, which
  GSN does not draw, are not kept.
- **An away context** is MX7: an `ArtifactReference` with `isCitation`,
  citing the Context its `citedElement` names, which must be one of the
  file's, in another module; else refused. It then shows the cited
  Context's identifier and text (R25), its own kept and not drawn
  (accepted by the maintainer on 13 December 2026).
- **Refused** (AF-IMPORT-002 to 006, [the plan's table](../roadmap/gsn-metamodel-files.md#the-imports-codes-gf-2)):
  any attribute the table does not map, or
  that is no boolean, or a line both many and optional; content kept that
  the import does not carry; a choice that is not one Goal above and Goals
  below; an away context citing nothing it can carry; an away element that
  is no citation (by the check below); and a Strategy W39 does not fold.
  The four refusals beyond GM5's list were accepted by the maintainer on 13
  December 2026. A file with pattern notation (an uninstantiated element, a
  ball, a choice) is imported as a case, the notation as the attribute
  table carries it (accepted the same day).
- **The check that nothing was lost** (GM5): the imported case is drawn
  and compared with the file as drawn, node by node (kind, the decided one
  for a Context, choice or away context; each mark; identifier, name,
  statement and their languages; what an away element cites; module) and
  line by line (ends, kind, ball, defeat, whatever relationship draws it),
  and each assurance claim point; anything
  drawn otherwise refuses the import, AF-IMPORT-004 naming it. An away
  assumption that is no citation, drawn neutral (GF-1), is so refused.

## Attribute mappings for pure-SACM export

These apply when transforming *out* to plain SACM. Inside a GSN model the v2.2
OCL forces `assertionDeclaration = asserted` on everything, so the distinctions
live in `xsi:type` and in GSN's own boolean attributes — **drop the GSN type and
you lose them.**

| GSN attribute | SACM |
|---|---|
| `undeveloped` | Of a Goal: `assertionDeclaration = needsSupport` (R3, W26). Of a Strategy, which has no declaration: *no SACM feature*, a `TaggedValue` `assuranceForge.gsn.undeveloped` = `true` (R39, W113) |
| `uninstantiated` | `isAbstract = true` |
| `toBeSupportedByContract` | `needsSupport` + TaggedValue `assuranceForge.gsn.supportedByContract` = `true`: the declaration is the one slot the undeveloped mark takes too, which this decorator excludes (GSN v3 Table 1:4-1), and the tag says which of the two it is. Read by R29, written by W70 (modular plan MX18, decided 3 December 2026; built 6 December 2026, M9) |
| `isPublic` | A citation of the element (`isCitation`, `citedElement`) held in an `ArgumentPackageInterface` that `implements` the element's argument package, not a `TaggedValue`: SACM 2.3 §11.6 says an interface "cites only a subset of those claims that are intended to be mapped / used … by other ArgumentPackages", which is what GSN's public means (v3 §2:9.6.2). Read by R26, written by W67 (modular plan MX16, decided 3 December 2026; built 5 December 2026, M7) |
| `isMany`, `isOptional` | *no SACM feature*. Assurance Forge writes a `TaggedValue` `assuranceForge.gsn.multiplicity` on the element at the line's lower end: `many` is v2.2's `isMany`, `optional` its `isOptional` (R18; pattern plan PT2, PT4) |

### `undeveloped` occupies the declaration, so it is confined to a Goal

The row above is a *substitution*, not an addition: SACM has one
`assertionDeclaration`, so `needsSupport` and `assumed` / `axiomatic` /
`defeated` / `asCited` are mutually exclusive. Inside a GSN model that never
bites, because v2.2's OCL pins the declaration to `asserted` and GSN keeps
`undeveloped` in its own boolean. In a SACM-native store — which is what
Assurance Forge keeps — the two land in the same slot.

**Decision: the editor sets the decorator only where the declaration is
`asserted` or `needsSupport`, and refuses otherwise.** This is not a workaround
for the collision; it is what the notation already says. Undeveloped means "requires
support that has not yet been provided", and GSN reaches an Assumption or a
Justification through `InContextOf`, never `SupportedBy` — there is no support
for them to be missing. An element that would collide is, by construction, an
element the decorator does not apply to.

So this is **not** a gap worth reporting: no GSN v3 construct needs
"assumed *and* undeveloped", and inventing an encoding for it would create a
combination the notation cannot draw. (Contrast the genuine gaps in
`sacm-gsn-metamodel-gaps.md`, which are all cases where v3 *requires* something
SACM cannot hold.)

Getting here cost a real defect, recorded so the reasoning is not re-derived from
scratch. Assurance Forge used to keep `undeveloped` as a boolean beside the
declaration, write both on save, and read the shorthand back only when the
declaration was still `asserted` (`xmi_reader.cpp`, deliberate and correct).
Marking a GSN Assumption undeveloped therefore reported success and changed
nothing, in memory or on disk, while the status bar said it had worked. The
editor now writes the declaration itself, and the inspector offers the control
only where it can be honoured. Tests:
`LibraryPrimaryEditFlip.UndevelopedDecoratorSticksOnAGoalAndIsRefusedOnAnAssumption`.

## Recording the original GSN type

Resolving a GSN type to its SACM supertype is lossy — `Goal`, `Assumption` and
`Justification` all land on `Claim`. Two mechanisms keep the distinction, both
in `libs/sacm/src/io/xmi_reader.cpp` (`record_extension_origin`):

1. **The original type is recorded** in a reserved TaggedValue with the key
   `sacm.import.extensionType`, whose value is the namespace-qualified type in
   Clark notation: `{http://scsc.acwg.gsn/2.0}Goal`. Qualified, because a
   document may mix GSN revisions and a bare `Goal` would be ambiguous. This
   follows the `sacm.import.name` / `sacm.import.assertionDeclaration`
   convention (clause 8.12).
2. **The declaration v2.2 requires is applied** — `Assumption`/`AwayAssumption`
   → `assumed`, `Justification`/`AwayJustification` → `axiomatic` — but only
   when the file did not state one. An explicit `assertionDeclaration` is more
   specific than one inferred from the type and wins, the same rule the
   `undeveloped` shorthand follows.

Both survive save-and-reload. Note that a save **normalizes to SACM types**: the
information round-trips, the GSN syntax does not. Re-emitting `xsi:type="gsn_:Goal"`
would be a compatibility-save feature and is not implemented.

Tests: `SACM23_COMPAT_002_OriginalGsnTypeIsRecordedOnImport`,
`SACM23_COMPAT_002_GsnAssumptionAndJustificationAreNotPlainGoals`,
`SACM23_COMPAT_002_RecordedGsnTypeSurvivesSaveAndReload`,
`SACM23_COMPAT_002_ExplicitAssertionDeclarationBeatsTheGsnType`.

## Reading a SACM 2.3 file as GSN

The table above says how GSN is written into SACM. Opening a SACM 2.3 file needs
the reverse: which GSN element each SACM element is drawn as, and which edge
each relationship becomes. The reverse is not unique, because several GSN
elements share one SACM class. These are the rules the Rust view (`af-gsn`)
follows. Each has an id that its tests cite, a status and a basis.

**Status.** *Decided*: settled by the mapping table, the standards, or a rule of
the diagram plan, `docs/roadmap/milestone-1-diagram.md`: the view draws what the
file says (D3), every argument element appears exactly once (D4), and a case
without evidence is drawn with a neutral shape and a code, never guessed.
*Decided in #493*: a choice between readings that both have a basis, made by the
owner on 18 November 2026
([#493](https://github.com/lasrod/assurance-forge/issues/493)). The reasons and
the readings not chosen are kept below.

Four principles run through the rules:

1. **A Claim's shape comes from what it declares, never from how it is
   reached.** GSN's element types are kinds of statement. Whether a Goal may be
   reached by `InContextOf` is a well-formedness question, which the problem
   list answers. A view that retyped an element by its position would repair the
   argument while drawing it.
2. **An `ArtifactReference` declares nothing**, so how it is reached is all
   there is to go on.
3. **What these rules do not name is drawn neutral, with a code.** The core
   sends the code and its arguments; the frontend words it.
4. **The view reads; it never changes the document.**

The view covers the elements of every `ArgumentPackage` in the document, at any
depth, in one diagram. A package is a container, not a node: a nested package
(a GSN Module) is drawn as its elements until modules are a step of their own.
Elements of artifact and terminology packages are not argument elements and are
not drawn; an `ArtifactReference` points at them.

**Reached.** Where a rule says an element is *reached* by a relationship, only
relationships that the view draws as SupportedBy or InContextOf count (E1 to
E4, with E6's code or without). A relationship drawn neutral, or not drawn,
reaches nothing, so an `AssertedArtifactSupport` from a piece of evidence does
not make it less of a Solution. A challenge (E5) reaches nothing either, with one
exception: the source of a counter `AssertedEvidence` the view draws is
counter-evidence, a Solution (R9). The target of a challenge is not reached by
it, so a challenged Solution stays a Solution.

**Order.** For a node: R14, R15 and R16 first, since what is not drawn is not
drawn whatever else it says; then R12, since a citation is read as an away
element (R19 to R23) or drawn neutral, once every other node is read; then R1,
a recorded type; then R27 and R28, a module or contract reference, read before
R9 and R10; then R2 to R11, by the element's class and declaration. R13 adds
its code to whatever kind those give. For a relationship: R15 and E10 first;
then E5, since a challenge is drawn as a challenge even when it is also cited or
defeated; then E9; then E1 to E4. A defeated relationship is drawn as those
give it, with the cross (E5a). Every code whose condition holds is
sent, whichever rule decided how the edge is drawn: a cited challenge declared
`assumed` carries AF-VIEW-004 and 008. An element that is not drawn (R14, R15, R16,
E10) carries only its own code.

### Nodes

| Rule | SACM | Drawn as | Status | Basis |
|---|---|---|---|---|
| R1 | A recorded GSN type: `sacm.import.extensionType` (Goal, Strategy, Solution, Context, Assumption or Justification, in any GSN namespace above); `assuranceForge.gsn.role` = `Justification`; or `sacm.import.assertionDeclaration` = `justification`. **Extended (GF-1):** the GSN class an element was read as, declared a subclass of its SACM class (`SacmElement::subclass()`, a GSN Metamodel file's `xsi:type="gsn_:Goal"` and the rest, in any GSN namespace above) | The recorded type, when it agrees with the element (below). A declared GSN class agrees when it is a subclass of the element's own class (Goal, Assumption, Justification of `Claim`; Strategy of `ArgumentReasoning`; Solution of `ArtifactReference`) whatever its declaration says, which v2.2 pins to `asserted`; a tag that names another type makes it unusable. A declared Away class or module reference records no type: the rule for its own class draws it (R19, R25, R27), with no code. Otherwise R2 to R11 decide, with code AF-VIEW-001; but a `Claim` declared an Away class that is no citation is drawn neutral with AF-VIEW-001, since its declaration, pinned to `asserted`, cannot say which (GF-1, 10 December 2026) | Decided; extended to a declared GSN subclass, [decided 2026-12-05](#gsn-metamodel-files-read-only-first-imported-later-decided-2026-12-05), built 9 December 2026 (GF-1) | "Recording the original GSN type" above; the C++ role tag and the legacy literal it normalized (`src/sacm_adapter/gsn_role_tag.h`, `case_projection.cpp`). An explicit declaration beats the type there too. No sample carries any of these tags, so R1 needs fixtures of its own |
| R2 | `Claim`, declared `asserted` | Goal | Decided | Mapping table |
| R3 | `Claim`, declared `needsSupport` | Goal with the undeveloped decorator | Decided | "`undeveloped` occupies the declaration" above |
| R4 | `Claim`, declared `assumed` | Assumption | Decided | Mapping table |
| R5 | `Claim`, declared `axiomatic`, however it is reached | Justification | Decided in #493 | [R5](#r5-an-axiomatic-claim-is-a-justification) below |
| R6 | `Claim`, declared `asserted`, reached only by `AssertedContext` | Goal, by R2, with its `InContextOf` edge | Decided in #493 | [R6](#r6-a-goal-reached-as-context-stays-a-goal) below |
| R7 | `Claim`, declared `defeated` or `asCited`, that is not a citation | **Defeated:** drawn as the declaration DF2's tag `assuranceForge.gsn.declaration` records it replaced would draw it (R2 to R5: `asserted` a Goal, `needsSupport` an undeveloped Goal, `assumed` an Assumption, `axiomatic` a Justification), with the defeated cross over it. Without that tag, as a Goal, an Assumption or a Justification R1 records, with the cross. With neither: neutral, with the cross, code AF-VIEW-002 (defeated, kind unknown). A tag whose values name no declaration, or disagree, is not read. **`asCited`:** neutral, code AF-VIEW-002 | Decided; a citation declared `asCited` read by R19 since M1 of the modular plan (4 December 2026); replaced for `defeated` (DF3), [decided 2026-12-05](#defeat-defeated-and-a-tag-for-what-it-replaced-decided-2026-12-05), and built 9 December 2026 (G5 of the [challenges plan](../roadmap/milestone-2-challenges.md)) | GSN v3 §1:6.2.4, Table 1:6-1: the defeated decorator is a cross over the element, which keeps its kind. The declaration slot that tells Goal, Assumption and Justification apart says `defeated`, so the kind is read from what it held before (DF2) or from the file's own record of the type, and is not guessed. `crates/af-gsn/tests/defeat.rs`, on `testdata/sacm/defeat.sacm.xmi`. A citation is read by R12 first, and an `asCited` one takes its kind from what it cites (R19, MX3), its defeat too (DF7) |
| R8 | `ArgumentReasoning`, wherever it is: an inference's `reasoning`, the target of an `AssertedContext`, the source or target of an inference, or reached by nothing | Strategy | Decided | Mapping table; "Strategy is a node in GSN" above. A Strategy at an inference's end is drawn there, as the file says (D3), and well-formedness reports it |
| R9 | `ArtifactReference` reached only as the source of `AssertedEvidence`, for or against (a counter `AssertedEvidence` the view draws, E5) | Solution | Decided; counter-evidence on 27 November 2026 | Mapping table. SACM 2.3 §11.15 allows only an `ArtifactReference` as that source. Counter-evidence: [R9: counter-evidence is a Solution](#r9-counter-evidence-is-a-solution) below |
| R10 | `ArtifactReference` reached only as the source of `AssertedContext` | Context | Decided | v2.2 §2.1; "Context — undecidable by design" above |
| R11 | `ArtifactReference` reached as both, as neither, or in any other way | Neutral, code AF-VIEW-003 | Decided in #493 | [R11](#r11-an-artifactreference-that-is-not-plainly-evidence-or-context) below |
| R12 | Any node element with `isCitation` set | An away element by R19 to R23 and R25, or neutral with the code they give. Its own name, description and tags are kept, and not drawn; W95 clears its own identifier, name and statement when asked | Decided; away elements read since M1 of the modular plan (4 December 2026), replacing "neutral, AF-VIEW-004" | [Away elements](#away-elements-r12-r19-to-r23) below; modular plan MX2 |
| R13 | Any element with `isAbstract` set, node or relationship | A node: its kind by the other rules, with the uninstantiated decorator, a hollow triangle at the bottom centre; overlaid on the undeveloped diamond when R3 marks it too, the two drawn about one centre, the triangle the diamond's upper half. A node drawn neutral carries the mark too, as the file says, and sends the code its neutral shape sends; the editor does not change it there (W54). A relationship: its kind by the other rules, with code AF-VIEW-005, as GSN draws no mark on a line and SACM's dashed abstract line (Annex C, Figure C20) is not drawn | Decided; the node drawn on 3 December 2026 (pattern plan, G1, PT8) | Attribute table above, `uninstantiated` ↔ `isAbstract`. GSN v3 Table 1:3-2 (page 28): the decorator "can be applied to any GSN element type, and should be applied to the bottom centre of the element"; "decorators can be overlaid" with the undeveloped one, which the table draws as a diamond bisected by the triangle's base. A line leaving or entering the bottom centre starts or ends at the mark's lower edge, so it meets the mark rather than crossing it |
| R14 | `ArgumentGroup`, and any kind of the Argumentation package that no other rule names | Not drawn, code AF-VIEW-006. A group's members are references, not contents, and are drawn by their own rules | Decided | Groups are not core GSN. A kind a later SACM or libSACM adds is kept in view by its code until a rule names it |
| R15 | `ArgumentPackageInterface` and the elements it contains at any depth; and the argument elements inside an `AssuranceCasePackageInterface` or `AssuranceCasePackageBinding`, an `ArgumentPackageBinding`'s there included | Not drawn as nodes, code AF-VIEW-006 for each, but for a citation in an `ArgumentPackageInterface` that R26 reads as publishing a node the view draws, and an interface one of whose citations does: those are drawn as that node's public decorator (R26) and raise no code. An interface or a citation that publishes nothing, or publishes an element the view draws no node for, keeps its code, as does an interface held in an assurance case package's interface or binding, and what it holds. An `ArgumentPackageBinding` anywhere else is a contract module (R30) | Decided; replaced for bindings by R30 (CA5), [decided 2026-12-05](#a-contract-module-holds-citations-and-relationships-decided-2026-12-05), built 6 December 2026 (contracts plan K1). A binding held in an assurance case package's interface or binding kept out: proposed with K1, not decided. No code for an interface and a citation publishing a node: decided by the user on 15 December 2026, built 16 December 2026 (#1327) | An interface's elements stand for elements of another package, so drawing them as nodes would draw those twice. A citation in an interface is still read through by an away element that cites it (R20). Since modules are built, what an interface publishes is drawn, as the public decorator (R26), and the Case Explorer shows an interface's elements in its module (#1309): "a kind the diagram does not draw" was no longer true of them (#1327) |
| R16 | A `Claim` tagged `assuranceForge.gsn.placeholder` = `subGoal` that says nothing more: no other child, no name content, no description, declared `asserted` or not at all, not cited, not abstract, no `metaClaim`; whose one referrer is an `AssertedInference`, asserted and not a counter, cited or abstract, holding it as its only source, with a target, and with a drawn `ArgumentReasoning` as its `reasoning` | Not drawn, code AF-VIEW-014. The inference draws its target's line to the Strategy (E1) and nothing below it. A placeholder that says anything more is drawn as R2 says | Decided on 25 November 2026 | W2: the place a Strategy holds for its first Goal. Drawing anything that says more keeps every statement of the file in view |
| R17 | A `Claim` tagged `assuranceForge.gsn.acp` = `description`, which W34 writes, declared asserted or not at all, and named only by `metaClaim` references, each of a relationship of its own argument package that E11 draws an ACP for (one that draws no edge draws none, and the Claim is then drawn as R2 says); not cited, not abstract, with no `metaClaim` of its own | Not drawn, code AF-VIEW-015: the ACP shows it, and its text is its description. Anything else that names it, a support or context line among them, makes it a Goal of the argument, drawn as R2 says | Decided (27 November 2026, ACP plan A3; the tag from a review, so that a confidence goal that loses its support is not taken for a description) | GSN v3 §1:5.2.3: the argument behind an ACP "could be located in a paragraph of accompanying text, a goal in the local argument, or a goal in a separate module": the text is the first, a Claim that is supported the second, a Claim of another package the third |
| R18 | Any argument element with a `TaggedValue` `assuranceForge.gsn.multiplicity` | Its kind by the other rules. When the value is `many` or `optional` (the same value however often the key is given) and exactly one line drawn as `SupportedBy` or `InContextOf` reaches it, that line carries a ball (E13): solid for `many`, hollow for `optional`. A solid ball's label is the text, in the language shown (T3), of the one `ImplementationConstraint` of the element that a `TaggedValue` `assuranceForge.gsn.multiplicity.label` of the element names by its id; with no such tag the ball has no label. Not drawn, the file kept as it is: a value other than `many` or `optional`, or an element no such line reaches, code AF-VIEW-016; an element several such lines reach, code AF-VIEW-017, as the tag cannot say which line it decorates; a label tag where no solid ball is drawn (no multiplicity tag, or a hollow ball, which takes no label), or naming no one constraint of the element, or one with no text to show, code AF-VIEW-018, with the ball drawn without it. An element the view places as something else, a placeholder (R16) or an assurance claim point's description (R17), has its code already and gets none of these. A constraint no label tag names is the element's own rule and is not drawn, as no constraint is. A ball on an element that is not abstract is drawn as the file says | Decided (3 December 2026, pattern plan PT2 to PT5, PT11; the label tag's place from G2, [below](#multiplicity-and-optionality-r18-e13)) | GSN v3 §1:3.2.2: multiplicity and optionality are "decorators on all existing GSN relation types"; Table 1:3-1: a solid ball is "multiple instantiations", with an optional label giving the cardinality, and with none "any value from one upwards"; a hollow ball is "optional" and takes no label. SACM 2.3 has no feature for either; §8.8: an `ImplementationConstraint` is what "must be satisfied whenever a referencing ModelElement is to be converted from isAbstract = true to isAbstract = false", which a cardinality is. Never guessed: a constraint another tool wrote may say anything, so only a tag names the label (PT11) |
| R19 | A `Claim` with `isCitation` whose `citedElement` names, directly or through interface citations (R20), a `Claim` the view draws as a Goal, an Assumption or a Justification, in another argument package than its own, that is not a counter goal (the source of a challenge, E5); declared as R23 allows | An **away goal, assumption or justification**: the kind the cited element is drawn as, with its identifier (T1), name (T2), statement (T3) and undeveloped mark (R3), read at every revision and in the language shown; its own uninstantiated mark (R13). The module compartment names the module (MX5 below): the package that holds the cited element, or the interface the citation goes through. Its lines are drawn as the file says, a line from it too | Decided by the user on 3 December 2026 (modular plan MX2 to MX4, MX7, MX14); the undeveloped mark decided with M1's drawings, 4 December 2026 | GSN v3 Table 1:4-1: an away element "repeats" one of another module, its identifier "the {element identifier} of the referenced element", its statement "an exact repetition of the text of the referenced element". SACM 2.3 §8.2 `isCitation`/`citedElement`; §11.8 `asCited`: the declaration "should be transitively derived from the value of the AssertionDeclaration of the cited Assertion". [Away elements](#away-elements-r12-r19-to-r23) below |
| R20 | A citation whose `citedElement` names a citation held in an `ArgumentPackageInterface` | Read through to what that citation cites, through further interface citations, each once, to an element that is not a citation: R19 reads the away element by it. The module named is the first interface, the one the citation names. Every interface gone through must `implements` an argument package that holds the element, at any depth (its own module, or one it contains, §1:4.6.5); otherwise R22. **One meaning, two forms** (through at most 100 interfaces, R22): an away element citing an interface's citation and one citing the element itself mean the same. Both repeat the element read through to, and they differ only in the module the compartment names (MX5): the interface in the one, the argument package that holds the element in the other. A file's form is kept as it is; the editor writes the second in a module (W60) and the first in a contract module (W72); a comparison by meaning, such as the rebuild's (RB4 of [the rebuild plan](../roadmap/rebuild-testing.md)), reads the two alike | Decided by the user on 3 December 2026 (MX9); the two forms one meaning, decided by the maintainer on 17 December 2026 (#1328, RB5) | GSN v3 §2:9.6.7: "the module identifier cited in the away goal should be" that of the interface that is visible. SACM 2.3 §11.6: an interface "refers to ArgumentationElements using isCitation=True that reside within the same ArgumentPackage", and "cites only a subset of those claims that are intended to be mapped / used … by other ArgumentPackages" |
| R21 | A citation whose `citedElement`, or the `citedElement` of an interface citation it goes through, is an `href` into another file | An `href` from a citation of this file into a linked file read (module files plan SF1 b, SF2) is read through, once: the element its fragment names in that file, and the interface citations it goes through there, are read as R19, R20, R22, R23 and R25 read them in this file, against that file's own view and in the language shown; the module drawn is that file's (MX5, as that file names it), and nothing opens from it, the file not being shown. Otherwise neutral: a file not read in this opening, or a reference not relative to the case's folder, code AF-VIEW-020; a file tried and not read, AF-VIEW-026; an id the file read does not hold, AF-VIEW-027; an `href` from an interface citation of this file, or out of the linked file, AF-VIEW-020. The `href` is kept and written as read | Decided by the user on 3 December 2026 (MX10); replaced for a linked file (SF3), [decided 2026-12-05](#citations-into-another-file-decided-2026-12-05), built on 9 December 2026 (the plan's SF-2) | "One case is one SACM file" (Phase 0); libSACM resolves no `href` (ADR 0040) |
| R22 | A citation R19, R20, R21 and R23 do not read: it names nothing, or no element; names an element the view does not draw (R14 to R17), a relationship, a group, or a citation not held in an interface (an ordinary away element, a signpost); a chain of interface citations that returns, goes through more than 100 interfaces (FL2 of the threat model), or goes through an interface that implements no package holding the element; an element of its own argument package; a counter goal, a Strategy, a Solution, a Context or a node drawn neutral, cited by a `Claim`; counter evidence, a Goal, an Assumption, a Justification, a Strategy or a node drawn neutral, cited by an `ArtifactReference`; any citing element but a `Claim` or an `ArtifactReference` | Neutral. An element of its own argument package, code AF-VIEW-004; anything else, code AF-VIEW-019 | Decided by the user on 3 December 2026 (MX7, MX9; "The codes"); an `ArtifactReference` citing a Solution or a Context of another package read by R25 since M4 (5 December 2026), where it was AF-VIEW-004 | GSN v3 Table 1:4-1: an away element repeats an element "presented in another argument module". MX7: a counter goal challenges; repeated as support it would argue for what it argues against; counter evidence alike. The C++ application refused a citation of a citation (`DoesNotOfferACitationOfACitation`) |
| R23 | A citation R19 would read whose declaration is neither `asCited` nor the cited element's kind: `asserted` (or none) for a Goal, `assumed` for an Assumption, `axiomatic` for a Justification | Neutral, code AF-VIEW-021. A type R1 records on the away `Claim` is checked against its own declaration, as R1 checks any: one that agrees draws nothing more, one that does not sends AF-VIEW-001, and the away element is read by R19 either way | Decided by the user on 3 December 2026 (MX3) | SACM 2.3 §11.8 `asCited`, which ACEditor writes. The C++ application wrote the cited element's declaration: none for a goal, `assumed`, and `axiomatic` with `assuranceForge.gsn.role` = `Justification` (MX3 b), which reads as an away element with no code |
| R24 | A file whose top-level elements are all `AssuranceCasePackage`s with `isAbstract` = true, at least one | A pattern file: opened in the pattern editor (W65), the window saying so with the pattern's identifier and version. It is read again at every revision (the history's `pattern`), so a recovery copy restored, an undo or a redo that changes the root packages is followed. Its name is the first root's `name`; its identifier and version are the `TaggedValue`s `assuranceForge.pattern.identifier` and `assuranceForge.pattern.version` of the first root that has each, without the space around them, an empty one being none. A file with a concrete root, an `ArgumentPackage` or another element at the top, or no root is a case, as is one whose abstract package is not at the top (a pattern package, T4 of the pattern templates plan). Nothing is drawn differently: the argument is read by the other rules, and AF-GSN-011 is not raised in it. No code: a file that is not a pattern is a case | Decided (pattern templates plan TP2, TP3, TP19, 4 December 2026); built 5 December 2026 (T1) | SACM 2.3 §8.2: `isAbstract` indicates "whether an element is part of a pattern or template", on any `ModelElement`, packages included; §9.2 makes the `AssuranceCasePackage` the exchanged unit. GSN v3 §1:3.4.1 asks a catalogue for "a unique {pattern identifier}", for which SACM has no attribute (TP3). `pattern-file.sacm.xmi` reads strictly with no diagnostic |
| R25 | An `ArtifactReference` with `isCitation` whose `citedElement` names, directly or through interface citations (R20), an `ArtifactReference` the view draws as a Solution or a Context, in another argument package than its own, that is not counter evidence (the source of a challenge, E5) | An **away solution or context**: the kind the cited element is drawn as, however the away reference is itself reached, with the cited element's identifier (T1), name (T2) and statement (T3), read at every revision and in the language shown; its own uninstantiated mark (R13). No declaration is read: an `ArtifactReference` has none, so R23 does not apply. The module compartment names the module as R19's does (MX5). Its lines are drawn as the file says, as R19's are. A type R1 records on it is checked against its own class, as R1 checks any: one that agrees draws nothing more, one that does not sends AF-VIEW-001, and it is read by R25 either way. An `ArtifactReference` citing anything else is R22's | Decided by the user on 3 December 2026 (modular plan MX2, MX7, MX14); built 5 December 2026 (M4) | GSN v3 Table 1:4-1: an away solution "repeats a reference to evidence items", an away context "a reference to context", each with the referenced element's identifier and "an exact repetition" of its text; Table 1:4-2 joins them as goal-to-away_solution (SupportedBy) and goal-to-away_context, strategy-to-away_context (InContextOf). SACM 2.3 §8.2 `isCitation`/`citedElement`; §11.7 and §11.9: an `ArtifactReference` is an `ArgumentAsset`, not an `Assertion`, so it has no `assertionDeclaration`. The GSN ecore's `AwaySolution` is an `ArtifactReference`; its `AwayContext` is contested (the AwayContext note above), which this SACM reading does not meet (MX7). [Away elements](#away-elements-r12-r19-to-r23) below |
| R26 | A node of an `ArgumentPackage` that a citation held in an `ArgumentPackageInterface` cites, directly or through further interface citations, each once (as R20 reads through them), every interface gone through implementing an argument package that holds the node, at any depth (§1:4.6.5) | The **public decorator**: a miniature module symbol, unshaded, at the top right of the node. Inside the shape on a Goal and a Context (a rectangle and a rectangle with rounded corners), with the text moved down to clear it; just outside, up and right of the outline's top right, on the shapes whose top right has no room inside: the ellipse of an Assumption or Justification and the circle of a Solution. Any node so cited is public, an away element included (§1:4.6.3 item 6 lists dependencies in an interface). The interface's own citations are not drawn as nodes (R15): drawn as this decorator, they and the interface raise no code (#1327). A citation in an interface that names nothing, goes into another file, returns or implements no package holding what it names publishes nothing, and keeps R15's code, AF-VIEW-006, as before | Decided by the user on 3 December 2026 (modular plan MX16); built 5 December 2026 (M7) | GSN v3 Table 1:4-1: the public decorator is "a miniature module symbol superimposed on a goal, solution, context, assumption or justification symbol at the top right", "preferred location … within the element shape. Where this is not practical … positioning not important as long as association clear"; its meaning: "the element is publicly visible in one or more interfaces of the module and can be referenced as an away element"; §2:9.6.2: "all elements that appear in an interface of the module are public and should be rendered with the public decorator in all views". SACM 2.3 §11.6: an interface "refers to ArgumentationElements using isCitation=True that reside within the same ArgumentPackage" and `implements` its package; the §11.5 example has "an 'asCited' Claim" in an interface. `modular-public.sacm.xmi` and `modular.sacm.xmi` read strictly with no diagnostic |
| R27 | An `ArtifactReference`, not a citation (R12 first) and with no recorded type R1 uses, whose `referencedArtifactElement` names exactly one element, by id with no `href`, and that element is an `ArgumentPackage`; reached only as the source of `AssertedEvidence` (support) or of `AssertedContext` (context), either or both, or as a target, or by nothing | A **module reference**: a rectangle with a smaller rectangle adjoining it at the top left (Table 1:4-1), its identifier the module identifier of the package it names (MX5), read at every revision, with its own name (T2) and its own statement (T3), the module description (§2:5.2.6: "the module element should carry a description of the nature of the argument contained within the argument module"); its own identifier tag is kept and not drawn. Its lines are drawn as the file says, a line from it too (AF-GSN-017 reports one). Reached as the source of any other relationship, or as counter evidence (E5), it is read by R9 to R11 as before; an `ArtifactReference` naming two elements, an interface, or anything other than a package or a binding is too | Decided by the user on 3 December 2026 (modular plan MX17 a); built 6 December 2026 (M8) | Mapping table [M], "Modules are modelled as Artifacts"; SACM 2.3 §11.1: "It is also possible within a package to cite elements contained within other argument packages (through ArtifactReference)", and §11.3 makes an `ArgumentPackage` an `ArtifactElement`. GSN v3 Table 1:4-1: a module reference "presents a reference to a module containing an argument … points to the totality of the argument contained in the referenced argument module, rather than just to an individual claim. A module reference may be used in support and/or as context for an argument"; Table 1:4-2: goal-to-module_reference under SupportedBy, goal-to-module_reference and strategy-to-module_reference under InContextOf; §1:4.3.7. No sample held one before `modular-references.sacm.xmi`, so no file draws differently. [Module and contract references](#module-and-contract-references-r27-r28) below |
| R28 | As R27, the one element named an `ArgumentPackageBinding` | A **contract reference**: a rectangle with two smaller rectangles of equal size adjoining it at the top left and the bottom right (Table 1:4-1), its identifier the binding's name, or its id when it has none or a module or another contract has that name or id, with its own name and statement. A click on either tab or its identifier, or Element Properties' Open contract module, opens the contract module it names (R30). Code AF-VIEW-022 when that binding is one R15 keeps out (held in an interface or an assurance case package's binding), which does not open; drawn all the same | Decided by the user on 3 December 2026 (MX17 a: "A contract reference names a binding the view does not draw yet (R15): drawn, and opening it waits for contract modules"); built 6 December 2026 (M8); opening, built 6 December 2026 (contracts plan K1, CA8: "A contract reference (M8) opens it") | Mapping table [M]; GSN v3 Table 1:4-1: a contract reference "presents a reference to a contract module … points to the totality of the relationship contained in the referenced contract module"; Table 1:4-2: goal-to-contract_reference under SupportedBy only; the contracts plan's CA1 (a contract module is an `ArgumentPackageBinding`) |
| R29 | A `Claim` drawn as a Goal by R2 or R3, not a citation (R12 first) and not a counter goal (the source of a challenge, E5), declared `needsSupport`, with one or more `TaggedValue`s `assuranceForge.gsn.supportedByContract`, every value `true` | A Goal with the **to-be-supported-by-contract decorator** in place of the undeveloped diamond: a miniature contract module symbol, a rectangle with two equal tabs adjoining it at its top left, above, and its bottom right, below (Table 1:4-1's contract symbol), unshaded, attached centrally immediately below the goal; its lines leave from the bottom of the symbol, as from the diamond. With R13's mark, Table 1:4-1's combined decorator: the uninstantiated triangle drawn over the symbol about the centre the diamond would have. An away goal citing such a goal shows its mark (R19), as it shows the undeveloped one (MX4). A tag on anything else, an element not drawn as a Goal declared `needsSupport`, a counter goal (W70 never marks one, AF-EDIT-078) or a value that is not `true`, is kept as the file has it and not drawn, code AF-VIEW-023: the element is drawn by the other rules, a `needsSupport` Goal undeveloped by R3 | Decided by the user on 3 December 2026 (modular plan MX18 a); built 6 December 2026 (M9). The key and its value, proposed in MX18, are now the attribute table's | GSN v3 Table 1:4-1 (page 35): the decorator "denotes that support for the claim presented by the attached goal is intended to be provided from an argument in another module linked by an as-yet-undisclosed contract"; it "can only be applied to goal elements", "can be used in conjunction with the 'to be instantiated' decorator", "is mutually exclusive with the 'to be developed' annotation" and "cannot be used within a contract module"; it is drawn "attached centrally immediately below the goal". Attribute table: `needsSupport` + TaggedValue. `modular-contract.sacm.xmi` reads strictly with no diagnostic, `modular-contract-checks.sacm.xmi` with AF-VIEW-023 three times. [To be supported by contract](#to-be-supported-by-contract-r29-w70) below |
| R30 | An `ArgumentPackageBinding` R15 does not keep out: one not held, at any depth, in an `ArgumentPackageInterface`, an `AssuranceCasePackageInterface` or an `AssuranceCasePackageBinding` | A **contract module**: a module of its own, its diagram opened from its Case Explorer row ("Contract module") and from a contract reference naming it (R28). Its elements are read by the ordinary rules in that module: its citations are away elements (R19 to R23, R25), read through the participants' interfaces (R20, MX9), with the lines from them drawn as the file says (Table 1:4-2; AF-GSN-014 leaves them out); its relationships are SupportedBy and InContextOf; an element of its own that is no citation is drawn by R2 to R11, libSACM's SACM-PKG-001 kept in the problem list (CA4). In the whole case its elements are nodes like any package's. It is made, given its away elements, renamed and removed by W71 to W74 (K2). Its module identifier is its contract identifier (R28): the away elements citing into it, its ACPs' labels and the agent name it so. What it may not hold is reported by AF-GSN-021 to 024; support through it that goes round, and a goal its top away goal cites that is supported in its own module, by AF-GSN-025 and 026 (K4) | Decided by the user on 5 December 2026 (contracts plan CA1, CA5, accepted as a set); built 6 December 2026 (K1; made and edited, K2). The number, the Case Explorer's "Contract module", and the contract identifier as its module identifier, proposed with K1 | Mapping table [M], ContractModule; GSN v3 §1:4.7.2: "a special type of module that controls the relationship between argument module interfaces using arguments"; §1:4.3.5 and §2:9.4: drawn in the argument-view notation; SACM 2.3 §11.5. `contract.sacm.xmi` reads strictly with no diagnostic and writes back unchanged. [Contract modules](#contract-modules-r30-r31) below |
| R31 | An away goal (R19) in a contract module (R30) citing a goal R29 marks | Drawn without the to-be-supported-by-contract decorator, which R19 would repeat: the contract module is where that support is given. The undeveloped mark is still repeated (R19, MX4) | Proposed with K1 (6 December 2026), not decided | GSN v3 Table 1:4-1, page 35: the decorator "cannot be used within a contract module"; Figure 2:9-1 draws the top away goal of a contract module with no decorator. Repeated, it would make every such contract module AF-GSN-022 |
| R32 | An `ArgumentPackage` holding an `ArgumentPackage`, its content counted as libSACM's SACM-PKG-001 counts it: any child but a contained interface or binding (D-PKG-HOMOG) | A **module of modules**. With nothing else it holds no argument: its Case Explorer row is "Modules" and opens no argument view but its architecture view (the contracts plan's CA9, built with K3), as a module reference naming it (R27) does; the SVG export of every module and the interactive page (X4) carry that view; the away dialog does not list it, while a citation through its interface (§1:4.6.5) and a module reference naming it are read as any. Holding elements of its own as well (a **mixed** package), it is drawn as it is: its row is "Argument and modules" and opens its argument, every module it holds opens its own, and libSACM's SACM-PKG-001 is in the problem list. What a module of modules holds is read by the ordinary rules, at any depth: interfaces (R15, R20, R26), module references (R27, AF-EDIT-076), contract participants and holders (R30, W71) | Decided by the user on 5 December 2026 (modular plan MX21 a); built 6 December 2026 (M10). The number, the row's words and the away dialog leaving it out are the builder's choice, proposed with M10; the status in place of a view and a module reference naming it not opening were until K3 | GSN v3 §1:4.1.3: "A module may contain one or more arguments and may contain other modules"; §2:9.2.2 and footnote 5 of §2:9.5.1 for the two views; SACM 2.3 §11.4: "If an ArgumentPackage has nested ArgumentPackages, then it is only allowed to contain ArgumentPackages" (libSACM SACM23-VAL-012). `nested-modules.sacm.xmi` reads strictly with no diagnostic and writes back unchanged; `nested-modules-mixed.sacm.xmi` has SACM-PKG-001. [A module holding modules](#a-module-holding-modules-decided-2026-12-05) above |
| R33 | In a pattern file (R24), the root `AssuranceCasePackage`'s `name` and `description`, and its `TaggedValue`s whose key is `assuranceForge.pattern.<topic>` for `alias`, `motivation`, `participants`, `collaboration`, `applicability`, `consequences`, `implementation`, `examples`, `knownUses` and `relatedPatterns`; and an element's `TaggedValue` `assuranceForge.pattern.participant` | The pattern's **description** (GSN v3 §1:3.4): its name (§1:3.4.2), its intent (§1:3.4.3) from the `description`, and each other topic from its tag, read from the first root that has text for it that reads as something. A topic held in several languages reads in the interface language as a statement does (R7, W17): the value in that language, else the first. The name, the identifier and the version are one text each (R24). An element's participant tag is its own text in the participants (§1:3.4.6), read in the same way; shown in Pattern Properties and Element Properties, and in an agent's `case_overview` (`pattern.description`). In a case the tags are read as a file holds them, and a participant text is shown, not edited (W78). A topic with no text reads as none. No code: a tag with another key under `assuranceForge.pattern.` is kept as the file has it | Decided (pattern templates plan TP4, 4 December 2026); built 7 December 2026 (T2) | GSN v3 §1:3.4.1: "the format and presentation of the definition is not prescribed by this standard", so the keys are ours. SACM 2.3 §8.6: `name` is one `LangString`; §8.9: a `description` is a `MultiLangString`; §8.10: a `TaggedValue`'s `key` and `value` are `LangString`s or a `MultiLangString`. A `Note` (§8.11) is "untyped" and could not be told from a comment (TP4). `pattern-file.sacm.xmi` holds an intent and an applicability in English and Japanese and G2's participant text, and reads strictly with no diagnostic |
| R34 | In a pattern file (R24), the tokens of each node's texts, and each `Term` whose `isAbstract` is true and whose `value` is one token, held in any `TerminologyPackage` of the file | The pattern's **parameters** (TP5, TP6). A token is `{`, then one character or more that are not a bracket or a line break and not all space, then `}`, matched as written, braces and all (`af_terms::tokens`). A node's tokens are read from its name, every value of its `description` in every language, and the label of the ball on a line into it (R18), for every node the view draws but an away element (R19) and a module or contract reference, whose texts are another module's, and for every claim an ACP shows as its description (R17), whose text is drawn and edited as a node's is; and a line's from every value of its relationship's descriptions (W109, #1770). A token is **declared** by the first such term written as it: its definition is the term's (W41, read in the interface language as T3 reads it). Listed in Pattern Properties in the order the diagram first uses each token, each with the nodes and lines that use it, then each parameter no text uses; marked as a parameter in the Glossary tab; an agent's `element` carries a node's tokens with the term and definition of each, and `case_overview` the pattern's parameters. In a case nothing is a parameter: a token there is plain text. What is missing or left over is reported by AF-GSN-027 to 029 ([A pattern's parameters](#a-patterns-parameters)); a description takes no uninstantiated mark (W54 marks a node), so AF-GSN-029 is not raised on one. The pattern's top (AF-GSN-030) is read in its main module, the one its first node is held in, which Use pattern… builds from (TP10): another module, such as an ACP's confidence argument (W34), has a top of its own, and so has a confidence argument in the main module (A9, #962): a Claim an ACP names is no top of the pattern's, and a module that holds confidence arguments alone is not the main one | Decided (pattern templates plan TP5, TP6, 4 December 2026); built 7 December 2026 (T3). Reading every language, the order of the list, the descriptions read, and the main module as the first node's, are the builder's choice, proposed with T3; which module of a modular pattern is its main one waits on the plan's away elements in a pattern (after the modular plan's M1 to M4) | GSN v3 Table 1:3-2: in an uninstantiated element "the token to be instantiated is contained within curly brackets"; SACM 2.3 §10.11: abstract terms "can be considered placeholders for concrete terms"; §10.9 `value:String[1]`. Angle brackets (Figure 2:8-1, informative) are not a token (TP6). `pattern-file.sacm.xmi` declares `{command}`, with a definition in English and Japanese, used by G2, C2, G3, G4 and Sn1, and reads strictly with no diagnostic |
| R35 | In a case (not a pattern file, R24), an `AssuranceCasePackage` whose `isAbstract` is true held below the top, the outermost such one among it and its containers | A **pattern package**: the copy of a pattern that Use pattern… made (W80), read only. What it holds is the pattern's: the case's diagram, architecture view, Argument Navigator, problem list checks and numbering count none of it (AF-GSN-009, AF-GSN-011, W10, W15; TP13), nor do a case's module identifiers (MX5) and the names its modules and contract modules may take (`AF-EDIT-059`), a module of the copy identified among the copy's alone (issue #889), its terms are a scope of their own (AF-TERM-002, L3, L5; TP5), none cited as a term context in the case (W44, `AF-EDIT-103`), and the GSN checks run on it alone, AF-GSN-011 aside (TP8), a problem found there offering no repair, a register's as a GSN rule's; the parameter checks (AF-GSN-027 to 032) are its pattern file's, not run again. The Case Explorer lists it under Patterns with its version, it and the packages in it read only (`AF-EDIT-103`) and no module of the case: its own row opens the pattern's diagram (`view::pattern_view`), on which nothing is added, removed or moved, and no export of every module takes it; its own row removes it whole, while no instance names it but a Goal standing for its top, which it unlinks (W82). An element of the case naming one of its elements by `abstractForm` is an instance of it (W81, R36) | Decided (pattern templates plan TP13, TP14, 4 December 2026); built 7 December 2026 (T4, its core), the Case Explorer's rows 8 December 2026. Which packages are its own, the outermost abstract one, is the builder's reading of TP14, proposed with T4 | SACM 2.3 §8.2: `isAbstract` indicates "whether an element is part of a pattern or template", on any element, packages included; §9.2: a package "may contain one or more sub-packages". GSN v3 §1:3.5.4: "uninstantiated identifiers in a template only need to be unique within the template". `crates/af-terms/src/scope.rs`, `crates/af-gsn/tests/use_pattern.rs`, `crates/af-problems/tests/problems.rs` |
| R36 | In a case, an element whose `isAbstract` is false and whose `abstractForm` names an element of a pattern package (R35), the element not itself in one | An **instance** of that element (W81): Element Properties names the pattern by its name and version, read from the pattern package as R33 reads a pattern file's (TP3, TP4), and the element by its identifier as the pattern's diagram draws it (T1, else its SACM id), which it shows in that diagram, read only. A token the pattern package's parameters declare (R34), left in a text of an instance the view draws, is AF-GSN-033 ([The copy and its instances](#the-copy-and-its-instances)). An `abstractForm` naming an element of the case's own, or of another file (an `href`, which libSACM keeps unresolved, ADR 0040), makes no instance: it is drawn by the other rules and kept | Decided (pattern templates plan, direction item 2, TP12, TP14, the checks; 4 December 2026); built 8 December 2026 (T5). The identifier shown, the link into the pattern's diagram, and an abstract element naming a form being no instance (SACM-ABS-001 reports it), are the builder's choice, proposed with T5 | SACM 2.3 §8.2: `abstractForm` is "an optional reference to another abstract SACMElement to which this concrete SACMElement conforms". `crates/af-gsn/tests/pattern_instances.rs`; through the contract, `crates/af-api/tests/pattern_instances.rs` |
| R37 | An `ArgumentReasoning` that the other rules draw as a Strategy (R1, E1), not a citation, whose `TaggedValue`s `assuranceForge.gsn.role` all say `Choice` | A **choice**: GSN's solid diamond in the Strategy's place (E14), with no identifier or name drawn. Its label is its statement, in the language shown (T3). A label that is "m of n" or "m out of n", m a whole number from 1 and no more than n where n is one too, says the bound `upperBound` = m (a single number); where the label is in several languages, each value in that form must give the same m, a value in another form, such as a translation, saying nothing. Any other label, a parameter among them, and no label, say no bound: from one to all of the alternatives. The bound tags, `upperBound` and `lowerBound`, must agree with the label: with a bound, exactly one `upperBound` of m and any `lowerBound` m too; with none, neither. Otherwise code AF-VIEW-025, the diamond drawn with its label and the tags kept. A role tag `Choice` on an element the other rules do not draw as a Strategy, or with another role tag beside it, is not drawn as a choice, code AF-VIEW-024: it is drawn by the other rules, the tag kept. A choice under a Strategy, or a Strategy under a choice, is read as the file has it; the editor makes neither (W83). The problem list reports a choice as it reports a Strategy: at an end of a relationship (AF-GSN-007, with no fold offered) and supporting nothing (AF-GSN-008); AF-GSN-009 does not count it, as it shows no identifier | Decided (3 December 2026, pattern plan PT10 b); built 9 December 2026 (G5); Use pattern… builds a choice's alternatives chosen, as W86 says (T9, 9 December 2026). Reading lower = upper = m as the label too, and refusing a role tag that disagrees, are the builder's choice, proposed with G5 | GSN v3 Table 1:3-1, Figure 1:3-1, §2:8.1.5, §2:8.1.7 ([above](#choice--no-sacm-equivalent)); SACM 2.3 §11.13; SACM 2.4 beta 1 §15.1.1, §15.1.3. `crates/af-gsn/tests/choice.rs`, `testdata/sacm/pattern-choice.sacm.xmi` |
| R38 | A node the view draws that is the `Claim` an assurance claim point E11 draws names, or that a `SupportedBy`, `InContextOf` or neutral line runs down to from one, to any depth; and an `ArgumentPackage` holding at least one top goal (a Goal the view draws that no such line reaches, that challenges nothing and that is not an away goal, as W36 reads one), every one of which such a `Claim` is | A **confidence argument**, of each ACP whose `Claim` it is or is under (the view's `confidence`, with the relationship and the Claim of each ACP, in the order of the view's ACPs); and a **confidence module** (`view::confidence_modules`). Derived, nothing stored: every other node is of the risk argument only (a node under both, through a second parent, is part of both), and removing or linking an ACP changes which are at once. Shown in Element Properties ("Confidence argument for ACP1", 「ACP1 の確信論証」), on the Case Explorer's row as its kind ("Confidence argument", 「確信論証」), and in `element` over MCP as `confidence_for`, each ACP as `acps` and `acp_of` give one. An ACP's description (R17) is text, not a node, and is none: `acp_of` already says whose it is. A challenge is not followed: it runs up, to what it challenges (E5). The C++ application's `assuranceForge.argumentPackage.purpose` tag on a package is kept, as any tagged value is, and not read: a package so tagged is a confidence module only when its top goals say so | Decided by the user on 5 December 2026 (ACP plan A11, accepted as a set); built 9 December 2026 (G8). What is under a Claim (down lines, not challenges), the word on the row, a description left out, and `confidence_for` are the builder's choice, **proposed** with G8 | GSN v3 §1:5.1.1: "An Assurance Claim Point (ACP) can be used in GSN to indicate that a confidence argument is associated with an assertion in a risk argument. For each ACP there should exist a corresponding confidence argument"; the standard has no notation that marks an argument as risk or confidence (§1:5.3.1 and §2:10.1.1 send the reader to SCSC-159), and SACM 2.3 has no kind of argument (§11.2). `Assertion.metaClaim` (gap row 5) already says which: another SACM tool reads it with no key of ours. `crates/af-gsn/tests/acps.rs` (`a11_*`), `crates/af-api/tests/core.rs`, `crates/af-api/tests/agent.rs`, `ui/e2e/acps.spec.ts` |
| R39 | An `ArgumentReasoning` drawn as a Strategy, with one or more `TaggedValue`s `assuranceForge.gsn.undeveloped`, every value `true` | A Strategy with the undeveloped decorator, the hollow diamond. A tag on anything else, a Goal among them, whose mark is its declaration (R3), or a value that is not `true`, is kept as the file has it and not drawn, code AF-VIEW-031 | Decided by the maintainer on 24 December 2026 (#1636), replacing "no mark" of 26 November 2026 | GSN v3 Table 1:2-1 (page 18) puts the decorator on goals and strategies; GSN Metamodel v2.2 Figure 2 gives `Strategy` an `undeveloped` of its own. SACM 2.3 §11: an `ArgumentReasoning` is no `Assertion`, so it has no `assertionDeclaration` (gap row 15); §8.12: a `TaggedValue` "can be attached to any element in SACM" as "a simple extension mechanism". SACM 2.4 beta 1 has `needsDevelopment` on every element, which would take its place. `crates/af-gsn/tests/repair.rs` |

A recorded type agrees with the element when: Goal is a `Claim` declared
`asserted` or `needsSupport`; Assumption, `assumed`; Justification, `axiomatic`;
Strategy, an `ArgumentReasoning`; Solution and Context, an `ArtifactReference`.
Any other recorded type in a GSN namespace, including a Context recorded on a
`Claim`, an Away element, a Module or a Choice, and recorded types that disagree
with each other, leave the element to the other rules, with code AF-VIEW-001. A
type outside the GSN namespaces, or a role other than `Justification`, is not a
recorded GSN type and is ignored. Context on a Claim has no pure-SACM declaration (mapping table,
Context [N]), and the C++ importer maps `gsn:Context` to no SACM type
(`libs/sacm/src/io/name_tables.cpp`), so such a tag has no known writer.

### Edges

| Rule | SACM | Drawn as | Status | Basis |
|---|---|---|---|---|
| E1 | `AssertedInference` whose `reasoning` names an `ArgumentReasoning` | SupportedBy from the target to the Strategy, and from the Strategy to each source. Every edge carries the inference's id | Decided | Mapping table, endpoints swapped; "Strategy is a node in GSN" above |
| E2 | `AssertedInference` without `reasoning` | SupportedBy from the target to each source. Several such inferences to one Goal are read together | Decided | Mapping table; [read together](#e2-a-goals-inferences-are-read-together) below |
| E3 | `AssertedEvidence` | SupportedBy from the target to each source | Decided | Mapping table |
| E4 | `AssertedContext` | InContextOf from the target to each source. The target may be a `Claim` or an `ArgumentReasoning`, which is context for a Strategy | Decided | Mapping table. 18 of the samples' 45 `AssertedContext` target an `ArgumentReasoning` |
| E5 | A relationship with `isCounter` set, whatever else it says | A Challenge edge from each source to the target, pointing at what is challenged: the opposite of SupportedBy. The target may be a node, or a relationship the view draws an edge for, in which case the arrow points at that relationship's first edge. Never SupportedBy or InContextOf. Its `reasoning`, if any, is not linked: code AF-VIEW-009 for it | Decided on 21 November 2026 | [E5](#e5-a-counter-relationship-is-a-challenge) below. A challenge points at what it challenges (GSN v3 Dialectic extension; `notation.md`). A counter relationship drawn as support says the opposite of the file: the C++ SVG export once drew counter-evidence as evidence for a claim |
| E5a | A relationship declared `defeated` | The edges E1 to E5 give it, drawn as they draw them, a cited one neutral (E9); a cross across its first edge, where a challenge of it points (E5) and its ACP sits (E11), clear of the ACP's square and of a ball (E13). No code: AF-VIEW-011 is retired. A declaration other than `asserted` that DF1's tag records it replaced carries E6's AF-VIEW-008, as it did before the defeat. A defeated line is drawn as support but supports nothing: the SCCG pre-check EV.1 and AF-GSN-037 (AF-REG-004 before #1329) do not follow it, as they did not when it was drawn neutral | Decided; replaced (DF4), [decided 2026-12-05](#defeat-defeated-and-a-tag-for-what-it-replaced-decided-2026-12-05), and built 9 December 2026 (G5 of the [challenges plan](../roadmap/milestone-2-challenges.md)) | GSN v3 Table 1:6-2 and §1:6.2.4: Defeated on SupportedBy and InContextOf, a cross across the line, which keeps its kind and direction (gap row 2). SACM 2.3 §11.8 lets any assertion be declared defeated, a counter relationship too. On the first edge for the reason E11 gives: a line through a Strategy is one inference (§1:5.3.3). `crates/af-gsn/tests/defeat.rs`, `crates/af-layout/tests/defeat.rs` |
| E6 | A relationship declared `needsSupport`, `assumed`, `axiomatic` or `asCited` | Its edge by E1 to E4, code AF-VIEW-008: the declaration is not drawn. The line's properties show it, and clear it (W89, #940) | Decided; drawn nowhere on the diagram, decided by the user on 9 December 2026 (#940, option (a)) | Core GSN has no edge decorator for these |
| E7 | A relationship whose target, or one of whose sources, names no element, names a relationship (but for the target of a challenge, E5), or names an element the view does not draw (R14, R15), or that has no target or no source; and a challenge whose target is itself, or a relationship the view draws no edge for | The edges to its ends that can be placed are drawn; code AF-VIEW-009 for each end that cannot, naming the id, or no id for a missing end. With no edge to draw, the relationship is not placed, also with AF-VIEW-009, and its ends are drawn by their own rules | Decided | A claim about an inference has no core GSN form; an unresolved end has nothing to draw. libSACM keeps a dangling reference as read (SACM-REF-001), so the case is reachable |
| E8 | `AssertedInference` whose `reasoning` names no element, or not an `ArgumentReasoning`; and a `reasoning` on any other relationship | Drawn without it (an inference by E2), code AF-VIEW-009 for the reasoning | Decided | The support is still in the file; only the Strategy cannot be placed. SACM 2.3 gives every asserted relationship a `reasoning` (§11.13), and GSN puts a Strategy only between a goal and its premises |
| E9 | A relationship with `isCitation` set that is not a counter | The edges E1 to E4 would give, in the GSN direction, drawn neutral. Code AF-VIEW-004 | Decided | As R12. A cited relationship is still support or context, so it keeps its direction |
| E10 | `AssertedArtifactSupport`, `AssertedArtifactContext` | Not drawn, code AF-VIEW-010 | Decided | They relate artifacts to artifacts (§11.17, §11.18); GSN has no such edge |
| E11 | `metaClaim` of an assertion | An **assurance claim point**: a `metaClaim` of a relationship drawn as `SupportedBy` or `InContextOf` (E1 to E4, a defeated one too (E5a), not cited or a counter) that names a `Claim` is drawn as a solid square on the relationship's first edge, halfway along it, labelled with the Claim's identifier (T1), and with `[package name]` after it when the Claim is in another argument package than the relationship. An abstract relationship (uninstantiated, R13) carries one as any other, as a pattern may. A `metaClaim` of a challenge, of a line drawn neutral, of a relationship with no edge, of a Claim, or naming anything but a `Claim` the view draws or keeps as a description (R17), is not drawn, code AF-VIEW-012 on the assertion, naming the element it names. The Claims named are drawn by their own rules, R17 among them | Decided (27 November 2026, ACP plan A1, A2, A4) | GSN v3 Table 1:5-1: ACPs are "applied to 'SupportedBy' and 'InContextOf' relationships"; §1:5.3.3: an inference through a Strategy carries it as a whole, "the placement of an ACP on an individual 'SupportedBy' relationship below the strategy is ambiguous", so on its first edge; §1:5.2.3: "ACP1[Confidence]" when the argument is in a separate module; §1:5.3.2: the identifier "may be a reference to a goal". SACM 2.3 `Assertion.metaClaim` (gap row 5). Not on a Goal, Assumption or Justification, which GSN v3 does not define; not on a Solution or Context, which SACM 2.3 cannot hold (gap row 7) |
| E12 | `structure` of an `ArgumentReasoning` | Not drawn, code AF-VIEW-013 on the Strategy | Decided | It names the package that details the reasoning (§11.12): modules, a later step |
| E13 | The one line drawn as `SupportedBy` or `InContextOf` to an element R18 gives a ball | The ball on the line just before its arrowhead, near the lower element, a solid or a hollow circle; a solid ball's label beside it, to the side for a line that runs down or up there and above it for one that runs across, kept off every node. A line through a Strategy carries the ball of the element at its own lower end: the Strategy's, on the line into it, or a premise's, on the line from it; the line into a choice carries the choice's (W91), just before the diamond | Decided (3 December 2026, pattern plan PT8); the choice's, 13 December 2026 (G5-Q1) | GSN v3 Table 1:3-1 draws the ball on the line at the child's end, the label "next to the ball"; §2:8.1.6 places it "just prior to the sink". One geometry for the canvas and the SVG export (`af-layout`) |
| E14 | An inference whose `reasoning` R37 reads as a choice | As E1, the choice in the Strategy's place: a solid diamond, wider than high, filled as the undeveloped decorator's lines are; its label to its right, vertically centred, kept off every node. The line from the Goal into the diamond has no arrowhead; each line from the diamond to an alternative has the SupportedBy arrowhead. A ball on an alternative's line is drawn as E13 says, and so is one on the line into the diamond, the choice's (W91), except that its label starts where the choice's label starts, so the two read as one block, where that place is clear and crossed by no line (#1193). The uninstantiated decorator is not drawn on a choice: its mark is its ball's (W91), and GSN marks a diamond with nothing | Decided (PT10, built 9 December 2026 with G5); no mark on a choice, 13 December 2026 (G5-Q1, the builder's choice, proposed with #1188). The diamond's size and the label's place are the builder's, proposed with G5 | GSN v3 Table 1:3-1 ("a solid diamond", "the optional label next to the diamond"); Figure 1:3-1 draws the label to the diamond's right and no arrowhead into it. One geometry for the canvas and the SVG export (`af-layout`); `af_layout::check` on the gallery's `pattern-choice` and `pattern-choice-ball` fixtures |

An element reached by several relationships is still one node, with an edge for
each (D4). One `ArgumentReasoning` named by several inferences is one Strategy,
with each inference's edges. Two inferences with the same ends give two edges,
each carrying its own relationship's id. A source named twice in one
relationship is one premise and one edge. An edge from an element to itself is
drawn as the file says; well-formedness reports it.

#### E2: a Goal's inferences are read together

Decided by the maintainer on 24 December 2026 (#1633): a Goal supported by
Goals with no Strategy between them keeps one `AssertedInference` for each
supporting Goal, and those inferences are read together.

GSN counts all the support under a Goal as one: "the inferential relationship
between the goal and its supporting goals is provided by the indivisible
combination of the two 'SupportedBy' relationships" (GSN v3 §1:2.2.4). SACM
reads each inference by itself: "the truth of Claim A is said to infer the
truth of Claim B" (SACM 2.3 §11.14). So a tool that knows SACM and not GSN can
read G2 to G1 and G3 to G1 as two arguments, each enough alone. In a file
Assurance Forge writes, they are one argument that needs both.

- **Why one each.** GSN draws one `SupportedBy` line for each supporting Goal,
  and the SCSC's metamodel has one relationship for each line. A challenge, an
  ACP, a defeat and a multiplicity mark each belong to one line, so each has
  its own relationship to be on.
- **What was not chosen.** One inference with every supporting Goal among its
  sources, as below a Strategy (E1, W3). It says in SACM what GSN means, but
  those marks would need another place.
- **What a file does not say.** SACM 2.3 has no attribute that says the
  inferences belong together, and Assurance Forge adds none of its own. An
  author who needs that in the file puts a Strategy between the Goals, which
  gives one inference with every premise.

#### E5: a counter relationship is a challenge

Until 21 November 2026 a counter relationship was drawn as a neutral edge with
code AF-VIEW-007, and one that targeted a relationship was not placed (E7). It
is now drawn as GSN's challenge: a dashed line with an open arrowhead, at the
element or the relationship it challenges.

- **The mapping is not new.** `isCounter` is what carries a challenge in SACM
  (mapping table, "ACP, Challenge, Defeated"; gap row 4), and the C++
  application wrote and drew it so (GSN3-DIA-001 to 005 in
  `docs/reference/cpp-gsn-v3-conformance-matrix.md`). Only the reading rule
  changed, from "not drawn as GSN yet" to "drawn".
- **A relationship as the target.** GSN v3 lets a challenge point at a
  relationship, and SACM allows it: an asserted relationship's target is an
  `ArgumentAsset`, which a relationship is. A relationship drawn as several
  edges (E1) is challenged at its first, the edge from the conclusion into the
  Strategy, because GSN v3 §1:6.3.12 puts a challenge of an inference with
  several premises at its Strategy. A relationship that is not a challenge and
  targets a relationship still has no GSN form (E7).
- **AF-VIEW-007 is retired.** It said a challenge was drawn differently from
  what it is, which is no longer so. Its number is kept, so the later codes
  keep theirs.
- **Counter-evidence is a Solution** (R9, decided 27 November 2026). The
  in-doubt state is not drawn; the defeated decorator is, since G5 of the
  challenges plan (R7, E5a).

How the layout places a challenge is not a mapping: it is in `af-layout`.

### Node text

| Rule | Part | Read from | Status |
|---|---|---|---|
| T1 | Identifier | The `assuranceForge.gsn.identifier` tagged value, else the SACM id. Unique within its module (MX22); shown as `[Module]G1` where the whole case shows a node of another module with the same one ([Identifiers per module](#identifiers-per-module-decided-2026-12-05)) | Decided: C++ capability AF-GSN-015 (`GsnIdentifierFor`); GSN v3 §1:4.2.2, §2:9.6.4 |
| T2 | Name | The element's `name`, which holds one language (clause 8.6): one text, whatever the interface language, with the `lang` it has, which Element Properties shows beside it (LG6) | Decided in #493; its language shown decided by the maintainer on 13 December 2026 (LG6 of [the languages plan](../roadmap/languages.md), #837) | SACM 2.3 §8.6: `name:LangString[1]`; §8.3: its `lang` is "the language used in the string" |
| T3 | Statement | The first `description`, for every kind of element: of its values that read as something, the one whose `lang` equals the language the case is read in (ignoring case), one of its two, which starts by the interface's (#1690), else the first whose primary subtag equals that language's (`ja-JP` and `ja`, `en-GB` for `en-US`), else (LG5) the first in English (`en`, or a tag whose primary subtag is `en`), else the value with no language read as English (#1307: with none tagged English, the first with no `lang`, or `lang=""`, that is not an `ExpressionLangString`), else the first, with or without a `lang`. Reading it so changes nothing in the file: it is tagged only when it is written (W17). A text with no language and the same text tagged English therefore mean the same, and a comparison by meaning, such as the rebuild's (RB4 of [the rebuild plan](../roadmap/rebuild-testing.md)), reads the two alike. A value reads as its content; an `ExpressionLangString`, whose content SACM 2.3 §8.4 leaves empty, reads as the `value` of the term or expression it names (L8 of the terminology plan, 28 November 2026). `af-terms` (`text`) reads it | Decided in #493; L8 decided on 28 November 2026; English before the first decided by the maintainer on 13 December 2026 (LG3, LG5 of [the languages plan](../roadmap/languages.md), #837): English is the language every other falls back to. A text with no language read as English decided by the maintainer on 15 December 2026 (#1307), and recorded as one meaning with the text tagged English on 17 December 2026 (#1328, RB5). Element Properties says which language a text is shown in; the canvas draws no mark for it (the 9 December rule). The descriptions after the first are not drawn, and are shown in Element Properties alone (decided by the maintainer on 17 December 2026, #1364; [T2 and T3](#t2-and-t3-which-text-a-node-shows)) |
| T4 | Name and statement of a term context | A **term context** is an `ArtifactReference` drawn as a Context (R1, R10) whose `referencedArtifactElement` holds exactly one id and no `href`, the id of a `Term` or an `Expression` of the document (L7 of the terminology plan). While its own name (T2) draws nothing (none, empty or only spaces), it is drawn with the term's name, or the term's `value` when it has none. While its own statement (T3) draws nothing, it is drawn with the term's definition, the term's first `description` as T3 reads it in the interface language. Each text on its own: one of its own is drawn as it is. Read at every revision and in every language, never copied. Any other `ArtifactReference` is drawn with its own text alone: a Solution (R9), a neutral one (R11, R12), one that names several elements, the same id twice, an `href`, a `Category`, a group or a package, or an id of no element | Decided by the user on 28 November 2026 (L7); each text on its own decided on 29 November 2026 |

See [T2 and T3](#t2-and-t3-which-text-a-node-shows) and [T4](#t4-a-term-context-shows-its-term) below.

### Evidence

What the evidence register lists for a node (milestone 3, step 2;
[its plan](../roadmap/milestone-3-evidence.md), EV1 to EV6 and EV8).
`af-registers` (`evidence`) reads it from the view and the document; the
fixture is `testdata/sacm/evidence.sacm.xmi`, held by
`crates/af-registers/tests/evidence.rs`.

| Rule | Part | Read from | Status | Evidence |
|---|---|---|---|---|
| V1 | A piece of evidence | Each node the view draws as a Solution (R1, R9), in document order, counter evidence included. Not evidence: a Context or a term context (R10, T4), a citation (R12), an away solution among them (R25: the Solution it cites is evidence where it is, MX20), an `ArtifactReference` reached by nothing or in another way (R11), and the `Artifact`s and `Resource`s of an artifact package, which evidence cites | Decided by the user on 30 November 2026 (EV1 to EV3) | R1 and R9 already decide what a Solution is, so nothing is derived again. SACM 2.3 §12.1: "AssertedEvidence with isCounter = true/false"; GSN v3 §1:6.3.5 counter evidence. R11: a reference reached by nothing is neither evidence nor context in the file; it stays an AF-VIEW-003 problem |
| V2 | What it supports and challenges | Supports: the node at the upper end of each `SupportedBy` line that ends at it. Challenges: the end of each challenge line that starts at it (E5): a node, or a line, given as its relationship and its first line, from a node to what its arrow points at, which for a challenge of a line is that line in turn; a relationship with no line is given by its id alone. Neither: linked to nothing, which only a Solution by its recorded type can be (R1). Counter evidence is evidence that challenges something, or that is the source of a relationship with `isCounter` set whose line the view does not draw. Through an away solution (R25) that cites it: what the away solution's lines support and challenge, after its own, each marked as away with the module identifier of the away solution's module (MX5), as V32 pairs it; challenging through one makes it counter evidence | Decided (EV2); through an away solution decided on 5 December 2026 (modular plan MX20, M5) | E3, E5. SACM 2.3 §11.15: an `ArtifactReference` may provide evidence for more than one Claim |
| V3 | What it cites (its kind) | Each id in its `referencedArtifactElement`, in order and as written: the element's SACM class and its name as T2 reads it (the term's value for an `ExpressionLangString`, L8; a term's value when it has none), or no class for an id of no element; each `href`, as written, unresolved. Nothing cited is said as such | Decided by the user on 30 November 2026 (EV5) | SACM 2.3 §11.9: `referencedArtifactElement:ArtifactElement[0..*]`. §12.7 gives an `Artifact` a `version` and a `date` and names its forms (a diagram, a plan, a report) only in prose: there is no kind of evidence in SACM. The C++ application's `assuranceForge.evidence.type` tag is not read |
| V4 | Where it is | The `location` of each `Resource` it cites directly, each `Resource` once, in the order first cited, read as T3 reads a text (L8 for an `ExpressionLangString`). A `Resource` other evidence cites too is said to be shared, with their identifiers (EV8). An `Artifact` has no location, and nothing joined to a cited element by an `ArtifactAssetRelationship` is read | Decided by the user on 30 November 2026 (EV6) | SACM 2.3 §12.10: "location: Base::MultiLangString (composition) - the path or URL specifying the location of the Resource". The machine-readable model (ptc/22-03-13) omits it; libSACM follows the text (its metamodel inventory). §12.14: an `ArtifactAssetRelationship`'s meaning is its name, so reading through one would guess it |
| V37 | What a report covers: what it examined, each at a version (issue #1489) | From an `Artifact` a piece of evidence cites: each `Artifact` that is a `target` of an `ArtifactAssetRelationship` with this one as a `source` and a `TaggedValue` `assuranceForge.dependsOn` whose first content is `true`, once, in the order libSACM indexes the relationships; each with its name as T2 reads it, its `version` as written, and its key, the first content of its `TaggedValue` `assuranceForge.input`, or none. Such an `Artifact` is called an input: a component, a requirement, a set of conditions. A relationship without the tag is never read so, whatever its name, nor one that points the other way, nor a target that is no `Artifact`. An input is a report's subject, not evidence: W101 offers none that says nothing but its name, version and key and that no evidence cites. Not drawn: GSN has no symbol for it (WC4) | Decided by the maintainer on 22 December 2026 (WC1 to WC4 of [the change-impact plan](../roadmap/change-impact.md)) | SACM 2.3 §12.14: "ArtifactAssetRelationship enables the ArtifactAssets of a structured assurance case to be linked together", with `source:ArtifactAsset[1..*]` and `target:ArtifactAsset[1..*]`, and its "name and description … can be used to describe the semantics". Both are free text, so a program told by them would guess (EV6): §8.12, a `TaggedValue` "can be attached to any element in SACM" as "a simple extension mechanism". §12.7: an `Artifact` has a `version` and may be "a specification" or another form of data, so a baseline's part is one. The clauses were read in formal/23-05-08. `crates/af-registers/tests/covers.rs` |
| V38 | The owner of what evidence cites, and its approval status (issue #1416) | From an `Artifact` a piece of evidence cites: the content of its first `TaggedValue` with the key `assuranceForge.evidence.owner`, and of its first with `assuranceForge.evidence.status`: the first value that holds more than spaces, as written, a term's value for an `ExpressionLangString` (L8). None counts as not said, never as "no owner". SCCG's EV.7 names both: an owner is the "person or team responsible for the artifact", a status its "approval status", "such as draft, in review, approved, or released". Any words are a status: none is read as better than another | Decided by the maintainer on 24 December 2026 (#1416) | SACM 2.3 has no feature for either. §12.7: an `Artifact` has a `version` and a `date` alone. §12.1 says a `Participant` could be the owner of a design specification, linked by an `ArtifactAssetRelationship`, whose meaning is its free-text name (§12.14), so a tool reading one would guess (EV6). §12.8: a `Property` has a name and no value. §8.12: a `TaggedValue` "can be attached to any element in SACM" as "a simple extension mechanism". The C++ application wrote the owner under this key, on the `Artifact` (`cpp` branch, `src/core/sacm_model.h`), so its files are read. `crates/af-registers/tests/artifact.rs` |

### Claims and evidence

What the CSE register lists (milestone 3, step 3;
[its plan](../roadmap/milestone-3-cse.md), CS1 to CS4 and CS8; V32 from the
[modular plan](../roadmap/modular-extension.md)'s MX20; V35 from the
[CSE assessment plan](../roadmap/cse-assessment.md)'s CA-2 and CA-3, which
group the pairings of V5 to V8 into a row per claim).
`af-registers` (`cse`) reads it from the view; the fixture is
`testdata/sacm/cse.sacm.xmi`, held by `crates/af-registers/tests/cse.rs`.

| Rule | Part | Read from | Status | Evidence |
|---|---|---|---|---|
| V5 | A pairing of evidence with a claim | Each `SupportedBy` line that ends at a piece of evidence (V1), and each challenge line that starts at one (E5), in the order of the evidence and then of the view's lines. Its claim is the node at the line's upper end, or what the challenge points at: a node, or a line, as V2 gives it. A challenge is a pairing against its claim. A pairing says whether its relationship is defeated (E5a), and whether its claim is: a node drawn with the cross (R7, DF7), or a defeated line (DF10, G8 of the challenges plan, 9 December 2026). A counter relationship the view draws no line for (E7) is no pairing: there is no line to choose, and the evidence register still marks its evidence as counter (V2) | Decided (CS1, CS2) | §11.15 makes `ArtifactReference`s evidence for what an `AssertedEvidence` targets, and against it with `isCounter` (§11.13). The view's lines already say which relationships are evidence (E3, E5) |
| V6 | Through a Strategy | A support line from a Strategy: the claim is the node at the upper end of the line of the same relationship that ends at the Strategy, the inference's target, and the pairing names the Strategy. A Strategy with no such line is the claim itself. The evidence register says what the line reaches, the Strategy (V2); this says what is claimed | Decided (CS3) | §11.13: a relationship supports its `target`; the Strategy is its `reasoning` (E1) |
| V7 | What carries it | The relationship of its line, which every pairing of that relationship shares: several pieces of evidence for one claim, or the premises of one Strategy. A relationship has one `target` (§11.13), so a relationship never pairs evidence with two claims. The pairing is drawn as its line, which the interface selects | Decided (CS4, CS7) | §11.13: `source[1..*]`, `target[1]`. What is judged is the support |
| V8 | Its assurance claim points | The ACPs of its relationship (E11), shared with the other pairings of that relationship; the diagram draws them on the relationship's first line, which may be another pairing's or, through a Strategy, the line into the Strategy | Decided | E11. An ACP is about the relationship's support, which is what a pairing's assessment judges (V9) |
| V9 | An assessment, once it is edited | A confidence `Claim` in the `metaClaim` of the pairing's relationship: an ACP on its line, written as W34 writes one. Left open for the step that builds it: what an assessment's status is and where it goes (a confidence Claim's `assertionDeclaration` is the nearest standard carrier, but reading it as a status is a mapping of its own); where an owner goes (a `Participant`, §12.13, is joined to an argument element by nothing standard); how a counter pairing is assessed, since GSN puts no ACP on a challenge (W33, AF-EDIT-029); and that the pairings of one Strategy share the inference's ACPs | Decided, not built (CS8). **Replaced in part on 15 December 2026** ([CSE plan](../roadmap/cse-assessment.md), CA-7): the argument for a claim stays in the case, as a Justification or an ACP's confidence argument; ratings, statuses and who assessed are kept in the review file beside the case, never in the case | Decided by the user on 30 November 2026. §11.10: every `Assertion` has `metaClaim:Claim[0..*]`, claims about it; GSN v3 §1:5 argues confidence in a goal's solution by an ACP on their line. The C++ application's `assuranceForge.cse.*` tagged values were not chosen: other tools keep them without understanding them |
| V32 | Through an away solution | Each line V5 would read at an away solution (R25), drawn in its module: a pairing of the Solution it cites (V1), as that Solution is, with the line's claim (V5, V6), marked as away with the away solution and the module its compartment names (MX5). Listed after the cited Solution's own pairings, the away solutions in the view's order. The pairing is drawn as the away solution's line, which the interface selects; its relationship and ACPs are that line's (V7, V8) | Decided by the user on 3 December 2026 (modular plan MX20); built 5 December 2026 (M5) | GSN v3 Table 1:4-1: an away solution "repeats a reference to evidence items" of another module; Table 1:4-2 joins it to a goal as goal-to-away_solution. MX20: the away solution says the cited evidence supports this claim, which is a pairing; the evidence itself is one row, where it is |
| V35 | A claim, with its evidence and its argument | Each node a pairing (V5, V32) names, drawn as a Goal in a well-formed case, in the view's order; a row of the register. Its pieces of evidence are its pairings: the live ones, then those whose relationship is defeated; in each, those that support it, then those that challenge it or one of its supports, each in V5's order. A challenge of a node is a piece of that node's row; a challenge of a line or a relationship is a piece of the row of each claim that relationship supports (the node its lines leave or, from a Strategy, the claim of the relationship's own line into the Strategy, so a Strategy under two Goals, of two inferences, gives each Goal its own, else the claims above the Strategy, through Strategies drawn above it, or the topmost Strategy where nothing is drawn above, the rule that places a support through a Strategy too, so a support and its challenge share a row; a challenge of a challenge, the claim of what that challenges), naming what the support is by and whether it is defeated. A challenge of a challenge counters it, and so is neither for nor against the claim: it is marked so, and counted in neither (GSN v3 §1:6.3.13, §1:6.3.14, §2:11.3.2). A piece whose relationship is defeated (E5a) supports or challenges nothing while the defeat stands: it is listed, marked, after the live pieces of its row, and counted neither for nor against; a challenge that defeated the support it is against counts against (DF4, DF10; GSN v3 §1:6.2.4). Counter evidence that reaches no node the view draws, of a relationship it draws no line for or in a chain of challenges that comes back on itself, is a piece of a row of that relationship, so every pairing is a piece of a row. A pairing that several claims rest on, such as a challenge of a line under a Strategy that several claims are above, is a piece of each of their rows, and counted once by the register's count of lines; the CSV has a line for it in each row, as each line names its claim. A challenge of a context line (an `AssertedContext`, E2) is said to be against that context, not a support (GSN v3 Table 1:6-2). Its argument is the Justifications its `InContextOf` lines reach, then those of each Strategy its evidence comes through, and the ACPs of its pieces' relationships (V8), each once with the pieces it is on; a piece under a Strategy drawn beneath another, which the view does not draw (GSN v3 Table 1:2-2 permits strategy-to-goal only), brings each Strategy it passes through, with its Justifications and the ACPs on its inference, the uppermost named first. Its module is the one that holds it (MX22), which choosing its row shows. Nothing is stored | Decided by the user on 15 December 2026 (CA-2, CA-3, CA-4), the row's layout on 17 December 2026 (#1330); built 17 December 2026 | AVSC-D-04-2025 §3.6, §4: the claim with all of its evidence is what is assessed, and its argument is the link and the justification the case gives (§6.3); GSN v3 §1:5 argues confidence in a support at its ACP, and Table 1:1-1 makes a Justification the reason a claim or Strategy is given; §2:11.3.2.1: a challenge "can itself be counter challenged, so restoring the target of the original challenge to a valid status" |

### SCCG element roles

The SCCG `element_role` of a node, which chooses its one review profile
(milestone 3, step 5; [its plan](../roadmap/milestone-3-sccg.md), SG3).
`af-sccg` (`roles`) reads it from the view; `crates/af-sccg/tests/catalogue.rs`
holds it to the samples.

| Rule | Part | Read from | Status | Evidence |
|---|---|---|---|---|
| V10 | A Goal | `claim`; a Goal that a challenge line leaves (a counter goal, E5) is `challenge`. A counter relationship the view draws no line for (E7) does not make its Goal a challenge here: it is read as a claim until its line can be drawn | Decided (SG3) | SCCG 0.11.0 `selectable_elements`: GSN Goal is `claim`, GSN Counter Claim `challenge` |
| V11 | Strategy, Solution, Context, Assumption, Justification | `strategy`, `evidence`, `context`, `assumption`, `justification`, by the view's kind (R1 to R16) | Decided (SG3) | SCCG 0.11.0 `selectable_elements` |
| V12 | Counter evidence | `evidence`: a Solution that challenges keeps its kind's role, and is reviewed with `evidence_review`, whose packages it fills | Decided (SG3); our reading | SCCG lists only the counter claim as a challenge; counter evidence is a Solution (GSN v3 §1:6.3.5, E5) |
| V13 | An undeveloped node, or a goal to be supported by contract (R29) | Its kind's role: undeveloped is a field of its packages (`undeveloped`), not a role; a goal to be supported by contract is deliberately left without support in its module, so the field is true for it too (M9) | Decided (SG3) | SCCG 0.11.0 `data_packages` (`SELECTED_CLAIM` and others carry `undeveloped`); `check-evidence-trace` reads it |
| V14 | A neutral node, a node of another package drawn in this one, and an away element (R19, R25); and an ACP's description (R17) | The first three: no role, and no profile: a neutral node's GSN type is not known (R11), and a node drawn from elsewhere, or repeated from another module, is reviewed where it belongs. A typed away Solution whose target is unavailable has the evidence role for its local uses (V27a, #1788). An ACP's description: `justification`, its `element_type` SCCG's `GSN Confidence Argument`, reviewed with `justification_review` though it is not drawn as a node: `CONFIDENCE_OF` names its line (V33), `PARENT` is `empty`, and `INHERITED_CONTEXT` is walked up from the line's `from` end (V24). It takes findings, marks, assessments and a review request as a node does; an agent reads it with `element`, marked `description` ([#847](https://github.com/lasrod/assurance-forge/issues/847), AD1, AD2), and only a row of the outline asked from it is refused (AF-REVIEW-040) | Decided (SG3); our reading. An away element decided by the user on 3 December 2026 (modular plan MX20), built 5 December 2026 (M5). An ACP's description decided by the user on 7 December 2026 (AD3 of #847), built 7 December 2026; replaced by D4 of the SCCG 0.12 plan, decided by the user on 18 December 2026, built 23 December 2026 (#1397, L7) | SCCG gives no role for an element whose type is unknown; a review is of one element, in its own argument. GSN v3 Table 1:4-1: an away element "repeats" one of another module. GSN v3 §1:5.2.3: an ACP's argument may be "a paragraph of accompanying text", told apart from a goal; §1:5.3.1: "a separate confidence argument" about the relationship. SCCG 0.11.0 named no element or profile for it (raised as [lasrod/safety-case-core-guidelines#30](https://github.com/lasrod/safety-case-core-guidelines/issues/30), AD5 of #847); SCCG 0.12.0's `selectable_elements` has `GSN Confidence Argument`, of role `justification`, in `justification_review` |

### SCCG pre-checks

What each of SCCG 0.11.0's pre-checks reads (milestone 3, step 5, G4;
[its plan](../roadmap/milestone-3-sccg.md), SG6, SG7). `af-sccg`
(`prechecks`) runs them on the view and the document; the fixture is
`testdata/sacm/prechecks.sacm.xmi`, held by `crates/af-sccg/tests/prechecks.rs`.
Every text is read in all its languages, so the result is the same in either
interface language. Each result is a candidate, listed as information. The
rows below are SCCG 0.12.0's readings (#1397, L1; V36, its new EV.10
pre-check, L3), which a review packet reports (PK4) and the Problems panel lists alike; SCCG's conformance cases
for them, with every other case SCCG publishes, are read by
`crates/af-review/tests/conformance.rs`, which lists what Forge does not
match yet in `testdata/sccg/conformance-gaps.toml` (#1397, L4).

| Rule | Check | Read from | Status | Evidence |
|---|---|---|---|---|
| V15 | `check-explicit-strategy` (AR.2) | A claim (V10) with a `SupportedBy` line to a sub-claim, with no Strategy between: a node drawn as a Goal whose role is a claim (V10), or an away goal, which repeats one. A counter goal (E5) linked by `SupportedBy` is not one, and is left to the review. A claim supported directly by evidence does not fire | Decided by the user on 30 November 2026; the counter goal left out for SCCG 0.12.0 (#1397, L1) | `fires_when` as published in SCCG 0.11.0, which narrowed 0.10.0's "supporting child element" to sub-claims ([SCCG issue #26](https://github.com/lasrod/safety-case-core-guidelines/issues/26)); evidence beside a sub-claim does not change the result |
| V16 | `check-evidence-trace` (EV.1) | A claim not marked undeveloped, nor to be supported by contract (R29, M9), from which no node drawn as a Solution is reached by `SupportedBy` lines, through Strategies and claims at any depth. Challenges and context are not support, nor is a defeated line (E5a, DF4). A node drawn neutral below it counts as reached: its kind is not known. A claim whose only paths end in undeveloped claims fires: only the claim's own mark is read, as published. At an away goal (R19) the trace follows the citation: it goes on from the goal cited, in its own module, read through interface citations (R20, MX9), so a claim supported by an away goal fires only when the goal cited reaches no Solution either. At a module reference (R27) the trace goes on into the module it names: from the goals its interface publishes when it has one (MX6 c; for a module of modules, its own interface, not one of a module inside it, whose goals it publishes only when it promotes them, W107); when it has none but a module around it has, from those of its goals that an interface of a module around it publishes, not one only a module inside it does (#1755); otherwise from its top goals, those no node of the module supports, a goal of a contract module held in it not being one (R30: a module of its own), nor an ACP's own goal (#1827): one W34 made for an ACP, for as long as an ACP names it: tagged `assuranceForge.gsn.acp` = `goal` in the package of a line whose ACP names it (moved to another module, W105, it is that module's as any other), or = `argument` in a module of its own, to which a reference stands for it all the same. So an ACP added in a module changes nothing a reference to it stands for; a goal W36 links, which has no tag or loses it, is one, and so is a goal whose last ACP goes (W35, W37, W18), and the interface names the references that then stand for one goal more; the goal of a confidence module made before 27 December 2026 has no tag, and is one as before; one of them reaching a Solution is enough. At a contract reference (R28) the trace goes on into the contract module it names (R30), as at a module reference: from its top goals, the away goals that no node of the contract module supports, a goal of its own (CA4) not being one, through the away goals that support them to the goals those cite, as at any away goal; one of them reaching a Solution is enough (decided by the user on 6 December 2026, with the contracts plan's K2). Where the trace needs an element of a module the case does not hold, it cannot be completed, and the claim above is not a candidate: an away goal of this file whose cited element is not drawn, or a contract reference whose contract module the view does not draw (AF-VIEW-022); an away goal whose citation cannot be read is drawn neutral (AF-VIEW-019, 020) and counts as reached as any neutral node does. An away goal read through to a linked file (SF3) is not followed into it, the pre-checks having this file's view alone, and reaches nothing, as before 0.12.0: the claim above fires however the goal cited is supported there. Each node is walked once, so a cycle of support, of citations or of references ends. An away goal has no role (V14), so it is never a candidate itself | Decided; at an away goal, decided by the user on 5 December 2026; at a module reference, on 6 December 2026; at a contract reference, on 6 December 2026 (K2); a trace that cannot be completed is no candidate, SCCG 0.12.0's reading (D5 of the [SCCG 0.12 plan](../roadmap/sccg-0.12.md), #1397, L1), replacing the decision of 6 December that a contract module not drawn stands for no goal; what only a module inside the one referred to publishes is not counted, and an ACP's own goal is no top goal, both decided by the maintainer on 27 December 2026 (#1755, #1827) | `fires_when` as published; undeveloped is R3; neutral is R11 |
| V17 | `check-evidence-citation-precision` (EV.4) | Evidence, whether it cites something or nothing (SCCG 0.12.0 takes every evidence element to name an artifact, so "See the hazard analysis" fires), none of whose texts holds one of EV.4's `citation_precision_marker` terms as a word: its name (when it is not its identifier again), its statement, its `Resource`s' locations and its `href`s. A location's prose is read as a statement is; a path, a URL or an identifier in it counts only by a whole part: a label of a URL's host, a segment between `/` or `\`, a query's key or value, or the fragment (`wiki.example.org`, `/wiki/spaces/`, `?revision=7`), never a word inside one (issue #925: `tests/page.rs` names no live page, `contract_table.rs` cites no table). A location that starts as a path or URL (a scheme, a drive, a root, `./`) is one whole; in another, a part between spaces is one when it holds `_` or `\`, two `/` or one at its end, a parameter (a `?` or `#` and `key=`), or ends in a file name with an extension of two to five characters, one a letter, before any query or fragment (`report.pdf#page=3`, `list.html?page=2`, `reports/list?page=2`; not `Wiki/Confluence`, `Table#5` or `Rev.3`). V18 and V19 read the same texts. `cited_section` has no SACM carrier; the text stands for it. Nor does it fire when it cites at least one located `Resource` and every one says where in it by a fragment (RFC 3986, 3.5): after the last `#`, something with no space that is not only a PDF viewer's open parameter (`zoom`, `view`, `toolbar`, …) or `top`; before it, a path or URL (a separator, a scheme or an extension), not a label in prose such as `Report#5`. So `tests/core.rs#L217`, `report.html#sec-6`, `vr-04.pdf#page=12`, and a page with no file's name, `https://wiki.example.org/hazards#HZ-3`: SCCG 0.12.0 names a fragment only of a document, and says nothing of a location that is no file; the fragment is Forge's only carrier of `cited_section`, so it is kept (#1397, L1). Nor does it fire when a file path in its text, or the location of every `Resource` it cites, names a file that is itself the supporting portion (SCCG 0.12.0): a file path in the text as EV.10 defines one, a token (a run between spaces, without the brackets, quotes, backticks, commas, semicolons and colons around it or a final full stop) that holds a `/` or `\` and whose last part, before any `#` fragment, ends in a full stop, a letter and up to four further letters or digits; a location read as a path whether or not it has a separator, without the prose punctuation around it and its query, with no space except inside a folder's name of a file's path that starts as one (a drive, a root or `./`; issue #1073), so `C:\My Cases\tests\core.rs` is one file and `./reports/vr-04.pdf, tests/core.rs` is not. Such a file is the portion unless it is a document, one of `pdf`, `doc`, `docx`, `odt`, `rtf`, `md`, `txt`, `html`, `htm`, `ppt`, `pptx`, whose path cites the whole of it unless a fragment, as above, says where. So `crates/sacm/tests/serde.rs`, a bare `fuzz.rs` as a location, `data/runs.csv`, `results/runs.xlsx`, `bundle.zip` and `x/y.git` are precise; `reports/vr-04.pdf`, a folder, a page with no file's name, `evidence.7z` and `runs.parquet` (no file's extension as EV.10 reads one), a host (SCCG 0.12.2: in a path holding `//`, the host up to the next `/` or `\`, `https://www.iso.org`; or a location with no separator whose first full-stop-separated part is `www` or whose last is `com`, `org`, `net`, `edu`, `gov`, `int` or `mil`, `intranet.example.com`), a bare `fuzz.rs` in the text (no separator) and an address followed by prose are not (D5 of the [SCCG 0.12 plan](../roadmap/sccg-0.12.md), replacing issue #1033's list of portions and its named folder). An `href`'s fragment names an element of another file, not a part of it, and does not count; nor does an `Artifact`, which has no location. SCCG 0.18.0's Japanese terms (`localized_terms`) are looked for in every text too, whatever its language, by the catalogue's `marker_matching` rules (#2006); a path or URL in a location is read for them by the same whole parts as for the English ones, a part being the term itself (`/最新/`, not `データセット説明書.pdf`). | Decided (SG7); the fragment decided by the user on 3 December 2026; a location's paths and identifiers not read, proposed (issue #925); a file inside a folder, asked by the user (issue #1033), its list of extensions decided by the user on 12 December 2026 and replaced by SCCG 0.12.0's documents (D5, #1397, L1); a space in a folder's name, proposed (issue #1073); a host as SCCG 0.12.2 reads it, its list of domains SCCG's exactly (#1397, L1b) | `fires_when` ("identifies a section, clause, table, figure, dataset, or test identifier within it"); RFC 3986, 3.5: a fragment identifies a secondary resource, a part of the primary one. A test, a source file or a dataset located by its path is EV.4's "artifact portion" of the repository or folder that holds it, and EV.4's list names a test identifier and a dataset. Only those count, by a list of what they are, not of what they are not: a document's path still cites the whole report of EV.4's bad example ("See validation report"), and an archive or a repository holds many files. So the check does not ask the statement for detail the located file already gives. The markers are the catalogue's (no word list of our own); the fragment and the file are structures, not words |
| V18 | `check-evidence-control-attributes` (EV.7) | Evidence, whether it cites something or nothing (SCCG 0.12.0: one citing nothing has an item with none of the five), that has no location (a cited `Resource`'s location, or an `href`), no cited `Artifact` with a `version`, a `date`, an owner or a status (V38), and none of EV.7's `control_attribute_marker` terms in its texts. The candidate names all five fields as missing. SCCG 0.18.0's Japanese terms (`localized_terms`) are looked for in every text too, whatever its language, by the catalogue's `marker_matching` rules (#2006); a path or URL in a location is read for them by the same whole parts as for the English ones, a part being the term itself (`/最新/`, not `データセット説明書.pdf`). | Decided by the user on 30 November 2026 (SG7); an owner and a status read since 24 December 2026 (V38, #1416): until then they counted only when the text stated them | §12.7 `Artifact.version` and `date` (cited as §12.4, the package binding, until 3 December 2026); §12.10 `Resource.location` |
| V19 | `check-evidence-state-fixed` (EV.8) | Evidence whose texts hold one of EV.8's `mutable_source_marker` terms and none of its `fixing_marker` terms, and that cites no `Artifact` with a `version` or a `date` (SCCG 0.12.0: either fixes the reference as a fixing marker does). A path or URL in a location is read for a `mutable_source_marker` term by the labels of its host, its segments and its query's values, not by a query's key or its fragment (issue #1000): those select a part or a view of what is located, as a PDF's open parameter (`report.pdf#page=12`) or a list's page (`?page=2`), and name no live page, while a value can name the state asked for, as a segment can (`?build=latest`, `/latest/`). A URL's fragment starts at its first `#` and its query at the first `?` before it; a file path's fragment is after its last `#` when it is not empty and holds no separator; either ends at a space, so a second address after it is read. A part between spaces with a parameter (`?` or `#` and `key=`) is a path (`reports/list?page=2`, `report#page=3`). The `fixing_marker` terms are read in every part, as V17 reads them, so `?revision=7` fixes. Prose, a statement's or a location's beside its path, is read as V17 reads it: "page 3 of the latest report" holds EV.8's markers `page` and `latest`. Also (issue #998) evidence with a location on a branch of a hosted repository, whatever its texts and `Artifact`s say: an `http` or `https` URL of the form `<owner>/<repo>/blob\|tree\|raw\|blame/<ref>` (GitHub; GitLab before `/-/`), `…/-/blob\|tree\|raw\|blame/<ref>` (GitLab), `<owner>/<repo>/src\|raw/branch/<ref>` (Gitea, Forgejo), `raw.githubusercontent.com/<owner>/<repo>/<ref>` or `bitbucket.org/<owner>/<repo>/src/<ref>`, read in a location as V17 finds its addresses, whose `<ref>` is a branch: `refs/heads/<name>`, or a name that is neither a commit (7 to 40 hexadecimal digits, or 64) nor a tag (a version number in it: a digit, a dot and a digit, as `v0.7.0`, `0.7.0`, `release-1.2`; `refs/tags/<name>`; Gitea's `tag/<name>`). The candidate names the branch and the URL that names it (`branch`, `location`). A location on a tag or a commit is EV.8's `tag` or `commit` fixing marker, said by the URL: when every location is one, no marker word fires; a wiki page or a path beside it is not fixed by another's tag. SCCG 0.18.0's Japanese terms (`localized_terms`) are looked for in every text too, whatever its language, by the catalogue's `marker_matching` rules (#2006); a path or URL in a location is read for them by the same whole parts as for the English ones, a part being the term itself (`/最新/`, not `データセット説明書.pdf`). | Decided (SG7); a location on a branch or pinned, proposed (issue #998); a location's query keys and fragment not read for a mutable source, proposed (issue #1000) | `fires_when`; an `Artifact`'s version is the fixed state the marker would say. A query or a fragment is a parameter of the address, not a word of the citation (RFC 3986, 3.4 and 3.5; RFC 8118, 3, a PDF's `page`, `nameddest`, `search`), and V17 reads the same `#page=12` as pointing within the file: one fragment is not both a place in a fixed file and a live page. A branch is EV.8's "main branch", said by the URL; a version or a statement fixes what the evidence claims, not what the location shows. A URL cannot tell a branch from a tag: one named as a version is taken as a tag, and a tag with no version number (`v1`, `stable`) as a branch |
| V36 | `check-evidence-restated` (EV.10) | Evidence whose text holds at least `signal_count` of EV.10's three signals: at least `requirement_identifier_count` distinct requirement-style identifiers, a file path, and at least `number_count` numbers (EV.10's `tool.thresholds`, read from the catalogue: 2, a path, 4; two signals). Its text is SELECTED_EVIDENCE's `text` ("the full text of the selected element as the author wrote it"), as the packet sends it (V20): its statement, or its name when it has none, never both, so a name repeating the statement's numbers does not count them twice. Each language is read apart: a statement in two languages is two texts, and the element is a candidate when one of them holds the signals. Its locations and what it cites are not read: `expected_data` is `SELECTED_EVIDENCE` alone. A file path is a token as V17 defines one in the text (a run between spaces without the brackets, quotes, backticks, commas, semicolons and colons around it or a final full stop, holding a `/` or `\` and ending, before any `#` fragment, in a full stop, a letter and up to four further letters or digits), and, as V17 reads it and SCCG 0.12.2 says, a URL's host is no file (`https://www.iso.org`). Outside the paths, an identifier is a whole run of letters, digits and hyphens that is an upper-case letter, upper-case letters or digits, then one or more hyphen-joined parts of upper-case letters or digits, the last all digits (`SR-12`, `LIB-SEC-006`, `X-1`; not `Sn-1`, `ABC-12A`), each counted once. Outside both, a number is a run of digits with a `,` or `.` allowed between digits, not joined to a letter, digit or hyphen on either side (`1,017` and `1.0` are one each; `W3C`, `G6` and `x86-64` hold none). A letter here is an ASCII letter and a digit an ASCII digit, as SCCG 0.12.2 says (A to Z or a to z, 0 to 9), so `120回` holds a number. A token is SCCG's, and a path is the whole token, as the oracle reads it. The one addition is purely additive: only a token that is no path so is split at a full-width bracket or ideographic punctuation (`（）「」『』【】〔〕〈〉《》。、，；：！？`), where Japanese writes it around a path, and each piece read the same way (`（tests/edit.rs）`, `「tests/brake.rs」`, `、tests/edit.rs。`); a token that is a path is never split (`資料/安全分析【第2版】.xlsx`, `docs/（案）設計.md`). So Forge never finds fewer paths than SCCG's whitespace reading. EV.4 reads text paths the same way, and EV.10 leaves out each path found before counting. Known limit: prose run into a path with no space or such mark (`試験はtests/edit.rsで確認`, `試験(tests/edit.rs)で確認`) makes the token no path, so EV.4 fires and EV.10 has no path signal there; finding a path inside such a token was tried and dropped, since no rule held for every case (D5: follow SCCG's readings), and the question is raised with SCCG ([safety-case-core-guidelines#60](https://github.com/lasrod/safety-case-core-guidelines/issues/60)). ASCII text is read exactly as SCCG defines a token. A claim or a strategy holding the same detail is left to the review | Decided: SCCG 0.12.0's `fires_when` (#1397, L3); the letter and the host as SCCG 0.12.2 settles them (L1b) | `fires_when` as published, with SCCG's conformance cases `ev10-*`, all of which `crates/af-review/tests/conformance.rs` passes; the number and identifier patterns are checked against the oracle's in `af-sccg`'s unit tests |
| V39 | `check-claim-requirement-phrasing`, `check-challenge-requirement-phrasing` (CL.1) | A claim, or a challenge (V10), whose text holds one of CL.1's `requirement_phrasing` markers (`shall`, `must`, `is required to`, `needs to`) as whole words, an underscore a part of a word, whatever the case and the spaces between. Its text is the one the packet sends (V20): its statement, or its name when it has none; each language is read apart, and the English terms are looked for in all of them. A quotation in `"…"`, `“…”` or `「…」` is not read, and no phrase is joined across it; all of the text is read when nothing outside holds a letter or a number, or when a mark has no pair, pairs with another kind or is inside another quotation. SCCG 0.18.0's Japanese terms (`localized_terms`) are looked for in every text too, whatever its language, by the catalogue's `marker_matching` rules (#2006). | Decided by the user on 27 December 2026 (SCCG 0.16.0, #1179) | SCCG 0.16.0's `fires_when`; its cases `cl1-requirement-*` |

### SCCG data packages

What each field of SCCG 0.11.0's data packages is read from when the core
builds a node's review packet (milestone 4, step 3;
["Review packets" in ARCHITECTURE.md](../architecture/review-packets.md), PK2 to PK5). `af-review`
(`packet`) builds them from the view of the whole case in the packet's
language; the fixture is `testdata/sacm/review-packets.sacm.xmi`, held by
`crates/af-review/tests/packets.rs`. A field is sent under the catalogue's
name and no other. A package with no carrier is `not_implemented`, with
`AF-REVIEW-020`; an optional field with none is left out. An element in a
list is `element_id` (its SACM id), `element_type` (the `element_types`
name of its role, V10 to V12) and `text`. `element_type` is always a string,
as contract 4.0.0's `element` has it (#1397, L2b): a node with no role is
typed by the kind it is drawn as, a module or contract reference as `GSN
Module Reference` or `GSN Contract Reference`, as SCCG's own conformance
cases type one, a choice as `GSN Choice`, and a node whose kind the file
does not say as V40 has it.
An away element (R19, R25) has no role (V14): its `element_type` is the
one of the element it repeats (the kind it is drawn as, where the case does
not hold that element), whose text it shows, and it carries `away`
beside the three, with `cites` (the element's SACM id), `module` (the SACM
id of the module its compartment names) and `module_name` (MX5). SCCG
publishes no field or element type for it, and a field under another name
is not read by the review, so it is extra data in the element, not a field
of the package ([SCCG issue #29](https://github.com/lasrod/safety-case-core-guidelines/issues/29));
built for the modular plan's M6 on 5 December 2026, to follow whatever
SCCG publishes.

Every package of every packet Forge builds, of every node of the samples
and of SCCG's conformance cases, is checked against SCCG's published
payload schema (`dist/data_package_payloads.schema.json`, at
`definitions/<id>`) by `af-review`'s tests (D6 of the
[SCCG 0.12 plan](../roadmap/sccg-0.12.md); #1397, L2b).

| Rule | Package | Read from | Status | Evidence |
|---|---|---|---|---|
| V20 | `SELECTED_*` | The node: its SACM id, its role's GSN element name, its statement as drawn (T3), or its name when it has none; `name`, its own name beside that (SCCG 0.18.0, PK11), as every element of a list has it; `undeveloped` is the undeveloped mark (R3, V13) or the to-be-supported-by-contract mark (R29), for the packages that publish it. `status`, `tags` and `notes` have no carrier | Proposed (PK2) | SCCG 0.11.0 `field_meanings`: "the identifier of the selected element in the tool's model"; "the full text of the selected element as the author wrote it" |
| V21 | `PARENT` | `parent_elements`: every node whose `SupportedBy` or `InContextOf` line reaches the node, and, for a challenge, the node it challenges, or both ends of each line of the relationship it challenges (SCCG 0.18.0), or, where that line is itself a challenge of a relationship, the challenger it leaves (SCCG 0.19.0); and what each away element (R19, R25) that repeats the node challenges, and, for evidence, supports, as an away element has no packet, but not what an away goal supports, nor the context of an away element, which are of that use alone (SCCG 0.20.0); each once, in argument order (the order of the view's nodes). Each is an element of a list (with an away element's `away` and a node's `defeated`, as V34), with `relationship_type` `SupportedBy`, `InContextOf` or `Challenges`, and `ChallengedRelationshipEnd` for one that is only an end of a relationship challenged; one it is tied to in several ways is the first of `Challenges`, `SupportedBy`, `InContextOf` and `ChallengedRelationshipEnd` (SCCG 0.20.0); `resolution` where the node challenges it, and `challenged_relationships`, as V41 says them, each left out where its challenges, the away elements' among them, do not stand alike; `module`, the SACM id of the argument package or contract module that holds it, in a case whose nodes are in more than one module; and `line_defeated` when every line that puts the node under it is defeated (V34). None: `[]`, `empty`; at the top of a confidence argument too, which `CONFIDENCE_OF` ties to the case (V33). A parent the view draws no node for, an away element's (above) among them, or a challenge of what the view does not place whole, is not left out: the package is then `not_implemented`, `AF-REVIEW-020`, never a shorter list | Built 18 December 2026 for SCCG 0.12.0 (#1397, L1), replacing the user's decision of 1 December 2026 (PK5), which SCCG's answer to issue #28 settled | SCCG 0.12.0 (contract 4.0.0) `PARENT`: "Each element the selected element is directly attached to, once, in argument order"; item type `parent_element`, with `relationship_type` and `module`. [SCCG issue #28](https://github.com/lasrod/safety-case-core-guidelines/issues/28) |
| V22 | `CHILDREN` | The nodes its `SupportedBy` lines reach, in the argument's order, each with `SupportedBy`. A node that challenges it is not a child (SCCG 0.12.1): it is reviewed in its own packet, under `challenge_review`, with the node it challenges as its `PARENT` (V21), so a challenge stays visible through its own packet (#1397, L1b; until then, Forge listed a challenger among the children with `Challenges`). An away element, and a module or contract reference, carries `cites` (SCCG 0.12.0's `child_element`): the SACM id of the element it repeats (R19, R25), or of the argument package or binding a reference names (R27, R28), beside the `away` mark (#1397, L1) | Proposed (PK2); a challenger left out as SCCG 0.12.1 says (#1397, L1b) | "Each element directly below the selected element in the argument"; SCCG 0.12.1's `CHILDREN`: "a challenge against it is not a child either" |
| V23 | `DIRECT_CONTEXT` | The nodes its `InContextOf` lines reach: Assumptions, Justifications, and every other kind (a term context, T4, among them) as context | Proposed (PK2) | `field_meanings` |
| V24 | `INHERITED_CONTEXT` | Each ancestor's Contexts and Assumptions, the ancestors being every node reached by following V21's parents up along every path, the node itself never one and left out of the lists; each ancestor is visited once from each parent, so a cycle ends the walk. Each item is listed once, as an `inherited_element` (SCCG 0.12.0): `distance`, the fewest links from the node up to an ancestor it is attached to, 1 for a parent; `through`, the node's parents whose ways up reach an ancestor it is attached to, in `PARENT`'s order (argument order). At the top of a confidence argument, where the claim has no parent, each assurance claim point's `from` end (V33) stands in for a parent, in `CONFIDENCE_OF`'s order, and `through` names it; so does each `from` end of a confidence claim reached above the node. Each list is nearest first by distance, then in argument order. Where the node, or an ancestor reached, challenges what the view does not place whole, its parents are not known (V21), and the package is `not_implemented` too. A challenge of a relationship starts from the end each line of it leaves alone (SCCG 0.18.0). What an away element gives the element it repeats as a parent (V21) is walked too, for an ancestor as for the node. A confidence claim that supports and qualifies nothing, but challenges something, starts from what it challenges and then from its claim points' `from` ends (SCCG 0.20.0). Several parents: every path walked (#1397, L2a); `AF-REVIEW-019`, sent before for a node or an ancestor of several parents, is retired | Built 19 December 2026 for SCCG 0.12.2 (#1397, L2a), replacing the user's decision of 1 December 2026 for several parents (PK5), which SCCG's answer to issue #28 settled. A context attached to two ancestors carries the fewer links and the parents of both (proposed: SCCG's `through` names the parents that reach "that ancestor", and its cases attach no item to two) | SCCG 0.12.0 (contract 4.0.0) `INHERITED_CONTEXT`: "the elements reached by following parents upward along every path. Each inherited element says which of the selected element's parents it comes through"; conformance cases `shared-evidence-two-scopes` and `scale-shared-50` (SCCG 0.12.1). [SCCG issue #28](https://github.com/lasrod/safety-case-core-guidelines/issues/28) |
| V25 | `STRATEGY` | `strategy_elements`: for a claim, every Strategy its `SupportedBy` lines reach; for any other node, every parent (V21) that is a Strategy it supports or qualifies, not one it only challenges (SCCG 0.20.0); each once, in argument order, as an element with the three published fields, and `strategy_context`, the Strategy's `InContextOf` nodes (contexts, assumptions, justifications), sent even when it is empty; marked as a list's element is (V34): `away`, `defeated`, and `line_defeated` when every line by which the node supports or qualifies the Strategy, or the Strategy supports it, is defeated. None: `[]`, `empty` | Built 18 December 2026 for SCCG 0.12.0 (#1397, L1), replacing the user's decision of 1 December 2026 (PK5) | SCCG 0.12.0 `STRATEGY`, item type `strategy_element`: `strategy_context` is required, "empty when it has none". SCCG issue #28 |
| V26 | `EVIDENCE_ITEM` | For evidence, the node itself; `location` its locations as V4 reads them, joined by "; "; `version`, `date`, `owner` and `status` the first cited `Artifact` that gives each (V18, V38). `artifact_type` (V3) and `cited_section` (V17) have no carrier. For any other node, `not_implemented`: a claim's evidence is `EVIDENCE_PATH`'s | Proposed (PK2) | "The evidence element that cites the artifact" |
| V27 | `EVIDENCE_PATH` | The nodes on the `SupportedBy` paths down to Solutions or unavailable citations, the start itself left out, and the Solutions reached. Only the citing node carries `citation_unavailable: true` alongside `cites`, evidence without it, as it is reached, and what supports it here is followed all the same, as an away goal of a contract module has support of its own. For a justification the starts are the justification and what it qualifies, including each assurance claim point's marked element or relationship source; what it is joined to by a defeated line alone is no start. A goal of a confidence argument is a claim, and starts at itself alone (where SCCG reviews it as a justification). Each item appears once with all its `support_origins` in argument order. A node walked is on the path when it reaches evidence by any way down, one that comes back through the selected node on a cycle included (SCCG 0.12.1's `scale-cycles-50`; #1397, L1b). Each list is nearest first, by the fewest links down, then in the argument's order, so a cut at `max_items` keeps the nearest (SCCG 0.12.0; #1397, L4). At an away goal, as V16 does, the path goes on from the goal it cites: the away goal, then that goal and what is below it in its module, as EV.1's trace does (built 5 December 2026, the modular plan's M6; kept by the user the same day, in line with V16's decision). At a module reference it goes on, as V16 does, from the goals the reference stands for (the modular plan's M8, decided by the user on 6 December 2026). At a contract reference it goes on, as V16 does, into the contract module it names: its top away goals, the away goals that support them, and the goals those cite (decided by the user on 6 December 2026, with the contracts plan's K2); at each away goal there, as V16 counts it, both to the goal it cites and to what supports it in the contract module. Whether the catalogue's evidence path reaches across modules is asked of SCCG in [issue #29](https://github.com/lasrod/safety-case-core-guidelines/issues/29); the packet follows whatever SCCG publishes. Those elements are the packet's, so V28 and V29 cover them too: the terms their texts use, and the findings and proposals on them. `undeveloped_elements` (SCCG 0.18.0): each claim and strategy below the starts marked undeveloped (R3, R39), supported or not; one marked to be supported by contract (R29) only while no contract supports it; not the starts, nor an away goal whose goal is here; a contract's support is followed to them whether or not a reference to it is drawn. Each is a `path_element` (SCCG 0.12.0): an away element or a reference carries `cites`, as V22, and, in a case whose nodes are in more than one module, `module`, the SACM id of the argument package or contract module that holds it, as V21 (#1397, L1) | Proposed (PK2) | "The elements on the path from the selected claim down to its evidence … in order from the claim" |
| V27a | `SUPPORTED_CLAIMS` | For evidence, follow support upwards through Strategies and incoming away Solutions to the first claim, away goals among them, challenge or justification on each branch. Each retained element lists in `via` every next step toward the evidence. A typed away Solution with a missing target can be reviewed locally and lists its citation in `unresolved_references`. Each claim or challenge ended at says in `other_evidence_ids` which other Solutions its `SupportedBy` lines reach directly, in argument order, those on a route to the selected evidence and on a defeated line left out: `[]` when there is none, cut at the catalogue's `max_items` for the field with `other_evidence_omitted` beside it, and absent for an away element or an unavailable citation, or where a neutral node is under it, as its support is not known here. Resolved away elements still refer the reviewer to the original (V14). | SCCG 0.14.0, the other evidence SCCG 0.15.0 (#1788) | SCCG migration guide, evidence reviews |
| V27b | `SIBLING_CLAIMS` | For a claim, the other claims, away goals among them, that the `SupportedBy` lines of each Strategy above it reach, as `strategy_id`, `element_id` and `text`, by Strategy and then claim in argument order. A pair is listed once; a defeated line makes no sibling, and a defeated sibling is marked `defeated` (V34). A sibling is not under review: its terms are looked up in the glossary, and its findings are not sent. None: `[]`, `empty` | SCCG 0.15.0 (#1788) | SCCG migration guide, claim review |
| V28 | `PROJECT_GLOSSARY` | Each term of the glossary that a text of the packet's elements, or a name sent beside it, uses (L1 to L4), as `term` (its value) and `definition`, `""` for a term with none (contract 4.0.0's `term`: a string; #1397, L2b) | Proposed (PK2) | "Each project term used in the reviewed elements, with its definition" |
| V29 | `CHANGE_HISTORY` | Sent in every packet, as every profile of SCCG 0.12.0 names it, in the profile's place for it (#1040; under 0.11.0, whose `context_review` did not name it, the application added it after the profile's packages, as optional; that addition went with G4 of the [SCCG 0.12.0 plan](../roadmap/sccg-0.12.md), and a test checks every profile names it). `prior_findings`: the review's findings on the packet's elements, but for those of the review the packet is read for: an agent's packet leaves out what its own af-mcp session filed in the review it is doing, which ends when it is saved (`save_review`) or a new review request starts, and a finding a person resolved or edited is a prior finding at once (decided by the user on 7 December 2026, ARCHITECTURE.md MF17, #804, #815; a person's packet has them all). A later review that finds a problem an open prior finding of the node in its pass already states cites it with `cite_finding` instead of filing it again (decided by the user on 7 December 2026; the mechanism proposed, MF18): the citation is kept on the finding, in the review, not in the packet, whose `prior_findings` keep SCCG's fields, `element_type` among them, the node's type when it was filed (SCCG 0.18.0, PK11); but a challenge's doubt and ending (CR4, CR7) and an agent's live word that a finding no longer applies (`no_longer_applies`: reason, when, reviewer, client; MF23, #832), each only where there is one, so that a later pass sees it before citing the finding; `proposal_history`: its proposals whose commands name one of them, with their status, commands and `summary`, the why its maker gave (AU8), or `""` where none was given (D7 of the [SCCG 0.12.0 plan](../roadmap/sccg-0.12.md)). `review_comments` and `baseline` have no carrier | Proposed (PK2) | `field_meanings`; a person's remark is a finding here (FI1). `prior_findings` are "Findings an earlier review, by a person or a tool, raised against the reviewed elements"; a tool fanning out over passes merges their findings after (tool contract, item 11), so another pass of the same review is not an earlier review. Where a review begins and ends is not SCCG's: MF17 records the user's decision. A node's open prior findings are what a later review cites or says no longer apply (MF18, MF23), and a pass with one open is not marked nothing found (AF-REVIEW-022), so no packet goes without them; SCCG's other profiles all name the package. The profiles read prior findings for whether a challenge "has already been raised and left unaddressed"; SCCG says nothing of how a tool reports one raised again: MF18 records the proposal |
| V30 | `USER_REVIEW_INTENT` | What the user typed, sent only when given, after the profile's packages and as optional: no profile of 0.11.0 or 0.12.0 names this package | Proposed (PK2) | The catalogue publishes the package; its profiles do not use it |
| V31 | `EVIDENCE_BASIS`, `STANDARD_LINKS` | No carrier: `not_implemented` | Proposed (PK2) | No SACM element of the case is decided for either |
| V33 | A confidence claim's assurance claim points | For a confidence claim drawn as a node, a goal of a confidence argument, in the local argument or a module of its own (W34's second choice), and for an ACP's description (R17), reviewed by its own packet too (V14). `element` reads a description too, marked `description`, with its `acp_of` as a node's; each `acps` entry says whether its claim is a description (AD1, AD2 of #847). Since SCCG 0.12.0 (#1397, L1) the package `CONFIDENCE_OF`, required in `claim_review` and `justification_review`, carries the same: `assurance_claim_points`, one for each `acp_of` entry, with `relationship_type`, `from`, `to` and `relationship`; `[]`, `empty`, for any other node. Until #1397's L2 the packet's `element` also carries `acp_of`, beside the node's id, identifier and role, for each assurance claim point that shows the node (E11): the relationship whose `metaClaim` names it, as `relationship` (its SACM id), `relationship_type` (`SupportedBy` or `InContextOf`, as V21 names a line) and `from` and `to`, the ends of the line the ACP is drawn on (the relationship's first, E11; through a Strategy, the line into it), in GSN's direction, each as an element of a list is. Absent for any other node. `element` gives the same as `acp_of`, with the kind as its lines name it. `PARENT` and `DIRECT_CONTEXT` stay as V21 to V23 read them: a confidence claim at the top of its argument has an `empty` parent. Its `INHERITED_CONTEXT` is walked up from each assurance claim point's `from` end, which SCCG 0.12.0's `through` lets stand in for a parent (V24). The line's ends, as `acp_of` names them, are elements of the packet, so V28 and V29 cover them too | Proposed (#805) | GSN v3 §1:5.1.1: an ACP indicates "that a confidence argument is associated with an assertion in a risk argument"; SACM 2.3 §11.10: `Assertion.metaClaim`, claims about the assertion (V9). The packet says which assertion, as both do. Neither makes the assertion the claim's parent, nor says what context a confidence argument inherits; and SCCG 0.11.0's `PARENT` is "the immediate parent claim, goal, strategy, or reasoning element", an element whose `element_type` is a `selectable_elements` name, which names no relationship or ACP. So it is not sent as `PARENT` or context, which the evidence does not settle: SCCG 0.11.0 named no package or field for it (raised as [lasrod/safety-case-core-guidelines#30](https://github.com/lasrod/safety-case-core-guidelines/issues/30), AD5 of #847); SCCG 0.12.0 answers with `CONFIDENCE_OF` (item type `assurance_claim_point`: `relationship_type`, `from`, `to`) and keeps `PARENT` empty at the top of a confidence argument (SCCG #52). Found in step 5's live review: four pass reviewers judged ACP2 of `assurance-forge-example.sacm.xmi` an orphan |
| V34 | A defeated node or line in a packet | A defeated node (R7), or an away element of one (DF7), keeps its kind's role and profile and is reviewed (DF10). The packet's `element` carries `defeated`, beside the node's id, identifier and role, as V33's `acp_of`, In a package's lists (`PARENT`, `CHILDREN`, `DIRECT_CONTEXT`, `INHERITED_CONTEXT`, `STRATEGY`, `strategy_context`, `EVIDENCE_PATH`) an element is marked `defeated` when its node is, and `line_defeated` when the line that puts it there is (E5a; for a parent, every line that puts the node under it, V21; for a Strategy, every line V25 lists it by), each sent beside the published fields as an away element's `away` is, as contract 4.0.0 allows an item fields of a tool's own. A Strategy itself is not defeated (no SACM carrier), but the line to it can be. A defeated line is not support: `EVIDENCE_PATH` does not go through one, as V16 does not | Proposed (G8 of the challenges plan, 9 December 2026) | GSN v3 §1:6.3.7: the defeated decorator "is applied to indicate that goal G1 is no longer valid"; MF15, an agent reads what the diagram shows. SCCG 0.11.0 names no field for defeat, as it names none for an away element |
| V40 | The `element_type` of a node drawn neutral | What the file states it is. A GSN Metamodel file's Context or AwayContext, kept whole (GM3): `GSN Context`; its Choice: `GSN Choice`. `Other`, with the type in `source_type` (a class as `{namespace}Name`, a tag's value as written but for spaces around it), when the file states one type and it is none of the six R1 draws: another notation's, or a GSN class such as an away goal that cites nothing; it is read from the class the element was read as, a subclass of its SACM class, or its `sacm.import.extensionType`. Else `Unknown`: no type stated (R7, R11, a citation not read), two that differ, or one of the six that R1 refused (AF-VIEW-001). A node drawn as a GSN element keeps that element's type, whatever else it records. A reference to a module the file does not hold is not drawn as a reference (R27), so it is typed as what it is drawn as | Decided by the user on 27 December 2026 (SCCG 0.16.0, contract 6.0.0) | SCCG 0.16.0 `element_types`: `Unknown`, "The source does not establish a type"; `Other`, "A known type without an SCCG mapping" |
| V41 | `CHALLENGES` | A row for each challenger and what it challenges: each counter relationship (E5, E6) whose target is the node, or a relationship the node is an end of; an away element's (R19, R25) with those of the element it repeats, the away element in `recorded_on`. One of the line from a challenger to a relationship is one of that challenger, with no `relationship`, and counts among the challenges of it. `relationship` names the relationship challenged by its kind and the two ends of a line of it, in GSN's direction; a relationship of several sources, or with a Strategy, is given as each line drawn of it. `resolution`: `answered` when its counter relationship, or every challenger that makes it, is declared `defeated` (DF3, DF4), the same for each of those that make one together (SCCG 0.20.0); `sustained` when what it is of is, and no other undefeated challenge of that is known; `open` when neither is, whatever replies to it; left out when several undefeated ones, one the view cannot place whole among them, are of what is defeated, and when two records of one challenge differ. A counter relationship is one challenge, however many challengers it names, and one challenger's challenges of one thing are one. Two relationships of one kind that join the same ends are one, with no `resolution` where the two do not stand alike (SCCG 0.20.0). One the view cannot place whole (AF-VIEW-009) is counted in `omitted` | Built 1 January 2027 for SCCG 0.19.0 (#2006), and for 0.20.0 (#2011) | SCCG 0.19.0 (contract 6.2.0) `CHALLENGES`, item types `challenge` and `challenged_relationship`; its upgrade guide, which answers [SCCG issue #129](https://github.com/lasrod/safety-case-core-guidelines/issues/129); conformance cases `challenge-standing`, `challenge-relationships` and `challenge-away-copy` |

### The rules decided in #493

#### R5: an axiomatic Claim is a Justification

The pure-SACM export rule gives Justification the declaration `axiomatic`
(mapping table, [M]), and no GSN element other than Justification is written
with it. GSN metamodel v2.2 §2.1 does say a Context may be "of type Axiomatic
Claim", but inside a GSN model v2.2 pins every declaration to `asserted`, so its
phrase names the kind of statement, not the literal, and a Context on a Claim
has no pure-SACM declaration (Context, [N]). The real case agrees: all 13
`axiomatic` Claims in `safety-case-sanitized-strict.sacm.xmi` are named `J_nnn`,
with the statement "Justification J_nnn". Eleven are reached by
`AssertedContext`, and two by nothing. That is one file, judged by its names.

The other readings:

- **Neutral, with a code**, as R11. Safe, but it would draw 13 neutral shapes in
  the one real case, where the file's intent is plain.
- **Justification, with an informational code** saying it could be a Context.
  It changes nothing drawn and puts a note on every Justification.
- **As the C++ application did.** An `axiomatic` Claim was a Justification only
  with its role tag or the legacy `justification` literal, otherwise a Goal, and
  a Context when an `AssertedContext` reached it. It drew the 11 justifications
  of the sanitized case as Context. That is not carried over.

#### R6: a Goal reached as context stays a Goal

A Claim declared `asserted` and reached only by `AssertedContext` is drawn as a
Goal with an `InContextOf` edge, which the well-formedness checks will report.
The C++ application drew it as Context. The rule rests on principle 1 and
D3: the declaration says Goal, and retyping it by its position would read more
into the file than it says. Nothing in a SACM 2.3 file can tell such a Goal
from a Context written as a Claim: under v2.2 both are declared `asserted`, and
R1 does not accept a Context recorded on a Claim. If a file that needs it turns
up, that is a new decision. No sample has the case.

#### R9: counter-evidence is a Solution

Decided by the user on 27 November 2026, for milestone 2, step 6. An
`ArtifactReference` that is the source of a counter `AssertedEvidence` the view
draws (E5), and is reached in no other way, is a Solution: counter-evidence.

- **GSN v3.** "GSN defines dialectic uses of the following core elements:
  Goal, Solution" (§1:6.2.2). Table 1:6-1: "A solution, (core element) can be
  used to present a reference to an evidence item that asserts a challenge to
  part of the argument", and §1:6.3.5 speaks of "Counter evidence (via a
  solution)". Counter-evidence is a Solution, not a kind of its own.
- **SACM.** The pair is the one SACM gives for evidence, `ArtifactReference`
  and `AssertedEvidence` (R9, §11.15), with `isCounter` set (§11.13): evidence
  against its target instead of for it. Nothing else in the file is read
  differently.
- **The C++ application** drew it as a Solution.
- **Until then** it was neutral by R11, which said only that it was not
  plainly evidence. Counter-evidence that is also reached as context, or an
  `ArtifactReference` that challenges by an `AssertedInference`, stays neutral.

#### R11: an ArtifactReference that is not plainly evidence or context

No sample reaches an `ArtifactReference` both by `AssertedEvidence` and by
`AssertedContext`. Twenty-two are reached by nothing: 20 in the sanitized case,
which were unconnected in its original too, and two in `sample.sacm.xmi`.
Drawing an unconnected reference as a Solution would show it as evidence, and as
a Context would show it as context; the file says neither. The neutral shape
keeps the element in view without claiming either.

#### T2 and T3: which text a node shows

The C++ application showed "identifier: name" with the statement below it
(`src/core/assurance_tree.cpp`). It took the text from the first description in
its first language (`src/sacm_adapter/case_projection.cpp`,
`MultiLangString::primary`): as the statement for a Claim or an
`ArgumentReasoning`, and as the description for other elements, which it showed
in the same place. A second language was shown on request. The rule keeps
that and puts the interface language first, so the Japanese text of
`oasc-ja.sacm.xmi` shows in a Japanese interface.

- A **name that repeats the identifier** is drawn once, as the identifier,
  and the Argument Navigator lists the node by its statement instead; a
  statement that repeats the name is drawn once, as the name. Files that
  copy the identifier into the name otherwise read "G1 / G1" (decided on
  1 December 2026, from trying the review packets sample).
- A **second description**, and any after it, is not drawn: the diagram
  draws the first alone (T3), and the 9 December rule puts a SACM-only fact
  in Element Properties, never as a new mark on the canvas. Element
  Properties shows each under the statement, labelled Description 2, 3 and
  on, in its languages as the statement is (LG1 to LG7), and edits it by
  W97 to W99. It stays a `description` of its element, where the file has
  it and in the file's order: it is not moved into a `Note`, a tagged value
  or the first description, and nothing joins it to the statement. Decided
  by the maintainer on 17 December 2026 (#1364), which settles this note,
  until then "where the note belongs is not decided".
  **Evidence.** The text of SACM 2.3 (formal/23-05-08, §8.6, p.19) gives a
  `ModelElement` "description: Description[0..1] (composition) - the
  description of the ModelElement"; its machine-readable model
  (ptc/22-03-13, `Base::ModelElement`) gives `description` the multiplicity
  `0..*`. libSACM follows the model (D-DESC-MULT): it reads, keeps and
  writes every description, a strict read reports nothing and a strict
  save is not refused, and its validation reports the text's bound as
  SACM-MULT-001 (`SACM-MULT-001/too-many`), a Warning (its SACM23-VAL-011),
  with the fix "merge them into one". Problems shows that warning for a
  node with two or more descriptions, one the person added included.
  Merging them is not done for the person: two descriptions joined into one
  say something the file did not (the rule against silently changing an
  argument). The disagreement is a defect of the specification, listed in
  [the gaps record](sacm-gsn-metamodel-gaps.md#defects-worth-reporting-regardless-of-v3).
  GSN v3 has no notation for a further description, so no GSN construct is
  mapped onto one: it is SACM's alone.
- **`sacm.import.name`**, where the C++ library kept a name's other languages,
  is not read as a name. libSACM keeps it as an ordinary tagged value and has not
  adopted the convention (its LIB-COMPAT-012). So in a Japanese interface the
  names in `oasc-ja` stay in English while their statements change.
- Choosing the diagram's language apart from the interface's is a later step.

#### T4: a term context shows its term

- **What SACM allows.** SACM 2.3 §11.9: an `ArtifactReference` has
  `referencedArtifactElement:Base::ArtifactElement[0..*]`, "a reference to a
  collection of ArtifactElements", and cites "artifacts that provide
  supporting evidence, context, or additional description within an argument
  structure". §10.2: "TerminologyElement extends Base::ArtifactElement, this
  implies that all elements in the Terminology package are artifacts"; a
  `Term` and an `Expression` are `TerminologyElement`s (§10.7, §10.9 to
  §10.11). §11.16: an `AssertedContext` declares "that the artifact cited by
  an ArtifactReference(s) provides the context for the interpretation and
  scoping of a Claim or ArgumentReasoning element". So a term as context is
  standard SACM, with no marker of the editor's own.
- **What GSN says.** GSN Community Standard v3 §1:2.3.5: "Where a context
  statement draws attention to explanatory contextual information (such as
  the definition of some term), this information shall be stated briefly".
  §2:5.5.1: where a vague word is used in a claim, "a context should be
  added, specifying the precise meaning".
- **Read, not copied.** A name or a definition copied into the context would
  go stale when the term is renamed or redefined; read from the term, it is
  shown as the term is now, in the interface language. The C++ application
  copied them, and marked the term's `AssertedContext` with a description of
  its own (`kVisibleTerminologyContextMarker`,
  `src/core/terminology_context_projection.cpp` on `cpp`, AF-ENG-011); T4
  needs no marker. Another tool reading the file sees an `ArtifactReference`
  with no text of its own, and shows the term by following its reference.
- **Each text on its own.** A name typed for the context replaces the term's
  name only; the definition is still the term's until a statement is typed
  too. Decided by the user on 29 November 2026: it shows more of what the
  file's reference says, and lets an author retitle a context without losing
  the definition.
- **Exactly one term.** A context that names several elements, or an `href`
  too, is about more than the term: its own text is all that can describe it.
- **The drawn text is the text.** A term's definition drawn as a context's
  statement is matched for terms as any statement is (L3, L4): the canvas
  underlines a term it uses, and Element Properties lists it. It is what the
  reader sees, and the term it uses is defined as anywhere else. A term with
  a name of spaces only is drawn with its value, as one with none.

### Multiplicity and optionality (R18, E13)

Decided with the [pattern plan](../roadmap/pattern-multiplicity.md) (PT2 to
PT5, PT8, PT11) and read and drawn since G2 (3 December 2026). The ball is
stored on the element at the line's lower end (PT2), because below a Strategy
one `AssertedInference` holds every premise, and a feature of the
relationship could not say which line is repeated. The element is abstract,
as GSN's uninstantiated mark (R13) says a class of instances is; the label is
an `ImplementationConstraint` of it (PT5), what its instances must satisfy
(§8.8); the tag says which ball, so a tool that ignores tagged values still
reads a pattern element and its rule.

**Where the label tag is.** The plan put the tag that marks the label on the
constraint itself. SACM 2.3 does not allow it: an `ImplementationConstraint`
is a `UtilityElement`, which extends `SACMElement`, not `ModelElement`, and
only a `ModelElement` holds tagged values (§8.6, §8.7). libSACM keeps a
`taggedValue` inside an `implementationConstraint` as preserved content and
reports it as SACM-XMI-003, an Error that a strict write refuses. So the tag
is on the element, beside the multiplicity tag, and names the constraint by
its id: `assuranceForge.gsn.multiplicity.label` = the constraint's `xmi:id`.
What the plan decided holds: the label is the constraint (PT5 a), drawn only
where a tag says there is a solid ball, never guessed from a constraint
another tool wrote, and the element's other constraints are kept and never
drawn as the label. Found when G2 was built; accepted by the user on 4
December 2026.

**The checks** (pattern plan PT12, built in G4 on 4 December 2026), in
`af-gsn` (`wellformed`), on what the view draws; nothing is reported at a
node drawn neutral:

| Code | Severity | Requirement | Reported |
|---|---|---|---|
| AF-GSN-011 | Information | GSN3-PAT-014 | A node that is uninstantiated (R13), or below a ball (R18): once per node. GSN v3 §1:3.1.3: pattern elements are "all removed, or instantiated, in the final, delivered, version of the argument"; the case may still be a pattern, so it is not an error. A choice (R37) is pattern notation too, once per choice (G5); an abstract relationship is no GSN element (AF-VIEW-005). Not raised in a pattern file (R24): a pattern is not the delivered argument (pattern templates plan, The checks) |
| AF-GSN-012 | Warning | GSN3-PAT-001 | A ball on a line to a node that is not uninstantiated: the element below a ball is a class of instances, which the mark says (PT6). A file this editor does not write (W55 marks it). Repaired in a pattern file by W54; in a case by removing the ball (W55's None), which adds no notation (W65) |
| AF-GSN-013 | Warning | GSN3-PAT-004 | A hollow ball whose element has a label tag naming one of its own implementation constraints: a hollow ball takes no label (Table 1:3-1). A label tag naming no constraint of the element is no label, and the view's AF-VIEW-018 reports it; a constraint no tag names is the element's own rule (PT5), and is not reported. Repaired in a pattern file by setting the hollow ball again (W55), which marks a concrete node; in a case by removing the label alone (W56 with an empty text), the ball and the mark left as the file has them (W65) |

### Away elements (R12, R19 to R23)

Decided with the [modular plan](../roadmap/modular-extension.md) (MX2 to MX5,
MX7 to MX11, MX14) and read and drawn since its M1 (4 December 2026), away
solutions and contexts since its M4 (5 December 2026). An away goal,
assumption or justification is a `Claim` of the citing module with
`isCitation` and a `citedElement` naming the element of the other module
(option A of the plan), declared `asCited` (§11.8), or as its kind, as the C++
application wrote it. An away solution or context is an `ArtifactReference`
of the citing module with `isCitation` and a `citedElement` (R25), with no
declaration, which an `ArtifactReference` does not have. It holds no text of its own: what is drawn is the cited
element's, read at every revision, so it is "an exact repetition" (Table
1:4-1) by construction and never goes stale. A file that gives it text keeps
it; the view does not draw it, and AF-GSN-015 warns when it differs (M5, "The
checks" below), its repair clearing that text (W95).

**What is repeated.** The cited element as the view draws it: an away goal is
the cited `Claim` drawn as a Goal, an away assumption an Assumption, an away
justification a Justification, whatever reaches them (R5, R6). A `Claim` the
view does not draw as one of these is not repeated by a `Claim` (R22). An
away solution is the cited `ArtifactReference` drawn as a Solution, an away
context one drawn as a Context (R25); an `ArtifactReference` citing a Claim,
or counter evidence, is no away element (R22). The kind is the cited
element's, however the away element is reached: an `ArtifactReference`
citing a Solution and reached as context is still an away solution, its line
drawn as the file says.

**The undeveloped mark** (the plan's open question, chosen with M1's
drawings and confirmed by the user on 4 December 2026). An away goal citing an undeveloped goal carries the diamond: with
`asCited` its state is the cited goal's (§11.8), and a compartment with no
mark would show the module's claim as supported when it is not. The away
goal is never developed in its own module (§1:4.3.2), so the mark there says
only what it says in the cited module. The uninstantiated mark is the away
element's own (R13): it is a pattern element of the citing module.

**Module identifiers** (MX5). The compartment of an away element, the A6 mark
of a node of another package in a package's diagram, and the `[package]` of an
assurance claim point's label (E11) name a module alike: its name, trimmed; its
id when it has none, or when another `ArgumentPackage` or
`ArgumentPackageInterface` of the file has the same name or has that name as
its id (which it may be named by). An away element citing through an interface names the interface, and one citing the element itself the package that holds it: the two forms mean the same (R20), and this is the only place they differ. "The module
identifier must uniquely identify an argument module" (GSN v2 §2.5.2.6, which
the C++ application cites for its `ArgumentPackageIdentifier`). Nothing is
stored.

**The compartment** (MX14) is drawn in `af-layout`'s one geometry, for the
canvas and the SVG export: GSN v3 Table 1:4-1's shapes, a Goal's rectangle
with a line across its lower part, and an Assumption's or a Justification's
semi-ellipse on a rectangle with its letter at the top right; below the line,
the miniature module symbol and the module identifier. The semi-ellipse is
drawn as the table's figure draws it: a shallow arch a quarter as high as it
is wide, its ends run straight down to the line (the "vertical extremes" the
table allows), the text in the body below it with its first lines raised into
the arch where it is wide enough, and the letter outside the arch at the top
right. An away solution is a semi-circle on a rectangle, its ends run
straight down to the line as the assumption's are and its text placed the same
way; of the widths a Solution's text is tried at, the one whose width and
height add up to least is drawn, as a Solution's smallest circle is. An away
context is a rectangle with its top corners rounded as a Context's are and its
bottom square, on the compartment. The symbol is
a folder in a light shade, outlined, as the figure's. A click on the
identifier opens the diagram of the package that holds the cited element,
with that element selected. In the whole case the away element and the
element it cites are two nodes: the file holds two elements.

**Identifiers** (MX11). An away element carries the cited element's
identifier, so AF-GSN-009 does not count it. Identifiers are unique per
module (§1:4.2.2) since M11: [Identifiers per
module](#identifiers-per-module-decided-2026-12-05).

**An away goal as context.** GSN v3 §1:4.3.8 and Table 1:4-2 let a goal be
in the context of an away goal ("goal-to-away_goal" under InContextOf), in
place of a justification, so AF-GSN-005 is not reported for an away goal
reached as context. A local Goal reached as context still is.

**What the editor does near one** (M3 and M4, "An away element added" below).
It adds one from the add menu (W60, W66), and keeps the citation's own
declaration as it is (R19's mark is the cited goal's):

- Nothing is added, moved or connected under it (W61, AF-EDIT-066), so W11
  never develops it.
- Its texts and W26's mark are refused (W62, AF-EDIT-067).
- What it cites is not removed while it cites it (W63, AF-EDIT-068).
- With an interface, it cites only what an interface publishes (W60,
  W66, AF-EDIT-073), and AF-GSN-016 warns of one that cites anything
  else (M7).
- W38's renumbering leaves an away element out, as AF-GSN-009 does.

- An away solution's location, version and date are the cited one's, set
  there (W45, W53, AF-EVID-001), and it is no row of the evidence register
  (V1: a citation is not evidence): the Solution it cites is, where it is.
  The CSE register pairs that Solution with the claim of the away
  solution's module through the away solution's line, marked as away
  (V32; the plan's MX20, built in its M5 on 5 December 2026). The
  evidence register lists what the Solution supports and challenges
  through each away solution, marked as away (V2), so a Solution
  supporting or challenging only through away solutions is not evidence
  for nothing (AF-REG-001).

SCCG gives an away element no role, so no profile, packet or pre-check
(V14, MX20): what it repeats is reviewed in its own module, and a packet
asked of it is refused with AF-REVIEW-021 naming the element it repeats
(the plan's M6). EV.1's evidence trace follows an away goal to the goal it
cites (V16), and into the module a module reference names (decided by the user on 6 December 2026), and so does a packet's `EVIDENCE_PATH` (V27). In another
node's packet an away element is typed as the element it repeats and
marked `away` (V20 onwards; the plan's M6). Nor is an away counter goal
reported as one with nothing under it (AF-GSN-037, which replaced the CSE
register's AF-REG-004, #1329): it is supported where it is cited from, and
nothing goes under it here.

**The checks** (the plan's "The codes", built in its M5 on 5 December 2026),
in `af-gsn` (`wellformed`), on what the view draws. Each names the
requirement of the kind of away element it is about, as the C++ application
did: GSN3-MOD-003 for an away goal, 004 an away solution, 005 an away
context, 006 an away assumption, 007 an away justification.

| Code | Severity | Reported |
|---|---|---|
| AF-GSN-014 | Error | Each `SupportedBy` or `InContextOf` line from an away element outside a contract module, once per line: GSN v3 §1:4.3.2, "decomposition needs to occur within the referenced argument module", and Table 1:4-2 lists lines from an away goal only in a contract module (MX8). A line from an away solution, context, assumption or justification is AF-GSN-002 or 003, which hold in a contract module too, so in practice this is an away goal's. A contract module is an `ArgumentPackageBinding` (the ContractModule row), drawn since the [contracts plan](../roadmap/modular-contracts.md)'s K1 (R30, CA5): the check leaves out an away element whose nearest module is one. An away element in a module that a contract module holds (§1:4.7.4) is that module's and is reported: proposed with K1, not decided. Nothing is reported at a neutral node. Repaired by removing the line (W37), as AF-GSN-002 is. An away goal citing an undeveloped goal is not also AF-GSN-010: its mark is the cited goal's, which W26 refuses to clear here (W62) |
| AF-GSN-015 | Warning | Once per away element whose own text, given in the file, differs from the element it cites (Table 1:4-1: "an exact repetition of the text of the referenced element", and its identifier; MX4): its `assuranceForge.gsn.identifier` tag against the cited identifier (T1), its name against the cited name (T2), and each value of its first statement against the cited statement as T3 reads it in that value's language. A cited term context with no name or statement of its own is drawn with its term's label and definition (T4), so those are what an away context repeats. A text that reads as nothing once trimmed is none, and space around a text is not read, so an away element as this editor writes it (W60, W66) is never reported; nor is its SACM id, which T1 falls back to. The same in every interface language. The problem's argument `differs` names which: `identifier`, `name`, `statement`. Repaired by clearing the away element's own text (W95, #742), which leaves what is drawn as it is |
| AF-GSN-016 | Warning | Once per away element citing a node that no interface publishes (R26), in a module some interface implements, at any depth (MX6 c), and once per one citing a node that is published, but not by the outermost module with an interface that holds the node and not the away element: what only a module inside that one publishes is seen there, not outside, until it is promoted (W107; decided by the maintainer on 27 December 2026, #1755). GSN v3 §2:9.6.7: "In case 4, an away-goal reference can only be made to a goal that exists in an interface that is directly visible to the module in which it is declared" (case 4 of §2:9.6.5: "An away-goal may be included"); §1:4.7.3, of a contract module: its references "must be made using away elements … and can only be made to elements that exist in module interfaces that have been made visible to it". Where the whole argument is shared, with no interface, §2:9.2.2: sharing it "enables any reader to make reference to any element of the argument, though the author can indicate which elements are intended to be referenced by application of the public decorator": the decorator then indicates intent and nothing is reported. The standard requires public elements only where interfaces are used, and the check says no more (followed on 6 December 2026, the user asking that the standard decide). An away element citing through an interface is never reported, since the interface publishes what it reads through to; nor one citing a node of a module with no interface, where anything may be cited. One read through to a linked file (SF3) is reported as that file's own interfaces say (SF4, #1755). The problem's argument `module` is the module identifier (MX5) of the module that does not publish it: the nearest with an interface when none does, else that outermost one. No repair: the module's author makes the element public (W67), or the citing argument cites something the module publishes; which one is not the editor's choice (built 5 December 2026, M7). In a contract module AF-GSN-024 is reported in its place ([Contract modules](#contract-modules-r30-r31); K1) |
| AF-GSN-036 | Warning | Once per away element outside a contract module that no `SupportedBy` or `InContextOf` line reaches, no challenge joins, at either end (W32), and no ACP names as its confidence Claim (E11): as the last line to it removed leaves it (W37), it stays, and repeats an element of another module where nothing uses it. Its repair removes it (W18), as Remove does; or it is connected again (W47, W96). Decided 17 December 2026 (#1324); a contract module's top away goal is joined to nothing by design (W72) |

### Module and contract references (R27, R28)

Decided with the [modular plan](../roadmap/modular-extension.md) (MX17, option
a) and read, drawn and added since its M8 (6 December 2026). A module
reference is an `ArtifactReference` of the referring module whose
`referencedArtifactElement` is exactly one `ArgumentPackage`; a contract
reference the same with one `ArgumentPackageBinding`. Either is reached by
`AssertedEvidence` (support) or `AssertedContext` (context), and both are read
before R9 and R10, so neither is drawn as a Solution or a Context.

**What is drawn** (Table 1:4-1). The module reference's rectangle with a tab
at its top left, the contract reference's with a tab at its top left and
another at its bottom right, in `af-layout`'s one geometry for the canvas and
the SVG export, held by `af_layout::check` (a tab that does not adjoin its
rectangle is reported). The identifier at the top is the module identifier of
what it names (MX5; for a binding, its name unless a module or another
contract has that name or id), the "{module Identifier}" of the table; below
it the reference's own statement, the "<module description>", which §2:5.2.6
asks a module element to carry. The editor writes none, and Element
Properties edits it as any statement. A click on a module reference's tab, or
on its module identifier, drawn as a link, opens the diagram of the module it
names, as the Case Explorer does; Element
Properties says which module and has Open module. A contract reference's
binding is not drawn (R15), so it does not open (AF-VIEW-022, said in
Element Properties instead of a link): the [contracts
plan](../roadmap/modular-contracts.md) makes it open its contract module
(CA8).

**Identifiers.** A reference carries its module's identifier, so two
references to one module share it: AF-GSN-009 does not count them, and W38
does not renumber them, as with away elements (MX11). Its own identifier is
not set (W69).

**What the editor does near one** (W68, W69). Nothing is added, moved,
connected or challenged under it (AF-EDIT-074); its identifier is refused
(AF-EDIT-075); a module it names is not removed (W59, AF-EDIT-062). It is
moved, and given a second parent, as a Solution is when it supports and as a
Context is when it is context: its relationship is kept, or a new one of the
same class made. A reference under no parent is not moved (AF-EDIT-049), as
whether it would support or be context cannot be told; a connection, which
says which, gives it its first (W47).

**The checks** (`af-gsn`, `wellformed`), each an error, naming GSN3-MOD-008
for a module reference and GSN3-MOD-009 for a contract reference:

| Code | Severity | Reported |
|---|---|---|
| AF-GSN-017 | Error | Each `SupportedBy` or `InContextOf` line from a module or contract reference, once per line: Table 1:4-2 lists no line from either, in any module, and Table 1:4-1 makes each stand for "the totality of the argument" of the module it names, developed there. Repaired by removing the line |
| AF-GSN-018 | Error | Each `InContextOf` line to a contract reference: Table 1:4-2 joins one by SupportedBy only ("goal-to-contract_reference"), where a module reference may be context too. Repaired by removing the line |
| AF-GSN-019 | Error | Once per module reference naming the argument package that holds it, at any depth, or one whose module references, held in it at any depth and by either join, lead back to such a package, at any length of chain: "the parent goal is supported by the entire argument made in the referenced argument module" (§1:4.3.7), which holds the parent goal, so the argument would support itself (GSN3-CORE-014's cycle, through a module). No repair: which module was meant is the author's |

A module reference that supports a Strategy is AF-GSN-006 (a Strategy is
supported only by Goals; Table 1:4-2 lists no strategy-to-module_reference
under SupportedBy). A module reference as context of a goal or a strategy is
not AF-GSN-005. "A module reference cannot be used within a contract module",
nor a contract reference (Table 1:4-1; the contracts plan's CA7): AF-GSN-021
reports one, since K1 ([Contract modules](#contract-modules-r30-r31) below).
The editor makes none there; its refusal waits for K2.

### To be supported by contract (R29, W70)

Decided with the [modular plan](../roadmap/modular-extension.md) (MX18, option
a) and read, drawn and set since its M9 (6 December 2026). A goal whose
support "is intended to be provided from an argument in another module linked
by an as-yet-undisclosed contract" (Table 1:4-1) is declared `needsSupport`,
as an undeveloped goal is (R3), and tagged
`assuranceForge.gsn.supportedByContract` = `true`. The two marks are
"mutually exclusive" (Table 1:4-1), so the one declaration slot holds either
and the tag says which: a tool that reads only SACM sees a claim that needs
support, which it is.

**What is drawn.** The contract module symbol in miniature, attached
centrally immediately below the goal where the diamond would be, unshaded as
the public decorator is (R26), in `af-layout`'s one geometry for the canvas
and the SVG export and held by `af_layout::check` (`ContractMisplaced`: one
mark, on a Goal, never beside the diamond, centred, its top tab on the
goal's bottom edge, the tabs adjoining the symbol and equal, inside the
node's bounds). Element Properties says the goal is to be supported by
contract.

**What reads it as undeveloped.** Everything that reads the undeveloped mark
as "deliberately left without support here" reads this one too, through
`Node::needs_support`: SCCG's EV.1 evidence trace (V16) and, for a counter
goal, AF-GSN-037 leave such a goal out (they replaced the CSE register's
AF-REG-004, #1329), and a review packet's
`undeveloped` field (V13, V20) is true for it. The agent's `element` and
`argument_tree` say `supported_by_contract`.

**What the editor does** (W70). The goal's menu marks it and clears the mark;
marking an undeveloped goal replaces its mark, and marking a goal to be
supported by contract undeveloped (W26) replaces this one. "The goal
requiring support, which is addressed via a contract, must not be decomposed
in its host module" (§1:4.3.2): a supported goal is not marked, and nothing
is added, moved or connected in support under a marked one (AF-EDIT-077);
context still is. A counter goal is not marked (AF-EDIT-078): no away goal
repeats one (MX7), so no contract module could take up its support.

**The check** (`af-gsn`, `wellformed`), an error under GSN3-MOD-013:

| Code | Severity | Reported |
|---|---|---|
| AF-GSN-020 | Error | Once per Goal R29 marks, not an away goal, that one or more `SupportedBy` lines leave, a contract reference's included: §1:4.3.2, "the goal requiring support, which is addressed via a contract, must not be decomposed in its host module". No repair: whether the mark or the support is wrong is the author's to say, and W70 clears the mark |

"This decorator cannot be used within a contract module" (Table 1:4-1; the
contracts plan's CA7): AF-GSN-022 reports one, since K1
([Contract modules](#contract-modules-r30-r31) below), and an away goal there
does not repeat it (R31). The editor marks nothing there; its refusal waits
for K2.

### Contract modules (R30, R31)

Decided with the [contracts plan](../roadmap/modular-contracts.md) (CA1, CA5
to CA7) and read and drawn since its K1 (6 December 2026). An
`ArgumentPackageBinding` is a contract module (R30): a diagram of its own,
opened from its Case Explorer row and from a contract reference naming it
(R28). It relates its participants, the interfaces of the modules it relates
(CA2, SACM 2.3 §11.5), through away elements citing what those interfaces
publish, and the lines between them (Table 1:4-2). An away goal in it does
not repeat the to-be-supported-by-contract mark (R31). It is made and edited
since K2 (6 December 2026): W71 to W74, and AF-EDIT-079 to 085 for what the
editor refuses there.

**The checks** (`af-gsn`, `wellformed`), each a GSN check in a file (CA7):

| Code | Severity | Reported |
|---|---|---|
| AF-GSN-021 | Error | Once per module or contract reference (R27, R28) in a contract module: "A module reference cannot be used within a contract module" (Table 1:4-1), nor a contract reference (CA7). Under GSN3-MOD-008 for a module reference and GSN3-MOD-009 for a contract reference. No repair |
| AF-GSN-022 | Error | Once per Goal in a contract module that R29 marks: the decorator "cannot be used within a contract module" (Table 1:4-1, page 35), GSN3-MOD-013. An away goal there does not repeat the mark (R31), so this is a goal of the contract's own, which libSACM's SACM-PKG-001 reports too (CA4). No repair: W70 clears the mark |
| AF-GSN-023 | Error | Once per node of a contract module that an interface publishes (R26): a contract module "does not have a module interface of its own and cannot publish public elements" (§1:4.7.3), GSN3-MOD-012. No repair |
| AF-GSN-024 | Warning | Once per away element in a contract module citing an element that no participant publishes: §1:4.7.3, references "can only be made to elements that exist in module interfaces that have been made visible to it" (CA6). Accepted: a citation through a participant interface (R20); one of an element a participant interface publishes (R26); and one of an element held by a participant that is an `ArgumentPackage`: one the participant's own interface publishes, not one only a module inside it does, or, where it has no interface, one that AF-GSN-016 lets be cited in it. Under the requirement of the away element's kind, GSN3-MOD-003 to 007, as AF-GSN-014 to 016. Reported in place of AF-GSN-016 in a contract module. No repair |

The four codes, their numbers and severities, AF-GSN-024 as a whole and what
it accepts, AF-GSN-023 not reporting an interface that implements a binding,
and no repair for any are proposed with K1, not decided.

### Support between modules (CA12, K4)

Decided with the [contracts plan](../roadmap/modular-contracts.md) (CA12, and
the codes table's contract check) and built with its K4 (6 December 2026). A
module may support another and be supported by it, "provided that this does
not create circularity within the argument established by the composed
argument modules" (§1:4.5.2); "this is acceptable providing it does not form
a circularity in the argument e.g. if it involves separate branches in the
argument" (§2:9.4.2, step 1). In a contract module "the top away goal is used
to reference a goal that is 'supported by contract' in its local module, i.e.
it is explicitly not supported elsewhere than in the contract" (§2:9.4.3), and
"the goal requiring support, which is addressed via a contract, must not be
decomposed in its host module" (§1:4.3.2). Nothing is stored: both are read
off the whole case's view.

**Support followed between modules.** In the direction of support, each node
once: a `SupportedBy` line; an away element to the element it cites, read
through interface citations (R20, MX9); a module or contract reference to the
goals it stands for (`referenced_goals`: those its module's interface
publishes, else its top goals; a contract module's top away goals, as K2's
evidence trace follows them); and a contract module's top away goal, the
away goal no node of it supports, reached from the goal it cites, which the
contract supports (§2:9.4.3; CA10 reads it so for the architecture view),
where every other away goal is supported by the goal it cites. A module
reference that AF-GSN-019 reports is not followed: the circle it makes is
that code's.

**The checks** (`af-gsn`, `wellformed`), errors under GSN3-MOD-014 (the
conformance matrix's cross-module contract and dependency rules, circular
module dependency among them):

| Code | Severity | Reported |
|---|---|---|
| AF-GSN-025 | Error | Once per set of nodes that support each other in a circle, followed as above, when a citation or a reference joins two of them, so that a circle goes through it (CA12). A circle of `SupportedBy` lines alone is AF-GSN-001's, and stays that code's only; a set holding one and a circle through another module besides has both. Its elements are the set's nodes that are neither away elements nor references, which repeat or stand for others on it, in document order (every node when none is left), shown as the whole case shows them (`[Module]G1`, MX22). Two modules that support each other through separate branches are no circle. No repair |
| AF-GSN-026 | Error | Once per Goal and contract module whose top away goal cites it, the top away goal having something of the contract module under it, the Goal a `SupportedBy` line leaves for anything but a contract reference naming that contract module: such a reference stands for that contract's support, not its own module's (`contract.sacm.xmi` holds its goal so); one naming another contract is support elsewhere than in the contract (§2:9.4.3). A top away goal with nothing under it is not counted: it may be a lower away goal not yet joined, and decomposed it refers to a goal requiring support (§1:4.3.2). A Goal R29 marks is AF-GSN-020's, which counts every line. Its elements: the Goal, then the top away goal; its argument `contract`, the contract module's identifier (R28). No repair |

Proposed with K4, not decided: the two codes, their numbers, severities and
requirement; a contract module's top away goal read as reached from the goal
it cites, and every other away goal of a contract module as supported by the
goal it cites; a module reference AF-GSN-019 reports not followed; the
elements of AF-GSN-025 being the nodes that are neither away elements nor
references, every node of a set when none is left; a set with an in-package
circle and a circle through another module reported by both codes; AF-GSN-026
not counting a contract reference naming that contract as support in its
module, nor a top away goal with nothing under it, leaving a marked
Goal to AF-GSN-020, and attached to the Goal, then the top away goal, with the
contract's identifier as an argument; no repair for either.

### The architecture view (CA9 to CA11, K3)

Decided with the [contracts plan](../roadmap/modular-contracts.md) (CA9 to
CA11, CA13) and built with its K3 (6 December 2026). It has no SACM 2.3 class
(gap row 11) and needs none: it is derived from the document at each request
and stored nowhere, read-only, every change made in an argument view
(§1:4.5.1: a module relationship summarises the element relationships under
it). `af_gsn::architecture` reads it from the document's GSN view:

- **Symbols** (CA9, Table 1:4-3). The whole case's view draws the modules
  held in no module: each `ArgumentPackage` the view draws and each contract
  module (R30). A module of modules' view (R32) draws the modules it holds.
  A module symbol carries its module identifier (MX5) and its description
  (T3); a contract symbol is drawn in the full form, with both tabs.
- **Relationships** (CA10, Table 1:4-4). Each `SupportedBy` or `InContextOf`
  line of the view whose two ends are in different symbols at the level
  shown counts for the symbols that hold them: to an away element, for the
  symbol of the element it cites (R12, R20: directly or through an
  interface, MX9); to a node of another module, directly (MX12); to a module
  or contract reference (R27, R28), for the module or contract it names.
  Through a contract module: its top away goals' cited goals support the
  contract, and the contract supports or is in the context of what its other
  away elements cite. Between two symbols one line is drawn, its heads
  saying what runs each way: a filled head for support
  (ModuleSupportedBy), a hollow one for context (ModuleInContextOf), two
  open heads for both (composite), at either end. A line under an
  assurance claim point's confidence argument is not one of them (Table
  1:4-4 defines support and context only).
- **Interface connectors** (CA11, Table 1:4-3, §1:4.5.5). Where a
  relationship goes through an interface citation, a connector on the end
  whose symbol that interface implements, labelled with the interface's
  identifier; none where it does not.

What a symbol opens (CA13): its module's argument view; a module of modules'
architecture view; a contract module's diagram. `af-layout` lays it out
(`layout_architecture`), one geometry for the canvas and the export, and
`af_layout::check` holds its connectors (`connectors_misplaced`).

Proposed with K3, not decided: one line per pair of symbols with a connector
at each end a relationship of it goes through, one connector naming every
interface the end goes through, so the line meets it; a connector only for an
interface that implements the symbol at that end, so a held module's
interface is not drawn on its holder; in a module of modules' view, a
relationship with a module outside it not drawn; a contract reference read
as support to the contract module; the composite as two open heads.

### The contract table (CA14, K5)

Decided with the [contracts plan](../roadmap/modular-contracts.md) (CA14) and
built with its K5 (7 December 2026). GSN v3 §1:4.7.1 allows a contract "in
textual form (e.g. as a table)", and Table 2:9-1 gives the table's four parts,
on which §2:9.4.2's steps are performed. SACM 2.3 has no class for it and
needs none: like the architecture view it is derived from a contract module
(R30) at each request, stored nowhere and edited nowhere, every change made in
the contract module's diagram or its participants'. `af_gsn::contract_table`
reads it from the document and its GSN view, each part as below. An element
is named as the away element that repeats it draws it (MX3: the cited
element's kind, identifier and text), with the module that declares it: the participant module holding it at any
depth, else the argument package holding it. "Required by" and "Addressed by"
name instead the participant whose interface it is cited through, where one is
(W72, #1771), which need not declare it.

| Part of Table 2:9-1 | Read from SACM 2.3 |
|---|---|
| **Participant Modules**: "Module A {interface x}" | Each `participantPackage` of the `ArgumentPackageBinding`, in the file's order (CA2): an `ArgumentPackageInterface` with the `ArgumentPackage` it `implements`, or an `ArgumentPackage` a file names itself (§11.5's OCL asks for interfaces), with its module identifier (MX5) |
| **Goals Matched**, "Goal", "Required by" | Each away goal (R19) of the contract module with an away goal under it, and each that no away goal of the contract addresses, the top away goal of §2:9.4.3 (one under a Strategy or a goal of the contract's own too): the goal it cites through the interface (R20), and the participant it is cited through, else the module declaring it |
| **Goals Matched**, "Addressed by", "Goal" | For that away goal, each nearest away goal under it by `SupportedBy` lines of the contract module, followed through what is no away goal (a Strategy, an `AssertedInference`'s `ArgumentReasoning`, or a goal of the contract's own a file may hold, CA4, CA5): what it cites, and its module. One row for each pair. An away goal that no away goal addresses and under which none is found has one row with none (step 1: "full or partial support"), unless the contract gives it evidence: an away solution under it, followed the same way, matches no goal, so it has no row, and the solution is held consistent as its evidence. A lower away goal with none under it is no goal requiring support |
| **Context and Solutions held to be consistent**: "Context", "Evidence" | The contract module's away contexts, assumptions and justifications (R19, R25: Table 1:4-2's away_goal-to-away_context, -assumption and -justification), then its away solutions: what each cites, its module, and the away goals of the contract it is context of or evidence for: the nearest above it by its `AssertedContext` or `AssertedEvidence`, followed up through what is no away goal, as the matching follows support down. Only what the contract cites is held consistent by it: a context in scope of a matched goal in its own module that the contract does not cite (step 2's "inherited" context) is not listed |
| **Resolved Away element references between participant modules**: "Cross Referenced element", "Declared in (owner)", "Referenced from" | Each away element held in one participant module (at any depth) citing an element held in another (not in a contract module): the element cited, the participant module holding it, the participant module holding the away element. "Resolved" (step 3: checked "against the published module interface"): a participant interface of the contract publishes it, as AF-GSN-024 counts what a contract may cite (CA6). AF-GSN-016 reports the away element when no interface of the module publishes the element; one that only an interface outside the contract publishes is not resolved here, and AF-GSN-016 does not report it |

Step 4, the sufficiency of the support, is the reader's judgement on what the
table shows; the table names no problem of its own. A file's binding that R15
keeps out (AF-VIEW-022) has no table, as it has no diagram.

The application shows it in place of the contract module's diagram, by a
Diagram | Table choice beside the zoom controls when a contract module is
shown; a row opens its element in the diagram. An agent reads every contract
module's table in `case_overview` (`contracts`, CA15).

Chosen with K5, and decided by the user on 7 December 2026 (accepted as
proposed): the table in place of the diagram, chosen
beside the zoom controls, and the diagram again when another package is
shown; a match followed through what is no away goal; a lower away goal with
nothing under it not listed as needing support; only what the contract cites
held consistent, solutions after context, each for the nearest away goals above it; an away goal the contract gives evidence alone not listed as not addressed; the references between
participants only, not the contract's own; "Resolved" as AF-GSN-024 counts
it; the goals nothing addresses and the references not published counted in
the parts' titles; `case_overview` carrying the tables and the architecture
views; the SVG export and the interactive page not carrying the table yet
(a contract module's second view in the interactive page stays a possible
later step).

### Codes

Each carries the id of the element or relationship as an argument.

| Code | Meaning |
|---|---|
| AF-VIEW-001 | A recorded GSN type was not used: it disagrees with the element, or names a type this step does not draw |
| AF-VIEW-002 | A Claim's declaration leaves its GSN type unknown: `asCited` without being a citation, or `defeated` with neither a record of the declaration it replaced nor a recorded type (R7). Narrowed on 9 December 2026 from every defeated Claim (DF3) |
| AF-VIEW-003 | An `ArtifactReference` is neither plainly evidence nor plainly context |
| AF-VIEW-004 | A citation that is not an away element: of an element of its own argument package, or a cited relationship (E9). Narrowed on 4 December 2026 from "a citation, drawn neutral until modules", and on 5 December 2026 from also "a citation of a Solution or a Context", read since by R25 |
| AF-VIEW-005 | An abstract (uninstantiated) relationship, whose line the diagram does not mark (R13). Retired for nodes on 3 December 2026: a node's mark is drawn |
| AF-VIEW-006 | An element kind this step does not draw |
| AF-VIEW-007 | Retired on 21 November 2026, and no longer sent. It said a counter relationship was drawn neutral; a counter relationship is drawn as a challenge (E5) |
| AF-VIEW-008 | A relationship's declaration is not drawn |
| AF-VIEW-009 | A relationship end, or an inference's reasoning, that cannot be placed |
| AF-VIEW-010 | A relationship between artifacts, not drawn |
| AF-VIEW-011 | Retired on 9 December 2026, and no longer sent. It said a defeated relationship was drawn neutral; one is drawn as E1 to E5 give it, with the cross (E5a, DF4) |
| AF-VIEW-012 | An assertion's `metaClaim` link is not drawn |
| AF-VIEW-013 | A Strategy's `structure` link is not drawn |
| AF-VIEW-014 | The place a Strategy holds for its first Goal, which is not drawn (R16) |
| AF-VIEW-015 | A confidence Claim that an ACP shows as its description, not drawn as a node (R17) |
| AF-VIEW-016 | A multiplicity tag that is not drawn: its value is not `many` or `optional`, or no `SupportedBy` or `InContextOf` line reaches its element (R18) |
| AF-VIEW-017 | A multiplicity tag on an element several `SupportedBy` or `InContextOf` lines reach: which line it decorates cannot be told, so no ball is drawn (R18) |
| AF-VIEW-018 | A multiplicity label tag that is not drawn: no solid ball is drawn for the element, or the tag names no one implementation constraint of it with text to show (R18) |
| AF-VIEW-019 | A citation that is no away element: it names nothing, an element the view does not draw, an element of a kind no away element repeats, an ordinary away element, or a chain of interface citations that returns, goes through more than 100 interfaces (FL2 of the threat model) or leaves the package it publishes (R22) |
| AF-VIEW-020 | A citation of an element of another file, by `href`, which is not read here: the user has not chosen to read the file in this opening, the reference is not relative to the case's folder, or it is made by an interface citation of this file or from within a linked file (R21) |
| AF-VIEW-021 | A citation whose declaration is neither `asCited` nor the kind of the element it cites (R23) |
| AF-VIEW-022 | A contract reference, drawn; the contract module it names, an `ArgumentPackageBinding` held in an `ArgumentPackageInterface`, an `AssuranceCasePackageInterface` or an `AssuranceCasePackageBinding`, is not drawn (R15), so it does not open (R28). Narrowed with K1: a binding anywhere else is drawn (R30) and opens |
| AF-VIEW-023 | A to-be-supported-by-contract tag that is not drawn: its element is not drawn as a Goal declared `needsSupport`, it is a counter goal, or a value of the tag is not `true`. The tag is kept as the file has it (R29) |
| AF-VIEW-024 | A role tag `assuranceForge.gsn.role` = `Choice` on an element not drawn as a choice: it is not an `ArgumentReasoning` drawn as a Strategy, or another role tag of it says something else. It is drawn by the other rules, the tag kept (R37) |
| AF-VIEW-025 | A choice's `upperBound` or `lowerBound` tags are not what its label says (R37): drawn with its label, the tags kept |
| AF-VIEW-026 | A citation by `href` of an element of a linked file that was tried and could not be read: not there, outside the folders allowed, not readable, or not SACM 2.3 (R21; module files plan SF3) |
| AF-VIEW-027 | A citation by `href` of an id the linked file, read, does not hold (R21; module files plan SF3) |
| AF-VIEW-028 | A GSN Metamodel Context, which has no SACM 2.3 class (mapping table, `[N]`): kept as preserved content, drawn neutral with its text (GSN Metamodel files plan GM3, GF-1) |
| AF-VIEW-029 | A GSN Metamodel Choice, which has no SACM 2.3 class (`[G]`): drawn neutral with its text, not as the choice R37 reads (GM3, GF-1) |
| AF-VIEW-030 | A GSN Metamodel AwayContext, whose SACM class is contested (`[G]`): drawn neutral with its text (GM3, GF-1) |
| AF-VIEW-031 | An undeveloped tag that is not drawn: its element is not drawn as a Strategy, or a value of the tag is not `true`. The tag is kept as the file has it (R39) |

## Writing GSN as SACM

How the editor adds an element, and changes a node's text (W15 to W17
below): the inverse of the reading rules above, so
that what is added reads back, by R2 to R11 and E1 to E4, as the kind chosen,
joined to its parent as chosen. `af-gsn` (`commands`) applies these rules;
each add is one `sacm::edit::batch`, applied all or not at all. Decided on
21 November 2026 for milestone 2, step 1 (issue #512).

What may be added where follows GSN v3 Core. Its permitted `SupportedBy`
connections are goal-to-goal, goal-to-strategy, goal-to-solution and
strategy-to-goal: a Goal is supported by a Goal, a Strategy or a Solution, and
a Strategy only by Goals. `InContextOf` runs from a Goal or a Strategy to a
Context, an Assumption or a Justification; a Solution, a Context, an
Assumption and a Justification are leaves. Until 25 November 2026 this record
said a Strategy could also be supported by a Strategy or a Solution, as the
C++ application's rule (`CanAddChildElement`) and its conformance record
(GSN3-CORE-015) did; the standard does not allow either (W13, W14).

| Rule | Added | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W1 | Goal under a Goal | `CreateClaim` (asserted); `CreateAssertedInference` from the new claim to the goal, one for each Goal added | Decided; kept on 24 December 2026 (#1633) | R2, [E2](#e2-a-goals-inferences-are-read-together) |
| W2 | Strategy under a Goal | `CreateArgumentReasoning`; `CreateClaim` (asserted, no identifier) with `CreateTaggedValue` `assuranceForge.gsn.placeholder` = `subGoal`, the place of its first Goal, which R16 does not draw; `CreateAssertedInference` from that Claim to the goal, with the Strategy as `reasoning` | Decided on 25 November 2026 (it was: the Strategy with its first sub-goal) | R8, R16, E1; [W2](#w2-a-strategy-is-added-alone) below |
| W3 | Goal under a Strategy | `CreateClaim` (asserted); `AddReference` of it to the `source` of the one inference whose `reasoning` is the Strategy and that E1 draws. With no such inference, or several, it is not offered (AF-EDIT-004). When that inference's one source is the place R16 does not draw, that Claim becomes the Goal: `DeleteElement` of its placeholder tag, and `CreateTaggedValue` of its identifier (W10). Otherwise the Goal is a premise added to the inference, refused as W25 refuses one (#937): when it is defeated (AF-EDIT-116), when anything refers to it or it has a `metaClaim` (AF-EDIT-015), and when it is declared other than `asserted`, abstract or cited (AF-EDIT-015). A Goal added under a choice (W83) and an away goal under a Strategy (W60) are refused so too. An inference that takes the Goal keeps its description, written for the premises it had, as W25 keeps one; the add menu lists it (`Choice::described`, `AwayChoice::described`) and the status line names the node it supports, as a move says it (#944) | Decided; the refusal of a declared, abstract or cited inference is **proposed** (#937, 9 December 2026), as W18's is | E1: one Strategy's premises are one inference's sources; W2. #937: "A and B support C", declared `assumed`, is not "A, B and D support C" |
| W4 | Solution under a Goal | `CreateArtifactReference`; `CreateAssertedEvidence` from it to the goal | Decided | R9 |
| W5 | Context under a Goal or a Strategy | `CreateArtifactReference`; `CreateAssertedContext` from it to the node | Decided | R10, E4. A Context could also be a Claim ("Context — undecidable by design" above); the editor writes the form R10 reads, an `ArtifactReference`, and a GSN Metamodel file's Context is imported so (GF-2; decided by the maintainer on 13 December 2026) |
| W6 | Assumption under a Goal or a Strategy | `CreateClaim`, then `SetAssertionDeclaration` `assumed`; `CreateAssertedContext` from it to the node | Decided | R4, E4 |
| W7 | Justification under a Goal or a Strategy | `CreateClaim`, then `SetAssertionDeclaration` `axiomatic`; `CreateAssertedContext` from it to the node | Decided | R5, E4. No `assuranceForge.gsn.role` tag: R5 reads the declaration alone |
| W8 | A top-level Goal (from the empty canvas) | `CreateClaim` (asserted), reached by nothing | Decided | R2 |
| W9 | Where the new elements go | The `ArgumentPackage` that holds the node, at any depth; a top-level Goal into the `ArgumentPackage` whose diagram is shown (ACP plan A5), or with the whole case shown into the first `ArgumentPackage` in document order that holds no argument package (R32; amended with M10). With none, the add is not offered (AF-EDIT-005); into a package that holds modules it is refused (W76, AF-EDIT-086) | Decided | The C++ application's `apply_add_child` |
| W10 | Its identifier | `CreateTaggedValue` `assuranceForge.gsn.identifier` on each new node: the kind's prefix (G, S, Sn, C, A, J) and the lowest number above every identifier in the file with that prefix and digits only after it: a drawn node's, and every element's tagged identifier and SACM id, drawn or not, of every module, so the editor makes no duplicate itself though each module has its own namespace (MX22); after one that ends in the largest number the program holds (18446744073709551615), the lowest number no identifier in the file has | Decided | T1; C++ capability AF-GSN-015; modular plan MX22 (b) |
| W11 | Support under an undeveloped Goal | Also `SetAssertionDeclaration` `asserted` on the goal, in the same batch. The diagram then shows the goal developed; since 25 November 2026 the menu lists the kinds with no notes and does not say so beforehand | Decided | R3; GSN well-formedness: an undeveloped element has no `SupportedBy` children |
| W12 | Name and statement | An empty `name` on every new element and relationship, and no `description`: SACM requires a name (§8.6) and libSACM accepts an empty one. The text is the author's, so the editor invents none | Decided | §8.6 `name:LangString[1]` |
| W13 | A Solution under a Strategy | Not offered (AF-EDIT-003) | Decided on 25 November 2026 | GSN does not allow it: a Strategy is supported only by Goals (strategy-to-goal). A file that holds one is drawn as it says (R8, E8) |
| W14 | A Strategy under a Strategy | Not offered (AF-EDIT-003) | Decided on 25 November 2026 | As W13 |

No vendor tag records a GSN type: each kind is told by the reading rules from
standard SACM alone.

### Changing a node's text

How Element Properties changes a node's identifier, name and statement: the
inverse of T1 to T3, so that the text given reads back as given. `af-gsn`
(`commands::set_text`) applies these rules; each change is one
`sacm::edit::batch` and one undo step. The SACM id (`xmi:id`) is never
changed: relationships name it. Decided on 24 November 2026.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W15 | Identifier | Without the space around it. With an `assuranceForge.gsn.identifier` tagged value: `SetContent` on it, replacing the content of its first value, the one T1 reads, and keeping any others. With none: `CreateTaggedValue`, as W10. An empty identifier is refused (AF-EDIT-012): T1 would read it back as the SACM id. One another element of the node's module has is refused (AF-EDIT-013), counted as W10 counts but within that module (MX22): a drawn node's identifier, and every element's tagged identifier and SACM id, drawn or not, held in the same module nearest them. Another module's, and an element held in no argument package, are not counted | Decided | T1, W10. GSN v3 identifies each element uniquely within its module (§1:4.2.2); a file may be read with duplicates, but the editor makes no new one in a module |
| W16 | Name | `SetName`, its content replaced, with the language chosen (LG6): English, the case's second language (LG4), or the language the name has (empty for none, which an agent may give; Element Properties offers a name with none as English, #1307), which Element Properties offers while neither of the two is chosen. The name takes the language chosen: a `lang` of the same primary subtag is kept (`en-GB` written in `en`), any other replaced, an empty one removed. The text and its language are one command and one undo step; the same text with another language re-tags the name. Another language is refused (AF-EDIT-127). Its `xmi:id` stays. Where no language is chosen (a module renamed, W58; a category or the case renamed by a command that names none, W42, W93) the name keeps its `lang`, and a name written where there was none (no `lang` and no content, as W12 leaves a new element) is tagged `en`; a name the application gives by itself, in the interface's words, is tagged with the interface's language instead (W40, W45, W51); so does the page's name written in no language, until it offers the two (LG2). An empty text over a name with no content changes nothing. An empty name is allowed | Decided; the language of a name given by the application decided by the maintainer on 26 December 2026 (#1772); the language chosen decided by the maintainer on 13 December 2026 (LG6 of [the languages plan](../roadmap/languages.md), option (b), #837), replacing "its `lang` kept", which left a Japanese name tagged `en` | T2; W12: SACM requires a name (§8.6) and libSACM accepts an empty one. §8.6 gives a name one `LangString`, so it holds one language, and §8.3 makes its `lang` "the language used in the string": a name written in Japanese and kept `lang="en"` says something false. `crates/af-gsn/tests/set_text.rs` (`lg6_a_name_takes_the_language_chosen_and_the_same_text_is_re_tagged`, `issue_837_a_japanese_edit_of_an_english_case_keeps_the_english`), `crates/af-api/tests/languages.rs` (Undo brings the English name back) |
| W17 | Statement | In the first `description`, in the language chosen, English or the case's second language (LG2, LG4; another refused, AF-EDIT-127): `SetContent` writing the value shown in it, that is, of those that read as something, the one whose `lang` is that language (ignoring case), else the first whose primary subtag is its (`en-GB` written in `en`, though an empty `en` is beside it, #1772); in English, else the value with no language read as English (#1307: with no value tagged English, the first with no `lang`, or `lang=""`, that holds a text and is not an `ExpressionLangString`), which then takes the language; else, of those that read as nothing, the one so tagged; else the first value with no `lang` that reads as nothing (a value W12 left empty), which takes the language; else a new value tagged with the language, added after the others (LG1). Every other value is kept as it is, with its `lang`: a value in another language, and a value with no `lang` that holds a text and is not the one read as English, is never written into; reading one changes nothing. With no `description`: `CreateDescription` with one value tagged with the language; an empty statement then makes nothing. An empty text removes the value in the language, of those that read as something, leaving no empty value (#1307): `SetContent` of the others, or, where it was the last, `DeleteElement` of the `description`, with W94's rule for value ids and the refusal of what metadata or a part names (AF-EDIT-089, AF-EDIT-015); it changes nothing where the language has none, and an emptied statement reads back by T3 from what the file still holds. The last value is not removed while further descriptions follow the first (AF-EDIT-138, #1364): its description deleted, the next would become the statement T3 reads and the diagram draws. A value in the language that is an `ExpressionLangString` is refused (AF-EDIT-014); a text in another language is added beside it, the term kept | Decided; LG1 decided by the maintainer on 13 December 2026 ([the languages plan](../roadmap/languages.md), #837), replacing "the value T3 reads for the interface language", which replaced the English when the interface was in Japanese and kept the Japanese text tagged `en`. An untagged text read and written as English decided by the maintainer on 15 December 2026 (#1307), replacing "never written into" for it: the file is not changed until the text is edited. A cleared field removing its value decided by the maintainer on 15 December 2026 (#1307, item 1), replacing "empties the value": SACM holds no empty value meant as none | T3. SACM 2.3 §8.3: a `LangString` has `lang: String[0..1]`, "the language used in the string"; §8.5: a `MultiLangString` holds `value: LangString[1..*]`, each value's `lang` unique: writing into the value of the language edited, or adding one, keeps each language once and each tag truthful; replacing the value shown kept neither. Mislabelled files are read as they are (LG8): a text's origin cannot be told from the file. `crates/af-gsn/tests/set_text.rs` (`lg1_a_statement_in_a_language_it_does_not_hold_is_added_beside_the_others`, `issue_1307_a_value_with_no_language_is_edited_as_english_and_only_then_tagged`, `issue_837_a_japanese_edit_of_an_english_case_keeps_the_english`), `crates/af-terms/src/text.rs` (`lg1_a_text_is_written_into_its_language_or_added`) |
| W94 | A statement's text said to be in another language, or removed | **Where:** the first `description` of a node the view draws (AF-EDIT-011 otherwise), not a choice's (AF-EDIT-114) nor an away element's (AF-EDIT-067). **Which value:** named by its `lang` as W17 finds one (`from`); an empty `from` names the first value with no `lang` that is not the one read as English (#1307), and with none, AF-EDIT-134. **Re-tag** (`setStatementLanguage`): `to` is English or the case's second language (AF-EDIT-127 otherwise). The value takes the tag `to`, in its place, its content kept; where `to` holds a value already (W17's match), `whenHeld` says what happens: `refuse` (AF-EDIT-135), `swap` (that value takes the moved one's tag, or none where it had none), or `replace` (that value is removed, the moved one in its place). One `SetContent` of the `description`'s values, one undo step; a value that is an `ExpressionLangString` is refused (AF-EDIT-014). **Remove** (`removeStatementText`): the value is removed, the others kept; the last removed is `DeleteElement` of the `description`, refused while further descriptions follow it (AF-EDIT-138, as W17's clearing; #1364). Where a value at or after the one dropped carries an `xmi:id`, which `SetContent` keeps by position, the dropped one is kept in its place with no text instead, so no id moves onto another language's text (W46's rule); a value or description named by metadata or by a part is refused (AF-EDIT-089, AF-EDIT-015; #802), as W17's clearing is. A term's text (L8) is neither moved nor swapped nor replaced (AF-EDIT-014), one whose term is not in the file included (#1772). Moving a value onto itself changes nothing | Decided by the maintainer on 15 December 2026 (#1307, item 1, option A): a text held under the wrong language is moved, swapped or made to replace the other, never typed again; a row read only is made the English or the second text, never swapped; each one edit; an agent proposes the same commands on what the user says the language is ([the languages plan](../roadmap/languages.md#changing-a-statements-language-1307-built)) | SACM 2.3 §8.5: a `MultiLangString`'s values each have a unique `lang`, and it holds one or more (`value: LangString[1..*]`): a swap or a replace keeps each language once, and a description with no value is removed rather than left empty. `crates/af-terms/src/text.rs` (`a_text_moves_to_a_language_that_holds_none`, `a_text_moved_to_a_language_held_is_refused_swapped_or_replaces_it`, `a_row_in_another_language_or_none_is_made_the_english_or_second_text`, `a_text_in_one_language_is_removed_and_the_others_kept`, `a_cleared_value_is_deleted_not_left_empty`), `crates/af-gsn/tests/statement_language.rs`, `crates/af-api/tests/statement_language.rs` |

A text that is an `ExpressionLangString` (§8.4) is not changed as text
(AF-EDIT-014): its content is the value of a terminology expression.
Setting a text to what it already is changes nothing and makes no undo step.

**The languages a text is written in** (LG2, LG4, LG7 of
[the languages plan](../roadmap/languages.md), decided by the maintainer on
13 December 2026, #837 and #523; the second language's rule from the
interface design's Q2). Every text the application edits in a language (a
statement, a name, a pattern's topic, a participant text, a ball's or a
choice's label, a glossary term's name and definition, a category's name,
an evidence location) is written in one of two languages, read from the
case's own texts with nothing stored (`af_terms::text::EditLanguages`).
Those inside a pattern's copy in a case (R35) are the pattern's and do not
count (#1222); in a pattern file every text does:

- **English**: the first English tag the case's texts are held in (`en-GB`
  in a case written so), else `en` (LG3).
- **The second language**: the language other than English the texts are
  held in (a name but a package's (#1772), or a value that reads as
  something, with a `lang` shaped as a language tag), a language being its primary subtag (`ja` and
  `ja-JP` one, counted together, by the tag used first); of several, the interface language when the texts
  hold it, else the one most texts are held in, the first used on a tie;
  when they hold none, the interface language when it is not English; else
  none, and only English is written.

The page names the language with each edit, and an agent with each
`setText`, `setPatternText`, `setTermText`, `setEvidenceLocation`,
`addGlossary`, `setGlossaryName`, `addCategory`, `setCategoryName`, `setCaseName`, `addDescription` and `setDescriptionText` it proposes; a tag of the same primary language is
written as the case holds it (`ja` for `ja-JP`). Any other language is
refused (AF-EDIT-127), but a name may also keep the language it has. The
other languages the file holds are read and kept, never written (LG2). An
agent's command without a language is not read (AF-MCP-011): `language` is
a required argument of each, as it was before LG7, but `setCategoryName`'s,
`setGlossaryName`'s and `setCaseName`'s, whose absence keeps the name's own
(W42, W111, W93), and `addGlossary`'s and `addCategory`'s, whose absence is English (W110, W42). Over a link the
interface language is the person's; on a file, the language af-mcp reads
the case in (MF22). Files already mislabelled are read as they are and
not repaired (LG8).

Until the page offers the two languages, it names none: it writes in the
interface language, not checked against the two (LG2), so a Japanese
interface on a case in English and German adds Japanese beside them; a
name written so keeps the language it has (W16), so that a typo fixed in
an English name leaves it English. A review proposal's commands, kept in
the review and its recovery copy, are checked again each time they are
made, for the preview and the accept alike: one in neither of the two, nor
in the interface language, is refused at its place (AF-EDIT-127), so a
command kept from before LG7 is not made in a language the case does not
write. The change accepted is the change previewed, since both are made
by the same rules.

**The texts a file left with no language** (#1195; "mark unknown, tag
later", decided by the maintainer on 13 December 2026 in #1191, replaced on
15 December 2026 in #1307): read and marked as English, with nothing
written, they are tagged only when the person says what language they are
in, from the repair of AF-LANG-001 in Problems.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W92 | Every text of the case with no language, tagged with the one the person chooses | One `sacm::edit::batch`, one undo step, an operation per text: `SetName` of each element's `name` with its `lang` set, its content, its form and its `xmi:id` kept; `SetContent` of each `description`, of the implementation constraint R18 draws as a solid ball's label, and of each tagged value R33 reads as a pattern's topic held in several languages (`assuranceForge.pattern.<topic>` but the identifier and the version) or a participant text (`assuranceForge.pattern.participant`), and `SetLocation` of each `Resource`'s `location`, with that one value's `lang` set and every value kept in its place, so each keeps its id. A text is a value with no `lang`, or `lang=""`, that reads as something and is not an `ExpressionLangString`, whose text is its term's, in no language (L8); the language is a well-formed BCP 47 tag (RFC 5646 §2.1, `af_terms::text::is_well_formed_tag`): English, the case's second language, or, while its own texts, those of a pattern's copy left out (#1222), hold no language but English, any other, which then becomes the second, read from the file (LG4); one that would be a third, whose texts are read only (LG2), is refused (AF-EDIT-129), also where the file holds it already beside its second (`EditLanguages::is_third`), so an agent's proposal cannot add one the dialog does not offer. Never a text already tagged, whatever its tag (LG1); never an identifier, a version, a term's text or source, a tagged value's key or any other tagged value, a note, or any other implementation constraint; never an element of a pattern's copy in a case (TP14). A value is left as it is where its text holds a value in the language chosen already, by its primary subtag as LG1 counts it, or more than one value with no language: tagging it would give one text two values in one language. Nothing to tag changes nothing; a tag that is not well-formed is refused (AF-EDIT-128); a GSN Metamodel file open read-only (AF-EDIT-126). The person sees how many texts it tags and leaves before it is made (`Core::untagged_texts`); an agent proposes it as `tagUntagged`, which the person accepts or rejects | Decided by the maintainer on 13 December 2026 (#1191, "mark unknown, tag later"); built 14 December 2026 (#1195); a third language refused, decided by the maintainer on 14 December 2026 (#1219) | SACM 2.3 §8.3: `lang` is "the language used in the string"; §8.5: the `lang` of a `MultiLangString`'s values "must be unique"; LG1, LG4, LG8 of [the languages plan](../roadmap/languages.md) |

### A node's further descriptions

The descriptions of a node after the first, which the diagram does not draw
([T2 and T3](#t2-and-t3-which-text-a-node-shows)), added, edited and
removed from Element Properties, and proposed by an agent as
`addDescription`, `setDescriptionText` and `removeDescription`. `af-gsn`
(`commands::add_description`, `set_description_text`,
`remove_description`) applies these rules; each change is one
`sacm::edit::batch` and one undo step. A further description is named by
its place among the element's descriptions in the file's order: 1 is the
second. The first, at 0, is the statement, set by W17 alone (AF-EDIT-136).
**Where,** for the three: a node the view draws, or a confidence Claim an
ACP shows (AF-EDIT-011 otherwise), not a choice (AF-EDIT-114) nor an away
element (AF-EDIT-067), as for W17; a read-only file offers none
(AF-EDIT-126).

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W97 | A description added after a node's others | `CreateDescription` of the element, with one value holding the text, tagged with the language chosen, English or the case's second language (LG2, LG4; another refused, AF-EDIT-127), added after its other descriptions. A node with no description is refused (AF-EDIT-137): its first would be its statement, written by W17. An empty text makes nothing | Decided by the maintainer on 17 December 2026 (#1364): a person can see, add, edit and remove a node's further descriptions; the language as W17's | SACM 2.3's model (ptc/22-03-13, `Base::ModelElement.description`, `0..*`); libSACM's `CreateDescription` appends the description as the element's last (D-DESC-MULT). Each added description raises SACM-MULT-001, a warning, as the T2/T3 note says. `crates/af-gsn/tests/further_descriptions.rs`, `crates/af-api/tests/further_descriptions.rs` |
| W98 | One language's text of a further description | As W17 writes the first's, in the description at the place named: `SetContent` writing the value in the language chosen (AF-EDIT-127 for another), else a new value tagged with it, added after the others (LG1); every other value kept as it is. An empty text removes the value in the language, and the description where it was the last, with W94's rule for value ids and the refusal of what metadata or a part names (AF-EDIT-089, AF-EDIT-015). A term's text is refused (AF-EDIT-014). A place of 0 or past the last is refused (AF-EDIT-136) | Decided by the maintainer on 17 December 2026 (#1364) | W17, LG1 to LG7. `crates/af-gsn/tests/further_descriptions.rs` (the languages kept, a value cleared and the description removed with its last) |
| W99 | A further description removed | `DeleteElement` of the description at the place named, with every language it holds; the others keep their order. Refused where metadata or a part names it (AF-EDIT-089, AF-EDIT-015), or at a place of 0 or past the last (AF-EDIT-136) | Decided by the maintainer on 17 December 2026 (#1364) | The round trip in `crates/af-gsn/tests/further_descriptions.rs` reads the remaining descriptions back in order and language |

Element Properties names a further description by its SACM id, its key,
which the details give (`further_description_keys`): W98 and W99 are made on
the description with that id, wherever an edit or an undo made meanwhile
has moved it, and an id that is no further description of the node now is
refused (AF-EDIT-136). W97 answers with the id of the description it made
(`created`). An agent names one by its place, as `element` lists them; a
proposal on one that a change of the case has moved is held stale
(AF-REVIEW-030, AU2).

The rebuild (RB4 of [the rebuild plan](../roadmap/rebuild-testing.md))
makes each further description of a node, in the file's order, with W97 in
its first language and W98 for the others, English first, in English and the
second language only (LG2). One held in neither, and every one of a node whose
statement it does not make, is reported where no command makes it and takes
no place among the node's.

### The description of a module, a contract module and the case

With nothing selected, Element Properties shows the module, contract module
or case whose diagram is open, and its description is written there in
English and the case's second language, as a node's statement is (#1358).
GSN v3 §2:5.2.6 asks a module to carry "a description of the nature of the
argument contained within the argument module"; Table 1:4-3 draws a
module's and a contract's on its symbol, which the architecture view reads
(T3). GSN has no element for the case as a whole: its description is
SACM's alone, shown in Element Properties and drawn nowhere.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W102 | The description of a module, a contract module or the case | As W17 writes a statement, in the package's first `description`: `SetContent` writing the value in the language chosen, English or the case's second language (LG2, LG4; another refused, AF-EDIT-127), or adding it beside the others (LG1), every other value kept; a value with no language read as English (#1307) written as English and tagged so. With no `description`: `CreateDescription` with one value tagged with the language; an empty text then makes nothing. An empty text removes the value in the language, and the `description` with its last (`DeleteElement`, #1307), refused while a further description follows it (AF-EDIT-138), as W17's; one named by metadata or a part is refused (AF-EDIT-089, AF-EDIT-015). A value that is an `ExpressionLangString` is refused (AF-EDIT-014). One `sacm::edit::batch`, one undo step; the same text changes nothing. **Which packages:** an `ArgumentPackage` the view draws (a module, a module of modules and a module inside one; not one R15 keeps out inside an interface, or an assurance case package's interface or binding), an `ArgumentPackageBinding` the view draws as a contract module (R30), and the case's own `AssuranceCasePackage` (W93). Refused (AF-EDIT-139) for an `ArgumentPackageInterface`, a pattern's copy in a case and what it holds (TP14), every package of a pattern file, whose root's description is the pattern's intent (W77), and any other element; in a file open read-only, AF-EDIT-126. The editor's `setPackageDescription`; an agent's `propose` takes the same command | Decided by the maintainer on 18 December 2026 (#1358, option A of the designer's write-up): written in Element Properties with nothing selected, with the same fields as a statement, a package with none showing the empty fields; a contract module's diagram shows the contract module | SACM 2.3 §8.6: every `ModelElement` has `description` (0..*); §11.4 `ArgumentPackage`, §11.5 `ArgumentPackageBinding` and §9.2 `AssuranceCasePackage` are ModelElements. GSN v3 §2:5.2.6 and Table 1:4-3 (a module's and a contract's description, optional); §1:4.6.3 item 1 (a module interface holds the module's description, which this does not write). The mapping is the one T3 reads (Module = `ArgumentPackage`, ContractModule = `ArgumentPackageBinding` [M]); nothing new is mapped. `crates/af-gsn/tests/package_description.rs`, `crates/af-api/tests/package_description.rs`, `ui/e2e/package-description.spec.ts`, and the rebuild of the samples' 13 module, contract module and case descriptions (`setPackageDescription`) |
| W109 | The description of a line's relationship | As W17 writes a statement, in the first `description` of the `AssertedRelationship`: `SetContent` writing the value in English or the case's second language (another refused, AF-EDIT-127), or adding it beside the others (LG1), every other value kept; with no `description`, `CreateDescription`. An empty text removes the value, and the `description` with its last (`DeleteElement`, #1307); while a further description follows it, it is kept with an empty value, as a pattern's intent is (W77), so the next is not read as it. A value that is an `ExpressionLangString` is refused (AF-EDIT-014). One `sacm::edit::batch`, one undo step; the same text changes nothing. A pattern used or instantiated (W81, W90) builds every description of a line with the line, its tokens replaced, as a node's; one naming a term by reference is refused (AF-EDIT-145). A proposal that sets one is held when the user has since added or taken away a premise of the line. **Which:** a relationship the view draws a line for; any other, one of a pattern's copy among them, is refused (AF-EDIT-011), and in a file open read-only every one (AF-EDIT-126). A relationship drawn as several lines has one description, shown on each. Nothing on the diagram changes: no line's description is drawn. The editor's and an agent's `setText` with the field `Statement`; a line's name and identifier are not set (AF-EDIT-011) | Decided by the maintainer on 24 December 2026 (#1328, #1603): a line's description can be edited. **Proposed:** in the line's own properties, under SACM relationship where it was shown, with the fields of a statement but without the menu that moves a text to another language, as a module's description (W102); and a further description neither shown nor made | SACM 2.3 §8.6: every `ModelElement` has `description` (0..*), and an `AssertedRelationship` (§11.8) is one. GSN v3 gives a line no text of its own, so it is SACM's alone and nothing new is mapped. `crates/af-gsn/tests/line_description.rs`, `crates/af-api/tests/line_description.rs`, `ui/e2e/line-declaration.spec.ts`, and the rebuild of the samples' line descriptions |

### W2: a Strategy is added alone

GSN builds a Strategy before the goals it organises. SACM cannot hold that
state: an `AssertedInference` needs a `source` (`source : SACMElement[1..*]`,
SACM 2.3 §11.13), and a Strategy is held only as an inference's `reasoning`
(the editing-time findings of `sacm-gsn-metamodel-gaps.md`).

Decided on 25 November 2026: the Strategy is added alone, as GSN and the
user build it, and the file holds the place of its first Goal with a Claim
tagged `assuranceForge.gsn.placeholder` = `subGoal`. The diagram does not
draw it (R16), and the first Goal added under the Strategy is that Claim (W3);
a Strategy that loses its last Goal holds a new one (W20). The file is valid
SACM at every step. Another SACM tool sees an empty, unnamed Claim under the
Strategy, which is what the Strategy is waiting for. Until then the Strategy
came with its first sub-goal, which the user had not asked for. The other
ways out each lose something:

- The SCSC transformation discards the inference of a Strategy with no
  sub-goals, which leaves an `ArgumentReasoning` joined to nothing and loses
  the goal it was added under.
- The C++ application kept that goal in a vendor tag (`strategyTarget`) until
  the first sub-goal arrived, so the file held a Strategy that any other SACM
  tool sees joined to nothing.

- Adding the Strategy with its first sub-goal, which this editor did until
  25 November 2026, adds a Goal the user did not ask for.

A Strategy with no Goal is not well-formed GSN (a Strategy must be
supported); that is for the Problems panel to say, not for the editor to
prevent. Other tools were not checked.

### Removing a node

How the editor removes a node and what is under it. `af-gsn`
(`commands::remove`) applies these rules as one `sacm::edit::batch`, one undo
step; `commands::removal` answers what would go, which the interface lists and
asks about before it removes more than the node chosen. Decided on 25 November
2026.

| Rule | Removed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W18 | The node and what is under it | What goes: the node, then, until no more do, each node all of whose parents go. A node's parents are the nodes whose `SupportedBy`, `InContextOf` or neutral edges reach it, and what it challenges, a node or a relationship (E5); a node also under one that stays, stays. A line goes with the relationship that draws it, so a node whose every line goes, goes too and is listed: a premise of a removed Goal under a Strategy drawn under other Goals as well, or a Strategy whose inference goes with its last premise because W20 does not keep it. A relationship goes when its target or its `reasoning` goes, or every source does, until no more do, since a relationship can be another's target. A relationship that stays loses each source that goes (`RemoveReference`) only when it then says of what is left no more than it said of all its sources (#929), else the whole removal is refused: when it is defeated (AF-EDIT-116), when a challenge that stays targets it (AF-EDIT-120), when anything else that stays refers to it or it has a `metaClaim` (AF-EDIT-015), as W25 and W37 refuse, and when it is declared other than `asserted`, abstract or cited (AF-EDIT-015), as W37 refuses. What it holds stays with it, as W25 keeps a description with an inference that loses a premise; one that keeps a description is listed (`Removal::described`) and the status line names the node it supports, since the description may still speak of what went. A Strategy's inference that holds the place of its next Goal (W20) is asked the same. A relationship that would go, or hold a place, and has a `source`, its `target` or its `reasoning` in another file (an `href`) refuses the removal (AF-EDIT-015, W19): the other file's part of the line would go unseen, or be given a first Goal beside it; one that stays for another source of this file keeps it. So does one with an end in this file that none of its lines is drawn to (W19). A move (W25), a connection (W50), an add under a Strategy (W3) and a repair (W28) ask it as well (#937). Then `DeleteElement` of each relationship and node that goes, with `DeleteReferencingRelationships` and `ApplyReferencePolicy`; the batch is rolled back unless libSACM deletes exactly those, with what they hold. A Goal that loses all its support keeps its declaration. The citations held in interfaces that publish a node that goes (R26) go with it, each before what it cites, and the interface lists them before it removes them; an interface the editor made that they leave holding nothing goes after them, as W67 clears the last public mark, and the confirmation says its module then shares all its elements again (MX16, decided 6 December 2026); refused (AF-EDIT-015) when anything but such a citation or an away element names one, or one such citation names another by any link but `citedElement` (a promotion), such as `metaClaim`; a citation in an interface of another module, which publishes nothing (R26), is not one, and refuses it as anything else that names the node does (MX16, M7) | Decided; the source in another file decided by the maintainer on 27 December 2026 (#1830); what a relationship that loses a source must not say is **proposed** (#929, 9 December 2026): the whole removal refused, with W37's code AF-EDIT-015 for a claim about it or a declaration and AF-EDIT-120 for a challenge of it; its description kept and listed rather than refused, which W37 refuses, since every inference of the Open Autonomy Safety Case is described and refusing would leave its Goals with no removal | What is under a node is what the diagram draws below it. The decorator is the author's: removing support does not mark a Goal undeveloped. #929: removing a node reached the change W37 refuses by another path, so "A and B support C", declared `assumed` or described, read afterwards as "A supports C" with the same declaration and description, and nothing said so |
| W19 | What the diagram does not draw | Refused (AF-EDIT-015) when anything but a relationship's source or `metaClaim` refers to what goes, such as a citation or a group's member, or a node holds more than utility elements. A relationship that stays loses the source, or, when E11 draws an ACP for it, the confidence Claim from its `metaClaim`: the ACP goes with it, and the removal lists it and asks first. A `metaClaim` the diagram does not draw still refuses. An ACP whose line goes while its confidence Claim stays goes with the line, and is listed too. A relationship that would go and draws no line refuses: one between artifacts (E10), or one with an end the view cannot place (E7), is not in what the removal lists (#1757); nor does one that stays and draws no line lose a source for it. One that goes and draws its lines, but not to every end it has in this file, refuses too: a source held in an interface, or a reasoning the view does not link, as a challenge's (E5). One that goes with an end in another file refuses (#1830, W18), as does one that goes with a `metaClaim` the diagram does not draw as an ACP, and as does taking a source out of a relationship that carries an ACP (W25: what the ACP is about would change); adding a premise to such an inference is refused the same way (AF-EDIT-015). An ACP's description that only deleted relationships named goes too, and is listed (R17) | Decided; a relationship that draws no line (#1757) and an end in another file (#1830) decided by the maintainer on 27 December 2026 | "Never silently change an argument": what the user is not shown is not changed for them |
| W20 | The last Goal of a Strategy | The inference whose `reasoning` is the Strategy stays: a placeholder (W2) becomes its source before the last Goal is taken out. Only an inference R16 would hide the placeholder in does so; any other (a counter, cited, abstract or not asserted) goes as W18 says, since its placeholder would be drawn as a Goal. A Strategy that goes takes its placeholder with it. The last alternative of a choice (R23) is taken out the same way, so removing its node leaves the choice and its bound, as removing its line does (W51, #1757) | Decided | W2, R16 |

### Moving a node

How the editor moves a node, with what is under it, to another place.
`af-gsn` (`commands::move_node`) applies these rules as one
`sacm::edit::batch`, one undo step; `commands::move_targets` answers where a
node may go and why not elsewhere, which the interface shows while the user
chooses. A move changes one line of the diagram: the node, its text and what
is under it are as they were. Decided on 26 November 2026 for milestone 2,
step 4.

| Rule | Moved | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W21 | Which node | A node of a known kind that the diagram draws under one node, by a `SupportedBy` or an `InContextOf` line, or under none. Under several, it is not moved (AF-EDIT-016): there is no one line to move. A second parent is given by connecting the node (W47), not by a move. A node that challenges something moves its challenge instead (W32). A node whose line is neutral (E9), and a relationship that names the node twice, are not moved (AF-EDIT-017); one whose line is defeated is not moved (AF-EDIT-116, DF8). A Context, Assumption or Justification that the file joins by a `SupportedBy` line, which GSN does not allow, is moved with that line as it is: alone in its relationship, and to a Goal only (W23's `SetReferences`), and not to an undeveloped one (AF-EDIT-025), which the line kept would support; the move does not repair the line, which the problem list reports and where its repair belongs, and it develops no Goal (decided 26 November 2026). One of several sources of such a relationship is not moved (AF-EDIT-017): that would make a new line GSN does not allow. A Strategy moves with the one inference it is the `reasoning` of (AF-EDIT-004 otherwise); one that supports no Goal has no line to move it by (AF-EDIT-024). An away goal or a module reference under none is not moved (AF-EDIT-049): it takes support or context, which a move does not ask and a connection does (W47), so in the application its first place is chosen as a connection's is, by a drag too (#1757) | Decided | The view: the line a node is drawn under is the relationship changed |
| W22 | Where | What may be added where (W1 to W8), with the node's join kept: what is reached by `SupportedBy` goes where support may, and what is reached by `InContextOf` goes where context may, whatever its kind (R6: a Goal reached as context stays context). Not under itself or what is drawn under it, challenges included (AF-EDIT-018), nor, reached by `SupportedBy`, under what supports it through another module: an away element, at the node or in its branch, is supported by what it cites (W60), and a module or contract reference by the goals it stands for (V16), so the line would close the circle AF-GSN-025 reports (AF-EDIT-018, #1757; a line of context closes none), not where it is (AF-EDIT-019), not into the confidence argument of a line its own argument holds, the Claim of an ACP E11 draws on such a line or what is below it, through any chain of ACPs, where that line would become part of its own confidence argument as W36 refuses a link (AF-EDIT-122, #954), and not into another `ArgumentPackage` (AF-EDIT-020). To the top level: a Goal only (AF-EDIT-006) | Decided; the refusal of a circular confidence argument is **proposed** (#954, 9 December 2026) | GSN v3 Core's permitted connections, as W1 to W8; W36's rule for a confidence argument (#949); a relationship across packages is the Modular Extension's, which is not built |
| W23 | The line it has | Where the node is the only `source` of its relationship and the new parent takes the same kind of relationship, the relationship is kept: `SetReferences` of its `target` to the new parent. A Strategy's inference is always kept so, with its Goals. Otherwise the node leaves the line: `RemoveReference` of it from the `source`, or, when it is the only source, `DeleteElement` of the relationship. A Goal that is the last under a Strategy leaves a placeholder behind, as W20. A node moved to the top level loses its line, and the ball drawn on it goes too, as W37 takes it ([below](#a-ball-goes-with-its-line)); a node moved under another keeps its ball, which R18 draws on the new line | Decided | The relationship's identity, name and `xmi:id` are kept where SACM can hold the result in the same element. An `AssertedInference` with a `reasoning` is a different shape from one without (E1, E2), so a Goal moving between a Goal and a Strategy changes relationship |
| W24 | The line it gets | Where W23 did not keep the relationship: as an add makes it. Under a Goal, `CreateAssertedInference` (a Goal), `CreateAssertedEvidence` (a Solution) or `CreateAssertedContext` (context), from the node to the Goal. A Goal under a Strategy: `AddReference` of it to the `source` of the Strategy's one inference; a placeholder held there (W2) is taken out and deleted, since the Goal moved has its own identity. Support moved under an undeveloped Goal develops it, as W11 | Decided | W1, W3 to W7, W11 |
| W25 | What the diagram does not draw | Otherwise the move is refused (AF-EDIT-015). A source is added to, or taken out of, a relationship only when nothing makes a claim about it: nothing refers to it (a challenge of it, a group's membership) and it refers to no `metaClaim`; and, as W18 and W37 ask (#937), only when it is declared `asserted` (or not declared), is not abstract and is not a citation. One of several sources taken out of a challenged relationship is refused with AF-EDIT-120, as a removal is (the last Goal of a Strategy, which leaves a held place, with AF-EDIT-015); a defeated one with AF-EDIT-116 (DF8). A move to the top level lists the description kept too (`MoveTargets::canvas_described`). A relationship is given a new `target` only when nothing makes a claim about it, it holds nothing but its name and none of its ends names an element of another file (an `href`); its declaration goes with it, the whole line moving. It is deleted only when, besides, it is declared `asserted` (or not declared), is not abstract and is not a citation. A relationship that gains or loses the node as a source keeps its description, and the place offered lists it (`MoveTarget::described`), so the status line names the node it supports, as a removal's does (W18) | Decided; a declared, abstract or cited relationship refused a source added or taken out, AF-EDIT-120 for a challenged one, and a kept description said, are **proposed** (#937, 9 December 2026) | "Never silently change an argument": a challenge of, or a claim about, "A and B support C" is not one of "A supports C"; a description of a line is not carried to another line unseen; and a relationship's declaration, abstractness and citation are not lost with it. A description of an inference that gains or loses a premise stays with it, as it does when a premise is added or removed. A relationship a move deletes takes its name with it, as one a removal deletes does (W18): the name is of the link that goes, and the line the node is joined by afterwards is its own (decided 27 November 2026, from a review; refusing it would refuse almost every such move, since the samples name nearly every inference). Widened on 26 November 2026, from a review: a source was taken out of a challenged relationship, and a declared one deleted. To be opened again when challenges are edited |

A Goal that loses its support by a move keeps its declaration, as by a
removal (W18).

### Connecting a node to another parent

How the editor gives a node another parent, which GSN v3 allows (§1:2.2.2:
"one element can have multiple parents and children"; the guidance, pp. 67
and 70). `af-gsn` (`commands::connect_node`) applies these rules as one
`sacm::edit::batch`, one undo step; `commands::connect_targets` answers where
a node may be connected and why not elsewhere. A connection adds one line:
nothing the node has is changed. From the parent's side (W96),
`commands::connect_children` answers what may be connected under a node and
`commands::connect_child` makes it, the same change; decided on 17 December
2026 with #1324, with the first parent of a node under none (W47). Decided on 1 December 2026 for milestone 2,
step 9 ([SP1 to SP10 in ARCHITECTURE.md](../architecture/second-parent.md)), when the user
decided that the editor gives a second parent where GSN allows it, replacing
the ruling of 25 November 2026.

| Rule | Connected | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W47 | Which node | A Context, Assumption or Justification, a Goal, or a Solution that the diagram draws under at least one node, by a `SupportedBy` or an `InContextOf` line, every one of them a line GSN allows: support of a Goal by a Goal or a Strategy, of a Solution by a Goal, and context of a Goal or a Strategy. Not a Strategy, nor a node that challenges something (AF-EDIT-048); not a node that records a ball of multiplicity or optionality, which decorates its one line (AF-EDIT-055, W55). **A node under none** (decided 17 December 2026, #1324) is given its first parent, by the line its kind takes as an add makes it (W24): a Goal, a Solution or a contract reference by support, a Context, an Assumption or a Justification by context. An away goal or a module reference under none takes either (§1:4.3.8, W60, W68): where the place allows both, the connection says which (`asContext`), and is refused when it does not (AF-EDIT-049); where it allows one, such as context under a Strategy, that one. **In a contract module** (decided 24 December 2026, #1629) only an away element under none, by the line W72 adds it with: an away goal by support, an away context, assumption or justification as context; an away solution, or an away goal asked for as context, is AF-EDIT-066, and an element of its own, or one with a line already, AF-EDIT-079 (W74). A node joined in a way GSN does not allow, such as a Context by a `SupportedBy` line, a Goal by an `InContextOf` line, or a node under a leaf, or by a neutral line (E9), is not connected (AF-EDIT-017): the repair is the Problems panel's | Decided; a node under none decided 17 December 2026 (#1324) | §1:2.2.2. A Strategy's second parent would be one `reasoning` on two inferences, which E1 does not draw as one node. A node with a ball: pattern plan PT7, as R18 draws no ball on an element several lines reach (AF-VIEW-017). A node under none: its line is what W24 makes for its kind, and an away goal's or a module reference's either line is W60's and W68's choice |
| W48 | Where | As W22 places a move, with the node's join kept: a node reached by `SupportedBy` where support may go, one reached by `InContextOf` where context may go; a node under none, where the line W47 gives it may go (decided 17 December 2026, #1324). Not under a node it is under already (AF-EDIT-019), not under itself or what is drawn under it, challenges included (AF-EDIT-018), nor, in support, under what supports it through another module, as W22 (AF-EDIT-018, #1324, #1757), not into the confidence argument of a line its own argument holds, through an ACP on it or a chain of them, as W22 (AF-EDIT-122, #954), not into another `ArgumentPackage` (AF-EDIT-020), not a Solution under a Strategy (AF-EDIT-003), and not a Goal under a Strategy that is the reasoning of no inference, or of several, that E1 draws (AF-EDIT-004); context goes under such a Strategy by a relationship of its own. A ball's one-parent rule (AF-EDIT-055) holds only for a node already under one. **In a contract module** (#1629): under an away goal of the same one, never developed by it (W72); another away element there is AF-EDIT-066, an element of its own AF-EDIT-080, another module's AF-EDIT-020 | Decided; the refusal of a circular confidence argument is **proposed** (#954, 9 December 2026); a node under none decided 17 December 2026 (#1324) | GSN v3 Core's permitted connections (W1 to W8); W36's rule for a confidence argument (#949); §1:2.2.2 forbids a loop; a relationship across packages is the Modular Extension's |
| W49 | The line it gets | As an add makes it (W24): under a Goal, `CreateAssertedInference` (a Goal), `CreateAssertedEvidence` (a Solution) or `CreateAssertedContext` (context), from the node to the Goal, with an empty name (W12). Context under a Strategy: `CreateAssertedContext` to the Strategy. A Goal under a Strategy: `AddReference` of it to the `source` of the Strategy's one inference; a placeholder held there (W2) is taken out and deleted, as W24. Support connected under an undeveloped Goal develops it (W11) | Decided | W1, W3 to W7, W11, W24 |
| W50 | What it keeps | Every relationship the node already has, unchanged; the node's text and what is under it. Adding the node to a Strategy's inference is refused when something makes a claim about that inference (AF-EDIT-015), as W25 refuses it: a challenge of it, or a `metaClaim`; and when it is declared other than `asserted`, abstract or cited (AF-EDIT-015, #937). An inference that gains the node and holds a description keeps it, and the place offered lists it (`ConnectTarget::described`), so the status line says so | Decided; the refusal of a declared, abstract or cited inference and the description said are **proposed** (#937, 9 December 2026) | "Never silently change an argument": a claim about "A and B support C" is not one about "A, B and D support C" |
| W96 | Connecting a child from the parent (Connect Child…) | **Where:** under a Goal or a Strategy of an `ArgumentPackage`, not of a contract module (AF-EDIT-079), not an away element (AF-EDIT-066, W61), a leaf (AF-EDIT-001), a module or contract reference (AF-EDIT-074) or a choice (AF-EDIT-114). **An element of the parent's module**, or anywhere in a file of one module: the change W47 to W50 make when the element is connected to the parent, the same line (W49), the same refusals, its join kept or, under none, the one W47 gives it. **An element of another module** (the whole case drawn): cited by a new away element of the parent's module, as W60 and W66 make one, with their refusals (AF-EDIT-064, 065, 073; a circle, AF-EDIT-018 or 122), never a line between packages (AF-EDIT-020); an away goal is joined as the connection says (`asContext`) where the parent allows both lines, refused when it does not (AF-EDIT-049), and by the one line the parent allows otherwise, an away solution by support and the others as context. Where an away element of the parent's module already cites that element and is joined to nothing (no line, no challenge, W32, and no ACP, E11), it is connected in its place by W47 to W50, not cited again, with the refusals W60 and W66 give a new away element citing it (AF-EDIT-018, 064, 065, 073, 122). Where an away element under the parent cites it already, by a line other than a challenge, it is refused as there already (AF-EDIT-019), as a node of the parent's module under it is, after its own refusals. So is an away element itself, connected from the parent or from it (W47), under a node another away element under which cites what it cites. One `sacm::edit::batch`, one undo step | Decided 17 December 2026 (#1324) | No mapping of its own: W47 to W50 for a connection, W60 and W66 for an away element, §1:2.2.2 for a second parent; §1:4.3.8, an away goal in support or as context. #1360 is related: a line between packages read from a file is not what this makes |

### A new case

What File ▸ New Case and the welcome page's New case make: the smallest
case the reading rules draw as a GSN argument with somewhere to build.
`af-gsn` (`commands::new_case`) builds it with libSACM's operations on an
empty document, and `af-api` (`Core::new_case`) writes it by the checked
write (S1) and opens those bytes as a file is opened, with no path. Built on
2 December 2026 from the rules below; nothing in it is a mapping of its own.

| Rule | Made | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W51 | A new case | `CreateAssuranceCasePackage` as the one root; `CreateArgumentPackage` in it; then a top-level Goal as W8 adds one from the empty canvas into that package (W9): `CreateClaim` (asserted, by no declaration) reached by nothing, with `CreateTaggedValue` `assuranceForge.gsn.identifier` = `G1` (W10), an empty name and no `description` (W12). The two packages are named as the interface words them ("New assurance case", "Main argument"; in Japanese 「新しいアシュアランスケース」「主論証」). The case's name is tagged with the interface's language (W40); the argument package's has none, as a module's name is its identifier and W34 names a confidence argument's package. No `ArtifactPackage` or `TerminologyPackage`: W40 and W45 make one when it is first needed. The Goal is not marked undeveloped: it is what W8 makes, and the user marks it (W26) or builds under it (W1 to W7). Written and read back strictly, it reads with no diagnostic and writes the same bytes again; its one problem is SCCG's pre-check candidate of a claim with nothing below it (`check-evidence-trace`, information) | Decided; the language of a name given by the application decided by the maintainer on 26 December 2026 (#1772) | SACM 2.3 §9.2: `AssuranceCasePackage` holds `argumentPackage`, and is the package a case file starts with (`testdata/sacm`; libSACM refuses a file that starts with no package, SACM-XMI-001). Mapping table: a GSN Module is an `ArgumentPackage` and a Goal a `Claim` [M]. W8 to W10 and W12 for the Goal; W34, W40 and W45 for a package the editor names. `no-problems.sacm.xmi` holds the same shape, with a statement and an undeveloped mark the user would write |
| W93 | The case's own name | `SetName` of an `AssuranceCasePackage` at the top of the file (W51), as W16 sets a name: the text without the space around it, in the language chosen (LG6), English, the case's second or the one the name has, and its `lang` kept when none is given, as a command of an agent's that names none; its `xmi:id` and everything else of the file stay. The same text in the same language changes nothing. Only the case's own: a package inside another, and any other element, is refused (AF-EDIT-130), as is a pattern's, an abstract one, whose name is the pattern's: W77 sets it in a pattern file (R24), and beside a case it is not changed. Refused too for an empty name (AF-EDIT-131), a language that is neither of the two nor the name's (AF-EDIT-127), a name that is an `ExpressionLangString` (AF-EDIT-014) and in a file open read-only (AF-EDIT-126). It may be the name of another package or module: it is the case's text, not an identifier, unlike a module's (W58), which GSN draws as the module identifier (MX5). The Case Explorer, the status and an export's title (the first such package's, where the file holds several) read the new name at the next revision; the diagram draws none of it | Built 14 December 2026 (#1235); the language by LG6 and the maintainer's decision of 14 December 2026 that a module's name, its identifier, takes no language while a case's own name is the case's text | SACM 2.3 §8.6: a `ModelElement` has one `name`, a `LangString`, and §8.3 its `lang`; §9.2: an `AssuranceCasePackage` is an `ArtifactElement`, so has one. No GSN notation shows it (GSN v3 has no element for a case as a whole), so nothing of the notation is mapped. W16, W51, W77. `crates/af-gsn/tests/case_name.rs`, `crates/af-api/tests/case_name.rs`, `crates/af-api/tests/export.rs` (`issue_1235_an_export_is_titled_by_the_name_the_case_is_given`) |

### A new pattern

What File ▸ New Pattern… and the welcome page's New pattern make: a new
case (W51) whose root package says it is a pattern (R24). The interface asks
for the pattern's name, identifier and version first. `af-gsn`
(`commands::new_pattern`) builds it, and `af-api` (`Core::new_pattern`) writes
and opens it as W51 does. Decided on 4 December 2026 by the
[pattern templates plan](../roadmap/pattern-templates.md) (TP2, TP3); built as
its goal T1 on 5 December 2026.

| Rule | Made | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W64 | A new pattern | As W51, with the root `AssuranceCasePackage` named with the pattern's name and made abstract, `SetFlag(isAbstract, true)`, and `CreateTaggedValue` `assuranceForge.pattern.identifier` and `assuranceForge.pattern.version` on it, each the text given without the space around it; one left blank is not written (the dialog gives all three, the version `0.1` until the user types another, the identifier made from the name until the user types one). The pattern's name has no language, unlike a new case's (W51): the dialog has the author type it, in any language, and nothing says which. The argument package is named as W51 names it, and its Goal G1 is concrete: the user marks what the pattern leaves open (W54). The file it is saved as is named after the pattern, with what a file name cannot hold made a hyphen, and `.sacm` (NC6). Written and read back strictly, it reads as R24 with no diagnostic | Decided (TP2, TP3); built 5 December 2026 (T1) | R24; W51. TP2: still `.sacm` and plain SACM 2.3, written and read strictly. TP3: the identifier and version are the author's text |

### A pattern's description

What Pattern Properties and Element Properties set in a pattern file (R24):
the topics of the pattern's description (GSN v3 §1:3.4) and an element's own
participant text, kept as R33 reads them. `af-gsn`
(`commands::set_pattern_text`, and `set_text` with `TextField::Participant`)
makes each change one batch, and `af-session` runs it as a command
(`setPatternText`, `setText`), so it is undone in one step and `propose`
takes it. Decided on 4 December 2026 by the
[pattern templates plan](../roadmap/pattern-templates.md) (TP4); built as its
goal T2 on 7 December 2026.

| Rule | Made | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W77 | A topic of the pattern's description set | On the root package R33 reads the topic from, the first whose text for it reads as something, so what is set is what is shown; else the first that holds it, even empty; else the first root. **The name**: W16's `SetName` of the first root, one text without the space around it, in the language chosen (LG6). **The intent**: W17 on the root's `description`: the value in the language chosen written, or a new one added beside the others, which are kept (LG1), the first text tagged with the language; an emptied intent removes its value, and its `description` with its last, as a statement's (#1307), but while the root holds further descriptions the first is kept, its value empty in the language, so the next is not read as the intent; no edit removes a package's further descriptions, so this is not refused as a node's statement is (AF-EDIT-138; #1364). **The identifier and the version**: the text without the space around it, `SetContent` of the tag's first value, the others kept, `CreateTaggedValue` when there is none, and an empty text deleting every tag with the key (W64 writes none for a blank one). **Every other topic**: `CreateTaggedValue` `assuranceForge.pattern.<topic>` with the text as a `MultiLangString` tagged with the language chosen, or `SetContent` of its value in the language, or a value added, as W17 sets a statement's (LG1); a tag whose every value is then empty is deleted. The same text changes nothing. Refused in a case (AF-EDIT-090), for a value that is a terminology expression (AF-EDIT-014) and for a tag XMI metadata names that an emptied topic would delete (AF-EDIT-089) | Decided (TP4); built 7 December 2026 (T2). The holder root, the empty text deleting the tag, are the builder's choice, proposed with T2; a language not held is added beside the others since LG1 (13 December 2026, #837), which replaced its replacing the first value. The alias is a topic held in several languages (a `MultiLangString`, R33), written as the intent is, not as a name. A proposal that sets the name is held stale (AF-REVIEW-030) when the root's name changed since: a package touches nothing else | R33; W16, W17, W64. GSN v3 §1:3.4.1. Every topic set, written and read back strictly, reads as set with no diagnostic; every refusal leaves the document byte for byte as it was (`crates/af-gsn/tests/pattern_description.rs`, `a_topic_in_two_languages_keeps_each_and_one_in_one_takes_lg1s_rule`; `crates/af-api/tests/languages.rs`) |
| W78 | An element's participant text set | `TextField::Participant` of a node the view draws: its tag `assuranceForge.pattern.participant`, made, set and deleted as W77 sets a topic held in several languages: in the language chosen, beside the others (LG1). An away element (R19, R25) has its own: it is an element of the pattern, and its participant text says what it is there, not what the element it cites is (W62 refuses only the texts it repeats). Refused for what is not a node the view draws, an ACP's description among them (AF-EDIT-011), and in a case (AF-EDIT-090) | Decided (TP4); built 7 December 2026 (T2) | R33; W17. GSN v3 §1:3.4.6: the participants are "the elements of the pattern and their responsibilities". A `Note` would be "untyped" (§8.11) |

The rule W17 gives a language the file does not hold applies here as it does
to a statement: typing Japanese into a topic held only in English replaces
the English, and the value keeps `lang="en"`. A topic is kept in two
languages only when the file already holds both.

### A pattern's parameters

A token in a pattern's text, declared by an abstract term (R34). `af-gsn`
(`commands::declare_parameter`) makes the declaration one batch, and
`af-session` runs it as a command (`declareParameter`), so it is undone in
one step and `propose` takes it (TP18). Its definition is then set, and an
unused one removed, by the glossary's own commands (W41, W43). Decided on 4
December 2026 by the [pattern templates plan](../roadmap/pattern-templates.md)
(TP5, TP8); built as its goal T3 on 7 December 2026.

| Rule | Made | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W79 | A token declared a parameter, with a definition or none | The token without the space around it. In the file's first `TerminologyPackage`; with none, `CreateTerminologyPackage` in the first root `AssuranceCasePackage`, named as the interface says, in its language, as W40 makes one. `CreateTerm` with the token as its `value` and as its `name`, tagged `en`; `SetFlag(isAbstract, true)`; and, for a definition that is not empty, `CreateDescription` with it tagged `en`, as W41 makes a first one. One batch. Refused in a case (AF-EDIT-091), for a text that is not one token (AF-EDIT-092), and for a token a `Term` or `Expression` of the file is already written as (AF-EDIT-093), as W40 refuses a text another term has | Decided (TP5); built 7 December 2026 (T3). The name, the token itself, is the builder's choice, proposed with T3 | R34; W40, W41. SACM 2.3 §8.6: every `ModelElement` has a `name:LangString[1]` (libSACM's SACM-MULT-001 without one); §10.11: an abstract term is a placeholder. Declared, written and read back strictly, it reads as declared with no diagnostic; every refusal leaves the document byte for byte as it was (`crates/af-gsn/tests/pattern_parameters.rs`) |

**The checks** (`af-gsn`, `parameters::check`; pattern templates plan TP8),
raised in a pattern file (R24) only, on what the view draws:

| Code | Severity | Requirement | Reported |
|---|---|---|---|
| AF-GSN-027 | Warning | GSN3-PAT-007 | Once per token no parameter declares, its elements the nodes that use it, ACPs' descriptions and lines among them (R34), its argument `token`. Repaired by declaring it (W79) |
| AF-GSN-028 | Warning | GSN3-PAT-007 | Once per parameter no node's text uses, its element the term, its argument `token`. Repaired by removing it (W43), refused as W43 refuses while anything refers to it (AF-TERM-009), and so while any text of the file outside its glossaries uses the token, a name or a value of a description, tagged value or implementation constraint, drawn or not: removed, the token would be undeclared. Its row opens the term in the Glossary tab |
| AF-GSN-029 | Warning | GSN3-PAT-001 | Once per node that uses a token and is not uninstantiated (R13), and not on a claim an ACP shows as its description, which takes no mark (R34), its argument `tokens`, each once, in the order used, joined by a space. Repaired by marking it (W54). Table 1:3-2: the token is what an uninstantiated element instantiates; a concrete element is copied as it is (TP12), so its token would stay in the case |
| AF-GSN-030 | Warning | GSN3-PAT-007 | Once, when the nodes of the pattern's main module (R34) that no line reaches, `SupportedBy`, `InContextOf` (a defeated one too, E5a), or one cited (E9), drawn below its conclusion as they are, that challenge nothing and that no assurance claim point names, are not exactly one Goal; its elements those nodes. No repair: which node goes is the author's. Use pattern… builds from one top Goal (TP10) |
| AF-GSN-031 | Warning | GSN3-PAT-009 | Once each for no identifier and no version (R24), its argument `topic`. No repair: the text is the author's, set in Pattern Properties (W77). A copy is told apart by both (TP3, TP14) |
| AF-GSN-032 | Information | GSN3-PAT-009 | Once each for no intent, no applicability and no consequences (R33), in any language, its argument `topic`. No repair. §1:3.4.1 "should"; §1:3.4.9: the consequences say what work remains |

### A pattern used

Use pattern… (W80, W81): a pattern file used on a Goal of a case, or on a
new top-level Goal, as one command. `af-gsn` (`commands::use_pattern`, and
`commands::pattern_form` for what the use asks) makes it one
`sacm::edit::batch`; `af-session` runs it as a command (`usePattern`), so it
is undone in one step, made again from its record, and taken by `propose`
(TP15). Decided on 4 December 2026 by the [pattern templates
plan](../roadmap/pattern-templates.md) (TP10 to TP14); built as its goal T4
on 7 December 2026, one level of balls, and as its goal T7 on 8 December
2026, a ball under a solid ball's branch asked per instance of it, which
retired the refusal `AF-EDIT-099`.

| Rule | Made | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W80 | The pattern copied into the case | Once per identifier and version (R24): `CopyElements` of the pattern's root into the case's first root `AssuranceCasePackage` that is not abstract, so a sub-package still abstract (R35), every reference among the copied elements mapped to the copy and every id kept where the case does not hold it already. In the same batch, each ball's label tag (R18), which names a constraint by its id in its text, is `SetContent` through the copy's id map, and a `gid` the case already holds is removed (`SetGid`). A later use of a pattern whose identifier and version a copy has takes that copy when its content is the same, the tree, kinds, names, texts, expressions with what each names, tags, flags and references read through the map, the `gid` aside (the tree and a name's or an outside expression since #1770); it is refused with other content (`AF-EDIT-096`). Refused for a file that is not a pattern read strictly (`AF-EDIT-094`), a pattern with no identifier or no version (`AF-EDIT-095`), in a pattern file (`AF-EDIT-102`), and in a case with no root to hold it (`AF-EDIT-104`). Every other command that would create, change or delete an element of a pattern package is taken back and refused (`AF-EDIT-103`) | Decided (TP14); built 7 December 2026 (T4). Comparing content to reuse a copy, and where a copy goes when the case has several roots, are the builder's choice, proposed with T4 | SACM 2.3 §8.2, §9.2 (R35). libSACM's `CopyElements` keeps everything but the copied references as written (LIB-EDIT-018), so a `gid` would repeat (SACM-ID-003) and a label's id would name the pattern's constraint. Tested with a case that already holds the label's id, `ic_G2_label`: the copy's label names its own constraint, and the case's element is as it was (`crates/af-gsn/tests/use_pattern.rs`) |
| W81 | The pattern's structure built under a Goal | The pattern (R24) is read from its top, which must be one Goal (`AF-EDIT-098`), its nodes core GSN joined by support and context lines, the assurance claim points on those lines as W108 says, and choices as W86 says (`AF-EDIT-100` otherwise): no ball the view does not draw (AF-VIEW-016 to 018, which a use would drop), no node that names anything by reference, an expression in its descriptions or tags among them (named by the pattern's ids, which in the case would cross TP5's scopes or name nothing), no line that holds a note, a tag or a description naming anything by reference, for the same reason (`AF-EDIT-145`, the line named, #1770), and no line into a ball's branch from outside it besides the ball's own (a second parent, §1:2.2.2, which would be copied per instance under one parent, or dropped while the other needs it). On a Goal of the case with no support line below it (`AF-EDIT-097` otherwise; TP10), and refused where an add under it is (W70, CA4, MX21), that Goal stands for the top: `SetReferences(abstractForm)` to the copy's top when the top is uninstantiated, refused (`AF-EDIT-105`) when the Goal already has an `abstractForm` (SACM 2.3 §8.2 `[0..1]`: an instance is never linked again), and, when asked, its description set to the top's, its tokens replaced and its values those a use builds (below). With no Goal, a new top-level Goal in the package shown (W9), never a pattern package's (`AF-EDIT-103`). Every other node reached is made by `CopyElements` of the pattern's node into that Goal's argument package, once, or once per instance of the solid balls whose branches hold it: a ball inside a solid ball's branch is counted per instance of the outer one, so the count may differ for each (T7); none where a hollow ball above it is not included for that instance, and a Strategy's instance none when no Goal is made below it. The instances are made node by node in the pattern's order from its top, each node's in the order of its rows, outer rows first. Each instance: its implementation constraints and its multiplicity, label and participant tags deleted; `SetFlag(isAbstract, false)` and `SetReferences(abstractForm)` to the copy's element when the pattern's is uninstantiated; the `gid` of it and of everything it holds removed (descriptions, notes and tags keep theirs through `CopyElements`, so every instance would repeat them); each token of its name and descriptions replaced (a parameter asked once, or its row's value), in every value kept; of each text it holds (a description, and the content of a note or a tag left on it), only the values in the case's own two languages kept (#1222): English and its second, matched by primary subtag, as `EditLanguages` reads them (LG4) from the case's own texts before the use, the interface language being the second where they hold none but English. A value with no `lang`, or one that is no language tag, is in no known language (LG8) and is kept; a text of which nothing readable would be left, as it holds neither language, is built with every value it has; a name holds one value and is kept in whatever language it is. In a text in a language, as W92 reads one (a description, a ball's label, a translated tag; a note and another tag are values, kept as they are), the value with no `lang` (or an empty one) that is read as English (#1307: none in the text is tagged English), and a name with none, are built tagged as the case's English (`en`, or its own English tag): the text is the case's own and new, written in the language it is read in, so a case made in the editor holds no text with no language after a use (AF-LANG-001). A second value with no `lang` in the same text is left so, as W92 leaves it. The pattern's copy (W80) keeps every language of every text. Instantiate… (W90) keeps every value; its GSN identifier set by W10, counting no pattern package (TP13). Each relationship of the pattern made again among the instances, once per instance of its upper end in the view (its reasoning Strategy, else its target), its target and sources the instances on that instance's rows: one of a node the same solid balls hold, every instance of a node a solid ball below the upper end holds; with no name, its reasoning the Strategy's instance and its declaration kept, and every description, note and tag the pattern's relationship holds (`CopyElements`), built as an instance's are: the values kept, the `gid` removed, a token replaced in a description alone, by the values of its upper end; a constraint and a participant's text not, as on a node, the constraint being an abstract element's alone (SACM 2.3 §8.6), so the copy keeps it (#1770). The tag of a declaration replaced (`assuranceForge.gsn.declaration`, W87) is so on each line made, and its defeat is cleared by W88. Support under a Goal declared `needsSupport` develops it (W11). The answers must be exactly those the pattern asks, each value given (`AF-EDIT-101`): a parameter asked once, or a column of the innermost solid ball whose branch holds every use of it (TP11), where a token in the description of a line is used at the line's upper end, so that one a line beside a ball names is asked once, as one two nodes placed so use (#1770); but a line above a ball, one of whose ways down, or the confidence argument on it, reaches the ball, is made once for all the ball's instances and takes no column from its list: the token stays in its description, which AF-GSN-033 says of the line built, and the use is refused (`AF-EDIT-145`, the line named) where nothing would say it, no parameter declaring the token or no end of the line being an instance whatever is answered (a choice is none, as it is not built). A token only lines use is asked by the same rule, a column where a line inside the ball's branch names it; a ball inside a solid ball's branch answered once per instance of it, the answer naming that instance by `within`, the index of its row in the answer of each solid ball around it, outermost first; a ball inside a hollow ball only where it is included, an answer given under one left out taken, well formed, and nothing built from it (T4 answered every ball once, so a use it recorded holds one) | Decided (TP10 to TP13); built 7 December 2026 (T4); Use pattern…'s dialog 8 December 2026, its preview the same commands run on a copy of the document, nothing of the case changed. A ball under a ball built 8 December 2026 (T7), `AF-EDIT-099` retired. The order of the instances, the empty names of the relationships made, and pruning a Strategy with no Goal below it, are the builder's choice, proposed with T4; naming an inner ball's instance by the rows around it (`within`), a list's instance in the dialog by its line, so its inner answers follow it when lines move and are carried over when a line's text alone changes, each of several lines with the same text keeping its own, a deletion made letter by letter read as one (#1770), and asking an inner solid ball for one instance at least, as an outer one is, are the builder's choice, proposed with T7. The two languages alone decided by the maintainer on 14 December 2026 (#1222), replacing every language the pattern's node holds, which made a pattern's Japanese the second language of a case in English or with no tags; counting a value with no `lang` as a text left to read, and the same for a note's and a tag's content, are the builder's choice, proposed with #1222. Tagging English what is read as English, rather than leaving the instances out of AF-LANG-001's count (TP14 leaves out the copy alone: the instances are the case's own), is the builder's choice, proposed with #1307 | GSN v3 §1:3.5.4: instantiation must "meet all the core GSN rules, including uniqueness of element identifiers"; Table 1:3-2: the token in curly brackets is what is instantiated; §2:8.2.6: optionality is declared explicitly, so a hollow ball is answered; §2:8.2.7: "the number of elements may be dissimilar per instantiation, for example, there are three hazards associated with the brake control software but only two with fuel control", Figure 2:8-1's contributions counted per hazard, Table 2:8-1's three for fuel starvation and two for fuel exhaustion. SACM 2.3 §8.2: `abstractForm` names the abstract element an element instantiates; §8.5: a `MultiLangString` holds `value: LangString[1..*]`, so a text with fewer languages is as valid and one with none is not; §8.6: `name:LangString[1]`, one value, which cannot be cut down; §8.3: `lang` is optional, so a value may say none. LG2, LG4 and LG8 of [the languages plan](../roadmap/languages.md). `crates/af-gsn/tests/use_pattern.rs` (`issue_1222_…` for the languages), with the 99-command pattern (`pattern-file.sacm.xmi`) used with a list of commands and a pattern shaped as Figure 2:8-1 (`pattern-hazards.sacm.xmi`); through the session, its undo and its record, `crates/af-session/tests/use_pattern.rs`; through the contract and `propose`, `crates/af-api/tests/use_pattern.rs`; the dialog, `ui/e2e/use-pattern.spec.ts` |
| W108 | An assurance claim point on a line of a pattern used (W81), or of a branch instantiated (W90) | A point (E11) belongs to its relationship. Each relationship W81 makes again takes, by `SetReferences(metaClaim)`, in the pattern's order, the instance made for it of each confidence `Claim` the pattern's names: once per instance of the relationship's upper end, with everything below the Claim, its lines and their own points, built as W81 builds the pattern's nodes (tokens, `abstractForm`, declaration, `gid`, its tag `assuranceForge.gsn.acp`, which keeps a description one, R17). A ball or a parameter in a confidence argument is asked as one below the line's upper end is. A Claim whose identifier in the pattern is `ACP` and a number is numbered so again (W34); any other as its kind. A line the answers leave out, or that has no source, is not made, and its confidence argument with it. **In a package of its own** (W34): `CreateArgumentPackage` beside the use's package, under what holds it, per instance of the Claim, named as the pattern's package, in which the Claim's identifier, where it stands as a word, becomes the instance's and tokens are replaced ("Confidence ACP3" gives "Confidence ACP1"), then `-2`, `-3` … where a module of the case has the name (`AF-EDIT-059`); refused where a module may not go (`AF-EDIT-087`). **Refused** (`AF-EDIT-100`): a Claim that a line outside a ball's or an alternative's branch names too, since which instance it means is not said (two lines of one branch share one instance); a package of its own that holds anything but the one argument, a description or a tag of the package among them, or that a second Claim of is named, or that a line crosses; a `metaClaim` the view does not draw (AF-VIEW-012); and a context on a relationship (E7, AF-VIEW-009), which GSN does not draw, so that a use would multiply what nobody sees | Built 24 December 2026 (#962). Decided by the maintainer on 24 December 2026: one confidence argument per instance rather than one shared by all, and a context on a relationship stays refused. The package's name and what else is refused are the builder's choice, **proposed** with #962 | GSN v3 §1:5.1.1: "an Assurance Claim Point (ACP) can be used in GSN to indicate that a confidence argument is associated with an assertion in a risk argument. For each ACP there should exist a corresponding confidence argument": each instance's line is an assertion of its own, and its confidence argument speaks of that instance where its texts hold tokens. §1:5.2.3: "Each ACP should have a unique identifier"; §1:5.3.3: the point is on the inference as a whole, which W81 makes once with every instance as a source. No new carrier: `metaClaim`, W34's packages and R17's tag. `crates/af-gsn/tests/instantiate.rs` (`pattern-acps.sacm.xmi`) and `use_pattern_choice.rs` (`issue_962_*`), each read back strictly and written again to the same bytes; one undo step, `crates/af-session/tests/instantiate.rs`; `ui/e2e/instantiate.spec.ts` |

### The copy and its instances

What a case checks of a use (W80, W81): a parameter its instances leave
unfilled, and the copy removed only while no instance names it. `af-gsn`
(`commands::remove_pattern`) makes the removal one batch, and `af-session`
runs it as a command (`removePattern`), so it is undone in one step, made
again from its record, and taken by `propose` (TP15). Decided on 4 December
2026 by the [pattern templates plan](../roadmap/pattern-templates.md)
(TP14, the checks); built as its goal T5 on 8 December 2026.

| Rule | Made | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W82 | A pattern package (R35) removed | `DeleteElement` of the package with `DeleteRecursively`: it and all it holds, one batch. A Goal of the case that stands for the package's top (W81, TP10), the top uninstantiated, keeps nothing: in the same batch, before the delete, `SetReferences` clears its `abstractForm`, so one undo brings back both. Such a Goal is concrete, in no pattern package and drawn as a Goal: a `Claim` declared asserted, `needsSupport` or not at all, no citation and no ACP's description (R2, R3, R17). Its `abstractForm` names the top, read as a use reads a pattern's: the uninstantiated `Claim` of the copy, drawn as a Goal too, that no support or context line reaches, which no relationship names as its `source`, nor as its `metaClaim` (a confidence argument's Claim, W108, whose instances are instances as any). A package with another element that nothing reaches so, a Claim of any declaration, a Strategy, a Solution or a Context, uninstantiated or not, which only another tool makes, has no top to stand for: a Goal naming one is an instance as any, and keeps the package (#1770). An Assumption, a Justification, a Solution or anything else naming the top is an instance as before. Before it is offered, the delete is planned with the Goals' `abstractForm` taken off (`ScrubReferences`, `ApplyReferencePolicy` for the line it crosses into the copy), so AF-EDIT-062 and AF-EDIT-089 are still found. Refused for what is no pattern package of the case, the outermost abstract one, a package inside it included (`AF-EDIT-107`); while any other concrete element outside it names one of its elements by `abstractForm`, an instance (R36; `AF-EDIT-106`), as W54's AF-EDIT-051 refuses clearing the mark of an element so named; while anything else outside it refers to it or into it, an abstract element naming one by `abstractForm` included (`AF-EDIT-062`, as W59 says it); while it holds a link to an element of another file or content libSACM keeps without reading it, which would be lost unseen (`AF-EDIT-108`, as W59 refuses a module holding them); and while XMI metadata names it or what it holds (`AF-EDIT-089`). The guard that refuses every other edit inside a pattern package (`AF-EDIT-103`, W80) does not refuse its removal. The Case Explorer offers it on the copy's own row, unavailable with why | Decided (TP14: "it is removed whole, and only when no element outside it names one of its elements by `abstractForm`"); built 8 December 2026 (T5). The Goal standing for the top unlinked, not refused: decided by the user on 8 December 2026 (#880, option b), and built then. Refusing another reference with AF-EDIT-062, and what is not read with AF-EDIT-108, are the builder's choice, proposed with T5 | SACM 2.3 §8.2: an instance's `abstractForm` names an abstract element, which would name nothing once removed. Refused, the document is as it was; removed, written and read back strictly with no diagnostic, and the case's own view unchanged, the Goals standing for an uninstantiated top unlinked and any other instance still refusing (`crates/af-gsn/tests/pattern_instances.rs`); one undo step, made again from its record through JSON (`crates/af-session/tests/use_pattern.rs`); from the Case Explorer and by `propose` (`crates/af-api/tests/pattern_instances.rs`, `ui/e2e/pattern-instances.spec.ts`) |

**The check** (`af-gsn`, `parameters::tokens_left`; the plan's checks), in
a case, on what the view draws:

| Code | Severity | Requirement | Reported |
|---|---|---|---|
| AF-GSN-033 | Warning | GSN3-PAT-014 | Once per node that is an instance (R36) whose texts, as R34 reads a node's (its name, its statement in every language, a label), still hold a token that a parameter of its pattern package declares, its argument `tokens`, each once, in the order used, joined by a space. A token no parameter of that pattern declares, or in a node that is no instance, is plain text. A description an ACP shows (R17) that is an instance is read as a node is. Once too per line one of whose ends is an instance and whose description (W109) still holds one, its element the relationship, named by the nodes it joins, "G1 – S1, G2", and a line another line points at in brackets, "G5 – (G1 – G2)" (#1770). No repair: the value is the author's. §1:3.1.3: pattern elements are "all removed, or instantiated, in the final, delivered, version of the argument", as AF-GSN-011 says of the notation; a value given as a token, or one typed back, leaves the parameter unfilled (the plan's direction, item 2) |

### A module added, renamed and removed

How the Case Explorer adds an empty argument package, renames one and
removes one that holds nothing: MX15 (a) of the
[modular plan](../roadmap/modular-extension.md), built as its goal M2 on
4 December 2026. `af-gsn` (`commands::add_module`, `rename_module`,
`remove_module`, and `module_removal`, which the Case Explorer's menu asks)
applies each as one `sacm::edit::batch`, one undo step; each is a session
command, so an agent's `propose` takes it too. A GSN module is an
`ArgumentPackage` (mapping table [M]): nothing here is a mapping of its own.
The tests are `crates/af-gsn/tests/module.rs` and `ui/e2e/modules.spec.ts`.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W57 | A new module | `CreateArgumentPackage` with the name typed, without the space around it and without a language, as W34 and W51 name a package they make. It goes beside an argument package: the Case Explorer row's the menu opened on, else the one whose diagram is shown; as the last child of what holds that package, or at the top of the file when nothing does. With none, beside the first `ArgumentPackage` in document order; with no argument package, into the first `AssuranceCasePackage` at the top of the file; with none, at the top. It holds nothing. Its id is libSACM's generated one, unless another module has that as its name: then the next `argument_package_<n>` that is free (no element, part or preserved content holds it, and no reference or XMI metadata names it, so that none comes to name the new module: #778), that libSACM accepts and that no module has as its name, so the other keeps being drawn by its name. The interface shows it, and a Goal added from its empty canvas goes into it (W9). Refused for a name that is empty (AF-EDIT-058), or that another argument package, interface or contract module (W71) has as its name, without the space around it, or as its id (AF-EDIT-059); and beside what is not an argument package (AF-EDIT-060). Since M10 (MX21 a) it is refused where what would hold it is an `ArgumentPackage` that holds an argument (AF-EDIT-087, W76), and New Module… on the row of a module of modules (R32) adds one inside it (W75) | Decided (MX15 a); built (M2); amended 6 December 2026 (M10) | SACM 2.3 §11.1: "The packaging of structured arguments into 'modular' argument packages is enabled through ArgumentPackages"; §9.2, an `AssuranceCasePackage` holds `argumentPackage`. MX5: the name is the module identifier drawn, which "must uniquely identify an argument module" (GSN v2 §2.5.2.6). A name another module has, or is identified by, would make MX5 draw the id instead, so it is refused rather than drawn as something else |
| W58 | A module's name | `SetName` as W16 sets a node's name: the value replaced and its language kept, without the space around it. Only an `ArgumentPackage`, or a contract module (W73) (AF-EDIT-060); refused as W57 refuses a name (AF-EDIT-058, AF-EDIT-059), and for a name that is an `ExpressionLangString` (AF-EDIT-014). Its own name or id is not another module's. Nothing else changes: an away element's compartment, the A6 mark and an ACP's `[package]` label read the new name at the next revision (MX5, MX4) | Decided (MX15 a); built (M2) | W16, W57 |
| W59 | Removing a module | `DeleteElement` of the `ArgumentPackage` (`PackageDeletePolicy::DeleteRecursively`), with its own description, notes, implementation constraints and tagged values. Only an `ArgumentPackage`, or a contract module (W73) (AF-EDIT-060). Refused while it holds anything else (AF-EDIT-061): an argument element, an interface or a package, a link to an element of another file (a proxy), or content libSACM preserves without reading it; while anything outside it refers to it or to what it holds (AF-EDIT-062), by any reference libSACM indexes (`Document::referrers`), as W43 refuses a term: an `ArtifactReference` naming it (a module reference, MX17), an interface's `implements`, a citation; the deletion is also planned (`edit::check`), and a reference it is refused for is AF-EDIT-062, XMI metadata naming it or what it holds AF-EDIT-089 (#799); and while it is the only element at the top of the file (AF-EDIT-063), which libSACM does not write. When it is the package shown, the whole case is shown after it | Decided (MX15 a); built (M2) | MX15: "remove one that holds nothing". What it holds is an argument, removed node by node with what each removal takes (W18); what another element names would be left naming nothing (SACM-REF-001) |

### A node moved to another module

How **Move to Module…** (モジュールへ移動…) on a node's menu moves it, with
what is drawn under it only through it, into another module of the case:
decided by the maintainer on 18 December 2026 (#1359, option A of the
designer's write-up), amending MX12 (a) of the
[modular plan](../roadmap/modular-extension.md): the editor makes a line
between two modules by this move only, and every other change of parent keeps
AF-EDIT-020 (W22, W48, W96). `af-gsn` (`commands::module_targets`, which the
dialog asks, and `move_to_module`) applies it as one `sacm::edit::batch`, one
undo step; it is a session command (`moveToModule`), so an agent's `propose`
takes it too. A GSN module is an `ArgumentPackage` (mapping table [M]), and a
line between elements of two packages is read and drawn as MX12 (a) reads it
(A6): nothing here is a mapping of its own. The tests are
`crates/af-gsn/tests/move_to_module.rs`, `crates/af-session/tests/move_to_module.rs`,
`crates/af-api/tests/move_to_module.rs` and `ui/e2e/move-to-module.spec.ts`.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W105 | A node, with what is drawn under it only through it, moved into another module (#1359) | **What moves:** the node, and each node of its module drawn under it (by `SupportedBy`, `InContextOf` or a challenge) that every line into it reaches from what moves, found as a removal's spread is (W18), so a node also reached another way stays; with the relationships whose reasoning (a Strategy) moves, or whose every source moves, and the placeholders and ACP descriptions (R17) only those name. A line the module holds from nodes of other modules only to a node that moves goes with it, so the module holds no line between two modules it is neither of; so does one with no `reasoning` that would join nothing of the module any more, each end moving now, having moved before, or being another module's or another file's (#1771). A goal of the module made as an ACP's confidence argument (A9) on a line that moves goes with it, with what is under it only through it, when only lines that move name it so and no line reaches it. A node in a third module is not taken. **Writes:** `sacm::edit::MoveElement` of each into the chosen `ArgumentPackage`, in document order, its id kept and every reference to it untouched: each line stays, and the line to the parent, held by the moved node's module where the relationship moves with it (as 29 of the 30 sample cases of #1359 hold it), joins the two modules (MX12 (a)). **Which modules:** each `ArgumentPackage` of the case the view draws as a module or a contract module, in document order, each that cannot take the node listed with its reason. **Refused:** a node that is public, or one under it that moves (AF-EDIT-141, R26: its interface citation would publish nothing); a moved node an away element of the chosen module cites, or a moved away element that cites the chosen module (AF-EDIT-142: it would cite its own module, R22); an identifier the chosen module already has among its nodes (AF-EDIT-140, GSN v3 §1:4.2.2); a module of modules (AF-EDIT-086), a contract module (AF-EDIT-080), a pattern's copy (AF-EDIT-103), the module it is in (AF-EDIT-019), an element that is no module (AF-EDIT-060); a moved module reference that names the chosen module, or an argument that leads back to it, as AF-GSN-019 reads it (`wellformed::refers_back`, AF-EDIT-076); a move that changes the top goals of a module with no interface that a module or contract reference names, its own or the chosen one or one holding either, so that the reference would stand for other goals (V16), naming the reference (AF-EDIT-143); a node of a contract module (AF-EDIT-079) or of a pattern's copy (AF-EDIT-103); a choice (AF-EDIT-114, W83) and a node drawn neutral (AF-EDIT-002), as Move refuses them (W21); no node (AF-EDIT-011). **Asked first** when the move leaves away elements citing what is not public (AF-GSN-016), and did not before: a node that moves is public nowhere (AF-EDIT-141), so in a module that has an interface, or is in one that has, it is not published; and an away element that moves may leave the module where what it cites is seen. The dialog names those away elements and moves on the user's confirmation, the elements then reported; an agent's `propose` names them in `unpublished` (#1771). The editor's `moveToModule`; an agent's `propose` takes the same command | Decided by the maintainer on 18 December 2026 (#1359): the node and what is under it only through it; the line to the parent the moved node's module's; a public node, and one an away element of the chosen module cites, refused, saying which. Decided by the maintainer on 27 December 2026 (#1771): a move that leaves away elements citing what is no longer public lists them and goes on when the user confirms, as W67 has it | GSN v3 §1:4.1.1: a goal structure "can be partitioned into separate, but interrelated, modules"; §1:4.2.2: identifiers are unique within a module. SACM 2.3 §11.4: an `ArgumentPackage` holds any `ArgumentationElement`; §11.13: an `AssertedRelationship` has `source[1..*]` and `target[1]`, with no rule that they share a package. libSACM 0.7.3 `edit::MoveElement` keeps the id and every reference |

### An away element added

How the add menu adds an away goal, assumption or justification under a
node, and what the editor does near one: goal M3 of the
[modular plan](../roadmap/modular-extension.md) (MX6 to MX8, MX13), built on
4 December 2026; an away solution or context, its M4 (W66), built on
5 December 2026. `af-gsn` (`commands::away_choices`, which the add menu
asks, and `add_away`) applies it as one `sacm::edit::batch`, one undo step;
it is a session command (`addAway`), so an agent's `propose` takes it too.
What is written is what R19 and R25 read (the section "Away elements" above):
nothing here is a mapping of its own. The tests are
`crates/af-gsn/tests/away_add.rs` and `ui/e2e/away-add.spec.ts`. W95, an
away element's own text cleared as AF-GSN-015's repair (#742), is
`commands::clear_away_text`, the session command `clearAwayText`: it
deletes only what R12 keeps undrawn, and writes nothing R19 and R25 read.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W60 | An away goal, assumption or justification under a Goal or a Strategy | `CreateClaim` in the parent's argument package with an empty name; `SetFlag` `isCitation`; `SetReferences` `citedElement` to the element chosen; `SetAssertionDeclaration` `asCited`. It cites the element itself, never an interface's citation of it, which means the same (R20, decided by the maintainer on 17 December 2026, #1328). No description and no identifier of its own. Then joined as its kind is: an away goal by support, as W1 (`CreateAssertedInference`) under a Goal and W3 (`AddReference` to the Strategy's one inference's `source`) under a Strategy, with W11 when the Goal was undeveloped; an away assumption or justification as context, as W5 to W7 (`CreateAssertedContext`); an away goal as context when the user chooses it. Under a Strategy whose place for its first Goal is held (R16), the held place becomes the away goal, as it becomes a Goal (W3): its placeholder tag deleted and it cited. Where it may go is where its join may (W1 to W8, the same refusals). What may be cited: a node of another `ArgumentPackage` of the file that the view draws as the kind (MX7), a `Claim` that is not a citation, a held place or a counter goal; refused for an element of the parent's own package or of no package (AF-EDIT-064), and for anything else (AF-EDIT-065). Nor the parent or what it stands under, by support or context lines or through an away element repeating it in another module (AF-EDIT-018, as W22 refuses a move under itself): the argument would be circular, and the menu does not list it. Nor what would close a circle AF-GSN-025 or AF-GSN-035 reports (#1757, #1771): in support, a goal the parent supports through a module or contract reference (V16; AF-EDIT-018), which may be cited as context, as the dialog offers it; and, by either join, one that rests on a line whose confidence argument the parent is in (AF-EDIT-122). An away goal joined as context is a top goal of its module, which a reference naming that module then stands for (V16), so it is refused as support is where it closes a circle through one. The same element may be cited twice under one parent, as two Goals may say the same. The add menu lists a kind only where it can go and some other module holds one it may cite (AF-EDIT-064 otherwise). When an interface implements an argument package that holds the element chosen (the module has an interface), only what an interface publishes (R26) is cited, and of what is published only what the outermost module with an interface that holds it and not the parent publishes (as AF-GSN-016 reports; decided by the maintainer on 27 December 2026, #1755): anything else is refused (AF-EDIT-073), and the dialog lists of that module only what it publishes, saying so (MX6 c; built in M7). The dialog lists no module in a pattern package, which R35 says is no module of the case, and whose nodes the case's view does not draw | Decided (MX2, MX3, MX6, MX7); built (M3; the narrowing, M7; a pattern's copy left out of the dialog 8 December 2026, #888) | MX2 to MX4; SACM 2.3 §11.8, `asCited`: "the assertion is cited from another context". The narrowing (MX6 c): GSN v3 §2:9.6.7, "In case 4, an away-goal reference can only be made to a goal that exists in an interface that is directly visible to the module in which it is declared" (case 4 of §2:9.6.5: "An away-goal may be included"); with no interface, §2:9.2.2, sharing the argument "enables any reader to make reference to any element of the argument, though the author can indicate which elements are intended to be referenced by application of the public decorator". GSN v3 §1:4.3.8 and Table 1:4-2 for an away goal as context. It reads back as written: R19, with no AF-VIEW code and no new diagnostic |
| W61 | Nothing under an away element | An add, a move or a connection under an away element, and a term added as its context, are refused (AF-EDIT-066): it is developed in the module it cites, and its own declaration (`asCited`, MX3) would be changed by W11. A challenge of it is still added (W29): a counter goal or counter evidence is not its development | Decided (MX8 a); built (M3) | MX8: "it is a leaf, as a Solution is"; GSN v3 §1:4.3.2, an away goal is supported in the module it is defined in |
| W62 | An away element's identifier, name, statement and undeveloped mark | Refused (AF-EDIT-067): they are the cited element's, drawn from it at every revision (MX4, R19), and set there. A text the file gives it of its own is never set, only cleared (W95). An agent's proposal is checked the same way: its steps are made on a view without the linked files, which draws an away element of one neutral (AF-VIEW-020), so each step that writes such a text, or a further description or the statement's language, is checked against the view with the files read, of the node on the case and of the node the proposal leaves, an away element it adds among them, and the proposal is refused with AF-EDIT-067 at that step (#1366). Made again from its record, as the rebase, Make again, Accept and a review file make it, it is asked again, as W95's clear is: Accept and Make again refuse it with AF-EDIT-067 where the files read now draw the node away (#1366). Element Properties shows them read-only, with the module and Open in module, which shows the package that holds the cited element with it selected. W26 refuses the mark of an away goal with AF-EDIT-067, where it refused it with AF-EDIT-021 before M3 | Decided (MX4 a); built (M3) | MX4; Table 1:4-1, an away element is "an exact repetition" of the element it cites |
| W63 | Removing what an away element cites | Refused (AF-EDIT-068) when what W18 would delete holds an element that an away element not deleted with it cites, directly or through an interface's citation (MX9). The refusal names those away elements: each by the identifier it repeats and its module in the status line, from the core's `citedBy`; and by id after the code in a proposal's refusal (AF-REVIEW-028), which is what an agent reads. An away element itself is removed as any leaf is. A citation in an interface that publishes what goes is not an away element: it goes with it (W18) | Decided (MX13 a); built (M3) | MX13: refused "naming them"; a deletion would leave a `citedElement` naming nothing (SACM-REF-001), which R21 draws neutral |
| W66 | An away solution under a Goal, or an away context under a Goal or a Strategy | `CreateArtifactReference` in the parent's argument package with an empty name; `SetFlag` `isCitation`; `SetReferences` `citedElement` to the element chosen. No declaration (an `ArtifactReference` has none), no description, identifier or `referencedArtifactElement` of its own. Then joined as its kind is: an away solution by `CreateAssertedEvidence` to the Goal, as W4 joins a Solution, with W11 when the Goal was undeveloped; an away context by `CreateAssertedContext`, as W5. An away solution is never joined as context, nor an away context as support (Table 1:4-2); a held place under a Strategy is not taken, as a Solution does not take it. Where it may go is where its join may: an away solution not under a Strategy (AF-EDIT-003), neither under a Solution or a Context (AF-EDIT-001), as W4 and W5 refuse. What may be cited: an `ArtifactReference` of another `ArgumentPackage` of the file that the view draws as the kind (MX7), not a citation, not an away element and not counter evidence; refused for an element of the parent's own package or of no package (AF-EDIT-064), and for anything else, a Claim included (AF-EDIT-065). W60's other rules hold as they are: nothing above the parent cited, the menu listing a kind only where it can go and something may be cited, and with an interface only what it publishes (AF-EDIT-073; M7); W61 to W63 apply to it as to any away element | Decided (MX2, MX6, MX7, MX8); built 5 December 2026 (M4; the narrowing, M7) | R25; W4, W5; the narrowing as W60 (GSN v3 §2:9.6.7, §2:9.2.2; MX6 c); MX7: an away context "is an `ArtifactReference` citing a Context, which the editor writes as an `ArtifactReference` (W5)". GSN v3 Table 1:4-2: goal-to-away_solution under SupportedBy; goal-to-away_context and strategy-to-away_context under InContextOf. It reads back as written: R25, with no AF-VIEW code and no new diagnostic |
| W95 | An away element's own identifier, name and statement cleared (AF-GSN-015's repair) | **Where:** a node the view draws as an away element (R19, R25; AF-EDIT-011 otherwise), citing directly, through interface citations (R20) or into a linked file (R21), in any module, a contract module among them. **Operations,** one `sacm::edit::batch`, one undo step: `DeleteElement` of each `description` of the element (T3 reads the first as a statement; R12 keeps every one, undrawn); `DeleteElement` of each tagged value whose key's first value is `assuranceForge.gsn.identifier` (T1 reads the first); and, where its name has a content or a `lang`, `SetName` to an empty `LangString` with no `lang`, as W60 and W66 write one. The name is emptied, not removed: SACM 2.3 §8.6 gives every `ModelElement` one `name`, so a name removed would leave the file invalid. Nothing else of the element changes: its `isCitation` and `citedElement`, its declaration (`asCited`, or its kind's, R23), its `isAbstract` (R13), its other tagged values (a role, a ball, a vendor's), its notes, implementation constraints, `gid` and `xmi:id`; nor anything else of the file. What goes is what R12 keeps and never draws: the view draws the cited element's identifier, name and statement before and after (R19, R25; MX4 a), so the diagram, the exports and the registers do not change, and the element is then as W60 and W66 write one, which reads back by R19 and R25 with no AF-VIEW code and no new diagnostic. An element that gives none of these changes nothing. A description or tag that XMI metadata, or a reference to a part, names is refused, not deleted (AF-EDIT-089, AF-EDIT-015; #799, #802), the repair saying so. Made again from its record, as an agent's proposal accepted is, no linked file is read, so a citation by `href` into another file is taken as well (`clear_away_text_recorded`), as W66's add from its record cites into one without it (SF4); the proposal is refused as it is made (AF-EDIT-011) where the view with the linked files read does not draw it as an away element, on the case or, built on another proposal, on what that one leaves (AU4). Its accept and its Make again ask again, with the linked files read then: one that no longer draws it as an away element (a linked file changed or not read, AF-VIEW-026, AF-VIEW-027) is refused (AF-EDIT-011; Make again says the step is not made, AF-REVIEW-014), and the proposal stays stale (SF6), so the text the diagram then shows is never deleted. **Editor:** the Problems panel's repair of AF-GSN-015, made at the revision it was listed at (AF-EDIT-009); an agent's `propose` takes it as `clearAwayText` | Wanted in #742 (the repair "clears the away element's own text, so that only the cited element's text remains"; decided by the maintainer on 5 December 2026, after 1.0); built 17 December 2026. Deleting every description and every identifier tag, not only the first that T3 and T1 read, and clearing a text that agrees with the cited element's along with one that differs, are the builder's choice, proposed with #742 | GSN v3 Table 1:4-1: an away element's identifier is that of the referenced element and its text "an exact repetition of the text of the referenced element"; MX4 (a): none of its own, the cited element's read at every revision. R12, R19, R25: what the element gives of its own is kept and not drawn. SACM 2.3 §8.6: a `ModelElement` has one `name`, a `LangString` (W93). `crates/af-gsn/tests/away_text_clear.rs` (`w95_the_fixtures_away_solution_is_cleared_and_af_gsn_015_goes`: written and read back strictly with no diagnostic, the same document as the fixture without that text, drawn the same, AF-GSN-015 gone and no other problem come or gone; `w95_every_own_text_goes_and_nothing_else_of_the_element`), `away_checks.rs`, `metadata_deletes.rs` (`w95_an_away_text_metadata_names_is_not_cleared`), `linked.rs` (`w95_an_away_elements_own_text_is_cleared_against_the_linked_file_and_from_its_record`), `repairs.rs`; `crates/af-api/tests/away_text.rs` (one undo step, to the byte; an agent's proposal, of this file's away element and of one read through to a linked file); `ui/e2e/away-checks.spec.ts`, with `testdata/sacm/modular-checks.sacm.xmi` |

### The public decorator set and cleared

How the node menu and Element Properties make an element public, or clear the
mark: the inverse of R26, goal M7 of the [modular plan](../roadmap/modular-extension.md) (MX16,
MX6 c), built on 5 December 2026. `af-gsn` (`commands::set_public`, with
`commands::public_change` for why not) applies it as one
`sacm::edit::batch`, one undo step; it is a session command (`setPublic`), so
an agent's `propose` takes it too. W107 (#1361) does it in a module of
modules around the node's own (`commands::set_public_in`,
`commands::public_plan`; the command's `module`). The tests are
`crates/af-gsn/tests/public.rs` and `ui/e2e/public.spec.ts`.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W67 | Whether a node is public | **Set:** `CreateClaim` (for a node drawn from a `Claim`) or `CreateArtifactReference` (from an `ArtifactReference`) in the one `ArgumentPackageInterface` that implements the node's argument package, with an empty name; `SetFlag` `isCitation`; `SetReferences` `citedElement` to the node; a `Claim` also `SetAssertionDeclaration` `asCited`, as W60 cites, an `ArtifactReference` none, as W66. When no interface implements the package, first `CreateArgumentPackageInterface` in it, `implements` it, with no name and the id `<package>_interface` (or `_2`, `_3`, … the first that is free, so that no element, part or preserved content holds it and no reference or XMI metadata, such as an `xmi:Add`'s `addition`, comes to name the interface (#778), and that no module, interface or contract module has as its name), so that MX5 and R28 identify every module as before. The node menu offers it only in a case of more than one argument package: with one, no other module could cite it (Table 1:4-1, "can be referenced as an away element"); clearing a mark is always offered. Asked first when that interface narrows the module (MX6 c): the away elements in other modules that cite another of its elements, and would then be AF-GSN-016, are listed for the user to confirm or cancel; with none, nothing is asked and the status says the module now shares only its public elements; an agent's `propose` names them in `unpublished` instead. The module references whose goals that changes (V16) are named too: one to the module, or to a module in it with no interface, which stood for its top goals and stands for what an interface publishes; and one to a module that holds it, with no interface but in one that has, which stands for the node too when it is published there (#1771, #1755). Only a node an away element may repeat is made public (MX7): a Goal, Solution, Context, Assumption or Justification that is not a held place, counter goal or counter evidence, or itself an away element (AF-EDIT-070); a neutral node is AF-EDIT-002, one in no package AF-EDIT-005; refused when several interfaces implement the package (AF-EDIT-071). **Cleared:** `DeleteElement` of each citation held in an interface that reads through to the node and publishes it (R26), the citing before the cited; a citation in an interface of another module, which publishes nothing (R26), stays. An interface the editor made that this leaves holding nothing (no name, the id `<package>_interface` or `<package>_interface_<n>` of the package it implements, nothing else held, a description included, no element of another file, no content libSACM keeps without reading, and nothing naming it, no reference and no XMI metadata (#778)) is deleted after them, in the same batch and undo step, so the module shares everything again; any other interface stays. Refused while an away element cites one of them, the answer naming those away elements (AF-EDIT-072, as W63 names them), and when anything else refers to one (AF-EDIT-015, as W19): the diagram does not draw it. Between those citations only one citing another (`citedElement`, a promotion) goes with them; one naming another by any other link, such as `metaClaim`, refuses it too. Any other interface left with no citation stays, so the module still has an interface (AF-GSN-016 then warns of an away element citing it directly) | Decided by the user on 3 December 2026 (MX16: "set from the node's menu: a citation in the package's interface; one is made when the package has none; refused when it has several. It is cleared by removing that citation"); built 5 December 2026 (M7). The question before the first mark, and the interface removed with the last, decided by the user on 6 December 2026 (MX16: "warn, and switch back") | R26. SACM 2.3 §11.6 (an interface "refers to ArgumentationElements using isCitation=True that reside within the same ArgumentPackage", `implements:ArgumentPackage[1]`); §11.5's "'asCited' Claim" in an interface; formal SACM 2.3 §11.4 has no `interface` end from the package (only ptc/22-03-13 has one), so only `implements` is written. It reads back as written, strictly, with no diagnostic and no AF-VIEW code: R15 codes neither the interface nor a citation that publishes a node (#1327) |
| W107 | The modules of modules a public node is promoted in (#1361) | **Where:** the node's own argument package and each `ArgumentPackage` that holds it, one inside the next; any other module is refused (AF-EDIT-144). **Promoted** in one of them: a citation in the one interface that implements that package, made as W67 makes one, whose `citedElement` is the citation that publishes the node one module further in, not the node: a `Claim` declared `asCited`, or an `ArtifactReference`, as W67 writes by the node's class, and an interface made where the package has none. Every module between that does not publish it yet is written too, from the innermost out, beginning after the outermost that does; a citation the file has is never rewritten, one that cites the node itself (which R26 reads too) included. The node's own module alone is W67. **Its context:** a Goal promoted in a module around its own takes with it, at the same modules, each Context, Assumption, Justification and Goal joined to it by an `InContextOf` line, of the Goal's own package, that an away element may repeat (MX7); one its own module does not publish yet is published there as well. What another module's element stands for there (an away element, a module reference) and a neutral node are not published by this module, so are left. A context goes where the Goal does, in the same interface. **Refused** as W67 refuses: AF-EDIT-070, 002, 005, 082, and AF-EDIT-071 when several interfaces implement a module it would be written in. **No longer promoted** in a module: `DeleteElement` of the node's citations in the interfaces of that module and of every module around it, the citing before the cited; in its own module, or with the node menu's Clear the public mark, every one (W67). Refused as W67 refuses, for those citations alone (AF-EDIT-072, 015, 089). An away element that cites the node itself refuses nothing (MX13); those that then cite what is not public (AF-GSN-016) are named once it is made, as those a first interface leaves are. The context's promotions go with the Goal's, from the outermost module in, but for one still needed there: another Goal it is the context of is public in that module, the Goal was not public in it, or an away element, a relationship or XMI metadata names the citation; then it stays there and in every module in it. The context's citation in its own module's interface always stays: a file does not say whether it was made by the promotion or before it. Interfaces the editor made that this leaves holding nothing go as W67's do. All one `sacm::edit::batch`, one undo step | Decided by the maintainer on 18 December 2026 (#1361): a "Public in" group on the node, a module per checkbox; the outer interface cites the inner interface's citation; an outer module publishes every module between; a Goal's public context is promoted with it, and goes with it unless something else needs it. Built 23 December 2026. **Proposed with the build, not decided:** a context its own module does not publish is published rather than the promotion refused; it stays public in its own module when the Goal's mark goes; an away element or a module reference as context is left | GSN v3 §1:4.6.5: "Where a module contains other modules, the interface for the containing module can contain any element of the interface of any of the contained modules, in effect promoting the element from the contained module interface to the containing module interface. Where such a promotion occurs, this should ensure that the associated contextual elements for promoted goals are also promoted." What is promoted is an element of the contained module's *interface*, so the citation names that one. SACM 2.3 §11.6: an interface "refers to ArgumentationElements using isCitation=True" and `implements` its package; §11.5, an `asCited` Claim in an interface. The samples: `architecture.sacm.xmi` (`api_platform_SnG1` cites `api_SnG1`) and `nested-modules.sacm.xmi` (`api_system_BG1` cites `api_BG1`), which read strictly with no diagnostic. It reads back by R20 and R26 with no AF-VIEW code. `crates/af-gsn/tests/public.rs` (`w107_a_promotion_is_written_as_the_architecture_sample_has_it` and the other `w107_` tests) |

### A module reference added

How the add menu adds a module reference under a node, and what the editor
does near one: the inverse of R27, goal M8 of the
[modular plan](../roadmap/modular-extension.md) (MX17), built on 6 December
2026. `af-gsn` (`commands::add_module_reference`, with
`commands::reference_choice` for where one goes, which `away_choices`
carries for the add menu) applies it as one `sacm::edit::batch`, one undo
step; it is a session command (`addModuleReference`), so an agent's
`propose` takes it too. A contract reference is not added: the
[contracts plan](../roadmap/modular-contracts.md) makes the contract module
one would name (K2, W71), but CA8 does not add the reference. The tests are `crates/af-gsn/tests/references.rs` and
`ui/e2e/references.spec.ts`.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W68 | A module reference under a Goal, in support or as context, or under a Strategy as context | `CreateArtifactReference` in the parent's argument package with an empty name; `SetReferences` `referencedArtifactElement` to the one `ArgumentPackage` chosen. No description, identifier, citation or declaration of its own. Then joined: in support by `CreateAssertedEvidence` to the Goal, as W4 joins a Solution, with W11 when the Goal was undeveloped; as context by `CreateAssertedContext`, as W5. Where it may go is where that join may: in support not under a Strategy (AF-EDIT-003), neither under a leaf (AF-EDIT-001), a neutral node (AF-EDIT-002), an away element (AF-EDIT-066) or a reference (AF-EDIT-074). What it may name: an `ArgumentPackage` of the file, none in a pattern package (R35; AF-EDIT-060 for anything else, a binding included) other than the parent's, than one that holds the parent's, at any depth, and than one whose module references lead back to either (AF-EDIT-076; AF-GSN-019's reason and its chain), nor, in support, one a goal of which that the reference would stand for (V16) the parent supports, an away goal citing the parent and joined to nothing among them (AF-EDIT-018, the circle AF-GSN-025 reports), nor, by either join, one such a goal of which rests on a line whose confidence argument the parent is in (AF-EDIT-122, AF-GSN-035; #1757, #1771). The add menu offers Add Module Reference… where it can go and some module may be named, and its dialog lists the modules with one that may not be named marked with why, and asks support or context where the module chosen may be named by both | Decided (MX17 a); built 6 December 2026 (M8); a pattern's copy left out 8 December 2026 (#888), as R35 says it holds no module of the case. The menu item, its dialog and its offer under a Strategy as context only are the builder's choice, proposed with M8 | R27; W4, W5, W11. GSN v3 Table 1:4-2: goal-to-module_reference under SupportedBy and InContextOf, strategy-to-module_reference under InContextOf. §1:4.3.7. It reads back as written, strictly, with no diagnostic and no AF-VIEW code |
| W69 | Near a module or contract reference | An add, a move or a connection under one, and a challenge of one, are refused (AF-EDIT-074): Table 1:4-2 lists no line from either. Its identifier is refused (AF-EDIT-075): it is the module's, changed by renaming the module (W58); its name and statement are its own, set as W16 and W17 set any. A move keeps its relationship, as W23 keeps a Solution's or a Context's; a second parent (W49) is joined by `CreateAssertedEvidence` in support and `CreateAssertedContext` as context. One under no parent is given its first by a connection (W47); a move, which does not say support or context, refuses it (AF-EDIT-049, #1757). The module it names is not removed (W59, AF-EDIT-062: something outside refers to it). W38 does not renumber it | Decided (MX17 a); built 6 December 2026 (M8) | Table 1:4-1 ("{module Identifier}"), Table 1:4-2; §2:5.2.6 for the module description |

### The to-be-supported-by-contract mark set and cleared

How the editor marks a Goal to be supported by contract and clears the mark:
the inverse of R29. `af-gsn` (`commands::set_supported_by_contract`) applies
it as one `sacm::edit::batch`, one undo step.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W70 | The to-be-supported-by-contract mark of a Goal | **Set:** `SetAssertionDeclaration` `needsSupport` on the Claim, unless it is already, and its tag: the first `TaggedValue` with the key `assuranceForge.gsn.supportedByContract` given the content `true` (`SetContent`) and any other with the key deleted, or one made (`CreateTaggedValue`). An undeveloped Goal so becomes one to be supported by contract, the two being exclusive, and the status says the mark replaced the undeveloped one. **Cleared:** `DeleteElement` of each tag with the key, then `SetAssertionDeclaration` `asserted`, the default the writer omits. Only a Claim drawn as a Goal whose declaration is `asserted` or `needsSupport` and that is not a counter goal (AF-EDIT-078 otherwise: no away goal repeats a counter goal, MX7, so no contract module could take up its support); an away goal shows the cited goal's mark and is not given its own (AF-EDIT-067, W62). A Goal that a `SupportedBy` line leaves is not marked (AF-EDIT-077, §1:4.3.2); clearing is always allowed, so a mark the file left on a supported Goal (AF-GSN-020) is cleared. While a Goal has the mark nothing is added under it in support (W2 to W4, an away goal or solution W60 and W66, a module reference W68), and nothing moved or connected there in support (W22, W48): AF-EDIT-077; context still is. Marking it undeveloped (W26) deletes its tags, the same switch the other way. A stray tag, one R29 does not draw, is changed by setting the mark, and deleted by marking the Goal undeveloped (W26), which would otherwise make R29 read it. The session's `setSupportedByContract`, which `propose` takes | Decided (MX18 a: "set from the node's menu on a Goal, refused on a goal with support"); built 6 December 2026 (M9). Refusing support under a marked Goal, refusing a counter goal, AF-EDIT-077 for both directions, the switch with undeveloped both ways, and the menu item offered on every Goal it may mark, in a case of one module too, are the builder's choice, proposed with M9 | R29; W26. GSN v3 §1:4.3.2; Table 1:4-1 (as R29). It reads back as written, strictly, with no diagnostic and no AF-VIEW code |

### A contract module made and edited

How the Case Explorer makes a contract module, how its away elements are
added in its diagram, and how it is renamed and removed: goal K2 of the
[contracts plan](../roadmap/modular-contracts.md) (CA2 to CA4, CA8), built
on 6 December 2026. `af-gsn` (`commands::add_contract_module`, with
`commands::contract_participants` for the dialog's list; W72 through
`commands::add_away`, W73 through `rename_module` and `remove_module`)
applies each as one `sacm::edit::batch`, one undo step; each is a session
command (`addContractModule`, `addAway`, `renameModule`, `removeModule`), so
an agent's `propose` takes it too. A contract module is an
`ArgumentPackageBinding` (mapping table [M], CA1); nothing here is a mapping
of its own. Every refusal leaves the document as it was. Each write reads
back strictly with no diagnostic. The tests are
`crates/af-gsn/tests/contract_edit.rs` and
`ui/e2e/contract-module-edit.spec.ts`.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W71 | A new contract module | `CreateArgumentPackageBinding` with the name typed, without the space around it and without a language, as W57 names a module, and `participantPackage` the interfaces of the modules chosen, in the order chosen, a module chosen twice taking part once. Each module is an `ArgumentPackage` of the case's own, none in a pattern package (R35; AF-EDIT-060 otherwise), that one `ArgumentPackageInterface` implements: refused for one that none does (AF-EDIT-083) and one that several do (AF-EDIT-071, as W67). Two or more modules (AF-EDIT-084). It is held in the nearest `ArgumentPackage` or `AssuranceCasePackage` that holds every one of them, at any depth, or at the top of the file when none does (CA3). It holds nothing. Its name is refused as W57 refuses one (AF-EDIT-058, AF-EDIT-059), and a module's or contract module's name is now none of the other's. Its id is libSACM's generated one, unless a module or contract module has that as its name: then the next `argument_package_binding_<n>` that is free (as W57's: no reference or XMI metadata names it, #778) and no one's name. The interface shows it. New Contract Module… in the Case Explorer asks for the name and lists every argument package of the case's own, one that cannot take part unavailable with its reason | Decided by the user on 5 December 2026 (CA2, CA3, CA8, accepted as a set); built 6 December 2026 (K2); a pattern's copy left out 8 December 2026 (#882), as R35 says it holds no module of the case. The nearest holder as CA3's "the argument package that holds them all", the codes, the one interface per module, the names unique across modules and contract modules, and the generated id are the builder's choice, proposed with K2 | SACM 2.3 §11.5: `participantPackage:ArgumentPackage[2..*]`, its OCL requiring interfaces; GSN v3 §1:4.7.1, §1:4.7.3. D-PKG-HOMOG: libSACM accepts a binding held in an argument package or an assurance case package. It reads back as written, strictly, with no diagnostic: R30 draws it |
| W72 | An away element in a contract module | As W60 and W66 make one, in the binding: `CreateClaim` (an away goal, assumption or justification) or `CreateArtifactReference` (an away context) with an empty name, `SetFlag` `isCitation`, a Claim `SetAssertionDeclaration` `asCited`; `SetReferences` `citedElement` to the citation in a participant's interface that publishes the element chosen (R20, MX9), not to the element itself: that of the participant's module chosen, which may be a module or one around it that publishes the same element (W107), the dialog's row or an agent's `module`, refused when its interface does not publish it (AF-EDIT-085); the first that does when none is named, as by a connection (W96). On its canvas only its top away goal: an away goal, joined to nothing (the add menu's Add Away Goal…, with the contract module as its parent); anything else there is AF-EDIT-006. Under an away goal of it, as Table 1:4-2 allows: an away goal by support (`CreateAssertedInference`, W1), and an away context, assumption or justification as context (`CreateAssertedContext`, W5 to W7); an away solution, an away goal as context and anything else under an away element are AF-EDIT-066. What may be cited: what a participant's interface publishes (R26; AF-EDIT-085 otherwise), of the kind (AF-EDIT-065), never the parent or what stands above it, through the citations and through each contract reference naming the contract module, which stands above its top goals as V16 follows it (AF-EDIT-018). Nothing of its own: a Goal, Strategy, Solution, Context, Assumption, Justification, counter goal, counter evidence or ACP added there, or anything under an element of its own a file left there, is AF-EDIT-080 (CA4). An away element is removed as any leaf is (W18); a line between two as any line (W51) | Decided by the user on 5 December 2026 (CA4, CA6, CA8: "away elements added in its diagram as M3 adds them, from the participants' interfaces, and joined as Table 1:4-2 allows"); built 6 December 2026 (K2). Citing the interface's citation rather than the element, the top away goal added from the canvas, and which joins are refused are the builder's choice, proposed with K2. Amended by the maintainer on 27 December 2026 (#1771): the participant the user chose, no longer the first in document order | GSN v3 Table 1:4-2: goal-to-away_goal under SupportedBy, goal-to-away_context, away_assumption and away_justification under InContextOf; §1:4.7.3, only "elements that exist in module interfaces that have been made visible to it". SACM 2.3 §11.5's OCL: every element of a binding a citation (D-IFACE-CITE, SACM-PKG-001). It reads back as R20 reads it: an away element whose module is the interface |
| W73 | A contract module renamed and removed | As W58 and W59: `SetName`, and `DeleteElement` of the binding with its own description, notes, constraints and tagged values. Removed only when it holds nothing but those (AF-EDIT-061), when nothing outside refers to it or into it (AF-EDIT-062: a contract reference naming it included) and when it is not the only element at the top of the file (AF-EDIT-063). The Case Explorer offers Rename Contract Module… and Remove Contract Module on its row, the removal unavailable with its reason | Decided by the user on 5 December 2026 (CA8: "removed when empty, as W59 removes a module"); built 6 December 2026 (K2). Its renaming is the builder's choice, proposed with K2 | W58, W59 |
| W74 | What a contract module may not hold | Refused, as CA7 lists: a module or contract reference added in one (AF-EDIT-081); the public decorator and the to-be-supported-by-contract mark set on one of its elements (AF-EDIT-082), each mark cleared where a file left it (AF-GSN-022, 023 say so). What the editor still does not do there is refused with AF-EDIT-079: a move, a connection other than an away element's first parent (W47, #1629: a line removed there can be drawn again), a repair, a renumbering, a Strategy folded, an ACP linked, and the undeveloped, uninstantiated and multiplicity marks | Decided by the standard (CA7: Table 1:4-1, page 35, §1:4.7.3); built 6 December 2026 (K2). Clearing allowed, and what AF-EDIT-079 keeps, are the builder's choice, proposed with K2 | GSN v3 Table 1:4-1, §1:4.7.3; R30's checks AF-GSN-021 to 023 |
| W75 | A module inside a module | `CreateArgumentPackage` as W57 makes one, named and given its id as W57, as the last child of the `ArgumentPackage` chosen (`addModuleInside`). Only an `ArgumentPackage` (AF-EDIT-060: an interface, a contract module or the file's case package is not one); refused when that package holds an argument (AF-EDIT-087), so an empty module takes one and becomes a module of modules (R32). New Module… on the row of a module of modules adds inside it; on any other module's row New Module Inside… does, unavailable with its reason where AF-EDIT-087 refuses it. The module made is shown, and the status names the module it went into. Renamed and removed as any module (W58, W59): a module that holds modules is removed only once it holds nothing (AF-EDIT-061) | Decided by the user on 5 December 2026 (modular plan MX21 a: "New Module… on its row adds a module inside it"); built 6 December 2026 (M10). A command of its own rather than an option of W57's, New Module Inside… on a module with nothing in it, and the menu's words are the builder's choice, proposed with M10 | GSN v3 §1:4.1.3; SACM 2.3 §11.4; D-PKG-HOMOG. `nested-modules.sacm.xmi` with a module added inside reads back strictly with no diagnostic |
| W76 | Either an argument or modules | A package holds either an argument or modules (MX21 a), counted as R32 counts it. **A node** is refused in an `ArgumentPackage` that holds an argument package (AF-EDIT-086): a Goal from its canvas, anything added under one of its nodes (W1 to W8), an away element (W60, W66), a module reference (W68), a term as context (W44), a counter goal or counter evidence (W31), and an ACP described in it (W34); the menu leaves each out, and a canvas whose Goal is refused opens no menu and says why in the status. **A module** is refused in an `ArgumentPackage` that holds an argument (AF-EDIT-087): a new module beside one (W57) or inside one (W75), and an ACP's confidence argument whose package would go there (W34). A package with no `ArgumentPackage` above it (the top of the file, an `AssuranceCasePackage`) takes either. A mixed package a file has keeps its elements: they are edited, moved, joined and removed as any (a move or a connection changes lines, not the package that holds a node), and only a new node or module is refused | Decided by the user on 5 December 2026 (modular plan MX21 a: "the editor refuses to add a node to a package holding modules, or a module to a package holding nodes, with codes"); built 6 December 2026 (M10). The codes, an ACP's description and argument counted as a node and a module, and edits inside a mixed package allowed are the builder's choice, proposed with M10 | SACM 2.3 §11.4; libSACM SACM23-VAL-012 (SACM-PKG-001), with an interface or binding exempt (D-PKG-HOMOG). Every refusal leaves the document as it was |

### The undeveloped mark

How the editor marks a Goal undeveloped and clears the mark: the inverse of
R3. `af-gsn` (`commands::set_undeveloped`) applies it as one
`sacm::edit::batch`, one undo step. Decided on 26 November 2026 for
milestone 2, step 5.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W26 | The undeveloped mark of a Goal | `SetAssertionDeclaration` on the Claim: `needsSupport` to mark it, `asserted` to clear the mark. Only a Claim drawn as a Goal whose declaration is `asserted` or `needsSupport` (AF-EDIT-021 otherwise; AF-EDIT-067 for an away goal, W62): the declaration is the one slot, and on an Assumption or a Justification it says what the element is. A Goal that a `SupportedBy` line leaves is not marked (AF-EDIT-022); clearing is always allowed, so a mark the file left on a supported Goal (AF-GSN-010) is cleared. Marking a Goal undeveloped also deletes its to-be-supported-by-contract tags (W70), drawn or not: the two marks exclude each other, and a tag left would make R29 read the other. A Strategy is marked by a tag (W113) | Decided | R3; "`undeveloped` occupies the declaration" above; GSN v3 Table 1:2-1 (page 18): the decorator "can apply to goals … and strategies" (below); GSN well-formedness: an undeveloped element has no `SupportedBy` children; W11 clears the mark the same way when support is added |
| W113 | The undeveloped mark of a Strategy | The tag R39 reads. Marking: `SetContent` `true` on the first `TaggedValue` with the key, any other deleted, or `CreateTaggedValue`. Clearing: `DeleteElement` of every one. A Strategy that a `SupportedBy` line leaves is not marked (AF-EDIT-022); clearing is always allowed, so a mark left on a supported Strategy (AF-GSN-010) is cleared. A Goal added, connected or moved under a marked Strategy clears the mark in the same batch, as W11 does a Goal's; context does not. Refused in a contract module (AF-EDIT-079), and while XMI metadata names a tag that goes (AF-EDIT-089) | Decided by the maintainer on 24 December 2026 (#1636), replacing "no mark" of 26 November 2026 | R39; GSN well-formedness: an undeveloped element has no `SupportedBy` children |

**Which elements may be undeveloped.** GSN v3 Table 1:2-1 (page 18): the
undeveloped decorator "indicates that a line of argument has not been
developed. It can apply to goals … and strategies." The combined
undeveloped-and-uninstantiated decorator "can be applied to any GSN element
that the undeveloped decorator can be applied to" (Table 1:3-2, page 28). A
counter goal is a dialectic use of the core Goal (§1:6.2.2), and the
dialectic definitions "apply to all the other 'forms' of goals … i.e. …
undeveloped, public/private, away, as applicable" (§1:6.2.6), so a counter
goal may be undeveloped too. Traced on 28 November 2026.

This project reads that permission as the whole list: a Solution, a Context,
an Assumption or a Justification is not given the mark, since none is a line
of argument still to be developed. The standard says what the decorator can
apply to, not what it cannot. An away goal shows the cited goal's mark
and is not given its own (R19, W62); the to-be-supported-by-contract mark,
which excludes it, is R29 and W70.

**A Strategy is not marked undeveloped: SACM 2.3 cannot hold it.** GSN v3
allows the mark on a Strategy (Table 1:2-1, above). Decided on 26 November
2026, from the GSN Metamodel Specification v2.2 (July 2021),
§2.1, Figure 2:

- The metamodel gives `Strategy` its own attribute, `+undeveloped: boolean`,
  as it gives `Goal` one. It is an attribute of the GSN class, not of SACM.
  `Strategy` extends SACM `ArgumentReasoning`, which is an `ArgumentAsset`
  and not an `Assertion`, so it has no `assertionDeclaration`.
- The metamodel strikes `needsSupport` out of `AssertionDeclaration` and pins
  every `Assertion` to `asserted` (OCL `Context::Assertion`). The mapping onto
  pure SACM is left out: "If a model is transformed from GSN to SACM then the
  appropriate AssertionDeclaration must be applied to each SACM Claim to
  reflect the nature of the GSN element … These transformation rules are not
  included in this metamodel specification" (page 6).

A Goal's mark therefore has a SACM 2.3 carrier, `needsSupport` on its Claim
(R3, W26), and a Strategy's has none. The candidate considered, `needsSupport`
on the inference the Strategy is the `reasoning` of, says something else in
SACM: that the inference from the premises to the conclusion needs support,
not that the Strategy is undeveloped. No tool was found that reads it so, and
writing it would invent a mapping. **Decided by the maintainer on 24 December
2026** (#1636): a tag of our own, `assuranceForge.gsn.undeveloped` (R39,
W113), until SACM 2.4, whose beta has `needsDevelopment` on every element, is
final. Another tool keeps the tag and does not know what it means. The gap is
row 15 of [`sacm-gsn-metamodel-gaps.md`](sacm-gsn-metamodel-gaps.md).

### The uninstantiated mark

How the editor marks a node uninstantiated and clears the mark: the inverse
of R13. `af-gsn` (`commands::set_uninstantiated`) applies it as one
`sacm::edit::batch`, one undo step, from the node's menu. Decided on
3 December 2026 by the [pattern plan](../roadmap/pattern-multiplicity.md)
(PT9), built as its goal G1.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W54 | The uninstantiated mark of a node | `SetFlag(isAbstract)` on the element the node draws: `true` to mark it, `false` to clear the mark. Any node of a known kind: a Goal, a Strategy, a Solution, a Context, an Assumption or a Justification, undeveloped or not; a node drawn neutral is not (AF-EDIT-002). Nothing else changes: the declaration, and with it the undeveloped mark (W26), is the user's to set apart. Refused when clearing it would leave the element concrete while it has an `ImplementationConstraint` (AF-EDIT-050) or another element names it as its `abstractForm` (AF-EDIT-051); and when marking an element that names an `abstractForm` of its own (AF-EDIT-052). Clearing is refused too while the element records a ball, `assuranceForge.gsn.multiplicity` = `many` or `optional`, and a `SupportedBy` or `InContextOf` line reaches it (AF-EDIT-056, W55); a tag no line reaches decorates nothing (AF-VIEW-016) and does not hold the mark, before the constraint a solid ball's label is | Decided (3 December 2026, pattern plan PT9); the ball's refusal built 4 December 2026 (G3) | The attribute table: `uninstantiated` ↔ `isAbstract` (SACM 2.3 §8.2: "to indicate whether an element is part of a pattern or template"). GSN v3 Table 1:3-2: "any GSN element type". §8.6: implementation constraints are specified only on an abstract element; §8.2: `abstractForm` is given to a concrete element, and names an abstract one. libSACM's validation reports each as SACM-ABS-001, so the editor refuses rather than write a file it would report. Pattern plan PT9: "clearing the uninstantiated mark while a ball or a constraint needs it is refused, naming the line"; the element below a ball is a class of instances (PT6) |

### Multiplicity and optionality set

How the editor sets a line's ball and a solid ball's label: the inverse of
R18. `af-gsn` (`commands::set_ball`, and `commands::set_text` with
`TextField::MultiplicityLabel`) applies each as one `sacm::edit::batch`, one
undo step: the ball from the line's menu (Multiplicity: None, Many,
Optional), the label from Element Properties of the node below. Decided on
3 December 2026 by the [pattern plan](../roadmap/pattern-multiplicity.md)
(PT2 to PT7, PT9), built as its goal G3 on 4 December 2026.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W55 | The ball of a line: many, optional, or none | On the element at the line's lower end (PT2): `SetTaggedValue(assuranceForge.gsn.multiplicity)` = `many` or `optional`, which sets the first tag with the key or makes one, and `DeleteElement` of any other tag with the key; with `SetFlag(isAbstract, true)` when the element is not abstract (PT6), so both decorators appear in one step. A hollow ball takes no label: set on an element with a label, the label tags (`assuranceForge.gsn.multiplicity.label`) and the implementation constraints of its own they name are deleted with it. None deletes every multiplicity tag, and the label with it; the mark stays, the user's to clear (W54), save on a choice, whose mark is its ball's and goes with it where nothing else needs it (W91); and the element's other constraints are never changed (PT5). Only on a line drawn as `SupportedBy` or `InContextOf`: not a challenge, nor a line drawn neutral, such as a cited one (AF-EDIT-053); a line the view does not draw is AF-EDIT-011, and a node drawn neutral AF-EDIT-002. A ball is refused when the element is reached by several such lines (AF-EDIT-054, PT7); None is offered there only to remove a multiplicity tag a file has (AF-VIEW-017), and with none to remove the item is refused; a ball is refused on an element that names an `abstractForm` and is not abstract, which the mark would make abstract (AF-EDIT-052). A ball set to what the file records, on an abstract element, changes nothing; so does None where no multiplicity tag is, a label tag left there (AF-VIEW-018) being the file's. On the line into a choice the element is the choice, and None clears its mark too, as W91 says | Decided (3 December 2026, pattern plan PT2 to PT7, PT9); built 4 December 2026 (G3); on a choice, 13 December 2026 (W91) | R18 and the section [Multiplicity and optionality](#multiplicity-and-optionality-r18-e13): what is written reads back as the ball chosen, with no code. GSN v3 Table 1:3-1: a hollow ball is "optional" and takes no label; §1:3.2.2: "decorators on all existing GSN relation types", which a challenge is not. SACM 2.3 §8.6: an `ImplementationConstraint` only on an abstract element (SACM-ABS-001), so the mark comes with the ball rather than leave a label on a concrete one. Removing the label with a hollow ball or none was chosen over refusing the change: the label is the ball's ("the optional label next to the ball", Table 1:3-1), the status says it went, and undo restores it |
| W56 | A solid ball's label | Only where the line into the node draws a solid ball (AF-EDIT-057); an empty text, which removes the label, where it draws either ball, so a label a file put under a hollow ball is removed alone (W65). The label is the constraint R18 draws: when every label tag of the element names the same `ImplementationConstraint` of its own, the value of that constraint in the language chosen is set by `SetContent`, or added, the other values kept, as W17 sets a statement (LG1). Otherwise `CreateImplementationConstraint` on the element, its text tagged with the language chosen (W17), then `SetTaggedValue(assuranceForge.gsn.multiplicity.label)` = its `xmi:id`, which repoints a label tag naming no constraint of the element, and `DeleteElement` of any other label tag. The text is set without the space around it; an empty text deletes the label tags and the constraints of the element they name, in every language, except in a pattern when the language chosen holds text and another language's value does too: the value in the language chosen is then emptied alone, as W17 empties a statement's, under either ball, as a removal is, and the node is not marked (LG1, #837). An element that is not abstract is marked (`SetFlag(isAbstract, true)`), as W55 marks it, and an instance (`abstractForm`) is refused (AF-EDIT-052). A text that is a terminology expression's value is AF-EDIT-014 | Decided (3 December 2026, pattern plan PT5, PT9); built 4 December 2026 (G3) | PT5: the label is an `ImplementationConstraint` of the element (SACM 2.3 §8.8: what "must be satisfied whenever a referencing ModelElement is to be converted from isAbstract = true to isAbstract = false"), named by a tag on the element because §8.6 gives a constraint no tagged values (R18). The element's other constraints are its own rules: never drawn as the label, never changed by setting it. GSN v3 Table 1:3-1: "the optional label next to the ball indicates the cardinality" of a solid ball; a hollow ball has none |

A second parent is refused for an element that records a ball (W47,
AF-EDIT-055): the ball is the element's, and GSN means it on one line (PT7).
### A choice added, labelled and removed

How the editor makes a choice, labels it and removes it: the inverse of
R37. `af-gsn` (`commands::add_choice`, `commands::set_text` on a choice's
statement, `commands::remove_choice`) applies each as one
`sacm::edit::batch`, one undo step, from the Goal's menu (Add choice), the
choice's Element Properties (Label) and the choice's menu (Remove choice);
`af-session` runs them as commands (`addChoice`, `setText`,
`removeChoice`), so `propose` takes them. Decided on 3 December 2026 by
the [pattern plan](../roadmap/pattern-multiplicity.md) (PT10 b), built as
its goal G5 on 9 December 2026. Only in a pattern file (W65).

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W83 | A choice added below a Goal, over its support lines | The Goal's `SupportedBy` lines all go to Goals, two or more (`AF-EDIT-110` for fewer), each by an `AssertedInference` with no `reasoning` that names the Goal as its `target`: `CreateArgumentReasoning` in the package of the first, a `TaggedValue` `assuranceForge.gsn.role` = `Choice` on it, and `SetReferences` of that inference's `source` to every alternative and its `reasoning` to the choice; the other inferences, one per line as W1 adds them, are deleted (`DeleteElement`), as W39 folds them. One batch. Context lines and challenges stay. The choice is selected, with no label (any number). Refused: a line to a Solution or another kind than a Goal, a neutral or cited line, or a relationship that is not an `AssertedInference` (`AF-EDIT-111`); a line to a Strategy, a Strategy itself, or a Strategy added under a choice (`AF-EDIT-112`, G5-Q2); an inference that holds or carries anything a merge would lose: something refers to it, a `metaClaim`, an ACP, content other than its name, a declaration other than asserted, or a source no line draws (`AF-EDIT-015`); a node that is not a Goal (`AF-EDIT-021`), a choice (`AF-EDIT-114`), an away goal (`AF-EDIT-066`), in a contract module (`AF-EDIT-079`); in a case (`AF-EDIT-069`); XMI metadata naming an inference deleted (`AF-EDIT-089`). A new Goal added under a choice (W1) is one more source of its inference, as under a Strategy; nothing else is added under it (`AF-EDIT-111`) | Decided (PT10 b); built 9 December 2026 (G5). Merging W1's inferences into one, and refusing evidence as an alternative, are the builder's choice, proposed with G5 | GSN v3 §2:8.1.5: "alternative lines of argument used to support a particular goal"; Table 1:3-1 counts "supporting elements". SACM 2.3 §11.13: one inference, one `reasoning`, so the alternatives share an inference, as a Strategy's premises do (E1). Undone in one step and made again from its record (`crates/af-session/tests/session.rs`); written and read back strictly (`crates/af-gsn/tests/choice.rs`) |
| W84 | A choice's label | The statement, as W17 sets one, in the language chosen, the other languages kept (LG1); and the bound: the one the text written says, else the one R37 reads from the values that result. With m, the first `upperBound` tag set to m (`SetContent`) or made (`CreateTaggedValue`), any other deleted; with none, no value saying one, every `upperBound` deleted. Values that say different bounds, the text written saying none (another language's label not yet edited), leave the tags as they are: an edit in one language never deletes the bound. Labels whose languages say different bounds are reported by R37 (AF-VIEW-025) until each is edited to agree. Where the bound is written, every `lowerBound` is deleted: the editor writes the upper bound alone, "a single number". An empty text deletes the descriptions and every bound tag, except in a pattern when the language chosen holds text and another language's value does too: the value in the language chosen is then emptied alone, as W17 empties a statement's, and the bound follows the values left (LG1, #837). One batch. The identifier and name of a choice are not set (`AF-EDIT-114`). Refused in a case for a text that is not empty (`AF-EDIT-069`, W65); an empty one removes the label there. Refused while XMI metadata names a tag deleted or a value dropped (`AF-EDIT-089`, #802) | Decided (PT10 b: "1 of 3" is `upperBound` = 1; a label that is a parameter stays text, with no bound); built 9 December 2026 (G5). Deriving the bound from the label, never set apart, so that the two cannot disagree, is the builder's choice, proposed with G5 | GSN v3 Table 1:3-1, §2:8.1.7; SACM 2.4 beta 1 §15.1.1. `crates/af-gsn/tests/choice.rs` ("1 of 3", a parameter, an empty label, each written and read back strictly; a label in English and Japanese edited in one) |
| W85 | A choice removed | `SetReferences` of `reasoning` to none on each inference that names the choice, then `DeleteElement` of the choice with what it holds. One batch. The alternatives stay, sources of the one inference to the Goal: the same support, as one inference with several sources means as several do (W1, W39). Refused while anything else refers to the choice (`AF-EDIT-015`), in a contract module (`AF-EDIT-079`), and while XMI metadata names it (`AF-EDIT-089`). Taken in a case as in a pattern file (W65). The generic removal (W18) refuses a choice (`AF-EDIT-114`): Remove choice is its removal | Decided (PT10 b, TP19: "a case … offers only its removal"); built 9 December 2026 (G5). Keeping one inference rather than splitting it back into W1's one per line is the builder's choice, proposed with G5 | SACM 2.3 §11.13: `reasoning` is optional, so the inference stands without it. Added then removed, the document reads as before (`crates/af-gsn/tests/choice.rs`); undone in one step (`crates/af-session/tests/session.rs`) |
| W86 | A choice in a pattern used (W81) | A choice is not built: the use builds the alternatives chosen, each with all below it, and no diamond. Each alternative is answered as a hollow ball is, included where chosen, its answer the choice's: `choices`, each naming the choice's element, `within` as W81 names an inner ball's instance (the rows of the solid balls around it, outermost first), and `chosen`, the alternatives by the pattern's element ids. The count is exactly m for a label that R37 reads as "m of n" (`upperBound` = m), and one at least, up to all of them, for any other label, a parameter among them, or none; another count is refused (`AF-EDIT-115`). Only the alternatives built count: one chosen whose own ball is answered as left out, or with no instance, does not, and one built several times counts once (decided by the maintainer on 27 December 2026, #1770). An answer that names an alternative twice or one the choice does not have, or is missing or not asked, is refused with `AF-EDIT-101`. A choice under a solid ball is answered once per instance of it; a choice or a ball inside an alternative only where that alternative is chosen, an answer given under one not chosen taken, well formed, and nothing built from it (as W81 for a hollow ball). A parameter is asked as W81 says whatever is chosen: one that only an alternative's branch uses is asked once even where that alternative is not chosen, as one only a hollow ball's branch uses is (TP11). The line into the choice is made again as one `AssertedInference` from the chosen alternatives' instances to the Goal's instance, with no `reasoning`: the same support, as one inference with several sources means as several do (W1, W85). The choice's label is not copied, so a token only it uses is not asked. A ball on the line into it is the choice's, asked and built as W91 says. Refused (`AF-EDIT-100`): a choice not supported by exactly one line from a Goal, or over anything but Goals; a Strategy above or below it (G5-Q2, decided to stay refused); a bound greater than its alternatives; a second choice below the same Goal (the editor makes one over all its support lines, W83, and the dialog names a choice by its Goal); a choice the view reports (AF-VIEW-024, AF-VIEW-025). A review report holding a use with `choices` is version 7, and a recovery copy version 10; an older version holding one is not read | Built 9 December 2026 (T9). Exactly m for "m of n", one at least for any other label (a parameter among them, so the label is not resolved from the values), the line with no reasoning, an answer under an alternative not chosen taken, a parameter asked whatever is chosen, refusing a second choice below one Goal, and the codes, are the builder's choice, proposed with T9 | GSN v3 Table 1:3-1: the label "indicates the cardinality", and "if no label is included then the cardinality can be any value from one to the number of supporting elements"; Figure 1:3-1's "1 of 3"; §2:8.1.5: "alternative lines of argument used to support a particular goal"; §2:8.1.7's "1 out of n" and "2 out of 3". Against exactly m: §2:8.1.3 words a choice "at least two out of five", which a label in that form, not "m of n", leaves at one at least here. §1:3.5.4: an instance meets the core GSN rules, which have no choice. SACM 2.4 beta 1 §15.1.1: an `upperBound` alone is "a single number". `crates/af-gsn/tests/use_pattern_choice.rs` with `pattern-choice.sacm.xmi` (Figure 1:3-1) and `pattern-choice-nested.sacm.xmi` (a choice under a solid ball, and one labelled by a parameter inside an alternative); `crates/af-session/tests/use_pattern.rs`; `crates/af-api/tests/use_pattern_choice.rs`; `crates/af-mcp/tests/stdio.rs`; `ui/e2e/use-pattern-choice.spec.ts` |
| W90 | Instantiate…: a pattern drawn inside a case instantiated through a pattern package (TP17) | **Where.** Offered on a node of a case's argument that is pattern notation (uninstantiated, a choice, or below a ball), or on a Goal whose branch holds such a node; the branch hangs from the nearest Goal at or above it that is concrete, drawn, not away or a reference, and above every node of pattern notation on the way up, each node below it on the way with one parent (`AF-EDIT-124` otherwise; a second parent of the Goal or above it is the case's). A node inside a pattern package the case holds is refused (`AF-EDIT-103`). The branch is every node below that Goal by its lines, the Goal's own context only where it is pattern notation; it must hold pattern notation (`AF-EDIT-123`), and nothing outside it may name one of its elements, nor a line of it name anything but the branch and the Goal (`AF-EDIT-125`): the Goal's own context reached from below too is refused so, and so is a context on a line of the branch, a relationship to a relationship, which has no GSN form and which the view does not draw (E7). **An assurance claim point** on a line of the branch (E11, #962) goes with it: the confidence `Claim` its relationship's `metaClaim` names and every node below it, with their lines and the points on those, through any chain. One in an `ArgumentPackage` of its own (W34) goes as that package, whole; it is refused (`AF-EDIT-125`) when the package holds an argument element that is not this confidence argument's, or when anything outside the branch names one of its elements, another line's `metaClaim` among them. Notation in a confidence argument counts as the branch's; from an uninstantiated confidence `Claim` the way up goes on from the upper end of its line, and it is refused when that line is the Goal's own context, which stays (`AF-EDIT-124`, or `AF-EDIT-123` where the branch holds no notation). In a pattern file `AF-EDIT-102`. **Operations,** one batch: `CreateAssuranceCasePackage` below the case's root `AssuranceCasePackage` (`AF-EDIT-104` with none), named the Goal's GSN identifier, `SetFlag` `isAbstract`, `CreateTaggedValue` `assuranceForge.pattern.identifier` = that identifier (`-2`, `-3` … when a pattern package of the case has it already) and `assuranceForge.pattern.version` = `1` (R35); `CreateArgumentPackage` in it, named as the Goal's own package; `CopyElements` of the Goal into it, the pattern's top, then `SetGid` removed on whatever of the copy has one and its `abstractForm` cleared; `MoveElement` of each node and relationship of the branch into it, in document order, and of each confidence argument's own package into the pattern package after it, each keeping its SACM id, its identifier tag and its notation (TP13: a pattern's identifiers are its own); `SetReferences` `target` of each moved relationship that named the Goal to the copy. Then the package is used on the Goal as W81 uses a copy (T8: `copy_as_pattern`, found the same as itself, so nothing is copied again), but in every language its texts hold (they are the case's own, so the use brings in none the case does not have, and a language beyond its two is kept, LG2; #1222): the Goal keeps its statement, has no `abstractForm` as the top is concrete, and the instances are built below it, numbered by W10, which counts nothing of the package. What the branch's lines hold is built on the lines made, as W81 says (#1770). A refusal of W81's (`AF-EDIT-100`, `AF-EDIT-101`, `AF-EDIT-115`, `AF-EDIT-145`) takes the move back with the use. **Answers** name the moved elements by their ids in the case, which the form read from the branch (`branch_pattern`) gives. `propose` takes it as `instantiate`. | Built 9 December 2026 (T10). The package's name, identifier and version, the Goal offered, the Goal's own context left in the case, and the moved elements keeping their ids are the builder's choice, proposed with T10 | GSN v3 §1:3.1.3: pattern elements "all removed, or instantiated, in the final, delivered, version of the argument"; TP17 (a), decided by the user on 4 December 2026: the branch moved into a pattern package of the case, then used as TP10 to TP14 say, keeping the pattern beside its use. §1:3.5.4: "uninstantiated identifiers in a template only need to be unique within the template". SACM 2.3 §8.2: `abstractForm` names the abstract element an element conforms to, which stays in the case. The points, #962, 24 December 2026: GSN v3 §1:5.1.1, "For each ACP there should exist a corresponding confidence argument", so a line does not leave its own behind; `metaClaim` is the carrier decided (E11). `crates/af-gsn/tests/instantiate.rs` with the 99-command argument drawn in a case (`pattern.sacm.xmi`, #670) instantiated with a list of commands, written and read back strictly with no diagnostic, and with a point of each kind on its lines (`pattern-acps.sacm.xmi`); through the session, one undo step and made again from its record, `crates/af-session/tests/instantiate.rs`; through the contract and `propose`, `crates/af-api/tests/instantiate.rs`; the menu and the dialog, `ui/e2e/instantiate.spec.ts` |
| W91 | A ball on the line into a choice (G5-Q1) | **Carrier**, decided by the maintainer on 13 December 2026 (pattern plan G5-Q1, option a): the ball is the choice's, as the ball on the line into a Strategy is the Strategy's (E13). W55's tag `assuranceForge.gsn.multiplicity` = `many` or `optional` goes on the choice's `ArgumentReasoning`, the line's lower element as PT2 (a) gives it, with `SetFlag(isAbstract, true)` on it when it is not abstract (PT6); a solid ball's label is W56's, an `ImplementationConstraint` of the choice named by `assuranceForge.gsn.multiplicity.label`. R18 reads it with no new rule, E13 draws it on the line into the diamond, and E14 draws no mark on the diamond. **Editor:** in a pattern file Many, Optional and None from the line's menu and the label in Element Properties of the choice, one undo step each; in a case only None and an empty label (W65). None on a choice also clears its mark (`SetFlag(isAbstract, false)`) in the same batch where nothing else needs it: no parameter token in the choice's own texts, as a label "{k} of 3" holds one (Table 1:3-2, T3), no implementation constraint of the choice's own left (SACM 2.3 §8.6), and nothing naming it as its `abstractForm` (§8.2); a mark the file had before the ball was set is kept so. In a case as in a pattern, and the status says the mark was cleared (`Balls::unmarks`, the RemoveBall repair's `unmarks`). The choice's mark is its ball's: its own menu never offers it (`AF-EDIT-114`); only AF-GSN-012's repair of a file's ball on a choice it did not mark marks it, in a pattern (W54), named by the Goal above the choice as the ball is. **Use** (W81, W86): the ball's branch holds the choice and its alternatives' branches. A solid ball is asked first, its columns the parameters its alternatives use, and the choice answered once per instance, `within` naming the row; a hollow one, where included, asks the choice once, and left out builds nothing under the Goal on that line. The instances of the alternatives chosen in every instance are the sources of one `AssertedInference` to the Goal's instance, as W81 makes an inference whose premise is below a solid ball and W86 the line into a choice. Use pattern…'s form and an agent's name the ball by the Goal above the choice (`FormBall.choice`), its identifier empty, as a choice shows none. Instantiate… (W90) builds it as a use. `AF-EDIT-113` is retired | Decided 13 December 2026 (G5-Q1 (a), #670); built 13 December 2026 (#1188). None clearing the choice's mark, marking a choice only as AF-GSN-012's repair, drawing no mark on a choice (E14), and naming the ball by the Goal above the choice, are the builder's choice, proposed with #1188 | GSN v3 §2:8.1.6: a multiplicity "on the lines before the choice" ranges over all the alternatives, one "just prior to the sink" over that alternative alone: for each of n items, choose m of the alternatives; Table 1:3-1: the solid and hollow balls, the label "next to the ball", the solid diamond. SACM 2.3 §11.13: one `reasoning` per inference, which the choice is (PT10 b); §8.2: `isAbstract`, "to indicate whether an element is part of a pattern or template", and `abstractForm`; §8.6: an `ImplementationConstraint` only on an abstract element; §8.8: what it is. `crates/af-gsn/tests/choice.rs` (`a_ball_before_a_choice_is_set_labelled_and_removed_in_a_pattern`, `a_ball_before_a_choice_in_a_case_is_only_removed`, `the_ball_before_a_choice_fixture_reads_draws_and_round_trips`: read, written and read back strictly with the same meaning), `use_pattern_choice.rs`, `instantiate.rs`; `crates/af-layout/tests/layout.rs`; `crates/af-session/tests/use_pattern.rs` and `instantiate.rs`; `crates/af-api/tests/use_pattern_choice.rs`; `crates/af-mcp/tests/stdio.rs`; `ui/e2e/choice.spec.ts` and `use-pattern-choice.spec.ts`; with `testdata/sacm/pattern-choice-ball.sacm.xmi` |

A choice is not moved, connected, challenged, given an ACP or marked
uninstantiated, and nothing is moved or connected under it (`AF-EDIT-114`):
it is the reasoning of the lines below its Goal, not an element of its own
in GSN. A ball on the line into a choice (§2:8.1.6) is the choice's, set,
labelled and removed as W91 says, the choice marked with it and the mark
cleared with it; one on an alternative's line is set as W55 says. Use
pattern… builds the alternatives chosen (W86, the templates plan's T9),
for each instance of a ball on the line into the choice (W91); it refuses
(`AF-EDIT-100`) a pattern with a Strategy above or below a choice (G5-Q2,
decided on 13 December 2026 to stay refused).

### Pattern notation in a case

The pattern editor and the case editor (pattern templates plan, TP19 to
TP21): the uninstantiated mark, the balls and their labels are added only in
a pattern file (R24). A case draws and lists what its file holds, as before
(R13, R18, AF-GSN-011 to 013), and offers only its removal. `af-gsn` refuses
in `commands::uninstantiated_change`, `commands::set_ball` and
`commands::set_text`, which `af-session` runs for the interface and for
`propose` alike. Decided on 4 December 2026; built as T1 on 5 December 2026.

| Rule | Changed | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W65 | Pattern notation in a file that is not a pattern | Refused with nothing changed (AF-EDIT-069), ahead of the pattern editor's own refusals (several parents, an instance) and after those of what is not a node or a line the command applies to (AF-EDIT-002, 011, 053): W54's marking, W55's Many and Optional (a ball set where there is none, or changed; the ball a line already has, on an abstract element, changes nothing, as W55 says), and W56's label with a text, even the one it has. Taken as in a pattern file: W54's clearing, W55's None, and W56 with an empty text. The menus offer only these: the node's menu Clear the uninstantiated mark where the node is marked, and no Mark; the line's menu Multiplicity with None alone where the node records a ball, and no Multiplicity where it records none or the line takes none (several parents, a challenge); Element Properties a solid ball's label as text, with Remove label, and no field where there is none. The repairs remove notation and add none: AF-GSN-012 by W55's None on the line, which takes a label with it and says so; AF-GSN-013 by W56's empty label, the hollow ball and the node's mark left as the file has them; a labelled hollow ball on a concrete node is offered both. In a pattern file every command and repair is W54 to W56's | Decided (TP19 to TP21); built 5 December 2026 (T1) | TP20: "Never silently change an argument": what a file holds is drawn and listed. GSN v3 §1:3.1.3: pattern elements are "all removed, or instantiated, in the final, delivered, version of the argument", so removal is the one change a case needs. The refusal is the core's, so an agent meets the rule the interface does (TP18). Changing a ball's kind in a case is refused too: Optional on a solid ball would add a hollow one, and Many on a hollow ball a solid one |

#### A ball goes with its line

A line removed (W37), or a node moved to the top level (W21, W23), takes the
ball drawn on that line with it, in the same step: the element's
multiplicity tags, its label tags and the implementation constraints of its
own they name, as W55's None removes them. The element keeps its
uninstantiated mark, the user's to clear (W54), and its other constraints.
The status says what went ("The solid ball (many) on the line to G2 went
with it. G2 keeps its uninstantiated mark. Its label is removed.", the mark
named only where there is one), and undo restores it. Decided on 4 December 2026 with the pattern plan's checks (G4),
over leaving the tag (as G3 did) for a check to report:

- GSN puts the ball on the relationship (§1:3.2.2: "decorators on all
  existing GSN relation types"); the element holds it only because one SACM
  inference holds every premise of a Strategy (PT2). A relationship deleted
  takes its decorators with it.
- A tag left on an element no line reaches would decorate the next line made
  to it: moved back under a node, the element would show a ball on a line
  the user never gave one. That is a silent change of the argument, which
  the status of the removal, said once, prevents better than a problem
  reported later.
- Nothing goes unseen: the status names the ball and its label, and undo
  restores both. G3 made the same choice for a label removed with a solid
  ball (W55).

Only a ball the view draws goes. A tag the view does not draw (an unknown
value or values that disagree, AF-VIEW-016; one on an element several lines
reach, AF-VIEW-017) is the file's and stays: removing one of two lines to an
element with a tag then leaves the one line R18 draws it on, as the file
records it. A label tag naming no constraint of the element's own
(AF-VIEW-018) is not drawn either, and stays when the ball goes. A move
under another node keeps the ball, drawn on the new line. No GSN check reports a tag no line reaches: the view's AF-VIEW-016
does, as information, for a file another tool wrote.

### Repairing a join

How the editor repairs a Context, an Assumption or a Justification that the
file joins by a `SupportedBy` line, where GSN joins it by `InContextOf`
(AF-GSN-004). `af-gsn` (`commands::repair_join`) applies it as one
`sacm::edit::batch`, one undo step; `commands::repairable` answers whether it
can be made, for the problem list to offer it. The repair is asked for by the
user, from the problem: it is never made by a read, a save or a move (W21).
Decided on 26 November 2026.

The repairs of the other GSN problems write nothing of their own: each is an
edit with its own rule, offered by the problem (F1 of
[the repair plan](../roadmap/milestone-2-repair.md);
`commands::repairs`). A cycle (AF-GSN-001) offers each of its `SupportedBy`
lines, and AF-GSN-002, 003, 005 and 006 the line reported, for removal by
W37; AF-GSN-004 is joined as context by W27 where it can be, and otherwise
loses its line by W37; AF-GSN-010 clears the mark by W26; and AF-GSN-009
renumbers every node but the first by W38; and AF-GSN-007 makes the
Strategy the reasoning of its relationship by W39. In a pattern file (R24)
AF-GSN-012 marks the node below the ball uninstantiated by W54 (pattern plan
PT6), and AF-GSN-013 sets the hollow ball again by W55, which removes the
label it cannot take, and marks the node uninstantiated as any ball set does
where it is not yet (the repair says so before it is made). In a case they
remove notation and add none (W65): AF-GSN-012 removes the ball by W55's
None, its label with it, and AF-GSN-013 removes the label alone by W56; a
labelled hollow ball on a concrete node is offered both;
AF-GSN-011 has none, as instantiating would repair it (PT13). A repair that its rule
refuses is not offered, and the problem says why.

| Rule | Repaired | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W27 | A Context, Assumption or Justification that is a `source` of a relationship drawn as `SupportedBy`, with no `reasoning`, whose `target` is a Goal or a Strategy | The node alone in the relationship: `DeleteElement` of the relationship, then `CreateAssertedContext` from the node to the same `target`, in the relationship's package, with the relationship's `name`. One of several sources: `RemoveReference` of the node from the `source`, then `CreateAssertedContext` with an empty name (W12); the relationship stays for the others. Where the node is context of the target already, by a plain context line the diagram draws, no second is made: that line stays, and keeps the name of the relationship deleted: a line of that node alone that has the same name, or else one of it alone that has none, which is given it (`SetName`). Where neither is there, the repair is refused (AF-EDIT-015), since a name would be lost, or said of the other sources too. A name that is a terminology expression is a name, and two names are the same when language, text and expression are (#1771). The new relationship has a new `xmi:id`. It then reads by E4 as `InContextOf`, and the node as the kind it was (R4, R5, R10) | Decided | E4, W5 to W7: the form an add writes. SACM cannot change an element's class in place, so the relationship is replaced. The name is kept because it is the one thing of the old relationship a reader may know it by |
| W28 | What is not repaired, and a context already there | A relationship with a `reasoning` (AF-EDIT-017): the node is then one of a Strategy's premises, and whether it is context of the Strategy or of its Goal is not the editor's to say. A relationship W25 would not delete, when the node is its only source, or would not take a source out of, when it is one of several (AF-EDIT-015; AF-EDIT-120 when it is challenged; declared, abstract or cited since #937). A description of one it takes the node out of stays with it, as W25 keeps one (**proposed**, #937); the repair the problem list offers lists it (`Repair::MakeContext.described`) and the status line names the node it supports, as a removal says it (#944). Anything that is not such a join (AF-EDIT-023). When the file already has an `AssertedContext` from the node to the same target that the diagram draws as context, and that is plain (not cited, abstract or declared otherwise, and with no `reasoning`), the repair takes the support line away and makes no second one; one that is not plain is left as it is, and the repair makes a context line of its own | Decided | W25; "Preserve rather than reinterpret" |

### Adding a challenge

How the editor adds a challenge to a node or a line, and moves one
(milestone 2, step 6). `af-gsn` (`commands::challenge`) applies an add as one
`sacm::edit::batch`, one undo step; `commands::challenge_choices` answers,
for the menu, which of the two challengers may be added and why not.
`commands::move_challenge` moves a challenge onto a line, and
`commands::move_node` onto a node; `commands::move_targets` answers where it
may go, a node or a line. Decided on 27 November 2026. The
GSN Metamodel v2.2 forbids a counter relationship (`self.isCounter = false`,
Figure 2); GSN v3 requires challenges, and the gap is row 4 of
[`sacm-gsn-metamodel-gaps.md`](sacm-gsn-metamodel-gaps.md).

| Rule | Challenged, and by what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W29 | What is challenged | A Goal, an Assumption, a Justification, a Solution or a Context node: the element is the `target`. A line drawn as `SupportedBy`, `InContextOf` or a challenge: the relationship is the `target`, since a challenge may point at a relationship and may itself be challenged. Only the relationship's first line offers it, where E5 draws a challenge of that relationship; its other lines, such as a premise's under a Strategy or one of several sources', have no relationship of their own in SACM and are refused (AF-EDIT-027), since the challenge would be drawn on another line than the one chosen. A Strategy: the one inference it is the `reasoning` of and that the view draws through it (AF-EDIT-004 otherwise), which E5 draws at the Strategy when it reads one. A neutral node or line is not challenged (AF-EDIT-002) | Decided | E5. GSN v3 Table 1:6-2: "Permitted connections are: goal-to-any element, solution-to-any element, goal-to-any relationship, solution-to-any relationship"; §1:6.3.5 names "goal, solution, strategy, context, assumption, justification", and §1:6.3.9 "SupportedBy, InContextOf, Challenges". §1:6.3.12: "it is only possible to challenge the inference relationship in its entirety. A challenge cannot be made directly to multiple SupportedBy relationships, so challenges to this inference require a strategy to be inserted", the challenge then applied to the Strategy. SACM 2.3 §11.13 lets the `target` of an `AssertedRelationship` be any `ArgumentAsset`, a relationship among them |
| W30 | What challenges | A counter goal (a Goal: "an evidenced counter argument (via a goal)") or counter evidence (a Solution); any other kind is refused (AF-EDIT-026). The menu says **Add Counter Goal** and **Add Counter Evidence** | Decided | GSN v3 §1:6.2.2: "GSN defines dialectic uses of the following core elements: Goal, Solution"; §1:6.3.5 and §1:6.3.14 ("a counter claim (via the goal)"); R9 |
| W31 | The challenge | The challenger as an add makes a node of its kind (W9), in the `ArgumentPackage` of what is challenged, with the next identifier of the prefix `CG` for a counter goal and `CSn` for counter evidence (W10's numbering); then, with `isCounter` set, `CreateAssertedInference` from a Goal or `CreateAssertedEvidence` from a Solution, to the `target` of W29. Nothing that is challenged is changed | Decided (prefixes on 27 November 2026, asked for by the user) | E5 reads it back as a challenge; R9 reads counter-evidence as a Solution. GSN v3's dialectic figures number them so: CSn1 (Figures 1:6-1, 1:6-3, 1:6-4), CG1 and CG2 (Figures 1:6-2, 1:6-5). An example, not a rule: §1:2.1.2 asks only that an identifier be unique in its module |
| W32 | Moving a challenge | A counter goal or counter evidence that challenges one thing, alone as the source of its counter relationship, and is drawn under nothing else, moves its challenge: the relationship gets the new `target` (`SetReferences`, `ReferenceEnd::Target`), a node or a line by W29's rules, and the challenger, what is under it and the relationship's `isCounter` stay as they are. The menu's Move… and a drag both make it, a drag dropped on a node or on a line. It is not moved onto itself, what is under it, its own line or a line that hangs from a node under it (AF-EDIT-018), onto what it challenges already (AF-EDIT-019), into another argument package (AF-EDIT-020), or to the top level (AF-EDIT-028): with nothing to challenge it is no longer a counter. A counter relationship that something else refers to, such as a challenge of the challenge, or that holds more than its name, stays (W25, AF-EDIT-015); a challenger of several things, or one that is also supported or is context, is not moved (AF-EDIT-017) | Decided (27 November 2026, from the spike) | W25: a challenge of a challenge is about that challenge's target, and is not carried to another one unseen. GSN v3 §1:6.2.2: the dialectic uses of a Goal and a Solution are counters, which have something to challenge. The findings are in [`docs/spikes/challenge-move.md`](../spikes/challenge-move.md) |

### Marking and clearing defeat

How the editor marks a node or a line defeated and clears the defeat (G6 of
the [challenges plan](../roadmap/milestone-2-challenges.md#defeat-decided):
DF1, DF2, DF5, DF6, DF8), the inverse of R7 and E5a. `af-gsn`
(`commands::set_defeated`) applies each as one `sacm::edit::batch`, one undo
step; `commands::defeat_change` answers, for the node's and the line's menu,
whether it may and why not. The session's `setDefeated`, which `propose`
takes (DF10). Built 9 December 2026.

| Rule | Marked or cleared | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W87 | Mark Defeated | **What:** a node drawn as a Goal (a counter goal too), an Assumption or a Justification, the `Claim`; or a line drawn as `SupportedBy`, `InContextOf` or a challenge, its relationship, on its first line only, W29's rule (AF-EDIT-027 for another), as E5a draws the cross there. Only what a challenge the view draws targets, the counter relationship's `target`, or an away element repeating it, as that shows its defeat (AF-EDIT-118, DF6, DF7); a Strategy is challenged through its inference, whose first line into the Strategy is then marked. Not an away element, which shows the cited element's defeat (AF-EDIT-067, DF7); not a neutral node or line (AF-EDIT-002); not a placeholder (R16) or an ACP's description (R17), which are not nodes (AF-EDIT-011); not a choice (AF-EDIT-114); not a Strategy, a Solution, a Context, a module, a contract or a reference to one (AF-EDIT-117, DF5). **Operations:** the tag first: the first `TaggedValue` with the key `assuranceForge.gsn.declaration` given the declaration it replaces as its one value (`SetContent`) and any other with the key deleted, or one made (`CreateTaggedValue`); the value is `asserted` (also for a declaration the file omits), `needsSupport`, `assumed` or `axiomatic`, and on a relationship `asCited` too (E6). Then `SetAssertionDeclaration` `defeated`. Marking what is defeated changes nothing. A tag deleted, or a value of the first dropped, that XMI metadata names refuses it (AF-EDIT-089; #799, #802). Nothing else changes: a Goal keeps its kind, its undeveloped and to-be-supported-by-contract marks (R29 reads them from the tag's `needsSupport`), its support and its context | Decided (DF1, DF2, DF5, DF6); built 9 December 2026. A file's stray tag on an undefeated element rewritten rather than refused, and a defeated challenge counting for DF6, are the builder's choice, proposed with G6 | GSN v3 §1:6.2.4, Tables 1:6-1 and 1:6-2; §1:6.3.7, §1:6.3.11. SACM 2.3 §11.8: `defeated`, "defeated by counter-evidence and/or argumentation". It reads back as written, strictly, with no diagnostic, drawn by R7 and E5a as the kind it was with the cross. `crates/af-gsn/tests/defeat_commands.rs` |
| W88 | Clear Defeat | The node or line W87 would take, declared `defeated`: `DeleteElement` of each `TaggedValue` with the key `assuranceForge.gsn.declaration`, then `SetAssertionDeclaration` of the declaration the tag records, as R7 and E5a read it (`asserted`, which the writer omits, `needsSupport`, `assumed`, `axiomatic`, and on a relationship `asCited`). Clearing what is not defeated changes nothing. No challenge is needed: a defeat a file has is cleared whatever targets it. **Without a record** of what the defeat replaced, no tag or one whose values name no declaration or disagree, as in a file from another tool, it is refused (AF-EDIT-119): R1's recorded type tells a Goal from an Assumption and a Justification but not whether the Goal was undeveloped, and `asserted` would be a guess. A defeated Claim drawn neutral (AF-VIEW-002) is refused so. Once cleared, the commands DF8 refused (AF-EDIT-116) are taken again | Decided (DF1, DF2: "Clear Defeat restores it and removes the tag"); built 9 December 2026. The refusal without a record is the builder's choice, proposed with G6 (the plan does not say) | The inverse of W87: a mark and its clearing leave the file as it was before, to the byte, for every declaration. "Never silently change an argument": a declaration not recorded is not invented. `crates/af-gsn/tests/defeat_commands.rs` |

### A line's declaration shown, named and cleared

How a relationship's declaration, which E6 does not draw (AF-VIEW-008), is
shown, named where it refuses a change, and cleared (#940). **Decided by the
user on 9 December 2026, option (a):** the declaration is shown, and can be
cleared, in the line's Element Properties only, in its SACM relationship
section; nothing new is drawn on the diagram ("We do not want to introduce new
notation in the GSN diagram"), and AF-VIEW-008 stays as the problem row.
`af-gsn` (`commands::clear_declaration`) applies W89 as one
`sacm::edit::batch`, one undo step; `commands::declaration_change` answers
whether it may and why not, and the line's details give it as
`clearRefusal`. The session's `clearDeclaration`, which `propose` takes.
Built 9 December 2026.

A change of premises that W18, W25, W28, W37 or W3 refuses with AF-EDIT-015
because of what a relationship holds (declared `assumed`, `axiomatic`,
`needsSupport` or `asCited`, abstract, a citation, or, for a line given another
conclusion whole, described) names that relationship: `commands::held_by`
answers it beside the refusal, the contract gives it as `held` (the node its
lines leave and those they go to, and what it holds), and the status line says
it, for example "G4's line to G5 and G6 is declared assumed: removing G6 would
change what is assumed." A citation or abstract line is named as such
before its declaration, and a line given another conclusion whole only for
its description, which a declaration does not hold back: a declaration is
named only where clearing it would let the change be made. An agent's `propose` refused so gives the
relationship's id and what it holds after the code (AF-REVIEW-028), and
`element` gives each line's declaration other than `asserted`. A refusal for
anything else (an ACP, a challenge, a claim about the line) names no line.

A removal W19 refuses for a `reasoning` the diagram does not draw at the
relationship (one on a context, evidence or a challenge, E5, E8) names its
line in the same way, with what the line holds as `reasoning`, and names that
element beside it (`hidden`): what the diagram shows for it where it draws it
elsewhere (T1: its GSN identifier, or its SACM id), since the user looks for
it there; for one drawn nowhere, its GSN identifier, else its name (T2), else
its SACM id; and its kind. The status line says it, for example "The reasoning
of G1's line to C1 is Strategy S1, which the diagram does not show there:
removing C1 would lose that reference." So does the removal of a line,
and the line's menu, whose Remove ACP and its argument is unavailable with
that reason (W35). An agent's refused `propose` gives the element's SACM id
last (AF-REVIEW-028). Nothing clears the reference: the maintainer chose the
message alone (27 December 2026). A move does not refuse for this with
AF-EDIT-015: a line it would replace that has a `reasoning` is AF-EDIT-017.

| Rule | Cleared | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W89 | Clear a line's declaration | **What:** a relationship the view draws a line for (else AF-EDIT-011), declared `assumed`, `axiomatic` or `needsSupport`. **Operations:** `SetAssertionDeclaration` `asserted`, which the writer then writes. Nothing else changes: its sources, target, `reasoning`, description, name and tags stay. Clearing a line declared `asserted`, or not declared, changes nothing. **Refused:** a line declared `defeated` (AF-EDIT-116), whose declaration DF8 leaves until the defeat is cleared (W88), which restores the declaration DF1's tag records; then that one may be cleared. A line declared `asCited`, or a citation (AF-EDIT-121). An inference whose one source is a Claim tagged as R16's held place (AF-EDIT-015): R16 hides that place only under an asserted inference, so clearing would stop drawing a node. Once cleared, the changes of premises AF-EDIT-015 refused for the declaration are made | Decided (#940, option (a), 9 December 2026); built 9 December 2026. **Proposed:** `asCited` and a citation refused rather than cleared, a defeated line refused until its defeat is cleared, and the held-place refusal, which the decision does not say | SACM 2.3 §11.8: `asserted` is the default declaration, "the assertion is made as asserted"; `assumed`, `axiomatic` and `needsSupport` say how the conclusion stands on its premises, and `asCited` that the relationship is cited from another context (E9, R19 to R23), whose declaration it repeats: clearing it here would assert what is only cited. "Never silently change an argument": the user clears it, seeing the consequence first, and Undo restores it. It reads back strictly as written. `crates/af-gsn/tests/line_declaration.rs`, `crates/af-api/tests/core.rs`, `crates/af-api/tests/agent.rs` |

### The warning of DF6

**The check** (`af-gsn`, `wellformed`; G7 of the
[challenges plan](../roadmap/milestone-2-challenges.md#defeat-decided), built
9 December 2026), on what the view draws. A file from another tool may mark
defeated what no challenge targets; the editor does not (W87, AF-EDIT-118),
and the warning keeps such a file readable (DF6).

| Code | Severity | Requirement | Reported |
|---|---|---|---|
| AF-GSN-034 | Warning | GSN3-DIA-007 | Once per node drawn defeated (R7) that no challenge targets, in the order the view draws them; then once per relationship declared `defeated` (E5a) that none targets, naming the two ends of its first edge, where its cross is drawn, or only its challenger for a challenge of a line, with the argument `line`. "Targets" is what Mark Defeated asks (`commands::challenged`): a counter relationship the view draws whose `target` is the element, or an away element repeating it. A challenge that is itself defeated still counts, as it does for Mark Defeated. An away element is not reported: it shows the defeat of what it cites (DF7). A defeated Claim of no known kind (AF-VIEW-002) is, as its defeat does not depend on its kind. Not asked in a pattern package's own check (TP8), whose view leaves out a challenge from the case. No repair: the author challenges it or clears the defeat (W88), where the file records what the defeat replaced (else AF-EDIT-119). The requirement, the defeated decorator's (Tables 1:6-1, 1:6-2), a defeated challenge counting, and reporting a node of no known kind are proposed with G7, not decided |
| AF-GSN-037 | Information | GSN3-DIA-001 | Once per counter goal, a Goal a challenge line leaves, that no `SupportedBy` line leaves, a defeated one (E5a) not counted, and that is not marked undeveloped or to be supported by contract (`Node::needs_support`), in the order the view draws them; not an away goal, nor a node of another package drawn here. Not a challenge settled: a counter goal itself drawn defeated (R7), or one whose every challenge line is declared `defeated` (E5a; rebutted, CR8), which is not to be completed, and on which the undeveloped mark is refused (DF8). GSN v3 §1:6.3.8: "The challenge is complete only once an argument to support the assertion is developed and evidenced and so a counter argument is formed." Information: a challenge may be in progress. No repair: the counter argument developed, or the goal marked undeveloped (W26), is the author's choice. A Goal no challenge line leaves is a claim, which SCCG's EV.1 pre-check reports; SCCG gives a counter goal the role challenge (its `GSN Counter Claim`), outside EV.1's `applicable_elements` and the challenge review profile. Decided 17 December 2026 (#1329), in place of the CSE register's AF-REG-004 |

### Adding an assurance claim point

How the editor adds an ACP to a line (milestone 2, step 7). `af-gsn`
(`commands::add_acp`) applies it as one `sacm::edit::batch`, one undo step;
`commands::acp_choices` answers, for the line's menu, whether it may and
which identifier it takes. Decided on 27 November 2026 with the user (A1 to
A4 of [the ACP plan](../roadmap/milestone-2-acps.md)). The GSN Metamodel v2.2
has no ACP class and strikes `metaClaim` out (gap rows 5 and 8); SACM 2.4
removes `metaClaim` for a Claim's `subject` (SACM24-38, -50, -83).

| Rule | Where, and with what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W33 | Where an ACP goes | A line drawn as `SupportedBy` or `InContextOf`, the first of its relationship: an inference through a Strategy takes it on its line into the Strategy, not on a premise's below it (AF-EDIT-027). A challenge, a line drawn neutral, or anything GSN v3 does not name, does not (AF-EDIT-029). A Solution or a Context does in GSN v3 but not in SACM 2.3, and its menu says it comes with SACM 2.4 (AF-EDIT-030) | Decided | GSN v3 Table 1:5-1 and §1:5.3.3; Table 1:5-2 for a Solution or a Context, which are `ArtifactReference`s without `metaClaim` in SACM 2.3 (gap row 7) |
| W34 | The ACP | A confidence `Claim` made as an add makes a Goal (W9), numbered with the next identifier of the prefix `ACP` (W10's numbering), as one of three, offered in this order: **a description**, in the line's `ArgumentPackage`, which R17 then shows only as the ACP; **a goal in this module** (A9), in the line's `ArgumentPackage`, reached by no line, so a top goal beside the argument the line is in, drawn as R2 says and labelled by E11 with no package; or **a confidence argument**, in a new `ArgumentPackage` (`CreateArgumentPackage`) beside the line's, under what holds it, named as the interface words it ("Confidence ACP1"), of which the Claim is the top goal. A description is tagged `assuranceForge.gsn.acp` = `description` (R17), a goal in this module `assuranceForge.gsn.acp` = `goal`, which W35 (A10), W25's move and V16 read, and the goal of a confidence argument in a module of its own `assuranceForge.gsn.acp` = `argument`, which V16 reads: what V16 leaves out of what a module reference stands for (#1827). Nothing draws either ([the tag](#confidence-arguments-decided-2026-12-05)). Then `AddReference(relationship, MetaClaim, Claim)` adds the Claim to the relationship's `metaClaim`, after any it names, one of another file among them (#1771). Nothing else changes. The new package's name is checked as W57 checks a module's: not empty (AF-EDIT-058), and no other module's name or id (AF-EDIT-059). A taken name that ends in an ACP's number, as the interface's does, is not refused: the module takes the next free one, those words with the new Claim's own identifier, then with `-2`, `-3` … after it (#1771), since nobody chose it and an earlier module may have kept it. A description and a goal in this module are refused in a package that holds modules (AF-EDIT-086, W76), and every kind in a contract module (AF-EDIT-080) | Decided; the goal in this module decided by the user on 5 December 2026 (A9) and built 9 December 2026 (G7). Its tag, and the order of the three, are **proposed** with G7; the tag `argument` decided by the maintainer on 27 December 2026 (#1827) | E11 reads it back as the ACP. GSN v3 §1:5.2.3: "Each ACP should have a unique identifier, e.g. 'ACP1'", and the argument is "a paragraph of accompanying text, a goal in the local argument, or a goal in a separate module", the order offered; §1:5.3.1: "the separate confidence argument may be documented in the current argument module"; §1:5.3.2: the identifier "may be a reference to a goal" |

### Linking an assurance claim point to a goal that exists

How the editor names a goal that already exists as an ACP of a line
(milestone 2, A8, A9). `af-gsn` (`commands::link_acp`) applies it as one
`sacm::edit::batch`, one undo step; `commands::acp_choices` lists the goals a
line may name, which the line's menu offers under Link ACP to. Decided on 28
November 2026 with the user: the top goals of the other argument packages,
such as a confidence argument kept when its ACP was removed (W35); and on 5
December 2026 (A9), those of the line's own package too.

| Rule | Where, and with what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W36 | Linking an ACP to a goal that exists | A line that takes an ACP (W33), and a top goal of an argument package, the line's own among them (A9): a `Claim` the view draws as a Goal, not a citation, in an `ArgumentPackage`, that no `SupportedBy`, `InContextOf` or neutral line reaches and that challenges nothing. Refused when the relationship's `metaClaim` names it already (AF-EDIT-033); when the line is part of the goal's own argument, the goal or a node below it by those lines, which would make the argument its own confidence argument (AF-EDIT-034), as the top goal of the argument the line is in always is; that argument also holds the confidence argument of each of its lines, the Claim an ACP E11 draws on the line names and what is below it, through any chain of ACPs, so a line in one is refused the same way (#949), and what supports it from another module, by an away element or by a module or contract reference as AF-GSN-025 follows them (V16, #1757); a `metaClaim` E11 does not draw, on a line drawn neutral, is no ACP and is not followed; and for any other element (AF-EDIT-035). A move or a connection that would close the same circle from the other side, a node put under the confidence argument of a line its own argument holds, is refused too (W22, W48, AF-EDIT-122), as an away element or a module reference added there is (W60, W68), and a file that holds one, from another tool, has the problem AF-GSN-035 (#954). `AddReference(relationship, MetaClaim, Claim)` adds the Claim after any it names, one of another file among them (#1771). A goal W34 made for an ACP loses its tag `assuranceForge.gsn.acp`, `goal` or `argument` (`DeleteElement`): it is linked now, and W35 keeps one of the line's package (A10). Where a module reference then stands for it too (V16), the interface names that reference once the link is made, with Undo (#1827). Nothing else changes: no element is made, and the goal keeps its identifier, so the ACP is labelled with it as E11 reads it (A4), with no package for one of the line's own | Decided; the line's own package's goals decided by the user on 5 December 2026 (A9) and built 9 December 2026 (G7). Following an ACP back to its line, under AF-EDIT-034 with no new code, is **proposed** (#949, 9 December 2026) | GSN v3 §1:5.2.3: the argument behind an ACP may be "a goal in the local argument, or a goal in a separate module"; §1:5.3.2: the identifier "may be a reference to a goal". SACM 2.3 `Assertion.metaClaim : Claim[0..*]` names a Claim wherever it is (gap row 5), as W34 already writes it. On 28 November 2026 the user chose the top goals of other packages; A9 extended it to the line's own, except AF-EDIT-034's |

### Removing an assurance claim point

How the editor removes an ACP from its line, which stays (milestone 2, step
7). `af-gsn` (`commands::remove_acp`) applies it as one `sacm::edit::batch`,
one undo step; `commands::acp_removal` answers what it deletes, which the
interface shows first. Decided on 28 November 2026 with the user: a
confidence argument in a package of its own is kept or deleted as the user
chooses each time. Removing a line (W37), or the node it leaves, takes its
ACPs as W19 says.

| Rule | Where, and with what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W35 | Removing an ACP | An ACP E11 draws, chosen by its relationship and its confidence `Claim` (else AF-EDIT-031). `RemoveReference(relationship, MetaClaim, Claim)`. Then by what the Claim is: **a description** (R17) that no other relationship's `metaClaim` names is deleted with it (`DeleteElement`), since nothing else would show it, and one another ACP shows stays; **a goal of the line's own package** that W34 made for an ACP (tagged `assuranceForge.gsn.acp` = `goal`, a tag W36 takes away when it links the goal, A10), drawn as a Goal that no `SupportedBy`, `InContextOf` or neutral line reaches and that challenges nothing, is kept, now drawn by its own rules, or with the user's choice deleted with what is under it, as removing the goal deletes it (W18, `commands::remove`), which takes this ACP with it; it is deleted only when that removal takes no other ACP, no interface's citation and no interface, and keeps no description of a relationship that stays (#929), and is otherwise refused as W18 refuses it, or with AF-EDIT-015, and the ACP alone may still go; **any other goal of the line's own package**, one linked by W36 or one the argument has since taken in, stays; **a confidence argument**, a Claim in another `ArgumentPackage` than the relationship's, is kept, or with the user's choice deleted with its package (`DeleteElement`, recursive). The package is deleted only when it holds nothing but what the dialog lists (its nodes and descriptions), the relationships the diagram draws as lines, and what the diagram never shows on its own (the placeholders W20 adds, which a node's removal also takes unlisted, and utility elements), and neither it nor anything in it holds an element of another file or content libSACM keeps without reading (as W59 asks of a module, #1771), nothing outside it refers into it but this `metaClaim`, and nothing in it refers out but by `citedElement`, whether to this file or to another (#1830): an end of a line, a `metaClaim` or the artifact a Solution stands for: otherwise its deletion is refused (AF-EDIT-015) and the ACP alone may still go. What a deletion lists is exactly what goes, or the batch is rolled back. A goal W34 made that is kept, and that no other ACP names, is a top goal of its module again (V16): the module references that then stand for it are named once it is done, with Undo (#1827), as W37 and W18 name them for an ACP that goes with a line or a node | Decided; a goal W34 made in the line's own package decided by the user on 5 December 2026 (A10) and built 9 December 2026 (G7). Telling it by its tag, and deleting it as W18 removes a node, are **proposed** with G7 | GSN v3 §1:5.2.3 places the argument behind an ACP in "accompanying text, a goal in the local argument, or a goal in a separate module": the text exists only for the ACP, a local goal linked is part of the argument, and one made for the ACP or a module is an argument of its own, which may stand without the ACP (A7, A10). "Never silently change an argument": nothing of the argument goes that the dialog does not list or the diagram does not draw |

### Removing a line

How the editor removes one line of the diagram and leaves the nodes at its
ends (milestone 2, step 8, G1; F2 and F3 of
[the plan](../roadmap/milestone-2-repair.md)). `af-gsn`
(`commands::remove_line`) applies it as one `sacm::edit::batch`, one undo
step; `commands::line_removal` answers what it takes, which the interface
shows first when an ACP goes with it. Decided on 28 November 2026 with the
user: Remove Line is an item of a line's menu, and the repairs that remove
a line are this same command.

| Rule | Where, and with what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W37 | Removing a line | A `SupportedBy` or `InContextOf` line E1 to E4 draws, chosen by its relationship and its two ends; a challenge, a neutral line (E9) or no such line is refused (AF-EDIT-039). A defeated line is refused (AF-EDIT-116, DF8): its defeat is cleared first. **The line from a Goal to its Strategy**, E1's first line, is refused (AF-EDIT-036): the Strategy is removed instead. **Any other line** names one `source` of the relationship, its lower end; a source named twice is refused (AF-EDIT-039). That source alone: `DeleteElement` of the relationship, with what it holds, which must be utility elements only, and with each description (R17) that only its `metaClaim` names; each ACP E11 draws on it goes with it and is listed, as W19 says, and a `metaClaim` E11 does not draw refuses (AF-EDIT-015), as does a `source` or `reasoning` in another file, which would go unseen (#1830, decided by the maintainer on 27 December 2026), or a `reasoning` in this one that no line is drawn to. Alone under a Strategy: the inference stays with its Strategy, holding the place of the next Goal (W20), and only an inference R16 would hide the placeholder in does so (else AF-EDIT-015). One of several sources: `RemoveReference(relationship, Source, node)`, the relationship staying for the others. Both only when, as W25 asks before deleting a relationship, nothing refers to it, it has no `metaClaim`, it holds nothing but its name and it is declared asserted (or not declared), not abstract and not cited (else AF-EDIT-015): a description or a declaration of "A and B support C" is not carried to "B supports C" unseen. In every case: refused when anything refers to the relationship, a challenge of it (AF-EDIT-038) or anything else (AF-EDIT-015). And refused when a node would be drawn as another kind than it is (AF-EDIT-037), or would stop being drawn, or a new one would be drawn (AF-EDIT-015), which is checked on the result before it is kept: an `ArtifactReference` drawn as a Solution or a Context by its line alone (R9, R10) reads as neutral without it (R11). A repair the problem list offers that removes a line is checked the same way, so one that would be refused is shown with its refusal rather than offered (#1365): from the view where the result is certain (an `ArtifactReference` drawn as a Solution or a Context that another line of the same kind still reaches keeps its kind; one nothing else refers to is drawn neutral; nothing else a removal changes is drawn by its lines), and on a copy where it is not: a `Claim` tagged as a placeholder (R16) or an ACP's description (R17) that the relationship names, which a removal may stop drawing or draw, and any other `ArtifactReference` the removal reaches. No node is removed: one left under nothing is drawn at the top level. **A ball on the line** (R18, E13) goes with it, in the same batch: the multiplicity tags of the element at its lower end, its label tags and the implementation constraints of its own they name, as W55's None removes them; the element keeps its uninstantiated mark, where it has one, and its other constraints, and the status says what went (G4 of the pattern plan, [below](#a-ball-goes-with-its-line)) | Decided | SACM 2.3 §11.13: an asserted relationship has `source:ArgumentAsset[1..*]` and `target:ArgumentAsset[1]`, so the last source takes the relationship with it, and an inference cannot lose its target and keep its premises, which is what keeping a Strategy's Goals without its line would need. W25: taking a source out of "A and B support C" changes what a challenge of it, or an ACP on it, is about. "Never silently change an argument": a node's GSN kind is the meaning the user reads, so a removal that changes it is refused rather than made. The C++ application's AF-METH-011 made removing a relationship an edit of its own, and its removal detached a Strategy and everything under it with only the status message saying so; here no node goes |

### Renumbering a shared identifier

How the editor repairs two or more nodes that share one identifier
(AF-GSN-009; milestone 2, step 8, G3; F5 of
[the plan](../roadmap/milestone-2-repair.md)). `af-gsn`
(`commands::renumber`) applies it as one `sacm::edit::batch`, one undo step;
`commands::renumbering` answers the identifiers it would give, which the
problem shows before it is made.

| Rule | Where, and with what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W38 | The nodes AF-GSN-009 reports, in document order, which the view draws with one identifier in one module (MX22) | The first keeps it. Each other, in order, is given the next identifier of its own prefix, by W15: its identifier without the digits it ends in (`G` of `G1`, `cl_sub_` of `cl_sub_1`), or the prefix of its kind (W10) when it ends in none or is digits only; numbered as W10 numbers, above every identifier the file uses and those given before it. All in one batch. Refused when the nodes no longer share one identifier, are of two modules, or one is not drawn (AF-EDIT-040), and as W15 refuses (AF-EDIT-014) | Decided | GSN v3 GSN3-CORE-010: every GSN element has exactly one notation identifier, which identifies it. The first in the file is the one a reader most likely knows it by (F5). The prefix kept is the file's own scheme, where W10's would impose the editor's: the C++ application's AF-METH-011 renumbered "under its own prefix". An ACP labelled with a renumbered goal follows it, since the label is the identifier (A4) |

### Making a Strategy at an end its relationship's reasoning

How the editor repairs a Strategy that the file puts at an end of a support
relationship, where GSN has it as the reasoning between a Goal and its
premises (AF-GSN-007; milestone 2, step 8, G4; F6 of
[the plan](../roadmap/milestone-2-repair.md)). `af-gsn`
(`commands::fold_strategy`) applies it as one `sacm::edit::batch`, one undo
step; `commands::strategy_fold` answers whether it can be made, and between
which Goals, for the problem to offer it. Decided by the user on
28 November 2026 over removing the line: it keeps the structure the author
drew. No sample has the shape: the fixtures in `crates/af-gsn/tests/fold.rs`
fix it.

| Rule | Where, and with what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W39 | A Strategy S, the reasoning of no inference, and the non-counter `AssertedInference` and `AssertedEvidence` that have it at an end. **Above**: exactly one, an `AssertedInference` whose only `source` is S, whose `target` is a node drawn as a Goal, G, with no `reasoning` ("S supports G"). **Below**: any number of `AssertedInference` whose `target` is S, with no `reasoning`, whose sources are nodes drawn as Goals other than G ("these Goals support S") | The inference above is kept, with its id, name and `target`: `SetReferences(source)` to the sources of those below, in document order, each once; `SetReferences(reasoning)` to S; `DeleteElement` of each inference below. With none below, the source is a new placeholder (W2), which R16 does not draw: S is then a Strategy with no Goal yet, as an add leaves it. Refused when S supports no Goal, several, or one together with something else (AF-EDIT-041); when something below is not a Goal, as an `AssertedEvidence`, or is G (AF-EDIT-042); when S is already the reasoning of an inference (AF-EDIT-043); when the one relationship above is evidence, or an inference with a reasoning of its own (AF-EDIT-044); and, as W25, when anything refers to one of those relationships or one has a `metaClaim`, the inference above is not declared asserted or is abstract or cited, or one of them holds anything, the inference above too, whose description of "S supports G" would be carried to what it becomes, or an end of one names an element of another file, an `href` the fold would drop (AF-EDIT-015) | Decided | R8 and E1: a Strategy is an inference's `reasoning`, drawn between its `target` and its sources; SACM 2.3 §11.13 gives an inference one `target` and `reasoning:ArgumentReasoning[0..1]`. GSN v3 GSN3-CORE-002: a Strategy describes the inference between a Goal and its sub-goals. W25: what refers to a relationship, or an ACP on it, is about that relationship and is not carried to another. The C++ application's AF-METH-011 moved a Strategy wired as an end "into its reasoning slot, preserving an argument the author meant to make" |

### Adding a term as context

How the editor adds a term of the glossary as context of a node (milestone
3, step 1, G5; L6 and L7 of
[the terminology plan](../roadmap/milestone-3-terminology.md)). `af-gsn`
(`commands::add_term_context`) applies it as one `sacm::edit::batch`, one
undo step; T4 reads it back. The fixtures are `testdata/sacm/terms.sacm.xmi`
and those of `crates/af-gsn/tests/term_context.rs`.

| Rule | Where, and with what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W44 | A term as context of a Goal or a Strategy | As W5: `CreateArtifactReference` in the node's `ArgumentPackage` (W9), with no name or description of its own (W12) and the next `C` identifier (W10); `AddReference(referencedArtifactElement)` to the term; `CreateAssertedContext` from it to the node. Refused where a Context is (AF-EDIT-001, AF-EDIT-002, AF-EDIT-005), for an id of no `Term` or `Expression` (AF-EDIT-046), and when a term context of that term is already joined to the node (AF-EDIT-047). The term is not changed, and none of its text is copied | Decided by the user on 28 November 2026 (L7) | T4, and its evidence: SACM 2.3 §11.9, §10.2, §11.16; GSN v3 §1:2.3.5. A second context of one term on one node says nothing more. L9 (W43): the term is not removed while the context names it |

### Changing the glossary

How the editor adds, changes and removes the case's terms and categories
(milestone 3, step 1, G2; L1, L2 and L9 of
[the terminology plan](../roadmap/milestone-3-terminology.md)). `af-terms`
(`edit`) applies each as one `sacm::edit::batch`, one undo step. These are
not GSN: they are SACM's Terminology package (§10) as the editor writes it,
recorded here with the other writing rules. The fixtures are
`testdata/sacm/terms.sacm.xmi`, checked in `crates/af-terms/tests/edit.rs`.

| Rule | Where, and with what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W40 | A new term: its text, and a name, a definition and categories, each or none | `CreateTerm` in the `TerminologyPackage` chosen; with none chosen, the file's one; with none, a `CreateTerminologyPackage` first, in the file's first `AssuranceCasePackage` (a root when it has none), named as the interface says and tagged with the interface's language: `ja` for 「用語集」 (an agent's command says the language of the name it gives, English when it says none; where it makes the package, another than the case's two is refused, AF-EDIT-127, and again when a proposal is made again, where the interface's own language is taken too, as for every text (LG2)). A file that has such a name tagged otherwise keeps it. Its `value` is the text without the space around it; its name is the name so written, tagged as W16 tags a name first written, or none; a definition that reads as something by `CreateDescription`, tagged with the language chosen (LG1), in the same step (#1586); its categories by `SetReferences(category)`, as W41 sets them, in the same step too (#1657). It is always a `Term`. Refused for an empty text (AF-TERM-001), one another `Term` or `Expression` has (AF-TERM-002), a package that is no `TerminologyPackage` (AF-TERM-007), none chosen when the file has several (AF-TERM-008), a category that is no `Category` (AF-TERM-006), and one of a pattern's copy, whose glossary is its own (AF-EDIT-103) | Decided; the language of a name given by the application decided by the maintainer on 26 December 2026 (#1772) | SACM 2.3 §10.4: a `TerminologyPackage` goes in an `AssuranceCasePackage`, another `TerminologyPackage` or an `ArtifactPackage`, or is a root; §10.9 `value:String[1]`. L1: decided by the user on 28 November 2026. Two terms written alike would leave a statement's use of one undecidable (L3). An interface or a binding declares a package and is not where terms are kept (§10.5, §10.6). A `Term` has the source (§10.11) the Glossary tab shows; an `Expression` composes elements (§10.10), which the tab does not edit |
| W41 | A term's name, text, definition, source or categories | The name by `SetName`, as W16, in the language chosen (LG6). The text by `SetValue`, without the space around it, refused as W40 refuses one (AF-TERM-001, AF-TERM-002). The definition by W17, in its first `description`: the value in the language chosen, else a new one beside the others (LG1); with no description, `CreateDescription`, its value tagged with the language. The source by `SetExternalReference` (removed when empty), a `Term`'s only (AF-TERM-004). The categories by `SetReferences(category)`, in the order given, each once, each a `Category` (AF-TERM-006), a new one not of a pattern's copy (AF-EDIT-103). A name or a definition that is an `ExpressionLangString` is refused (AF-TERM-010), as W15 to W17 refuse one | Decided | L2: a term's definition is its description (the C++ application's AF-ENG-010). W16 and W17: the same rules as a node's name and statement, so a definition in two languages keeps the other, and one in one language keeps it when another is written (LG1; `crates/af-api/tests/languages.rs`, `lg1_a_definition_in_japanese_keeps_the_english`). §10.9: `category:Category[0..*]` of every `ExpressionElement` |
| W42 | A new category, or a category's name | `CreateCategory`, placed as W40 places a term, its name in the language chosen when one is given (LG6; another refused, AF-EDIT-127), else tagged `en` (W16); `SetName` as W16: in the language chosen when one is given (LG6), else its `lang` kept. The name is written without the space around it, and must not be empty (AF-TERM-011) or the name of another category of the same package (AF-TERM-003) | Decided | §10.8. A category is shown and chosen by its name: two of one package named alike could not be told apart. In two packages, they are two categories |
| W43 | Removing a term or a category | `DeleteElement`, with what it holds (its description among them). Refused while anything outside it refers to it or to what it holds (AF-TERM-009), by any reference libSACM indexes (`Document::referrers`): an `ExpressionLangString`, an `ArtifactReference`'s `referencedArtifactElement`, a `category`, an `Expression`'s `element`, a `Term`'s `origin`, a group's member, a citation. The refusal names each, by the nearest element that is not a description, note, constraint or tagged value: a node by its identifier, a term by its name | Decided | L9, decided by the user on 28 November 2026: "Never silently change an argument". A statement, context or group naming a term that is gone says something else; removing the references with it would change the argument unasked |
| W110 | Another glossary, from the Glossary tab or the Case Explorer (#1602) | `CreateTerminologyPackage`, empty, where W40 makes the file's first: in the first `AssuranceCasePackage`, or a root when the file has none. Its name is the name given without the space around it, in the language chosen, English or the case's second (LG6; another refused, AF-EDIT-127), tagged `en` when none is chosen, as W16 tags a name first written. Refused for an empty name (AF-TERM-014) and for the name of another `TerminologyPackage` of the case (AF-TERM-013), a pattern copy's (TP14) not counted. One `sacm::edit::batch`, one undo step | Decided by the maintainer on 24 December 2026 (#1602): that another can be added, that it goes at the end of the case's own package, and that a name is given once in the case | SACM 2.3 §10.4: a `TerminologyPackage` goes in an `AssuranceCasePackage`, and nothing limits how many. The Glossary lists each and an add chooses one by its name (L1), so two named alike could not be told apart, as two categories of one package (W42). The file format allows two alike, and such a file is read as it is |
| W111 | A glossary's name (#1602) | `SetName` of the `TerminologyPackage`, as W16 sets a name: the text without the space around it, in the language chosen (LG6), English, the case's second or the one the name has, and its `lang` kept when none is chosen. A name is one `LangString`, so writing it in another language replaces it, as every name's. Refused for any other element, an interface or a binding among them (AF-TERM-007), a pattern's copy's (AF-EDIT-103), a name that is an `ExpressionLangString` (AF-TERM-010), and the names W110 refuses, but not the name it already has: of two a file names alike, each may keep it and change its language. Nothing else changes: its terms and categories, and what refers to them, stay | Decided by the maintainer on 24 December 2026 (#1602): that it can be renamed, and that a name is given once in the case | SACM 2.3 §8.6: every element has a name. No GSN symbol draws it; a term is referred to by its id, never by its package's name |

### Giving evidence a location, a version and a date

How the editor gives a piece of evidence a location, changes it and clears
it (milestone 3, step 2, G3; EV7 to EV9 of
[the evidence plan](../roadmap/milestone-3-evidence.md)); removes a
`Resource` nothing cites (W52); and gives the `Artifact` it cites a version
and a date (W53); and cites an `Artifact` or a `Resource` the file
holds already (W101); and removes an `Artifact` nothing cites (W103); and
stops citing an `Artifact` or a `Resource`, which stays (W104); and says
what a report covers, each at a version (W106).
`af-registers` (`edit::set_location`, `edit::remove_resource`,
`edit::set_artifact`, `edit::cite`, `edit::remove_artifact`,
`edit::stop_citing`) applies each as one
`sacm::edit::batch`, one undo step; V4, V18, V19 and V26 read it back.
The fixtures are `testdata/sacm/evidence.sacm.xmi` and those of
`crates/af-registers/tests/edit.rs`, `remove.rs`, `artifact.rs`,
`remove_artifact.rs` and `stop_citing.rs`.

| Rule | Where, and with what | SACM operations | Status | Evidence |
|---|---|---|---|---|
| W45 | A location, given or changed, on a node drawn as a Solution | In a `Resource` the reference cites directly, named by the caller, or, with none named, the only one it cites: `SetLocation`, the text without the space around it written as W17 writes a text, in the language chosen, as W17 writes a statement (LG1): the value in that language, else a new one added after the others, the other values, their languages and ids kept. With none named and none cited: `CreateResource` with no name (W12) and the text as its one value, tagged with the language chosen, in the `ArtifactPackage` holding the first `Artifact` the reference cites, else the case's own first `ArtifactPackage` (one in a pattern's copy, TP14, is the pattern's), else a new one (`CreateArtifactPackage`) in the first `AssuranceCasePackage` (a root when there is none), named as the interface says, in its language (W40); then `AddReference(referencedArtifactElement)` on the reference, after what it cites already. Refused for a node that is no Solution, and for an away solution, whose are the cited one's, set there (AF-EVID-001, since M4), a `Resource` it does not cite (AF-EVID-002), a value that is an `ExpressionLangString` (AF-EVID-003), and none named when it cites several (AF-EVID-004) | Decided (EV7); in the language chosen decided with LG1 on 13 December 2026 (#837, the interface design's Q8) | §12.10: "location: Base::MultiLangString (composition) - the path or URL specifying the location of the Resource": a `MultiLangString` (§8.5) as a description is, so it follows LG1 as a statement does; only a `Resource` has one, and §11.9 lets a reference cite it directly, so V4 reads it back with no convention. A `Resource` several references cite is one thing in the world, changed for all of them (EV8). A copied name would go stale (W12); a package is named by the frontend, as W40 names a glossary |
| W46 | A location cleared | The value in the language chosen (LG1), never one T3 shows in its place; none there, nothing is cleared: with no other value that reads as a text, `SetLocation::remove`; else `SetLocation` without it when no value id would move (it is the last, or it and those after it have none); else `SetLocation` with it emptied where it is, as W17 clears a text. The `Resource` stays, cited, with its name, description and properties. Refused as W45 refuses, and when something refers to the location or a value it removes (AF-EVID-005) | Decided (EV9) | §12.10 makes the location optional (`[0..1]` in the text, absent from the machine-readable model). The `Resource` may hold what was written for it, so clearing never deletes it. A location of values that read as nothing names nothing, so it goes with the last one that does. libSACM 0.5.0 keeps a location's value ids by position and has no operation that removes one value, so removing one before another that has an id would give its id to that value, and anything naming it would silently name another path |
| W52 | A `Resource` nothing cites removed (AF-REG-003; issue #674) | `DeleteElement` of the `Resource`, with everything it holds: its name and `location` with their values, and its descriptions, notes, implementation constraints, tagged values and `Property` elements (`PackageDeletePolicy::DeleteRecursively`; libSACM's default `RejectIfReferenced` for references). Nothing else changes: the `ArtifactPackage` holding it stays, even left empty, as do the other `Resource`s and `Artifact`s beside it, and no reference is scrubbed. One undo step. Refused for an id that is no `Resource` (AF-EVID-006), and while anything outside it refers to it or to anything it holds, by any reference libSACM indexes (`Document::referrers`, as W43 asks of a term: an evidence's `referencedArtifactElement`, an `ArtifactAssetRelationship`'s end, a group's member, a citation), in its package or another, something names the id of its name or of a value of its location, or XMI metadata names an id it holds (AF-EVID-007). Refused too, and AF-REG-003 not raised, in a file that names anything by an `href`, and for a `Resource` that takes part in how modules link, as W103 refuses an `Artifact` (AF-EVID-016; #1407, #1409): another file may cite it, which nothing here reads (SF5). A `Resource` a pattern's copy holds is not removed (AF-EDIT-103): no edit of the case changes the copy (TP14). Its problem is the pattern's, still listed, with no repair, as every problem inside a copy (T4); the check refuses it as the edit would (#1407). The repair is offered from libSACM's index of references, read for the `Resource` and what it holds, and, when that finds nothing, libSACM asked whether XMI metadata names one of them (the delete checked, unmade, as af-gsn asks it of what a command deletes, #802): libSACM reads the metadata only of the elements that hold some, so the problem list costs what each such `Resource` holds and the file's metadata, not a whole-document check each, and offers no removal it would then refuse. Offered as the repair of its AF-REG-003 problem, and an editor command (`removeResource`) a proposal may hold | Decided (W52; the user's issue #674) | §12.10: a `Resource` is an `ArtifactAsset` (§12.6) whose own content is its `location` and, as a `ModelElement` (§8.6), its descriptions, notes, constraints and tagged values, and `property:Property[0..*]` (§12.6, composition); composition means they have no being apart from it. §12.2: an `ArtifactPackage` may hold no element at all, so emptying one is valid and removing it would be a second change nobody asked for. EV9 keeps the `Resource` when a location is cleared because it may hold what was written for it; here the user, seeing that nothing cites it, removes it on purpose, and the repair says what goes with it. A `Resource` something still cites is evidence the argument relies on; removing it would change what that says, so it is refused rather than scrubbed ("Never silently change an argument") |
| W53 | A version or a date, given, changed or cleared, on a node drawn as a Solution (issue #671) | In an `Artifact` the reference cites directly, named by the caller, or, with none named, the only one it cites: `SetVersion` or `SetDate` with the text without the space around it, held as typed; an empty text removes that attribute (`SetVersion::remove`, `SetDate::remove`), the other kept. With none named and none cited, and a text: `CreateArtifact` with no name (W12) and that one attribute, in the `ArtifactPackage` holding the first `Resource` the reference cites (where a location put it, W45), else the case's own first `ArtifactPackage`, as in W45, else a new one in the first `AssuranceCasePackage` (a root when there is none), named as the interface says, and as W45 makes one; then `AddReference(referencedArtifactElement)` on the reference, after what it cites already. No `ArtifactAssetRelationship` is made between it and a `Resource`. An `Artifact` several pieces of evidence cite is changed for all of them (EV8). Clearing never removes the `Artifact`, one made by this rule included: it stays cited, with its name, description and properties (EV9). Refused for a node that is no Solution, and for an away solution, whose are the cited one's, set there (AF-EVID-001, since M4), an `Artifact` it does not cite directly (AF-EVID-008), none named when it cites several (AF-EVID-009), and a version for an `Artifact` that a report is said to cover, by a reference or by an `href` into this file (AF-EVID-024, W106), one that has none among them: that report examined it as it is | Decided (issue #671); AF-EVID-024 by #1772 | §12.7: "version: String[0..1] - the version of the artifact"; "date: date[0..1] - the date on which the artifact was created". Only an `Artifact` has both (an `Event`'s date is the event's, §12.9), and §11.9 lets a reference cite it directly, so V18, V19 and V26 read them back with no convention. SACM 2.3 gives `date` no lexical form and its XML Schema types it `xsd:string`; libSACM 0.5.0 holds any string (D-DATE), so none is refused: a form imposed here would refuse what other tools write. The interface suggests ISO 8601 (`2026-12-03`). EV6: a relationship whose meaning is its name is not one to invent. EV9: a file does not say why an `Artifact` was made, so clearing removes only what was cleared |
| W112 | An owner or an approval status, given, changed or cleared, on a node drawn as a Solution (issue #1416) | In the `Artifact` W53 chooses, by W53's rules, with its refusals, and made as W53 makes one when the evidence cites none: `SetTaggedValue` with the key V38 reads and the text without the space around it, otherwise as typed, in no language. The value V38 reads is the one changed, so a value in another language stays as it is. An empty text removes every `TaggedValue` with the key, so that no second one is then read in its place; the `Artifact` stays, cited (EV9). One undo step. Refused for a value that is an `ExpressionLangString`, whose text is its term's, and for a clear that would take one with it (AF-EVID-003; L8), and for a clear while something in the file refers to the `TaggedValue` (AF-EVID-005). No `Participant` is made. The interface suggests Draft, In review, Approved and Released, and takes any words | Decided by the maintainer on 24 December 2026 (#1416): labels on the document, and free text with suggestions | V38. An organisation has its own approval states, so a fixed list would refuse what its documents say. `crates/af-registers/tests/artifact.rs` |
| W100 | An `Artifact`'s name, given, changed or cleared, on a node drawn as a Solution (issue #1362): what Element Properties calls the **Artifact name** (成果物名), beside the version and the date of W53 | In an `Artifact` the reference cites directly, named by the caller, or, with none named, the only one it cites: `SetName` with the text without the space around it, as W16 sets a node's name: in the language chosen (LG6), English, the case's second language (LG4) or the language the name has (empty for none), which takes it; with none chosen, its own `lang` kept, and a name written where there was none tagged `en`. An empty text leaves the name with no content (W12) and never removes the `Artifact` (EV9). With none named and none cited, and a text: `CreateArtifact` holding that name and nothing else (no version, date, description or property), placed and cited as W53 makes one. The name is the `Artifact`'s own, never the Solution's name copied, which would go stale (W12, EV7). An `Artifact` several pieces of evidence cite is renamed for all of them (EV8). Refused as W53 is (AF-EVID-001, AF-EVID-008, AF-EVID-009), for a name held as an `ExpressionLangString`, whose text is its term's (AF-EVID-003, L8), and for another language (AF-EDIT-127). It reads back as V3 reads what a reference cites: *Cites Artifact "Independent Assessment 13"* | Decided by the maintainer on 17 December 2026 (#1362, the proposal's option B): a field that makes the `Artifact` as a version or a date does; it holds the name alone; clearing it keeps the `Artifact`; the label "Artifact name" / 成果物名. A Solution citing an `Artifact` another already cites is #1380 | §8.6: "name: LangString[1]", the one required attribute of every `ModelElement`, `Artifact` included, and one `LangString`, so one language (§8.3), as W16 holds a node's. §12.7: "version: String[0..1]", "date: date[0..1]": both optional, so an `Artifact` holding only its name is valid SACM 2.3, as every `Artifact` of the `oasc-ja` and strict samples is. §11.9: `referencedArtifactElement: ArtifactElement[0..*]`, so the reference cites it directly, with no `ArtifactAssetRelationship` (EV6). `crates/af-registers/tests/artifact.rs` (`issue_1362_*`, `af_evid_003_a_name_that_is_a_term_is_not_changed`), `crates/af-api/tests/evidence_artifact.rs` (`issue_1362_*`), `crates/af-rebuild/tests/samples.rs` (`issue_1362_an_artifact_holding_only_a_name_is_rebuilt_and_its_name_compared`) |
| W101 | An `Artifact` or a `Resource` the file holds already, cited by a node drawn as a Solution (issue #1380): **Cite existing evidence…** (既存の証拠を引用…) in Element Properties, and on the Solution's menu on the canvas and in the Evidence register | `AddReference(referencedArtifactElement)` on the Solution's `ArtifactReference`, naming the element, after what it cites already, as one undo step. Nothing else changes: the element keeps its name, location, version, date, descriptions and properties, every other piece of evidence citing it still does, and a later change of any of them, from any citer, changes it for all of them (EV8, as W45, W53 and W100 already do). No `ArtifactAssetRelationship` is made (EV6), and nothing is copied. What may be cited: every `Artifact` and `Resource` of the open file, in any `ArtifactPackage`, those nothing cites included, but one a pattern's copy holds, which no edit of the case reaches (TP14); an element of another file is not listed (#1380, Q6). Refused for a node that is no Solution, and for an away solution, whose evidence is the cited one's (AF-EVID-001), an id of no `Artifact` or `Resource` of the file, or of one a pattern's copy holds (AF-EVID-011), and an element the Solution cites already (AF-EVID-012) | Decided by the maintainer on 18 December 2026 (#1380, the designer's options 1a, 2a, 3a and 6a): a dialog listing every `Artifact` and `Resource` of the open file, those this Solution cites already listed as unavailable; an edit of a shared one changes it for all its citers | §11.9: `referencedArtifactElement: ArtifactElement[0..*]`, so a reference may cite any number of elements, and nothing in SACM 2.3 limits an element to one citer: `AddReference` is all a further citation is. §12.7 and §12.10: an `Artifact` and a `Resource` are `ArtifactElement`s, so either is cited directly, as V3 and V4 read them. EV8: a report several pieces of evidence cite is one thing in the world, and citing it again keeps it one, where typing it again (W53, W100) would make a second copy that drifts. A reference naming one element twice says nothing more, and V3 would list it twice. `crates/af-registers/tests/cite.rs`, `crates/af-api/tests/evidence_cite.rs`, `crates/af-session/tests/session.rs` (`w101_*`), and the rebuild of `safety-case-sanitized-strict.sacm.xmi`, whose 44 further citations of a shared `Artifact` it makes (`citeEvidence`) |
| W103 | An `Artifact` nothing in this file cites removed (AF-REG-005; issue #1380) | As W52 removes a `Resource`: `DeleteElement` of the `Artifact`, with everything it holds: its name, and its descriptions, notes, implementation constraints, tagged values and `Property` elements, its `version` and `date` going with it as its attributes (`PackageDeletePolicy::DeleteRecursively`; libSACM's default `RejectIfReferenced` for references). Nothing else changes: the `ArtifactPackage` holding it stays, even left empty, as do the other `Artifact`s and `Resource`s beside it, and no reference is scrubbed. One undo step. Refused for an id that is no `Artifact` (AF-EVID-013), and while anything outside it refers to it or to anything it holds, by any reference libSACM indexes (`Document::referrers`: an evidence's `referencedArtifactElement`, an `ArtifactAssetRelationship`'s end, a group's member, a citation), in its package or another, or XMI metadata names an id it holds (AF-EVID-014). Raised, and the removal offered, only for an `Artifact` that takes no part in how modules link, said positively so that no modular shape left unlisted is ever reported (#1407): one that is no citation (`isCitation` false), which stands for an element of another module; that is held by a plain `ArtifactPackage`, in no package interface or binding of any kind at any depth, which publish or join modules; and whose package, or a package above it, no interface or binding, nor anything one holds, names (`implements`, a participant, or any other reference). The problem and the removal ask the same predicate (`af_registers::edit::plain_artifact`), so they cannot disagree; every other `Artifact` is neither reported nor removed (AF-EVID-015). One a pattern's copy holds is reported, as the pattern's problem, with no repair, as every problem inside a copy (T4), and its removal refused (AF-EDIT-103; TP14), as W52's is. Refused too, and AF-REG-005 not raised, for an `Artifact` another file may cite, which this file cannot show it does not (AF-EVID-015): every `Artifact` of a file that names anything by an `href` (on any reference, or as a proxy child), which libSACM holds and never resolves, so it never enters `Document::referrers`: one into another file, which may cite back, or an `XPointer` into this same file (`href="#xpointer(id('…'))"`, no document part), which libSACM never evaluates and which may name the `Artifact` itself (#1407). A package interface or binding that names nothing by an `href` links none: Make Public writes one in the same file (W67), where `Document::referrers` sees every citation, so a one-file modular case keeps the problem and its repair (#1407). A citation from another file is read nowhere (SF5), so only an `Artifact` no interface publishes, in a file that names no other, can be shown cited by nothing here; that is the narrowest rule that is never wrong from here. Whether the file names anything by an `href` reads every element, so the problems list asks it once, with W52's question of an `XPointer`, and only when an `Artifact` or `Resource` here is cited by nothing. A file that others cite but that links none itself, an evidence library opened alone, reads as alone, and no rule inside one file can know who cites it: so the words say what is known. The problem says that nothing **in this file** cites the `Artifact` (このファイルには…引用しているものがありません), never that nothing cites it, and the repair's consequence, the status line said when it is made, adds that another file citing it by reference now names nothing; no confirmation is asked, as the removal is undone in one step. The repair is offered from the same check W52's is, so no removal is offered that would then be refused. Offered as the repair of its AF-REG-005 problem, **Remove artifact** (成果物を削除), whose confirmation is the removal's as W52's, asking nothing new; and an editor command (`removeArtifact`) a proposal may hold. Removing a Solution never removes what it cites (#1380, 5 a): what it leaves nothing citing is this problem | Decided (W103; the maintainer's ruling on #1380, 18 December 2026, point 5) | §12.7: an `Artifact` is an `ArtifactAsset` (§12.6) whose own attributes are `version` and `date`, and, as a `ModelElement` (§8.6), its descriptions, notes, constraints and tagged values, and `property:Property[0..*]` (§12.6, composition), which have no being apart from it. §12.2: an `ArtifactPackage` may hold no element at all, as W52 says. An `Artifact` may be cited by several pieces of evidence (W101, EV8), so removing one Solution cannot know that nothing else wanted it; it leaves the `Artifact`, and the problem shows that nothing cites it. The user, seeing that, removes it on purpose. One something still cites or names is what the argument relies on, so it is refused rather than scrubbed ("Never silently change an argument") |
| W104 | A node drawn as a Solution stops citing an `Artifact` or a `Resource` it cites (issue #1380): **Stop citing** (引用をやめる), at the end of the label row (DATUM `FieldCommand`) of the first field of each element cited in its Evidence section in Element Properties | `RemoveReference(referencedArtifactElement)` on the Solution's `ArtifactReference`, naming the element: every occurrence of its id there goes, and nothing else, as one undo step. The other ids it cites, and any `href`, stay, in their order. The element is never removed or changed: it keeps its name, location, version, date, descriptions and properties, and every other piece of evidence citing it still does. One that nothing in the file cites any more is then reported, AF-REG-003 for a `Resource` (W52) and AF-REG-005 for an `Artifact` (W103), whose repair removes it on purpose; until then it stays listed by **Cite existing evidence…** (W101) to be cited again. No confirmation: Undo restores the citation. The focus goes to the next element's first field, else the one before it, else **Cite existing evidence…**, and the status is said a frame after it moves. Refused inside a pattern's copy, which no edit of the case changes (AF-EDIT-103; TP14), asked first, as a copy is drawn on its own canvas and never in the case's view; for a node that is no Solution, and for an away solution, whose evidence is the cited one's (AF-EVID-001); for an element it does not cite directly (AF-EVID-017); and for one it cites that is no `Artifact` or `Resource` of the file, an `Activity`, `Event`, `Participant` or `Technique`, which §11.9 lets `referencedArtifactElement` name too, or an id that names nothing (AF-EVID-018). Offered as an editor command (`stopCiting`) a proposal may hold | Decided by the maintainer on 18 December 2026 (#1380, the designer's option 4a): a button beside each cited element that removes the citation, never the element, undoable | §11.9: `referencedArtifactElement: ArtifactElement[0..*]`, so a reference may cite none, and removing one id leaves it valid, as libSACM's `RemoveReference` checks the end's bounds. §12.7, §12.10: an `Artifact` and a `Resource` are elements of their `ArtifactPackage`, not of the reference, so the reference holds no part of them, and ending a citation removes nothing of theirs. EV8: an element several pieces of evidence cite is one thing in the world; one Solution ceasing to cite it changes nothing for the others. With W101, this is how a Solution moves to another version of a report (the designer's 2C): stop citing the one, cite or type the other. A reference naming one element twice says nothing more (W101), so its every occurrence goes. `crates/af-registers/tests/stop_citing.rs`, `crates/af-api/tests/evidence_cite.rs` (`w104_*`), `crates/af-api/tests/use_pattern.rs` (`a_node_of_the_copy_reads_its_properties_read_only`), `crates/af-session/tests/session.rs` (`w104_*`), `ui/e2e/cite-evidence.spec.ts` |
| W106 | A report said to cover an input at a version, moved to another version, or no longer said to cover it (issue #1489) | On the report's `Artifact`, for the input's key, and as one undo step. **The input** is the first `Artifact` with that key and version, the one covered already before another; with none, `CreateArtifact` in the `ArtifactPackage` holding the report, with that `version`, `SetTaggedValue` `assuranceForge.input` = the key, and the name of the first `Artifact` with the key as it is, or, for a key the file has not, the name given, in the language given (LG6). **The dependency:** where a tagged relationship of this report alone names the key at another version, `AddReference(target)` of the new input and `RemoveReference(target)` of the old, so its descriptions and its other targets stay; else `CreateArtifactAssetRelationship` in the same package, named "Covers" (`en`), from the report to the input, with `SetTaggedValue` `assuranceForge.dependsOn` = `true`. **No longer covered:** the target is removed; a relationship left with none is deleted; from one of several reports on that input alone, this report's `source` is removed. **What is left:** an input this leaves is deleted with it only when it holds nothing but its name, version and key, as this rule writes them (no `gid`, flag, reference, `xmi:uuid`, second value of the key, or `xmi:id` on its name, its key or a value: #1772), and W103 would allow its removal; one that says more, whichever tool wrote it, that evidence cites, or that another file may cite, stays. Other reports keep the version they cover. Refused for what is no `Artifact` held by a plain `ArtifactPackage`, or is the input itself (AF-EVID-019), inside a pattern's copy (AF-EDIT-103), with no key (AF-EVID-020), for a key the file has not with no name (AF-EVID-021) or no language (AF-EVID-010), another name than the input with the key has (AF-EVID-022), and where one relationship joins several reports to several inputs, or something refers to one that would go (AF-EVID-023); an end in another file (an `href`) counts as a report or an input of its own. **The report removed (W103):** a dependency of that report alone, which nothing refers to, neither keeps the report nor hides that nothing cites it (AF-REG-005), and goes with it, with an input it leaves as above | Decided by the maintainer on 22 December 2026 (WC1 to WC4) | V37's clauses. §12.14 says to name what the relationship means, so another tool's reader sees "Covers". A version is a report's own fact: moving one report must not say another examined the new version, so an input's `version` is never edited in place, nor by W53 where evidence cites it too, a first version included, as the report is said to have examined it at no version said (AF-EVID-024, #1772) ("Never silently change an argument"). Where a relationship joins several reports to several inputs, no reference can go without changing what it says of the others, so it is refused. The input goes when nothing is left of it but what this rule wrote, unlike EV9's `Artifact`, as its tag says why it was made. `crates/af-registers/tests/covers.rs`, `crates/af-api/tests/covers.rs` |

### Codes

Sent with a choice of the add menu that cannot be made, or with an edit that
was refused. Nothing changes.

| Code | Meaning |
|---|---|
| AF-EDIT-001 | The node is a leaf in GSN: a Solution, Context, Assumption or Justification |
| AF-EDIT-002 | The node's GSN kind is not known (a neutral node), or there is no such node |
| AF-EDIT-003 | GSN does not allow it: a Strategy is supported only by Goals (W13, W14, W48) |
| AF-EDIT-004 | The Strategy is the reasoning of no inference, or of several (W3, W48) |
| AF-EDIT-005 | There is no argument package to add to (W9) |
| AF-EDIT-006 | Only a Goal can be added at the top level (W8) |
| AF-EDIT-007 | Nothing is open |
| AF-EDIT-008 | There is nothing to undo, or nothing to redo |
| AF-EDIT-009 | The document changed after the add menu, or the removal shown, was made: what it offered may no longer hold |
| AF-EDIT-010 | libSACM refused the operations the writing rules made (a fault in the rules, not a mapping decision) |
| AF-EDIT-011 | The id is of no node the diagram draws: only a node's text is set, and only a node is removed |
| AF-EDIT-012 | An identifier cannot be empty (W15) |
| AF-EDIT-013 | Another element of the file has the identifier (W15) |
| AF-EDIT-014 | The text is the value of a terminology expression, which is not changed as text |
| AF-EDIT-015 | Something the diagram does not draw refers to what a removal would delete, or a relationship the diagram does not draw would go with it, or a node holds more than its text (W19), or a line that would go has a source, or another end, in another file (W18, W37; #1830), or a relationship that stays and loses a source is declared other than asserted, abstract or cited, or something else claims something about it (W18, #929); or refers to, or is held by, the line a move would replace, an ACP on it among them (W25); or makes a claim about the inference a connection would add a premise to (W50); or a relationship a move, a connection, an add under a Strategy or a repair would add a source to or take one out of is declared other than asserted, abstract or cited (W3, W25, W28, W50; #937) |
| AF-EDIT-016 | The node is drawn under several nodes (W21) |
| AF-EDIT-017 | The node is joined in a way a move does not carry (W21), a connection does not copy (W47), or a repair does not mend (W28) |
| AF-EDIT-018 | The place is the node itself, or under it, or supports it through another module (W22, W48, W60, W68) |
| AF-EDIT-019 | The node is there already (W22, W48) |
| AF-EDIT-020 | The place is in another argument package (W22, W48, W96): a line between two modules is made only by W105 |
| AF-EDIT-021 | Only a Goal (W26) or a Strategy (W113) is marked undeveloped |
| AF-EDIT-022 | The element is supported: an undeveloped element has no support (W26, W113) |
| AF-EDIT-023 | The element is not joined in a way a repair mends (W28) |
| AF-EDIT-024 | The Strategy supports no Goal, so there is no line to move it by (W21) |
| AF-EDIT-025 | The element keeps a support line where GSN has context, and the Goal is undeveloped (W21) |
| AF-EDIT-026 | Only a Goal or a Solution challenges (W30) |
| AF-EDIT-027 | The line is not the first of the relationship it is drawn for, where a challenge or an ACP of it is drawn (W29, W33) |
| AF-EDIT-028 | A challenge is moved to another node or line, never to the top level (W32) |
| AF-EDIT-029 | GSN puts no ACP there: only on a `SupportedBy` or `InContextOf` line drawn as one, or a Solution or a Context (W33) |
| AF-EDIT-030 | An ACP on a Solution or a Context comes with SACM 2.4: SACM 2.3 cannot hold it (W33, gap row 7) |
| AF-EDIT-031 | The line carries no ACP the diagram draws for that Claim (W35) |
| AF-EDIT-032 | Said by the interface: Delete on a description that the ACPs of several lines show, which does not say which ACP goes; the line's menu does (W35) |
| AF-EDIT-033 | The goal is already an ACP of the line (W36) |
| AF-EDIT-034 | The line is part of the goal's own argument, directly or through a confidence argument within it, through any chain of ACPs, which cannot be its confidence argument (W36, #949) |
| AF-EDIT-035 | An ACP links only to the top goal of an argument package (W36) |
| AF-EDIT-036 | The line from a Goal to its Strategy is removed only with the Strategy: an inference keeps its target (W37) |
| AF-EDIT-037 | Removing the line would change what a node at its end is drawn as: a Solution or a Context known only by its line (W37) |
| AF-EDIT-038 | The line is challenged: it is not removed alone (W37) |
| AF-EDIT-039 | Only a support or context line is removed alone, by a relationship that names its lower end once (W37) |
| AF-EDIT-040 | The nodes no longer share one identifier, or one is not drawn: there is nothing to renumber (W38) |
| AF-EDIT-041 | The Strategy supports no Goal, several, or one together with something else: there is no one line above it to make it the reasoning of (W39) |
| AF-EDIT-042 | Something below the Strategy is not a Goal, or is the Goal above it (W39) |
| AF-EDIT-043 | The Strategy is already the reasoning of an inference (W39) |
| AF-EDIT-044 | The one relationship above the Strategy is evidence, or an inference with a reasoning of its own (W39) |
| AF-EDIT-045 | A text given holds a character XML 1.0 cannot represent, such as U+0001, which libSACM refuses (SACM-XML-003): a file could not hold it |
| AF-EDIT-046 | The id is of no `Term` or `Expression` of the document (W44) |
| AF-EDIT-047 | The term is already a context of the node (W44) |
| AF-EDIT-048 | A Strategy, a counter goal or counter evidence is not given another parent (W47) |
| AF-EDIT-049 | The node is joined to nothing and takes either line, support or context (an away goal, a module reference), the place allows both, and the connection does not say which (W47, W96; #1324), or it is moved, which does not ask (W21, #1757); where the place allows one, a connection draws that one. Before 17 December 2026: the node is under no node, and is moved, not connected |
| AF-EDIT-050 | The element has an implementation constraint, which only an abstract element has (SACM 2.3 §8.6): its uninstantiated mark is not cleared (W54) |
| AF-EDIT-051 | Another element names the element as its abstract form, which is abstract (§8.2): its uninstantiated mark is not cleared (W54) |
| AF-EDIT-052 | The element names an abstract form: it is an instance of a pattern element, concrete (§8.2), and is not marked uninstantiated (W54), nor given a ball or a label, which would mark it (W55, W56) |
| AF-EDIT-053 | A ball of multiplicity or optionality goes only on a line drawn as `SupportedBy` or `InContextOf`: not on a challenge, nor on a line drawn neutral (W55) |
| AF-EDIT-054 | The element at the line's lower end is drawn under several nodes, so a ball could not say which line it decorates (W55, PT7) |
| AF-EDIT-055 | The node records a ball, which decorates its one line, so it is not given another parent (W47, PT7) |
| AF-EDIT-056 | The element records a ball on a line into it, which needs it uninstantiated, so its uninstantiated mark is not cleared (W54, PT9) |
| AF-EDIT-057 | Only a solid ball has a label: the line into the node carries none (W56) |
| AF-EDIT-058 | A module's name is empty (W57, W58) |
| AF-EDIT-059 | Another argument package or interface has the name, or that id, so it would not identify the module (W57, W58; MX5) |
| AF-EDIT-060 | The element is not an argument package of the file (W57 to W59, W75) |
| AF-EDIT-061 | The module holds elements, a link to another file's element, or content not read: only an empty one is removed (W59) |
| AF-EDIT-062 | Something outside the module refers to it or to what it holds (W59); or, besides an instance, outside a pattern package (W82) |
| AF-EDIT-063 | The module is the only element at the top of the file, which cannot be written with none (W59) |
| AF-EDIT-064 | An away element cites an element of another module of the file: that one is in the parent's own module or in none, or no other module holds one of the kind (W60) |
| AF-EDIT-065 | The element is not one an away element of the kind repeats: not a node drawn as that kind, or a citation, a held place or a counter goal (W60; MX7) |
| AF-EDIT-066 | Nothing goes under an away element: no add, move, connection or term context (W61; MX8) |
| AF-EDIT-067 | An away element's identifier, name, statement, undeveloped mark, to-be-supported-by-contract mark and defeat are the cited element's (W62, W70, W87; MX4, DF7) |
| AF-EDIT-068 | Away elements cite what the removal would delete; the answer names them (W63; MX13) |
| AF-EDIT-069 | Pattern notation is added only in a pattern file (R24): in a case the uninstantiated mark is not set, no ball is put on a line or changed, and no label is given; they are only removed (W65; TP20) |
| AF-EDIT-070 | Only a node an away element may repeat is made public: not a Strategy, a counter goal or counter evidence, a held place or an away element (W67; MX16, MX7) |
| AF-EDIT-071 | Several interfaces implement the element's argument package, so which one would publish it cannot be told (W67; MX16) |
| AF-EDIT-072 | Away elements cite the interface citations clearing the public mark would remove; the answer names them (W67; MX16, MX13) |
| AF-EDIT-073 | The element's module, or one around it that the citing module is not in, has an interface that does not publish it (#1755), so no away element cites it (W60, W66; MX6 c) |
| AF-EDIT-074 | Nothing is joined to a module or contract reference but the line it is used by: no add, move or connection under it, and no challenge of it (W69; Table 1:4-2) |
| AF-EDIT-075 | A module or contract reference's identifier is the module's it names, changed by renaming the module (W69; Table 1:4-1) |
| AF-EDIT-076 | A module reference names another module than the one it goes into, than one that holds that one, and than one whose module references lead back to either, whose argument would support itself; or there is no such module (W68; §1:4.3.7) |
| AF-EDIT-077 | A goal to be supported by contract has no support in its module: the mark is not set on a Goal a `SupportedBy` line leaves, and nothing is added, moved or connected in support under a Goal that has it (W70; §1:4.3.2) |
| AF-EDIT-078 | Only a Goal is marked to be supported by contract: not another kind, a neutral node or a counter goal (W70; Table 1:4-1; MX7) |
| AF-EDIT-079 | The element is in a contract module (R30), where the editor does not make this change: a move, a connection of an element of its own or of one with a line already (W47), a repair, a renumbering, a Strategy folded, an ACP linked, or the undeveloped, uninstantiated or multiplicity mark (W74). Added with K1 (6 December 2026) for every change there; narrowed with K2 to what K2 does not edit. Proposed, not decided |
| AF-EDIT-080 | A contract module holds only away elements and the lines between them: an element of its own (a Goal, Strategy, Solution, Context, Assumption, Justification, counter goal, counter evidence or ACP) is not added there, nor anything under one a file left there (W72; CA4, SACM 2.3 §11.5) |
| AF-EDIT-081 | A module or contract reference is not added in a contract module (W74; CA7, Table 1:4-1) |
| AF-EDIT-082 | The public decorator and the to-be-supported-by-contract mark are not set in a contract module; either is cleared (W74; CA7, §1:4.7.3, Table 1:4-1) |
| AF-EDIT-083 | A module named as a participant of a contract module has no interface (W71; CA2, CA8) |
| AF-EDIT-084 | A contract module relates two or more different modules (W71; SACM 2.3 §11.5, `participantPackage[2..*]`) |
| AF-EDIT-085 | An away element of a contract module cites what no participant's interface publishes, or what that of the participant named does not (W72; CA6, §1:4.7.3) |
| AF-EDIT-086 | The module holds other modules, so it takes no node of its own (W76; MX21 a, SACM 2.3 §11.4) |
| AF-EDIT-087 | The module it would go into holds an argument, so it takes no other module (W57, W75, W76; MX21 a, SACM 2.3 §11.4) |
| AF-EDIT-088 | The architecture view is shown, and nothing is added in it: it is read-only (sent by af-api; CA13) |
| AF-EDIT-089 | XMI metadata in the file (an `xmi:Add`'s `addition`, an `xmi:Difference`'s `container`, an `xmi:Replace`'s `replacement`) names an element the change would delete, or what it holds, or a value a text set would drop, and would then name nothing, which libSACM refuses (LIB-EDIT-026): refused before it is offered, and the metadata is not changed. Asked of every delete: a node's removal (W18), a line's (W37), an ACP's description and confidence argument (W35), a public mark cleared (W67), a move, a connection or an add that takes a held place (W3, W21, W47), a Strategy folded (W39), a join repaired (W27), a ball or label removed (W55, W56), the undeveloped and to-be-supported-by-contract marks' tags (W26, W70), the declaration tags of a defeat marked or cleared (W87, W88), and a module removed (W59, W73) (#799); and of every text set that shortens a tag's values, the values beyond its new length dropped, as libSACM keeps a value's id by its position: the to-be-supported-by-contract tag set to `true` (W70), the multiplicity tag set to a ball's value (W55), the label tag set to name a new label (W56), and the declaration tag set to the declaration a defeat replaces (W87) (#802). Each element the change deletes is asked alone, with what it holds: metadata held by another element the same change deletes refuses it too, though the batch might delete that one first. The file is then not changed rather than changed in an order that happens to work |
| AF-EDIT-090 | A pattern's description, and an element's participant text, are set only in a pattern file (R24): in a case they are shown as the file holds them, not set (W77, W78; TP4, TP19) |
| AF-EDIT-091 | A parameter is declared only in a pattern file (R24): in a case a token is plain text (W79; TP5, TP19) |
| AF-EDIT-092 | A parameter is declared as one token in curly brackets and nothing else (W79; TP5, TP6) |
| AF-EDIT-093 | A `Term` or `Expression` of the file is already written as the token (W79, as W40's AF-TERM-002) |
| AF-EDIT-106 | A concrete element of the case names an element of the pattern package as its `abstractForm`, an instance (R36), other than a Goal standing for its uninstantiated top, which is unlinked: the package is not removed (W82) |
| AF-EDIT-107 | The element is no pattern package of the case, the outermost abstract one (R35): it is not removed as one (W82) |
| AF-EDIT-108 | The pattern package holds a link to an element of another file, or content libSACM keeps without reading it: it is not removed, as W59 refuses a module holding them (W82) |
| AF-EDIT-110 | A choice ranges over two alternatives or more: the Goal has fewer support lines (W83) |
| AF-EDIT-111 | A choice ranges over Goals: a support line of the Goal goes to another kind, is neutral or cited, or is no `AssertedInference`; and only a Goal is added under a choice (W83) |
| AF-EDIT-112 | A choice with a Strategy above or below it: not made, as the maintainer decided on 13 December 2026 (W83; pattern plan G5-Q2 (c)); each alternative is written as a Goal |
| AF-EDIT-113 | Retired on 13 December 2026, and no longer sent. It refused a ball, or its label, on the line into a choice; one is set as W91 says (pattern plan G5-Q1 (a)) |
| AF-EDIT-114 | A choice takes only its label and a new Goal: it is not moved, connected, challenged, marked, named or removed by W18, and nothing is moved or connected under it (W83 to W85) |
| AF-EDIT-116 | The element or line is defeated (DF8 of the challenges plan): a command that would write a defeated Claim's declaration, which says `defeated` while the declaration it replaced is in its tag, is refused: the undeveloped and to-be-supported-by-contract marks (W26, W70), and a Goal developed by a node added, moved or connected under it (W1, W21, W47). So is a command that adds a source to, takes one from, retargets, merges or deletes a defeated relationship (W21, W23, W37, W39, W47, W83), and the removal of a node that is one of its several sources (W18, W19): what is defeated is the relationship as it stands. Clear Defeat (W88) comes first; once it is cleared, each command is taken again. Built 9 December 2026 (G5) |
| AF-EDIT-117 | Only a node drawn as a Goal (a counter goal too), an Assumption or a Justification, and a line drawn as `SupportedBy`, `InContextOf` or a challenge, is marked defeated: a Strategy, a Solution or a Context has no declaration to hold it in SACM 2.3 (gap row 3), and a module, a contract or a reference to one is no assertion (W87; DF5) |
| AF-EDIT-118 | Nothing challenges the node or line: defeat is the outcome of a valid challenge, so only what a challenge targets is marked defeated (W87; DF6) |
| AF-EDIT-119 | The defeat records no declaration it replaced (no tag `assuranceForge.gsn.declaration`, or one whose values name none or disagree), as in a file from another tool: Clear Defeat would have to guess it (W88; proposed 9 December 2026) |
| AF-EDIT-120 | A node is one of several sources of a relationship that a challenge targets: removing it, moving it or repairing its join would take it out, and a challenge of "A and B support C" is not one of "B supports C" (W18, #929; W25, W28, #937; as W37 refuses a challenged line, AF-EDIT-038) |
| AF-EDIT-121 | A line's declaration is not cleared: it is declared `asCited`, or is a citation, so its declaration is that of the relationship it cites (W89, #940) |
| AF-EDIT-122 | The place is in the confidence argument of a line the node's own argument holds, through an ACP on it or a chain of them: under it, that line would be part of its own confidence argument (W22, W48, W60, W68, #954) |
| AF-EDIT-123 | Instantiate…: the Goal's branch holds no pattern notation, no uninstantiated node, ball or choice (W90) |
| AF-EDIT-124 | Instantiate…: no Goal to hang the pattern notation from, a concrete Goal above every node of it on the way up, or a node below it there with more than one parent (W90) |
| AF-EDIT-125 | Instantiate…: the rest of the case names the branch, by a second parent, a reference to one of its elements, a context on one of its lines, a confidence argument of one of its lines shared with it, or the Goal's own context reached from below (W90) |
| AF-EDIT-126 | The file is open read-only, a GSN Metamodel file (GF-1, GM4): every edit of it is refused, by a person or an agent |
| AF-EDIT-128 | The case's texts with no language are to be tagged with what is not a well-formed BCP 47 language tag (W92, #1195) |
| AF-EDIT-129 | The case's texts with no language are to be tagged with a language that would be its third: it holds a second already, and the language is neither English nor that one (W92, LG2, #1219) |
| AF-EDIT-130 | The element whose name is to be set as the case's is no `AssuranceCasePackage` at the top of the file, or is a pattern's, whose name is set with the pattern's other topics (W93, W77) |
| AF-EDIT-131 | The case is to be given an empty name (W93) |
| AF-EDIT-139 | The element whose description is to be set is no module, contract module or case: an interface, a pattern's copy or what it holds, a package of a pattern file, or no package (W102) |
| AF-EDIT-140 | A node to be moved has the identifier of a node the chosen module already has (W105, GSN v3 §1:4.2.2) |
| AF-EDIT-141 | A node to be moved is public: an interface of its module cites it (W105, R26) |
| AF-EDIT-142 | Moved, an away element would cite its own module: one in the chosen module cites a node to be moved, or one to be moved cites the chosen module (W105, R22) |
| AF-EDIT-143 | Moved, the node would change the top goals of a module with no interface that a module or contract reference names, so the reference would stand for other goals (W105, V16) |

`af-terms` sends its own codes for a change of the glossary that was refused
(W40 to W43, W110, W111). Nothing changes.

| Code | Meaning |
|---|---|
| AF-TERM-001 | A term's text is empty (W40, W41) |
| AF-TERM-002 | Another term is written the same (W40, W41) |
| AF-TERM-003 | Another category of the package has that name (W42) |
| AF-TERM-004 | Only a `Term` has a source: an `Expression` has none (W41) |
| AF-TERM-005 | There is no term with that id |
| AF-TERM-006 | There is no category with that id (W40, W41, W42) |
| AF-TERM-007 | The package is no `TerminologyPackage` (W40, W111) |
| AF-TERM-008 | The file has several terminology packages and none was chosen (W40) |
| AF-TERM-009 | Something refers to it, or to what it holds (W43) |
| AF-TERM-010 | The name or definition is an `ExpressionLangString` (W41, W111) |
| AF-TERM-011 | A category's name is empty (W42) |
| AF-TERM-012 | XMI metadata in the file names the term or category, or what it holds, which would then name nothing: it is not removed (W43; #799) |
| AF-TERM-013 | Another glossary of the case has that name (W110, W111) |
| AF-TERM-014 | A glossary's name is empty (W110, W111) |

`af-registers` sends its own codes for a location that was not given,
changed or cleared (W45, W46), for a `Resource` not removed (W52), and
for a version or a date not given, changed or cleared (W53), and for an
element not cited (W101).
Nothing changes.

| Code | Meaning |
|---|---|
| AF-EVID-001 | The id is of no node drawn as a Solution, or of an away solution (R25), whose evidence is the cited one's |
| AF-EVID-002 | The `Resource` is not one the evidence cites directly |
| AF-EVID-003 | The value is an `ExpressionLangString`, whose text is its term's (L8) |
| AF-EVID-004 | No `Resource` was named, and the evidence cites several |
| AF-EVID-005 | Something refers to the location, or to a value a clear removes (libSACM's `PartReference`, `MetadataReference`) |
| AF-EVID-006 | The id is of no `Resource` (W52) |
| AF-EVID-007 | Something refers to the `Resource`, or to something it holds, or XMI metadata names one of them (W52; #802) |
| AF-EVID-008 | The `Artifact` is not one the evidence cites directly (W53) |
| AF-EVID-009 | No `Artifact` was named, and the evidence cites several (W53) |
| AF-EVID-010 | A name written where there was none, with no language named (W100) |
| AF-EVID-011 | The element to cite is no `Artifact` or `Resource` of the file, or is one a pattern's copy holds (W101) |
| AF-EVID-012 | The evidence cites the element already (W101) |
| AF-EVID-013 | The id is of no `Artifact` (W103) |
| AF-EVID-014 | Something refers to the `Artifact`, or to something it holds, or XMI metadata names one of them (W103) |
| AF-EVID-015 | The `Artifact` may take part in how modules link, or something this file does not read may cite it: it is a citation, is held in a package interface or binding, or is in a package one names; or the file names anything by an `href`, into another file (SF5) or an `XPointer` into itself (W103) |
| AF-EVID-016 | AF-EVID-015, of a `Resource` (W52; #1407, #1409) |
| AF-EVID-017 | The element is not one the evidence cites directly, so there is no citation to stop (W104) |
| AF-EVID-018 | The element the evidence cites is no `Artifact` or `Resource` of the file, such as a `Technique`, or names nothing (W104) |
| AF-EVID-019 | What is to cover something is no `Artifact` held by a plain `ArtifactPackage`, or is the input itself (W106) |
| AF-EVID-020 | No key for the input (W106) |
| AF-EVID-021 | The file has no input with the key, and no name was given (W106) |
| AF-EVID-022 | The name given is not the one the input with the key has (W106) |
| AF-EVID-023 | The dependency is recorded for several reports on several inputs, or something refers to it (W106) |
| AF-EVID-024 | The version is of an `Artifact` that a report is said to cover, so giving, changing or clearing it would change what that report examined (W53, W106; #1772) |
