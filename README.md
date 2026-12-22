# Assurance Forge

Assurance Forge is an open-source tool for building, reviewing and navigating
safety cases. Engineers work in Goal Structuring Notation (GSN); the case is
stored as standard SACM 2.3 XMI, so it is never locked into the tool.

[**Try the beta in your browser**](https://app.assurance-forge.com) ·
[Download](https://github.com/lasrod/assurance-forge/releases/latest) ·
[Quick start](https://lasrod.github.io/assurance-forge/user-guide/quick-start/) ·
[Documentation](https://lasrod.github.io/assurance-forge/) ·
[Changelog](CHANGELOG.md)

![Assurance Forge with its example case open: the argument as a GSN diagram, with the case's structure on the left and the properties on the right](docs/images/assurance-forge.png)

## What it does

- **GSN on top of SACM.** Goals, strategies, solutions, context, assumptions
  and justifications, with patterns, modules, assurance claim points and
  challenges, read from and written to SACM 2.3 XMI.
- **Checks as you work.** GSN well-formedness, circular arguments, and the
  [Safety Case Core Guidelines](https://github.com/lasrod/safety-case-core-guidelines).
- **Registers and terminology.** The claims, their evidence and a controlled
  vocabulary for each case.
- **AI on your terms.** Your own assistant, with your own account, can read a
  case, review it against the guidelines and propose changes, over an MCP
  server. Assurance Forge stores no API key and calls no AI provider. Nothing
  leaves your machine without your consent, and an AI never changes the
  argument by itself.
- **On the desktop or in the browser.** The same tool either way, and the
  case stays on your machine.

[The capability file](docs/capabilities.toml) lists each capability, whether
it is available, and the tests that show it.

## Status

Assurance Forge is in beta: it is still being tested, so keep copies of the
cases you open with it. Please [report what goes wrong](https://github.com/lasrod/assurance-forge/issues/new/choose).

- **In the browser:** [app.assurance-forge.com](https://app.assurance-forge.com),
  with nothing to install.
- **On the desktop:** the [latest release](https://github.com/lasrod/assurance-forge/releases/latest),
  for Windows x64, macOS on Apple silicon and Linux x64 (`.deb`). The packages
  are not code-signed yet; the
  [quick start](https://lasrod.github.io/assurance-forge/user-guide/quick-start/)
  says how to check and open them, and the
  [installation guide](https://lasrod.github.io/assurance-forge/security/guide/)
  what the application keeps, what an agent can reach and how to remove it all.
- **Not finished:** module interfaces and contract modules. The
  [roadmap](docs/roadmap/index.md) says what comes next.

Versions up to 0.3.0-alpha.3 were a C++ application, kept on the
[`cpp` branch](https://github.com/lasrod/assurance-forge/tree/cpp).

## How it is built

- A Rust core on [libSACM](https://github.com/lasrod/libSACM), the SACM 2.3
  library.
- A React interface, packaged as a desktop application with Tauri, and run in
  the browser on the core compiled to WebAssembly.

| Folder | Holds |
|---|---|
| [`crates/`](crates) | The Rust workspace: the core, the desktop and web shells, and the MCP server |
| [`ui/`](ui) | The interface |
| [`docs/`](docs) | The documentation site: guides, reference, standards notes, security, roadmap |
| [`testdata/`](testdata) | Sample cases and test data |
| [`examples/`](examples), [`external/`](external) | Example cases and the guidelines' catalogue, as submodules |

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
