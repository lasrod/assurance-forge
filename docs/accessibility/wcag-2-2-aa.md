# WCAG 2.2 Level AA: the assessment

This page assesses Assurance Forge's interface against
[WCAG 2.2](https://www.w3.org/TR/WCAG22/) at Level AA. It goes success
criterion by success criterion and gives each a verdict, its evidence and,
for each gap, an issue. It is the first written assessment. It answers
OpenSSF silver's `accessibility_best_practices`
([the badge answers](../security/openssf-best-practices.md#silver)) and is
part of #1019.

This is a self-assessment, not a conformance claim. The interface does not
conform to Level AA yet: one criterion is supported in part, and its
gap has an issue.

| Verdict | Criteria |
|---|---|
| Supports | 42 |
| Partially supports | 1 |
| Does not support | 0 |
| Not applicable | 12 |

The 55 criteria are WCAG 2.2's Level A and AA ones. 4.1.1 Parsing was
removed in WCAG 2.2 and is listed without a verdict.

## What was checked, and how

The assessment was made on **15 December 2026, on commit `7639723e`**,
with DATUM 0.4.0. An agent, DATUM's accessibility auditor, drove the
web application with Playwright 1.61 in headless Chromium, against the
development server (`pnpm --dir ui dev`). It read the source where the
behaviour was not visible. The maintainer's agent wrote the verdicts from
its report.

**Cases.** Four were used:
- `sacm_example_core_argument.sacm.xmi`,
- `open-autonomy-safety-case.updated.v2.sacm.xmi` (88 nodes),
- `oasc-ja.sacm.xmi`, a case in Japanese,
- the interface in Japanese (`&lang=ja`).

**Workflows.** The checks covered:
- opening a case from the welcome page,
- the menu bar and the canvas's context menu,
- the Argument Navigator and the canvas by keyboard,
- selecting and editing an element in Element Properties, including a refused ID,
- the Problems list and the Review tab,
- the Glossary, Evidence, Guidelines and Patterns tabs,
- the Agents dialog and the Export SVG dialog,
- moving a node by keyboard alone.

**axe-core 4.14.1.** It ran with the tags `wcag2a`, `wcag2aa`, `wcag21a`,
`wcag21aa` and `wcag22aa`:
- on the welcome page, a case open, an element selected and a refused ID,
- on the Problems list and the Review tab,
- on the other tabs,
- on each menu open, the Agents dialog, the Export SVG dialog and the reviewer-name dialog,
- on the large case and the Japanese case,
- in the light and the dark theme where this table says so.

**Emulated.** These were emulated, not set in a real browser or system:
- the light and the dark theme,
- forced colours (`forcedColors: 'active'`),
- reduced motion,
- viewports of 640×512 and 320×256, which is 1280×1024 at 200% and at 400%,
- root text at 200%,
- the WCAG text-spacing overrides.

**Measured.** Contrast was measured from the computed tokens and from the
canvas's pixels. Target sizes were measured from every interactive
element's box.

**Tests as evidence.** The browser tests in `ui/e2e/` that run in CI are
cited by file and title. They run in Chromium on every pull request, and
in Chromium, Firefox and WebKit on `main`.

**What was not checked:**

- **No screen reader.** Nothing was run with NVDA, JAWS or VoiceOver. What
  this page says is "read" or "announced" is inferred from the accessibility
  tree and from the status region's changes, not heard. An automated or
  code-read check is not a screen-reader test.
- Only Chromium was used for the assessment, except where an e2e test runs
  in all three browsers.
- The desktop application was not assessed, and neither was the production
  build. Both run the same interface; WebView2 and WebKitGTK were not
  tried.
- No touch device was used.
- The browser's own zoom and text-size settings were not tried; zoom was
  emulated with the viewport. Windows High Contrast was not tried; forced
  colours were emulated.
- Headless Chromium hides scrollbars, so whether they can be seen was not
  judged.
- These were not exercised:
    - the pattern editor,
    - proposals and findings with content,
    - DATUM's Notice and the consequence popovers,
    - the Import, Linked Files and website-export dialogs,
    - Connect… by keyboard, and the splitter's keys,
    - every hover and pressed state's contrast.
- axe did not run on the Edit and File menus in the dark theme, on the
  unsaved-changes dialog, or on the proposal and finding dialogs.

## axe-core

No violations were found in these states, in both themes where shown:

| State | Themes |
|---|---|
| Welcome page | light, dark |
| Case open | light, dark |
| Element selected, ID refused | light |
| Problems list | light, dark |
| Review tab | light, dark |
| Glossary, Evidence, Guidelines and Patterns tabs | light |
| View menu | light, dark |
| Agents dialog | light, dark |
| Export SVG dialog | light, dark |
| Reviewer-name dialog | light |
| Large case open | light |
| Japanese case, element selected; Japanese interface | light |

`color-contrast` passed in every one of them.

One rule failed, in menus: `label-content-name-mismatch`, rated serious.
It flags five items, seven times: Undo and Redo in the Edit menu, Open… and
Save in the File menu (flagged again with its Export submenu open), and
Remove in the canvas's menu. Each item's accessible name is its label, and its shortcut
is visible beside it, outside the name. This is judged not a 2.5.3 failure
(below), and is filed with DATUM as lasrod/datum-ui#241. Select Line in the canvas's
menu (#1291), added after that run, shows its shortcut the same way.

axe left four rules for review; `target-size` has left none since #1292, and `aria-prohibited-attr` none since #1298:

| Rule | Where | Reviewed under |
|---|---|---|
| `target-size` | 4 to 29 nodes in every state with a case open; none since #1292 | 2.5.8 |
| `aria-prohibited-attr` | 1 node, the SCCG role in Element Properties; none since #1298 | 1.3.1 |
| `aria-valid-attr-value` | `aria-level` above 6, on the large case's deep rows | A valid ARIA value; no gap |
| `form-field-multiple-labels` | 1 node, in the Agents dialog | lasrod/datum-ui#242 |

## The canvas

The canvas draws the argument as a GSN diagram. It is a graphical
argument, and its content is also available as text and controls in four
places:

- the **Argument Navigator**, a tree of the nodes with their names and
  identifiers;
- **Element Properties**, which gives the selected node's type, marks and
  text;
- the **Problems** list;
- the **Claims and evidence** grid, which is off by default.

The status line says what each edit did.

What the canvas offers by keyboard (#1293):
- Tab gives it focus, with a ring at its edge while no node is active.
- The arrow keys move from node to node in the Navigator's order: ↓ and ↑
  to the next and previous row, → to the first row under it, ← to the row
  it is under; Home and End; typing goes to the next node whose text or
  identifier begins with what was typed. The selection follows, the view
  keeps the node in sight, and DATUM's focus ring is drawn around it.
- Enter goes to the active node's first field in Element Properties.
- + and − zoom; Shift+1 fits the case, Shift+2 the selection, and Shift+0
  shows it at actual size.
- Delete removes the selected element.
- Shift+F10 or the context-menu key opens the selected element's menu.
- F8 swaps the case's two languages, in the diagram, the Navigator and the
  panels together (#1690), from any of them and from a field, whose text is
  applied first and in which the focus stays, in the other language. Not
  under an open dialog or menu, nor while an input method composes. The new
  language is said in a polite live region.
- While an input method converts text, F10 leaves focus in the field.
  Even when only key code 229 identifies the conversion, Escape leaves the
  draft in place and the shortcuts for applying and saving leave it alone
  (`ime.spec.ts`).
- Help ▸ Keyboard Shortcuts… lists these keys, from the table the canvas
  answers by, with the application's (#1453).
- A node chosen in the Navigator is selected on the canvas, and Move… and
  Connect… can be finished from the target's menu.

To a screen reader the canvas's host is a `tree` named "GSN diagram",
whose active descendant is the active node's `treeitem`, with its level,
position, count, selected and expanded states and the name its Navigator
row has. The items lie over their nodes, so a magnifier can follow the
active one; only those in view, at most 300, the nearest the middle when
more are, and the active one are in the page, so the tree is never empty.

- Alt+↑ goes from the active node to the line that places its row, and
  Alt+↓ back; the node's menu offers the same as Select Line, with Alt+↑ in
  its shortcut slot (#1291). The line's item is then the active
  descendant, named by its kind and ends, for example "Supported by line,
  Goal G1 to Strategy S1", with its ACPs and ball, and the ring follows
  the line. Delete, Shift+F10 and the context-menu key act on it as on a
  line selected with a pointer. Every line drawn places exactly one row,
  so every line is reached so.
- To open an assurance claim point (ACP) on that line, press Shift+F10,
  move to **Show** followed by its label and press Enter. As a click on
  its square does, this shows the description in Element Properties or
  opens the confidence argument. In a read-only view, the line offers
  only its ACPs.

The Navigator does not reach lines yet: its Tree cannot show that a row's
line is selected (lasrod/datum-ui#257). That is a second route, for where
`aria-activedescendant` is weak, not a gap in 2.1.1.

A Navigator row's name carries what the canvas draws of its node (#1294):
its text, its kind and identifier, its marks, the line to its parent and
its errors and warnings. The
rows for 1.1.1, 1.3.1, 1.4.1, 2.1.1, 2.4.3, 2.4.7, 2.5.7, 2.5.8 and 4.1.2
say what was found for the canvas. 2.4.11 was checked by a Tab walk
through the workbench and the Navigator, not for the canvas in particular.
No screen reader has been run on the canvas's tree: `aria-activedescendant`
on a tree that is not native is known to be weak in VoiceOver with WebKit
and in Firefox with NVDA when items are drawn again.

## Criterion by criterion

| Criterion | Level | Verdict | Evidence and gaps |
|---|---|---|---|
| 1.1.1 Non-text Content | A | Supports | The canvas is a `tree` named "GSN diagram", its active node a `treeitem` named as its Navigator row is (#1293; `canvas-keyboard.spec.ts`). Its content is available as text in the Argument Navigator, Element Properties, the Problems list and the Claims and evidence grid. Icon-only buttons are named, for example "Zoom out" and "Hide case explorer". Problem icons are named "Error", "Warning" and "Information". A problem mark's tooltip says what its Problems row says. A Navigator row's name says what the diagram draws of its node: its text, its kind and identifier, its marks (undeveloped, to be supported by contract, uninstantiated, public, away from a module, defeated), the line to its parent where it is not the usual support (in its context, challenges it or the line to it, and supports for a context, assumption or justification), whether that line is defeated, and its errors and warnings, for example "SubClaim_Verification, Goal cl_sub_2, undeveloped, 1 warning" (#1294); in the tests, `navigator-names.spec.ts`. A line's item, reached by Alt+↑, is named by its kind and ends, its ACPs and its ball (#1291; `canvas-lines.spec.ts`). Not checked: architecture and module views, pattern notation. |
| 1.2.1 Audio-only and Video-only (Prerecorded) | A | Not applicable | No audio or video: none in `ui/src`, none seen. |
| 1.2.2 Captions (Prerecorded) | A | Not applicable | No audio or video. |
| 1.2.3 Audio Description or Media Alternative (Prerecorded) | A | Not applicable | No audio or video. |
| 1.2.4 Captions (Live) | AA | Not applicable | No audio or video. |
| 1.2.5 Audio Description (Prerecorded) | AA | Not applicable | No audio or video. |
| 1.3.1 Info and Relationships | A | Supports | Landmarks: a banner holds the menu bar, then main, a named region for each panel, and contentinfo. Panel titles are h2 headings and their sections h3. Trees, the grid, tab lists, list boxes and radio groups are named. In the tests: `landmarks.spec.ts`, "on the welcome page the menu bar is in the banner and nothing is outside a landmark (#1068)" and its case-open test; `dialog-outline.spec.ts`, "a dialog’s sections are headings one level under its title (#1146)"; `defeat-outline.spec.ts`, "the Argument Navigator marks a defeated node and names it defeated". A Navigator row's name says whether its node is in its parent's context or challenges it, whether a context, assumption or justification supports it instead, and whether the line to the parent is defeated, with its kind, marks and problems (#1294; `navigator-names.spec.ts`, `defeat-outline.spec.ts`). Each value Element Properties shows read only (Type, Identifier, Module, Pattern, Term, Multiplicity and the rest) is a group named by its label, as are the Glossary's Uses, Categories and Kind, and the SCCG role is read after its name (#1298; `editing.spec.ts`, `element-guidelines.spec.ts`). The canvas exposes the argument's structure as the Navigator does: a `tree` of the outline's rows, each with its level, position and count, the active one named with its relation to its parent (#1293; `canvas-keyboard.spec.ts`, "the canvas is a tree of the argument’s rows, its active node named as the Navigator names its row"). Not checked: with a screen reader. |
| 1.3.2 Meaningful Sequence | A | Supports | The reading order and the Tab order follow the visual order: menu bar, Case Explorer, Navigator, canvas toolbar, canvas, Element Properties, the lower dock, status bar. |
| 1.3.3 Sensory Characteristics | A | Supports | No instruction relies on shape, position or sound. |
| 1.3.4 Orientation | AA | Supports | No orientation is locked (CSS and code read). It works at 320×256. Portrait was not emulated. |
| 1.3.5 Identify Input Purpose | AA | Supports | The one field that asks for the user's own information, Edit ▸ Your name for reviews…, sets `autocomplete="name"` (`ui/src/review/ReviewerDialog.tsx`; #1297, `review.spec.ts`). |
| 1.4.1 Use of Color | A | Supports | Error and warning marks differ by shape as well as colour. The status bar has a glyph and words ("1 error, 1 warning"). Problems rows begin with "Error" or "Warning". Links are underlined. A selected Navigator row has an edge bar. On the canvas a selected node's outline is doubled, a second 1px line 1px inside the 1px outline (DATUM decisions/0023 point 3, #1391; a 2px outline from #1296 before), in the light and dark themes as in forced colours (`Highlight`), besides its colour and fill: a difference of pattern, which reads in greyscale, each line and the ground between whole device pixels at ratios 1, 1.5 and 2 (`pixel-snap.spec.ts`), seen in screenshots at 125%, ratios 1 and 2, light, dark and emulated forced colours. The outline keeps the node's shape, place and footprint, so it adds no GSN mark and moves nothing; the interactive diagram an export makes draws it the same. While a move is chosen, the node moved keeps the plain outline (doubled in forced colours), so the places it may go (2px, 3px under the pointer) stay the heavier, and the rest of the diagram is faint. A selected line is 2.5px against a plain line's 1px, and keeps its dashes and arrowhead: heavier than DATUM's 1px for lines, a departure recorded with DATUM (datum-ui#290), since a line has no inside to double. A choice node, GSN pattern notation, is a solid diamond in its outline's colour, on which neither a heavier outline nor a line inside would show: selected, the second 1px line of its doubled outline goes 1px outside it, in every colour scheme, clipped clear of its "1 of 3" label (DATUM decisions/0023 point 2 of #290, #1425, seen in screenshots at ratios 1, 1.25, 1.5 and 2, light and dark; a 2px ring from #1353 before). The ring is drawn only while the choice is selected and never exported, so it is no GSN mark; it is not a hollow diamond, GSN's undeveloped decorator, which is a separate small mark below a node. Before #1296 a selected node differed by colour only: its fill was 1.24:1 against the unselected fill, and its outline 1.69:1 (light) or 1.19:1 (dark) against a normal line. In the tests: `draw.test.ts`, "double the selected node's outline in normal colours too, not by its colour alone (WCAG 1.4.1, #1296, #1391)", "doubles a selected outline as DATUM does…" and "marks the selected line by colour and weight, and the hovered one by weight"; `draw.test.ts`, "draws its second selected line 1px outside it…" and `choice.spec.ts`, "a selected choice has a second line outside it…" (#1353, #1425). Not checked: proposed and requested marks. |
| 1.4.2 Audio Control | A | Not applicable | No audio. |
| 1.4.3 Contrast (Minimum) | AA | Supports | axe's `color-contrast` passed in every state of the axe table, in the themes it lists for each. Canvas text, from its palette: <ul><li>node text 17.2:1 light and 14.1:1 dark;</li><li>identifiers 7.0:1 and 7.5:1;</li><li>secondary text 5.8:1 and 9.2:1;</li><li>text on the selected fill 13.8:1 and 11.4:1.</li></ul> In the tests: `checking-note.spec.ts`, what is being checked can be read in each theme (WCAG 1.4.3). Not checked: every hover and pressed state, Japanese text on the canvas in the dark theme. |
| 1.4.4 Resize Text | AA | Supports | At 640×512, which is 200% of 1280×1024, the side panels become tabs below the canvas and nothing is lost. With the root text at 200% at 1440×900 the panels reflow and nothing is clipped. The canvas zooms from 10% to 400%. The browser's own text-only zoom was not tried. |
| 1.4.5 Images of Text | AA | Supports | Node text is drawn on a canvas but follows the theme, forced colours and the canvas's zoom. The same text is real text in the Navigator and Element Properties. This is a judgement: an auditor could treat the canvas text as an image of text, and the text alternatives are then what meets it. The brand mark is a logo. |
| 1.4.10 Reflow | AA | Supports | At 320×256 nothing scrolls sideways (the page's width is 320), and every view stacks in the lower dock. The workspace scrolls vertically, and with the wheel the File menu's list and the Agents dialog scroll until their last items and Close are reached. The canvas is two-dimensional content, which the criterion exempts. In the tests: `build-label.spec.ts`, "in a window too narrow for both, the build goes under the menus, whole"; `workspace.spec.ts`, the side panels as tabs at the medium width. The Review tab's list and detail keep a height of 10rem there, under its bar, and the dock scrolls to them: `no-longer-applies.spec.ts`, "in a narrow dock", at 320×640. Not checked: every dialog at 320px, the Review tab's other forms. |
| 1.4.11 Non-text Contrast | AA | Supports | Measured: <ul><li>the focus ring 6.1–7.3:1 light and 8.9–14.1:1 dark, on every surface; on the canvas's ground 6.3:1 and 14.5:1, and its 3px gap of ground keeps it apart from a selected node's outline or line (#1293);</li><li>control boundaries (`line.control`) 3.75:1 and 4.30:1;</li><li>canvas outlines and connectors 8.4:1 and 7.6:1;</li><li>the selected outline against the ground 4.9:1 and 9.0:1;</li><li>error and warning marks 5.2–12.1:1.</li></ul> Not checked: problem-filter toggles, checkboxes and radios in every state. |
| 1.4.12 Text Spacing | AA | Supports | With line height 1.5, letter spacing 0.12em, word spacing 0.16em and paragraph spacing 2em, no text in the interface was clipped: the workspace, a menu, the Agents dialog. Canvas text is not markup and is outside this criterion; under these overrides it runs past its node's outline. |
| 1.4.13 Content on Hover or Focus | AA | Supports | Icon-button tooltips appear on hover and on focus. They stay while the pointer is on them, and Escape dismisses them. A problem mark's tooltip can be hovered too, and Escape dismisses it. The browser's own `title` tooltips on truncated tree labels are mouse-only; the full name is in each row's accessible name and in Element Properties. |
| 2.1.1 Keyboard | A | Supports | **What works.** <ul><li>The menu bar: arrows, Home, End, letters, submenus, Escape.</li><li>The tree: arrows, Home, End; → opens or goes to the first child, ← closes or goes to the parent.</li><li>The canvas: the arrow keys, Home, End and typing over its nodes in the Navigator's order, Enter to Element Properties, + and −, Delete, Shift+F10 and the context-menu key (#1293); Alt+↑ to the line that places the active node's row and Alt+↓ back, or Select Line in the node's menu, then Delete, Shift+F10 and the context-menu key on the line (#1291).</li><li>Dialogs, tabs and the grid.</li><li>A move by keyboard alone: Move…, choose the target in the Navigator, then Shift+F10 on the canvas, then "Move here".</li></ul> **In the tests:** <ul><li>`menu.spec.ts`, "the menu bar is a menu bar: File, Edit and View, moved between by the arrow keys";</li><li>`editing.spec.ts`, "Shift+F10 opens the selected node’s menu from the keyboard, and Enter adds the first kind", and its tests of the context-menu key and of a line's menu;</li><li>`away-add.spec.ts`, "with the keyboard alone, every module is chosen, then a row, and Enter adds it";</li><li>`welcome.spec.ts`, "the arrows, Home and End move through the recent files and open none (#1066)";</li><li>`evidence.spec.ts`, "Enter on a row puts the focus in its location, ready to type";</li><li>`canvas-keyboard.spec.ts`, "the arrow keys walk the rows in the Navigator’s order, ← to the parent, → to the first child, Home and End", and its tests of typing, Enter and Delete on a node's second row;</li><li>`canvas-lines.spec.ts`, "Alt+↑ goes from the active node to the line that places its row, named, with the ring; Alt+↓ goes back", and its tests of Select Line and of Shift+F10 and Delete on a line.</li></ul> **To improve:** the Navigator does not reach lines (lasrod/datum-ui#257). `acps.spec.ts` opens an ACP's description and confidence argument from the keyboard. **Not checked:** Connect… by keyboard, the splitter's keys, editing ACPs and balls, the pattern editor. |
| 2.1.2 No Keyboard Trap | A | Supports | Tab leaves the canvas, the tree, the toolbar and the grid. A modal dialog keeps focus inside it on purpose (14 stops in the Agents dialog), and Escape closes it. |
| 2.1.4 Character Key Shortcuts | A | Supports | Every global shortcut uses Ctrl or ⌘, or is a function key, which types no character: F3 (the next result of Find, #1918), F6 (a notice), F8 (the case's other language, #1690) and F10 (the menu bar) (`ui/src/shell/shortcuts.ts`, `App.tsx`). Single keys and Shift with a digit act only while the canvas or the tree has focus: + and −, Shift+1 (fit), Shift+2 (fit the selection), Shift+0 (actual size), Escape, Delete and Backspace, and typeahead. The criterion exempts that. The canvas declares `aria-keyshortcuts`. |
| 2.2.1 Timing Adjustable | A | Supports | One time limit was found: af-mcp holds a web pairing code for 10 minutes after the agent is given it (`CODE_LIFETIME`, `crates/af-mcp/src/web.rs`). It does not limit the user: the page keeps its code and dials af-mcp every 2 seconds, so pairing completes within seconds of the code being given, and if the hold has lapsed the page says so and the same code is given again ("give your agent this code again"), which is a simple action without a limit. DATUM's messages do not time out. No other limit was found in the code or seen. Pairing was not exercised live. |
| 2.2.2 Pause, Stop, Hide | A | Supports | Nothing moves on its own. The spinner and the progress bar run only while work runs. The splash's fade is skipped under reduced motion (`StartupSplash.tsx`), and DATUM sets its motion to none under `prefers-reduced-motion`. The spinner still turns under reduced motion, slowed; that is allowed. |
| 2.3.1 Three Flashes or Below Threshold | A | Supports | Nothing flashes. The only animations are the spinner and the progress bar. The splash was not analysed frame by frame. |
| 2.4.1 Bypass Blocks | A | Supports | Landmarks and named regions with headings (`landmarks.spec.ts`). There is no skip link; about two Tab stops come before the panels. |
| 2.4.2 Page Titled | A | Supports | The title is "Assurance Forge" on the welcome page, and "*file* – Assurance Forge" with a case open, in both languages. |
| 2.4.3 Focus Order | A | Supports | The order is logical (1.3.2). Escape from a dialog gives focus back to what opened it, as from the Agents and Export dialogs. The context menu gives focus back to the canvas. After Delete, focus stays on the canvas. In the tests: <ul><li>`dialog-focus.spec.ts`, its eleven tests, for example "opened from a row’s menu, a dialog gives the focus back to the row: by keyboard and mouse, on Escape, Cancel and success";</li><li>`workspace.spec.ts`, "a resize that makes the side panels tabs keeps the focus on the navigator row, its tab chosen";</li><li>`challenge-round.spec.ts`, a challenge ended by keyboard leaves focus on what is still there (#1043);</li><li>the unit tests `ProblemsPanel.focus.test.tsx`, `ReviewPanel.focus.test.tsx`, `LinkedFilesDialog.focus.test.tsx` and `design/returnFocus.test.tsx`.</li></ul> Not checked: focus after accepting or rejecting a proposal. |
| 2.4.4 Link Purpose (In Context) | A | Supports | Links say where they lead, for example "33 guidelines", and an address. The Guidelines panel's external links were not read one by one. |
| 2.4.5 Multiple Ways | AA | Not applicable | The interface is one application, not a set of pages. |
| 2.4.6 Headings and Labels | AA | Supports | Panel titles, section headings and field labels say what they hold ("ID", "Name", "Description", "Your name"). |
| 2.4.7 Focus Visible | AA | Supports | A 2px focus ring shows on every control. That includes the menu bar, buttons, tree rows (a ring with the selection's tint), splitters, dock tabs, status-bar buttons and dialog controls. It shows in the light and dark themes and in forced colours. The canvas shows a ring around itself. In the tests: `interaction.spec.ts`, "Keys: a click gives the canvas focus without a ring, so its keys work; Tab shows the ring". With a node active by keyboard, the canvas draws DATUM's focus ring around it instead: 2px, 3px clear of its shape and following it at every zoom, in `CanvasText` in forced colours, so it differs from the selection's doubled 1px `Highlight` outline by pattern as well as colour (DATUM decisions/0023 point 5) (#1293; `canvas-keyboard.spec.ts`, "the active node’s focus ring shows after a key, not after a click alone"). The ring starts clear of a proposal's or a review request's outline, and is drawn beneath the lines, so arrowheads stay whole. Where the active node is out of view, after a zoom or a pan, the ring is at the canvas's edge instead, so the focus is never unseen (`canvas-keyboard.spec.ts`, "with the active node out of view, the ring is at the canvas’s edge, so the focus is never unseen"). With a line active, the ring is a 2px band 3px clear of each side of the line, along its route and beneath the diagram, in forced colours too (#1291; `draw.test.ts`, `canvas-lines.spec.ts`). Not checked: the ring snapped to device pixels; at 100% it can blur across two. |
| 2.4.11 Focus Not Obscured (Minimum) | AA | Supports | A 24-stop Tab walk and 60 arrow steps in the 88-node Navigator were checked. The focused element was always inside its scroller and uncovered. In the tests: `agents.spec.ts`, "the notice takes no focus, F6 goes to its actions and back, and Escape there dismisses it". Not checked: a Notice or popover raised over focus, Element Properties with long content. |
| 2.5.1 Pointer Gestures | A | Supports | Pinch zoom also has the + and − buttons, the zoom field and keys. No gesture follows a path. No touch device was used. |
| 2.5.2 Pointer Cancellation | A | Supports | The canvas selects on release. A drag is given up with Escape or by dropping it back on the node. In the tests: `drag.spec.ts`, "Escape gives the drag up, and the rest of the press does nothing", "a drop on nothing, or back on the node, changes nothing". |
| 2.5.3 Label in Name | A | Supports | Every `aria-label` on a control with visible text contains that text. axe's `label-content-name-mismatch` flags seven menu items whose visible shortcut is outside their name. That is judged not a failure here: the label is the visible name, and the shortcut is a hint beside it. It is filed with DATUM (lasrod/datum-ui#241), which also proposes `aria-keyshortcuts`. The comment in `ui/e2e/menu.spec.ts` that says the name includes the shortcut is out of date. |
| 2.5.4 Motion Actuation | A | Not applicable | Nothing responds to motion. |
| 2.5.7 Dragging Movements | AA | Supports | Every dragging movement has a way that needs no drag: <ul><li>Panning: a touchpad's scroll, Shift and a mouse's wheel (sideways; the wheel alone zooms, #1303), Fit, the zoom, and choosing a node in the Navigator, which brings it into view.</li><li>Moving a node: Move…, then a click.</li><li>Connecting: Connect…, then a click.</li><li>Moving a challenge: Move…, then a click on a line.</li><li>Sizing a panel: View ▸ Panel Sizes…, whose buttons make each open panel smaller or larger (#1295).</li></ul> In the tests: `move.spec.ts`, "Move… then a click on a goal moves the node under it" and "the menu of a place moves the node there"; `connect.spec.ts`, "Connect… then a click on a goal puts the node under it too"; `challenge.spec.ts`, "Move… then a click on a line moves the challenge there, without a drag"; `panel-sizes.spec.ts`, "a click makes a dock larger or smaller, a stacked panel too, and the size is kept". |
| 2.5.8 Target Size (Minimum) | AA | Partially supports | Menu items, tree rows, list options and table rows are 24px high, as the controls are, and touch (#1292, decided on 15 December 2026: 24px rows, the text unchanged). A (?) is a 24×24 target, placed clear of the control under its label. Measured over every interactive element's box after #1292, in the light and dark themes and in Japanese: with a case open, the Problems, Review, Evidence, Glossary, Guidelines and Patterns tabs, the File menu and its Export submenu, the canvas's menu, Element Properties for each kind of node, and the Agents, Export SVG and add-away dialogs. Every target is 24×24 or passes the spacing exception, except in the gap below and the splitters. Before #1292, 14 of 19 undersized targets failed with a case open and 9 of 12 with the File menu open. axe's `target-size` leaves nothing for review, but it misses the gap. The test below checks the light theme in English, without the add-away dialog; the dark theme, Japanese and the add-away dialog were measured by script. In the tests: `target-size.spec.ts`, "menu items, tree rows, list options and table rows are at least 24px high (WCAG 2.5.8, #1292)" and "every target in the panels, menus and dialogs is 24px or clear of its neighbours, the splitters aside (#1295)". The 8px splitters fail the spacing exception where two meet; their equivalent, View ▸ Panel Sizes…, has buttons of 24×24px (#1295). **Gap:** <ul><li>A segment of a segmented choice is 23px, 1px less than its box. That passes on one row, but where a choice wraps onto two rows the segments touch and fail the spacing exception: Export SVG's What to draw in Japanese, or in English with a package chosen (lasrod/datum-ui#246).</li></ul> On the canvas a node's target grows and shrinks with the zoom, and can be under 24px zoomed out; its equivalent, the Navigator row, is 24px. |
| 3.1.1 Language of Page | A | Supports | `<html lang="en">`, and `lang="ja"` in Japanese. |
| 3.1.2 Language of Parts | AA | Supports | A case's text carries its own language: in the Navigator, Element Properties and the lists. Text with no stated language is read as English and has `lang="en"` (#1307); a term's text, in no language, has `lang=""`. In the tests: `languages.spec.ts`, "each list gives a name or statement its own language: the Navigator, the Case Explorer, the Evidence tab and the Review tab", and "the Claims and evidence tab and a proposal in the Review tab give each text its own language". The diagram's items give a node's text its own language where it is not the interface's (#1690, `language-key.spec.ts`). Not checked: case text quoted in the Problems list. |
| 3.2.1 On Focus | A | Supports | Focus alone opens and changes nothing. A (?) toggletip opens on a press. |
| 3.2.2 On Input | A | Supports | Choosing in the tree updates Element Properties, which is not a change of context. The theme and the language change only on a menu choice. A recent file opens on Enter, not on an arrow (`welcome.spec.ts`, #1066). |
| 3.2.3 Consistent Navigation | AA | Not applicable | One application, not a set of pages. Within it, one menu bar and the same order of docks are seen in every state. |
| 3.2.4 Consistent Identification | AA | Not applicable | One application, not a set of pages. Within it, the same function has the same name: Undo in the Edit menu and in the status bar, and "Hide *panel*" on every panel. |
| 3.2.6 Consistent Help | A | Not applicable | One application, not a set of pages. Help is given in place, behind (?). |
| 3.3.1 Error Identification | A | Supports | A refused edit is said in text, in the status region, with an error glyph. Examples: "Another element of this module has that ID." and "An ID cannot be empty.". In the tests: `dialog-actions.spec.ts`, "a refusal at a field gives the field the focus"; `finding-refusal.spec.ts`. In Element Properties a refused ID, name or statement stays in its field, as does a refused name, text or definition in the Glossary: it is marked `aria-invalid` and has the reason under it as its description, "Error: …" (#1300). It is there again, marked, when the field was away and is shown again. Before another file takes the case's place, one question asks about it, and **Go back** gives its field the focus (#1775). Escape puts the text back; changing it clears the error. The refusal is said once: by the field, or by the status line where the field cannot say it (its section closed, its panel gone, the text typed over since, or a name with a language left with Tab). In the tests: `editing.spec.ts`, "Element Properties changes an element’s ID, name and description…"; `identifiers.spec.ts`; `refused-text.spec.ts`; `typed-text.spec.ts`, "prose refused, and then the panel closes…". |
| 3.3.2 Labels or Instructions | A | Supports | Every field has a label and, where needed, a description, for example "Enter applies, Escape cancels.". The move banner's (?) names the keyboard's way, and the connect banner has **Choose from list…** (#1299, #1324). |
| 3.3.3 Error Suggestion | AA | Supports | A refusal says why, and so what would be accepted. A refused text in Element Properties or the Glossary is kept in its field with the reason beside it, to be corrected rather than typed again (#1300, #1775). In the tests: `refused-text.spec.ts`. |
| 3.3.4 Error Prevention (Legal, Financial, Data) | AA | Supports | Every edit can be undone, with Ctrl+Z or the status bar's Undo. Closing unsaved work asks first. Not checked: Save over a file in the desktop application. |
| 3.3.7 Redundant Entry | A | Supports | Nothing is asked twice in a process. The reviewer's name is asked once. |
| 3.3.8 Accessible Authentication (Minimum) | AA | Not applicable | There is no login. The web pairing code is shown with a Copy button (`agent-setup.spec.ts`, "the pairing code’s Copy is named for what it copies, and a copy that fails is said (#1121)"). Pairing was not exercised live. |
| 4.1.1 Parsing | A | — | Obsolete: removed in WCAG 2.2, and always satisfied for HTML. |
| 4.1.2 Name, Role, Value | A | Supports | DATUM's controls expose their roles and states: <ul><li>menu bar, menu, and menu items with `aria-checked`;</li><li>tree and tree items with level, position, expanded and selected;</li><li>tab lists, the grid, list boxes, named separators;</li><li>filters with `aria-pressed`, Hide and Show with `aria-expanded`;</li><li>modal dialogs named by their headings;</li><li>the canvas's host as a `tree`, its active node by `aria-activedescendant` as a `treeitem` with level, position, count, selected and expanded, and its keys in `aria-keyshortcuts` (#1293); an active line as a `treeitem` in its row's place, named by its kind and ends (#1291).</li></ul> In the tests: `canvas-keyboard.spec.ts` and `canvas-lines.spec.ts`, and axe finds nothing on the canvas with a node or a line active. Not checked: with a screen reader. |
| 4.1.3 Status Messages | AA | Supports | One status region, in the status bar from the start, says what happened. Examples: "Name changed.", "Undone.", "Solution ev_1 removed.", and refusals. In the tests: <ul><li>`one-voice.spec.ts`, "a removal said at the node and in the status line is announced once" and "an edit no popup says is announced by the status line";</li><li>`agent-setup.spec.ts`, "a Copy’s result is shown beside it in the dialog and said once, copied or not (#1133)";</li><li>`welcome.spec.ts`, "Clear recent files by the keyboard leaves focus on Open, and says the list is cleared (#1065)".</li><li>`language-key.spec.ts`, "F8 on the diagram swaps the diagram, the Navigator and the panels, and back, with the node selected and the zoom kept": the language now shown, in a region of its own (#1690).</li></ul> This is inferred from the regions' changes; it was not heard. |

## Themes, forced colours and motion

- **Both themes.** axe found no contrast failure in the states and themes
  of the axe table; some states were run in the light theme only. The measured ratios are in 1.4.3 and 1.4.11.
- **Forced colours.** These stay visible in forced colours:
    - a selected tree row keeps its bar, in `Highlight`;
    - the selected node on the canvas takes a 2px `Highlight` outline, as
      heavy as in the themes (#1296);
    - focus rings and control boundaries;
    - unavailable menu items, in `GrayText`;
    - problem marks, which keep their shapes.
- **Reduced motion.** DATUM's transitions and the splash's fade are
  removed. The spinner still turns, slowed.

## The gaps

| Issue | Criterion | Milestone | Where |
|---|---|---|---|
| lasrod/datum-ui#241 A menu item's shortcut is outside its name, not in `aria-keyshortcuts` | 2.5.3 (axe) | — | DATUM |
| lasrod/datum-ui#242 `QuantityField` takes no toggletip, so a second label is added | 1.3.1 (axe) | — | DATUM |
| lasrod/datum-ui#246 A segment is 1px short of its box, so a wrapped choice fails | 2.5.8 | — | DATUM |
| lasrod/datum-ui#247 `SegmentedControl` takes no toggletip; the (?)'s hang over a control assumes a 16px line | 2.5.8 (stand-ins) | — | DATUM |
| lasrod/datum-ui#257 A Tree row's line cannot be selected, so the Navigator does not reach lines | 2.1.1 (a second route) | — | DATUM |

lasrod/datum-ui#246 is the gap of 2.5.8, the one criterion not fully
supported. #1295, the gap of 2.5.7, is fixed, and so are #1299 and #1300,
which improved criteria that are supported. lasrod/datum-ui#241 and
lasrod/datum-ui#242
are axe findings judged not to be failures; lasrod/datum-ui#247 would let
Assurance Forge drop the stand-ins that place a (?) over a segmented
choice.

## Next time

Repeat this assessment before each release that changes the interface, and
before 1.0 once the 1.0 issues above are closed. Add a run with a screen
reader: NVDA with Firefox or Chrome on Windows, and VoiceOver with Safari
on macOS. Also check the desktop application in WebView2.
