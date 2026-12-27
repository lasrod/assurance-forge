# Less text in the interface

**Authority: plan, decided by the user on 6 December 2026** (UT1 to UT4 and UT10 one by one, the rest as a set). Written on 6 December 2026. Each decision keeps
its options and the recommended one as the record of what was chosen. The
inventory is of `ui/src` at `fce5a295`.

## The need

On 6 December 2026 the user looked at Element Properties and said:

> One thing we need to change is the amount of text that we show. For
> example, right of Undeveloped we write "Marked to be supported by
> contract: marking it undeveloped replaces that mark". Those kinds of texts
> make the software feel overwhelming. First of all, it is hard to
> understand, and it also does not say much. A better user interface uses a
> small (?) icon to show additional info, or a warning icon whose text shows
> on hover. An even better way is to just allow it to be clicked, and if the
> user clicks it, show a popup saying "Marking this undeveloped replaces the
> contract mark". … This is not the only place where we have too much text.

What the inventory below found:

- **Element Properties explains on every selection.** A supported goal, most
  goals of a case, shows a disabled Undeveloped box and "A supported Goal is
  not undeveloped." under it. An unsupported one shows "Support for this
  Goal has not been given yet." A goal to be supported by contract shows 24
  words on how the mark is set. An away element shows its rule twice.
- **Dialogs open with a paragraph.** Agents (MCP) opens with 65 words; Make
  public with 45 and ends with 22 more; the interactive export with 40 and a
  privacy note of 22; the reviewer name with 55.
- **Confirms ask before edits that Undo takes back.** Remove, Remove Line,
  Remove ACP and Make public each stop the user with a dialog whose text
  then says "Edit ▸ Undo brings it back".
- **Refusals stand on screen.** A refused Add as Context, a review paused
  while a proposal is previewed, a repair that cannot be made: each is a
  standing sentence beside a control rather than an answer when it is tried.
- **Long tooltips** in the status bar (20 to 23 words) and on buttons.

The rule this plan proposes (UT1): **no standing explanatory sentences.**
In order of preference, a text becomes:

1. **Said when the action is taken.** The action happens, and its
   consequence is said briefly then: in the status line, or in a popup at
   the control when it changed something else too (UT3). A refused action
   says why when it is tried (UT4).
2. **A toggletip.** A small (?) icon, or a warning icon for a state that
   needs attention, whose text shows on click, and on hover as well (UT2).
3. **A control whose shape explains itself**, so that no text is needed:
   two exclusive marks become one choice, a button says what it does.

Or it is deleted, when it repeats what the screen already says.

## What is out of scope

- **Content**: short labels, the case's own text, the catalogue's text (a
  guideline's short rule; a pre-check's interpretation is the one exception,
  EP19), the problem messages of the Problems panel, refusal codes' words in
  the status line. Problem and refusal messages that are clearly too long are
  listed apart, under [Too long](#too-long-problem-and-refusal-messages).
- **Words no one sees**: the accessible descriptions that are hidden. Each
  `TextProperty`'s `hint` (`fieldHint`, `statementHint`, `locationHint`,
  `versionHint`, `dateHint`, `referenceIdentifierHint`,
  `multiplicityLabelHint`, `termContextHint` and `awayReadOnlyHint` as hints)
  is a hidden `aria-describedby`; so are the tables' `actionHint`
  (`awayActionHint`, `evidenceActionHint`), the splitter's `splitterHint`
  and the interactive page's `hint`. They stay (UT6), and are shortened with
  the visible text they repeat.
- **The core's codes.** No code, argument or meaning in `af_agent::meanings`
  changes: only the interface's words and controls.

## Decisions

| | Question | Options | Recommended | Status | Why |
|---|---|---|---|---|---|
| UT1 | **The rule** | (a) No standing explanatory sentences: each becomes (1) said on action, (2) a toggletip, or (3) a control that explains itself, or is deleted; (b) a length cap only, such as 15 words, and the sentences stay; (c) one help panel or page with every explanation, and none on screen | (a) | **Decided by the user on 6 December 2026** (the request itself) | The user's own words. (b) keeps a sentence on every selection. (c) moves the text away from where the question arises |
| UT2 | **The toggletip behind a (?) icon** | (a) A Toggletip: an icon button (CircleHelp, or TriangleAlert for a warning) with an accessible name ("About Undeveloped"); click, Enter or Space opens and closes it; its text is plain, in a live region next to the button, so it is read without focus moving; Escape and a click outside close it, focus staying on the button; it also opens on hover after the tooltip delay and stays while the pointer is on it (WCAG 1.4.13: dismissable, hoverable, persistent); one open at a time; (b) DATUM's `Popover` with the icon as trigger: focus moves into a box of plain text; (c) a native `title` | (a), built in DATUM; until then a stand-in in `ui/src/design/`, as `AnchoredTooltip` was | **Decided by the user on 6 December 2026**: (a) | (b) moves focus into text that has nothing to do, and is not exported by `ui/src/design/index.ts` today. (c) cannot be reached by keyboard or touch, and is the long-tooltip problem again |
| UT3 | **Saying a consequence when an edit is made** | (a) A confirm first, with OK and Cancel; (b) the edit is made, and the status line says what it did, with an Undo button beside the message; (c) the edit is made, and the status line says it with Undo, as (b); where it changed something other than what was clicked (a mark replaced, a module narrowed, more than the element removed), a small popup at the control says that too, with Undo, and closes on Escape, on the next click elsewhere or on the next action, never on a timer | (c). Confirms stay only where Undo cannot bring it back: discarding unsaved changes, replacing an unsaved review, discarding a recovery copy, an agent's consent | **Decided by the user on 6 December 2026**: (c) | Every edit is one Undo step (ARCHITECTURE: "every change is a SACM operation"), so a confirm only slows the common case. The user's example is a popup at the control; the status line alone is far from Element Properties. No timer, so WCAG 2.2.1 is kept |
| UT4 | **How a refused action shows its reason** | (a) Disabled (`disabled`), with a (?) beside it; (b) unavailable (`aria-disabled`): it looks unavailable, stays in the Tab order and is announced as unavailable, and its reason shows on hover and focus and when it is clicked or chosen, as a toggletip at the control, as DATUM's `SegmentedControl` already does for an unavailable option; (c) fully enabled, the reason shown only once clicked | (b) | **Decided by the user on 6 December 2026**: (b) | A native disabled control is skipped by Tab, its `title` does not show in some browsers, and a screen reader user never meets it, so no one learns why. (c) offers what cannot be done. DATUM's `Button` has `unavailable` but no reason; `Checkbox` has neither |
| UT5 | **Menu notes** (DATUM's `note` on an unavailable item) | (a) Kept, as a phrase of a few words; the full reason, if any, said in the status line when the item is chosen, which needs the unavailable item to stay reachable and to report being chosen (DATUM's menu item today drops the action of an unavailable item: a stand-in in U1, and a DATUM need below); an item that can never apply in this kind of file is not offered; (b) unavailable items hidden; (c) notes dropped | (a) | **Decided by the user on 6 December 2026** (accepted as a set) | A note shows only while the menu is open and is read after the item's name; a long one fills the menu. Hiding (b) makes a command hard to find |
| UT6 | **Hidden accessible descriptions** | (a) Kept, shortened with the visible text; (b) removed | (a) | **Decided by the user on 6 December 2026** (accepted as a set) | They are not standing text, and they say how a field is applied |
| UT7 | **Undeveloped and To be supported by contract** (EP1 to EP6) | (a) One choice, "Support", in Element Properties: a segmented control of None, Undeveloped and By contract, on a goal of the module with no support of its own; By contract unavailable, with its reason, on a counter goal and in a contract module; the row not shown on a supported goal, except where the goal's mark is out of date (EP3, R1), where it stays to clear the mark; a toggletip on its legend; (b) a select of the same three; (c) two checkboxes, exclusive | (a) | **Decided by the user on 6 December 2026** (accepted as a set) | GSN makes the two exclusive (Table 1:4-1, MX18), so one choice says it without words. The marks are written as today (W26, W70); the goal's menu keeps its items |
| UT8 | **Public in Element Properties** (EP7) | (a) A Public checkbox, set and cleared there as from the node's menu, with a toggletip; (b) the label and its sentence, as now, set only from the menu | (a) | **Decided by the user on 6 December 2026** (accepted as a set) | A property that can be changed, shown as one that cannot, needs a sentence to say where it is changed |
| UT9 | **The interactive export** (X9 to X11) | (a) File ▸ Export ▸ Interactive Diagram… goes straight to saving the file, and the status line says what was written; (b) the dialog, its chooser between a file and a picture kept; (c) the chooser removed, the dialog keeping only X4's reader options (each a checkbox with a short label), and the status line saying what was written | (c) | **Decided by the user on 6 December 2026** (accepted as a set) | The chooser's second choice only hands over to Diagram as SVG…, which is beside it in the same menu. X4 (what readers can see) puts its options in this dialog, so (a) would leave them nowhere |
| UT10 | **The caution before an agent reads a case** (DAA2) | (a) Kept on screen, as one sentence with a warning icon; (b) a toggletip behind the warning icon; (c) as now, 52 words | (a) | **Decided by the user on 6 December 2026**: (a) | It is the one moment the user decides whether a case's text reaches a model (MF10, DL6), so it is not hidden; but one sentence says it |
| UT11 | **A guard against new standing text** | (a) A unit test fails on an English message over 25 words unless it is listed as content (problem, refusal, case text) with a reason; (b) review only | (a) | **Decided by the user on 6 December 2026** (accepted as a set) | The inventory grew one PR at a time; a test holds the line, as the meanings test does for codes |

## The patterns

**Toggletip (UT2).** `HelpTip` in `ui/src/design/`, DATUM's `Toggletip`
since DATUM 0.4.0-rc.3 (a stand-in before):
`<HelpTip label="About Undeveloped" text="…" />` draws a (?) button;
`tone="warning"` draws a warning icon, and its text starts with
`warningLead` ("Warning:", "注意："). Its text is one or two short
sentences in plain words; nothing interactive goes in it (a link or a button
belongs in the panel). Tested: Tab reaches it, Enter and Space toggle it,
Escape closes it and focus stays, a click outside closes it, the pointer can
move onto it, it is read by a screen reader without moving focus, and
keyboard focus alone does not open it.

**Consequence popup (UT3).** `Consequence` in `ui/src/design/`, DATUM's
`ConsequencePopover` informing since DATUM 0.4.0-rc.3 (a stand-in before):
anchored at the control that was used, non-modal, takes no focus, its text a
polite live region; one sentence and an Undo button, which F6 reaches and
leaves again; Escape, the next interaction elsewhere (a press, a key, a
wheel) or the next action closes it. The status line carries the same sentence with an
Undo button, so a keyboard user who never sees the popup reads it and can
undo from there. One voice per event (#990): the popup's sentence is said,
and the status line shows the same message without saying it again (hidden
from assistive technology for that message), since DATUM's
`ConsequencePopover` cannot show its sentence without saying it. DATUM's
`Notice` is not it: a Notice is for "something happened that the person did
not do".

**Unavailable with a reason (UT4).** DATUM's `Button` and `Checkbox`, since
DATUM 0.4.0-rc.5 (stand-ins before), take `unavailable` and `reason`:
aria-disabled, in the Tab order, the reason shown under the control on
hover, on focus and on a click or Space, which does nothing else, and given
as the control's description. A `SegmentedControl` option's `unavailable`
does the same. DATUM's `MenuItem` takes `unavailable` and `reason` (UT5): no
line under it; chosen (a click, Enter or Space) or pointed at, the reason
shows beside the menu, which stays open, and is said politely when chosen.
The status line is DATUM's `StatusBarMessage`, a polite live region with
Undo after it, and the standing states beside it (the problem counts, the
review, linked files, an agent) are DATUM's `StatusBarButton`.

**What DATUM lacks.** Named here for the DATUM maintainer; the interface
uses stand-ins in `ui/src/design/` until they come. DATUM 0.4.0-rc.3 brought
the toggletip (`Toggletip`), the popup at a control (`ConsequencePopover`)
and a toggletip beside a `Field`'s or a `Checkbox`'s label (their
`toggletip` slot), and DATUM 0.4.0-rc.5 a status message with an action
(`StatusBarMessage`) and status-bar buttons (`StatusBarButton`), a reason on
an unavailable `Button`, `Checkbox` and `MenuItem`, and a multi-line `Field`
with its label row (`FieldLabel`), and DATUM 0.4.0-rc.10 a `Dialog` described
by nothing without its `description` (lasrod/datum-ui#159), and DATUM 0.4.0 a
toggletip beside a `Dialog`'s title, outside its name and its description
(lasrod/datum-ui#95), which were on this list:

| Component | What it is | Today |
|---|---|---|
| A toggletip in a `ListBox` row | UT2 on a problem row (U8) | A row is an option, whose children a screen reader does not read as controls, and each (?) in it would be a Tab stop. Since #1398 the chosen problem's clause is behind a (?) above the list, beside its repair, and no row holds one |

DATUM 0.4.0 also has two parts the interface does not use yet: `CodeBlock`
(lasrod/datum-ui#160), for the setup of each client in Agents (MCP), which the
dialog draws as a `<pre>` that is a Tab stop named for its setup (#1140); and
a `toggletip` on `Select` (lasrod/datum-ui#96), for Module in the away dialog
(DA2), which hides the select's label and draws one of its own with the tip.

DATUM 0.4.2, which the interface takes now (#1310), keeps an external link's
arrow with the address's last character (lasrod/datum-ui#238) and breaks a
monospace read-only value as an address (lasrod/datum-ui#239), both found in
Element Properties (#1272). From 0.4.1 it opens no menu from an unavailable or
loading trigger (lasrod/datum-ui#225) and gives the focus back after a dialog
closed after awaited work (lasrod/datum-ui#226), so the module dialogs no
longer close at once for the focus, and the repair menu's items no longer say
Repairing…; they still say Checking… where a check starts while the menu is
open, which DATUM leaves open (lasrod/datum-ui#245). Its
palettes (lasrod/datum-ui#82) are not chosen here: without one DATUM keeps
its `moss` colours, and `blue`, made for Assurance Forge, waits on the
maintainer.

`ui/src/design/index.ts` does not export DATUM's `Popover` today; nothing
here needs it.

## The inventory

Each text: where it is shown (file and line in `ui/src`), its message key,
its English, when it shows, what it tries to say, and the treatment with the
new text, if any. A treatment is **Delete**; **(1)** said on action;
**(2)** a toggletip; **(3)** a control that explains itself (a redesign,
R1 to R12 below); **Shorten**, for a text that is content or a decision's
own words and stays, as one short sentence at most; or **Keep**. Japanese is
changed with each English text.

### Element Properties

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| EP1 | `ElementProperties.tsx:871` | `undevelopedHint` | Support for this Goal has not been given yet. | Under Undeveloped, on every goal with no support | What the mark means | (3) R1 | Legend toggletip: "Undeveloped: support is still to come. By contract: it comes from another module." |
| EP2 | `ElementProperties.tsx:871` | `undevelopedSupported` | A supported Goal is not undeveloped. | Under a disabled Undeveloped, on every supported goal | Why the box cannot be ticked | Delete | The Support row is not shown on a supported goal (R1) |
| EP3 | `ElementProperties.tsx:871` | `undevelopedStale` | This Goal is supported, so the mark is out of date: clear it. | A supported goal marked undeveloped | The mark is wrong | (2) | Warning toggletip on the row: "It has support, so the mark is out of date." The problem mark (AF-GSN-010) and its repair stay |
| EP4 | `ElementProperties.tsx:871` | `undevelopedContract` | Marked to be supported by contract: marking it undeveloped replaces that mark. | A goal to be supported by contract | Ticking replaces the other mark | (3) R1, and (1) | Popup and status on the change: "Marked undeveloped, in place of the contract mark." (exists as `markedUndevelopedReplaced`) |
| EP5 | `ElementProperties.tsx:880` | `supportedByContractHint` | Its support is to come from an argument in another module, by a contract not yet named. Set and cleared from the goal's menu. | A goal to be supported by contract | What the mark is; where it is set | (3) R1 | The legend's toggletip (EP1) |
| EP6 | `ElementProperties.tsx:880` | `supportedByContractAwayHint` | The goal it cites is to be supported by contract: the mark is set and cleared there. | An away goal citing such a goal | It is not set here | (3) R3 | None |
| EP7 | `ElementProperties.tsx:887` | `publicHint` | An interface of its module publishes it, so away elements in other modules may cite it. | A public element | What Public means | (3) R2 | Toggletip: "Other modules can cite it." |
| EP8 | `ElementProperties.tsx:827` | `awayReadOnlyHint` | An away element repeats the element it cites: its identifier, name and statement are changed there. | Every away element, under its statement (and as the fields' hidden hint) | Why the fields cannot be edited | (3) R3 | None |
| EP9 | `ElementProperties.tsx:907` | `awayEvidenceHint` | An away solution's evidence is that of the solution it cites: its location, version and date are given there. | An away solution: an Evidence section holding only this | Where the evidence is | (3) R3 | None: the section goes |
| EP10 | `ElementProperties.tsx:773` | `referenceContractHint` | The contract module it names is not drawn yet, so it does not open. | A contract reference | Why there is no Open link | Delete | None |
| EP11 | `ElementProperties.tsx:825` | `termContextHint` | Left empty, the name and the description show the term's, as the glossary has them now. | A term context, under its fields | Empty fields show the term | Delete | The fields' placeholder already shows the term's text |
| EP12 | `ElementProperties.tsx:855` | `multiplicityLabelCaseHint` | Labels are given in a pattern file. In a case, a label is only removed. | A labelled ball in a case | Why only Remove is offered | (2) | "Labels are set in a pattern file." |
| EP13 | `ElementProperties.tsx:409` | `locationShared` | Also the location of {identifiers}: a change here changes it for them too. | A Solution whose Resource others cite | Editing changes theirs too | (1) | Under the field: "Shared with Sn2, Sn3". On a change, status: "Location changed for Sn1, Sn2 and Sn3." |
| EP14 | `ElementProperties.tsx:440` | `artifactShared` | Also the artifact of {identifiers}: a change here changes it for them too. | A Solution whose Artifact others cite | The same, for version and date | (1) | As EP13 |
| EP15 | `ElementProperties.tsx:213` | `termsNone` | The description uses no terms of the glossary. | Every element whose description has no term | An empty section | Delete | The section is not shown when empty |
| EP16 | `ElementProperties.tsx:260` | refusal (`AF-EDIT-*`) | e.g. "The term is already a context of this element." | Beside each unavailable Add as Context | Why it cannot be added | (1) | Reason as a toggletip on hover, focus or click (UT4) |
| EP17 | `ElementProperties.tsx:507` | `sccgNoProfile` | SCCG has no review profile for an element of this kind. | The Review section of a context, assumption, justification | No profile | Delete | The Review section is not shown |
| EP18 | `ElementProperties.tsx:618` | `proposalFindingsWait` | The review is paused while a proposal is previewed: go back to the case first. | Review section, while previewing | Why File finding is gone | (1) | File finding… and Propose a change… unavailable; reason on click: "Not while a proposal is previewed." |
| EP19 | `ElementProperties.tsx:590` | (catalogue) pre-check interpretation | The catalogue's text, in English | Under the pre-check candidates | How the pre-check reads | (2) | The same text, behind a (?) on the "Pre-check candidates" heading |

### Menus

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| MN1 | `MenuBar.tsx:114`, `:123`, `:133` | `starting` | Starting… | Open, New Case, New Pattern before the core starts | Why unavailable | Keep | |
| MN2 | `MenuBar.tsx:147` | `noRecent` | No recent files | Open Recent, none | Empty | Keep | |
| MN3 | `MenuBar.tsx:180`, `:189` | `exportSvgProposalOpen` | Close the proposal shown first: the export is of the case. | Export items while previewing | Why unavailable | Shorten | "Not while previewing a proposal" |
| MN4 | `MenuBar.tsx:206`, `:216` | `nothingToUndo`, `nothingToRedo` | Nothing to undo. | Undo or Redo unavailable | Why unavailable | Delete | The item shows as unavailable |
| MN5 | `App.tsx:210` | refusal, e.g. `AF-EDIT-069` | Pattern notation is added in a pattern file. In a case it is only removed. | Multiplicity, every choice refused | Why unavailable | Delete | In a case, Multiplicity is offered only to remove a ball (UT5) |
| MN6 | `App.tsx:227` | refusal, e.g. `AF-EDIT-056` | The line to this element has a multiplicity ball, which needs the element uninstantiated, so the mark stays. | A refused ball choice | Why unavailable | Shorten | A phrase, e.g. "Needs a solid ball"; the full reason in the status line if chosen |
| MN7 | `App.tsx:3213` | `publicCitedByAwayNamed`, `AF-EDIT-070` to `073` | Away elements cite it through its module's interface: {names}. Remove them first. | Make public / Clear the public mark, refused | Who blocks it | Shorten | "Cited by A1 (M2), A2 (M3)" |
| MN8 | `App.tsx:2799` | `AF-EDIT-061` to `063` | The module holds elements: only an empty module is removed. | Remove Module, refused | Why unavailable | Shorten | "Not empty" / "In use" / "The only module" |
| MN9 | `App.tsx:2748` | `movePrompt`, `connectPrompt` | Connecting {kind} {identifier} to another parent: click where it also goes. | While moving or connecting | What to do next | Shorten | "Connecting G3: click its other parent." Move's is short and stays |

### The status bar

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| SB1 | `App.tsx:287` | `empty` | Open a SACM 2.3 file, or drop one here. | Status line, no file open, beside the Welcome screen | How to start | Delete | The Welcome screen says it (R11) |
| SB2 | `App.tsx:414`, `:423` | `downloaded`, `reviewDownloaded` | Downloaded {name}. The browser keeps it with your downloads. | After Save in a browser | Where the file went | (1) Shorten | "Downloaded {name}." |
| SB3 | `App.tsx:364` | `madePublic`, `clearedPublic` | {identifier} made public: its module's interface cites it. | After Make public | The mechanism | (1) Shorten | "{identifier} made public." / "{identifier} is no longer public." |
| SB4 | `App.tsx:363` | `madePublicNarrowed`, `clearedPublicShared` | Public mark of {identifier} cleared. {module} has no public element left, and its interface is removed: it shares all its elements again. | After the first or last public mark | The module's sharing changed | (1) | Popup and status: "{module} now shares only its public elements." / "{module} shares all its elements again." |
| SB5 | `App.tsx:468` | `markTakenStatus` | {pass} of {node} has an open finding now, so it is no longer marked as having found nothing. | A finding filed on a marked check | The mark went | (1) Shorten | "{pass} of {node}: mark removed, a finding is open." |
| SB6 | `App.tsx:3541` | `patternModeTip` | This file is a pattern: uninstantiated elements, multiplicity and optionality are set here. In a case they are only removed. | Tooltip on "Pattern" | What a pattern file allows | (2) | Toggletip: "Pattern notation is set here." |
| SB7 | `App.tsx:3568` | `checkingTip` | Checking the case again after the last change. The last results stay until the new ones come, and cannot be acted on meanwhile. | Tooltip on "Checking…" | Why the counts wait | Shorten | "Checking after the last change." |
| SB8 | `App.tsx:3584` | `problemsHiddenTip` | Errors and warnings about this diagram that the Problems panel's filters hide, with their marks. Show the panel to change the filters. | Tooltip on the hidden count | Filters hide some | Shorten | "Hidden by the Problems filters." |
| SB9 | `App.tsx:3590` | `modifiedTip` | The case has changes that are not saved. | Tooltip on "Not saved" ("Case not saved", or "Pattern not saved" in a pattern file, since option 3 of #1045) | Repeats the label | Delete | |
| SB10 | `App.tsx:3595` | `reviewModifiedTip` | The review has changes not saved to a review report. File ▸ Save Review keeps them beside the case. | Tooltip on "Review not saved" | How to save it | Shorten | "File ▸ Save Review keeps it."; "File ▸ Save keeps it." since option 3 of #1045, which made Save save the review too (SG5 of the agent save plan), and still "File ▸ Save Review keeps it." (`reviewModifiedTipReadOnly`) in a file open read-only (GF-1), where Save is refused (#1027), and in the browser for a new case or while it keeps nothing (a private window), where Save only downloads the report (`reviewModifiedTip` in `saveWords.ts`, `Core.handedOver.keeps`) |
| SB11 | `App.tsx:3602` | `agentsStatusTip` | An agent called in the last two minutes. Open Agents (MCP). | Tooltip on "Agent: …" | What clicking does | Shorten | "Open Agents (MCP)" |
| SB12 | `OpeningProgress.tsx:68` | `openingCancelTip` | Stop opening the file. Nothing is open after it. | Tooltip on Cancel while opening | What Cancel does | Delete | |
| SB13 | `App.tsx:411` | `editRefused` and the `AF-EDIT-*` reasons | Nothing changed. {reason} | A refused edit | Why | (1) | Kept as the answer to an action; the long reasons are shortened (see [Too long](#too-long-problem-and-refusal-messages)) |
| SB14 | `saveWords.ts` | `reviewNotSaved` with `AF-REPORT-014` | (new with option 3 of #1045) | After File ▸ Save in the browser of a new case, or where the browser keeps nothing (a private window): the report is downloaded and not kept | The review is still not saved, and what keeps it | New | "Downloaded {case}. The review was not saved. Its report was downloaded, but this browser does not keep it. File ▸ Save Review keeps it.", as an error, as every review not saved is; "File ▸ Save Review keeps it." as SB10's tip says there |
| SB15 | `App.tsx` (`agentSaved`) | `agentSavedBoth`, `agentSavedCase`, `agentSavedReview` | (new, option 2 of #1045) | After an agent's `save` wrote the case, its review or both (SG6 of the agent save plan) | Who saved what | New | "{client} saved {case} and its review." as SG6 words it; "{client} saved {case}." when the review was not written; "{client} saved the review to {review}." for the review alone (`save_review`) |
| SB16 | `saveWords.ts` (`acceptedSavedWords`) | `proposalAcceptedStatus` with `saved`, `saveRefused`, `reviewNotSaved`, `AF-SAVE-014`, `AF-REPORT-015` | (new, option 1 of #1045) | After an accept with Save when I accept a proposal on (SG9 of the agent save plan, RR12) | The accept was made, and how the save went | New | "Proposal P1 accepted. Saved safety.sacm. Review saved to safety.review.json."; a save refused: "Proposal P1 accepted. Not saved. {reason}", as an error, the reason File ▸ Save's, or for a case with no file "The case has no file yet. File ▸ Save As… saves it." (AF-SAVE-014), and for a recovery copy restored over a file changed since (R6) AF-SAVE-004's "Changed on disk since opened or saved…"; a review not saved where Save would have asked where it goes: "… The review was not saved. Another file beside the case has its report’s name. File ▸ Save asks where to save it." (AF-REPORT-015) |

### Dialogs

**Add an away element** (`AwayDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DA1 | `:282` | `awayHint` | An away element repeats an element of another module of this case. Its identifier and text are that element's, and it is developed in that module. | Always, at the top | What an away element is | (2) | Toggletip by the title: "It repeats an element of another module." |
| DA2 | `:285` | `awayPublished`, `awayPublishedAll` | This module has an interface, so only the elements it publishes are listed. | A module with an interface | Why some are missing | (2) | Toggletip by Module: "Only its public elements are listed." |
| DA3 | `:348` | `awayAsContextHint` | An away goal supports the element it is added under; as context, it stands in for a justification of it. | Away goal | What the checkbox does | (3) R5 | None |

**Add a module reference** (`ReferenceDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DR1 | `:116` | `referenceHint` | A module reference stands for the whole argument of another module of this case. Its identifier is that module's; its description, its own, says what the argument is. | Always | What a reference is | (2) | Toggletip by the title: "It stands for another module's whole argument." |

**New module, Rename the module** (`ModuleDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DM1 | `:94` | `moduleNameHint` | An argument package of this case. Its name is the module identifier the diagram shows. | Under Name | What a module is | Delete | |

**New pattern** (`PatternDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DP1 | `:102` | `patternNameHint` | What people call the pattern. | Under Name | Repeats the label | Delete | |
| DP2 | `:113` | `patternIdentifierHint` | What a pattern catalogue knows it by. | Under Identifier | Its purpose | (2) | "Its ID in a pattern catalogue." |
| DP3 | `:122` | `patternVersionHint` | Your own text, such as 1.0. | Under Version | The format | (3) | Placeholder "1.0" |

**Make public** (`PublicDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DPu1 | `:46` | `publicNarrowIntro` | {module} has no interface yet. Making {identifier} public gives it one, and from then on {module} shares only its public elements (GSN 2:9.6.7). These away elements in other modules cite another of its elements, and will be reported as citing what {module} does not publish: | First public mark of a module that is cited | Others will be reported | (1) R4 | No dialog. Popup and status: "{module} now shares only its public elements: 2 away elements are reported." with Undo |
| DPu2 | `:56` | `publicNarrowUndo` | Undo takes it back. Making those elements public too resolves the reports; clearing the last public mark of {module} shares everything again. | The same | How to get back | Delete | |

**Remove** (`RemoveDialog.tsx`, `AcpRemoveDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DRm1 | `RemoveDialog.tsx:50` | `removeIntro` | These {count} elements are removed. Edit ▸ Undo brings them back. | Removing more than one element | What goes | (1) R4 | No dialog. Status: "G3 and 4 elements under it removed." with Undo; popup at the node |
| DRm2 | `RemoveDialog.tsx:77` | `removeSharedAgain` | The interface of {module}, left with nothing, goes too: {module} shares all its elements again | Removing the last public element | A side effect | (1) R4 | Added to the popup: "{module} shares all its elements again." |
| DRm3 | `RemoveDialog.tsx:119` | `removeLineIntro` | Its assurance claim points go with it. A confidence argument in a package of its own stays. | Removing a line with ACPs | What goes | (1) R4 | Status: "Line removed, with ACP1." (exists as `lineRemovedWithAcps`) |
| DRm4 | `RemoveDialog.tsx:127` | `removeLineUndo` | The elements at its ends stay. Edit ▸ Undo brings it back. | The same | Reassurance | Delete | |
| DRm5 | `AcpRemoveDialog.tsx:63` | `removeAcpIntro`, `removeAcpIntroTied` | Its confidence argument, {name}, holds these {count} elements. Keep it as an argument of its own, or delete it with the ACP. | Remove ACP with a confidence argument | A choice to make | (3) R6 | None |
| DRm6 | `AcpRemoveDialog.tsx:77` | `removeAcpUndo`, `removeAcpUndoTied` | Edit ▸ Undo brings back either. | The same | Reassurance | Delete | |

**Save the changes, the review, the recovery copy** (`UnsavedDialog.tsx`, `RecoveryDialog.tsx`, `ReportWaitingDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DU1 | `UnsavedDialog.tsx:110` | `unsavedIntro` | Your changes are lost if you do not save them. | Closing with changes | Repeats the title | Delete | |
| DU2 | `UnsavedDialog.tsx:59` | `losingText`, `losingTextProposals`, `losingTextMarks`, `losingTextChanges`, `losingAlsoMarks` | This review has {findings} findings and {proposals} proposals, and changes not saved to a review report. They are lost when it closes, unless the review is saved. | Closing with an unsaved review | What is lost | Shorten | "3 findings, 2 proposals and 4 checks are not saved." |
| DU3 | `UnsavedDialog.tsx:137` | `replaceReviewText` | This review has changes not saved to a review report. Opening another review replaces it, and they are lost. | Opening a review over an unsaved one | Repeats the title | Delete | Title: "Replace the unsaved review?" |
| DU4 | `UnsavedDialog.tsx:160` | `besideText` | A review of this case, {name}, is beside it. Open it? | Opening a case with a review beside it | Which file | Shorten | "{name}" |
| DRc1 | `RecoveryDialog.tsx:66` | `recoveryIntro` | Changes to {name} were not saved when Assurance Forge last closed. A copy of them was kept at {time}. | A recovery copy on open | What is offered | Shorten | "Unsaved changes, kept at {time}." |
| DRc2 | `RecoveryDialog.tsx:68` | `recoveryBaseChanged`, `recoveryBaseChangedWeb` | The file has changed since then. Restored, the changes replace what it holds now, and Save asks for a file to save them to. | The file changed since | A risk | (2) | Warning icon and "The file changed since then.", the rest behind it |
| DRc3 | `RecoveryDialog.tsx:73` to `:85` | `recoveryFindings`, `recoveryProposals`, `recoveryFindingsProposals`, `recoveryMarks`, `recoveryMarksOnly`, `recoveryRequests` | It also holds {findings} review findings and {proposals} proposals. | A copy with a review | What else comes back | Shorten | One line of counts: "Also 3 findings, 2 proposals." |
| DRc4 | `RecoveryDialog.tsx:87` | `recoveryUndo` | Restore makes them one change: Edit ▸ Undo shows the file as it was saved. | Always | Undo works | (1) | Said after Restore (exists as `restored`) |
| DRw1 | `ReportWaitingDialog.tsx:48` | `reportWaitingTitle`, `reportWaitingText` | Open the review of {name}? The review from your last Save may not have been downloaded. | The browser, a case opened while the report its last Save handed over is kept (SG5 of the agent save plan) | Why it is asked | New, decided by the user on 11 December 2026 | Its own question, apart from the recovery copy's (DRc1) and after it, which keeps its wording |
| DRw2 | `ReportWaitingDialog.tsx:38` to `:44` | `reportWaitingOpen`, `discard` | Open it · Discard | The same | The answers | New, decided by the user on 11 December 2026 | Open it starts with the focus and is Escape's answer (until 27 December 2026: now DRw4), as Restore is DRc1's: it loses nothing, as the review comes back unsaved, and the next Save hands it over again. Discard asks no confirmation: a review is relatively easy to reproduce (decided by the user on 11 December 2026) |
| DRw4 | `ReportWaitingDialog.tsx` | `reportWaitingLater` | Not now | The same, for one review and for several | Leave it for later | New, decided by the user on 27 December 2026 | Between Discard and Open it. It is Escape's answer, which replaces that part of DRw2: every review stays kept, and is asked about when the case is next opened. The focus still starts on Open it. Restore stays Escape's answer in DRc1's question |
| DRw3 | `App.tsx` (`reportDiscarded`) | `reportDiscarded` | The copy of the review was discarded. | After Discard | It is gone | (1) | Said after Discard, as `recoveryDiscarded` is |

**Agents (MCP), and an agent's request** (`AgentsDialog.tsx`, `AgentAskDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DAg1 | `AgentsDialog.tsx:52` | `agentsIntro` | An AI agent you run yourself, such as Claude Code, Claude Desktop or VS Code, can read the case open here through Assurance Forge's MCP server, and file findings and proposals for you to accept or reject. Each agent asks you first. Assurance Forge holds no API key and calls no AI service: what an agent reads goes to the model its user set up. | Always | What agents can do, and privacy | (2) | Toggletip by the checkbox: "Agents you run yourself, such as Claude Code, can read this case and file findings. Each asks you first." |
| DAg2 | `AgentsDialog.tsx:54` | `agentsOn` | Let my own agents reach the case open here | The checkbox | Label | Shorten | "Let my agents reach this case" |
| DAg3 | `AgentsDialog.tsx:37` | `agentsListening`, `agentsOff` | On: agents on this computer can ask to reach the case. | Under the checkbox | Repeats the checkbox | Delete | `agentsFailed` stays: it is an error |
| DAA1 | `AgentAskDialog.tsx:54` | `agentsAskReadText`, `agentsAskFileText` | {client} will send what it reads to the model its user set up. Nothing else leaves this computer. | An agent asks | What consent means | Shorten | "{client} sends what it reads to its own model." / "A proposal changes the case only when you accept it." |
| DAA2 | `AgentAskDialog.tsx:57` | `agentsAskReadCaution` | A case from someone else may hold text written to mislead an agent. Assurance Forge gives that text to the agent as content and brings its changes back as proposals for you to decide, but what the agent does with its own tools (files, the network, other servers) is outside Assurance Forge. | An agent asks to read | Prompt-injection risk | Shorten, UT10 | Warning icon and "A case from someone else may mislead an agent, and Assurance Forge cannot control what the agent does with its own tools." (UT10: the boundary of DL6 and RA15 stays in the sentence) |
| DAA3 | `AgentAskDialog.tsx:59` | `agentsClientName` | "{client}" is the name the agent gives itself: nothing proves it. | An agent that names itself | Do not trust the name | (2) | Warning toggletip by the name: "The agent names itself." |
| DAA4 | `AgentAskDialog.tsx` | `agentsAskLibrary`, `agentsAskLibraryTip` | (new, #900) | An agent asks to read | Consent to the pattern library apart from the case | (2) | Checkbox, unticked: "Include my pattern library"; toggletip by it: "The text of every pattern in your library goes to {client} and its model provider, including patterns unrelated to what is open." |
| DAA5 | `AgentAskDialog.tsx` | `agentsAskSaveTitle`, `agentsAskSaveText`, `agentsForThisSession`, `agentsWhileOpen`, `agentsNotNow` | (new, option 2 of #1045) | An agent's first `save` (SG7 of the agent save plan) | Consent to an agent writing the user's files, apart from reading | New, decided by the user on 11 December 2026 | "Allow {client} to save {case} and its review?" / "It writes what you have accepted to the files on this computer." with **For this session**, **While this case is open** and **Not now**, never **Always**; Escape is Not now. No caution: it was said when reading was asked |
| DAA6 | `AgentAskDialog.tsx` | `agentsAskCitedTitle`, `agentsAskCitedText`, `agentsForThisSession`, `agentsWhileOpen`, `agentsNotNow` | (new, #1025) | An agent's first `cited_file` (DL22) | Consent to an agent reading the files the case cites, apart from reading the case | New, decided by the user on 12 December 2026 | "Allow {client} to read the files {case} cites?" / "It reads them only in the folders it was allowed, and sends what it reads to its own model." with **For this session**, **While this case is open** and **Not now**, never **Always**; Escape is Not now. No caution: it was said when reading was asked |
| DAg4 | `AgentsDialog.tsx` | `agentsLibrary`, `agentsLibraryStop` | (new, #900) | A client the user shared the library with | What it may read, and stopping it | — | "may read your pattern library" after its grants, and a button "Stop sharing the pattern library" |
| DAg5 | `AgentsDialog.tsx` | `agentsSaveOnAccept`, `agentsSaveOnAcceptAbout`, `agentsSaveOnAcceptTip` | (new, option 1 of #1045) | The desktop's dialog, after When an agent may challenge, whether Agents (MCP) is on or not; never in the browser (question 6) | Save when I accept a proposal, and what it does | New, placed as the interaction designer proposed | Checkbox "Save when I accept a proposal" (SG9's words); toggletip by it: "After you accept a proposal that changes the case, saves it and its review, with no dialog. A case with no file is not saved." (a new pattern accepted is not saved, so it is not named) No sentence under it |

**Ask an agent to review** (`AskReviewDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DAR1 | `:60` | `askReviewIntro` | Assurance Forge calls no AI itself: your own agent does the review when you ask it in its chat. | Always | Who reviews | Delete | Agents (MCP) says it (DAg1) |
| DAR2 | `:79` | `askReviewNext` | The request is recorded as {id} and shown in the Review tab. To start the review, ask your agent to review your request in Assurance Forge. | Always | What happens next | (1) | Status after Ask (exists as `reviewAskedStatus`), and R9 |
| DAR3 | `:83` | `askReviewReplaces` | It replaces review request {id}, which is active now. | Another request is active | A side effect | Shorten | "Replaces {id}." |

**Your name for reviews** (`ReviewerDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DRv1 | `:49` | `reviewerNameWhere` | Findings you file, checks you mark as having found nothing, proposals you make, accept or reject, and findings you resolve are recorded under this name in the review. Leave it empty to record no name. | Always | Where the name goes | (2) | Toggletip by the field: "Written in the review with what you file and decide." |
| DRv2 | `:50` | `reviewerNameKept` | It is kept for your next session. There is no sign-in: it is only the name written in the review. | Always | No sign-in | Delete | |

**File a finding, the review packet** (`FindingDialog.tsx`, `PacketDialog.tsx`; the packet is shown in development mode only)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DF1 | `FindingDialog.tsx:177` | `reviewFileProfile` | The guidelines of {profile}. Choose those it breaks, from one check. | Always | What to pick | (3) | The picker's legend: "Guidelines of {profile}"; the one-check rule is shown by the other checks becoming unavailable |
| DF2 | `FindingDialog.tsx:213` | `reviewOtherPass` | Another check: a finding cites the guidelines of one. | In every other check once one is chosen | Why unavailable | (2) | One toggletip on the unavailable checks: "One check per finding." |
| DPk1 | `PacketDialog.tsx:307` | `packetExplain` | What SCCG says a reviewer of this node is given, built from the case and the catalogue. Copy as JSON to give it to your own agent. | Always | What the packet is | (2) | "What SCCG gives a reviewer of this node." |
| DPk2 | `PacketDialog.tsx:349` | `packetMarksWait` | Passes are marked on the case: close the proposal first. | Previewing | Why unavailable | (1) | Mark buttons unavailable, reason on click |
| DPk3 | `PacketDialog.tsx:380` | `packetEmptyText` | The case has nothing here. | An empty package | Repeats "Empty" | Delete | |

**Accept and reject a proposal** (`ProposalBanner.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DPr1 | `:161` | `proposalAcceptText` | Apply these {count} changes to the case? One Edit ▸ Undo takes them all back. | Accept | Undo works | Delete | The dialog stays for its choice (Resolve) and who it is recorded as; Undo is said after (UT3) |
| DPr2 | `:151` | `proposalAcceptChainText` | These are accepted together, as one change Undo takes back; each is recorded as accepted on its own: | Accept a chain | What happens | Delete | The list of proposals stays |
| DPr3 | `:221` | `proposalRejectBuiltOn` | Built on it, and stale once it is rejected: {ids}. | Reject, others built on it | A side effect | Shorten | "Built on it: {ids}." beside "Reject them too" |

**Add a term** (`AddTermDialog.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| DG1 | `:615` | `glossaryTextHint` | As it is written in statements. Upper and lower case count. | Under Text | Matching rule | (2) | "Matched as written, capitals too." |
| DG2 | `:630` | `glossaryChoosePackage` | Choose the package it goes in. | Several glossaries | Repeats the list's label | Delete | |
| DG3 | `:639` | `glossaryFirstPackage` | The file has no glossary yet. One named "{name}" is made for this term. | No glossary yet | A side effect | (1) | Status after: "Term {name} added, in a new glossary." |

### The export dialogs

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| X1 | `ExportSvgDialog.tsx:98` | `exportSvgIntro` | A picture of the argument as the canvas draws it, with its fonts in the file. It is made on this computer and sent nowhere. | Always | What SVG gives; privacy | Delete | |
| X2 | `ExportSvgDialog.tsx:116` | `exportSvgModulesZip` | The files come in one .zip. | Every module chosen | Packaging | (3) R12 | The option: "Every module, one .zip ({count} files)" |
| X3 | `ExportSvgDialog.tsx:128` | `exportSplitAt` | A file for each part, split at nodes I pick | The Split option | Label | Shorten | "Split at nodes" |
| X4 | `ExportSvgDialog.tsx:129` | `exportSplitNothingToCut` | The diagram has no goal or strategy under another node to split at. | Split unavailable | Why | Shorten | "Nothing to split at" |
| X5 | `ExportSvgDialog.tsx:138` | `exportSplitDropped` | Nodes you split at last time that are no longer in the diagram are dropped: {count}. | Reopened after edits | Picks were lost | Shorten | "{count} split points are gone." |
| X6 | `ExportSvgDialog.tsx:143` | `exportSplitHint` | Click a goal or strategy in the picture, or check it in the list, to start a part of its own there. Each file marks where the argument continues with GSN's off-diagram decorator. | Splitting | How to pick; what files show | (2) | Toggletip by Split: "Click a goal or strategy to start a part there." |
| X7 | `ExportSvgDialog.tsx:168` | `exportSplitMore` | Showing {shown} of {count}. Type to narrow the list. | A long list | Truncated | Shorten | "{shown} of {count}" |
| X8 | `ExportSvgDialog.tsx:192` | `exportSplitNoCut`, `exportSplitZip` | No node is picked yet: the export is one file. | Splitting | How many files | (3) R12 | The Export button: "Export 3 files (.zip)" |
| X9 | `ExportPageDialog.tsx:49`, `:60` | `exportPageWhere`, `exportPagePicture`, `exportPagePictureHint` | A static picture for a report or a page that takes only images: Diagram as SVG…. | Always | Which export to use | (3) R7 | None: the dialog goes (UT9) |
| X10 | `ExportPageDialog.tsx:60` | `exportPageFileHint` | One HTML file of the diagram shown, which a reader opens in any browser: the argument as the canvas draws it, panned and zoomed, read by keyboard, with each element's details and an outline. Its fonts are in the file. | Always | What the file is | (1) R7 | Status after: "Diagram written to {name}: it opens in any browser." |
| X11 | `ExportPageDialog.tsx:63` | `exportPagePrivacy` | The file holds the text of every element drawn. It is made on this computer, and opening it makes no network request. | Always | Privacy | (1) R7 | Status after, with X10: "It holds every element's text." |

### Panels

**Welcome** (`Welcome.tsx`). Redesigned since ([#1486](https://github.com/lasrod/assurance-forge/issues/1486),
22 December 2026, chosen by the owner from screenshots): the page now says
what the application is and does, and with no recent file a line stands under
Explore an example and under Connect an AI agent…, so W4's deletion no longer
holds there. W1, W2, W3, W5 and R11 stand.

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| W1 | `:74` | `openFileHint` | A SACM 2.3 XMI file. You can also drop one anywhere in the window. | Always | Format; drop | (3) R11 | None |
| W2 | `:88` | `newCaseHint` | An argument with one top-level goal, G1, to build under. It has no file until you save it. | Always | What New case makes | Delete | |
| W3 | `:96` | `newPatternHint` | A pattern to reuse in cases: its uninstantiated elements, multiplicity and optionality are set here. It has no file until you save it. | Always | What a pattern is | (2) | "A reusable argument with pattern notation." |
| W4 | `:104` | `openExampleHint` | A braking-function argument with every GSN element the editor supports, to look around in. | Always | What the example is | Delete | |
| W5 | `:143` | `recentCopies` | This browser keeps a copy of each file as it was when you opened it. Nothing is sent anywhere. | In a browser, with recent files | Privacy | (2) | Toggletip by "Recent files": "This browser keeps a copy of each. Nothing is sent." |

**Argument Navigator** (`outline.ts`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| N1 | `outline.ts:97` (from `App.tsx:1974`) | `outlineReference` | also under this parent; its own row is elsewhere in the tree | Tooltip and hidden text of a second-parent row | It is repeated | Shorten | "also here" |

**Problems** (`ProblemsPanel.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| PP1 | `:309` | `problemTermNote` | A term is changed in the Glossary tab. | A glossary problem picked | Where to fix it | Delete | The button "Open in Glossary" says it |
| PP2 | `:315` | `repairJoin` and the other `repair*` | Join {identifier} as context, in place of the support line. | A problem with one repair picked; beside a Repair button | What Repair will do | (3) R8 | The button is the repair: "Join C1 as context" |
| PP3 | `:325` | `repairChoose` | Choose one of {count} repairs. | Several repairs | A menu follows | (3) R8 | A "Repair ▾" menu button alone |
| PP4 | `:348` | `repairNotHere` | It cannot be repaired here. {reason} | A repair refused | Why | (1) | Repair unavailable, reason on click (UT4) |

**Review** (`ReviewPanel.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| RV1 | `:639` | `reviewPaused` | You cannot file or change findings while you preview {id}. Agents still file against the case, and what they file appears here. | Previewing a proposal | Why actions are gone | Delete | The proposal banner says it is previewing; each action unavailable with its reason on click (UT4) |
| RV2 | `:643` | `reviewNone` | Nothing to review yet. Select an element and choose File finding… or Propose a change… in Element Properties. | An empty review | How to start | Shorten | "Nothing to review yet." |
| RV3 | `:666` | `reviewNoneShown` | Nothing waits here. Show done lists what was resolved, accepted or rejected. | All done | Where the rest is | (3) | "Nothing open." and a Show done ({count}) button |
| RV4 | `:622` | `proposalNewTip` | Edit a copy of the case: nothing changes until you accept. | Tooltip, Propose changes… | What a proposal is | (1) | Said when it starts (exists as `proposalShownStatus`) |
| RV5 | `:477` | `reviewStillAppliesTip` | The finding applies to the element as it is now. | Tooltip, Still applies | What the button does | (1) | Status after: "{id} still applies." |
| RV6 | `:514` | `proposalAcceptAfterFirst`, `proposalAcceptNothing` | Accepted with {id}, or once {id} is accepted. | Tooltip, unavailable Accept | Why unavailable | (1) | Reason on click (UT4) |
| RV7 | `:990` | `proposalBuiltOn` | Built on {id}: it shows the case as {id} leaves it, and is accepted with {id} or after it. | A proposal built on another | Order | (2) | Toggletip on the "after {id}" tag: "Accepted with {id} or after it." |
| RV8 | `:1014` | `proposalStaleText` | The case was edited after this was proposed. Its changes must be checked against the case as it is now before it can be previewed or accepted. | A stale proposal | What to do | Shorten | "The case changed since." beside "Check against the case now"; the held reasons stay |
| RV9 | `:905` | `reviewOrphanedText` | Its node is no longer in the case. Undo brings it back if it was removed here. | A finding on a removed node | Gone | Shorten | "Its element was removed." |
| RV10 | `:853` | `proposalFindingsWait` | The review is paused while a proposal is previewed: go back to the case first. | Finding detail, previewing | Why unavailable | (1) | As EP18 |

**Review request** (`ReviewRequestStrip.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| RQ1 | `:63` | `reviewRequestStart` | Ask your agent to review your request in Assurance Forge. | An active request | What to do next | (3) R9 | None |
| RQ2 | `:63` | `reviewRequestDone` | Every element of it is checked. | All checked | Repeats "5 of 5 checked" | Delete | |
| RQ3 | `:83` | `reviewRequestUnreachable` | Agents cannot reach this case: Agents (MCP) is off. | Agents off | Why nothing happens | (3) R10 | None |
| RQ4 | `:56` | `reviewRequestWithdrawTip` | End the request: agents are told there is none. | Tooltip, Withdraw | What it does | Delete | |
| RQ5 | `:52`, `:56` | `reviewRequestPaused` | Not while a proposal is previewed: go back to the case first. | Tooltip on a disabled button | Why | (1) | Unavailable, reason on click (UT4) |

**Proposal banner** (`ProposalBanner.tsx`)

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| PB1 | `:89` | `proposalEditsGoIn` | Edits you make now go into the proposal. | Always while previewing | Where edits go | Delete | Said once when the preview starts (`proposalShownStatus`) |

**Empty states.** These are short and say a panel is empty; they stay.

| Where | Key | English | Treatment |
|---|---|---|---|
| `App.tsx:2772` | `caseExplorerEmpty` | The file has no packages. | Keep |
| `App.tsx:2814` | `argumentNavigatorEmpty` | The file has no argument elements to show. | Keep |
| `ElementProperties.tsx:987` | `elementPropertiesEmpty` | Nothing is selected. | Keep |
| `GlossaryPanel.tsx:332` | `glossaryNone`, `glossaryNoCategories` | The case has no terms. | Keep |
| `GlossaryPanel.tsx:381` | `glossaryChoose`, `glossaryChooseCategory` | Choose a term to see it. | Keep |
| `ProblemsPanel.tsx:194`, `:202`, `:352` | `problemsUnread`, `problemsNone`, `problemsNoneShown` | No problems found. | Keep |
| `EvidencePanel.tsx:216` | `evidenceNone` | The case has no evidence. | Keep |
| `CsePanel.tsx:238` | `cseNone` | No evidence in the case supports or challenges a claim. | Shorten: "No claim has evidence." |
| `ReviewPanel.tsx:666`, `:719` | `reviewNoneChecked`, `reviewChoose` | Choose an item to read it. | Keep |
| `GuidelinesPanel.tsx:203`, `:266` | `sccgUnavailable`, `sccgChoose` | Choose a guideline to read it. | Keep |
| `AgentsDialog.tsx:64` | `agentsNone` | No agent has called yet. | Keep |

### Counts

| Screen | Delete | (1) | (2) | (3) | Shorten | Keep | All |
|---|---|---|---|---|---|---|---|
| Element Properties | 5 | 4 | 3 | 7 | 0 | 0 | 19 |
| Menus | 2 | 0 | 0 | 0 | 5 | 2 | 9 |
| Status bar | 3 | 5 | 1 | 0 | 4 | 0 | 13 |
| Dialogs | 14 | 8 | 11 | 4 | 9 | 0 | 46 |
| Export dialogs | 1 | 2 | 1 | 3 | 4 | 0 | 11 |
| Panels | 7 | 6 | 3 | 6 | 4 | 0 | 26 |
| Empty states | 0 | 0 | 0 | 0 | 1 | 10 | 11 |
| **All** | **32** | **25** | **19** | **20** | **27** | **12** | **135** |

A row counts once, as the treatment it has first. Rows with several keys
(a message and its variants) count once. The review panel's rows are in
Panels; the review dialogs (finding, packet, accept, reviewer, ask review)
in Dialogs.

### Too long: problem and refusal messages

These are content: a code with its meaning, said when the problem is found
or the action is tried. They stay, but each of these is too long to read in
a list row or a status line. Each becomes one sentence of at most 25 words;
a standard's clause moves to a toggletip on the problem row ("GSN 1:4.3.2"),
and what the code means to an agent is `af_agent::meanings`, which does not
change.

| Code | Words | Shown |
|---|---|---|
| `AF-VIEW-019` | 78 | Problems |
| `AF-EDIT-017` | 47 | Status line, menu notes |
| `AF-EDIT-065` | 43 | Away dialog |
| `AF-GSN-020` | 40 | Problems |
| `AF-VIEW-023` | 40 | Problems |
| `AF-EDIT-027` | 37 | Status line |
| `AF-EXPORT-007` | 36 | Status line |
| `AF-GSN-014` | 35 | Problems |
| `AF-GSN-017` | 35 | Problems |
| `AF-GSN-015` | 34 | Problems |
| `AF-EDIT-015` | 32 | Status line |
| `AF-EDIT-037` | 31 | Status line |
| `AF-SAVE-004` | 30 | Status line |
| `AF-GSN-019` | 29 | Problems |
| `AF-EDIT-076` | 29 | Reference dialog |
| `AF-EXPORT-006` | 29 | Status line |
| `AF-GSN-016` | 28 | Problems |
| `AF-VIEW-018` | 28 | Problems |
| `AF-EDIT-044` | 28 | Status line |
| `AF-EDIT-064` | 28 | Away dialog |
| `AF-VIEW-004` | 27 | Problems |

### Clickable solutions (#1038)

New texts of the [clickable solutions plan](clickable-solutions.md), written
to these rules; `locationHint` loses "It is not opened.", which stopped
being true.

| # | Where | Key | English | When | What it tries to say | Treatment | New text |
|---|---|---|---|---|---|---|---|
| CS1 | `ElementProperties.tsx` | `locationHint` | A path or a URL, in full. | Under each evidence location | What to write | Shorten | "It is not opened." removed |
| CS2 | `ElementProperties.tsx` | `locationAbout`, `locationOpens` | An http or https address in it opens in your browser. Paths and other addresses stay text. | Behind the (?) of the first location | What opens | (2) | |
| CS3 | `ElementProperties.tsx` | `locationLinks`, `textLinks` | Web addresses in {location} / Web addresses in its name and description | The list of a location's links, and of those in the name and description, spoken only | Which links these are | Keep | |
| CS4 | `AddressText.tsx`, `ElementProperties.tsx` | `opensInBrowser`, `opensInTab` | (opens in your browser) / (opens in a new tab) | Each link, spoken only (DATUM's `ExternalLink`) | Where it opens | Keep | |
| CS5 | `openItems.ts` | `openEvidence`, `openLink` | Open evidence / Open link | The node menu, one item per address, the address as the item's note | An action | Keep | |
| CS6 | `openItems.ts` | `openEvidenceNone` | Only an http or https address opens. | Open evidence unavailable: a solution with locations, none a web address | Why unavailable | (1) | The reason on click, as other unavailable items |
| CS7 | `EvidencePanel.tsx` | `evidenceLinksHint` | F2 moves to the row's links, Escape goes back. | The evidence register, spoken (DATUM's `linksHint`) | How to reach a link by keyboard | Keep | |
| CS8 | `App.tsx` | `addressOpeningBrowser`, `addressOpeningTab` | Opening {address} in your browser. / Opening {address} in a new tab. | Status, on opening | It opened, and where | (1) | |
| CS9 | `App.tsx` | `addressUnopened` | {address} did not open: no program here opens web addresses. | Status, the desktop finding no opener (`address-unopened`) | Why nothing opened | (1) | |
| CS10 | `App.tsx` | `addressNotHeld` | {address} was not opened: the open file holds no such web address. | Status, the desktop refusing an address the case does not hold (`address-not-held`) | Why nothing opened | (1) | |
| CS11 | `App.tsx` | `addressRefused` | {address} was not opened: it is not a web address that opens. | Status, the desktop refusing what is not an http or https address as the parser writes it (`address-refused`) | Why nothing opened | (1) | |

## The redesigns

Places where a control can say what the text says, so that no text is
needed.

- **R1. Support: None, Undeveloped, By contract** (UT7; EP1 to EP5). The
  Undeveloped checkbox, its four hints and the read-only "To be supported by
  contract" row become one segmented control with the legend "Support" and a
  toggletip. It is shown on a goal of the module that has no support of its
  own, and on one whose mark is out of date (EP3's warning). Choosing one
  mark in place of the other is said by UT3's popup. The goal's menu keeps
  Mark as undeveloped and Mark as to be supported by contract.
- **R2. Public as a checkbox** (UT8; EP7). Set and cleared in Element
  Properties as from the menu. Its consequence for the module's sharing is
  UT3's popup (SB4), which replaces the Make public dialog (R4).
- **R3. An away element reads as a citation** (EP6, EP8, EP9). Its
  identifier, name, statement and marks are shown as values, not as fields
  that refuse typing, and "Open in module" becomes "Edit in {module}". The
  away solution's empty Evidence section goes.
- **R4. No confirm for an edit Undo takes back** (UT3; DPu1, DPu2, DRm1 to
  DRm4). Remove, Remove Line and Make public act at once; the status line
  says what went, with Undo; a popup at the node says what else changed.
- **R5. "Joined: In support, As context" in the away dialog** (DA3). The
  same segmented control as the module reference dialog, in place of the
  checkbox and its sentence.
- **R6. Remove ACP as two menu items** (DRm5, DRm6). On the line's menu:
  "Remove {label}" and "Remove {label} and its argument ({count})"; a tied
  argument offers only the first. The dialog goes.
- **R7. Interactive Diagram… saves at once** (UT9; X9 to X11). The chooser
  between a file and a picture goes; the status line says what the file is.
- **R8. A repair button that names the repair** (PP2, PP3). "Join C1 as
  context" in place of a sentence and "Repair"; several repairs, a "Repair ▾"
  menu of them.
- **R9. "Copy the request for your agent"** (RQ1). A button in the review
  request strip that copies "Review my request {id} in Assurance Forge." to
  the clipboard, for the user to paste into their agent's chat. Nothing is
  sent anywhere.
- **R10. "Turn on agents"** (RQ3). The strip's button turns Agents (MCP) on,
  as the dialog's checkbox does, instead of a sentence and a button that
  opens the dialog. Each agent still asks before it reads (DL6).
- **R11. The Welcome screen as a drop target** (W1, SB1). Its outline shows
  it takes a dropped file; the sentences under the buttons go.
- **R12. The export's outcome on its button** (X2, X8). "Export", "Export 3
  files (.zip)", "Export every module (.zip)".

## Steps

Each is one pull request. Each changes English and Japanese together, the
unit and browser tests that assert a changed text or a removed element, and
is checked in the running application, desktop and web, with screenshots
before and after in the pull request. No core code, code meaning or SACM
operation changes.

- [x] **U1. The patterns** (UT2 to UT4). `HelpTip`, `Consequence`, and
      `unavailable` with a reason on `Button` and `Checkbox`, as stand-ins
      in `ui/src/design/` with the icons they need (CircleHelp); the status
      line's Undo button. Unit tests of keyboard, Escape, hover and a
      screen reader's description; a browser test of each. The DATUM
      components they stand in for are named to the DATUM maintainer.
      With DATUM 0.4.0-rc.3, `HelpTip` and `Consequence` are DATUM's
      `Toggletip` and `ConsequencePopover` under the same names; with
      0.4.0-rc.5 the reason on `Button` and `Checkbox` and the status
      line's action are DATUM's too (part of #761).
- [x] **U2. Element Properties** (UT7, UT8; R1 to R3; EP1 to EP19).
- [x] **U3. Menus and the status bar** (UT5; MN1 to MN9, SB1 to SB13). The
      status line's messages with Undo, and the tooltips shortened. No line
      under an unavailable menu item: chosen (a click, Enter or Space) or
      pointed at, it says why beside the menu, which stays open, and the
      reason is its description and said politely when chosen; a stand-in
      `MenuItem` in `ui/src/design/` until DATUM 0.4.0-rc.5 had one. Every edit's
      message in the status line, a proposal accepted included, has Undo
      while it is the last edit (part of #761).
- [x] **U4. No confirm for undoable edits** (R4, R6; DPu1, DPu2, DRm1 to
      DRm6). `PublicDialog`, `RemoveDialog`, `LineRemoveDialog` and
      `AcpRemoveDialog` go, with their keys; UT3's popup says the rest.
      Remove, Remove Line and Make public act at once; where more changed
      than what was chosen, the status line's sentence is also a popup on
      the canvas, at the node, or where the node or the line removed was
      drawn (the point its menu opened at). Remove ACP is two items of the
      line's menu, the second counting the confidence argument. Accepting
      a proposal that sets a public mark says what it changed in modules'
      sharing as the menu does (#753) (part of #761).
- [x] **U5. The other dialogs** (R5; DA, DR, DM, DP, DU, DRc, DAg, DAA,
      DAR, DRv, DF, DPk, DPr, DG). DAA2 as UT10 decides. A toggletip by a
      dialog's title is not part of the dialog's name: a stand-in `Dialog`
      in `ui/src/design/`, and DATUM's own slot since 0.4.0 (#1246). DAg1 and DAg3 are made on the dialog
      the web link (#773) left: its pairing states stay in the line under
      the checkbox (part of #761).
- [x] **U6. The export dialogs** (UT9; R7, R12; X1 to X11). Interactive
      Diagram…'s dialog keeps only what readers can see; what the file is
      and holds is said in the status line once it is written. Diagram as
      SVG… has no sentence: every module's choice counts its files as the
      core makes them, the Export button says what it makes, and how to
      pick where to split is behind a (?) by Split, drawn outside the
      group so it is not part of its name (part of #761).
- [x] **U7. The panels** (R8 to R11; W, N1, PP, RV, RQ, PB, the empty
      states). The welcome page has no sentence under its buttons: a file
      dragged over the window outlines it (R11), and what a pattern is and
      what the browser keeps are behind a (?). A repair is a button that
      names it, several a Repair menu, and one that cannot be made here
      Repair unavailable with its reason. While a proposal is previewed
      the Review tab's actions are unavailable, each saying why when
      tried; Nothing open has Show done beside it; a proposal's "after P1"
      is explained behind a (?); Still applies is said once done. The
      review request strip copies what to ask the agent (R9) and turns
      agents on (R10), in the browser opening Agents (MCP) for its pairing
      code (part of #761).
- [x] **U8. The long problem and refusal messages**, each at most 25 words,
      with the standard's clause in a toggletip on the problem row. The 23
      over 25 words are shortened, in English and Japanese, each still
      naming its elements, module and texts; a problem's words no longer
      cite the standard: its clause, and the rule a long sentence carried,
      are a (?) at the end of the row's code and requirement, which a
      pointer opens on any row without choosing it, and Tab reaches only
      on the row that is the list's stop (the chosen one, else the first). A
      unit test holds every problem and refusal message, and every row's
      toggletip, to 25 English words; U9 widens it. `af_agent::meanings` is
      unchanged (part of #761).
- [x] **U9. The guard** (UT11): the unit test of message length, with the
      list of content messages it allows. Every English message, problem,
      toggletip and refusal is at most 25 words, but `exportSvgNotice`,
      written into an exported SVG beside the fonts' licence; the pairing
      code's toggletip, which was 46 words, and the contract table's,
      which was 43, are two short sentences each. The pairing code's got
      its consent clause back on 7 December 2026, as the user asked: "you are
      asked first", in 25 words; it is the application that asks, not af-mcp. English counts
      agree in number (#780): a message's `{count}` chooses its singular,
      `<key>One`, through `Intl.PluralRules` in `messageForm`, and a
      message of several counts is made of counted pieces ("0 errors, 1
      warning"); a test fails on a count with a noun and no singular, or a
      count not named `{count}`. Japanese has no singulars (part of #761).
