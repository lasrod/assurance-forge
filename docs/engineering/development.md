# Building and checking

From a clone to a checked change. Nothing here needs an account or an AI tool.

## Start

Install Rust from [rustup.rs](https://rustup.rs), then:

```bash
git clone https://github.com/lasrod/assurance-forge
cd assurance-forge
git submodule update --init external/safety-case-core-guidelines
cargo xtask doctor
```

`doctor` lists what is there and what is missing for each part of the work,
with the command that puts it right. It installs nothing. `cargo xtask doctor
core` asks about one part, and fails while something for it is missing.

## The core alone

The reading, writing and checking of a case, the review and the MCP server
are Rust, and need neither Node.js nor DATUM, the design system:

```bash
cargo xtask check core                      # format, lint, tests, the build for the browser
cargo run -p af-mcp -- --allow testdata/sacm   # the MCP server, on stdin and stdout
```

## The application

The interface needs Node.js, pnpm and wasm-pack as well. DATUM comes from npm
with its other packages, under
[a licence of its own](https://github.com/lasrod/assurance-forge/blob/main/README.md#licence):

```bash
pnpm --dir ui install
pnpm --dir ui wasm    # the core as WebAssembly; again after a change to the core
pnpm --dir ui dev     # http://localhost:5183/?sample=sacm_example_core_argument.sacm.xmi
```

The desktop application shows the same page, so leave `dev` running beside it:

```bash
cargo run -p af-desktop -- testdata/sacm/sacm_example_core_argument.sacm.xmi
```

On Linux it needs Tauri's
[system packages](https://v2.tauri.app/start/prerequisites/#linux).

A release build holds the interface itself, and the packages for this system
are made from one, unsigned, into `target/release/bundle/`:

```bash
pnpm --dir ui build
cargo build -p af-desktop --release --features custom-protocol
pnpm --dir ui package
```

The diagram's layout can be looked at without the interface: this draws each
sample as SVG, with what the geometry checks found:

```bash
cargo run --release -p af-layout --example gallery -- ../gallery-out
```

## Checking a change

```bash
cargo xtask check --changed           # what your change since origin/main needs
cargo xtask check --changed --list    # only say what that would run
cargo xtask check core ui             # these parts, whole
```

| Part | Checks | Needs |
|---|---|---|
| `core` | Every crate but the desktop's: format, clippy, documentation links, tests, the build for the browser | Rust |
| `records` | The capability file, the crates' boundaries, the MCP reference page | Rust |
| `assurance` | The security case and the pages whose evidence is in the repository | Rust |
| `desktop` | The desktop application: clippy, documentation links, tests | Rust, and on Linux WebKitGTK |
| `ui` | The interface: types, lint, unit tests | Node.js, pnpm, wasm-pack |
| `website` | The files the website shows, against what the code makes | Node.js, pnpm |
| `scripts` | The nightly's and the evaluation's scripts | Node.js |
| `docs` | This site, built strictly | Python, MkDocs |

`--changed` reads the same list as CI (`.github/areas.toml`), and checks each
changed crate with every crate that uses it, as
[the boundaries](../architecture/boundaries.md) record. A file the list does
not name, or one any crate may read, such as test data or `Cargo.lock`, brings
the whole of its part. A part this machine cannot run is reported and fails
the command.

Not among them, because they are slow or need another system:

- the browser tests: `pnpm --dir ui e2e`, or one file with
  `pnpm --dir ui build:e2e` and then, in `ui/`,
  `pnpm exec playwright test <file> --project=chromium`;
- the desktop packages, the fuzz targets and the dependency checks, which CI
  runs on the pull request;
- the whole run with screenshots and timings, `pnpm --dir ui verify`.

[How it is checked](../architecture/checks.md) lists every check and where it
runs.

## When something fails

| What you see | Why, and what to do |
|---|---|
| `sccg.full.json` is not found | The submodule is not checked out: `git submodule update --init external/safety-case-core-guidelines` |
| `Cannot find module './wasm/af_wasm'` | The core is not built for the browser: `pnpm --dir ui wasm` |
| A new command of the core does nothing in the browser | The same: the WebAssembly is older than the code |
| `cargo xtask architecture` refuses a dependency | [Changing a boundary](../architecture/boundaries.md#changing-a-boundary) |
| `… is not what … makes` | A generated file is behind its source; the message names the command that makes it again |
| Windows cannot replace `af-mcp.exe` | An agent has it running: close it, or rename the file |
