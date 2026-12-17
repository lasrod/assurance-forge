# Milestone 1, step 2: the problem list

**Authority: plan.** This page says what the Problems panel lists, how each
problem is found and shown, and in what order it is built. It is short-lived:
when the last goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

## The outcome

The Problems panel lists what is wrong with the open case, and the status bar
counts it. Four things are listed:

- what libSACM reported reading the file;
- what libSACM's validation finds in the document;
- where the argument breaks GSN's rules;
- what the diagram does not draw.

The list follows every edit. Choosing a problem selects the element it is
about and shows it on the canvas.

It is the step [the diagram](milestone-1-diagram.md) left for later ("The
problem list in the bottom panel: load diagnostics, well-formedness, cycles"),
taken now because editing can leave an argument that breaks GSN's rules with
nothing to say so.

The C++ application's panel (capabilities AF-METH-001, 008 and 010) is the
reference for behaviour:

- what it checked;
- its severities;
- its requirement ids;
- that choosing a row selects the element.

Two of its lessons are taken. Content whose GSN meaning is undecidable is not
reported, because a false structural error is worse than a missing one. A
problem names the element once, not once per relationship.

### Done when

1. Each GSN check reports a fixture built to break it, with the element ids it
   names. The same check stays silent on every sample that does not break it.
   A check that never fires on any input is not counted as tested.
2. Every sample's list is the same on each derivation, follows an edit and its
   undo, and is ordered as P6 says.
3. The panel lists the problems in English and Japanese. Choosing one selects
   its element and shows it. The status bar's counts open the panel. Both
   shells, with browser tests in Chromium, Firefox and WebKit.

### Out of scope

- Marks on the diagram's nodes, and filters (the attention model).
- Repairing a problem from the list (milestone 2's defect repair).
- Dismissing a problem.
- Argument-quality prompts, such as an unsupported Goal without the
  undeveloped decorator.
- Modules and away elements, which are not drawn yet.
- Wording all of libSACM's roughly 200 diagnostic templates.

## Decisions

| | Decision | Why |
|---|---|---|
| P1 | Four sources make one list, each problem tagged with its source. **Read**: what libSACM's strict read reported, kept from the open until the next open, since it describes the file as read. **SACM**: libSACM's `validate`, at every revision. **GSN**: `af-gsn`'s well-formedness checks (P2), at every revision. **Diagram**: the view's `AF-VIEW-*` codes, at every revision, as information; the editor's own placeholder (R16) is not listed | The C++ application never listed libSACM's diagnostics. They describe the file the user is about to save, so they belong here. Validation and the view cost under a millisecond on the largest sample, so the list is derived at every revision |
| P2 | The GSN checks of this step, each with the GSN v3 requirement it enforces: see the table below | GSN3-VAL-001: a reader can take a problem back to the standard |
| P3 | **Not reported**: a node under more than one parent (shared support). GSN3-CORE-014 makes a structured argument a directed acyclic support graph, not a tree. Also not reported: anything at a neutral node, whose GSN type the file leaves unknown; the view already says so with its own code. A cycle is the exception: support in a circle establishes nothing, whatever its nodes are | A false structural error is worse than a missing one (the C++ application's lesson) |
| P4 | A cycle is reported once per set of nodes that support each other in a circle (a strongly connected part of the `SupportedBy` graph), naming them in document order. An element that supports itself is a cycle of one. `InContextOf` and challenges are not followed | Every elementary cycle can be exponentially many. The set is what the user has to break. Context and challenges point backwards without being support (AF-METH-008) |
| P5 | A problem is a code with its arguments, and the SACM ids it is about, each with its identifier when it is drawn. The frontend words it in English and Japanese. A libSACM code with no words of its own yet is worded as a refusal is: a general sentence, the arguments that name what is wrong, and its code | The core sends codes, not sentences. libSACM's English message is a sentence, so it is not sent |
| P6 | Order: errors, then warnings, then information. Within each: GSN, SACM, read, diagram. Within a source, in the order found (document order) | The structural defects the user can act on come first |
| P7 | The panel is a DATUM `ListBox`. Each row is a severity mark, the message, and the code with its requirement as meta. Choosing a row selects the first element it names and shows it on the canvas. The panel's title carries the count, "Problems (3)", on its tab and its rail | The C++ application selected and centred the element. A list gives the keyboard and one tab stop |
| P8 | While a file is open, the status bar shows the errors and warnings. Choosing them opens the Problems panel. The open's status line counts the same list | One count, the list's, everywhere |

### The GSN checks (P2)

| Code | Severity | Requirement | The argument breaks it when |
|---|---|---|---|
| AF-GSN-001 | Error | GSN3-CORE-014 | Nodes support each other in a circle (P4) |
| AF-GSN-002 | Error | GSN3-CORE-015 | A Solution, Context, Assumption or Justification is supported (`SupportedBy` from it) |
| AF-GSN-003 | Error | GSN3-CORE-015 | A Solution, Context, Assumption or Justification has context (`InContextOf` from it) |
| AF-GSN-004 | Error | GSN3-CORE-015 | A Context, Assumption or Justification supports (`SupportedBy` to it) |
| AF-GSN-005 | Error | GSN3-CORE-015 | A Goal, Strategy or Solution is given as context (`InContextOf` to it; R6) |
| AF-GSN-006 | Error | GSN3-CORE-015 | A Strategy is supported by something other than a Goal |
| AF-GSN-007 | Error | GSN3-CORE-002 | A Strategy (or a choice, R37) stands at an end of a relationship instead of as its reasoning (R8) |
| AF-GSN-008 | Warning | GSN3-CORE-002 | A Strategy (or a choice, R37) supports nothing |
| AF-GSN-009 | Error | GSN3-CORE-010 | Two or more nodes have one identifier |
| AF-GSN-010 | Warning | GSN3-CORE-009 | An undeveloped element is supported; not an away element, whose mark is the cited one's (AF-GSN-014 instead) |
| AF-GSN-011 | Info | GSN3-PAT-014 | A node is pattern notation: uninstantiated, or below a ball ([pattern plan](pattern-multiplicity.md) PT12, G4) |
| AF-GSN-012 | Warning | GSN3-PAT-001 | A ball of multiplicity or optionality is on a line to a node that is not uninstantiated (PT6, PT12) |
| AF-GSN-013 | Warning | GSN3-PAT-004 | A hollow ball has a label (PT5, PT12) |
| AF-GSN-014 | Error | GSN3-MOD-003 (an away goal's; each kind's own, 004 to 007) | A line leaves an away element outside a contract module (§1:4.3.2; [modular plan](modular-extension.md) M5) |
| AF-GSN-015 | Warning | GSN3-MOD-003 to 007, by the away element's kind | An away element's own identifier, name or statement differs from the cited element's (Table 1:4-1, MX4; M5) |
| AF-GSN-016 | Warning | GSN3-MOD-003 to 007, by the away element's kind | An away element cites an element its module's interface does not publish (§2:9.6.7, MX6 c; M7) |
| AF-GSN-017 | Error | GSN3-MOD-008 (a module reference's; a contract reference's, 009) | A line leaves a module or contract reference (Table 1:4-2; [modular plan](modular-extension.md) M8) |
| AF-GSN-018 | Error | GSN3-MOD-009 | A contract reference is given as context: Table 1:4-2 joins one by `SupportedBy` only (M8) |
| AF-GSN-019 | Error | GSN3-MOD-008 | A module reference names the module that holds it, at any depth, or one whose module references lead back to it, whose argument would support itself (§1:4.3.7; M8) |
| AF-GSN-020 | Error | GSN3-MOD-013 | A goal to be supported by contract is supported in its own module (§1:4.3.2; M9) |
| AF-GSN-021 | Error | GSN3-MOD-008 (a module reference's; a contract reference's, 009) | A module or contract reference in a contract module (Table 1:4-1; [contracts plan](modular-contracts.md) K1, CA7) |
| AF-GSN-022 | Error | GSN3-MOD-013 | A goal in a contract module marked to be supported by contract (Table 1:4-1; K1, CA7) |
| AF-GSN-023 | Error | GSN3-MOD-012 | An element of a contract module that an interface publishes (§1:4.7.3; K1, CA7) |
| AF-GSN-024 | Warning | GSN3-MOD-003 to 007, by the away element's kind | An away element in a contract module cites what no participant publishes, in place of AF-GSN-016 (§1:4.7.3; K1, CA6) |
| AF-GSN-025 | Error | GSN3-MOD-014 | Support goes round in a circle through an away element, a module or contract reference, or a contract; a circle of lines alone is AF-GSN-001 (§1:4.5.2, §2:9.4.2; K4, CA12) |
| AF-GSN-026 | Error | GSN3-MOD-014 | A goal a contract module's top away goal cites is supported in its own module, by anything but a contract reference naming that contract; a top away goal with nothing under it is not counted (§1:4.3.2, §2:9.4.3; K4) |
| AF-GSN-027 | Warning | GSN3-PAT-007 | In a pattern file, a token no parameter declares (Table 1:3-2; TP5, TP8, T3) |
| AF-GSN-028 | Warning | GSN3-PAT-007 | In a pattern file, a parameter no name, statement or label uses (TP5, TP8, T3) |
| AF-GSN-029 | Warning | GSN3-PAT-001 | In a pattern file, a node that uses a token and is not uninstantiated (Table 1:3-2; TP8, T3) |
| AF-GSN-030 | Warning | GSN3-PAT-007 | In a pattern file, the top is not exactly one Goal (TP8, TP10, T3) |
| AF-GSN-031 | Warning | GSN3-PAT-009 | In a pattern file, no identifier or no version (TP3, TP8, T3) |
| AF-GSN-032 | Information | GSN3-PAT-009 | In a pattern file, no intent, applicability or consequences (§1:3.4.1, §1:3.4.9; TP8, T3) |
| AF-GSN-033 | Warning | GSN3-PAT-014 | In a case, a token its pattern declares left in an instance of a pattern element (§1:3.1.3; R36, T5) |
| AF-GSN-034 | Warning | GSN3-DIA-007 | A node or line marked defeated that no challenge targets, nor one of an away element repeating it; not an away element (§1:6.3.7, §1:6.3.11; challenges plan DF6, G7) |
| AF-GSN-035 | Warning | GSN3-ACP-005 | A line part of its own confidence argument: the Claim of an ACP on it holds its upper end, below it or through a chain of ACPs (#954; W36, AF-EDIT-034 and AF-EDIT-122 refuse to make one) |
| AF-GSN-036 | Warning | GSN3-MOD-003 to 007, by the away element's kind | An away element outside a contract module joined to nothing: no support or context line reaches it, as removing the last one leaves it (#1324) |
| AF-GSN-037 | Information | GSN3-DIA-001 | A counter goal, a Goal a challenge line leaves, with no `SupportedBy` line from it, a defeated one not counted, not marked undeveloped or to be supported by contract; not an away goal, nor a node of another package drawn here, nor a challenge settled: the counter goal defeated, or its every challenge line defeated. "The challenge is complete only once an argument to support the assertion is developed and evidenced" (§1:6.3.8). A claim so is SCCG's EV.1 pre-check's (PF6 of the [filters plan](problem-filters.md), #1329) |

- Each edge is reported for the first of AF-GSN-002 to 006 it breaks, not
  for each, so every bad premise of a relationship is named.
- AF-GSN-008 and AF-GSN-010 are warnings. An undeveloped decorator left on an
  element that is now supported is stale, not contradictory (the C++
  application's severity). A Strategy with no Goal yet is how the editor adds a
  Strategy (W2): the argument is unfinished, not wrong.

## Known limits

- A read diagnostic stays until the file is opened again, even once an edit
  has removed what it was about.
- libSACM's codes are worded by the code, not by each of its templates: the
  arguments name what is wrong.

## The pieces

| Crate or part | Adds |
|---|---|
| `af-gsn` | `wellformed::check(document, view)`: the findings of P2 to P4 |
| `af-problems` (new) | The list: the four sources made one, with severities and order (P1, P6) |
| `af-api` | The read diagnostics kept from the open; `problems()` at the revision, derived once per revision; the counts of `OpenResult`; the TypeScript bindings |
| `af-desktop`, `af-wasm` | `problems` |
| `ui/` | The panel, its count, the status bar's counts, the words in English and Japanese |

## The goals

1. **G1 Checks.** `af-gsn` and `af-problems` (done when 1).
2. **G2 Contract.** `af-api` and both shells (done when 2).
3. **G3 Interface.** The panel and the status bar (done when 3), checked in the
   running application.

All three are one pull request.
