# The interface's views as parts that are added

**Authority: plan, decided and built.** Tracked in #1669. Written on 25 December 2026
from the code at `79910a2e`, and agreed by the maintainer the same day, to be
built before 1.0. Nothing here changes what a user sees.

## The need

A view of the case, such as the Overview, should be a part that can be written,
tested and added by itself. Today it is spread through the workspace.

`ui/src/App.tsx` has 4,678 lines. To add the Overview to it took:

- its state (which opening it is shown for, the change file held, the drafts of
  decisions), and the effects that close it;
- its entry in the switch over the diagram, and in the View menu;
- its element over the canvas, with about 65 lines of properties;
- its words among all others in `i18n/messages.ts`.

The next view would add the same again. The boundaries say a new feature's
state starts in the feature's folder ([boundaries](../architecture/boundaries.md)),
and there is no way yet for the rest of it to follow.

With views as parts:

- a view is found, changed and removed in one folder;
- `App.tsx` gets smaller, and does not grow with each view;
- an application built from this code can show views of its own without changing
  `App.tsx`.

## Decisions

| | Decision | Why |
|---|---|---|
| IV1 | **A view is a value**: its id, its words, when it is offered, and a component. `App` is given the list of them, and names none | One place to read what a view is. `App` handles every view the same way |
| IV2 | **The list is made in one file**, `ui/src/views.ts`, which only `main.tsx` imports, and is fixed while the application runs | An application with other views passes another list. A fixed list needs no registration, order of loading or removal |
| IV3 | **The first kind is a centre view**: what stands in place of the diagram. The Overview is the first in the list. The diagram is not in it, as every other view returns to it | The Overview exists and has tests, so they show the change breaks nothing. Panels are a list inside `App` already, and can follow in a step of their own |
| IV4 | **A view is given a small, named set**: the core, the revision, the interface's language, the selection, whether it is shown, and what it may ask for: show an element, show a module, open a panel | What a view may do to the workspace can be read in one type. Handing it everything `App` holds would move the tangle, not end it |
| IV5 | **Its component is there while a file is open**, and draws nothing and asks the core nothing while hidden. Another file starts it anew | Its state is its own and outlives a look at the diagram, as the Overview's change file must |
| IV6 | **A menu entry of a view is data**: the menu, the words, and an action. Choosing it tells the view the action, and the view shows itself once it has something to show | Review ▸ Open Change File… is this today, by hand. The menu bar keeps the order and the rules of MB1 to MB9 |
| IV7 | **A view brings its words**, in English and Japanese, as one value whose type fails to compile when a language lacks one | As `messages.ts` holds them now. Words more than one part uses stay there |
| IV8 | **The worker is told which core to load.** `wasm.worker.ts` becomes a few lines that name the compiled core and hand it to code that serves any with the same calls | The code that carries calls is apart from the file it loads, and can be tested with a small one |
| IV9 | **No promise between releases.** This is the interface's inside, as [compatibility](../engineering/compatibility.md) says of the page's TypeScript | A public interface for plugins would have to be kept, and nobody has asked for one |

## What a view must not do

The rules stand for every view: the libSACM document is the only model, and a
view derives from it; a change is a command to the core; the core sends codes
and the view words them; DATUM comes in through `design/`. The lint rule
`af/boundaries` reads a view's folder as it reads any feature's, and gets one
rule more: `App.tsx` imports no view.

## Left out

| Left out | Why |
|---|---|
| Views loaded while the application runs, from a file or an address | Code from outside in a page that holds a safety case. Not wanted |
| Splitting the rest of `App.tsx` | Worth doing, and larger. This takes out one feature whole |

## Steps

Each is a pull request with no change a user can see, checked by the tests the
Overview has now.

1. **Built.** **The Overview's state moves to `overview/`** as it stands, behind
   one component, `OverviewCentre`. `App` still names it. This is most of the work, and useful even
   if nothing follows.
2. **Built.** **The type of a centre view, and the list** (IV1 to IV5, IV7). The switch,
   the View menu and what covers the canvas read the list. A test gives `App` a
   second view, made for the test, and shows it, hides it and keeps its state.
   As built:
   - The type is `CentreView` in `ui/src/shared/centreView.ts`, the list
     `ui/src/views.ts`, and the Overview's entry `ui/src/overview/view.ts`.
   - A view is given more than IV4 names: the case's title, outline and
     packages, which `App` has read already, and the review, as one named
     part with what the Overview reads and changes of it. The change file is
     a part of its own.
   - The review report and the status line word some decisions as the
     Overview does; those words stay in `messages.ts`.
   - The second view is `ui/src/testView.tsx`, in the browser tests' build
     alone, so that the real application and core are what is tested
     (`ui/e2e/centre-views.spec.ts`).
3. **Built.** **Menu entries as data** (IV6), with Open Change File… first. As built:
   - An entry is `CentreViewEntry` in `ui/src/shared/centreView.ts`: the menu,
     the action, and its name with why it is unavailable where its view is not
     offered. With no file open every entry says the same.
   - The view is not shown at once, as this page first said: a dialog
     cancelled, or a file refused, leaves the user where they were, as before.
   - The action is called within the user's press, as a browser opens a file
     dialog only then.
   - Which change file is held, and choosing one, moved to `overview/`; `App`
     passes on only the two commands of the document that hold and close it.
   - Review is the one menu a view can add to. Another is a line in the type
     and a place in the menu bar, when a view needs it.
4. **Built.** **The worker and its core** (IV8). As built:
   - `ui/src/core/serveCore.ts` serves a compiled core: its download, its
     calls, its end when a call traps. `wasm.worker.ts` names the core's file,
     its glue and the export module, and hands them over.
   - The worker's tests give it a core of their own, and no longer replace
     the compiled one's file.
   - The page's side needed no change: `loadingWorker` and `createWasmCore`
     take what makes the worker, and make this one where none is given.
   - Since then the start is `startApplication` in `ui/src/application.tsx`,
     given the views and, where the core is another, what makes its worker:
     an application's own entry page is `main.tsx`'s few lines. A core started
     after Cancel stopped an open comes from the same worker; it was always
     this one's.

Since then too, `startApplication` takes further patterns that ship with an
application ([the library](pattern-templates.md), T6).

Added since, as views need it:

- `select` chooses an element and stays in the view; `showElement` leaves for
  the diagram.
- `holds` says what a view holds that is not saved. Before the file closes or
  is replaced, and before the page or the window goes, it is asked about first,
  then the review, then the case (`useSaveGuard`).

What to watch:

- **Focus.** Showing and leaving the Overview moves the focus with care
  (WCAG 2.4.3), partly in `App`. The end-to-end tests of the Overview and of
  the change file cover it, and each step runs them in all three browsers.
- **Start-up** (step 4). The worker tells how far the download is and why it
  failed (#1110, #1382), and a bundler must see the file's name written out.
- **Speed.** A hidden view must not ask the core at each edit.

Every step is class 2 but the new rule for `App.tsx`'s imports, a boundary, in
step 2 (class 3), approved with this plan.

## When

Now, well before 1.0 (9 February 2027). This page first proposed to wait until
after it, as the steps touch the interface's largest file and show a user
nothing. The maintainer chose to start: a fault then has weeks to show, not
days. No step is merged in the last two weeks before the release.
