# The menu bar

The menu bar lists every command, grouped by what the command acts on. A
context menu is a shortcut to commands the menu bar also lists: a command
only on a right-click is one a user may never find. The user allowed it to
depart from D9 of
[the diagram milestone](../roadmap/milestone-1-diagram.md) on 21 December
2026, and answered its two open questions the same day (MB2, MB7). Built by
23 December 2026 (#1453).

| | Decision | Why |
|---|---|---|
| MB1 | The menu bar is **File · Edit · Element · Review · View · Help**, in English and Japanese **ファイル · 編集 · 要素 · レビュー · 表示 · ヘルプ** | Decided in principle by the user on 21 December 2026 (D9 departs). Grouped by the object acted on: the file, the last change, the selected element, the review, the window |
| MB2 | **Element** lists the selected element's commands, the same items and order as its context menu (#1450): the four core kinds, Add ▸, Challenge ▸, then Move…, Connect…, Remove. With nothing selected, it offers **New Module…** and **Use pattern…**, not Add Goal: on a case that has its top goal, a goal added there would be a second top goal, so the menu leads to a module or a pattern instead (decided by the user, 21 December 2026); with a line selected, the line's menu. One function makes both menus, so they cannot drift | A context menu is a shortcut to the menu bar. One list, two ways in |
| MB3 | **Review** holds: Ask an agent to review…, Ask an agent to challenge… (each on the selection, unavailable with its reason as now); New finding…; then Open Review…, Save Review, Save Review As…, Export Review…; then Your name for reviews… and Agents…. "Agents (MCP)…" is named **Agents…** (エージェント…): MCP is the protocol, not the task | Everything about the review in one place. Its file commands move out of File |
| MB4 | **File** keeps the case's files: New Case, New Pattern, Open…, Open Recent ▸, Import GSN…, Save, Save As…, Linked Files…, **Second language…** (**Add a second language…** while the case has none, #1482), Export ▸, Close | Second language changes the case's file (its texts' languages), as Linked Files does |
| MB5 | **Edit** keeps Undo and Redo. Use pattern… leaves it for Element, which offers it on a Goal and with nothing selected (step 1). It may stay short | Edit is where a user looks for Undo; a near-empty Edit is not a defect |
| MB6 | **View** keeps Panels, **Overview** or **Diagram** in the centre (#1488), Draw shared elements once, Development mode, Hide recent files (#1899) and Appearance ▸. Agents… leaves it (MB3) | View is the window |
| MB7 | **Help** holds **Keyboard Shortcuts…**, a dialog of the diagram's keys, the application's and those of a text being written; **Your first case…**, an offline guide to the kettle example (#1278); **Explore an example**; **What's New…** (#1577), the changelog, which the version at the menu bar's end opens too; and **About Assurance Forge…**, a dialog (decided by the user, 21 December 2026) with the version, the build, the licences (the application's and its dependencies'), the source link, and that it is made by Jesper Brännström. The diagram's keys are one table (`ui/src/canvas/keys.ts`) that the canvas answers by, `aria-keyshortcuts` is made from and the dialog lists, so none can say another thing than the canvas does | The canvas's keys were listed nowhere; the licences must be reachable in the application |
| MB8 | No command is removed. Every command that moves keeps its id and its unavailable reason; a context menu was left as it was, except the empty canvas's, which follows MB2 | The simplification is in finding, not in less |
| MB9 | The desktop application uses the same menu bar, in the window (DATUM's `MenuBar`), as now: no native menu | One interface for both shells (AGENTS.md); the native menu is a separate decision |

## How it behaves

- **F10** takes the keyboard to the menu bar, from anywhere but a dialog, and
  Escape on a title goes back. A lone Alt and Alt with a letter are not
  promised, as a browser takes them.
- **Element always opens.** A selection that offers nothing shows "Nothing to
  do here", unavailable, with why, where its context menu does not open and
  the status bar says why.
- **The empty canvas's menu** follows MB2 as Element does: Add Goal only while
  the module shown has no top goal (in a pattern, always), then Use pattern…
  and New Module….
- **Duplicates are deliberate** where a context menu has a command the menu
  bar also lists elsewhere (Ask an agent… in Element and Review): Element is
  the context menu, made by the same code (`ui/src/diagram/addMenu.ts`,
  `ui/src/diagram/selectionMenuItems.tsx`).
- **The licences** About shows are listed when the interface is built
  (`ui/scripts/licences.mjs`).
- **What's New…** shows the build's own changelog, read as the interface is
  built from `CHANGELOG.md` and `changes/` (`ui/scripts/changelog.mjs`), from
  0.4.0-alpha.1 on. What is not yet released comes first in a build that has
  some. The page reads `/changelog.json` once, when it is idle after the
  start, so it shows with no connection. Its text is English in either
  language (decided by the user, 23 December 2026), and is drawn as text,
  never as HTML.
