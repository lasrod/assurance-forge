# Pattern templates: create, keep and use them

**Authority: plan, decided.** This page says how
Assurance Forge lets a user write a GSN pattern as a file of its own, keep
patterns in a library, and use one to build part of a real case's argument.
Each decision below gives the options, the recommended answer and the
reasons. The user approved the direction on 4 December 2026 ("Sounds good.
Let's plan it") and decided TP1 to TP17 as recommended the same day ("Yes.
The recommendations are good"), adding that patterns must be creatable over
MCP too ("We also need to be able to create patterns over MCP"), which TP18
answers. On 4 December 2026 the user also separated pattern editing from case
editing ("We want a pattern editor and an assurance case editor"), and
decided TP19 to TP21 as recommended the same day. T1 to T10 are built,
the last on 9 December 2026.
The [mapping record](../standards/sacm-gsn-mapping.md) gets each row with the
goal that builds it, and what is decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
when the goals are done.

Tracked in issue #709. Written on 4 December 2026 against `main` at
`be064e98`. It builds on the [pattern plan](pattern-multiplicity.md)
(decided, G1 to G4 built), whose PT13 left instantiation for a plan of its
own, and it leans on the [modular plan](modular-extension.md) for what a
package is.

## The need

In the user's words: "A pattern is a type of template on how to create an
assurance case. Thus templates are slightly different from the actual safety
case itself. We want to be able to create templates and then use them in the
tool for structuring arguments in accordance to the pattern."

Today the editor can draw a pattern inside a case (the pattern plan's G1 to
G4: the uninstantiated mark, the solid and hollow balls, their labels), and
every pattern node in a case is reported as unfinished (AF-GSN-011). Three
things are missing:

- **A pattern on its own.** A file that is a pattern, not a case: opened, it
  is not reported as unfinished, its own form is checked, and it carries the
  description GSN asks a pattern to have.
- **A library.** Patterns the user, a team or the application provides,
  found without opening each file.
- **Using one.** On a goal of a real case: fill in the pattern's parameters,
  say how many of each repeated branch and which optional ones, see the
  result, and get the argument built as one step that Undo takes back.

The security case's 99 commands (issue #670) is the first use: the pattern
"argument over each item", used with the list of commands.

### The direction approved

The direction the user approved on 4 December 2026, numbered as the rest of
this page cites it. Each item is a decision below; where the evidence
changed it, the decision says so.

1. A template is its own `.sacm` file, marked as one, plain SACM 2.3; opened,
   its pattern notation is not reported as unfinished, its own form is
   checked, and the GSN pattern description (§1:3.4) is stored with it.
2. Role parameters such as `{command}` are recognised: listed by the
   template, checked consistent, and flagged in a case if left unfilled.
3. A pattern library: folders of template files the user chooses (their
   own, their team's, shipped with the application), browsed from a panel,
   in the desktop and in the browser.
4. "Use pattern…" on a goal in a case: each parameter's value, how many
   instances per solid ball (a pasted list), whether each optional branch is
   included, which alternative per choice once choice exists; a preview;
   one undo step; the new nodes concrete, linked back by `abstractForm`.
5. The pattern copied into the case as a read-only package with its
   version, not referenced as an outside file.
6. Agents fit the same flow: an agent proposes an instantiation, and the
   user accepts it in the Review tab.
7. Later: a template with instantiation data (§1:3.5) instead of an expanded
   tree; telling a case that its pattern changed; applying it again.

## What the standards say

Read on 4 December 2026 from GSN Community Standard v3 (SCSC-141C, May 2021,
extracted locally from the PDF; it is not in the repository), SACM 2.3
(`formal/23-05-08`, October 2023) and libSACM 0.5.0's source.

### Words

GSN and SACM use "pattern" for what the user calls a template, and keep
"template" for something narrower:

- **Pattern.** "In order to represent patterns of argument rather than
  merely argument instances, GSN has been extended to support structural and
  element abstraction" (§1:3.1.1). "Patterns should be declared in a GSN
  pattern definition as described in section 1:3.4" (§1:3.1.2).
- **Template argument.** "By exception, as an alternative to the obligation
  to instantiate all patterns elements a completed argument, instantiation
  can be by means a 'template argument' together with instantiation data"
  (§1:3.5.1). "A template argument is a special case of a pattern argument.
  It uses the core GSN and argument pattern extension to construct an
  argument structure which requires no further development. The use of the
  'undeveloped' decorator is not permitted within a template argument in its
  published form" (§1:3.5.2). It is delivered with a table of data (Table
  2:8-1), not expanded.
- **SACM's history.** Among the goals of the revision that became SACM 2.0:
  "the structured assurance case metamodel needs to support the concept of
  assurance case patterns and templates. Patterns will provide support to enable reuse and the
  effective composition of assurance cases along with the underlying
  argumentation supporting goals. Templates will provide support for
  defining and describing constraining conventions that a community may
  require for assurance cases within a particular domain" (§1.5, History,
  Motivation, and Rationale). SACM's template is a community's convention,
  not a reusable argument.

What this plan builds is GSN's pattern and its use, which expands into
ordinary argument. GSN's template argument, delivered with instantiation
data and not expanded, is the later step of item 7 of [the direction](#the-direction-approved);
TP1 decides the words.

### The pattern and its description (GSN v3 §1:3.4)

"A Pattern is not just the collection of GSN symbols. Additionally there
should always be a supporting pattern description that defines the
underlying intent and constraints on its use. The format and presentation of
the definition is not prescribed by this standard. A pattern catalogue may
be created to collate a series of patterns; where such a catalogue is
created the structure and format of the definition should be consistent and
each pattern's definition should have a unique {pattern identifier}"
(§1:3.4.1). The topics it lists:

| Topic | What GSN asks (§1:3.4) |
|---|---|
| Name | "the label by which the pattern can be identified", with optional aliases (§1:3.4.2) |
| Intent | "what the pattern aims to achieve" (§1:3.4.3) |
| Motivation | "why the pattern was created" (§1:3.4.4) |
| Structure | the pattern in GSN's structural and element abstraction (§1:3.4.5): the diagram itself |
| Participants | "a description of each element" (§1:3.4.6) |
| Collaboration | how the elements work together (§1:3.4.7) |
| Applicability | "under what circumstances the pattern can be applied … what contextual information is required in order to apply the pattern" (§1:3.4.8) |
| Consequences | "what work remains after the pattern has been applied" (§1:3.4.9) |
| Implementation | how it is applied, hints and pitfalls (§1:3.4.10) |
| Examples, known uses, related patterns | "may be useful" (§1:3.4.11 to §1:3.4.13) |

### Parameters

- **Curly brackets.** Table 1:3-2 (page 28): for an uninstantiated goal,
  "the token to be instantiated is contained within curly brackets".
- **Angle brackets elsewhere.** §1:2.1.2 uses curly brackets for
  identifiers in the standard's own tables, and "descriptive text which will
  be replaced in its entirety in goal structures is captured in angle
  brackets". Figure 2:8-1 (Part 2, informative) writes its parameters in
  angle brackets, `<software Y>`, in statements and in identifiers alike
  (`G: <swY><sysZ> Safe`).
- **A ball's label** "can be expressed as an instantiable parameter relevant
  to the argument" (Table 1:3-1); Figure 2:8-1 labels one "no of hazards
  relevant for <software Y>".
- **No types.** Nothing in §1:3 or §2:8 gives a parameter a type. Table
  2:8-1 heads one column "<X> (hazard)", a word in brackets, and gives each
  value a short form in square brackets (`Brake control Software [BrkCtrl]`)
  that the instantiated identifiers use (Figure 2:8-2: `G: FstrvFuelCtrlAcc`).
  §2:8.2.3: "care is required in the phrasing of the instantiable parameters
  to ensure that the resultant argument is clear".

### Instantiating (§1:3.1.3, §1:3.5, §2:8.2)

- Pattern elements must be "all removed, or instantiated, in the final,
  delivered, version of the argument" (§1:3.1.3).
- "It must be possible to apply the instantiation, creating all instantiated
  versions and meet all the core GSN rules, including uniqueness of element
  identifiers. Uninstantiated identifiers in a template only need to be
  unique within the template" (§1:3.5.4).
- "Where optionality is included the instantiation data needs to explicitly
  declare where the option is not instantiated" (§2:8.2.6).
- "The number of elements may be dissimilar per instantiation" (§2:8.2.7):
  a ball under a ball is counted per outer instance (Figure 2:8-1 and Table
  2:8-1: three hazards for the brake software, two for fuel control).
- A pattern's non-instantiable elements, copied once per instance, give
  duplicates, which "does not break GSN rules provided they are indeed
  identical" (§2:8.2.5).
- A pattern may leave elements undeveloped (§2:8.2.4: "the pattern from
  which the template in Figure 2:8-1 is derived is not a complete argument
  and leaves elements undeveloped"). The ban on the undeveloped decorator is
  for a template argument "in its published form" (§1:3.5.2).

GSN describes the result, not the act: no clause says how a tool asks for
values, how many instances, or what identifiers the instances get.

### SACM 2.3

- **`isAbstract`** (§8.2), on every element: "a flag to indicate whether the
  SACMElement is considered to be abstract. For example, this can be used to
  indicate whether an element is part of a pattern or template." Annex D,
  Figure D6: "Claim G1, G2, and G3 are declared as an abstract Claim that
  indicates that abstract Claim G1, G2, and G3 are part of argument
  pattern." The mapping record maps GSN's uninstantiated mark to it (R13).
- **`abstractForm`** (§8.2): "an optional reference to another abstract
  SACMElement to which this concrete SACMElement conforms", with "When
  +abstractForm is used to refer to another SACMElement, +isAbstract of the
  SACMElement is false, and the +isAbstract of the referred SACMElement
  should be true. The referred SACMElement should be of the same type of the
  SACMElement. If ImplementationConstraints are expressed on the referred
  SACMElement, the SACMElement should satisfy these ImplementationConstraints."
  libSACM reports an abstract element with an `abstractForm` as an Error, and
  a form that is not abstract or of another kind as a Warning
  (SACM-ABS-001).
- **`ImplementationConstraint`** (§8.8): what "must be satisfied whenever a
  referencing ModelElement is to be converted from isAbstract = true to
  isAbstract = false". Only on an abstract element (§8.6 OCL,
  SACM-ABS-001): an instance cannot carry its pattern element's constraints.
- **Abstract terms** (§10.11): "Abstract Terms can be considered
  placeholders for concrete terms and are denoted by the inherited
  isAbstract:Boolean attribute being set true." A `Term` and an
  `Expression` may name `category`s (§10.9: "optionally associates the
  ExpressionElement with one or more terminology categories"). An abstract
  `Expression` can be a production rule over other elements, "e.g.
  `$<ExpressionElement.name>$`" (§10.10), and a text can point at one
  (`ExpressionLangString`, §8.4, whose `content` "should be empty" then).
- **Packages** (§9.2): an `AssuranceCasePackage` "is an exchangeable
  element that may contain a mixture of artifacts, argumentation and
  terminology … It is a recursive container, and may contain one or more
  sub-packages." Interfaces and bindings (§9.3, §9.4, §11.5, §11.6) connect
  packages by citation.
- **Groups** (§11.2): an `ArgumentGroup` associates elements "to a common
  group (e.g., representing a common type or purpose …)" and serves "no
  structural purpose in the formation of the argument network".
- **Artifacts too** (§12.1): "artifact patterns are specified by means of
  the attribute 'isAbstract'", a hazard log abstract until it exists.
- **`TaggedValue`** (§8.12): "a simple extension mechanism to allow users to
  add attributes to each element beyond those already specified in SACM";
  its key and its content are `MultiLangString`s.

SACM has no class for a pattern, its description, its identifier or its
version, nor for instantiation data: rows 13 and 17 of the
[gap report](../standards/sacm-gsn-metamodel-gaps.md) still hold. What it
has is enough to mark what is a pattern, to declare its parameters, and to
link an instance to the element it instantiates.

**libSACM 0.5.0** reads and writes all of the above, sets `isAbstract` on
any element (`SetFlag`) and `abstractForm` (`SetReferences`), and copies
elements from one `Document` into another with their references remapped
(`CopyElements`, LIB-EDIT-018), which is how a pattern gets into a case. A
`CopyElements` is not serialized (its ADR 0030, amendment 2), so a command a proposal records
carries the pattern's file text and reads it again when run. An
`abstractForm` may be an `href` into another file, which libSACM keeps and
does not resolve (ADR 0040).

### What exists already

- **In the Rust tool**: the uninstantiated mark (R13, W54), balls and labels
  (R18, W55, W56), the checks AF-GSN-011 to 013, an agent's view of all of
  them (pattern plan G1 to G4). Braces in a text are plain text. Terms and
  categories are read and edited in the Glossary tab (milestone 3, step 1),
  matched in statements as written (L3) and underlined on the canvas (L5).
- **In the C++ application**: the uninstantiated mark was drawn
  (AF-PAT-001, 002). The pattern and template model, the instantiation data
  reference, pattern definitions and catalogues, instantiation and related
  patterns were all planned and absent (AF-PAT-005 to 007, 010; AF-ENG-018,
  "Pattern catalogue and guided instantiation workflow", a candidate;
  GSN3-PAT-007 to 013 of the
  [conformance matrix](../reference/cpp-gsn-v3-conformance-matrix.md)).
  There is no behaviour to follow.

## Options for the main carriers

Three things need a carrier: that a file is a pattern, its parameters, and
the link from an instance to its pattern. For each, SACM's own feature is
tried first, and a recorded tag only for what SACM lacks, as the pattern
plan's option B did.

| | Pattern | Parameters | Instance to pattern |
|---|---|---|---|
| A, tags only | `assuranceForge.pattern = true` on the root package | the brace tokens in the texts, listed in a tag | a tag naming the pattern element's id |
| B, SACM first | the root `AssuranceCasePackage` abstract (§8.2), with its identifier and version in tags | each `{token}` declared as an abstract `Term` (§10.11) in the pattern's `TerminologyPackage`; the texts keep the braces | `abstractForm` (§8.2) on each instance of an uninstantiated element |
| C, SACM structured | as B | each text an `ExpressionLangString` naming an abstract `Expression` whose `element`s are the abstract `Term`s (§8.4, §10.10) | as B |

A reads as nothing in another SACM tool that ignores tags: an ordinary case,
ordinary goals. C empties every text (§8.4: an `ExpressionLangString`'s
`content` "should be empty"), and the editor refuses to edit such a text
today (AF-EDIT-014). **B is recommended**: the standard's pattern features
say what they are for, a tool that shows nothing else still reads an
abstract package of abstract claims with abstract terms in its glossary, and
the texts stay as GSN writes them.

## Decisions

TP1 to TP17 decided by the user on 4 December 2026, each as its row recommends. TP18 answers the user's requirement of the same day, that patterns can be created over MCP; its recommendation follows the rules agents already work under.

| | Question | Options | Recommended | Why |
|---|---|---|---|---|
| TP1 | **What the interface calls it** | (a) "template" throughout; (b) "pattern": File ▸ New pattern, the Patterns panel, Use pattern…, a pattern file; "template" kept for GSN's template argument (§1:3.5) | (b). The plan's page and issue keep the user's word | GSN v3 names the reusable abstract argument a pattern (§1:3.1, §1:3.4) and a template argument something else: delivered with instantiation data, never undeveloped (§1:3.5.2). SACM's own templates are a community's conventions (§1.5). Calling both "template" would collide when the later step (item 7 of [the direction](#the-direction-approved)) builds §1:3.5 |
| TP2 | **How a file is a pattern** | (a) a tag on the root package; (b) its root `AssuranceCasePackage` abstract, `isAbstract = true` (§8.2); (c) a file extension of its own | (b): a file whose every root is an abstract `AssuranceCasePackage` opens as a pattern. Still `.sacm` (NC6), still plain SACM 2.3, written and read strictly | §8.2: `isAbstract` indicates "whether an element is part of a pattern or template", on any element, packages included, and §9.2 makes the `AssuranceCasePackage` the exchanged unit. No tag where SACM has the feature. The same mark serves the copy inside a case (TP14). An extension of its own would make a pattern a second file format, where SACM already says what it is |
| TP3 | **The pattern's identifier and version** | (a) `TaggedValue`s `assuranceForge.pattern.identifier` and `assuranceForge.pattern.version` on the root package; (b) its `gid`; (c) its name | (a). The identifier is required to put a pattern in a library or use it (a code otherwise); the version is the author's text, compared as written | §1:3.4.1 asks a catalogue for "a unique {pattern identifier}"; SACM has no attribute for either. A `gid` is an identity "unique within the scope of the model instance" (§8.2), optional, with no version, and not something a catalogue shows. A name is for people (§1:3.4.2) and has aliases |
| TP4 | **Where the pattern description is kept** (§1:3.4) | (a) every topic a `TaggedValue` on the root package; (b) the name as the root package's `name`, the intent as its `description` (§8.9), every other topic a `TaggedValue` `assuranceForge.pattern.<topic>` (motivation, participants, collaboration, applicability, consequences, implementation, examples, knownUses, relatedPatterns, alias); an element's own participant text a `TaggedValue` `assuranceForge.pattern.participant` on it; (c) one description with headings the tool parses; (d) a file beside the pattern | (b). The name is one text, as a node's is: SACM's `name` is a single `LangString` (§8.6, W16), so a translated name is an alias. Every other topic is a `MultiLangString`, in English and Japanese as statements are (W17). Shown and edited in a Pattern Properties view of the open pattern; the dialog of TP11 shows the intent, applicability and consequences before anything is used | §1:3.4.1: "the format and presentation of the definition is not prescribed by this standard", so the keys are ours, recorded in the mapping record. (b) gives another tool the name and intent through SACM's own features. (c) is a guessed parse of free text. (d) breaks "a pattern is its own `.sacm` file" and the browser, which opens one file the user picks. A `Note` (§8.11) is "untyped", so a participant note could not be told from a comment |
| TP5 | **What a parameter is** | (a) a brace token in a text, nothing more; (b) a token in a text, declared by an abstract `Term` (§10.11) in the pattern's `TerminologyPackage` whose `value` is the token with its braces, `{command}`, its definition (W41) what the parameter means; (c) structured texts, as C above | (b). The pattern lists its parameters from its terms; a token no term declares, and a term no text uses, are findings (TP8) with a repair that declares or removes it. The Glossary tab lists them as the pattern's terms, marked as parameters. A pattern package's terms are its own: copied into a case (TP14), they are not counted by W40 and W41's uniqueness (AF-TERM-002) or by the glossary's own check for terms written alike, they are not matched by L3 in the case's statements nor looked up for a definition there (L5), and the case's terms are not matched in the pattern's. Each pattern package is a scope of its own, for its parameters and for those checks. Two patterns, or two versions of one, may each declare `{item}` | §10.11: abstract terms "can be considered placeholders for concrete terms", which is what a parameter is. The braces in the value make L3 match the token, never the bare word, and L5 underlines it with its meaning on pointing. (a) gives nowhere to say what `{command}` means, and two spellings of one parameter cannot be told from two parameters. (c) empties the texts (§8.4) |
| TP6 | **The token's form** | (a) curly brackets only, `{command}`; (b) curly and angle brackets, `<software Y>` | (a); angle brackets an open question | Table 1:3-2, normative: "the token to be instantiated is contained within curly brackets". Angle brackets are Figure 2:8-1's (Part 2, informative), and §1:2.1.2 uses them for "descriptive text which will be replaced in its entirety", which real statements also use for other things |
| TP7 | **Typed parameters** | (a) untyped text; (b) untyped, each with its definition and, optionally, categories (§10.9), shown in the dialog and never checked; (c) typed values (a number, a date, an element of the case) checked on use | (b) | GSN v3 gives a parameter no type: Table 2:8-1's "<X> (hazard)" is a word in brackets. SACM gives terms categories and nothing else. A value check would be a rule neither standard has. A category lets the dialog suggest the case's own terms of that category, an open question below |
| TP8 | **Checks: a pattern and a case** | See [the checks](#the-checks) | As listed there | §1:3.1.3 is about "the final, delivered, version of the argument": a pattern is not one, so AF-GSN-011 says nothing in a pattern file or about the pattern copied into a case. The pattern's own form is checked instead: its parameters, its top, its description |
| TP9 | **The library** | (a) desktop: folders the user adds in the settings, kept as recent files are (paths in the configuration directory), scanned for pattern files; browser: pattern files the user picks, kept as copies in an IndexedDB store of their own, never dropped but by the user (not the recent files' store, which keeps ten and drops the oldest); both: the patterns shipped with the application, files of the interface's build; (b) the browser's directory handles (File System Access); (c) patterns kept inside a case | (a), the desktop's folders added on the Patterns tab itself, there being no settings dialog (decided by the user on 8 December 2026, as built in T6). A Patterns panel lists them by where they come from (shipped, each folder, picked), with name, identifier, version and intent; it opens one as a pattern, and with a goal selected in a case offers Use pattern…. The core reads a pattern's summary from its bytes (`af-api`), as it reads a case, and lists what is wrong with it | "Every feature works in the desktop and the web application", and the browser tests run Chromium, Firefox and WebKit: (b) works in Chromium alone. The shells hand the core bytes, never paths (MX10); the core does no I/O. A team's library is a shared folder in the desktop, picked files in the browser. §1:3.4.1's catalogue asks for consistent definitions with unique identifiers: two patterns in the library with one identifier and version and different content are marked in the panel |
| TP10 | **Where a use goes** | (a) the selected Goal becomes the instance of the pattern's top Goal, the pattern's structure built below it, and linked as TP12 links any instance: `abstractForm` set on it when the top Goal is uninstantiated, no link when it is concrete; (b) the top Goal instantiated as a new Goal under the selected one; (c) both offered | (a), on a Goal with no `SupportedBy` line below it (undeveloped, or nothing yet), refused otherwise with a code. The dialog shows the Goal's statement beside the pattern's instantiated one, and keeps the user's unless they take the pattern's. With nothing selected, Use pattern… adds the top Goal at the top level of the package shown. A pattern whose top is not one Goal is not offered (TP8) | The pattern's top claim is the claim the user has already written: (b) would put a near copy of it under itself. Building only under a Goal with nothing below keeps the use from mixing with support already there; adding beside existing support is an open question. The Goal's context stays. Support added under an undeveloped Goal develops it, as W11 does |
| TP11 | **The dialog** | Asks, in the pattern's order from its top: each parameter's value; for each solid ball, its instances, a list pasted one per line, each line an instance, with the ball's label shown as what the count must satisfy; for each hollow ball, included or not, with no default; for each choice, which alternatives, once choice is built (pattern plan G5). A ball under a ball is asked per instance of the outer one. Then a preview, drawn as a proposal is, from a copy of the case with the use applied; then Apply, one command and one undo step | As listed. A parameter belongs to the innermost solid ball whose branch holds every element that uses it, and is a column of that ball's list (a tab-separated paste, one column per parameter; since #1967 two or more are a table with a field for each value, into which a spreadsheet's rows still paste): `{command}`, used only below the ball, varies per line. A parameter used above every ball, or under two balls neither of which holds the other, belongs to none and is asked once | §2:8.2.6: optionality must be declared "explicitly", so nothing is assumed. §2:8.2.7: counts differ per instance. Table 1:3-1: the label is "the cardinality of the relationship", a rule the instances satisfy (§8.2), which the user reads and the tool does not check. PP3: a preview is the same commands on a copy, never a second model. "Never silently change an argument": all of it, or nothing |
| TP12 | **What an instance holds** | (a) each element instantiating an uninstantiated pattern element: concrete, `abstractForm` naming it, its texts with each token replaced; each instance of a concrete pattern element: a copy, with no link; no implementation constraint or multiplicity tag copied; no `gid`, as a new node has none (a copy keeps the `gid`, LIB-EDIT-018, which would repeat the pattern element's, SACM-ID-003); the undeveloped mark kept; (b) (a) and every element of the use in an `ArgumentGroup` (§11.2) with the values in tags; (c) a tag on every element naming the use | (a) | §8.2: the form "should" be abstract, and libSACM warns otherwise (SACM-ABS-001), so a concrete pattern element has no `abstractForm` to give; §2:8.2.5: its copies are identical, which GSN accepts. §8.6: a concrete element holds no implementation constraint. (b) would refuse the removal of any node of the use while the group names it (W19, AF-EDIT-015) and draw a code per group (R14, AF-VIEW-006). Re-applying a changed pattern, which a group would serve, is later (item 7 of [the direction](#the-direction-approved)) |
| TP13 | **Identifiers** | Of the instances: (a) numbered by W10 from the case; (b) the pattern's identifier with each token replaced by a short form of its value (Figure 2:8-1, Table 2:8-1), refused on a clash; (c) the pattern's identifier with a suffix. Of the pattern copied into the case: kept, in a namespace of its own | (a); and AF-GSN-009, W10 and W15 count no element of a pattern package, which is checked on its own (TP8) | §1:3.5.4: instantiation must "meet all the core GSN rules, including uniqueness of element identifiers", and "uninstantiated identifiers in a template only need to be unique within the template". W10 already gives every new node a unique identifier. (b) is what Figure 2:8-1 shows, and needs a short form for every value (Table 2:8-1's square brackets): an open question. (c)'s `G2.1` is not a W10 identifier ("digits only after it"). PT13 named this decision |
| TP14 | **Copy or reference** | (a) the pattern copied into the case: its root package, abstract, a sub-package of the case's root `AssuranceCasePackage` (§9.2), with its identifier and version; once per identifier and version, a second use naming the same copy; (b) a reference: each `abstractForm` an `href` into the pattern's file; (c) an away element of the pattern's module (modular plan) | (a). The copy is libSACM's `CopyElements`, which maps every SACM reference to the copy and keeps everything else as written; the tags that name an element by its id in their text, a ball's label tag (R18) among them, are rewritten through the same map in the same step, and a `gid` that would repeat one of the case's is cleared, the preview listing it. Shown in the Case Explorer under Patterns, opened as a diagram marked read-only. Any edit inside it is refused with a code; it is removed whole, and only when no element outside it names one of its elements by `abstractForm` (as W54's AF-EDIT-051 refuses clearing a mark so named). A use whose pattern has no identifier or no version is refused, as is one whose pattern has the identifier and version of a copy and other content: the user gives it a new version | "One case is one SACM file" (Phase 0); libSACM resolves no `href` (ADR 0040), and the browser cannot open a path again (MX10). An auditor reads pattern and use together, and the use cannot change when the library does. (c) needs the modular plan's away elements across files, which MX10 left out. §9.2: a package "may contain one or more sub-packages" |
| TP15 | **Agents** | (a) `propose` takes the use as one command, `UsePattern`, carrying the pattern's file text (or naming a copy already in the case) and the answers of TP11; an agent reads the patterns in the case, the library the application shows (over the desktop link) and pattern files in the folders allowed it (af-mcp on a file, MF3); (b) agents see patterns but cannot use them | (a). The user accepts the proposal in the Review tab, as any other (PP5). Every new code gets its English meaning in `af_agent::meanings` (MF15). **The library over a link only with its own consent** (decided by the user on 9 December 2026, #900, option 2): an agent reads the library the application shows only when the user ticks **Include my pattern library**, unticked by default, in the question to read the case; a grant to read the case alone lists no library and refuses a key of it with AF-MCP-026. The choice lasts as the reading it was given with, and the user stops it in the Agents dialog. To share it after a reading given without it, or after stopping it, the user opens the case again, or turns Agents (MCP) off and on, and is asked again (proposed with #956; a way to share it again from the Agents dialog is open). The patterns in the case and af-mcp's own folders are unaffected | AU1: an agent builds a case as proposals a person judges. A command carries what it needs, so a proposal made again (PP7, AU2) does not depend on a library that changed. RA1: the application calls no model; MF3: an agent reads only what the user allowed. The library is the user's, not the case's: its folders may hold patterns unrelated to the case, and what an agent reads goes to its model provider, so reading the case is no consent to it ("No data leaves the machine without the user's explicit consent") |
| TP16 | **The pattern plan's PT13, and the gap report** | (a) this plan carries out PT13's option (b): a use is an expanded tree with `abstractForm`; template arguments with instantiation data (§1:3.5) stay out until a carrier for the data is decided; gap row 13 is narrowed, not closed; row 17 unchanged; (b) take §1:3.5 now | (a) | PT13 left instantiation out for two reasons: the instantiation data has no carrier (row 17), and identifiers. An expanded tree needs no data carrier, and TP13 settles identifiers. Row 13 asks for a pattern definition class: TP2 to TP4 carry it in SACM 2.3 by convention, which the change proposal can cite as practice. A candidate carrier for row 17 is noted below |
| TP17 | **A pattern drawn inside a case** (the pattern plan's G6, the 99 commands) | (a) Instantiate… on such a branch: the branch moved into a pattern package of the case, then used as TP10 to TP14 say; (b) instantiated in place, the abstract branch deleted; (c) not offered | (a), as a later goal | §1:3.1.3 asks the delivered argument to hold no pattern element. (a) keeps one mechanism and the pattern beside its use; (b) loses the pattern the instances conform to, leaving each `abstractForm` naming nothing |
| TP18 | **Creating a pattern over MCP** | (a) an agent builds a pattern as it builds a case (AU10): the user makes the pattern (File ▸ New pattern), and the agent fills it by proposals; every command that edits a pattern (its identifier and version, its description, the uninstantiated mark, the balls and labels, the parameters and their definitions) is a session command `propose` accepts, and an agent reads a pattern as one: `case_overview` says the file is a pattern, with its identifier, version and description, and `element` carries a node's tokens (T3); (b) and an agent proposes a whole new pattern, from nothing or from a branch of the open case (TP17), as one `NewPattern` proposal carrying the pattern's file text; Accepted in the Review tab, the application opens it as a new, unsaved pattern, which the user saves where they choose; (c) an af-mcp tool that writes a new pattern file into a folder allowed it | (a) and (b); not (c). Every new code gets its English meaning in `af_agent::meanings` (MF15) | AU1 and AU10: an agent builds as proposals a person judges, in a file that is the user's (DL11). (b) lets an agent start a pattern without the user making the file first, and Save is where the user consents to where it goes, in the desktop and in the browser alike. (c) would write a file no person reviewed, and widen what af-mcp writes beyond the review file, against the folder rules of MF3 (and #693) |

## Pattern editing apart from case editing

Decided by the user on 4 December 2026, after G1 to G4 of the
[pattern plan](pattern-multiplicity.md) had put the uninstantiated mark and
the line's Multiplicity menu into the editor of every case: "Patterns need
to be separated from the normal assurance creation … adding uninstantiated
and multiplicity etc is pattern specific edits that should only be part of
pattern editing … to not pollute the application with a lot of different
options that are used for different reasons. We want a pattern editor and a
assurance case editor." TP19 to TP21 were decided as recommended the same
day. They amend the pattern plan's PT9 and TP8's checks below.

| | Question | Options | Decided | Why |
|---|---|---|---|---|
| TP19 | **What decides the editor** | (a) the file: a pattern file (TP2) opens in the pattern editor and a case in the case editor, one application with one canvas, the window saying which; (b) a mode the user switches on any file from the View menu; (c) a pattern editor as an application or window of its own | (a). The pattern editor is the case editor with the pattern commands added: the uninstantiated mark, the balls and their labels (PT9), choice (G5), the pattern's description (T2) and parameters (T3). Everything else is the same in both | TP2 already says what a pattern file is, so no setting is needed. (b) would let a case take pattern notation again by a switch. (c) is a second application to build and keep in step |
| TP20 | **Pattern notation a case already holds** (from another tool, or set in the case editor before T1) | (a) drawn and listed as now (R13, R18, AF-GSN-011 to 013), and the case editor offers only its removal: clearing the uninstantiated mark, the ball set to None, an empty label; (b) drawn and listed, with no pattern command at all | (a). The core refuses, with a code of its own, setting the uninstantiated mark, a ball to Many or Optional, or a label, in a case outside a pattern package, from the interface and from `propose` alike (TP18 takes them in a pattern file). AF-GSN-012 is repaired in a case by setting the ball to None, not by marking the node (W54), which stays the pattern editor's repair. AF-GSN-013's repair in a pattern (the hollow ball set again, W55) also marks a concrete node uninstantiated, so a case gets a repair of its own: the label alone removed, the hollow ball and the node's mark left as the file has them. A node with both problems, a labelled hollow ball on a concrete node, is offered both, and removing the ball takes its label with it. Instantiate… (TP17) stays a case command, as it takes notation out of the argument | "Never silently change an argument": what a file holds is drawn. §1:3.1.3 asks a delivered argument to hold no pattern element, so removal is the one change a case editor needs. The refusal is the core's, so an agent meets the same rule as the interface |
| TP21 | **When** | (a) with T1: the commands leave the case editor in the change that brings the pattern editor, built right after the responsiveness plan's P2 and before its hot spots; (b) taken out of the case editor now, unavailable until T1 | (a) | No release goes out with neither editor offering pattern notation. February's 1.0 comes after T1 |

## The checks

TP8 in full, with TP20's repair in a case. Codes are numbered when built, each with its English meaning
in `af_agent::meanings`.

| Check | In a pattern file | In a case | Severity, and why |
|---|---|---|---|
| AF-GSN-011, pattern notation | Not raised | Raised for the argument as now; not for a pattern package's nodes | §1:3.1.3 is about the delivered argument. A pattern, or the copy of one kept beside its use, is not that argument |
| AF-GSN-012, AF-GSN-013 | Raised | Raised, in pattern packages too; AF-GSN-012 repaired by removing the ball, AF-GSN-013 by removing the label only (TP20) | A ball on a concrete element, or a label on a hollow ball, is wrong in a pattern as anywhere (Table 1:3-1, PT6) |
| AF-GSN-009, identifiers | Raised within the pattern | Counted without the pattern packages; each package checked on its own | §1:3.5.4, TP13 |
| A token that no parameter declares | Warning, repaired by declaring it | — | TP5 |
| A parameter that no text uses | Warning, repaired by removing it | — | TP5 |
| A token in an element that is not uninstantiated | Warning, repaired by marking it (W54) | — | Table 1:3-2: the token is what an uninstantiated element instantiates. A concrete element is copied as it is (TP12), so its token would stay in the case |
| The pattern's top is not exactly one Goal | Warning | — | Use pattern… builds from one top Goal (TP10) |
| No identifier, or no version | Warning | Use pattern… refused, a code | TP3, TP14: a copy is told apart by both |
| No intent, applicability or consequences | Information | — | §1:3.4.1 "should"; §1:3.4.9: consequences say what work remains |
| The undeveloped mark | Not a finding | As now | §1:3.5.2 forbids it in a template argument's published form, not in a pattern (§2:8.2.4) |
| A token left in an instance | — | Warning, on a concrete element whose `abstractForm` is in a pattern package and whose text still holds a token that pattern declares | Item 2 of [the direction](#the-direction-approved): a parameter left unfilled. Tokens in other text are plain text |
| An edit inside a pattern package | — | Refused, a code | TP14 |

## What another tool reads

| | Reads |
|---|---|
| A SACM 2.3 tool showing everything | A pattern file: an abstract package of claims, some abstract with implementation constraints, abstract terms in its glossary, and tags for identifier, version and description. A case: its argument, a sub-package that is abstract, and goals that each name an abstract claim as their `abstractForm` |
| One that ignores tags | The same, without identifier, version and the description topics after intent |
| One that ignores `isAbstract` and `abstractForm` | A pattern file reads as a case with braces in its texts; a case reads as its argument with a second argument package beside it. No encoding in SACM 2.3 avoids this |
| Assurance Forge, from another tool's file | A pattern only where every root is an abstract `AssuranceCasePackage`. An `abstractForm` naming an element of no pattern package, or an `href`, is drawn by the other rules and kept |

## The pieces

| Piece | Where |
|---|---|
| A file read as a pattern; its identifier, version, description and parameters; the pattern checks | `af-gsn` (`view`, `wellformed`), `af-problems` |
| A pattern's summary read from bytes, for the library | `af-api` |
| The commands: a new pattern, its description, declaring and removing parameters, `UsePattern`, and their refusals | `af-gsn` (`commands`), `af-session` |
| The preview of a use | `af-api`, as a proposal is opened (PP3) |
| The library: folders in the desktop's settings, picked files in IndexedDB, the shipped patterns | `af-desktop`, `ui/src/core/`, the interface's build |
| The Patterns panel, Pattern Properties, the dialog, the Case Explorer's Patterns, both languages | `ui/` |
| What an agent sees, `UsePattern` in `propose`, the meanings | `af-api`, `af-agent`, `af-mcp` |
| The mapping rows: a pattern file (R), a parameter (R, W), a use (W), the pattern copy (R, W); the gallery's fixture | `docs/standards/sacm-gsn-mapping.md`, `testdata/sacm`, `crates/af-layout/examples/gallery.rs` |

## The goals

In build order. Each works in the desktop and the web application, is
checked in the running application, and adds its mapping rows and codes.

- [x] **T1. A pattern file.** File ▸ New pattern makes an abstract root
      package (TP2), named, with an identifier and version (TP3); a file
      whose roots are all abstract `AssuranceCasePackage`s opens as a
      pattern, the window saying so, and AF-GSN-011 is not raised in it.
      Written and read back strictly with no diagnostic. Checked by a
      fixture in `testdata/sacm` read by another libSACM reader with no
      diagnostic. With it, the pattern editor (TP19 to TP21): the
      uninstantiated mark, the balls and their labels offered only in a
      pattern file; in a case, only their removal, the others refused by
      the core with a code and its meaning, over `propose` too; AF-GSN-012
      repaired in a case by removing the ball, and AF-GSN-013 by removing
      the label alone, the node's mark left as it is. Tests of each refusal
      leaving the document as it was, of a case's repairs adding no
      notation, a labelled hollow ball on a concrete node among them, and
      browser tests that a case's menus offer none of the adding commands.
      *Built on 5 December 2026* as R24, W64 and W65 of the mapping record,
      with AF-EDIT-069: `af_gsn::pattern` reads a file as a pattern,
      `commands::new_pattern` makes one, and the refusals and the case's
      repairs (`Repair::RemoveBall`, `Repair::ClearLabel`) are in
      `af-gsn`'s commands, which `af-session` runs for the interface and
      for `propose`. `case_overview` says the file is a pattern, with its
      identifier and version (TP18 a). The fixture is
      `testdata/sacm/pattern-file.sacm.xmi`. New pattern asks for the name,
      identifier and version in a dialog first; the window's title and the
      status bar say "Pattern".
- [x] **T2. The description.** Pattern Properties shows and edits the
      §1:3.4 topics (TP4), and an element's participant text in Element
      Properties, in English and Japanese.
      *Built on 7 December 2026* as R33, W77 and W78 of the mapping record,
      with AF-EDIT-090: `af_gsn::pattern` reads the description (the name
      and intent from the root package's `name` and `description`, every
      other topic and an element's participant text from their tagged
      values), and `commands::set_pattern_text` and `set_text` with
      `TextField::Participant` set them, one batch and one undo step each,
      in the interface language as a statement is (W17). `af-session` runs
      them as commands (`setPatternText`, `setText`), so `propose` takes
      them; in a case the core refuses them with AF-EDIT-090.
      `case_overview` carries the description (`pattern.description`).
      Pattern Properties is a panel beside Element Properties that only a
      pattern file has, and View ▸ Panels lists it only then; each topic's
      meaning is behind a (?). The fixture holds an intent and an
      applicability in both languages and G2's participant text. W17's
      rule holds here as for a statement: Japanese typed into a topic held
      only in English replaces the English.
- [x] **T3. Parameters.** Tokens found in names, statements and labels;
      declared as abstract terms (TP5, TP6); listed in Pattern Properties
      with their definitions; the pattern checks of [the checks](#the-checks)
      with their repairs; an agent's `element` carries each node's tokens.
      *Built on 7 December 2026* as R34 and W79 of the mapping record, with
      AF-GSN-027 to 032 and AF-EDIT-091 to 093: `af_terms::tokens` finds a
      token, `af_gsn::parameters` reads a node's tokens (its name, its
      statement in every language, the label on the line into it), the
      parameters and the checks, and `commands::declare_parameter` declares
      one, one batch and one undo step. `af-session` runs it as a command
      (`declareParameter`), so `propose` takes it; in a case the core
      refuses it with AF-EDIT-091. A definition is set, and an unused
      parameter removed, by the glossary's own commands (W41, W43).
      Pattern Properties lists the parameters between the pattern and its
      description, in the order the diagram first uses them: each token
      with its definition and the nodes that use it, Declare on a token
      not declared and Remove on a parameter not used; what a parameter is
      is behind a (?). The Problems panel offers the same two repairs, and
      the mark for AF-GSN-029. The Glossary marks a parameter as one.
      `case_overview` carries the parameters (`pattern.parameters`), and
      `element` a node's tokens with each one's term and definition. The
      fixture declares `{command}`, with a definition in both languages,
      and holds the consequences, so it has nothing for the checks to say.
- [x] **T4. Use pattern… from a file.** On a Goal of a case (TP10), from a
      pattern file the user picks: the dialog for parameters, one level of
      solid balls and the hollow balls (TP11); the preview; one undo step;
      the pattern copied into the case (TP14), the instances linked
      (TP12) and numbered by W10 (TP13); a pattern with no identifier or
      version refused; the copy's label tags rewritten through its id map
      (TP14), tested with a case that already holds the label's id. With the copy, what keeps it apart from the case:
      AF-GSN-009, W10 and W15 count no element of a pattern package
      (TP13); AF-GSN-011 is not raised for its nodes; its terms are its
      own (TP5); every edit inside it is refused; the Case Explorer shows
      it under Patterns, read only. The fixture is a variant of the
      99-command pattern with one level of balls
      (`pattern-use.sacm.xmi`), used with a list of commands on a case
      that already has a G1; the 99-command pattern itself, with balls
      under its solid ball, is refused (AF-EDIT-099) and moves to T7.
      *Built on 8 December 2026* as W80, W81 and R35 of the mapping
      record, with AF-EDIT-094 to 105, in two parts. The core (#866):
      `af_gsn::commands::use_pattern` and `pattern_form` read the pattern,
      refuse what a use would not build faithfully (a ball the view does
      not draw, a node naming anything by reference, a second parent into
      a ball's branch, a Goal already an instance), copy it once per
      identifier and version and build its instances, one batch and one
      undo step; `af-session` runs it as a command, so `propose` takes it,
      and refuses every other command that would change the copy. The
      dialog: Use pattern… on a Goal with no support below it, on
      the empty canvas and in Edit, the file chosen in the desktop's open
      dialog or the browser's file input; each parameter asked once with
      its definition behind a (?), each hollow ball answered, none by
      default, each solid ball's instances one a line (columns separated
      by a tab, as a spreadsheet pastes; a table since #1967); the Goal's
      branch previewed as
      the answers complete, made on a copy of the case
      (`Core::pattern_preview`); Apply unavailable with the first answer
      missing as its reason. The copy is listed under Patterns in the
      Case Explorer with its version, and its row opens the pattern's
      diagram, read only; no export of every module takes it.
- [x] **T5. The case's checks.** A token left in an instance; removing a
      pattern package refused while an instance names it; Element
      Properties of an instance names its pattern, version and element.
      *Built on 8 December 2026* (#879) as R36, W82 and AF-GSN-033 of the
      mapping record, with AF-EDIT-106 to 108. A node whose
      `abstractForm` is in a pattern package and that still holds one of
      that pattern's tokens is a warning, with no repair; a brace that is
      no token of the pattern is plain text. The copy's row in the Case
      Explorer offers Remove Pattern, unavailable while an instance names
      the copy (AF-EDIT-106) and refused, as for a module, while anything
      else refers into it (AF-EDIT-062) or while it holds what is not
      read (AF-EDIT-108); the copy goes whole, one undo
      step, and `propose` takes `removePattern`. A Goal that stands for
      the copy's uninstantiated top (TP10) is no such instance: the
      removal clears its `abstractForm` in the same step (#880, option
      (b), decided by the user on 8 December 2026). Element Properties of an
      instance names the pattern and its version, and the pattern element
      with a link that shows it in the pattern's diagram.
- [x] **T6. The library.** The Patterns panel (TP9): shipped patterns, the
      desktop's folders, the browser's picked files; Use pattern… from it.
      One pattern is shipped: "argument over each item", written for this
      project. *Built on 8 December 2026* (#886) as the Patterns tab of the
      bottom dock. The core reads each file's summary from its text
      (`pattern_summary`): what is not a pattern is not listed, and two
      patterns of one identifier and version whose content differs, ids
      aside (TP14), are both marked. A desktop folder lists the files
      directly in it with a case's extension; the browser keeps each file
      added in an IndexedDB database of its own until it is removed. There
      is no settings dialog, so folders are added on the tab itself:
      decided by the user on 8 December 2026, option (a), as built. The
      shipped pattern is `argument-over-each-item` 1.0, in English and
      Japanese. An application built from this code can ship further ones:
      `startApplication` takes them as it takes its views (`FurtherPatterns`
      in `ui/src/patterns/shipped.ts`), and they are listed, used and told to
      agents as this one is. The tab shows the pattern chosen with its
      intent, applicability and consequences (#1973), so that whether it
      fits is known before it is used.
- [x] **T7. A ball under a ball.** Asked per outer instance (§2:8.2.7), as
      Figure 2:8-1's hazards and contributions. Lifts T4's refusal
      (AF-EDIT-099); the 99-command pattern used with the list of commands
      is its fixture.
      *Built on 8 December 2026* as W81 of the mapping record, AF-EDIT-099
      retired. `af_gsn::commands::use_pattern` asks a ball inside a solid
      ball's branch once per instance of the outer one, its count free to
      differ for each, and one inside a hollow ball only where it is
      included; each answer names its outer instance by `within`, the
      index of its row in the answer of each solid ball around it,
      outermost first, and `pattern_form` gives each ball the ball it is
      in. A parameter is a column of the innermost solid ball whose branch
      holds every use of it (TP11). Still one batch and one undo step,
      every identifier unique, the answers exactly those asked
      (AF-EDIT-101). `propose` takes `within` on `usePattern`'s balls, left
      out when empty, so a use recorded before reads and writes the same,
      and an answer T4 recorded for a ball under a hollow ball left out is
      taken, nothing built from it.
      The dialog: after a solid ball's list, a section
      for each of its lines, headed by the ball's identifier and the
      line's values, holds the questions of the balls inside it; the
      answers there are kept with the line, so they follow it when lines
      are added or moved, and are carried over when a line's text alone
      changes; the same line twice is numbered; Apply's reason names the
      instance
      ("List the instances of C2 for open_case"); an inner solid ball
      needs one instance at least, though the core takes none and leaves
      out the Strategy above it; numbering stays node by node, outer rows
      first. The dialog and these choices were decided by the user on 8
      December 2026, as built; a master–detail layout for a long outer
      list follows (#894, below). The fixtures are
      `pattern-file.sacm.xmi`, the 99-command pattern, used with a list of
      commands (each with its threats, tests and files claim), and
      `pattern-hazards.sacm.xmi`, shaped as Figure 2:8-1, used with Table
      2:8-1's fuel control software: three contributions to fuel
      starvation, two to fuel exhaustion.
      *Master–detail, built on 10 December 2026* (#894, part of #709,
      decided by the user on 8 December 2026 to follow T7 as its own
      change). A solid ball's list of six lines or more whose branch holds
      questions is answered master–detail: its lines in a listbox, each
      with how many answers inside it are still to give, at any depth
      ("3 to answer", or "Answered"), and how many lines are answered; beside
      it, the section of the line selected alone, headed as the stacked
      section is. Five lines or fewer stay stacked, as Figure 2:8-1's
      hazards. The listbox is one tab stop before the section (WAI-ARIA
      listbox: arrows, Home, End); the answers are the dialog's, kept by
      line, so moving between lines loses none; the line selected follows
      its key, and its row while its text alone changes. Ctrl+Enter, or a
      press on Apply while an answer is missing, selects the line of each
      list on the way to the first answer missing, so the section shown is
      the one Apply's reason names. Side by side where the answers' column
      has 28rem, the list above the section where it has not; while a
      master–detail shows, the answers take three fifths of the dialog's
      width and the preview two. No core change: what is missing, and
      where, is read in the interface (`allMissing`, `missingInside`,
      `pathTo` in `ui/src/patterns/patternUse.ts`).
- [x] **T8. Agents.** `UsePattern` through `propose`, the patterns an agent
      can read, the meanings (TP15); building a pattern by proposals, and
      `NewPattern` opening an unsaved pattern on Accept (TP18); tested over
      af-mcp. From T1 on, each command that edits a pattern is a session
      command, so `propose` takes it as soon as it is built.
      *Built on 8 December 2026.* Two read tools: `patterns` lists the
      patterns used in the case, each by its copy (the pattern package),
      and the pattern files in the folders af-mcp is allowed, each by its
      path, with name, identifier, version and intent; `pattern` reads one,
      a copy or a file, as the dialog's form (`pattern_form`): the values
      asked once, each ball with its kind, label, columns and the ball it
      is in (T7's `within`), and for a file its whole text. af-mcp reads
      the files itself, in every mode, as it reads case files (MF3), none
      larger than 4 MiB. `usePattern` carries the file's text in `pattern`
      or names a copy in `copy`, never both (AF-EDIT-109); a copy is taken
      out of the case whole with its own ids (`copy_as_pattern`), so a use
      by the copy answers the copy's elements. A new pattern is
      `propose`'s `new_pattern`, the whole file text, with no commands: a
      proposal that changes nothing in the case, so it is never stale, is
      not previewed and nothing is built on it (AF-REVIEW-041). Accepted
      in the Review tab, once the case and its review are answered for, it
      is recorded accepted, the case unchanged, and opens in the
      pattern editor as a new pattern with no file, not saved, and Save
      asks where it goes. Cancelled there, nothing is accepted (#1949,
      31 December 2026). For one accepted the Review tab offers Open
      pattern and Reopen. af-mcp writes no pattern file
      ((c) ruled out). A review report is version 6, and a recovery copy
      version 9, only when it holds a new pattern. Building a pattern by
      proposals (TP18 (a)) needed nothing new: a pattern file open is
      edited by proposals as a case is. The library the application shows
      was split off as #900, built on 9 December 2026: the page reads the
      library as it starts, the Patterns tab shown or not, and tells the
      core each pattern's source, file name and text, never a path, in
      both shells (`tell_agents_patterns`, `tellAgentsPatterns`); over the
      desktop or the web link `patterns` lists them as `library`, each by
      a key such as `shipped/argument-over-each-item.sacm@1a2b3c4d5e6f`
      (the last part a digest of the text, so that a key never reads
      another file once the library changes) with its `source`, and `pattern { library }` reads one with its text, which
      `usePattern` carries as a file's. On a file af-mcp has no library: a
      key is refused with AF-MCP-025, as is one the library no longer
      holds. A client reads the library only when the user ticked
      **Include my pattern library** in the question to read the case
      (decided by the user on 9 December 2026; TP15): without it the
      library is not listed and a key is refused with AF-MCP-026, and the
      Agents dialog stops it for a client. The key's form, reading the
      library while the tab is closed, and the library being read only
      while a case is open, as every case tool is (DL6), are the
      builder's choices, proposed with #900.
- [x] **T9. Choice in the dialog**, once the pattern plan's G5 has built
      choice. Built on 9 December 2026 (W86). Use pattern… asks a choice
      as it asks a hollow ball: its alternatives by identifier and
      statement, a checkbox each, the others unavailable once a label's m
      are chosen, its count and a (?) beside them; Apply's reason names
      the choice until the answer is complete. The use builds the
      alternatives chosen, with all below them, and no diamond: the
      Goal's instance is supported by one inference from the chosen
      alternatives' instances, with no reasoning, as W85 leaves a choice
      removed. The count is exactly m for a label "m of n", one at least
      for any other label, a parameter among them, or none, of those built:
      since 27 December 2026 one chosen and then left out by its own ball
      does not count (#1770); a wrong count
      is refused (`AF-EDIT-115`), an answer naming an alternative twice
      or one not there `AF-EDIT-101`. A choice under a solid ball is
      answered per outer instance (`within`), and a choice or ball inside
      an alternative only where it is chosen. A choice's label is not
      built, so a token only it uses is not asked. `propose` takes a use
      with `choices`; a review report holding one is version 7 and a
      recovery copy version 10, which an older version is not read with.
      A ball on the line into a choice (G5-Q1, decided 13 December 2026)
      is asked first and the choice once per instance (W91, #1188).
      Still refused (`AF-EDIT-100`): a Strategy above or below a choice
      (G5-Q2, decided to stay refused), a bound greater
      than the alternatives, a second choice below one Goal, and a choice
      the view reports (AF-VIEW-024, 025). A parameter is asked as for a
      hollow ball, whatever is chosen. The count for a label other than "m of n", the line built with
      no reasoning, and the dialog's checkboxes are the builder's choice,
      proposed with T9. Tested in `af-gsn`, `af-session`, `af-api`,
      `af-mcp` and `ui/e2e/use-pattern-choice.spec.ts` (Chromium).
- [x] **T10. A pattern drawn inside a case** instantiated through a pattern
      package (TP17): the security case's 99 commands.
      *Built on 9 December 2026* as W90 of the mapping record, with
      AF-EDIT-123 to 125. **Instantiate…** is offered in a case on a node
      of pattern notation (uninstantiated, a choice, or below a ball) and on
      a Goal whose branch holds one. `af_gsn::commands::instantiate` finds
      the Goal the branch hangs from, the nearest concrete Goal above every
      node of notation on the way up, and as one batch and one undo step
      moves what is below it into a new pattern package of the case, with a
      copy of the Goal as its top, then uses the package on the Goal as a
      use of a copy does (T8): the instances are built where the branch was,
      the Goal keeping its statement. `branch_pattern` reads the form from
      the branch on a copy of the case, the moved elements keeping their
      ids, so the dialog, which is Use pattern…'s opened on that Goal with
      no other file to choose, answers them by the case's own ids.
      `af-session` runs it as a command (`instantiate`), so `propose` takes
      it. Refused, the document as it was: a branch with no notation
      (AF-EDIT-123), no Goal to hang it from, or a fork on the way up
      below the Goal (AF-EDIT-124), a branch the rest of the case names,
      something on one of its lines among them (AF-EDIT-125; since #962 the
      assurance claim points on its lines go with it, and into each
      instance, as W108 says, and a context on a line stays refused), and
      whatever Use pattern… refuses of it, the move taken back with the use.
      Proved on the 99-command argument drawn in a case
      (`pattern.sacm.xmi`, #670), instantiated with a list of commands and
      written and read back strictly with no diagnostic. The pattern
      package's name and identifier (the Goal's GSN identifier, then `-2`
      and on where one is taken), its version `1`, the Goal offered, the
      Goal's own context left with it unless it is notation, and the moved
      elements keeping their ids are the builder's choice, proposed with
      T10. The security case itself (`docs/assurance/security-1-0.sacm`) was
      generated until 30 December 2026 (SR14); drawing its 99 commands as a
      pattern and instantiating it is G6 of the pattern plan.
      Tested in `af-gsn`, `af-session`, `af-api` and
      `ui/e2e/instantiate.spec.ts` (Chromium).

## Out of scope

| Left out | Why |
|---|---|
| A template argument delivered with instantiation data, and the instantiation data reference symbol (§1:3.5, Table 1:3-3) | Gap row 17: no carrier for the data. Item 7 of [the direction](#the-direction-approved); TP16 |
| Telling a case that a pattern it used has changed, and applying it again | Item 7 of [the direction](#the-direction-approved). Needs a comparison of two versions: [a plan of its own](pattern-updates.md), proposed |
| A pattern referenced as an outside file | TP14. The modular plan's cases split across files (MX10) come first |
| Patterns made from a branch of a case | §1:3.4.4 names "the abstraction of a successfully presented argument" as a motivation; a command of its own, after T6 |
| A pattern that uses another pattern | Its parameters and copies need rules of their own |
| Away elements in a pattern, and the module interface of §1:3.5.3 | The modular plan's M1 to M4 first |
| Writing GSN Metamodel or SACM 2.4 files | As the pattern plan: SACM 2.3 only |
| Patterns published by others shipped with the application | Their text is someone else's; the user's own library holds them |

## Open questions

- **Angle brackets.** Figure 2:8-1 writes parameters as `<software Y>`.
  Whether a pattern written so by another tool should be offered a repair
  that rewrites its tokens to braces.
- **Short forms for identifiers.** Table 2:8-1 gives each value a short form
  (`[BrkCtrl]`) that Figure 2:8-2's identifiers use. Whether TP13 (b) is
  wanted as an option of the dialog.
- **Values in two languages.** A statement in English and Japanese gets the
  same value in both, as TP11 asks one value. Whether a parameter should
  take a value per language.
- **Suggestions from the glossary.** A parameter with a category (TP7) could
  offer the case's terms of that category as values.
- **Adding beside support already there.** TP10 builds only under a Goal
  with nothing below it.
- **SCCG's pre-checks in a pattern.** A pattern's leaves are meant to be
  developed later; whether SCCG's candidates, such as a claim with nothing
  below it, should be quiet in a pattern file as AF-GSN-011 is.
- **A carrier for instantiation data (gap row 17).** SACM can say "this
  value instantiates that parameter" without a new class: a concrete `Term`
  whose `abstractForm` is the parameter's abstract `Term` (§8.2, §10.11),
  one per value, grouped per row by a `TerminologyGroup` (§10.3). Whether
  this is the carrier to propose for §1:3.5 and for the change proposal.
- **The pattern copy and the Glossary.** A copied pattern's parameters are
  terms of the case's file (L1). TP5 makes each pattern package a scope of
  its own for matching and checks; whether the case's Glossary tab should
  list them at all.
