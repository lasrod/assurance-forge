# Assurance Forge

Assurance Forge is an open-source tool for building, reviewing and navigating
safety cases. Engineers work in Goal Structuring Notation (GSN); the case is
stored as standard SACM 2.3 XMI, so it is never locked into the tool.

## Status

**Assurance Forge is being rebuilt in Rust, and `main` is where that happens.**
Its latest release is 0.4.0-alpha.2. It opens a SACM 2.3 file and shows its
argument as a GSN diagram, in a desktop application and in the browser. Elements can be added and removed
and their text edited, with undo and redo, and the case saved back to SACM 2.3
XMI, with a recovery copy kept while changes are not saved.

| | |
|---|---|
| This branch | The Rust rebuild: an editor, with review against the guidelines and your own agent over MCP. See [`ARCHITECTURE.md`](ARCHITECTURE.md) for what is built and the [plan](docs/roadmap/rust-rebuild-phase-0.md) for what comes. |
| Download | [Release 0.4.0-alpha.2](https://github.com/lasrod/assurance-forge/releases/tag/0.4.0-alpha.2): the desktop application for Windows x64, macOS on Apple silicon and Linux x64 (`.deb`), unsigned; its notes say how to open it and check it. It is alpha software. Start with the [quick start](https://lasrod.github.io/assurance-forge/user-guide/quick-start/); [installing, configuring and securing it](https://lasrod.github.io/assurance-forge/security/guide/) says what it keeps, what an agent can reach and how to remove it all. |
| The C++ application | Releases up to [0.3.0-alpha.3](https://github.com/lasrod/assurance-forge/releases/tag/0.3.0-alpha.3); its source and documentation are on the [`cpp` branch](https://github.com/lasrod/assurance-forge/tree/cpp). |
| Licence | [MIT](LICENSE.md); the interface's design system, DATUM, is under [its own licence](https://github.com/lasrod/datum-ui/blob/master/LICENSE) |

## What the tool does

- **GSN on top of SACM.** Goals, strategies, solutions, context, assumptions and
  justifications, with patterns, modules, assurance claim points and challenges,
  read from and written to SACM 2.3 XMI.
- **Checks as you work.** GSN well-formedness, circular arguments, and the
  [Safety Case Core Guidelines](https://github.com/lasrod/safety-case-core-guidelines).
- **Registers and terminology.** Evidence and CSE registers, and a controlled
  vocabulary for each case.
- **AI on your terms.** An MCP server so your own assistant, with your own
  account, can read a case, review it against the guidelines and propose
  changes. Assurance Forge stores no API key and calls no AI provider. Nothing
  leaves your machine without your consent, and an AI never changes the
  argument by itself.
- **Local, on the desktop or in the browser.** A standalone desktop
  application, and the same tool as a web application. Either opens a file,
  edits it and saves it, and the case stays on your machine.

These describe the tool as a whole. So far the rebuild reads a case, draws it,
edits it (assurance claim points, challenges and a node's second parent
among the edits), saves it, and reviews it against the Safety Case Core
Guidelines with findings, proposals, review packets and review reports, on
the desktop and in the browser. Your own agent can review, challenge and
propose changes over MCP (`af-mcp`), on a case file in the folders you allow
it or on the case open in the application. Patterns, used and instantiated in
a case, and modules with away elements are built; module interfaces and
contract modules are not finished. [The capability file](docs/capabilities.toml)
lists what is available, and the [plan](docs/roadmap/rust-rebuild-phase-0.md)
says which of the rest arrive in which release.

## How it is built

- A Rust core on [libSACM](https://github.com/lasrod/libSACM), the SACM 2.3
  library.
- A React interface, packaged as a desktop application with Tauri, and run in
  the browser on the core compiled to WebAssembly.

[`ARCHITECTURE.md`](ARCHITECTURE.md) describes the shape of the code and the
rules it follows.

## Building and starting it

You need Rust stable (`rust-toolchain.toml` selects it, with the WebAssembly
target). On Linux, the desktop application, a member of the workspace, also
needs WebKitGTK and the other
[prerequisites of Tauri](https://tauri.app/start/prerequisites/); without
them, leave it out with `cargo test --workspace --exclude af-desktop`.

```bash
git clone --recurse-submodules https://github.com/lasrod/assurance-forge.git
cd assurance-forge
cargo test --workspace
```

### Without the interface

The core runs without the interface: the layout gallery reads the sample cases in `testdata/sacm/`, lays
each out and writes it as an SVG, with a table of what the geometry checks
found, into a folder beside the repository.

```bash
cargo run --release -p af-layout --example gallery -- ../gallery-out
```

### With the interface

This needs Node.js, pnpm 10 and wasm-pack (`cargo install wasm-pack`). The
interface's design system, DATUM, is installed from npm with the other
dependencies.

```bash
pnpm --dir ui install
pnpm --dir ui wasm       # build the core as WebAssembly for the browser
```

**In the browser.** Start the development server and open
<http://localhost:5183>. Open a case or start a new one from the welcome page,
or name a sample:
<http://localhost:5183/?sample=sacm_example_core_argument.sacm.xmi>.

```bash
pnpm --dir ui dev
```

**On the desktop.** A debug build of the desktop application loads the
interface from the development server, so leave `pnpm --dir ui dev` running.
The file is optional.

```bash
cargo run -p af-desktop -- testdata/sacm/sacm_example_core_argument.sacm.xmi
```

A release build embeds the interface and runs on its own:

```bash
pnpm --dir ui build
cargo build -p af-desktop --release --features custom-protocol
target/release/af-desktop testdata/sacm/sacm_example_core_argument.sacm.xmi
```

The commands are written for a POSIX shell or PowerShell; in `cmd.exe` the
last is `target\release\af-desktop.exe` with the same argument.

An installable package, unsigned, from the Tauri bundler (an NSIS installer
on Windows, `.app` and `.dmg` on macOS, `.deb`, which opens `.sacm` files in
the application, and an AppImage on Linux), with af-mcp beside the
application and the Claude Desktop bundle and the Claude Code plugin inside,
written to `target/release/bundle/`:

```bash
pnpm --dir ui build
pnpm --dir ui package
```

`CLAUDE.md` lists the checks to run before a pull request.

## Licence

Assurance Forge is under the [MIT licence](LICENSE.md). Its interface is
built with [DATUM](https://github.com/lasrod/datum-ui), Assurance Forge's
design system, which is under
[its own licence](https://github.com/lasrod/datum-ui/blob/master/LICENSE): it
may be used, changed and shared as part of Assurance Forge or a modified
version of it, commercial use included, and not in other products. So the
application as shipped is not wholly open source in the OSI's sense; the
core, the shells and the interface's own code are.
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) lists the rest.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md), and [GOVERNANCE.md](GOVERNANCE.md) for
how decisions are made and who holds which role. Security reports go through
[SECURITY.md](SECURITY.md); questions through [SUPPORT.md](SUPPORT.md).
