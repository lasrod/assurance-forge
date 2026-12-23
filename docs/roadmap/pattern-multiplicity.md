# Patterns: multiplicity, optionality and choice

**Authority: plan, decided.** This page says how Assurance Forge
carries GSN's structural abstraction (multiplicity, optionality and choice)
in a SACM 2.3 file, what the diagram draws, and what another tool reads.
Each decision below gives the options, the recommended answer and the
reasons; the user decided all of them as recommended on 3 December 2026
("go with the recommendations for the pattern plan"). G1, the uninstantiated mark, G2, reading and drawing multiplicity and optionality, G3, setting them, and G4, the checks and what an agent sees, are built; the rest is not yet. Building G2 found that PT5's label tag cannot be on the constraint itself (below); the user accepted the tag on the element on 4 December 2026 ("accept G2"). The same day the user separated pattern editing from case editing: the commands of PT9 are offered only in a pattern file, and a case offers only their removal, as the [pattern templates plan](pattern-templates.md#pattern-editing-apart-from-case-editing) decides (TP19 to TP21, built with its T1).
The mapping record gets each row with the goal that builds it, and what this
page decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
when the goals are done.

Tracked in issue #670. The
[Phase 0 plan](rust-rebuild-phase-0.md) puts pattern decorators and choice
after milestone 5; this page plans them, and builds nothing.

## The need

Found while building a security assurance case for Assurance Forge itself.
One of its goals is "Every command the desktop shell offers its interface
checks its arguments and acts only on the case the user opened", and the
desktop shell has 99 `#[tauri::command]` functions (`crates/af-desktop/src`,
counted on main at 4b605d2). The argument should be developed one command at
a time. Today the editor can say this in two ways, and neither shows a
reviewer the structure:

- one goal standing for all 99 commands, which hides that each needs its own
  support;
- 99 goals written out by hand, which hides that they are one argument
  repeated.

GSN's Pattern Extension says it with **multiplicity**: a solid ball on the
line below a strategy, labelled with how many, over one uninstantiated goal.

```text
G1  Every command the desktop shell offers its interface checks its
    arguments and acts only on the case the user opened
 |
S1  Argument over each command of the desktop shell     C1  The 99 commands
 |
 ●  one per command (99)
 |
G2  {command} checks its arguments and acts only on the open case   [uninstantiated]
```

**Optionality** (a hollow ball: the line and what is below it may or may not
be instantiated) and **choice** (a solid diamond: m of n alternatives) are
its siblings.

## What the standards say

Read on 3 December 2026 from GSN Community Standard v3 (May 2021), the GSN
Metamodel Specification v2.2 (July 2021), SACM 2.3 (`formal/23-05-08`) and
the SACM 2.4 beta 1 (`ptc/26-06-34` and its metamodel `ptc/26-05-28`, June
2026).

**GSN v3, Part 1, §1:3.**

- **Patterns, not arguments.** "In order to represent patterns of argument
  rather than merely argument instances, GSN has been extended to support
  structural and element abstraction" (§1:3.1.1). Pattern elements used to
  build an argument must be "all removed, or instantiated, in the final,
  delivered, version of the argument", except as a template argument with
  instantiation data (§1:3.1.3, §1:3.5).
- **Multiplicity and optionality** are "decorators on all existing GSN
  relation types", describing "how many instances of one element-type relate
  to another element" (§1:3.2.2), so on `InContextOf` as well as
  `SupportedBy`. Table 1:3-1 (page 27): a **solid ball** is "multiple
  instantiations"; "the optional label next to the ball indicates the
  cardinality of the relationship. It can be expressed as an instantiable
  parameter relevant to the argument. If no label is included then the
  cardinality can be any value from one upwards", and from zero it is
  declared, "e.g. 0..x". A **hollow ball** is "'optional' instantiation":
  "the relationship and the argument below may or may not be instantiated".
  It takes no label.
- **Choice**: "a solid diamond is the symbol for Choice. The optional label
  next to the diamond indicates the cardinality of the relationship … If no
  label is included then the cardinality can be any value from one to the
  number of supporting elements" (Table 1:3-1). Figure 1:3-1 labels one
  "1 of 3".
- **Uninstantiated** (Table 1:3-2, page 28): a decorator "applied to any GSN
  element type … at the bottom centre of the element"; "the token to be
  instantiated is contained within curly brackets". It can be overlaid with
  the undeveloped decorator.
- **Pattern definition** (§1:3.4) and **template arguments** (§1:3.5, Table
  1:3-3: an instantiation data reference, "not considered a GSN element",
  attached to the template's top element by a dotted line).

**GSN v3, Part 2, §2:8.** "The optionality and multiplicity annotations
attached to the SupportedBy relationship, and the choice symbol" (§2:8.1.5).
Multiplicity combines with choice: on the line before the diamond it ranges
over all the alternatives, on one alternative's line, "just prior to the
sink", over that one only (§2:8.1.6). A template with a table of
instantiation data "can avoid producing multiple pages of GSN structure where
the argument structure is highly repetitive" (§1:3.5.1, §2:8.2.1), and
"where optionality is included the instantiation data needs to explicitly
declare where the option is not instantiated" (§2:8.2.6).

**GSN Metamodel v2.2.** Figure 2 gives `SupportedBy` and `InContextOf` each
`+isMany: boolean` and `+isOptional: boolean`, and gives `uninstantiated` to
Goal, Strategy, Solution, Context, Assumption and Justification. Nothing holds
the ball's **label**: the booleans say whether, not how many. `Choice` is an
`ArgumentAsset` with no attributes, "modelled … to enable its connection to
multiple SupportedBy relationships" (§2.1), and the Base OCL disables
`taggedValue` and `implementationConstraint` in a GSN model (§2.2.1). The
metamodel models GSN v2.

**SACM 2.3.** No feature carries multiplicity, optionality or choice
([mapping record](../standards/sacm-gsn-mapping.md), the attribute table and
Choice [N]). What it has for patterns:

- `isAbstract` on every `SACMElement` (§8.2), "to indicate whether an element
  is part of a pattern or template". The mapping record already maps GSN
  `uninstantiated` to it, and the view reads it (R13), drawing it on a
  node since G1 and on no line (AF-VIEW-005). SACM's own notation draws an abstract relationship dashed
  (Annex C, Figure C20); GSN draws no such line.
- `abstractForm` (§8.2): a concrete element names the abstract element it
  conforms to, "and should satisfy" that element's implementation
  constraints. This is SACM's link from an instance to its pattern element.
- `ImplementationConstraint` (§8.8): "details of any implementation
  constraints that must be satisfied whenever a referencing ModelElement is
  to be converted from isAbstract = true to isAbstract = false. For example
  in the context of a SACM pattern fragment, an element will need to satisfy
  the implementation rules of the pattern." Only on an abstract element
  (§8.6 OCL; libSACM's SACM-ABS-001).
- `TaggedValue` (§8.12), on any `ModelElement`: legal, and readable by any
  tool only as a key and a text.

**Structure in SACM.** Below a Strategy, a GSN line is not a relationship of
its own: one `AssertedInference` holds all of a Strategy's premises as its
sources (E1, W3), where the GSN metamodel has one `SupportedBy` per line. A
feature of the relationship cannot say which of several premises is
repeated.

**SACM 2.4 beta 1.** §15.1 `Join` is "a 'logical' connector of multiple
sources of relationships"; "for Patterns, the Join specifies a set of choices
one can make when reifying this pattern". `lowerBound` and `upperBound` are
"the least" and "the greatest number of sources that can be chosen for this
Join (Join used for a pattern)"; an `upperBound` alone is "a single number".
`Join` extends `Claim` and `ArtifactReference`. Three things follow:

- **It is GSN's choice, not multiplicity.** Its bounds count sources chosen
  from several. A goal repeated once per command is one source instantiated
  many times; no bound of a Join says that. Optionality could be read as a
  Join of one source with bounds 0..1, but the draft does not say so.
- **It is not normative.** Clause 15 is headed "Advanced SACM Capabilities
  with Examples (informative)", and the beta 1 metamodel places `Join` in the
  package `SACM2.4::Metamodel::NonNormative`.
- **It can sit where a Strategy does.** "Join (in the profile), can be used
  in a structure like a Strategy (from GSN) … The Join (by either name or
  value tagged value) is the statement of the ArgumentReasoning, and required
  tagged values joinType=combine" (§15.1.3, Figure 15.1.2.3).

2.4 also renames the pattern mechanisms above: `isAbstract` to
`isSACMAbstract`, `ImplementationConstraint` to `SACMConstraint`,
`TaggedValue` to `NamedValue` (beta 1 metamodel). None of them is removed.

**Other tools.** No public description was found of how ASCE, AdvoCATE or
Astah write multiplicity into SACM. The C++ application drew the
uninstantiated decorator (AF-PAT-001, 002) and had no carrier for
multiplicity, optionality or choice cardinality (AF-PAT-003, 004, 008 of the
[capability matrix](../reference/cpp-capability-matrix.md)). The Rust reader
reads SACM 2.3 files only: a GSN Metamodel file's `isMany` and `isOptional`
reach no case until a GSN-namespace reader exists, which is not planned here.

### What this means for issue #670

Multiplicity draws the structure the need asks for, but by §1:3.1.3 a case
with a ball in it is a **pattern**, not a delivered argument. To deliver it,
the 99 goals are instantiated, or the case is presented as a **template
argument with instantiation data** (§1:3.5): the table of 99 commands. GSN
names the template for exactly this need, "highly repetitive" structure. A
template and its instantiation data reference have no class in the GSN
Metamodel or in SACM (a new row, 17, of the gap report), and are out of
scope here (PT13). The plan stops at drawing, writing and reading the
pattern faithfully, so that the template step has something to build on.

## Options for multiplicity and optionality

Four ways to carry them, against the round trip, strict mode and the
problem list. "The lower element" is the element at the line's lower end:
the premise of a `SupportedBy` line, the context of an `InContextOf` line.

| | Option | Another SACM tool reads | Strict mode | Problem list |
|---|---|---|---|---|
| A | **A recorded `TaggedValue` only**, on the relationship or the lower element: key `assuranceForge.gsn.multiplicity`, value `many` or `optional`, the label in a second key | A key and a text, if it shows tagged values. If not, an ordinary goal supporting G1: one goal standing for all 99 commands, the reading the issue rejects, given silently | Legal SACM 2.3 (§8.12), written and read strictly | A tag value it does not know is a code |
| B | **SACM's pattern mechanisms, and a recorded tag only for what SACM lacks**: the lower element abstract (`isAbstract`, which GSN's uninstantiated already is); the label as an `ImplementationConstraint` of that element (§8.8: what its instances must satisfy); a `TaggedValue` `assuranceForge.gsn.multiplicity` = `many` or `optional` saying which ball | An abstract Claim, "part of a pattern or template" (§8.2), drawn dashed by SACM's own notation, with its implementation constraint in words: "one per command (99)". A tool that ignores tagged values still reads a pattern element and its rule. The tag is not only how to draw it: without it, an `optional` element and a `many` with no label read alike, an abstract element with no constraint, so such a tool cannot tell 0..1 from 1..* | Legal SACM 2.3. libSACM's validation refuses a constraint on a concrete element (SACM-ABS-001), which the editor keeps true by construction (PT6) | The same codes as A, and SACM-ABS-001 from libSACM |
| C | **The SACM 2.4 `Join`** with `lowerBound` and `upperBound` | Nothing: a `Join` is not a SACM 2.3 class, so a 2.3 file cannot hold one (libSACM keeps it as preserved content, SACM-XMI-003, an Error in strict mode) | Refused by a strict write | — |
| D | **B now, 2.4 later**: write B in SACM 2.3, and move it to whatever 2.4 or a revised GSN metamodel defines, through the renames above | As B | As B | As B |

Option C does not carry multiplicity in any version: a `Join` counts sources
chosen from several (above). Aligning with the 2.4 draft therefore applies to
**choice** (PT10), and to the names 2.4 gives the pattern mechanisms B uses.

**Recommended: D**, which is B until a standard carrier exists. B uses the
standard's own pattern mechanisms for what they say, so the meaning survives
in any SACM tool, and keeps the one private fact, which ball, and so whether the element is
optional or repeated, in a tagged value whose key the mapping record names. A GSN Metamodel export,
were one built, would write `isMany` or `isOptional` and drop the label, as
the metamodel has nowhere to keep it.

## Decisions

Decided by the user on 3 December 2026, each as its row recommends.

| | Question | Options | Recommended, and decided | Why |
|---|---|---|---|---|
| PT1 | **What this step covers** | (a) multiplicity and optionality, with the uninstantiated mark they rest on; (b) the same and choice; (c) all of the Pattern Extension, pattern definitions and templates included | (a) first, choice as a later goal of the same plan (G5) | The need is multiplicity. Choice needs its own carrier (PT10); definitions and templates need a model neither metamodel has (gap rows 13 and 17) |
| PT2 | **Where the ball is stored** | (a) on the lower element; (b) on the relationship, naming the premise by its id in the tag's text; (c) each decorated line made its own `AssertedInference`, with the same target and reasoning | (a) | Below a Strategy one inference holds every premise (E1, W3), so the relationship cannot say which line is repeated without (b)'s ids in text or (c)'s split, which draws two lines into the Strategy (E1: one Strategy named by several inferences gets each inference's edges). SACM attaches a pattern element's instantiation rules to the element itself (§8.2, §8.8). GSN puts it on the relationship (v2.2 Figure 2); on import from a GSN file, a `SupportedBy`'s `isMany` would be written on its lower element |
| PT3 | **The carrier** | A, B, C or D above | D | Above |
| PT4 | **The key and its values** | (a) one key `assuranceForge.gsn.multiplicity`, values `many` and `optional`; (b) two keys named as GSN Metamodel v2.2 names the booleans, `isMany` and `isOptional`, each `true` | (a), with the mapping record saying `many` is v2.2's `isMany` and `optional` its `isOptional` | One ball is drawn, and one key cannot say two contradictory things. The `assuranceForge.gsn.*` keys are the project's (identifier, placeholder, acp, role); bare v2.2 names could meet another tool's keys |
| PT5 | **Where the label is** | (a) an `ImplementationConstraint` of the lower element, its text drawn beside the solid ball; (b) a second tagged value; (c) none: the ball alone | (a); the constraint that is the label is the one carrying the tagged value `assuranceForge.gsn.multiplicity.label`, written on the constraint itself. *Found in G2: SACM 2.3 gives a constraint no tagged values (§8.6), so the tag is written on the element and names the constraint by its id (mapping record, R18); accepted by the user on 4 December 2026.* The element's other constraints are its own rules: kept, never drawn as the label, never changed by setting it | §8.8 is what a cardinality is: what must hold when the element is instantiated. Another tool reads it as SACM. The label is drawn only where the tag says there is a ball, never guessed from a constraint another tool wrote. A hollow ball takes no label (Table 1:3-1), so an `optional` with a constraint is a warning (PT12) |
| PT6 | **A ball on a line to an element that is not uninstantiated** | (a) setting the ball marks the lower element uninstantiated in the same undo step, the decorator appearing with the ball; (b) refused with a code until the user marks it | (a) | Under B the constraint requires `isAbstract` (§8.6). The element below a ball is a class of instances, which is what the uninstantiated mark says. Nothing is hidden: both decorators appear. Clearing the ball leaves the mark, which the user clears separately |
| PT7 | **An element under several parents** | (a) a ball is refused on an element with several parents, and a second parent refused for an element with a ball; (b) the ball is drawn on every line into it | (a) | Under PT2 (a) the ball belongs to the element, and GSN means it on one line. Second parents are allowed (§1:2.2.2, W47), so both ways in need a refusal, each with a code |
| PT8 | **What the diagram draws** | GSN's notation: a solid ball or a hollow ball on the line just above the lower element's arrowhead, the label beside the solid ball; the uninstantiated decorator, a hollow triangle at the bottom centre (Table 1:3-2), and its overlay with the undeveloped decorator; later, the choice diamond with its "m of n" | As listed, in `af-layout`'s one geometry for the canvas and the SVG export. AF-VIEW-005 is retired for nodes once the triangle is drawn, and stays for abstract relationships, which are not drawn | Users work in GSN, so SACM's dashed abstract line (Annex C) is not drawn. §2:8.1.6 places the ball "just prior to the sink". One geometry, not a second renderer |
| PT9 | **How the user edits it** | The line's menu: Multiplicity, with None, Many and Optional; the label in Element Properties of the lower element, one line of text; the node's menu: Uninstantiated, as the undeveloped mark is set (W26). Clearing the uninstantiated mark while a ball or a constraint needs it is refused, naming the line. Amended on 4 December 2026 by TP19 and TP20 of the templates plan: offered in a pattern file only, and in a case only to remove. Amended on 23 December 2026 (#1579): the label is edited with the line selected too, the same text of the lower element | As listed, one undo step each, in English and Japanese | The ACP's line menu (W33) and the undeveloped mark (W26) are where a user already looks. A refusal keeps a constraint from being left on a concrete element (SACM-ABS-001) |
| PT10 | **Choice**, when it is built | (a) kept as now: preserved, drawn neutral (R1, AF-VIEW-001); (b) an `ArgumentReasoning` as the inference's `reasoning`, as a Strategy is, with `assuranceForge.gsn.role` = `Choice` and tagged values named as 2.4's `Join` names its attributes, `lowerBound` and `upperBound`, the label "m of n" as its statement; (c) a `Claim` between the goal and its alternatives, with two inferences, as 2.4's `Join` extends `Claim` | (b) | 2.4 itself writes a Join "like a Strategy", as an `ArgumentReasoning` whose statement is the Join and whose attributes are tagged values (§15.1.3); moving to 2.4 is then a change of class with the same names. (c) puts an empty Claim in other tools' reading of the argument. "1 of 3" is `upperBound` = 1 (an upper bound alone is "a single number", §15.1.1); a label that is a parameter stays text, with no bound. The 2.4 `Join` is non-normative, so this is alignment, not conformance |
| PT11 | **Reading other tools' files** | Draw only what is recorded: an abstract element gets the uninstantiated decorator; an `ImplementationConstraint` without the tag draws no ball; a tag on an element no line reaches, or with a value it does not know, is a view code; so is a tag on an element several `SupportedBy` or `InContextOf` lines reach, where it cannot say which line is decorated: no ball is drawn and what the file records is kept | As listed | Never guess a mapping. A constraint another tool wrote may say anything about instantiation, and a ball drawn from it would add a claim the file does not make |
| PT12 | **The problem list** | Three checks: pattern notation in the argument (uninstantiated elements, balls, choices) as information, citing §1:3.1.3; a ball on a line to an element that is not uninstantiated, from another tool's file, as a warning; a label on a hollow ball as a warning. libSACM's SACM-ABS-001 as it is | As listed | §1:3.1.3 makes a pattern element in a delivered argument a finding, not an error: the case may still be a pattern. The other two are files this editor would not write |
| PT13 | **Instantiation** | (a) out of scope: no command makes the 99 goals, and templates with instantiation data (§1:3.5) wait for a plan of their own; (b) a command that instantiates a ball from a list, each instance concrete with `abstractForm` naming the pattern element (§8.2) | (a), and (b) named as the way a later step would do it | Instantiation needs the instantiation data, which has no carrier (gap row 17), and a decision on identifiers: §1:3.5.4 asks uninstantiated identifiers to be unique only within the template, against W10's numbering |
| PT14 | **What an agent sees over MCP** | Each line in `element` gets `multiplicity`, absent or `{kind: "many" or "optional", label}`; a node gets `uninstantiated: true`; the outline marks both; the new commands (set or clear a ball, set the label, the uninstantiated mark) reach `propose` with the editor's commands, and every new code gets its English meaning in `af_agent::meanings` | As listed | MCP sends what the diagram shows, as data (MF15): an agent asked to build the 99-command argument proposes the pattern, not 99 goals or one. `propose` takes the commands of `af_session::Command` already |

## The codes

Numbered when built, each with its English meaning in `af_agent::meanings`
(MF15).

| Code | When |
|---|---|
| A view code | A multiplicity tag with a value other than `many` or `optional`, or on an element no `SupportedBy` or `InContextOf` line reaches (PT11) |
| A view code | A multiplicity tag on an element several `SupportedBy` or `InContextOf` lines reach: which line it decorates cannot be told, so no ball is drawn and the content is kept (PT11; the editor never writes this, PT7) |
| Edit codes | A ball on an element under several parents, or a second parent for one with a ball (PT7); the uninstantiated mark cleared while a ball or a constraint needs it (PT9); a ball on a line that is not `SupportedBy` or `InContextOf`, or on a challenge, a neutral or a cited line |
| AF-GSN-011 | Pattern notation in the argument (§1:3.1.3), information (PT12): once per node that is uninstantiated or below a ball |
| AF-GSN-012 | A ball on a line to an element that is not uninstantiated, warning (PT12) |
| AF-GSN-013 | A label on a hollow ball, warning (PT5, PT12): a label tag naming one of the element's own constraints |

AF-VIEW-005 (abstract content not drawn) is retired for nodes when G1 draws
the uninstantiated decorator. It stays for abstract relationships, which
this plan does not draw (PT8).

## What another tool reads, as decided

The 99-command example, written as PT2 to PT6 recommend:

| | Reads |
|---|---|
| A SACM 2.3 tool that shows tagged values and constraints | G1, supported through the reasoning S1 by an abstract Claim "{command} checks its arguments …", with the implementation constraint "one per command (99)" and the tag `assuranceForge.gsn.multiplicity` = `many` |
| One that ignores tagged values | The same, without the tag: a pattern element and its rule. An `optional` element, or a `many` with no label, reads only as a pattern element: whether it is 0..1 or 1..* is in the tag |
| One that ignores `isAbstract` and constraints too | An ordinary goal supporting G1. No encoding in SACM 2.3 avoids this: it is what the standard's pattern features exist for |
| A tool that reads only GSN Metamodel files | Nothing of this file, under any option: Assurance Forge writes SACM types (mapping record, "Recording the original GSN type") |
| Assurance Forge, from a file another tool wrote | The uninstantiated decorator where `isAbstract` is set; a ball only where the tag is (PT11) |

## The pieces

| Piece | Where |
|---|---|
| Reading the tag, the constraint and `isAbstract` into the view; the view codes; the GSN checks | `af-gsn` (`view`, `wellformed`) |
| The ball, its label, the triangle and its overlay, later the diamond, in one geometry | `af-layout` |
| The commands: the ball, its label, the uninstantiated mark, and their refusals | `af-gsn` (`commands`), `af-session` |
| The contract, the agent's view and the meanings | `af-api`, `af-agent` |
| The line's menu, Element Properties, the node's menu, both languages | `ui/` |
| The rows of the mapping record (attribute table, R13, new R, E and W rules) and the gallery's fixture | `docs/standards/sacm-gsn-mapping.md`, `testdata/sacm`, `crates/af-layout/examples/gallery.rs` |

## The goals

As decided:

- [x] **G1.** The uninstantiated mark: drawn, with its overlay on the
      undeveloped decorator, and set and cleared from the node's menu
      (AF-PAT-001, 002, 009 of the C++ matrix). AF-VIEW-005 retired for
      nodes; it stays for abstract relationships. Built on 3 December 2026
      as R13 and W54 of the mapping record, with codes AF-EDIT-050 to 052
      for a mark an implementation constraint or an abstract form needs.
- [x] **G2.** Reading and drawing multiplicity and optionality (PT2 to PT5,
      PT8, PT11), with the gallery's `pattern` fixture: the 99-command
      example. Built on 3 December 2026 as R18 and E13 of the mapping
      record, with codes AF-VIEW-016 to 018; an agent's `element` and
      `argument_tree` carry each ball (MF15). The label tag is on the
      element and names the constraint by its id: SACM 2.3 gives an
      `ImplementationConstraint`, a `UtilityElement`, no tagged values
      (§8.6), and libSACM refuses one there in a strict write
      (SACM-XMI-003). For the user to confirm.
- [x] **G3.** Setting them from the line's menu and the label in Element
      Properties (PT6, PT7, PT9), one undo step each, browser tests in
      Chromium, Firefox and WebKit, desktop and web. Built on 4 December
      2026 as W55 and W56 of the mapping record, with codes AF-EDIT-053 to
      057. Changing a solid ball to a hollow one, or to none, removes its
      label in the same step, as the label is the solid ball's (Table
      1:3-1); the status says so and undo restores it. A label set on an
      element with a ball and no mark marks it, as a ball set does (PT6).
      A ball a file puts on a node under several parents (AF-VIEW-017) can
      be removed with None; a tag no line reaches does not hold the mark.
      Left for G4: a line removed or a node moved to the top level leaves
      the tag on an element no line reaches (AF-VIEW-016); G4 makes the
      ball go with its line.
- [x] **G4.** The GSN checks (PT12) and what an agent sees (PT14). Built
      on 4 December 2026 as AF-GSN-011 (pattern notation, information,
      GSN3-PAT-014), AF-GSN-012 (a ball on a node that is not
      uninstantiated, a warning repaired by marking it, W54) and
      AF-GSN-013 (a label on a hollow ball, a warning repaired by setting
      the hollow ball again, W55), each with its meaning for an agent. A
      line removed (W37) or its node moved to the top level (W21) takes the
      ball drawn on it, with its label, in the same step, the status saying
      so and undo restoring it; the node keeps its mark. A tag the view
      does not draw (AF-VIEW-016, 017) is the file's and stays. Element
      Properties of a selected line shows its ball and label. An agent's
      `element` and `argument_tree` carried both since G2, and `propose`
      the commands since G3; G4 tests them over af-mcp. The review packet
      says neither: its fields are the SCCG catalogue's.

  Since T1 of the [pattern templates plan](pattern-templates.md) (5
  December 2026, W65), G1 and G3's commands add notation only in a pattern
  file; a case offers only their removal and refuses adding with
  AF-EDIT-069, and G4's repairs of AF-GSN-012 and 013 are the pattern
  file's: in a case they remove the ball and the label alone. AF-GSN-011 is
  not raised in a pattern file.
- [x] **G5.** Choice (PT10), with its own mapping rows, offered in a pattern
      file only (TP19 of the templates plan). Built on 9 December 2026 as
      R37, E14 and W83 to W85 of the mapping record, with codes AF-VIEW-024
      and 025 and AF-EDIT-110 to 114, and the gallery's `pattern-choice`
      fixture (GSN v3 Figure 1:3-1, and a Goal over two Goals with no
      choice). A choice is an `ArgumentReasoning`, the inference's
      `reasoning`, tagged `assuranceForge.gsn.role` = `Choice`; its label is
      its statement, and "m of n" writes `upperBound` = m, derived from the
      label so the two cannot disagree. The pattern editor adds one from a
      Goal's menu over its support lines to Goals (Add choice), gives its
      label in Element Properties with its bound read out, and removes it
      from its own menu (Remove choice), one undo step each; `propose`
      takes `addChoice`, `removeChoice` and `setText` of its statement. A
      case refuses adding one or labelling one (AF-EDIT-069) and offers
      only its removal and the label's. The diamond is solid, the label to
      its right, and the line into it has no arrowhead; `af_layout::check`
      measures the label against nodes and lines. AF-GSN-011 reports a
      choice in a case. A choice cannot be moved, connected, challenged,
      marked or named (AF-EDIT-114). Two combinations GSN allows were
      decided by the maintainer on 13 December 2026 ([below](#g5s-questions)):
      a ball on the line into a choice (G5-Q1) is the choice's, as W91
      says, built on 13 December 2026 (#1188), and `AF-EDIT-113` retired;
      a choice with a Strategy above or below it (G5-Q2) stays refused
      (`AF-EDIT-112`). Use pattern… asks a choice by its alternatives
      and builds those chosen since T9 of the templates plan (W86), for
      each instance of a ball on the line into it (W91); it refuses
      (`AF-EDIT-100`) a pattern holding a Strategy beside a choice.
      Since 23 December 2026 (#1576) Add choice is beside the elements a
      Goal adds, in every Goal of a pattern that has no choice below it, and
      says, while it is unavailable, that it needs two Goals or more below.
      Tested in `af-gsn`,
      `af-layout`, `af-session`, `af-api`, `af-mcp` and
      `ui/e2e/choice.spec.ts` (Chromium).
- [ ] **G6.** The security case's 99-command argument drawn as a pattern
      in the application, and checked in it: written in a pattern file
      (TP19), and used in the security case by Use pattern… (T4).

## Out of scope

| Left out | Why |
|---|---|
| Instantiating a pattern | PT13 |
| Template arguments and the instantiation data reference (§1:3.5) | No class in either metamodel (gap row 17); a plan of its own |
| Pattern definitions and catalogues (§1:3.4) | No class in either metamodel (gap row 13) |
| Reading GSN Metamodel files | The Rust reader reads SACM 2.3; a GSN-namespace reader is its own step, which would map `isMany` and `isOptional` as PT2 and PT4 say |
| Writing SACM 2.4 | 2.4 is a beta, and its `Join` is non-normative |

## G5's questions

Found while G5 was built (9 December 2026), for the user to decide.
Both were decided by the maintainer on 13 December 2026, as recommended
(the comment on #670): G5-Q1 (a), built the same day as W91 of the
mapping record (#1188), `AF-EDIT-113` retired; G5-Q2 (c), which stays
refused with `AF-EDIT-112`.

| | Question | Options | Recommended | Why |
|---|---|---|---|---|
| G5-Q1 | **A ball on the line into a choice** (multiplicity before the choice: "for each of n items, choose m of the alternatives"), refused with `AF-EDIT-113` until decided | (a) the ball's tag on the choice's `ArgumentReasoning`, the line's lower element as PT2 (a) gives it, and the choice marked uninstantiated with it (PT6); (b) the tag on the inference, as GSN Metamodel v2.2 puts `isMany` on the `SupportedBy`; (c) keep refusing until SACM 2.4 or GSN's own metamodel says where it goes | (a), **decided 13 December 2026 by the maintainer**; built as W91 (#1188) | GSN v3 §2:8.1.6 allows it: a ball "on the lines before the choice" ranges over all the alternatives, one "just prior to the sink" over that alternative alone. (a) is E13 already: a line through a Strategy carries "the Strategy's [ball], on the line into it", and R18 reads the tag on any argument element, so a file holding it is read and drawn with no new rule (G5 placed the ball off the diamond, as a line into a choice has no arrowhead). Another tool reads a reasoning that is abstract, tagged many, with the label as its constraint: the same as a Strategy with a ball. (b) is PT2 (b), rejected for a Strategy because one inference holds every premise; for a choice it would be one line, but two places for one ball would read differently above a Strategy and a choice. (c) leaves §2:8.1.6 unwritable in a pattern |
| G5-Q2 | **A choice with a Strategy above or below it** (a Strategy under a choice, a choice under a Strategy, or a choice over lines that pass through a Strategy), refused with `AF-EDIT-112` | (a) an intermediate `Claim` the editor makes between them, holding no text of the user's; (b) a Strategy as a source of the choice's inference, the `ArgumentReasoning` both a premise and the reasoning of the inference below it; (c) keep refusing, the author writing each alternative as a Goal, with its own Strategy below it where it has one | (c), **decided 13 December 2026 by the maintainer** | A Strategy and a choice are each an inference's `reasoning` (SACM 2.3 §11.13: one per inference), so either combination needs a second inference and an element between. (a) is what PT10 rejected in (c): it puts an empty Claim in other tools' reading of the argument. (b) makes a reasoning a premise, which no rule here reads (E1) and another tool reads as a Strategy supporting a Goal without its own premises. (c) is GSN v3's own figure: Figure 1:3-1 draws Goals as the alternatives, and §2:8.1.5 calls them "alternative lines of argument used to support a particular goal", which a Goal developed by its own Strategy is. Annex 2:A replaces strategy choice by the diamond, so a Strategy alternative is the deprecated form |

## Open questions

- **Both booleans.** GSN Metamodel v2.2 lets a `SupportedBy` be `isMany`
  and `isOptional` at once; GSN v3 draws one ball, and declares "zero
  onwards" on the solid ball with a label such as `0..x`. A GSN-namespace
  reader would need a rule for both, perhaps `many` with the label `0..*`.
- **Gap row 9's wording.** It says SACM 2.4's `Join` "solves" choice
  cardinality; the beta 1 metamodel places `Join` in its `NonNormative`
  package. Whether the change proposal should ask for `Join` to become
  normative, or for GSN's own metamodel to carry the bounds.
