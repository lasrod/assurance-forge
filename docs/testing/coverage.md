# Code coverage

Which lines the tests run, for the Rust workspace and for the interface's
unit tests. It is measured on `main`, not on a pull request, and it gates
nothing: it says where the tests are thin, and a change is not held to a
figure. Added on 8 December 2026 (part of #712).

## What is measured

| Part | Tool | Tests | Left out |
|---|---|---|---|
| The Rust workspace | [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) 0.9.3, LLVM's source-based coverage | `cargo test --workspace --exclude af-desktop`, as CI's Rust job runs them | `af-desktop`, which needs WebKitGTK on Linux (as in the Rust job); the files under `tests/`, `examples/` and `benches/`, and dependencies. A crate's unit tests in its source files (`#[cfg(test)]` modules) are counted, and nearly always run whole, so they lift its figure a little |
| The interface | vitest's V8 coverage (`@vitest/coverage-v8`, the same version as vitest) | `vitest run`, the unit tests `pnpm check` runs | The browser tests (Playwright); the test files; the core's WebAssembly glue that wasm-pack writes (`ui/src/wasm`, `ui/src/wasm-export`) |

The figure is **line coverage**: of the lines that hold code, the share
that ran at least once. LLVM and V8 also count regions, functions and
branches; the lcov files carry those.

## Where it runs, and where to read it

The **Coverage** workflow (`.github/workflows/coverage.yml`) runs on every
push to `main`, each to the end (a later push does not cancel it), and by hand (Actions, Coverage, Run workflow, on any
branch). It is not a required check, and it does not run on a pull
request, so a change waits for nothing more. Its two jobs run side by side
on Linux, in about six and four minutes.

- **The run's summary** (the workflow run's page) has a table per job: line
  coverage per Rust crate with the workspace's total, and the total for
  `ui/src`. `.github/scripts/coverage_summary.py` makes it.
- **The run's artifacts**, kept 90 days: `coverage-rust-<commit>`
  (`rust.lcov` and the JSON summary) and `coverage-ui-<commit>`
  (`lcov.info` and `coverage-summary.json`). An editor's coverage gutter
  or `genhtml` reads the lcov files.

A failing test fails the Rust job, but every other test still runs and
the figures are still reported (`--no-fail-fast`).

Nothing is sent outside GitHub: no coverage service, and no token.

Locally, one crate or a few, never the whole workspace on a machine in use:

```bash
rustup component add llvm-tools-preview                # once
cargo install cargo-llvm-cov --version 0.9.3 --locked  # once
cargo llvm-cov -p af-terms -p af-sccg --summary-only
pnpm --dir ui exec vitest run --coverage  # writes ui/coverage/, after pnpm --dir ui wasm
```

## The first figures

From the workflow run on the pull request's branch on 8 December 2026
(`ci/coverage`, over `main` at `927efc60`):

| Crate or part | Lines | Line coverage |
|---|--:|--:|
| af-agent | 348 | 96.3% |
| af-api | 7,377 | 93.9% |
| af-export | 2,076 | 96.9% |
| af-export-wasm | 39 | 0.0% |
| af-files | 149 | 89.9% |
| af-gsn | 9,930 | 97.1% |
| af-layout | 6,011 | 97.3% |
| af-link | 342 | 85.1% |
| af-mcp | 1,193 | 12.0% |
| af-problems | 277 | 99.3% |
| af-registers | 731 | 95.8% |
| af-review | 3,676 | 94.7% |
| af-sccg | 535 | 98.1% |
| af-session | 1,256 | 92.6% |
| af-terms | 1,124 | 95.9% |
| af-wasm | 883 | 0.0% |
| xtask | 1,535 | 83.6% |
| **Rust, all crates** | **37,482** | **90.3%** |
| **ui/src (unit tests)** | **9,700** | **36.6%** |

How to read the low ones:

- **af-wasm and af-export-wasm** are the core's WebAssembly bindings. They
  have no native tests: the interface's browser tests run them, and those
  are not measured.
- **af-mcp**'s figure counts only what runs inside its test processes. Its
  stdio and web tests start the `af-mcp` binary and stop it with a kill,
  and a process killed writes no coverage, so the tools those tests drive
  are not counted. Ending the child by closing its input and waiting for
  it to exit would count them.
- **ui/src** counts the unit tests alone. Much of the interface is
  covered by the browser tests instead, which are not measured.

## Not yet

- **No gate.** No figure fails a run, and none is required of a change.
  A gate, or a floor per crate, is the user's to decide once the figures
  have been watched for a while.
- **Not in the nightly run.** Measuring there would run the workspace's
  tests a second time, instrumented, in a run that already takes hours;
  the Coverage workflow on `main` gives the same figures.
- **Not af-desktop**, and not the browser tests (above).
