# Boundaries

What each part may use, and how that is checked. The rules themselves are in
[ARCHITECTURE.md](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#rules);
this page says which of them a check holds, which a reviewer must, and how to
change one.

```bash
cargo xtask architecture   # the crates; a second once xtask is built
pnpm --dir ui check        # the interface, with its types, lint and tests
```

CI runs the first in its **Capabilities** job and the second in **Interface**,
both of which a pull request must pass.

## The crates

[`boundaries.toml`](boundaries.toml) puts each crate in a layer and names what
it uses. It is the crates' graph, not a limit above it: a dependency missing
from it and a row no crate needs both fail.

| Layer | What it is | May use |
|---|---|---|
| pure | The model, its views, checks and answers | Pure crates, and outside the workspace only what its row names |
| shell | What gives the pure crates a file system, a network, a clock, a browser or a window | Pure crates and shells |
| tool | What works on the repository | Anything; nothing of the application uses it, tests aside |

The check also reads the code of each pure crate and refuses a name in `std`
that reaches the outside world, and printing. It follows the modules from
`lib.rs`, and leaves out comments, strings and what is under `#[cfg(test)]`.

**What it does not show.** It finds what a source names, not what a dependency
does, nor what is behind a macro of a dependency. A pure crate that reached the outside world through a new dependency
would pass it once the row named that dependency. Three other things stand
there: the row is reviewed, the crates are built for
`wasm32-unknown-unknown`, where most of `std`'s access fails, and `deny.toml`
refuses the HTTP clients. That what is built there, `af-wasm` and
`af-export-wasm`, uses every pure crate is itself checked.

## The interface

`ui/eslint/boundaries.js` holds the lists, and the lint rule `af/boundaries`
reads each import with them:

- **DATUM and its icons** come in through `design/`, and Tauri through
  `core/tauriCore.ts`. A package that is not listed is refused.
- **The core** is asked through `core/Core.ts`. The compiled core is loaded in
  `core/`, and the two adapters are chosen between in
  `application.tsx`, which starts the application in a page.
- **The folders below the features** (`core/`, `fonts/`, `design/`, `i18n/`,
  `shared/`, `canvas/`) do not import a feature. `viewer/`, a program of its
  own, imports three modules by name.
- **The workspace** (`App.tsx`) and the open document it holds (`document/`)
  are imported by nothing.
  `App.tsx` puts the features together; the state of one feature is a hook in
  that feature's folder, such as `agents/useAgents.ts`, `diagram/useMoving.ts`
  or `shell/useSaveGuard.ts`. A new feature's state starts there, not in
  `App.tsx`.
- **A view of the centre**, what stands in place of the diagram, is a folder
  with a `view.ts` that says what `shared/centreView.ts` asks. `views.ts` lists
  them, `main.tsx` alone hands the list to `startApplication`, and `App.tsx` imports none. A
  new view is a line in `views.ts` and its folder in the rule's `centreViews`.
  What it adds to a menu is an entry in its `view.ts`, not a line of the menu bar.
  What an agent reads of it beside the case (MF28) is in `agentsRead` there, which
  the question whether the agent may read then names.
- **The open document**: in `document/`, `useDocument.ts` holds what is on
  screen and sends each change; `reads.ts` reads what the core derives from the case; and a command
  goes in the group of what it changes, such as `useEvidenceCommands.ts`,
  which takes what it needs of `Edits`.
- **What is outside `src/`** is imported only as types, from the core's contract
  (`crates/af-api/bindings/`); the example case is the one exception.
- **What is outside the page**, such as `fetch`, `WebSocket`, `indexedDB` or a
  worker, is used in `core/`.

A type may be imported from anywhere, except from the compiled core: with
`import type` it leaves no code behind. Features may import each other, and `localStorage` may be used
for a preference.

## What a reviewer must check

No check here holds these:

- **Layout is decided in `af-layout`.** Only that crate may use the text
  shaper and the line breaker, which its row holds. That the interface sets no
  position or size of its own is seen only by reading it.
- **The core sends codes, not sentences.** `crates/af-agent/tests/meanings.rs`
  fails on a code that an agent can meet and that has no meaning, and the
  interface's tests hold its words for the GSN rules in both languages. That an
  argument beside a code is not a sentence is seen only by reading it.
- **The interface decides nothing of the domain.** No import tells a rule of
  GSN written in TypeScript from the wording of one.
- **What a new external dependency does.**

## Changing a boundary

Change the list in the same pull request as the code, and say there why the new
direction is right. Prefer moving what two parts need below them both.

An exception is for one file and one name, and carries its reason:
`[[exception]]` in `boundaries.toml`, or `exceptions` in
`ui/eslint/boundaries.js`. One that is no longer needed fails the check. Do not
turn the check off: `eslint-disable` for `af/boundaries`, or a crate moved to
another layer to pass, is a change of the architecture without its reason.
