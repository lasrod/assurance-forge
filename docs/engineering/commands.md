# Commands for particular work

[Building and checking](development.md) holds what every change needs. These
are for one kind of work each. The commands are run from the root.

## Dependencies

A change to the dependencies is checked as the Security workflow checks it
([docs/security/owasp.md](../security/owasp.md)); an exception names its
finding, why, and an issue:

```bash
cargo deny check   # advisories, licences, sources, no HTTP client (deny.toml)
```

The workspace declares Rust 1.88 (`rust-version` in `Cargo.toml`) and
af-desktop its own 1.90, Tauri's; CI's Rust version job checks each on its
version. `cargo update` keeps to versions 1.88 accepts; a dependency update
that needs a newer Rust fails that job, and
`cargo update -p <crate> --precise <version>` takes it back:

```bash
cargo +1.88 check --workspace --exclude af-desktop --all-targets
cargo +1.90 check -p af-desktop --all-targets
```

A version is taken in when it is seven days old (DE1 in
[the threat model](../security/threat-model.md)); the check asks the
registries. The maintainer's own `sacm` may be newer when crates.io says that
GitHub built it from libSACM's repository. One that repairs a vulnerability may be newer: name it in
`.github/new-versions.json` with the advisory it repairs, and take it out when
the check says so.

```bash
node ui/scripts/new-versions.mjs
```

The same holds for the Rust compiler, for a workflow's actions and tools and for
the website's Python packages. The check asks Rust's own server, GitHub,
crates.io and PyPI; `GH_TOKEN` is any token of
GitHub's:

```bash
GH_TOKEN=$(gh auth token) python -I .github/scripts/new_tools.py
```

wasm-bindgen's command, which must be the crate's version, and wasm-opt are
fetched by the digests in `ui/scripts/wasm-tools.mjs`. When `Cargo.lock` takes
another wasm-bindgen, `pnpm --dir ui wasm` stops and says so: put its version
and its files' digests there, as that file's first lines tell.

The same command compiles the core for its size, with the settings and their
measurements in `crates/af-wasm/size.toml`, and compares it with the limit in
`ui/scripts/wasm-size.mjs` (#2026): over it, CI fails and a build elsewhere says
so. A change that needs more raises the limit, and says why in its pull
request.

`requirements-docs.txt` is made again with the command at its head, the date
after `--exclude-newer` being seven days ago. The crates only the fuzz targets
need are in `fuzz/own.lock`, written by hand from the `fuzz/Cargo.lock` that
Cargo makes after `sh fuzz/seed.sh`; `node ui/scripts/new-versions.mjs fuzz` says
which are missing. An action's exception names its commit, not its version.

## Characters and files that are not text

A character that is not shown or looks like another is written as an escape
(`\u202E`), and a file that is not text is listed with its hash. The check reads
what is staged:

```bash
python .github/scripts/hidden_characters.py           # the check
python .github/scripts/hidden_characters.py --write   # after adding or changing a picture, a font or the like
```

## The guidelines' catalogue

A move of the SCCG submodule records its release: the command finds the tag
at the gitlink, verifies the release's attestations with `gh` and compares
the catalogue's SHA-256 with the release's; CI runs it without `--record`,
and `cargo test -p af-sccg` compares the catalogue built in offline:

```bash
cargo xtask sccg-verify --record   # writes testdata/sccg/release/; needs gh, signed in
```

## The samples rebuilt

The core rebuild makes each sample again from an empty case by the
interface's own commands and prints, as Markdown, what it could not make,
with the ruling `testdata/rebuild/gaps.toml` holds for each
([the rebuild plan](../roadmap/rebuild-testing.md)); `cargo test -p
af-rebuild` fails on a gap not listed there, or listed and gone:

```bash
cargo xtask rebuild [<sample>...]
```

The browser makes them by hand as well, each command as its gesture (one
sample unless `AF_E2E_REBUILD` names others, or `all`):

```bash
cargo build -p af-rebuild --example gestures && pnpm --dir ui build:e2e
cd ui && AF_E2E_REBUILD=all npx playwright test rebuild --project=chromium
```

## The interface, whole

CI runs the browser tests in Chromium on a pull request and in all three
browsers on `main`. `verify` runs locally:

```bash
pnpm --dir ui e2e        # browser tests against the production build
pnpm --dir ui verify     # types, lint, unit and browser tests against the real application, with screenshots and the layout gallery
```

The same steps asked of the desktop's core and the browser's, and their answers
compared: [The desktop and the browser answer alike](../testing/contract.md).

`verify` writes a report to `ui/verification/<commit>/` (`report.md`, and
`index.html` with the images): the commit and DATUM it ran on, each check's
result, the layout gallery's geometry (`af_layout::check`), screenshots of the
application, and the browser's timings beside the responsiveness budgets:
opening, panning, selecting, the menus that ask the core, an edit and the
reads after it, and Save, on the samples and on generated cases of 2,000 and
5,000 nodes, each the median of three (`ui/scripts/budgets.mjs`; the first run
spends five to ten minutes making the cases, kept in
`target/responsiveness-cases`). Put its summary in the pull request. `--compare <earlier report>` sets the images
beside an earlier run's, for a change to the layout or the look. The gallery
alone needs no DATUM:

```bash
cargo run --release -p af-layout --example gallery -- <out-dir>
```

## The website's files

The website's files in `docs/af/`, the example cases' website kits, are made
by a command without DATUM, from IBM Plex checked by hash (Node 22.18 or
later, which reads the interface's words as TypeScript). CI fails while
they are not what it makes, so a change to the viewer, the drawing, the
export's words, the samples or the version commits them made again:

```bash
pnpm --dir ui/website install --frozen-lockfile --ignore-workspace   # once: Vite alone
node ui/website/files.mjs        # writes docs/af/; --check compares; --fonts <dir> takes the five faces from a folder
node --test ui/website/website.test.mjs
```

## Each night, and before a release

GitHub scans the web build with ZAP and makes `verify`'s captures and timings
each night (`.github/workflows/nightly.yml`). Before a release, the
maintainer's machine checks the timings against their budgets and has a real
agent review a node (`scripts/nightly/run.ps1 -BeforeRelease`; `-DryRun`
checks without building): see [the nightly run](../testing/nightly.md).

## The core's speed

The native bench, run by hand, times the core's operations that
[the responsiveness plan](../roadmap/responsiveness.md) lists (P1), on the
samples and on cases of 2,000 and 5,000 nodes it makes with the core's own
commands, in about 20 minutes, half of it making the cases; `--reuse` takes
them from an earlier run's out-dir. `--release-sizes` adds 10,000 nodes, for
major releases only: those cases take most of an hour to make.

```bash
cargo run --release -p af-api --example bench -- <out-dir> [--fonts <dir>] [--reuse]   # by hand; verify only makes its cases with it (--runs 0)
```

## The desktop packages and icons

The packages come from the Tauri bundler, unsigned: NSIS on Windows, `.app`
and `.dmg` on macOS, `.deb` and the AppImage on Linux, each with af-mcp
beside the application and the Claude Desktop bundle and the Claude Code
plugin in its resources ([distribution](../architecture/distribution.md), DI11, DI13). They
are written to
`<target>/release/bundle/` (the AppImage needs FUSE, `libfuse2`, and
downloads linuxdeploy as it builds):

```bash
pnpm --dir ui build && pnpm --dir ui package   # --bundles <list> for other formats
pnpm --dir ui build:connect && pnpm --dir ui package --connect   # Assurance Forge Connect (DI17)
```

The icons are made from the brand mark, the shield in `assets/brand/`
(`BRAND.md` says which form goes where), never edited by hand:

```bash
pnpm --dir ui icons      # assets/icon.*, assets/icons/, ui/public/favicon.*; --check compares
```

## The web application's hosting

The web application is deployed from CI only, by the **Web application**
workflow, to `daily.` (main, nightly) and `app.` (a published release, once
approved), as [web hosting](../security/web-hosting.md) says; never deploy by hand. Its
response headers are `deploy/web/_headers`, and what holds the decisions:

```bash
node --test deploy/web/site.test.mjs      # the header file, the staged site
cargo test -p xtask --test web_hosting    # the workflow keeps its secrets in the deploy jobs' environments
```

## The MCP server, its bundle and plugin

af-mcp is the MCP server an agent launches; it opens case files only in the
folders allowed it:

```bash
cargo run -p af-mcp -- --allow testdata/sacm   # speaks MCP on stdin and stdout
```

The Claude Desktop bundle and the Claude Code plugin carry it, with the
review skill; they are made as files, for this system, and published nowhere
(`distribution/`, [distribution](../architecture/distribution.md)):

```bash
cargo build -p af-mcp && cargo xtask distribution target/debug/af-mcp   # into target/distribution
cargo xtask plugin-repository <a release's files> <new folder>   # the repository Claude Code and Codex install the plugin from
claude --plugin-dir target/distribution/claude-code/plugins/assurance-forge   # try the plugin for one session
```

## Files made from others

CI fails while one of these is not what its source makes:

| File | Made from | By |
|---|---|---|
| `docs/capabilities.json` | `docs/capabilities.toml` | `cargo xtask capabilities` |
| `docs/reference/mcp.md` | What an agent sees over MCP, in `af-agent` and `af-session` | `cargo xtask mcp-reference` |
| `crates/af-api/bindings/api.ts` | `af-api`'s contract | `AF_UPDATE_BINDINGS=1 cargo test -p af-api --test bindings` |
| `.bestpractices.json` | The answers in `docs/security/openssf-best-practices.md` | `AF_UPDATE_BADGE=1 cargo test -p xtask --test openssf_best_practices` |
| `docs/af/` | The viewer, the drawing, the export's words, the samples, the version | `node ui/website/files.mjs` |
| `docs/assurance/results/` | `docs/assurance/checks.toml` and what CI said, in each page's `.json` there | `cargo xtask results`. What CI said of a commit of `main`, or of a release, is recorded and signed on GitHub within 90 days ([how](../testing/test-results.md#how-a-page-is-made)); `cargo xtask results record <page> <commit>` tries it here, unsigned |
| `docs/assurance/links.json`, and the addresses of the evidence in `docs/assurance/security-1-0.sacm` | Where the case's evidence is at a commit that stays in the repository, needed when evidence is added, renamed or recorded anew | `cargo run -p af-api --example evidence_links -- <commit>`; `--add <path#name>` gives the address of new or renamed evidence, for a proposal that cites it, and is given again once the saved case has it. Nothing else in the case is made: it is edited in Assurance Forge ([how](../testing/test-results.md#how-the-security-case-changes)) |
