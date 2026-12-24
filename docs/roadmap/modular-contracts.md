# Modules: contract modules and the architecture view

**Authority: plan, decided.** Written on 5 December 2026. The user decided
CA4 on its own on 5 December 2026, and accepted every other decision as a set
the same day. It is the "plan of its own" that the
[modular plan](modular-extension.md) gave contract modules and the
architecture view (MX1 c, decided 3 December 2026). Each decision says who settled it: **the standard** (cited), or **decided by the user** (on its own, or with the other decisions of 5 December 2026 accepted as a set). The
mappings are in the [mapping record](../standards/sacm-gsn-mapping.md); K1
replaced R15 for bindings with R30 and R31 on 6 December 2026.

It comes after the modular plan's M7 (interfaces and the public decorator),
M8 (module and contract references) and M9 (to be supported by contract): a
contract relates interfaces, and is named by a contract reference.

## The need

- **GSN v3 has two views of modules** (§2:9.5.1, footnote 5): the argument
  view, which the editor draws per argument package, and the architecture
  view, "which shows the modules and contracts that the module contains and
  the inter-module relationships". The second is not built.
- **Contract modules** relate the interfaces of modules "to show how the
  arguments in one module support another" (§1:4.7.1). The view keeps a
  binding's elements out of the diagram today, each with AF-VIEW-006 (R15).
- **The C++ application** planned both and built neither (AF-MOD-002,
  AF-MOD-008, AF-MOD-010; GSN3-MOD-002, GSN3-MOD-011).
- **No sample has a binding**: none in `testdata/sacm`, `examples/`, or
  libSACM's fetched corpus. `testdata/sacm/modular.sacm.xmi` has an
  interface.

## What the standards say

Read on 5 December 2026 from GSN Community Standard v3 (May 2021), SACM 2.3
(`formal/23-05-08`) and libSACM 0.5.0's decisions.

**GSN v3.**

- **Contract modules** (§1:4.7). "A contract module is a special type of
  module that controls the relationship between argument module interfaces
  using arguments to define how a goal in one module is supported by one or
  more goals in one or more other modules. It also enables argument to
  justify the consistency of context between those goals" (§1:4.7.2). "It
  does not have a module interface of its own and cannot publish public
  elements. All references from the contract module to elements in argument
  modules must be made using away elements … and can only be made to
  elements that exist in module interfaces that have been made visible to
  it" (§1:4.7.3). It "can contain other modules", private to it (§1:4.7.4).
  A contract "may be described in textual form (e.g. as a table)" (§1:4.7.1;
  Table 2:9-1).
- **Inside one** (Table 1:4-2): SupportedBy also "away_goal-to-goal,
  away_goal-to-strategy, away_goal-to-away_goal"; InContextOf also
  "away_goal-to-away_context, away_goal-to-away_assumption,
  away_goal-to-away_justification". Away goals may be decomposed there
  (§1:4.3.2), "the top away goal is used to reference a goal that is
  'supported by contract' in its local module" (§2:9.4.3), and that goal
  "must not be decomposed in its host module" (§1:4.3.2). Module and contract
  references and the to-be-supported-by-contract decorator "cannot be used
  within a contract module" (Table 1:4-1).
- **The architecture view** (§1:4.4, §1:4.5). "Goals, strategies, solutions
  and context are not shown …; instead, just the modules and their
  relationships are depicted. The relationships are summarised such that
  rather than using separate links for each pairing of elements between the
  modules, only one link is shown" (§1:4.5.1). ModuleSupportedBy "indicates
  that there exists one or more goal and/or strategy within module 1 which is
  supported by one or more goal(s) and/or evidence elements within module 2"
  (§1:4.5.2); ModuleInContextOf a "contextual reference(s) from a
  strategy/goal within Module 1 to a context element" of Module 5 (§1:4.5.4);
  the composite relationship both; any of them in either direction
  (Table 1:4-4). Module and contract symbols carry their identifier and an
  optional description; a contract has a full and a simple form, and "an
  architecture view may use either form but should be self-consistent"
  (§1:4.5.3). An interface connector, "a small square on the boundary of a
  module symbol", names the interface a relationship uses; "where no
  interface is declared the default interface is assumed" (Table 1:4-3,
  §1:4.5.5). Mutual support between modules is allowed "provided that this
  does not create circularity within the argument" (§1:4.5.2; §2:9.4.2,
  step 1).

**SACM 2.3.**

- A contract module is an `ArgumentPackageBinding` (mapping table [M]):
  "used to record the argument that connects the arguments of two or more
  ArgumentPackages" (§11.5), with `participantPackage:ArgumentPackage[2..*]`,
  whose OCL requires interfaces
  (`pp.oclIsTypeOf(Argument::ArgumentPackageInterface)`).
- **What it holds.** §11.1: a binding "may contain additional argument
  structures to provide the rationale of the binding". §11.5's OCL:
  `self.argumentationElement->forAll(e|e.isCitation = true and e.citedElement <> null`.
  libSACM resolves the two (D-IFACE-CITE): a binding's children are
  citations or `AssertedRelationship`s, anything else SACM-PKG-001, an
  Error. So a contract module's **own** goals, strategies and justifications
  have no SACM 2.3 form inside it: gap row 18 of the
  [gap report](../standards/sacm-gsn-metamodel-gaps.md), added with this
  page.
- **Where it is.** §11.5: "An ArgumentPackageBinding resides within an
  AssuranceCasePackageBinding", which binds peer `AssuranceCasePackage`s
  (§9.4). As an `ArgumentPackage` it may also be held by an argument package
  or by the case's `AssuranceCasePackage`, and libSACM accepts it there
  (D-PKG-HOMOG: a contained binding does not break §11.4's rule).
- **The architecture view** has no SACM 2.3 class (gap row 11); none is
  needed for a view derived from the elements.

## Decisions

| | Question | Options | Recommended | Who | Why |
|---|---|---|---|---|---|
| CA1 | **The carrier of a contract module** | An `ArgumentPackageBinding` | As listed | **The standard**: mapping table [M]; SACM §11.5 | Already recorded |
| CA2 | **Its participants** | The interfaces of the modules it relates, at least two | As listed | **The standard**: SACM §11.5 (`participantPackage[2..*]`, its OCL); GSN §1:4.7.1, §1:4.7.3 | A module with no interface takes part once it has one (M7, MX16) |
| CA3 | **Where a new one is held** | (a) beside its participants' modules: in the argument package that holds them all, or in the case's `AssuranceCasePackage` when they are at the top; (b) in an `AssuranceCasePackageBinding` (§11.5's prose) | (a) | **Decided by the user on 5 December 2026 (accepted as a set)** | (b) needs peer `AssuranceCasePackage`s (§9.4), which a case in one file has not. (a) is valid SACM 2.3 (D-PKG-HOMOG), and matches GSN's picture of a contract among the modules it relates (Figure 1:4-7, Figure 1:4-9) |
| CA4 | **What a contract module holds** | (a) away elements and the relationships between them only; its own goals, strategies and justifications refused with a code saying SACM 2.3 cannot hold them; a file's binding that holds them drawn as it is, with libSACM's SACM-PKG-001; (b) its own argument in a companion argument package, tagged as the binding's, cited from it; (c) no contract modules until SACM 2.4 | (a), decided | **Decided by the user on 5 December 2026** (Q-CA4) | (a) holds the matching itself: an away goal citing the goal that needs support, supported by away goals citing the goals that give it, with away context (Table 1:4-2). What it loses is a strategy or a justification of the contract's own (Figure 2:9-1's DecompJust). (b) invents a tag to stand for containment SACM forbids. (c) waits on a beta |
| CA5 | **Reading a binding** (R15's replacement for bindings) | A contract module: a diagram of its own, opened from its Case Explorer row; its citations read as away elements (R19 to R23, through the participants' interfaces, MX9), lines from them allowed (MX8's exception); its relationships drawn as SupportedBy and InContextOf. A Claim, an `ArgumentReasoning` or an `ArtifactReference` of its own that is no citation (CA4 refuses to make one, a file may hold one) is drawn by the ordinary reading rules (R2 to R11) as the Goal, Strategy, Justification or other kind it is, with libSACM's SACM-PKG-001 kept in the problem list; only an element whose kind those rules cannot tell is drawn neutral with its code, as anywhere else. In the whole case, its elements are nodes like any package's | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | GSN draws a contract module with the argument-view notation (§1:4.3.5, §2:9.4). The whole case draws what the file holds (A5), and "drawn as it is" (CA4) means by the rules every other package uses: drawing a known Goal neutral would hide what the file says. The diagnostic, not the drawing, says the binding is invalid SACM 2.3 |
| CA6 | **What may be cited from one** | Only citations in the participants' interfaces | As listed | **The standard**: §1:4.7.3 | |
| CA7 | **What a contract module may not hold** | Module and contract references; the to-be-supported-by-contract decorator; the public decorator | As listed | **The standard**: Table 1:4-1, page 35, §1:4.7.3 | Refused by the editor with codes; a GSN check in a file |
| CA8 | **Making one** | New Contract Module… in the Case Explorer: a name, and two or more modules with an interface each (refused naming a module that has none); then away elements added in its diagram as M3 adds them, from the participants' interfaces, and joined as Table 1:4-2 allows. Removed when empty, as W59 removes a module. A contract reference (M8) opens it | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | The same commands and dialogs as M2 and M3, so nothing new is learnt |
| CA9 | **The architecture view** | Derived, read-only, nothing stored: one for the whole case (its top-level modules and contracts) and one for each module that holds modules (MX21). Module symbols with their identifier (MX5) and description; contract symbols in the full form only | As listed | **The standard** for what it shows (§1:4.4, §1:4.5.1, footnote 5 of §2:9.5.1); **decided by the user on 5 December 2026 (accepted as a set)** for one form | "Views are derived and read-only" (AGENTS.md). A view should be "self-consistent" (§1:4.5.3), and the full form carries the description |
| CA10 | **Which relationships it draws** | ModuleSupportedBy from M1 to M2 when a node of M1 has a SupportedBy line to an away element of M1 that cites an element of M2 (directly or through M2's interface), to a node of M2 (MX12's direct relationships), or to a module reference naming M2 (M8); ModuleInContextOf the same for InContextOf; composite when both. Through a contract: from the module of its top away goal's cited goal to the contract, and from the contract to the modules its lower away goals cite. A module that holds modules is drawn with what its contained modules relate, at the level shown. An ACP's confidence argument in another module is not drawn | As listed | **The standard** for the meaning (§1:4.5.2, §1:4.5.4, Table 1:4-4); **decided by the user on 5 December 2026 (accepted as a set)** for how it is read from SACM | Table 1:4-4 defines only support and context between modules; an ACP is neither |
| CA11 | **Interface connectors** | A connector on a module's boundary, labelled with the interface's identifier, where a relationship goes through an interface citation (MX9); none where it does not | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | Optional in GSN (Table 1:4-3, §1:4.5.5); the file says which interface was used, so drawing it costs nothing and shows it |
| CA12 | **Circular support across modules** | An error in the problem list when support, followed through away elements to what they cite, returns to where it began, as AF-GSN-001 is for a cycle in one package. Two modules that support each other through separate branches are no problem | As listed | **The standard** for the rule (§1:4.5.2, §2:9.4.2 step 1); **decided by the user on 5 December 2026 (accepted as a set)** for the check | The modular plan's M5 checks cover citations that exist and lines from away elements, not cycles through them |
| CA13 | **Using the view** | A click on a module opens its argument view, or its architecture view when it holds modules; on a contract, its contract module. Nothing is edited in it. `af-layout` lays it out, one geometry for the canvas and an export | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | A module relationship is a summary (§1:4.5.1): it is made by making the element relationships it summarises |
| CA14 | **A contract as a table** | A derived table for a contract module, as Table 2:9-1: participants, goals matched (required by, addressed by), context held consistent, cross references | As listed, after the rest | **Decided by the user on 5 December 2026 (accepted as a set)** | §1:4.7.1 allows a contract "in textual form (e.g. as a table)"; §2:9.4.2's four checks read off it |
| CA15 | **What an agent sees** | `case_overview` lists modules, contracts and the module relationships of CA10; the new commands reach `propose`; each new code gets its meaning in `af_agent::meanings` | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | MF15 |

### Decided by the user

**Q-CA4. A contract module's own goals, strategies and justifications.**
Decided on 5 December 2026: **(a)**.
SACM 2.3 lets a binding hold only citations and relationships (§11.5 OCL,
libSACM D-IFACE-CITE). GSN lets a contract module have goals, strategies and
justifications of its own (Table 1:4-2, §1:4.7.2).

- (a) **Recommended.** Away elements and relationships only; the rest
  refused with a code, and recorded as gap row 18.
- (b) Its own argument in a companion package, tagged as the binding's.
- (c) No contract modules until SACM 2.4.

## The codes

Numbered when built, each with its English meaning in `af_agent::meanings`.

| Code | When |
|---|---|
| None new | An element of a binding that is neither a citation nor a relationship is drawn by its ordinary rule; libSACM's SACM-PKG-001 reports it (CA4, CA5) |
| Edit codes | A contract module's participant without an interface (CA8); an element cited from outside the participants' interfaces (CA6); an element of its own, a module or contract reference, or a decorator a contract module may not have (CA4, CA7); removing one that holds anything |
| A GSN check | A goal cited at the top of a contract that is supported in its own module (§1:4.3.2), error |
| A GSN check | Circular support through away elements (CA12), error |

## The goals

- [x] **K1.** Contract modules read and drawn (CA1, CA5 to CA7): R15
      replaced for bindings; a fixture `testdata/sacm/contract.sacm.xmi`
      with two modules, their interfaces and a binding; the gallery's.
      Built on 6 December 2026: R30 and R31 of the mapping record, R15,
      R28, V16 and AF-GSN-014 and 016 amended, AF-VIEW-022 narrowed, and
      AF-GSN-021 to 024, and AF-EDIT-079. An `ArgumentPackageBinding` is a contract module
      (R30): a diagram of its own, opened from its Case Explorer row
      ("Contract module") and from a contract reference naming it, by
      either tab, its identifier or Element Properties' Open contract
      module (M8's reference now opens: CA8). Its citations are away
      elements read through the participants' interfaces (R20), drawn with
      the interface as their module (MX9), the lines from them allowed
      (AF-GSN-014 leaves them out); an element of its own is drawn by the
      ordinary rules with libSACM's SACM-PKG-001 (CA4, CA5); in the whole
      case its elements are nodes like any package's. Its module
      identifier is its contract identifier (R28). An away goal there does
      not repeat the cited goal's contract mark (R31). AF-VIEW-022 is kept
      for a binding held in an `AssuranceCasePackageInterface` or
      `AssuranceCasePackageBinding`, which R15 still keeps out. What a
      contract module may not hold is a GSN check in a file (CA7): a module
      or contract reference (AF-GSN-021, an error under GSN3-MOD-008 or
      009), the contract mark (AF-GSN-022, error, 013), an element an
      interface publishes (AF-GSN-023, error, 012, §1:4.7.3); and an away
      element citing what no participant publishes (AF-GSN-024, a warning
      by its kind, 003 to 007, CA6), in place of AF-GSN-016. No repairs.
      The canvas, the gallery SVG, the SVG export (the diagram shown, and
      each contract module among every module's files) and the interactive
      page (X3) draw it through `af-layout`'s one geometry; with X4's
      modules, the page has it as a view of its own, as every module's SVG
      export has it as a file, and a contract reference's two tabs and its
      identifier open that view. `element` and
      `argument_tree` give `contract_module`, the contract module a node is
      in, and `case_overview`, `element` and `argument_tree` say what a
      contract module is. Fixtures `contract.sacm.xmi` (in the gallery) and
      `contract-checks.sacm.xmi`. In English and Japanese, Chromium,
      Firefox and WebKit. CA7's refusals by the editor are K2's, with the
      editing of a contract module; until then the editor changes nothing in
      one (AF-EDIT-079), so that nothing goes into a module around it, and a
      contract module shown stays shown across an edit and its undo.
      Proposed with K1, not decided: R30 and R31 as numbered; R31 itself;
      AF-VIEW-022 narrowed rather than retired; the four codes, their
      numbers and severities, and no repair for any; AF-GSN-024 as a check
      at all, and its accepting an element a participant interface
      publishes when cited directly, and one held by a participant that is
      an argument package; AF-GSN-023 not reporting an interface that
      implements a binding; a binding inside an argument package being a
      module of its own, the nearest module of what it holds; the SVG
      export's every-module scope including contract modules, its title
      still "Module"; the agent's field `contract_module`; the Case
      Explorer's "Contract module"; EV.1's evidence trace and a packet's
      `EVIDENCE_PATH` still not following a contract reference into its
      contract module, the plan being silent; AF-EDIT-079 and what it
      refuses; AF-GSN-014 leaving out only an away element whose nearest
      module is a contract module; a binding kept out by an argument
      package's interface as well.
- [x] **K2.** Contract modules made (CA2 to CA4, CA8), after M7 and M8:
      every refusal leaving the document as it was, a write read back
      strictly with no diagnostic; both languages, browser tests.
      Built on 6 December 2026: W71 to W74 of the mapping record,
      AF-EDIT-080 to 085, AF-EDIT-079 narrowed, and V16 and V27 amended.
      New Contract Module… in the Case Explorer asks a name and lists every
      argument package, one with no interface (AF-EDIT-083) or several
      (AF-EDIT-071) unavailable with its reason; Create makes an
      `ArgumentPackageBinding` between the interfaces of the two or more
      modules chosen (AF-EDIT-084), held in the nearest package that holds
      them all, or at the top of the file (W71, CA3), and shows it. Its
      canvas adds its top away goal; under an away goal, an away goal by
      support and an away context, assumption or justification as context
      (Table 1:4-2), each from what a participant's interface publishes
      (AF-EDIT-085), through the same add menu and dialog as M3 (W72). An
      element of its own, a counter goal, counter evidence or an ACP is
      refused (AF-EDIT-080, CA4); a module or contract reference
      (AF-EDIT-081) and the public and contract marks (AF-EDIT-082) too, a
      mark a file left there being cleared (CA7, W74). It is renamed, and
      removed when empty and named by no contract reference, from its row
      (W73). AF-EDIT-079 is kept for what K2 does not edit there: a move, a
      connection (but, since #1629, an away element's first parent), a repair, a renumbering, a Strategy folded, an ACP linked,
      and the undeveloped, uninstantiated and multiplicity marks. The
      session command `addContractModule` reaches `propose`; each code has
      its meaning in `af_agent::meanings`. **The evidence trace follows a
      contract reference** (decided by the user on 6 December 2026, with
      K2): EV.1 (V16) and a packet's `EVIDENCE_PATH` (V27) go on into the
      contract module a contract reference names, from its top goals, the
      away goals that no node of it supports, through the away goals that
      support them to the goals those cite, each node walked once, as M8
      made them follow a module reference; this replaces K1's "not
      followed". In English and Japanese, Chromium, Firefox and WebKit.
      Proposed with K2, not decided: the codes 080 to 085, their numbers
      and wording; an away element there citing the participant
      interface's citation rather than the element (R20 reads it either
      way); a participant named as its module, taking part through the one
      interface that implements it, several being AF-EDIT-071; CA3's holder
      as the nearest `ArgumentPackage` or `AssuranceCasePackage` holding
      every participant, else the top of the file; module and contract
      module names unique across both, so W57 and W58 now refuse a
      contract module's name too; the top away goal added with the
      contract module as its parent (`addAway`); only an away goal on its
      canvas, and an away solution or an away goal as context refused
      under an away goal (AF-EDIT-066); nothing added under an element of
      its own (AF-EDIT-080); an ACP added refused with 080 while an ACP
      linked, a move and a connection keep 079; the public and contract
      marks cleared there; a contract module renamed; a citation chain,
      and a contract reference to the contract module, followed when
      refusing what stands above (AF-EDIT-018), so no circle through a
      contract; a packet's evidence path going on from an away goal of a
      contract module both to the goal it cites and to what supports it
      there, as EV.1 counts it; a participant that is an `ArgumentPackage`
      itself not listed for citing in the dialog; a proposal that removes a
      contract module still worded as removing a module. A module that
      cannot take part, and Create while it cannot make one, are unavailable
      and say why on hover, focus and click (UT4 of the UI text plan). Left: adding a
      contract reference from the editor; a move and a connection in a
      contract module.
- [x] **K3.** The architecture view (CA9 to CA11, CA13), after M10:
      from the Case Explorer, for the whole case and for a module that holds
      modules; `af_layout::check` on the gallery's.
      What M10 (6 December 2026) leaves to it: a module of modules with no
      argument opens no view (`Package.opens` false; chosen, its row says it
      holds modules and no argument in the status), a module reference
      naming one does not open, and the SVG export and the interactive page
      have no view of one; K3 gives each its architecture view, and a mixed
      package (R32) both. `nested-modules.sacm.xmi` is a fixture for it.
      Built on 6 December 2026: `af_gsn::architecture` derives the view
      (CA9, CA10, CA11) from the document's GSN view, nothing stored;
      `Engine::layout_architecture` lays it out in rows, one line per pair
      of symbols with Table 1:4-4's heads at either end, and the interface
      connectors on the symbols' edges, which `af_layout::check` checks
      (`connectors_misplaced`); the gallery draws three. `Core::show_architecture`
      shows it: the case's row in the Case Explorer gives the whole case's,
      a module of modules' row with no argument its own (as `show_package`
      and a module reference naming it now do), and every such row's menu
      Architecture View, which a mixed package needs. A click on a symbol
      opens its module, or a module of modules' architecture view; no menu,
      removal or drag on its canvas, and no add choice. The SVG export
      draws the view shown, every module's export adds
      `<module>-architecture.svg` for each module of modules, and the
      interactive page carries those views, its symbols opening them.
      `architecture.sacm.xmi` is the fixture. In English and Japanese,
      Chromium, Firefox and WebKit. Proposed with K3, not decided: one
      line per pair of symbols, with a connector at each end a relationship
      of it goes through, one connector naming every interface the end
      goes through, so the line meets it; a connector drawn only for an
      interface that implements the symbol at that end, so an interface of
      a held module is not drawn on its holder; in a module of modules'
      view, a relationship with a module outside it not drawn; the whole
      case's view the modules held in no module, from the case's row; a
      contract reference read as support to the contract module; rows from
      the top, every line downward and a line closing a circle drawn
      reversed; a composite drawn as two open heads one behind the other;
      connector labels inside the symbol, under its edge; no glossary
      underlines in it; Architecture View as the menu item's words; the
      architecture SVG named `<module>-architecture.svg`, and the whole
      case's only when it is the view shown; an architecture view never
      split.
- [x] **K4.** Circular support across modules (CA12), and the contract
      check, in the problem list.
      Built on 6 December 2026: AF-GSN-025 and 026 of the mapping record
      ("Support between modules"), errors under GSN3-MOD-014. K1 and K2 had
      built what a contract module may not hold (AF-GSN-021 to 024) and the
      mark's check (AF-GSN-020, M9); the codes table's contract check, a
      goal cited at the top of a contract that is supported in its own
      module, was not built, and is AF-GSN-026. Support is followed in its
      direction, each node once, through `SupportedBy` lines, an away
      element to what it cites (through interface citations, MX9), a module
      or contract reference to the goals it stands for (`referenced_goals`,
      as K2's evidence trace) and a contract: its top away goal reached from
      the goal it cites (§2:9.4.3, as CA10 reads it), its lower away goals
      supported by theirs. A set of nodes that support each other is
      AF-GSN-025 when a citation or a reference joins two of them; one of
      lines alone stays AF-GSN-001, and a module reference AF-GSN-019
      reports is not followed, so neither circle is said twice. Two modules
      that support each other through separate branches are no problem. The
      problem names the goals and Strategies on the circle as the whole
      case shows them (`[Vehicle]G1`, MX22). AF-GSN-026 is the goal, then
      the top away goal, with the contract module's identifier; a contract
      reference under the goal naming that contract is not counted
      (`contract.sacm.xmi` holds its goal so), a top away goal with nothing
      under it in the contract is not counted (it may be a lower one not yet
      joined), and a goal with the mark is left to AF-GSN-020. An agent's
      `problems` gives both with their meanings. `cross-module-checks.sacm.xmi`
      is the fixture. In English and Japanese, Chromium, Firefox and WebKit.
      Proposed with K4, not decided: the two codes, their numbers,
      severities and requirement; a contract's top away goal reached from the
      goal it cites, and its other away goals supported by theirs; a module
      reference AF-GSN-019 reports not followed; a set holding a circle of
      lines and a circle through another module reported by both codes;
      AF-GSN-025 naming the nodes that are neither away elements nor
      references, every node when none is left; AF-GSN-026 not counting a
      contract reference naming that contract, nor a top away goal with
      nothing under it, leaving a marked goal to AF-GSN-020, its elements
      the goal and the top away goal, and its argument `contract`; no repair
      for either; the wording of both. EV.1 and a packet's `EVIDENCE_PATH`
      are unchanged: they count a contract's top away goal as supported by
      the goal it cites (K2), the other way round from this walk, so the
      check builds its own successor list from the same pieces
      (`referenced_goals`, the citations) and `wellformed`'s Tarjan walk.
- [x] **K5.** The contract table (CA14) and what an agent sees (CA15).
      Built on 7 December 2026: "The contract table" of the mapping record.
      `af_gsn::contract_table` derives a contract module's table from the
      document and its GSN view, nothing stored, in Table 2:9-1's four
      parts: the participant modules (each `participantPackage`, the
      interface and the module it implements); the goals matched (§2:9.4.2
      step 1), each away goal with the nearest away goals under it in
      support, followed through what is no away goal, one row a pair, and an
      away goal no away goal addresses with none a row of its own, not
      addressed, unless the contract gives it evidence; the context
      and solutions held consistent (step 2), the contract's away context,
      assumptions and justifications, then its away solutions, each with the
      goals it is for; and the away element references between the
      participant modules (step 3), resolved when a participant interface
      publishes the element, as AF-GSN-024 counts it.
      `Core::contract_table` gives it to both shells. A contract module
      shown has **Diagram | Table** beside the zoom controls, with a (?);
      Table shows the four parts in DATUM's tables in place of the canvas,
      the goals not addressed and the references not published counted in
      their parts' titles ("1 goal not addressed"), and a row, by Enter or a
      double click, opens its element in its diagram. In English and
      Japanese, Chromium, Firefox and WebKit. **CA15**: K1 had put what a
      contract module is in `case_overview`'s description and
      `contract_module` in `element` and `argument_tree`; K2 had brought
      `addContractModule` (with `renameModule`, `removeModule` and `addAway`)
      to `propose`; K1 to K4 had given each new code its meaning in
      `af_agent::meanings`, which K5 adds none to. K5 adds to
      `case_overview` `architecture`, every architecture view of K3 (the
      whole case's, then each module of modules'): its modules, contract
      modules and module relationships (`supportedBy`, `inContextOf` or
      `composite` each way, and the interfaces they go through), absent for
      a case of one module and no contract; and `contracts`, every contract
      module's table, its elements named by the away elements `element`
      reads. `contract-table.sacm.xmi` is the fixture. Chosen with K5, and
      decided by the user on 7 December 2026 (accepted as proposed): the
      table in place of the diagram, chosen beside the zoom
      controls, and the diagram again when another package is shown; a match
      followed through what is no away goal, and a lower away goal with
      nothing under it not a goal requiring support; only what the contract
      cites held consistent, not the context a matched goal inherits in its
      own module, solutions after context; an away goal the contract gives
      evidence alone not listed as not addressed; the references between
      participants only; "resolved" as AF-GSN-024 counts it; the counts in
      the parts' titles; the agent's table in `case_overview` rather than
      `element`, and the architecture views there; the SVG export and the
      interactive page not carrying the table yet, which a later step could
      add to the interactive page as a contract module's second view.
