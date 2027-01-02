# Assurance Forge

[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/lasrod/assurance-forge/badge)](https://scorecard.dev/viewer/?uri=github.com/lasrod/assurance-forge)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/19163/badge)](https://www.bestpractices.dev/projects/19163)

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

With [Rust](https://rustup.rs) installed:

```bash
git clone https://github.com/lasrod/assurance-forge.git
cd assurance-forge
git submodule update --init external/safety-case-core-guidelines
cargo xtask doctor        # what this machine lacks, and how to get it
cargo xtask check core    # the core alone: neither Node.js nor DATUM is needed
```

The interface, in the browser at
<http://localhost:5183/?sample=sacm_example_core_argument.sacm.xmi>:

```bash
pnpm --dir ui install
pnpm --dir ui wasm        # the core as WebAssembly
pnpm --dir ui dev
```

[Building and checking](docs/engineering/development.md) goes on from here:
the desktop application, the packages, and the checks to run on a change.

## Licence

Assurance Forge is under the [MIT licence](LICENSE.md). Its interface is
built with [DATUM](https://github.com/lasrod/datum-ui), Assurance Forge's
design system, which is under the
[Apache License 2.0](https://github.com/lasrod/datum-ui/blob/v0.6.8/LICENSE).
[Licences](docs/engineering/licences.md) says which file of a release holds
what, and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) lists the rest.

## Contributing

Reports and ideas are welcome, in words; code from outside the project is not
taken. See [CONTRIBUTING.md](CONTRIBUTING.md), and [GOVERNANCE.md](GOVERNANCE.md) for
how decisions are made and who holds which role. Who can change the code, and why, is in
[Can anyone add code to Assurance Forge?](docs/security/outside-contributions.md) Security reports go through
[SECURITY.md](SECURITY.md); questions through [SUPPORT.md](SUPPORT.md).
