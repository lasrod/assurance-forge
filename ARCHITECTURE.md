# Architecture

This file describes the shape of Assurance Forge and the rules its code follows.
It is kept short and current; each part is described in detail, with the
decisions behind it, in a page of its own ([In detail](#in-detail)). What was
decided before the Rust version was begun is in the
[Phase 0 page](docs/roadmap/rust-rebuild-phase-0.md).

## Goals

1. **GSN for people, SACM underneath.** Users work in GSN. The tool stays simple
   without preventing anyone from building an argument the way the standards
   intend.
2. **The case belongs to the user.** A case is a standard SACM 2.3 XMI file. The
   tool never silently changes or reinterprets an argument, and nothing leaves
   the machine without consent.
3. **One model.** The SACM document is the only model. Everything shown is
   derived from it; every change is a SACM operation.
4. **Fast to change.** A small change is checked in seconds locally and in
   minutes in CI.
5. **Desktop and web.** The tool runs as a standalone desktop application,
   built with Tauri, and as a web application in the browser, with the core
   compiled to WebAssembly. Both have the same interface and the same core;
   only the shell differs. Where the browser cannot reach what the desktop
   does, the exceptions, each decided by the user, are listed with the rule
   in [Rules](#rules).

## The shape

```mermaid
flowchart LR
    User([Safety engineer]) --> App[Assurance Forge<br/>desktop or web app]
    Agent([User's AI assistant]) --> Mcp[MCP server]
    Mcp --> App
    App --> File[(SACM XMI file<br/>and its .af folder)]
    Agent -. its user's own account .-> Model([The agent's model])
```

```mermaid
flowchart LR
    subgraph frontend["ui/ (React, DATUM, Canvas2D): the same code in both shells"]
        app[App: workspace and panels] --> view[useViewport<br/>view and selection]
        app --> doc[useDocument<br/>answers from the core]
        view --> canvas[DiagramCanvas<br/>draw.ts]
        doc --> core[Core.ts<br/>one interface]
    end
    core -->|browser: postMessage| wasm[af-wasm<br/>in a Web Worker]
    core -->|desktop| desktop[af-desktop<br/>Tauri commands]
    client([the user's agent]) -->|MCP, stdio| mcp[af-mcp<br/>a case on a file]
    wasm --> api[af-api<br/>Core: revision, queries, commands]
    desktop --> api
    mcp --> api
    mcp --> agent[af-agent<br/>tools, schemas, codes]
    api --> agent
    desktop --> files[af-files<br/>written whole]
    desktop --> connect[af-connect<br/>the user's AI tools set up]
    connect --> files
    connectapp[af-connect-app<br/>Assurance Forge Connect] --> connect
    mcp --> files
    mcp -.->|"pipe or socket, token (step 2)"| link[af-link<br/>the link to the application]
    desktop -.-> link
    core -.->|"WebSocket to 127.0.0.1, pairing code (step 3)"| mcp
    api --> session[af-session<br/>document, revisions, undo]
    session --> gsn
    session --> terms
    session --> registers
    api --> layout[af-layout<br/>text, placement, lines, render model, SVG tree]
    api --> export[af-export<br/>SVG file, interactive page, website kit, font subsets, zip]
    export --> layout
    wasm -.->|first export| xwasm[af-export-wasm<br/>packs the faces, loaded on the first export]
    xwasm --> export
    api --> problems[af-problems<br/>the problem list]
    api --> gsn[af-gsn<br/>GSN view of SACM, well-formedness]
    api --> find[af-find<br/>find in a case]
    find --> gsn
    find --> terms
    api --> terms[af-terms<br/>glossary, texts, term uses, term edits]
    api --> registers[af-registers<br/>evidence register, locations]
    api --> sccg[af-sccg<br/>SCCG catalogue, roles, pre-checks]
    api --> review
    problems --> review
    problems --> sccg
    problems --> registers
    problems --> terms
    sccg --> gsn
    sccg --> terms
    sccg --> sacm
    review[af-review<br/>findings, proposals] --> sccg
    review --> session
    review --> gsn
    review --> terms
    review --> sacm
    registers --> gsn
    registers --> terms
    layout --> gsn
    problems --> gsn
    gsn --> terms
    terms --> sacm
    gsn --> sacm[sacm: libSACM<br/>model, XMI, validation]
    api --> sacm
```

Everything from `af-api` down is pure: it builds for `wasm32-unknown-unknown`
and does no I/O. The shells read files and fonts and hand in bytes. af-mcp is
a shell too: the agent's, with no interface.

### Crates and folders

| Crate or folder | Owns |
|---|---|
| [`sacm`](docs/architecture/crates.md#sacm) | The SACM model, XMI, validation and edits: [libSACM](https://github.com/lasrod/libSACM), from crates.io |
| [`af-gsn`](docs/architecture/crates.md#af-gsn) | The GSN view of a document, the GSN commands as SACM operations, and the well-formedness checks |
| [`af-terms`](docs/architecture/crates.md#af-terms) | The case's terminology, and the language a text is read in |
| [`af-weblink`](docs/architecture/crates.md#af-weblink) | Web addresses in a case's text |
| [`af-problems`](docs/architecture/crates.md#af-problems) | The problem list, from every check |
| [`af-registers`](docs/architecture/crates.md#af-registers) | The registers: evidence, and the claims it supports |
| [`af-find`](docs/architecture/crates.md#af-find) | Find in a case: what matches, in which order, and why |
| [`af-changes`](docs/architecture/crates.md#af-changes) | What a change to the product affects: the change file, and the evidence to look at again |
| [`af-sccg`](docs/architecture/crates.md#af-sccg) | The Safety Case Core Guidelines catalogue and its pre-checks |
| [`af-review`](docs/architecture/crates.md#af-review) | Findings, proposals, review packets and reports |
| [`af-layout`](docs/architecture/crates.md#af-layout) | Text measurement, placement and lines; the render model and its SVG tree |
| [`af-export`](docs/architecture/crates.md#af-export) | The diagram as a file: SVG, interactive page, website kit |
| [`af-session`](docs/architecture/crates.md#af-session) | The open document: revisions, change records, undo |
| [`af-rebuild`](docs/architecture/crates.md#af-rebuild) | A test tool: the samples built again with the core's own commands |
| [`af-agent`](docs/architecture/crates.md#af-agent) | What an agent may ask over MCP: tools, schemas, the meaning of each code |
| [`af-api`](docs/architecture/crates.md#af-api) | The frontend contract: `Core`, its queries and commands |
| [`af-wasm`](docs/architecture/crates.md#af-wasm) | The browser shell: `af-api` as WebAssembly |
| [`af-export-wasm`](docs/architecture/crates.md#af-export-wasm) | The browser's export, loaded when first used |
| [`af-mcp`](docs/architecture/crates.md#af-mcp) | The MCP server the user's agent launches |
| [`af-files`](docs/architecture/crates.md#af-files) | A file written whole or not at all, and where a path leads |
| [`af-connect`](docs/architecture/crates.md#af-connect) | The user's AI tools set up to start af-mcp |
| [`af-window`](docs/architecture/crates.md#af-window) | The window both desktop programs open, and what it may reach |
| [`af-connect-app`](docs/architecture/crates.md#af-connect-app) | Assurance Forge Connect: the AI tools set up for a user of the web application |
| [`af-link`](docs/architecture/crates.md#af-link) | The link between af-mcp and the open desktop application |
| [`af-desktop`](docs/architecture/crates.md#af-desktop) | The desktop shell, on Tauri |
| [`xtask`](docs/architecture/crates.md#xtask) | Checks and generators for the repository |
| [`ui/`](docs/architecture/crates.md#ui) | The interface: React, DATUM and a Canvas2D |
| [`ui/website/`](docs/architecture/crates.md#uiwebsite) | Makes the website's files in `docs/af/` |
| [`ui/kit-sites/`](docs/architecture/crates.md#uikit-sites) | Tries the website kit in each documentation system |
| [`deploy/web/`](docs/architecture/crates.md#deployweb) | The web application's hosting |

A crate is added when it can be built and tested without the rest.

### How a change flows

1. The frontend sends a **command**: a requested change.
2. The session expands it into SACM operations and applies them all or not at
   all.
3. A successful command produces one **change record** (revision, command,
   mutations, origin) on the session's change stream.
4. Views are derived again from the new revision, and the frontend receives an
   **event**.
5. The frontend asks for the **views** it shows. Each carries its revision, and
   an answer older than what is on screen is dropped.

The interface, AI review and MCP agents all use the same commands. Selection,
pan, zoom and open panels stay in the frontend.

### Files

One case is one SACM XMI file. Review findings and proposed changes live in
the session, and are kept by saving a review report beside the case
([plan](docs/roadmap/review-and-agents.md), RA6); nothing of a review is
written into the SACM file or a side folder. The recovery copy is the one
working state kept outside the file.

## In detail

Each page describes one part as it is built, with the decisions behind it.
The code cites a decision by its code, such as DL6.

| Page | Says | Decisions |
|---|---|---|
| [Crates and folders](docs/architecture/crates.md) | What each part owns, and what of it is built | |
| [Who owns what state](docs/architecture/state.md) | Which part of the code owns each piece of state, and when it changes |  |
| [From a file to pixels](docs/architecture/file-to-pixels.md) | What happens between opening a file and drawing its diagram |  |
| [Boundaries](docs/architecture/boundaries.md) | What each crate and each part of the interface may use, which checks hold it, and how to change it |  |
| [How it is checked](docs/architecture/checks.md) | The tests and tools, where they are and where they run |  |
| [A new case](docs/architecture/new-case.md) | Starting a case with no file, and the `.sacm` file name | NC1 to NC6 |
| [A second parent](docs/architecture/second-parent.md) | An element supported from more than one place | SP1 to SP11 |
| [Shared leaves](docs/architecture/shared-leaves.md) | An element used by several others, drawn once or once for each | SL1 to SL8 |
| [Japanese faces on demand](docs/architecture/japanese-faces.md) | The web application fetches the Japanese faces only when a text needs them | JF1 to JF6 |
| [Review findings](docs/architecture/review-findings.md) | What a finding is, and how it follows the case | FI1 to FI16 |
| [Review proposals](docs/architecture/review-proposals.md) | A proposed change, and what accepting it does | PP1 to PP11 |
| [Review packets](docs/architecture/review-packets.md) | What a reviewer, or an agent, is given for one node | PK1 to PK9 |
| [The Review tab as one list](docs/architecture/review-tab.md) | How the Review tab lists what is to be done | RT1 to RT10 |
| [The menu bar](docs/architecture/menu-bar.md) | What each menu holds, and where the diagram's keys are listed | MB1 to MB9 |
| [Find](docs/architecture/find.md) | What a search of a case finds, in which order, and what it says when it finds nothing | FN1 to FN16 |
| [Review reports](docs/architecture/review-reports.md) | The file a review is saved in | RR1 to RR12 |
| [Saving what an agent's work changed](docs/architecture/agent-save.md) | How an agent learns what is saved, and how it saves | SG1 to SG10 |
| [Agents over MCP on a file](docs/architecture/agents-on-a-file.md) | af-mcp on a case file, in the folders allowed it | MF1 to MF27 |
| [Agents over MCP on the desktop](docs/architecture/agents-on-the-desktop.md) | af-mcp on the case open in the desktop application | DL1 to DL23 |
| [The web link](docs/architecture/web-link.md) | af-mcp on the case open in the browser | WL1 to WL12 |
| [Distribution](docs/architecture/distribution.md) | Packages, the plugin and the bundle, and the web hosting | DI1 to DI15 |
| [Milestones](docs/architecture/milestones.md) | What was built with each milestone, and what is planned | |

## Rules

| Rule | Enforced by |
|---|---|
| Every crate down to `af-api` is pure: no file system, network, threads or clock. Those arrive through traits the shells implement. | `cargo xtask architecture`, against [the boundaries](docs/architecture/boundaries.md), and CI's build of these crates for `wasm32-unknown-unknown` |
| The application calls no AI provider and stores no API key: a model is reached only by the user's own agent over MCP ([plan](docs/roadmap/review-and-agents.md), RA1). | Review; no crate does network I/O but the shells |
| Only `af-desktop`, `af-connect-app`, `af-window`, `af-mcp`, `af-files`, `af-connect`, `af-link` and `af-wasm` touch the outside world. `xtask`, a tool for the repository and not part of the application, reads its files; the website's command (`ui/website/`), another, fetches IBM Plex from npm and writes `docs/af/`. | The first rule: each crate's layer and what it uses are in `docs/architecture/boundaries.toml` |
| Every feature works in the desktop and the web application. The interface talks to the core through one interface with two implementations, Tauri commands (`ui/src/core/tauriCore.ts`) and `af-wasm` in a Web Worker (`ui/src/core/wasmCore.ts`). The exceptions, each decided by the user because a browser cannot reach the user's files, and each refused in the browser with a code of its own before anything is asked: an agent's `save` and `save_review` (AF-MCP-035; question 4 of #1045, DL21), and an agent's read of the file a Solution or Context cites (AF-MCP-037; question 3 of #1025, DL22). | Both implement `ui/src/core/Core.ts`, which the type check enforces; the same steps run on both real cores and every answer is compared ([docs/testing/contract.md](docs/testing/contract.md)), where they differ listed in `ui/contract/differences.mjs`; the interface tests drive the web build only |
| Each part of the interface imports only what stands below it: DATUM through `ui/src/design/`, the core through `ui/src/core/`. | The lint rule `af/boundaries` ([the boundaries](docs/architecture/boundaries.md)) |
| Layout decisions are made in `af-layout`. The interface draws the render model and does not place, size or route anything. | Review |
| No `unsafe`. | `unsafe_code = "forbid"` in the workspace lints |
| The desktop's webview never leaves the application's page. A navigation to another origin and every new window are refused (`af-desktop`'s `guard`); the page reaches the system's browser only through the shell's two commands, `open_address` for an address the open case holds and `open_product_address` for one on the product's fixed list or among the links of the changelog built in (#1577, #1741) (CS9, CS11, CS12 of the [clickable solutions plan](docs/roadmap/clickable-solutions.md), #1081). | `guard`'s tests, `crates/af-desktop/tests/address.rs`, and the **Desktop configuration** job, which refuses a main window Tauri would make from the configuration (`create` not false); that `main_window` attaches the guard is held by review and was checked once in the running desktop over WebView2 CDP (#1081) |
| The core sends codes and arguments, never sentences. The frontend translates. | Partly: `crates/af-agent/tests/meanings.rs` and the interface's word tests; the rest by review ([what a reviewer must check](docs/architecture/boundaries.md#what-a-reviewer-must-check)) |

## What is deliberately absent

- A second model of the argument. There is no GSN model that can be edited.
- A project format, manifest or file hashing.
- Sentences in the core. Text for people is produced in the frontend.

## Repository layout

| Path | Holds |
|---|---|
| `crates/` | The Rust workspace |
| `ui/` | The interface |
| `distribution/` | The sources of the Claude Code plugin (`claude-code/`) and the Claude Desktop bundle's manifest with its schema (`mcpb/`), which `cargo xtask distribution` makes into files ([distribution](docs/architecture/distribution.md)) |
| `deploy/web/` | The web application's hosting: its headers, the Worker's configuration and what deploys it ([distribution](docs/architecture/distribution.md), #562) |
| `fuzz/` | The fuzz targets (`cargo-fuzz`, SR9): a workspace of its own on a dated nightly toolchain, with their seeds and dictionaries |
| `scripts/nightly/` | The checks run on the maintainer's machine before a release, and ZAP's rules for the nightly run on GitHub ([docs/testing/nightly.md](docs/testing/nightly.md)) |
| `docs/` | The documentation site: roadmap, standards notes, reference; `docs/af/`, the website's files (X6), made by `ui/website/files.mjs` |
| `testdata/sacm/` | Sample SACM files |
| `testdata/rebuild/` | The core rebuild's known gaps, `gaps.toml`, each with the user's ruling (RB6) |
| `testdata/fonts/` | Faces for the layout's tests |
| `assets/` | The brand mark, the shield (`brand/`: `shield.svg`, `shield-flat.svg` and `BRAND.md`; the website, lasrod/assurance-forge-site, copies the SVGs: assurance-forge-site#4), and the application's icons made from it by `pnpm --dir ui icons` (#563) |
| `examples/` | Example cases (submodule) |
| `external/safety-case-core-guidelines/` | The SCCG catalogue (submodule) |
