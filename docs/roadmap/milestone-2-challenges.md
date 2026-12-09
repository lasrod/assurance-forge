# Milestone 2, step 6: challenges

**Authority: plan.** This page says what adding and moving a challenge is,
how it is checked, and in what order it is built. It is short-lived: when the
last goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

## The outcome

An argument records what speaks against it as well as what supports it. A
Goal, an Assumption, a Justification, a Solution, a Context, a Strategy or a
line is challenged by a new counter-Goal or a new piece of counter-evidence,
from its menu. A challenge is moved to challenge something else, by the menu
and by dragging it, onto a node or onto a line.

Challenges have been read and drawn since 21 November 2026 (E5 in
[the mapping record](../standards/sacm-gsn-mapping.md)): a dashed line with
an open arrowhead, at what is challenged, with the challenger beside it.
Nothing could add, change or remove one. It is the sixth step of milestone 2
(Edit) in the [Phase 0 release plan](rust-rebuild-phase-0.md#releases), and
the first half of "assurance claim points and challenges"; ACPs are the next
step.

### Done when

1. A challenge is added to each kind of node and line that may be challenged,
   as a counter-Goal or as counter-evidence, and the file stays valid, reads
   back with the challenge drawn, and writes strictly. Each is one undo step.
2. Counter-evidence is drawn as a Solution, in files the editor writes and in
   files it reads.
3. What may not be challenged, or may not challenge, is not offered, and says
   why where it is asked for.
4. A challenger is moved to challenge another node or line, by the menu and by
   a drag, including a drop on a line. The challenge keeps its relationship
   and what is under the challenger.
5. A line has a menu, from a right-click and from the keyboard.
6. It works in the desktop and the web application, in English and Japanese,
   with browser tests in Chromium, Firefox and WebKit.

### Out of scope

The defeated decorator and the in-doubt state (decided 27 November 2026:
SACM 2.3 can hold defeat only on a Claim or a relationship, on a Claim it
takes the slot that tells a Goal from an Assumption, and SACM24-12 proposes
removing it; it is decided on its own once challenges can be tried). The
challenges are built, and the defeated decorator is now planned in
[Defeat](#defeat-decided) below, decided on 5 December 2026.
Assurance claim points (the next step). A challenge of something in another
argument package (modules). Removing a challenge line alone: a challenge goes
with its challenger, as a removal already takes it (W18).

## Decisions

| | Decision | Why |
|---|---|---|
| C1 | A counter-Goal is a new `Claim` and an `AssertedInference` with `isCounter` from it to what is challenged; counter-evidence is a new `ArtifactReference` and an `AssertedEvidence` with `isCounter`. Each is one `sacm::edit::batch` | `isCounter` is what carries a challenge in SACM (gap row 4, E5). The GSN Metamodel v2.2 forbids it (`self.isCounter = false`, Figure 2), and the project follows GSN v3, which requires challenges, and records the gap |
| C2 | Counter-evidence is drawn as a Solution: an `ArtifactReference` that is the source of a counter `AssertedEvidence` and is not otherwise reached is a Solution, not neutral (R11 changes) | Decided by the user on 27 November 2026. GSN v3's Dialectic Extension expresses counter-evidence by a Solution, and the C++ application drew it so (GSN3-DIA-002). R11 left it undecided |
| C3 | A challenge is offered from the node's menu and the line's menu: **Add Counter Goal** and **Add Counter Evidence** (renamed after the first screenshots, as GSN v3 names them). The new challenger is selected, with its name ready to type (G3) | The menu is where the diagram is edited (step 1). A way that needs no drag (WCAG 2.5.7) |
| C4 | A line takes a menu, as a node does: a right-click on it, or the menu key with it selected | A line is what a challenge of an inference points at; until now nothing was added to a line |

Decided in G1, with the evidence in
[the mapping record](../standards/sacm-gsn-mapping.md#adding-a-challenge):

- **What may be challenged (W29).** A Goal, an Assumption, a Justification,
  a Solution and a Context node; a `SupportedBy`, `InContextOf` or challenge
  line. A Strategy is challenged through the one inference it is the
  `reasoning` of, which E5 draws at the Strategy (GSN v3 §1:6.3.12). A
  neutral node or line is not.
- **Only a relationship's first line is challenged (W29, AF-EDIT-027).**
  Found in G2: a premise's line under a Strategy is part of one inference,
  and a challenge of it was drawn on the line into the Strategy, not on the
  line chosen. Such a line says why and points to the first line or the
  Strategy.
- **What challenges (W30).** A counter goal or counter evidence: a Goal or a
  Solution, GSN v3's "dialectic uses of the following core elements" (§1:6.2.2;
  AF-EDIT-026 otherwise). The menu says **Add Counter Goal** and **Add Counter
  Evidence**.
- **The challenge (W31).** The challenger is made as an add makes a node, in
  the package of what is challenged, numbered `CG1`, `CG2`… or `CSn1`,
  `CSn2`…, as the standard's dialectic figures number them (asked for by the
  user on 27 November 2026, after the first screenshots).
- **Counter-evidence is a Solution (R9).** R11 no longer makes it neutral.

Decided in G3 and G4, from [the spike](../spikes/challenge-move.md):

- **How a challenger is moved (W32).** Its counter relationship gets a new
  target (`SetReferences`), with W25's guards, and what is under the
  challenger comes with it. This lifts AF-EDIT-017 for a node that challenges
  one thing. It is moved by the menu's Move… and by a drag, onto a node or a
  line, never to the top level (AF-EDIT-028).
- **While it is dragged**, every line it may go to is marked, and the one
  under the pointer is drawn heavier.
- **After Add Counter Goal or Add Counter Evidence**, the new node's name is
  ready to type.

### For the next step: the ACP identifier

Read on 27 November 2026, for the step after this one. GSN Metamodel v2.2 has
no ACP class, strikes `metaClaim` out and forbids tagged values, so it gives no
carrier for an ACP's identifier. GSN v3 does not need one: "The {ACP
identifier} may be a reference to a goal, a section in a document, or other
form of unique reference that can be followed by the reader of the argument"
(§1:5.3.2), with the module alongside, as `ACP1[Confidence]`, when the
argument is in another module (§1:5.2.3). An ACP labelled with the identifier
of its `metaClaim` goal is therefore the standard's own option, and writes
nothing new. The same section puts ACPs on `SupportedBy` and `InContextOf`
lines and on elements that reference an artefact (a Solution, a Context), and
calls an ACP on one line below a Strategy "ambiguous" (§1:5.3.3).

## Trying it out

As the move was, the hand-held part is tried in the application before it is
designed. A spike on a local branch puts variants behind a panel:

- **Moving a challenge by dragging.** The challenger dragged onto a node or a
  line (the drop on a line that step 4 left for challenges), with the places
  it may go marked as the move marks them.
- **What follows an add.** The new challenger selected with its text ready to
  type, or only selected.

The findings, and what was chosen, are in
[`docs/spikes/challenge-move.md`](../spikes/challenge-move.md).

## The pieces

| Piece | Where |
|---|---|
| The rules and the SACM operations | `af-gsn` (`commands`), with R11's change in `view` |
| The commands, each one revision and one undo step | `af-session` |
| The contract and the two shells | `af-api`, `af-wasm`, `af-desktop` |
| The menus of nodes and lines, the status, both languages | `ui/` |

## The goals

- [x] **G1.** The rules and the commands in the core: adding a challenge, and
      counter-evidence drawn as a Solution, with tests. The decisions above
      recorded with their evidence.
- [x] **G2.** The menus: a line's menu, and the two challenge items on nodes
      and lines, in both languages, with browser tests.
- [x] **G3.** The spike: moving a challenge by dragging, and what follows an
      add.
- [x] **G4.** Moving a challenger, by the menu and by the drag as chosen,
      with browser tests.

## Defeat (decided)

**Authority: plan, decided on 5 December 2026.** Each decision says who settled it: **the standard** (cited), or **decided by the user** (on its own, or with the other decisions of 5 December 2026 accepted as a set). The user
decided DF2, the carrier of defeat on a Claim, on its own, and accepted the
rest as a set the same day. The mappings are in the
[mapping record](../standards/sacm-gsn-mapping.md#defeat-defeated-and-a-tag-for-what-it-replaced-decided-2026-12-05);
G5 replaced R7 and E5a on 9 December 2026.

Tracked with the [GSN coverage inventory](gsn-coverage.md) (gap rows 1 and
2 of the [gap report](../standards/sacm-gsn-metamodel-gaps.md)). Defeat on a
Strategy, a Solution or a Context is blocked (gap row 3) and is not planned
here: see the inventory's "Blocked by SACM 2.3".

### The need

The challenges are built, and defeat is what a challenge ends in when it
succeeds. Until G5 a Claim declared `defeated` was drawn neutral with
AF-VIEW-002 (R7), and a defeated relationship neutral with AF-VIEW-011
(E5a). Since G5 both are drawn as what they are, with the cross. Nothing
sets either yet. The C++ application did not build it either (AF-DIA-005).

### What the standards say

Read on 5 December 2026 from GSN v3 (May 2021), SACM 2.3 (`formal/23-05-08`)
and the SACM 2.4 beta 1 metamodel (`ptc/26-05-28`).

- **A status, assigned.** "GSN defines a status that may be assigned to
  elements and relationships: Defeated" (§1:6.2.4). It is drawn as "a cross
  ('X') superimposed on a GSN element" and "can be applied to any of the GSN
  elements" (Table 1:6-1); on a relationship, "a cross ('X') superimposed on
  a GSN relationship … can be applied to any of the GSN relationships"
  (Table 1:6-2), challenges included.
- **It follows a challenge.** "The challenge made by the evidence … is valid
  and the claim presented in goal G1 is defeated. The defeat is depicted by
  the defeated decorator, which is applied to indicate that goal G1 is no
  longer valid" (§1:6.3.7); the same for a SupportedBy relationship
  (§1:6.3.11) and for the Strategy inserted to challenge an inference with
  several premises (§1:6.3.12). A challenge that is not resolved leaves the
  target "in doubt" (§1:6.3.8), which is no status of its own.
- **SACM 2.3.** `defeated` is a literal of `AssertionDeclaration`: "the
  Assertion is defeated by counter-evidence and/or argumentation" (§11.8).
  A Claim (§11.11) and every `AssertedRelationship` take it; Annex C draws a
  defeated Claim (Figure C10) and a defeated inference, evidence and context
  (C18, C26, C34). The declaration is one slot, which also tells a Goal
  (`asserted`, `needsSupport`) from an Assumption (`assumed`) and a
  Justification (`axiomatic`) (mapping record, "`undeveloped` occupies the
  declaration").
- **SACM 2.4 beta 1** drops `defeated` (and `needsSupport` and `asCited`):
  its `AssertionDeclarationKind` is `asserted`, `assumed`, `axiomatic` and
  `byRule`. Defeat moves to `Argument::ArgumentConcept.isDefeated : Boolean`,
  with a `defeationMechanism`, on every argument element. So SACM24-12 is
  being resolved as the gap report asked (remedy 6), and a carrier chosen now
  moves to `isDefeated` with the move to 2.4.
- **`asCited`** (§11.8): a citation's declaration "should be transitively
  derived" from the cited Assertion's, so an away goal of a defeated goal is
  defeated with it.

### Decisions

| | Question | Options | Recommended | Who | Why |
|---|---|---|---|---|---|
| DF1 | **Defeat of a relationship** | (a) `defeated` on the `AssertedRelationship` the line is drawn for, and, as DF2 does for a Claim, the tag `assuranceForge.gsn.declaration` recording the declaration it replaced (`asserted`, `needsSupport`, `assumed`, `axiomatic`, `asCited`); Clear Defeat restores it and removes the tag; (b) `defeated` alone; (c) refused on a relationship declared anything but `asserted` | (a) | **The standard** for `defeated` (SACM 2.3 §11.8, Annex C18, C26, C34; GSN v3 Table 1:6-2), recorded in the mapping record with DF2; **decided by the user on 5 December 2026 (accepted as a set)** for the tag, following DF2 | E6 draws a relationship declared `needsSupport`, `assumed`, `axiomatic` or `asCited` as an ordinary line with AF-VIEW-008, so it can be defeated. GSN draws nothing for those declarations, but SACM holds them: (b) would lose one that Clear Defeat could not restore. (c) would refuse a defeat GSN allows on a line it draws. (a) is DF2's rule, so one tag means the same on a Claim and on a relationship. Another SACM tool reads the defeat |
| DF2 | **Defeat of a Goal, an Assumption or a Justification** | (a) `defeated` on the Claim, and a tag `assuranceForge.gsn.declaration` holding the declaration it replaced (`asserted`, `needsSupport`, `assumed`, `axiomatic`); (b) the declaration left as it is, and a tag `assuranceForge.gsn.defeated` = `true`; (c) nothing until SACM 2.4's `isDefeated` | (a), decided | **Decided by the user on 5 December 2026** (Q-DF2 below) | (a) is SACM 2.3's own carrier, which another tool reads as defeat (Figure C10); the tag keeps what the declaration said, so the kind and the undeveloped mark survive and clearing the defeat restores them. The cost: a tool that ignores the tag sees a defeated Claim of no kind. (b) keeps the kind for every tool, but no other tool sees the defeat. (c) waits on a beta. Either (a) or (b) moves to `isDefeated` mechanically with 2.4 |
| DF3 | **Reading a defeated Claim** (R7's replacement) | With the DF2 tag, or a type R1 records: drawn as that declaration or type would draw it (R2 to R5), with the cross. Without either: neutral with the cross, AF-VIEW-002 narrowed to "defeated, kind unknown" | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | Principle 1 of the reading rules: a Claim's shape comes from what it declares, never from how it is reached. The cross is known; the kind is not |
| DF4 | **Reading a defeated relationship** (E5a's replacement) | The edges E1 to E4 (or E5 for a challenge) would give, drawn as they are, with a cross on the first edge, clear of an ACP's square and a multiplicity ball. AF-VIEW-011 retired | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | A relationship through a Strategy is one inference, challenged and given its ACP on its first edge (E5, E11, §1:5.3.3, §1:6.3.12); its cross goes there too |
| DF5 | **What may be marked** | A node drawn as a Goal, an Assumption or a Justification, a counter goal included; a line drawn as SupportedBy, InContextOf or a challenge, on its first edge (W29's rule). Not an away element, which shows the cited element's defeat (DF7); not a neutral node, a placeholder (R16) or an ACP description (R17); not a Strategy, a Solution or a Context (gap row 3) | As listed | **The standard** for the kinds (Tables 1:6-1, 1:6-2) and SACM for the blocked ones; **decided by the user on 5 December 2026 (accepted as a set)** for the rest | The menu offers it where SACM 2.3 can hold it, and says why elsewhere, as AF-EDIT-030 does for an ACP on a Solution |
| DF6 | **Only after a challenge** | (a) offered only on a node or line that a challenge targets; a file's defeated element that no challenge targets is a warning in the problem list; (b) offered anywhere | (a) | **Decided by the user on 5 December 2026 (accepted as a set)** | §1:6.3.7 and §1:6.3.11: defeat is the outcome of a valid challenge. SACM §11.8: "defeated by counter-evidence and/or argumentation". The warning keeps a file from another tool readable |
| DF7 | **An away element of a defeated element** | Shows the cross, as it shows the cited goal's undeveloped mark (R19, confirmed 4 December 2026); is not defeated on its own | As listed | **The standard**: `asCited`, SACM §11.8 | Its declaration is `asCited`, the slot DF2 would need; and its state is the cited element's by definition |
| DF8 | **The undeveloped mark of a defeated goal** | Drawn with the cross when DF2's tag says `needsSupport`. Setting or clearing the mark, and any command that writes the declaration (W11, W26), is refused on a defeated goal with a code; the defeat is cleared first. | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | One slot, one meaning at a time; the tag is not a second place to edit |
| DF9 | **What follows from a defeat** | (a) nothing drawn beyond the cross; (b) the conclusions above a defeated element or line marked as well | (a) | **Decided by the user on 5 December 2026 (accepted as a set)** | GSN draws the decorator where it is applied, and defines no propagation; §1:6.3.4 warns that the impact of a defeat placed on the wrong aspect "will be unclear" |
| DF10 | **What an agent and review see** | `element` gets `defeated`; the outline marks it; Mark Defeated and Clear Defeat reach `propose`; each new code gets its meaning in `af_agent::meanings`. The claims register shows it. A defeated node is still reviewed | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | MF15: an agent reads what the diagram shows |

### Decided by the user

**Q-DF2. Where a defeated Goal, Assumption or Justification keeps its kind.**
Decided on 5 December 2026: **(a)**.
SACM 2.3 has one declaration slot: setting it to `defeated` erases whether
the Claim was a Goal, an Assumption or a Justification, and whether it was
undeveloped. SACM 2.4 beta 1 moves defeat to a flag of its own.

- (a) **Recommended.** `defeated`, and a tag recording what it replaced.
  Other SACM 2.3 tools see the defeat; only ours see the kind.
- (b) The declaration kept, and a tag saying defeated. Every tool sees the
  kind; only ours see the defeat.
- (c) Wait for SACM 2.4 and build nothing now.

### The goals

- [x] **G5.** Reading and drawing (DF3, DF4, DF7): the cross on nodes and
      lines in `af-layout`'s one geometry; R7 and E5a replaced in the
      mapping record; a fixture with each case, and the gallery's.
      Built 9 December 2026: `testdata/sacm/defeat.sacm.xmi`, checked by
      `af_layout::check` (a cross over each defeated node, one on each
      defeated relationship's first edge, clear of its ACP and ball).
      DF8's refusals came with it (AF-EDIT-116), as drawing a defeated
      Claim as a Goal offered the commands that would overwrite its
      declaration.
- [x] **G6.** Mark Defeated and Clear Defeat from a node's and a line's
      menu (DF1, DF2, DF5, DF6, DF8), one undo step each, with every
      refusal leaving the document as it was and a write read back
      strictly; the W rows. Both languages, browser tests.
      Built 9 December 2026: W87 and W88 in the mapping record,
      `commands::set_defeated` and `defeat_change`, the session's
      `setDefeated`, which `propose` takes (DF10's commands; the rest of
      DF10 stays with G8). Refused with AF-EDIT-117 (DF5), AF-EDIT-118
      (DF6) and AF-EDIT-119, the last for a defeat that records no
      declaration it replaced, which the plan does not settle: proposed,
      not decided.
- [x] **G7.** The warning of DF6 in the problem list, with its requirement.
      Built 9 December 2026: AF-GSN-034, a GSN warning under GSN3-DIA-007,
      once per defeated node and then once per defeated line that no
      challenge targets, nor one of an away element repeating it, asked as
      Mark Defeated asks it (`wellformed`, `commands::challenged`). An away
      element is not reported (DF7); a defeated Claim of no known kind is.
      No repair is offered. Its words in both languages, the fixture's
      seven (`testdata/sacm/defeat.sacm.xmi`), and a browser test of the
      Problems panel. The requirement, and reporting a neutral node, are
      proposed, not decided.
- [x] **G8.** What an agent and review see (DF10).
      Built 9 December 2026. af-mcp's `element` says `defeated` of the
      node, of each line and of every node it names; `argument_tree`'s rows
      say it of their node and, as `line_defeated`, of the line that puts
      them under the row above;
      `review_request` marks a requested node that is defeated. A defeated
      node keeps its profile and is reviewed: its packet says so beside the
      node, with the defeat of the line to its one parent, and its lists mark a defeated element and a defeated line, the
      evidence path going through no defeated line, as EV.1 does not (V34,
      proposed). The claims register (Claims and evidence) says and marks
      whether a pairing's relationship and its claim are defeated (V5). The
      Argument Navigator marks a defeated node with the cross and says
      "defeated" to a screen reader, in English and Japanese; the
      interactive page's Navigator says the word. No new code. Mark Defeated and Clear Defeat reached
      `propose` with G6.
