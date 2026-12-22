# CLAUDE.md

Assurance Forge is a tool for safety case engineering that runs as a desktop
application and as a web application: GSN for the user, SACM 2.3 XMI
underneath. It was rebuilt in Rust from 15 November 2026 and released
from 0.4.0-alpha.1: cases open, are edited and saved, reviewed against the
guidelines, and worked on by the user's own agent over MCP, with patterns,
modules and export. What is built is in
[`docs/architecture/crates.md`](docs/architecture/crates.md).

Read first: [`ARCHITECTURE.md`](ARCHITECTURE.md) (shape and rules) and
[`docs/roadmap/rust-rebuild-phase-0.md`](docs/roadmap/rust-rebuild-phase-0.md)
(what was decided and what comes next).

## Commands

```bash
git submodule update --init external/safety-case-core-guidelines   # first: af-sccg builds the SCCG catalogue in from it
cargo xtask doctor            # what this machine lacks for each part
cargo xtask check --changed   # what the change since origin/main needs, as CI runs it; --list only says
cargo xtask check core        # a part whole: docs/engineering/development.md lists them
```

What a crate or a part of the interface may use is checked too; a change to it
is made in the rules, with its reason
([docs/architecture/boundaries.md](docs/architecture/boundaries.md)):

```bash
cargo xtask architecture   # the crates; `pnpm --dir ui check` holds the interface's
```

A change to the dependencies is checked as the Security workflow checks it
([docs/security/owasp.md](docs/security/owasp.md)); an exception names its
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

A move of the SCCG submodule records its release: the command finds the tag
at the gitlink, verifies the release's attestations with `gh` and compares
the catalogue's SHA-256 with the release's; CI runs it without `--record`,
and `cargo test -p af-sccg` compares the catalogue built in offline:

```bash
cargo xtask sccg-verify --record   # writes testdata/sccg/release/; needs gh, signed in
```

The core rebuild makes each sample again from an empty case by the
interface's own commands and prints, as Markdown, what it could not make,
with the ruling `testdata/rebuild/gaps.toml` holds for each
([the rebuild plan](docs/roadmap/rebuild-testing.md)); `cargo test -p
af-rebuild` fails on a gap not listed there, or listed and gone:

```bash
cargo xtask rebuild [<sample>...]
```

The interface (`ui/`) is built with DATUM, the design system, installed from
npm with the other dependencies (`@assurance-forge/datum-*`). CI runs `check`,
and `e2e` in Chromium on a pull request and in all three browsers on `main`;
`verify` runs locally:

```bash
pnpm --dir ui install
pnpm --dir ui wasm       # build crates/af-wasm into ui/src/wasm/ and af-export-wasm into ui/src/wasm-export/
pnpm --dir ui check      # types, lint, unit tests
pnpm --dir ui e2e        # browser tests against the production build
pnpm --dir ui dev        # http://localhost:5183; add /?sample=sacm_example_core_argument.sacm.xmi to open a sample
pnpm --dir ui verify     # all of the above against the real application, with screenshots and the layout gallery
```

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

The checks above, with a real agent over af-mcp and a ZAP scan, run each night
on the maintainer's machine (`scripts/nightly/run.ps1`; `-DryRun` checks
without building): see [`docs/testing/nightly.md`](docs/testing/nightly.md).

The native bench, run by hand, times the core's operations that
[the responsiveness plan](docs/roadmap/responsiveness.md) lists (P1), on the
samples and on cases of 2,000 and 5,000 nodes it makes with the core's own
commands, in about 20 minutes, half of it making the cases; `--reuse` takes
them from an earlier run's out-dir. `--release-sizes` adds 10,000 nodes, for
major releases only: those cases take most of an hour to make.

```bash
cargo run --release -p af-api --example bench -- <out-dir> [--fonts <dir>] [--reuse]   # by hand; verify only makes its cases with it (--runs 0)
```

The desktop application (`af-desktop`) loads the development server in a
debug build and embeds `ui/dist` in a release build:

```bash
cargo run -p af-desktop -- testdata/sacm/sacm_example_core_argument.sacm.xmi   # with `pnpm --dir ui dev` running
pnpm --dir ui build && cargo build -p af-desktop --release --features custom-protocol
```

The packages come from the Tauri bundler, unsigned: NSIS on Windows, `.app`
and `.dmg` on macOS, `.deb` and the AppImage on Linux, each with af-mcp
beside the application and the Claude Desktop bundle and the Claude Code
plugin in its resources (ARCHITECTURE.md, "Distribution", DI11, DI13). They
are written to
`<target>/release/bundle/` (the AppImage needs FUSE, `libfuse2`, and
downloads linuxdeploy as it builds):

```bash
pnpm --dir ui build && pnpm --dir ui package   # --bundles <list> for other formats
```

The icons are made from the brand mark, the shield in `assets/brand/`
(`BRAND.md` says which form goes where), never edited by hand:

```bash
pnpm --dir ui icons      # assets/icon.*, assets/icons/, ui/public/favicon.*; --check compares
```

The web application is deployed from CI only, by the **Web application**
workflow, to `daily.` (main, nightly) and `app.` (a published release, once
approved), as `docs/security/web-hosting.md` says; never deploy by hand. Its
response headers are `deploy/web/_headers`, and what holds the decisions:

```bash
node --test deploy/web/site.test.mjs      # the header file, the staged site
cargo test -p xtask --test web_hosting    # the workflow keeps its secrets in the deploy jobs' environments
```

af-mcp is the MCP server an agent launches; it opens case files only in the
folders allowed it:

```bash
cargo run -p af-mcp -- --allow testdata/sacm   # speaks MCP on stdin and stdout
```

The Claude Desktop bundle and the Claude Code plugin carry it, with the
review skill; they are made as files, for this system, and published nowhere
(`distribution/`, ARCHITECTURE's "Distribution"):

```bash
cargo build -p af-mcp && cargo xtask distribution target/debug/af-mcp   # into target/distribution
claude --plugin-dir target/distribution/claude-code/plugins/assurance-forge   # try the plugin for one session
```

On Linux, `af-desktop` needs WebKitGTK to build (Tauri's prerequisites); CI
leaves it out of the Linux job, checks it on Windows, and builds it on Linux
only in the Linux package job.

Test only what you changed while working (`cargo test -p <crate>`); run the
workspace before pushing.

## Rules that are easy to break

- **Desktop and web.** Every feature works in the desktop application (Tauri,
  `af-desktop`) and in the web application (the core as WebAssembly,
  `af-wasm`). Only those two shells differ; the interface and the core are
  the same code.
- **One model.** The libSACM `Document` is the only model. Never add a second,
  editable representation of the argument. Views are derived and read-only;
  every change is a SACM operation.
- **Pure crates do no I/O.** Everything down to `af-api` must build for
  `wasm32-unknown-unknown`: no file system, network, threads or clock. Those come
  in through traits implemented by the shells.
- **No AI provider, no API key.** The application reaches a model only
  through the user's own agent over MCP; it calls no provider and stores no
  key (`docs/roadmap/review-and-agents.md`, RA1).
- **The core sends codes, not sentences.** Text for users is produced and
  translated in the frontend. An agent has no frontend: af-mcp sends each
  code with its English meaning from `af_agent::meanings`, and a new code an
  agent can meet needs one there (a test fails without it).
- **Never invent a GSN to SACM mapping.** Mappings are recorded with their
  evidence in `docs/standards/sacm-gsn-mapping.md`. Load the `gsn-expert` skill
  before GSN work.
- **Never silently change an argument.** Reading and writing a file must
  preserve its meaning; a change that cannot be made correctly is refused.
- **No data leaves the machine without the user's explicit consent.**
- **An exploitable vulnerability in a release is not a public issue.** One
  that someone could exploit in a release, or in the deployed web
  application, goes into a private draft advisory until the fix is released
  (SECURITY.md, "The project's own findings"); every other defect is filed
  as a public issue.
- **DATUM only through `ui/src/design/`.** `ui/` imports DATUM nowhere else.
  Its six packages are pinned to one exact version in `ui/package.json`, and
  a new version is a pull request of its own. DATUM's licence allows its use
  only as part of Assurance Forge:
  [lasrod/datum-ui](https://github.com/lasrod/datum-ui).

## Working here

- Always work on a branch and merge through a pull request. Never commit to
  `main` directly.
- Sign off every commit (`git commit -s`): the Developer Certificate of
  Origin, CONTRIBUTING.md's "Signing off".
- Keep crates small and isolated. Add a crate when it can be built and tested
  without the rest.
- Changes to reading, writing, GSN to SACM mapping or edit commands need tests.
- Every new capability needs a test that shows it working, and every bug
  fix a regression test that fails without the fix (CONTRIBUTING.md).
- Interface changes are checked in the running application, not only by tests.
- Interface work uses DATUM's experts, from the `datum-ui-experts` plugin
  that comes with DATUM. Install it at user scope from a DATUM checkout on
  the version pinned in `ui/package.json`:
  `claude plugin marketplace add <datum checkout>`, then
  `claude plugin install datum-ui-experts@datum-ui --scope user`. Compare the
  version `claude plugin list` shows with that pin. A pull request that moves
  the pin also updates the plugin, from the checkout on the new version.
  Load the `datum-ui-experts:datum-contract` skill before designing, building
  or reviewing interface work.
  - **Before a new screen or workflow is built:**
    `datum-ui-experts:ui-interaction-designer`. Here it proposes and changes
    nothing; a workbench composition is made in DATUM.
  - **On every interface pull request:** `datum-ui-experts:ui-design-reviewer`.
  - **Where controls or focus change:**
    `datum-ui-experts:ui-accessibility-auditor`.
  - **For a part DATUM lacks:** `datum-ui-experts:ui-component-engineer`. The
    part is raised with DATUM, not built here.
- `ARCHITECTURE.md` and the pages it lists, in `docs/architecture/`, are the
  living description. Update the page of the part you change in the same
  change (`crates.md` for what a crate does), and `ARCHITECTURE.md` itself
  only when the shape or a rule changes: it stays short.
- A change a user would notice adds a changelog fragment, a file of its
  own in `changes/` named `<issue>.<group>.md` (`changes/README.md`), never
  a line in `CHANGELOG.md`, so pull requests do not conflict over it; a
  release folds them in with `cargo xtask changelog release`.
- A change that makes a capability available updates `docs/capabilities.toml`
  and runs `cargo xtask capabilities`, which writes the JSON the website reads.
- A change to what an agent sees over MCP (a tool, its schema or
  description, a command `propose` takes, a code's meaning, the prompts or
  the instructions, in `af-agent` or `af-session`) runs
  `cargo xtask mcp-reference`, which writes `docs/reference/mcp.md`; CI fails
  while the page is not what the code makes.
- Do not edit `external/` or `examples/`; they are submodules.
- The C++ application is on the `cpp` branch. Use it as a reference for
  behaviour, not as code to port line by line.

`AGENTS.md` carries the same instructions for other tools. A change to one goes
into both.
