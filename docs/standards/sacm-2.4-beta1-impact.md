# SACM 2.4 Beta 1: impact analysis

**Status: analysis of 2 October 2026, brought to the Rust application on 24
December 2026 (#1639).** Nothing here changes what the project claims: SACM 2.3
(`formal/23-05-08`) is the only version
[libSACM](https://github.com/lasrod/libSACM) and Assurance Forge read and write.
Raised by [#474](https://github.com/lasrod/assurance-forge/issues/474). The page
as it was written for the C++ application is on the
[`cpp` branch](https://github.com/lasrod/assurance-forge/blob/cpp/docs/sacm/sacm-2.4-beta1-impact.md).

## Summary

OMG published SACM 2.4 Beta 1 in September 2026. It is a rewrite of the
metamodel, not a revision of it, and it cannot be implemented as an interchange
format yet.

- **It is not the standard.** OMG labels the beta "for informational purposes"
  and says the formal version "is the version that should be followed for
  compliance". 2.3 is still that version.
- **Almost nothing carries over unchanged.** Of the 55 classifiers in the 2.3
  model, 23 are gone and 30 of the remaining 32 changed. Only `Participant` and
  `Technique` are identical. The 2.4 model has 131 classifiers.
- **The file format is not defined.** Every compliance point requires XMI that
  conforms to "the SACM XML Schema", and no schema, namespace URI or native
  example document is published. The only example in the specification is a UML
  model with a MagicDraw profile applied.
- **The specification text and its normative model disagree** on identity
  (`gid` against `elementId`), on the assertion-declaration literals, and on
  several types and multiplicities. A conformance test cannot be written against
  a requirement the two sources state differently.
- **The direction is good for us.** The two changes
  [#200](https://github.com/lasrod/assurance-forge/issues/200) asked the RTF for
  both landed: defeat now applies to every argument element, and `Claim.subject`
  reaches any element. GSN Choice cardinality, Challenge and undeveloped all get
  a standard home.

**Recommendation:** do not implement 2.4 against Beta 1. Report the defects below
to OMG while finalization is open, keep the 2.3 claim as it is, and revisit when
one of the [triggers](#when-to-revisit) fires. A 2.4 implementation is a second
metamodel beside the first, on the scale of building libSACM.

## What was reviewed

Fetched with `bash scripts/sacm24/fetch-references.sh` into
`target/sacm-references/`, which is not committed: the files are OMG's. The script fails if OMG republishes
a file, because this page would then describe something else.

| Document | OMG ID | Standing | SHA-256 |
|---|---|---|---|
| Specification PDF, 161 pages | `ptc/26-06-34` | Normative | `25f32d1c…c39997ff5` |
| `SACM2.4_Metamodel.xml` | `ptc/26-05-28` | Normative, machine readable | `0581dfa0…23db110830` |
| Specification with change bars, 181 pages | `ptc/26-06-35` | Informative | `6840a0f6…ef1fe5f96` |
| XMI for the SACM 2.4 UML Profile | `ptc/26-05-21` | Informative, machine readable | `9149a041…1918838b` |

Source: <https://www.omg.org/spec/SACM/2.4/Beta1/About-SACM>.

**State of the revision** (2 October 2026). All 59 `SACM24-*` issues, which were
all `open` in July, are `closed`. The
public list of issues against 2.4 Beta 1 is empty. The specification page links
a `SACM25` tracker that is members-only, and a public "report an issue" form.
No date for the formal 2.4 is published.

**How the class tables were produced.** `python scripts/sacm24/diff_metamodel.py`
compares the two machine-readable models and prints every removed, added and
changed classifier with its features. Every class-level statement on this page
comes from that output, not from reading diagrams.

**Limit of the text review.** Both PDFs embed their fonts without a Unicode map,
so ordinary text extraction returns nothing readable. The text was recovered by
matching each embedded glyph outline against the installed Times New Roman,
Arial and Courier New fonts, which recovered 98% of the characters. The
remaining 2% is set in Aptos, which was not available to match, and is almost
entirely labels inside figures. Clause prose, attribute lists, constraints and
the Annex B listing were all read; the figures were not.

## What changed in the metamodel

### Structure

| | 2.3 | 2.4 Beta 1 |
|---|---|---|
| Classifiers | 55 | 131 |
| Packages | Base, AssuranceCase, Terminology, Argumentation, Artifact | Foundation, Base, Packaging, Terminology, Argument, Artifact, Mapping (GSN, CAE), NonNormative (seven sub-packages) |
| Mandatory compliance point | Assurance case | Packaging |
| Optional compliance points | 4 | 10 |
| Model form | UML model exported from MagicDraw | The same, with the classes nested inside a `uml:Profile` |

The 131 classifiers split as 66 in the six core packages, 30 in the GSN and CAE
mapping packages, and 35 under `NonNormative`.

- **New `Foundation` package.** `Element`, `NamedElement`, `Namespace`,
  `Package`, `PackageableElement`, `DirectedRelationship` and `VisibilityKind`,
  copied from UML. `SACMElement` now extends `PackageableElement`, so every
  element has UML visibility and ownership.
- **Multiple inheritance throughout.** `Artifact` is both an `ArtifactAsset`
  and an `ArtifactReference`. `Join` is both a `Claim` and an
  `ArtifactReference`. `SACMModel`, the base of every package and group, is a
  `ModelElement`, an `Assertion` and an `Assessment`. In 2.3 a class has one
  superclass, and libSACM's model mirrors 2.3.
- **Optional capabilities are added onto the core classes.** Clause 15 defines
  seven optional capabilities as "additions to the existing items". In the model
  they are already merged in: seventeen features of core classes are typed by
  `NonNormative` classifiers, and `SACMModel` specializes `Assessment`. This is
  the authors' design, not an error. For an implementer it means the core
  classes cannot be read from the model file without also meeting those types.

### Removed and renamed

The issue is the one of OMG's revision task force that asked for the change.

| 2.3 | 2.4 Beta 1 | Issue (SACM24-) |
|---|---|---|
| `AssertionDeclaration` (5 literals) | `AssertionDeclarationKind`: `axiomatic`, `assumed`, `asserted`, `byRule` | 12 |
| `defeated` literal | `ArgumentConcept.isDefeated : Boolean[0..1]` | 48, 73, 82 |
| `Assertion.metaClaim` | removed | 38, 50 |
| — | `Claim.subject : SACMElement[0..*]`, `Claim.whole : SACMModel[0..*]` | 83 |
| `AssertedArtifactSupport`, `AssertedArtifactContext` | removed; `AssertedEvidence` and `AssertedContext` cover them | 15 |
| Relationship ends typed `ArgumentAsset`, restricted by OCL | New abstract `Targetable`; each relationship redefines its own ends | 49, 82 |
| `gid : String[0..1]` | `elementId : UID[1]` | 17 |
| `isAbstract`, `citedElement`, settable `isCitation` | `isSACMAbstract`, `cited` plus `citedIRI`, derived `isCitation` | 17 |
| `UtilityElement`, `Note`, `TaggedValue`, `ImplementationConstraint` | `BaseElement`, `SACMComment`, `NamedValue`, `SACMConstraint` | 13 |
| `Description` class | `SACMElement.description` attribute | 13 |
| `LangString` | merged into `MultiLangString`, moved to Terminology | 2, 3, 6, 98 |
| `ModelElement.name : LangString[1]` | `elementName : ExpressionLangString[0..1]` plus derived `/name` | 4, 37 |
| `ArgumentationElement` | `ArgumentElement` | 8 |
| `XPackageInterface`, three `XPackageBinding` classes | `XInterfacePackage`, one `BindingPackage` | 11 |
| `ArtifactElement` in Base, parent of everything | moved to Artifact; `ModelElement` is the shared base | 7, 13 |
| `ArgumentGroup`, `ArtifactGroup`, `TerminologyGroup` | one `Group` | 16 |
| `Property` | removed; `NamedValue` | 53 |
| Package content rules as prose | ownership rules made part of the mandatory point | 18, 56, 57, 105 |

Further changes:

- **`AssertedRelationship.reasoning` is gone.** The link is inverted:
  `ArgumentReasoning.relationship : AssertedRelationship[0..*]`.
- **`needsSupport` is replaced by `SACMElement.needsDevelopment`**, available on
  every element, not only assertions.
- **Assets nest.** `ArgumentAsset.ownedArgumentAsset` and
  `ArtifactAsset.ownedArtifactAsset` let an asset contain assets.
- **`ArtifactReference.reference` is typed `SACMElement`**, not
  `ArtifactElement`, so an argument can cite a whole package as evidence.
- **`Artifact.date` became `versionReleaseDate`**, with new
  `externalDocumentIRI` and `internalReference`.
- **`Resource.location` is now in the model.** Its absence from `ptc/22-03-13`
  is one of the [2.3 defects](sacm-23-specification-defects.md) we recorded.
- **New `SACMDependency`**, and `SACMModel.isPattern` / `isModel` on every
  package and group.

### Annex G does not give a migration

Annex G is titled "Transformation from SACM 2.3 to SACM 2.4" and marked
normative. It is two pages of numbered remarks ("TagValue is renamed
NamedValue"). It covers most renames and merges, but it does not mention
`metaClaim`, `gid`, `AssertedRelationship.reasoning`, `participantPackage`,
`Property` or `Description`, all of which are removed. For those, a 2.3-to-2.4
converter would be our own design, and the specification gives no way to check
it.

## Why Beta 1 cannot be implemented yet

### No interchange format is determined

Clause 2 requires each compliance point to "import and export XMI documents that
conform with the SACM XML Schema produced by applying XMI rules to the normative
MOF metamodel". Three things are missing.

1. **No schema is published.** The specification page lists four documents and
   none is an XSD.
2. **The normative model declares no namespace URI.** No package in
   `SACM2.4_Metamodel.xml` has a `URI`. This was already true of 2.3, and is why
   the namespace libSACM writes is a choice of its own. 2.4 does not fix it.
3. **The model's names are not ready to be element names.** Like the 2.3 model
   it is a UML export from MagicDraw, now with the classes nested inside a
   `uml:Profile` named `SACM2.4`. Under XMI rules a class name becomes an element
   name, and several are visibly unedited: `Asssessment`,
   `DefeationtMechanismKind`, `StructuredAssuraceArtifactDiagram`,
   `RealNameValue`, and `GSNContext` with a trailing line break inside the name.

The one example document, Annex B, is still headed "Examples of Assurance Cases
in SACM 2.0 XMI". It is a `uml:Model` of `uml:Class` and `uml:Dependency`
elements with stereotypes applied from
`http://www.magicdraw.com/schemas/Profile.xmi`. That is a vendor namespace, and
it is the UML Profile dialect, which is the one compliance point we do not claim
in 2.3 either.

So two tools that each implement 2.4 Beta 1 natively have no basis for reading
each other's files. For 2.3 we had the EMF reference implementation and
third-party files to test against. For 2.4 there is no reference implementation and no file to test against.

### The text and the model contradict each other

Each row is a place where a test would have to pick one source and fail the
other.

| Subject | Specification text | `SACM2.4_Metamodel.xml` |
|---|---|---|
| Element identity | 9.2 lists `gid : String[0..1]` | `elementId : UID[1]`; no `gid` |
| Declaration literals | 13.6: `axiomatic`, `assumed`, `asserted`, `needsSupport` | `axiomatic`, `assumed`, `asserted`, plus `byRule` from clause 15; no `needsSupport` |
| `AssertedEvidence.evidence` | 13.13: `[0..*]` | `[1..*]` |
| `Claim.value` | 13.9: `MultiLangString` | `ExpressionLangString` |
| `BindingPackage` superclass | 10.5: `SACMPackageWithBinding`, `ScopedPackage`; 11.3: `ModelElement` | `ScopedPackage`, `SACMPackageWithBinding` |
| `SACMElement.abstraction` | 9.2: `[0..1]` | `[0..*]` |
| `AssertedRelationship.isCounter` | 13.11: `Boolean [1]` | `Boolean [0..1]` |

Other signs that the text has not been through editing:

- Clause 2.1 announces "eleven compliance points". Clause 2 then numbers them
  2.2 to 2.5 and 6.6 to 6.12.
- Six compliance points require conformance to a "non-normative MOF metamodel
  defined in the informative" clause 15, so it is unclear whether that clause
  binds a tool claiming one of them.
- Annex C still gives concrete syntax for `needsSupport`, `defeated` and
  `asCited` claims and relationships. The model has none of the three as a
  declaration.
- 13.4 describes `ArgumentPackageInterface`, `ArgumentPackageBinding` and
  `ArgumentationElement`, which are the 2.3 names.

The full list, limited to what can be checked from the documents alone, is in
[Beta 1 inconsistencies to report](sacm-24-beta1-specification-defects.md).
It was reviewed a second time on 2026-10-02 to remove anything that reflected
our GSN-only use of SACM or that the authors plainly intended.

## Effect on GSN support

The canvas and the SVG export draw GSN, and 2.4 changes no GSN symbol. The effect
is on how a GSN argument is stored, so the issue's "GSN canvas and
visualization" area is the least affected part of the application.

Annex A adds a GSN mapping as classes (`Mapping/GSN`, 19 classifiers). It is
marked informative in the text, although the classes sit in the normative model
file. Its reference list names GSN v2 (SCSC-141B, 2018), but it also models
challenges, which are new in GSN v3 (corrected on 2026-12-24). It differs from
[the mapping we implement](sacm-gsn-mapping.md), which follows the SCSC GSN
Metamodel v2.2.

| GSN | Assurance Forge today (2.3) | 2.4 Beta 1 Annex A |
|---|---|---|
| Goal | `Claim` | `GSNGoal`, a `Claim` |
| Strategy | `ArgumentReasoning` | `GSNStrategy`: `ArgumentReasoning` and `Join`, so also a `Claim` |
| Solution | `ArtifactReference` | `GSNSolution`, an `Artifact` (itself now an `ArtifactReference`) |
| Context | `ArtifactReference`; a `Claim` reached as context stays a Goal | `GSNContext`: `Context` in the model, `Artifact` in the text |
| Assumption, Justification | `Claim`, `assumed` / `axiomatic` | the same |
| Undeveloped | Goal: `assertionDeclaration = needsSupport`. Strategy: a tagged value, `assuranceForge.gsn.undeveloped` | `needsDevelopment`, on any element |
| Uninstantiated | `isAbstract` | `isSACMAbstract` |
| Choice, and "m of n" | `ArgumentReasoning` with tagged values for the role and the bounds | `GSNChoice`, a `Join` with `lowerBound` / `upperBound` |
| Challenge | a relationship with `isCounter` | `isChallenge`, redefining `isCounter`, on every GSN relationship |
| Defeated | declaration literal `defeated`, assertions only, and a tagged value for the declaration it replaced | `isDefeated`, any argument element |
| Assurance Claim Point | `metaClaim` of an assertion; refused on a Solution or a Context, which have none | no ACP class; `Claim.subject` can reference any element |
| Away elements | `isCitation` / `citedElement` | `cited`, or `citedIRI` across models |
| Contract module | `ArgumentPackageBinding` | the single `BindingPackage` |
| Architecture view | drawn from the packages, not stored | `GSNArchitectureView` diagram class |

What this means:

- **Three of our recorded gaps would close.** Defeat on Solutions and
  Strategies, ACPs on Solutions and Contexts, and Choice cardinality are all
  expressible in 2.4. The first two are what #200 was going to ask the RTF for.
- **ACPs would have to move.** `metaClaim` is deleted, so the ACPs written today
  have no 2.4 form except through `Claim.subject`.
- **Several tagged values would become unnecessary:** those for an undeveloped
  Strategy, for a Choice and its bounds, and for a defeat's earlier declaration.
- **GSN v3 is still not covered.** Annex A has no ACP class and no dialectic
  vocabulary beyond `isChallenge`. The SCSC metamodel remains at v2.2. Neither
  body has published a GSN v3 metamodel, so our v3 features would still rest on
  our own reading.
- **Strategy is stored differently.** Under Annex A a strategy is an
  `ArgumentReasoning` that is also a `Join`, and so technically a `Claim`. With
  `joinType` `combine`, which 15.1.3 requires for a strategy, it has no logical
  meaning of its own (15.1.2; corrected on 2026-12-24). Under the SCSC mapping
  it is reasoning attached to an inference. A file written one way does not
  read as the other.

### Layout

Assurance Forge lays a diagram out each time and stores no coordinates in the
file, and that still holds: `SACMView` is an optional compliance point. Beta 1
does define geometry: `NonNormative/SACMView/DI`
contains `Bounds`, `Point`, `Shape`, and `Edge` with `waypoint`, copied from OMG
Diagram Interchange. If layout ever has to travel inside a SACM file, this is the
standard target, and our deterministic layout output already has that shape.

## What it would touch

| Where | What 2.4 would require |
|---|---|
| libSACM's model, reader, writer, validation and edits | A second model beside the first. Its classes, names and containment rules are 2.3's |
| `af-gsn`, which reads SACM as GSN and makes every edit a SACM operation | A second mapping, for each construct in the table above, and the same rule: a mapping is decided, never guessed |
| [The mapping page](sacm-gsn-mapping.md) | Rules for 2.4 beside those for 2.3, each with its evidence |
| Cases users have | A 2.3 to 2.4 conversion that Annex G does not specify, and a decision on whether saving changes a file's version |

A 2.3 file must go on saving as the same 2.3 file, so 2.4 would be added: a
version the file declares, not a replacement. Today libSACM refuses a file whose
namespace is another revision's (SACM-XMI-008), so a 2.4 file is not read as 2.3
by mistake.

## Options

| | Option | Cost | Result |
|---|---|---|---|
| A | **Stay on 2.3, report defects, watch** | Small | Conformance claim stays true. We influence the formal text. |
| B | Read-only 2.4 import | Medium | Not possible today: there is no file format to read. |
| C | Dual-version library | Large | The eventual shape, once the format exists. |
| D | Move to 2.4 and drop 2.3 | Large | Breaks every existing case and the only conformance claim that can be shown. |

A is recommended. C is where this ends up. The preparation for it is discipline,
not code: 2.3's own names (`metaClaim`, `needsSupport`, `TaggedValue`) do not
become words of the interface or of an agent's tools.

## Decision and preparation

**Decided 2026-10-02: implementation is postponed.** Too much of the beta is
missing or unclear to build against. What could be prepared without the missing
parts has been:

| Prepared | Where | Use |
|---|---|---|
| The hashes of the four beta documents | `scripts/sacm24/fetch-references.sh` | Detects a republished beta |
| Class-level comparison with 2.3 | `scripts/sacm24/diff_metamodel.py` | Re-run against a Beta 2 or the formal version |
| Baseline of the beta model | [metamodel inventory](sacm-2.4-beta1-metamodel-inventory.md) | A later version is diffed against this page |
| List of inconsistencies for OMG | [Beta 1 inconsistencies to report](sacm-24-beta1-specification-defects.md) | Input to OMG while finalization is open |
| Where 2.3's names are in the code | [below](#where-the-23-names-are-today) | Scope of a later migration |

Not prepared, deliberately: no detection of a 2.4 document, no 2.4 classes and
no fixtures. With no namespace to detect, any rule would be a guess.

Sending the list of inconsistencies to OMG is the maintainer's to do, tracked in
#200.

### Where the 2.3 names are today

Checked on 24 December 2026, in the crates' sources:

- **`metaClaim`** is in `af-gsn` (nine files: the view, and the commands that
  add, move or remove an ACP or what one is on), in one file of `af-review` and in
  one of `af-agent`. This is the largest single piece of a migration: in 2.4 the
  reference points the other way, from the confidence claim to its subject.
- **`assertionDeclaration` and `needsSupport`** are in `af-gsn`, and beside it
  in the crates that show or describe a declaration (`af-api`, `af-agent`,
  `af-export`, `af-rebuild`, `af-review`, `af-sccg`).
- **`TaggedValue`** is in `af-gsn`, `af-registers` and `af-rebuild`.

None of this is worth changing now. It is recorded so that the work is scoped
when a trigger fires.

### Order of work once a trigger fires

1. Run the fetch script and the comparison again; update this page and the
   inventory.
2. Decide the GSN mapping, Annex A or the SCSC metamodel, for each construct, in
   [the mapping page](sacm-gsn-mapping.md).
3. Add the 2.4 model to libSACM beside the 2.3 one, the reader first, with
   fixtures taken from whatever files of others then exist.
4. Design the 2.3 to 2.4 conversion as an action the user asks for. Opening and
   saving a 2.3 file must keep producing the same 2.3 file.

### When to revisit

Run the fetch script and the comparison again, and re-read this page, when any of
these happens:

- OMG publishes the formal SACM 2.4, or a Beta 2.
- A namespace URI, an XSD or an Ecore for 2.4 appears, from OMG or from the
  maintainers of the 2.3 EMF implementation.
- Any other tool writes a native 2.4 file we can obtain.
- SCSC publishes a GSN metamodel for v3, which would settle the Strategy and
  ACP mappings independently of Annex A.

## Open questions

1. Is `needsSupport` meant to survive? The text keeps it and the model replaces
   it with `byRule`. `needsDevelopment` appears to be the intended replacement.
2. Is Annex A's GSN mapping meant to supersede the SCSC metamodel's? The two
   disagree on Strategy, Solution and Context.
3. Does clause 15 bind a tool that claims one of its compliance points? It is
   headed informative, and clause 2 uses "shall" about it.
4. Will the formal version define a native XMI namespace, or is the UML Profile
   the intended interchange?
