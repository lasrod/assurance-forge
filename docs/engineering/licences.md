# Licences: what is under which

Which parts of the repository and which files of a release are under which
licence (#1500). It says what is there. It is no legal advice, and nobody has
certified it.

**In short:** everything in this repository that the project wrote is MIT. The
desktop application and the web application also hold DATUM, the design system,
which is under the Apache License 2.0. The MCP server, its bundle and its
plugin hold nothing of DATUM.

Releases up to 0.11.0 hold an earlier DATUM, whose licence allowed its use as
part of Assurance Forge only. They keep the licences they were given out with.

## The source

| Part | Licence | Needs DATUM to build or test |
|---|---|---|
| The core and the shells' Rust, `crates/` | MIT | No |
| af-desktop, `crates/af-desktop/` | MIT | Not to check or test it; a release build embeds the interface, which does |
| The interface's own code, `ui/` | MIT | Yes, from npm, through `ui/src/design/` alone |
| The viewer of exported diagrams, `ui/src/viewer/`, and the website's files, `ui/website/` | MIT | No |
| Tools, workflows, documentation, samples | MIT | No |
| The guidelines, `external/safety-case-core-guidelines` (submodule) | CC BY 4.0, each file as that repository says | No |
| Test fonts, `testdata/fonts/`, and the fonts in `docs/af/` | SIL OFL 1.1 | No |
| The MCP Bundle schema, `distribution/mcpb/` | Apache-2.0 or MIT, as its [notice](https://github.com/lasrod/assurance-forge/blob/main/THIRD-PARTY-NOTICES.md#mcp-bundle-schema) says | No |

DATUM itself is not in this repository. pnpm installs it, at the version
`ui/package.json` pins, under the
[Apache License 2.0](https://github.com/lasrod/datum-ui/blob/v0.6.9/LICENSE); its fonts
package is under the SIL Open Font License 1.1.

## What is given out

| File | The project's code | DATUM | The guidelines' catalogue (CC BY 4.0) | IBM Plex (OFL) |
|---|---|---|---|---|
| The desktop packages: `-setup.exe`, `.dmg`, `.deb` | MIT | Yes, Apache-2.0 | Yes | Yes |
| The web application | MIT | Yes, Apache-2.0 | Yes | Yes |
| af-mcp alone | MIT | No | Yes | No |
| The Claude Desktop bundle, `.mcpb` | MIT | No | Yes | No |
| The Claude Code plugin, `-claude-code.zip` | MIT | No | Yes | No |
| A diagram a user exports: SVG, interactive page, website kit | MIT, the viewer in the last two | No | No | Yes, subsets, renamed |

Each also holds the open-source packages it is built of. All of them are under
licences `deny.toml` allows (Rust) or the release's licence report checks (npm).

**Where a reader finds the licences:**

- In the application: Help ▸ About, with the licence text of every package.
- In the packages, the bundle and the plugin: `LICENSE.md` and
  `THIRD-PARTY-NOTICES.md`; and in the bundle and the plugin,
  `PACKAGE-LICENSES.txt`, the text of every package af-mcp is built of.
- Beside af-mcp alone on a release: the same texts, `…-af-mcp-licences.txt`.
  A package with no text stops the build (`crates/xtask/src/licences.rs`).
- With a release: a CycloneDX SBOM beside every file, naming each package's
  licence, and the interface's licence report,
  `assurance-forge-<version>-ui-licences.json`.


## Without DATUM

The core, the MCP server and the website's files are built, tested and run
without Node packages from DATUM:

```bash
cargo xtask check core                         # format, lint, tests, the build for the browser
cargo run -p af-mcp -- --allow testdata/sacm   # the MCP server
```

CI's **Rust** job does the first from a clean checkout on every change to the
core, and fails if the interface's packages were installed. The **Website
files** job makes `docs/af/` with Vite alone.

What cannot be done without DATUM: running, testing or building the interface,
and so a release build of the desktop application.

**What keeps DATUM in one place:** the lint rule `af/boundaries` refuses an
import of it anywhere but `ui/src/design/`, and the crates' check refuses a
crate nothing records ([boundaries](../architecture/boundaries.md)). To replace
the design system is to write that folder again: its files re-export
components, so a replacement needs the same names and properties, and a
stylesheet for the classes `ui/src/app.css` and the screens rely on.
