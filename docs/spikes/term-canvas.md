# Terms on the canvas spike: findings

**Authority: evidence.** A record of what an experiment in the application
showed on 2026-11-29. The spike code is on the local branch
`spike/term-canvas`, and is not merged.

## The question

Decision L5 of [the terminology plan](../roadmap/milestone-3-terminology.md)
says that the canvas underlines each place a statement uses a term, that
pointing at one shows the term's definition, and that a click opens the term.
Four things could not be settled on paper:

- how the underline looks in a case full of terms;
- what pointing shows, and how soon;
- what a click does to the node's selection;
- whether DATUM has what a definition shown at a point on a canvas needs.

## What was built

**The geometry, in the core.** `af-layout` gives each node the marks of its
terms (`Engine::term_marks`): for each use, its stretch of each line it is
on, with the term's id, measured as the line's text is. A use that wraps is
one mark on each line, with the same occurrence number. The wrapped lines
are the statement's own text, in order, with the spaces at breaks left out.
So each line is found in the statement after the one before, and the
wrapping did not change. The canvas draws the marks and hit-tests them, and
an SVG export can draw the same ones.

**The variants, behind a panel.** Designed with Fable 5.2:

| Setting | Variants |
|---|---|
| The underline | 1px in the text's colour, drawn as the other-package name is; the same line in the secondary text colour; only on the node under the pointer or selected |
| Pointing shows | The definition only, as plain text; a card with the name (when it differs from the text), the definition and the source; the card with the categories too |
| A click on a term | Opens it; pins the card, whose button opens it; selects the node only |
| The delay before it shows | 600 ms (DATUM's `Tooltip`), or 300 ms |

The definition was shown in a stand-in for the overlay DATUM lacks: a box
placed below the use's stretch, kept in the window.

## Findings

1. **The underline is quiet.** Chosen by the user: 1px in the secondary text
   colour. The OASC case has 260 uses, and its Strategy 34 is almost all
   terms; in the text's own colour the statement reads as a row of links.
   - The use under the pointer is drawn 2px in the text's colour, on every
     line it is on.
   - Each mark is inset 1 unit at both ends, so two terms side by side in
     Japanese read as two.
   - The other package's name keeps the text colour: it is a link, and a
     term's line says "has a definition".
   - Dashes and status colours are left for step 4's glossary problems.
2. **Pointing shows the definition only.** Chosen by the user over the two
   cards. It is plain text, as a tooltip holds, and a term with no
   definition says so. The name, source and categories are in the Glossary
   tab, a click away.
3. **A click opens the term.** Chosen by the user over pinning a card and
   over selecting the node only. It does three things:
   - selects the node, so Element Properties shows it;
   - shows the bottom dock's Glossary tab, with the term selected;
   - leaves the focus on the canvas.

   A press that moves is still a drag of the node, and Ctrl or ⌘ with a
   click opens nothing.
4. **It shows after 300 ms.** Chosen by the user over DATUM's 600 ms: the
   definition is what pointing at a term is for. It shows at once when the
   pointer moves from one term to another soon after the last one closed.
   - It stays open while the pointer is on it, and closes 200 ms after the
     pointer leaves both.
   - It closes on a press, a wheel, a change of the view or the document,
     and Escape. An Escape that closes it does nothing else.
5. **No underline, definition or click where only identifiers are drawn,
   or while a move is chosen.**
6. **DATUM has no overlay that opens at a rectangle.**
   - `Tooltip` needs a focusable element to trigger and anchor it, and
     `Popover` a button.
   - Only `ContextMenu` opens at a point, and it is a menu.
   - Raised with DATUM: a tooltip anchored at a rectangle with no trigger
     element, with its timing, and a canvas rule for text with a definition.
7. **The keyboard's route is Element Properties.** The canvas is one image to
   a screen reader, with no focus for each term. L6's list of the terms a
   node uses, each with its definition, is how a keyboard reaches them, so
   G4 builds it with the underline.
8. **The Japanese sample has no matches.** The terms of `oasc-ja.sacm.xmi`
   are English titles of standards, which its Japanese statements do not
   contain. The terms sample (`terms.sacm.xmi`) finds 危険源 and ODD in its
   Japanese text, and in English does not find ODD in ODDS.

## What follows

G4 builds the underline, the definition and the click as found here, with
L6's terms in Element Properties. Until DATUM has the anchored tooltip, the
definition is shown by a stand-in in the application, replaced when DATUM's
is there.
