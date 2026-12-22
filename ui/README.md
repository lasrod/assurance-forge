# The interface

React and TypeScript, built with [DATUM](https://github.com/lasrod/datum-ui)
and drawn on a Canvas2D. The same code runs in the desktop application and in
the browser. The commands are in [Building and checking](../docs/engineering/development.md), and how it fits
the rest is in [`ARCHITECTURE.md`](../ARCHITECTURE.md).

| Folder in `src/` | Holds |
|---|---|
| `App.tsx`, `useDocument.ts` | The workspace, and the open case with the core's answers for it |
| `core/` | The one way to the core: Tauri's commands on the desktop, a Web Worker in the browser |
| `canvas/` | The diagram's drawing, view, selection and dragging |
| `diagram/` | What stands around the canvas: the navigator, the legend, the zoom bar, the add menu, connecting |
| `properties/` | Element Properties and its fields |
| `panels/` | Problems, Glossary, Evidence, Claims and evidence, Guidelines |
| `review/` | Findings, proposals, packets, review requests and reports |
| `agents/` | Agents (MCP): setup, pairing, what an agent asks |
| `patterns/` | The pattern library and the use of a pattern |
| `modules/` | Modules, away elements, contracts and linked files |
| `languages/` | A case's languages and its untagged texts |
| `export/` | The export dialogs, their words and the website kit's README |
| `viewer/` | The interactive diagram an export carries: a program of its own |
| `shell/` | The menu bar, the welcome page, starting, saving's words and recovery |
| `shared/` | Small parts several folders use |
| `design/` | The only place that imports DATUM |
| `i18n/` | Every word shown, in English and Japanese |
| `fonts/` | Reading the faces |

A file's unit tests stand beside it. `e2e/` holds the browser tests.
