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
   file stays valid and writes strictly. A term that something refers to is
   not removed without saying what.
3. The terms a statement uses are found by the rules below, on every
   revision, in the core. The canvas underlines them, in the diagram and in
   the SVG export from one geometry; pointing at one shows its definition,
   and a click opens it. Element Properties lists them.
4. A term is added as context of a Goal, a Strategy or another node that
   takes context, drawn as a Context, and it reads back as a term context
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
| L1 | The glossary is every `Term` and `Expression` of every `TerminologyPackage` in the file, grouped by package. The first term added to a file with none makes a `TerminologyPackage` named "Glossary" in the `AssuranceCasePackage` | Decided by the user on 28 November 2026. Real files keep several (the OASC case: core terms and standards) |
| L2 | A term is shown as: its **name**; its **text**, the `value` that is matched; its **definition**, the `description` in the interface language as T3 reads it; its **categories**; its **source**, the `externalReference`. A term with an empty name is shown by its value | The C++ application's mapping (AF-ENG-010): SACM has no definition field, and a description is where an element says what it is. The samples' empty names are common |
| L3 | A term's text is found in a statement exactly as written: case-sensitive, the longest first, no two overlapping. Latin text matches at Unicode word boundaries; text with no word boundaries, such as Japanese, matches as a substring. No plurals or stems | Decided by the user on 28 November 2026, as the C++ application matched. A false match in a safety argument is worse than a missed one |
| L4 | The occurrences are derived in the core at every revision, as the problem list is: for each node, the ranges of its statement and the term each names. The frontend never searches text | The core sends codes and positions, not sentences; the C++ application kept a cache that went stale until a restart |
| L5 | The canvas underlines each occurrence, in the diagram and the SVG export, from the geometry `af-layout` makes (one renderer). Pointing at an occurrence shows the term's definition; a click opens the term in the Glossary tab and Element Properties | Decided by the user on 28 November 2026, as the C++ application did it |
| L6 | Element Properties lists the terms a node's statement uses, each with its definition, and offers **Add as Context** for each | The property panel is where an element's details are read |
| L7 | A term added as context is an `ArtifactReference`, named as the term, whose `referencedArtifactElement` is the `Term`, joined to the node by an `AssertedContext` (W4 to W7). It is drawn as a Context (R10), with the term's definition as its statement while it has no description of its own. It is read as a term context from that reference alone | Decided by the user on 28 November 2026 for this step. §11.9 lets an `ArtifactReference` name any `ArtifactElement`, a `Term` among them: standard SACM, with no marker, where the C++ application marked it with a description |
| L8 | A statement that is an `ExpressionLangString` shows the `value` of the term it names | T3 today shows nothing for one with empty content, as §8.4 asks it to be |
| L9 | A term that something refers to, an `ExpressionLangString`, a term context or another term's `origin`, is not removed: the refusal names what refers to it | "Never silently change an argument": a term context without its term, or a text pointing at nothing, says something else |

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

- [ ] **G1.** Reading the glossary and the occurrences (L1 to L4, L8), with a
      new sample, and the contract. The stale note in `testdata/sacm/README.md`
      that libSACM cannot read terminology packages goes.
- [ ] **G2.** The Glossary tab in the bottom dock, and adding, changing and
      removing terms and categories (L2, L9), both languages, browser tests.
- [ ] **G3.** A spike: the underline, the pointer's definition and the click
      on the canvas (L5), including whether DATUM has what a definition shown
      at a point on a canvas needs.
- [ ] **G4.** The underline, definition and click as the spike decides, and
      the terms in Element Properties (L5, L6).
- [ ] **G5.** Adding a term as context (L7), with its mapping row and its
      evidence.
