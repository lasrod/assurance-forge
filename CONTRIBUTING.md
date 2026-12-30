# Contributing

Read the [README](README.md) for what Assurance Forge is and
[`ARCHITECTURE.md`](ARCHITECTURE.md) for the shape of the code before changing
it. How decisions are made, and who holds which role, is in
[`GOVERNANCE.md`](GOVERNANCE.md).

## If you are not the maintainer

**Tell us what is wrong or what you miss; please do not send code.** Open an
issue, or a discussion, and describe it in your own words: what you did, what
happened, and what you expected. The maintainer reads it before work on it
starts. Report a vulnerability privately, as [SECURITY.md](SECURITY.md) says.

Assurance Forge takes no code from outside the project, and only contributors the
maintainer has accepted can open a pull request. That is no judgement of you: it
is how a project with one maintainer keeps harmful code out. The code is open, and
you may change your own copy under its licence. The rule and its reason:
[What comes from outside](GOVERNANCE.md#what-comes-from-outside).

The rest of this page is for whoever works on the project.

## Principles

- **The user's argument is theirs.** SACM XMI is the source of truth. The tool
  must never silently change or reinterpret a safety argument, and a file that
  is read and written again must keep its meaning.
- **Nothing leaves the machine without consent.** AI and MCP features are
  explicit and user-controlled.
- **Claims are backed by tests.** A capability is described as supported only
  when a test shows it.
- **Small and fast.** Prefer a small crate with narrow dependencies. A change
  should be checkable in seconds locally.

## Before opening a pull request

```bash
cargo xtask doctor            # what this machine lacks, and how to get it
cargo xtask check --changed   # the checks your change needs, as CI runs them
```

[Building and checking](docs/engineering/development.md) goes from a clone to
a checked change, for the core alone and for the whole application.

Changes to how a case is read, written, mapped between GSN and SACM, or edited
need tests. So does every new capability, with a test that shows it working,
and every bug fix, with a regression test that fails without the fix.
A test that needs what a computer may not let it make, such as a symbolic
link, may leave that part out on a person's computer and says so; in CI it
fails (`crates/af-files/tests/common/tried.rs`).
Changes to the interface should be checked in the running application.

## Code style

- Rust 2024 edition, formatted with `rustfmt` (`rustfmt.toml`) and clean
  under `clippy` with every warning an error.
- No `unsafe`.
- The interface is TypeScript under `strict`, with unused locals and
  parameters refused (`ui/tsconfig.app.json`), and clean under ESLint's
  configuration in `ui/eslint.config.js`: the recommended rules for
  JavaScript and TypeScript, React's rules of hooks, and no HTML or `eval`
  made from text. `pnpm --dir ui check` runs both; an error fails it.
- Full words for names; abbreviations only for established domain terms (SACM,
  GSN, SCCG, ACP).
- Each crate's top-level documentation says what the crate owns and what it must
  not do.
- Text shown to users is produced in the frontend. The core returns codes and
  arguments.

## The interface's design

The interface follows the design contract of
[DATUM](https://github.com/lasrod/datum-ui), its design system: read the
contract (`skills/datum-contract/` in a DATUM checkout on the version
`ui/package.json` pins) before designing, building or reviewing interface work.

- A new screen or workflow is designed before it is built.
- Every pull request that changes the interface has its design reviewed
  against the contract, and its accessibility where controls or focus change.
- A part DATUM lacks is raised there and built there, not here.

## Pull requests

- One purpose per pull request, but changes that are ready at the same time go
  into one, so that CI runs once for them: a `batch/` branch that merges the
  reviewed branches, and a description that names each part, its class and its
  pull request if it has one. Merged with a merge commit, the parts show as
  merged too. Each part keeps the reviews and the approval its class asks for.
  What a rule wants alone stays alone: a new version of DATUM, a release.
- Open a pull request as a **draft**, and mark it ready for review once its
  reviews are done and nothing more is to be pushed. A draft runs the quick
  checks alone. Its **Interface** check fails and says so, as nothing untested
  may look tested. Of a stack of branches only the top one is made ready: it
  holds the others. Set its base to `main` first, as a pull request into another
  branch runs the quick checks alone too.
- Say what changed for a user, and how you checked it.
- A change a user would notice adds a changelog fragment: a file of its
  own in [`changes/`](changes/README.md), `<issue>.<group>.md`, its group
  one of Added, Changed, Deprecated, Removed, Fixed or Security, its text
  the entry in words for a user rather than for a developer. Never edit
  `## [Unreleased]` in [`CHANGELOG.md`](CHANGELOG.md): two pull requests
  then never change the same lines, and a release folds the fragments in.
  A fix of a vulnerability names its advisory. A change to what a file
  holds, or to which files are read, says in an `upgrading` fragment what it does
  to existing files.
- What the change makes untrue is corrected in it: the page of the part in
  `docs/architecture/`, `ARCHITECTURE.md` when the shape or a rule changes,
  and [the files made from others](docs/engineering/commands.md#files-made-from-others).
  A capability that becomes available has its row in `docs/capabilities.toml`.
- A new security check accepts the known forms and refuses the rest, and an
  agent told to get past it reviews it before it merges
  ([why](docs/security/causes.md)).
- Do not edit files under `external/` or `examples/`; they are submodules.

## Signing off

Assurance Forge uses the [Developer Certificate of Origin](https://developercertificate.org/)
(DCO). Signing off a commit, with `git commit -s`, adds a line
`Signed-off-by: Your Name <you@example.com>` and certifies the DCO's
statement for it: that you wrote the change, or otherwise have the right
to contribute it under the project's licence.

Sign off every commit. Nothing checks it yet; a check in CI will require
it once contributions come from others, from the date it is turned on,
and earlier commits stay as they are. A commit an agent makes for you
carries your sign-off, so it is your certification: sign off only what
you may contribute.

## The C++ application

The previous implementation lives on the
[`cpp` branch](https://github.com/lasrod/assurance-forge/tree/cpp). It receives
no new features.

## Releasing

The maintainer releases; a release is built by the **Release** workflow
(`.github/workflows/release.yml`, SR12 of
[Security for 1.0](docs/roadmap/security-1-0.md)), never on a machine.

1. A release pull request sets the version in `Cargo.toml` and in the
   `tauri.conf.json` of `crates/af-desktop` and `crates/af-connect-app`
   (`0.4.0-alpha.1`: no `v`), writes its
   section in `CHANGELOG.md` from the fragments
   (`cargo xtask changelog release 0.4.0-alpha.1 YYYY-MM-DD`, which removes
   them), makes
   the capabilities and the website's files again, and adds the files every
   later version is to read (`cargo run -p af-api --example kept`,
   [docs/testing/compatibility.md](docs/testing/compatibility.md)).
   [The OWASP page](docs/security/owasp.md#how-this-page-is-kept-current) is read
   again, statuses and gaps, and so are the security faults closed since the last
   release, for [causes that come back](docs/security/causes.md#before-each-release). Its description
   answers the four points of
   [At a release](docs/engineering/compatibility.md#at-a-release): what breaks,
   what a user does about it, the test of each changed format, and the
   platforms. Run the Release
   workflow on its branch by hand (Actions, Release, Run workflow): the
   same build and checks as a tag's, with no release.
2. Once it is merged, tag the merge commit on `main` with the version and
   push the tag (`git tag -a 0.4.0-alpha.1 -m 0.4.0-alpha.1`,
   `git push origin 0.4.0-alpha.1`). The workflow refuses a tag that is not
   the workspace version, is not on `main`, or has no dated section, and
   attests and drafts nothing until the commit's CI and Security runs on
   `main` have passed, which it waits for. When other merges came soon after,
   the commit's CI run may be cancelled ([why](docs/architecture/checks.md#when-ci-runs-what)):
   run it again (`gh run rerun <run>`) before pushing the tag. Cancelled after
   that, run it again, and then the Release workflow's failed jobs.
3. The workflow makes a **draft** release with the packages, the web
   application's site, their SBOMs,
   the licence report, the manifest and `SHA256SUMS`, every file attested.
   Read the draft, download its files again elsewhere and check them
   (`sha256sum -c SHA256SUMS`, `gh attestation verify <file> --repo
   lasrod/assurance-forge`), then publish it. Publishing starts the **Web
   application** workflow, which deploys the site from the release to `app.`
   once the maintainer approves.
4. Once [the web application](https://app.assurance-forge.com/) serves
   the release, confirm that the update in the website repository has
   merged. Check the [public downloads](https://www.assurance-forge.com/#download)
   for both the desktop application and Connect. The release is complete
   when every package link names the published version.

The **Website downloads** workflow checks every six hours, including
prereleases. It opens or updates one issue here once a link has been
behind for 24 hours, counted from the first release it does not follow. If the site cannot be read or no package
links are found, the check fails. Run it again from Actions on `main`
after the website update and close the issue once the links are current.

To make it again, delete the draft (not the tag) and re-run the workflow's
failed or all jobs on the tag. That is for a draft alone: a published release is
not changed, and what is wrong with it is put right in the next one. GitHub's
immutable releases, on since 25 December 2026, refuse the change too: after
publishing, `gh release view <version> --json isImmutable` answers `true` (#1688).
