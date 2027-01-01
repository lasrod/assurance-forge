# Milestone 3, step 1: terminology

**Authority: plan.** This page says what the case's glossary is in the
editor, how the terms a node's text uses are found and shown, how a term is
added as context, and in what order it is built. It is short-lived: when the
last goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

## The outcome

A case's terms are its glossary: each term with its name, the text it is
written as, its definition, its categories and where it comes from. The
glossary is a tab of the bottom dock, and terms are added, changed and
removed there. Where a node's statement uses a term, the diagram underlines
it; pointing at it shows its definition, and a click opens the term. Element
Properties lists the terms the statement uses, and a term is added to the
node as a Context in one step.

It is the first step of [milestone 3](milestone-3.md) (M1). The C++
application's capabilities AF-ENG-010 and AF-ENG-011 are the reference for
behaviour.

### Done when

1. Every `Term` and `Expression` of every `TerminologyPackage` in a file is
   listed in the Glossary tab, grouped by package; a file with none says so.
2. A term is added, changed and removed there, each one undo step, and the
   file stays valid and writes strictly. A term or a category that anything
   refers to is refused, and the refusal names what refers to it.
3. The terms a statement uses are found by the rules below, on every
   revision, in the core. The canvas underlines them, in the diagram and in
   the SVG export from one geometry; pointing at one shows its definition,
   and a click opens it. Element Properties lists them.
4. A term, a `Term` or an `Expression`, is added as context of a Goal or a
   Strategy (W5), drawn as a Context, and it reads back as a term context
   from the file alone, with no marker.
5. It works in the desktop and the web application, in English and
   Japanese, with browser tests in Chromium, Firefox and WebKit.

### Out of scope

- Undefined acronyms, duplicate definitions and the other checks of a
  glossary: they are problems, for step 4.
- Ignoring an occurrence, and the C++ application's layers of term scope
  (an ArgumentPackage cannot hold a TerminologyPackage in SACM 2.3).
- A text that is an `ExpressionLangString` edited as a term: such a text is
  shown (L8), and its edit is still refused (AF-EDIT-014).
- Plurals and stems.

## What SACM says

Read on 28 November 2026 from SACM 2.3 clauses 8.4, 10 and 11.9, and libSACM
0.4.0:

- **The model.** A `TerminologyPackage` holds `Term`s, `Expression`s,
  `Category`s and `TerminologyGroup`s. A `Term` and an `Expression` have a
  `value:String[1]` (§10.9); a `Term` may have an `externalReference` and an
  `origin` (§10.11); every term and category may name `category`s (§10.8,
  §10.9). There is no field for a definition: like every element, a term has
  a `description`.
- **Where it lives.** A `TerminologyPackage` is a root, or in an
  `AssuranceCasePackage`, another `TerminologyPackage` or an
  `ArtifactPackage`; never in an `ArgumentPackage`.
- **A text and a term.** A `LangString` may be an `ExpressionLangString`,
  whose `expression` names a `Term` or an `Expression` (§8.4), and then its
  own content should be empty. That makes a whole text the term; SACM has no
  way to say that a term occurs inside a sentence. Occurrences are derived.
- **A term as an artifact.** `TerminologyElement` is an `ArtifactElement`, so
  an `ArtifactReference` names a `Term` through
  `referencedArtifactElement:ArtifactElement[0..*]` (§11.9).
- **The samples.** Three files have terminology, all `Expression`s with an
  empty name: `sample.sacm.xmi` (2), `oasc-ja.sacm.xmi` (19) and the OASC
  case (65). None has a `Term`, a `Category` or an `ExpressionLangString`.

## Decisions

| | Decision | Why |
|---|---|---|
| L1 | The glossary is every `Term` and `Expression` of every `TerminologyPackage` in the file, grouped by package; both are "terms" below. A term is added to the package the Glossary tab has chosen (its row, or a term's in it); with several packages the add lists them, that one chosen already, and with none chosen asks which (#1602). Another is added, and each renamed, by W110 and W111. The first term added to a file with none makes a `TerminologyPackage` in the `AssuranceCasePackage`, named as the interface says ("Glossary", 用語集), which the frontend sends with the command | Decided by the user on 28 November 2026. Real files keep several (the OASC case: core terms and standards), and a term put in the wrong one changes the case's structure unasked. The core sends no sentences: a new package's name comes from the frontend, as a confidence argument's does (W34) |
| L2 | A term is shown as: the **term**, the `value` that is matched, by which the list names it; its **full name**, the `name`, optional and of use for an abbreviation; its **definition**, the `description` in the interface language as T3 reads it; its **categories**; its **source**, the `externalReference`. A new term is asked for as the term and its definition, one undo step (decided by the user on 23 December 2026, #1586; until then it was asked for as a text and a name, and the list showed the name) | The C++ application's mapping (AF-ENG-010): SACM has no definition field, and a description is where an element says what it is. The samples' empty names are common |
| L3 | A term's text is found in a statement exactly as written, case-sensitive, with no plurals or stems: as the C++ application matched. New here: the longest term is tried first, and no two occurrences overlap (the C++ application matched each term on its own, so "Safety" and "Safety Case" overlapped). A term with Han, hiragana or katakana in it matches as a substring, since Japanese has no spaces between words. Any other term matches only where the characters on either side are not letters, digits, `_` or combining marks, Han, hiragana and katakana counting as none of them, so a Latin term is found inside Japanese text. A term of more than 1,000 characters is kept, shown and written as any other, but not looked for in texts, so none of its uses is marked or listed (26 December 2026) | Decided by the user on 28 November 2026: exact matching, as the C++ application did. A false match in a safety argument is worse than a missed one; the per-term rule makes a mixed term such as "ISO 26262準拠" a substring |
| L4 | The occurrences are derived in the core at every revision, as the problem list is: for each node, the ranges of its statement and the term each names. The frontend never searches text | The core sends codes and positions, not sentences; the C++ application kept a cache that went stale until a restart |
| L5 | The canvas underlines each occurrence, in a node's statement and in a module's description in the architecture view (#1586), in the diagram and the SVG export, from the geometry `af-layout` makes (one renderer): 1px in the secondary text colour, the one under the pointer 2px in the text's colour. Pointing at an occurrence shows the term's definition, as plain text, after 300 ms; a click selects the node and shows the term in the Glossary tab, the focus staying on the canvas | Decided by the user on 28 November 2026, as the C++ application did it; the details chosen by the user on 29 November 2026 from [the spike](../spikes/term-canvas.md) |
| L6 | Element Properties lists the terms a node's statement uses, each with its definition, and offers **Add as Context** for each | The property panel is where an element's details are read |
| L7 | A term added as context is an `ArtifactReference` whose `referencedArtifactElement` is the term, joined to the node by an `AssertedContext`, as W5 joins a Context to a Goal or a Strategy. Its own name and description are left empty: while they are, it is drawn with the term's name (or its value, when it has none) and the term's definition, so a term renamed or redefined is shown as it is now. An `ArtifactReference` is read as a term context only when it is drawn as a Context (R1, R10) and its `referencedArtifactElement` is exactly one id, of a `Term` or an `Expression`, with no `href` (T4). Each text is the term's on its own: a name of its own still shows the term's definition (decided by the user on 29 November 2026) | Decided by the user on 28 November 2026 for this step. A `TerminologyElement` is an `ArtifactElement`, which §11.9 lets an `ArtifactReference` name: standard SACM, with no marker, where the C++ application marked it with a description. A copied name would go stale when the term is renamed. An `ArtifactReference` that is evidence, or names other artifacts as well, is not a term context |
| L8 | A statement that is an `ExpressionLangString` shows the `value` of the term it names | T3 today shows nothing for one with empty content, as §8.4 asks it to be |
| L9 | A term or a category is not removed while anything refers to it, by any reference libSACM knows (an `ExpressionLangString`, a term context, another term's `origin`, an `Expression`'s `element`, a group's member, a `category`, a citation): the refusal names what refers to it | "Never silently change an argument": a text, a context or a group pointing at nothing says something else. libSACM's reference index finds every one, where a list kept here would miss some |
| L10 | The Glossary tab is one tree: a glossary, its categories, each with its terms, then the terms in none, all in the file's order. A term in several categories is under each, and counted once in the glossary. A category of another glossary is said beside the term. A term added with a category selected goes in that category, which the dialog says, in one undo step | One tree, and both adds always shown: decided by the user on 25 December 2026 (#1657). The one undo step: approved by the user the same day, as a term's definition is (L2). The rest was suggested in the issue and built so. It is in place of a list of terms and one of categories to switch between: a category is there to organize the terms |

L7 to L9 are written as rows of the mapping record, with their evidence, in
the goals that build them.

## The pieces

| Piece | Where |
|---|---|
| The glossary, the occurrences and their rules | `af-gsn`, or a crate of its own if it grows (`af-terms`) |
| The commands: add, change and remove a term or a category; add a term as context | `af-gsn` (`commands`), `af-session` |
| The underline in the geometry | `af-layout`, the canvas and the SVG export |
| The contract and the two shells | `af-api`, `af-wasm`, `af-desktop` |
| The Glossary tab, Element Properties' terms, the canvas's pointer and click, both languages | `ui/` |
| A sample with terms, categories, definitions, sources, a term context and an `ExpressionLangString` | `testdata/sacm/` |

## The goals

- [x] **G1.** Reading the glossary and the occurrences (L1 to L4, L8), with a
      new sample, and the contract. The stale note in `testdata/sacm/README.md`
      that libSACM cannot read terminology packages goes.
- [x] **G2.** The Glossary tab in the bottom dock, and adding, changing and
      removing terms and categories (L2, L9), both languages, browser tests.
      Written as W40 to W43 of the mapping record, with the codes
      AF-TERM-001 to 011. A new term is always a `Term`; two terms written
      alike, or two categories of a package named alike, are refused.
- [x] **G3.** A spike: the underline, the pointer's definition and the click
      on the canvas (L5), including whether DATUM has what a definition shown
      at a point on a canvas needs. The findings are in
      [`docs/spikes/term-canvas.md`](../spikes/term-canvas.md). DATUM has no
      tooltip that opens at a rectangle, which has been raised with DATUM.
- [x] **G4.** The underline, definition and click as the spike decided, and
      the terms in Element Properties (L5, L6). The definition is shown by a
      stand-in until DATUM's tooltip is there (`ui/src/design/AnchoredTooltip.tsx`).
      Element Properties lists each term once, in the order the statement
      first uses it, with its whole definition; a term there opens it in the
      Glossary tab with the focus on it, the way a keyboard reaches a term.
- [x] **G5.** Adding a term as context (L7), with its mapping row and its
      evidence: T4 and W44 of the mapping record, with SACM 2.3 §11.9, §10.2
      and §11.16 and GSN v3 §1:2.3.5. Element Properties offers Add as
      Context for each term of a Goal's or a Strategy's statement; the node
      stays selected, the new Context is shown, and the focus moves to its
      link. A term context's own name and description stay empty, each
      showing the term's until one of its own is typed.
