# The capability file

**Authority: reference.** What the Rust tool can do, and what is planned, is
recorded in one file, [`docs/capabilities.toml`](https://github.com/lasrod/assurance-forge/blob/main/docs/capabilities.toml).
`docs/capabilities.json` is generated from it, and is what the website reads
(issue #561). Decided by the maintainer on 5 December 2026: the source is TOML,
with JSON generated from it, and CI checks that every available row cites a
test that exists, as the [Phase 0 decisions](../roadmap/rust-rebuild-phase-0.md)
asked of the capability matrix. The C++ application's matrix is kept as a
[reference](cpp-capability-matrix.md).

## How the website reads it

The website reads `docs/capabilities.json` from this repository at two refs:
the tag of the latest release, for what the released tool can do, and `main`,
for what the daily build can do. It shows one table with the released status
of each capability, and marks the rows `main` is ahead on. So the path and the
shape stay stable. A change of shape raises `schema`, and needs a matching
change on the website.

## The JSON

```json
{
  "schema": 1,
  "source": "docs/capabilities.toml",
  "capabilities": [
    {
      "id": "AF-STD-002",
      "title": "Open a SACM 2.3 file",
      "description": "A SACM 2.3 XMI file opens in the desktop or the web application, …",
      "status": "available",
      "milestone": 1,
      "tests": ["crates/af-api/tests/core.rs::opening_the_core_sample_gives_its_counts_and_diagram"],
      "docs": []
    }
  ]
}
```

| Field | Holds |
|---|---|
| `schema` | The version of the shape, 1. |
| `source` | The file it is made from. |
| `capabilities` | The rows, in the order of the source, which keeps them by milestone, then `later`. |
| `id` | `AF-<AREA>-<NNN>`, unique. See [Ids](#ids). |
| `title` | A short name, for a user. |
| `description` | One sentence, for a user, ending with a full stop. |
| `status` | `available`, `in-progress` or `planned`. See [Status](#status). |
| `milestone` | `1` to `5`, a number, or `"later"`, a string: the milestone of the [release plan](../roadmap/rust-rebuild-phase-0.md#releases) the capability belongs to. `later` is what comes after milestone 5, such as the GSN extensions. |
| `tests` | The tests that show it, as `<path>::<name>` from the root of the repository. Always present; empty for a row that cites none. |
| `docs` | Pages of the repository that say more, a path with an anchor allowed; the page is checked, the anchor is not. Always present; often empty. |

## Status

| Status | Means | Tests |
|---|---|---|
| `available` | Built and usable, in the desktop and the web application unless the description names one | At least one, each of which exists |
| `in-progress` | Part of it is built; the description says which part is missing | Any; those cited exist |
| `planned` | Not built; a plan or the release plan covers it | None. A planned row with a test has been overtaken |

A status is a claim about the code on the ref the file is read at, not about
the plans. An id of the C++ matrix that is not in the file is not carried over
in that shape: an AI provider and an API key in the application, for one, are
replaced by the user's own agent over MCP.

## Ids

- **001 to 099** is the id of the [C++ capability matrix](cpp-capability-matrix.md)
  where the capability is the same, so a row traces to it. The areas are the
  matrix's: `STD`, `GSN`, `PAT`, `MOD`, `ACP`, `DIA`, `METH`, `ENG`, `AI`, `PLAT`.
- **101 and up**, in the same areas, is a capability new to the Rust tool, or
  one that changed shape, as the C++ project became a single file and its
  recovery a recovery copy.

An id is never given to another capability. These ids are not the problem
codes the tool reports, such as `AF-GSN-009` for a shared identifier: those
are codes of the core, with their own catalogue.

## Tests

A test is cited as `<path>::<name>`:

- a Rust test, `crates/af-gsn/tests/away.rs::w60_each_kind_is_added_joined_as_its_kind_and_reads_back_as_the_away_element`:
  a `fn` of that name, at the top of the file or in a module within it, marked
  `#[test]`, and neither `#[ignore]` nor `#[cfg_attr(…, ignore)]`; the file is
  parsed as Rust, so a `fn` in a string or a comment is not one;
- an interface test, `ui/e2e/away-add.spec.ts::an away goal is added from a module and a row of its table, read-only, opened in its module, and taken back by one undo`:
  a `test(` or `it(` call in the code, not in a comment, a string or a
  template, whose first argument is a string or a template with the name as
  its text, as written in the file;
- a test of a JavaScript module run by Node's own runner,
  `ui/website/website.test.mjs::refuses a face whose hash is not the one pinned`,
  is read as an interface test is.

The check reads the files; it does not run the tests. CI runs them, each on a
pull request that touches what it tests and on `main` after its merges:

- the Rust tests: the workspace's but `af-desktop`'s on Linux, in the
  **Rust** job; `af-desktop`'s, and on Windows `af-mcp`'s, `af-files`' and
  `af-link`'s, in the **Desktop** job; and the whole workspace's on Windows
  and macOS in the **Rust tests** jobs;
- the interface's, in the **Interface** job, which installs DATUM from npm at
  the version `ui/package.json` pins: the unit tests (`pnpm --dir ui check`),
  and the browser tests (`ui/e2e/`) on Windows, in Chromium on a pull request
  and in Chromium, Firefox and WebKit on `main`;
- the website's files' (`ui/website/`), in the **Website files** job, which
  installs nothing of DATUM: `ui/website/` has a lockfile of its own.

[The nightly run](../testing/nightly.md) adds a security scan of the web build and
the timings, and a real agent reviews a case before each release.

## Changing it

Edit `docs/capabilities.toml`, then run

```bash
cargo xtask capabilities           # checks the file and writes docs/capabilities.json
cargo xtask capabilities --check   # checks, and that the JSON is current; writes nothing
```

and commit both files. A change that makes a capability available updates
its row in the same pull request.

The check fails when an id is malformed or given twice, a field is unknown or
missing, a status or milestone is not one of those above, an available row
cites no test, a planned row cites one, a cited test or page does not exist,
or the JSON is not the one the TOML makes. CI's **Capabilities** job runs it
on a change to `docs/`, which holds the file and the pages it cites, to
`crates/`, `ui/e2e/`, `ui/src/` or `ui/website/`, where the tests it cites
live, or to the tool (`crates/xtask`); `cargo test -p xtask` runs it too.
