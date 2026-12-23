# The desktop and the browser answer alike

The core is one, but it is reached in two ways: the desktop application calls
it through Tauri commands (`ui/src/core/tauriCore.ts` and `af-desktop`), the
web application as WebAssembly in a worker (`ui/src/core/wasmCore.ts` and
`af-wasm`). The type check holds both to the same interface, `Core.ts`. It
does not see an argument passed in another's place, a field dropped on the
way, or a refusal that became an exception. This does (#1496).

## How it works

The same steps are asked of each runtime through its real adapter, and every
answer is compared.

- **The steps** (`ui/contract/steps.ts`) are what a user does, on the samples
  of `testdata/sacm`: open, read all there is of a case, make each kind of
  edit, undo and redo, review, propose, accept and reject, use patterns, save.
  Among them are what must be refused: a revision that is past, an id there is
  not, a place GSN does not allow, an edit and an accept while a proposal
  stands in the way.
- **The browser** runs them on a page in Chromium.
- **The desktop** runs them in the debug build of `af-desktop`, in its own
  webview. A debug build loads its page from the development server's address,
  where the steps' page is served.
- **The comparison** (`ui/contract/compare.mjs`) holds the two to the same
  answers, call by call: outcomes, codes, revisions, ids, the diagram and the
  views, and the case and the review as they were saved.

## Run it

```bash
pnpm --dir ui wasm && cargo build -p af-desktop
node ui/contract/run.mjs web target/contract-web.json
node ui/contract/run.mjs desktop target/contract-desktop.json     # stop `pnpm --dir ui dev` first: it takes its port
node ui/contract/compare.mjs target/contract-web.json target/contract-desktop.json
```

A difference is named by the call, what it was asked and where in the answer
it is. This is a desktop adapter that was made to drop the language:

```text
- call 32, edits: setText("claim_1", "statement", "システムは安全である。", "ja")
    at /code
    browser: "AF-EDIT-127"
    desktop: (nothing)
```

In CI the Interface and the Desktop jobs run the steps, and the **Contract**
job compares them, on every pull request that touches the core, a shell or an
adapter. What each runtime said is kept three days with the run.

## Where they differ on purpose

`ui/contract/differences.mjs` lists it, each with why:

- `MEMBERS`: what one runtime serves and the other does not, such as a
  system dialog, a save with no question, or pairing with an agent by a code.
- `NOT_ASKED`: what both serve and the steps do not ask, with the tests that
  cover it: what waits for a person in a dialog, what the shell keeps for the
  user, the link to an agent.

An entry that no longer holds fails the comparison, and so does a member of
the core that is neither asked nor listed. A new call on `Core` therefore
needs a step, or a reason.

Three things are evened out before the comparison: when a report was saved; a
call that gives nothing, which is `undefined` from the worker and `null` from
Tauri; and places on the diagram that differ by less than a thousandth of a
pixel, as each target's maths library rounds.
