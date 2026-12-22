# A menu bar that lists every command (plan)

**Authority: plan, proposed.** This page says what the menu bar holds once
it lists every command, grouped by what the command acts on. The user
allowed the menu bar to depart from D9 of
[the diagram milestone](milestone-1-diagram.md) on 21 December 2026, and answered
the plan's two questions the same day (MB2, MB7). Once built, they are folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md),
D9 is amended, and this page is removed.

Written on 21 December 2026 against `main` at `f1a6b9f0`. Tracked in
issue #1453. Item 2 of the simplification proposal of 20 December 2026.

## The need

The menu bar has File, Edit and View. Much of what the application does is
found only by right-clicking, and the rest is not where a user would look
for it:

| Command | Where it is now | What it acts on |
|---|---|---|
| Add Goal, Strategy, … ; Challenge ▸ ; Move… ; Connect… ; Remove | A node's context menu only | The selected element |
| Ask an agent to review… / to challenge… | A node's context menu only | The review |
| Open Review…, Save Review, Save Review As…, Export Review… | File | The review |
| Your name for reviews… | Edit | The review |
| Second language… | Edit | The case |
| Agents (MCP)… | View | The review (the agents that take part in it) |
| Use pattern… | Edit, and a Goal's menu | The selected Goal, or the canvas |
| Keyboard shortcuts | Nowhere: the canvas has about fifteen, and only `aria-keyshortcuts` names them | — |
| The version, the licences | The version in the status bar; the application's licence and its components' licences nowhere in the application | — |

A context menu is a shortcut to commands the menu bar also lists; a command
that exists only on a right-click is one a user may never find, and one a
keyboard user reaches only by knowing Shift+F10.

## Decisions

| | Decision | Why |
|---|---|---|
| MB1 | The menu bar is **File · Edit · Element · Review · View · Help**, in English and Japanese **ファイル · 編集 · 要素 · レビュー · 表示 · ヘルプ** | Decided in principle by the user on 21 December 2026 (D9 departs). Grouped by the object acted on: the file, the last change, the selected element, the review, the window |
| MB2 | **Element** lists the selected element's commands, the same items and order as its context menu (#1450): the four core kinds, Add ▸, Challenge ▸, then Move…, Connect…, Remove. With nothing selected, it offers **New Module…** and **Use pattern…**, not Add Goal: on a case that has its top goal, a goal added there would be a second top goal, so the menu leads to a module or a pattern instead (decided by the user, 21 December 2026); with a line selected, the line's menu. One function makes both menus, so they cannot drift | A context menu is a shortcut to the menu bar. One list, two ways in |
| MB3 | **Review** holds: Ask an agent to review…, Ask an agent to challenge… (each on the selection, unavailable with its reason as now); New finding…; then Open Review…, Save Review, Save Review As…, Export Review…; then Your name for reviews… and Agents…. "Agents (MCP)…" is named **Agents…** (エージェント…): MCP is the protocol, not the task | Everything about the review in one place. Its file commands move out of File |
| MB4 | **File** keeps the case's files: New Case, New Pattern, Open…, Open Recent ▸, Import GSN…, Save, Save As…, Linked Files…, **Second language…** (**Add a second language…** while the case has none, #1482), Export ▸, Close | Second language changes the case's file (its texts' languages), as Linked Files does |
| MB5 | **Edit** keeps Undo and Redo. Use pattern… leaves it for Element, which offers it on a Goal and with nothing selected (step 1). It may stay short | Edit is where a user looks for Undo; a near-empty Edit is not a defect |
| MB6 | **View** keeps Panels, **Overview** or **Diagram** in the centre (#1488), Draw shared elements once, Development mode and Appearance ▸. Agents… leaves it (MB3) | View is the window |
| MB7 | **Help** holds **Keyboard Shortcuts** (a dialog listing the canvas's and the application's keys, from the same table the canvas reads, so it cannot drift), **Open the Example**, and **About Assurance Forge…**, a dialog (decided by the user, 21 December 2026) stating the version, the build, the licences (the application's and its dependencies'), the source link, and that it is made by Jesper Brännström | The canvas's keys are listed nowhere; the licences must be reachable in the application |
| MB8 | No command is removed. Every command that moves keeps its id and its unavailable reason; a context menu is unchanged by this plan, except the empty canvas's, which follows MB2 (step 1) | The simplification is in finding, not in less |
| MB9 | The desktop application uses the same menu bar, in the window (DATUM's `MenuBar`), as now: no native menu | One interface for both shells (CLAUDE.md); the native menu is a separate decision |

## Answered questions

1. **Element when nothing is selected:** New Module… and Use pattern…, not
   Add Goal (MB2).
2. **Help ▸ About:** a dialog with the version, the build, the licences and
   the maker (MB7).

## Steps

1. **The interaction** (done 21 December 2026): the interaction designer
   found DATUM's `MenuBar` carries the plan, and settled:
   - **F10** takes the keyboard to the menu bar, from anywhere but a
     dialog; a lone Alt and Alt+letter are not promised, as a browser
     takes them.
   - **Japanese titles** cannot be reached by typing their first letter;
     the arrows reach every item. A mnemonic is asked of DATUM
     (lasrod/datum-ui#333).
   - **Element always opens**: a selection that offers nothing shows
     "Nothing to do here", unavailable, with why, where its context menu
     does not open and the status bar says why.
   - **The empty canvas's menu** follows MB2 as Element does: Add Goal
     only while the module shown has no top goal (in a pattern, always),
     then Use pattern… and New Module….
   - **Duplicates are deliberate** where a context menu has a command the
     menu bar also lists elsewhere (Ask an agent… in Element and Review):
     Element is the context menu.
   - **Step 4 needs** a typed table of the canvas's keys, which `KEYS`,
     the key handler and the dialog all read, and a list of the
     dependencies' licences made at build time.

   What it was asked: the
   `datum-ui-experts:ui-interaction-designer` checks MB1 to MB7 against
   DATUM's `MenuBar`, the menus' lengths, and the keyboard path (F10 or
   Alt to the menu bar, arrows, and the menu bar's accelerators in
   Japanese). A part DATUM lacks is raised with DATUM.
2. **Element and the shared menu (MB2)**: the node, line and canvas menus
   made by one function in `addMenu.ts`, which both the context menu and
   the Element menu render. e2e: each item reached from Element does what
   its context-menu twin does, in both languages.
3. **Review, File, Edit, View (MB3 to MB6)**: the moves, with the e2e specs
   that open these items from their new menus.
4. **Help (MB7)**: Keyboard Shortcuts from the canvas's key table, Open the
   Example, About.
5. **D9 amended** in [the diagram milestone](milestone-1-diagram.md),
   `ARCHITECTURE.md` updated, and a changelog fragment.

Each step is its own pull request, with the design reviewer on each and the
accessibility auditor on steps 2 and 4, where focus and keys change.
