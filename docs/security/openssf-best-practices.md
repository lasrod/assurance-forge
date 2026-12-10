# OpenSSF Best Practices: the answers for the badge

This page gives an answer and its evidence for each of the 67 "passing"
criteria of the [OpenSSF Best Practices badge](https://www.bestpractices.dev/en/criteria/0),
with a justification ready to paste into the form. It also gives the
status for 1.0 of each of the 55 [silver](https://www.bestpractices.dev/en/criteria/1)
criteria. The maintainer decided on 10 December 2026 to bring the passing
badge before 1.0 (#1019). Read against the repository on 10 December 2026.

Passing: 55 Met, 5 N/A, 3 Unmet, 4 Maintainer.

Silver: 25 Met, 6 N/A, 18 Before 1.0, 6 Open.

Assurance Forge has no entry on bestpractices.dev yet. The badge is passing
once each Unmet answer below is Met and the maintainer has given their four
answers. Silver is not within reach for 1.0: three of its MUSTs need what
one maintainer cannot give alone ([Silver](#silver)).

A test, `crates/xtask/tests/openssf_best_practices.rs`, keeps this page
true. It checks that the criteria are those of the recorded `criteria.yml`,
in its order and at its levels, that the counts above are the tables',
that every Unmet answer cites an issue, and that every path and anchor
cited in the repository exists.

## Unmet

Each is a MUST of the passing level, with the issue that closes it:

- `release_notes`: no CHANGELOG, and two releases with empty notes. #1028.
- `vulnerability_report_private`: private vulnerability reporting is off,
  so the form that `SECURITY.md` names first does not open. #1029.
- `crypto_keylength`: the web link's pairing code is HMAC-SHA-256's key
  and has 80 bits, below the 112 bits that NIST's minimum sets for a
  symmetric key through 2030. #920 (V11.2.3, V11.5.1) holds the choice.

## The maintainer's answers

Two are about a person, not the repository. Two are about the licence of
what ships, which the README describes in a way that only the maintainer can
settle for the form. The proposed text is a starting point.

| Criterion | Level | Proposed answer | What the maintainer decides |
|---|---|---|---|
| `know_secure_design` | MUST | Met: "The maintainer designs Assurance Forge against a written threat model, with its trust boundaries and the secure design principles it applies (least privilege for agents, fail-safe defaults, complete mediation of each agent's access, no `unsafe` code): https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md" | Whether the maintainer, the one person who develops the software, knows how to design secure software (the criterion names Saltzer and Schroeder's principles). If so, the text to paste |
| `floss_license` | MUST | Met: "Assurance Forge's own code (the core, the shells and the interface's code) is under the MIT licence. The application as shipped also includes DATUM, its design system, under a licence of its own that allows its use only as part of Assurance Forge, as the README says: https://github.com/lasrod/assurance-forge/blob/main/README.md#licence" | Whether "the software produced by the project" is Assurance Forge's own code, which is MIT (Met), or the application as shipped, DATUM included, which the README says is not wholly open source in the OSI's sense (Unmet unless DATUM's licence changes) |
| `floss_license_osi` | SUGGESTED | Met for Assurance Forge's own code, under MIT; or Unmet for the application as shipped, which needs DATUM's licence, which is not OSI-approved | The same decision as `floss_license` |
| `know_common_errors` | MUST | Met: "The common weaknesses of this kind of software, and what counters each, are mapped requirement by requirement to OWASP ASVS 5.0 Level 2 and the OWASP Top 10 for LLM Applications: https://github.com/lasrod/assurance-forge/blob/main/docs/security/asvs-5-l2.md" | Whether the maintainer knows the common kinds of errors that lead to vulnerabilities in this software, and at least one way to counter or mitigate each. If so, the text to paste |

### Questions for the maintainer

1. **`know_secure_design` and `know_common_errors`:** Met, and with what
   text.
2. **`floss_license` and `floss_license_osi`:** the badge asks about "the
   software produced by the project". If that is Assurance Forge's own
   code, both are Met. If it is the application as shipped, DATUM
   included, the README says it is not wholly open source, and
   `floss_license` is a MUST left unmet unless DATUM's licence changes.
3. **`vulnerability_report_response`:** answered N/A. GitHub holds no
   security advisory. Please confirm that no vulnerability report came by
   email in the last six months.
4. **`crypto_keylength`:** #920's choice decides it. A pairing code of 112
   bits or more meets it. Keeping 80 bits leaves a MUST unmet, and with it
   the badge.
5. **Silver:** whether to adopt the Developer Certificate of Origin
   (`dco`); whether GitHub's artifact attestations, once SR12 makes them,
   are the signature `signed_releases` asks for; and who could carry on
   the project if you could not (`access_continuity`).

## By hand

1. **Turn on private vulnerability reporting** (#1029): Settings, Code
   security, Private vulnerability reporting.
2. **Dismiss CodeQL alert 36** as used in tests. It is the test's pairing
   code in `crates/af-mcp/tests/web.rs`, as alerts 16 to 27 were
   ([owasp.md](owasp.md#what-is-checked-and-where)).
3. **Create the entry** at <https://www.bestpractices.dev>, signed in with
   GitHub: the repository `https://github.com/lasrod/assurance-forge`, the
   website `https://lasrod.github.io/assurance-forge/`.
4. **Paste the answers** from the tables below, criterion by criterion, and
   give the four that are the maintainer's.
5. **When #1028, #1029 and #920 are closed**, set each answer to Met on the
   site, as this page will say (the test counts the answers again).
6. **The README badge**, once the badge is held. The README has no
   Scorecard badge yet; the two can go side by side, as libSACM has them.
7. **The records #1019 lists** once the badge is held: #712's Priority 2,
   the "After 1.0" list of [Security for 1.0](../roadmap/security-1-0.md),
   #897, the Scorecard alert in [owasp.md](owasp.md) and the
   [threat model](threat-model.md).
8. **Keep it true.** Read the answers again before each release. Four
   depend on the date: `report_responses`, `enhancement_responses`,
   `vulnerability_report_response` and `vulnerabilities_fixed_60_days`.

## Basics

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `description_good` | MUST | Met | The README opens with what Assurance Forge is and does: a tool for building, reviewing and navigating safety cases in GSN, stored as SACM 2.3 XMI: https://github.com/lasrod/assurance-forge/blob/main/README.md |
| `interact` | MUST | Met | The README says how to obtain it (a release to download, or building from source) and where to go to contribute, report a bug or a vulnerability, and ask a question: https://github.com/lasrod/assurance-forge/blob/main/README.md#contributing |
| `contribution` | MUST | Met | CONTRIBUTING.md: changes come as pull requests against main, each with one purpose, saying what changed and how it was checked: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#pull-requests |
| `contribution_requirements` | SHOULD | Met | CONTRIBUTING.md names the checks a change must pass (rustfmt, clippy, the tests), the code style, and when tests are required: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#before-opening-a-pull-request |
| `floss_license` | MUST | Maintainer | The maintainer's own answer: see "The maintainer's answers" on this page. |
| `floss_license_osi` | SUGGESTED | Maintainer | The maintainer's own answer: see "The maintainer's answers" on this page. |
| `license_location` | MUST | Met | LICENSE.md at the root of the repository: https://github.com/lasrod/assurance-forge/blob/main/LICENSE.md |
| `documentation_basics` | MUST | Met | The README, the architecture, and the documentation site with the plans, the security pages and the reference: https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md and https://lasrod.github.io/assurance-forge/ |
| `documentation_interface` | MUST | Met | The MCP server's tools, made from the code and checked current by CI: https://github.com/lasrod/assurance-forge/blob/main/docs/reference/mcp.md; the file format is SACM 2.3 XMI, with the GSN mapping recorded: https://github.com/lasrod/assurance-forge/blob/main/docs/standards/sacm-gsn-mapping.md |
| `sites_https` | MUST | Met | The repository and the releases are on GitHub, and the documentation is on GitHub Pages with HTTPS enforced: https://lasrod.github.io/assurance-forge/ |
| `discussion` | MUST | Met | GitHub issues, pull requests and Discussions: https://github.com/lasrod/assurance-forge/issues |
| `english` | SHOULD | Met | The documentation is in English, and reports are handled in English: https://github.com/lasrod/assurance-forge/blob/main/README.md |
| `maintained` | MUST | Met | Developed every day: over 1,300 commits since 10 November 2026: https://github.com/lasrod/assurance-forge/commits/main |

## Change Control

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `repo_public` | MUST | Met | A public Git repository: https://github.com/lasrod/assurance-forge |
| `repo_track` | MUST | Met | Git records each change, its author and its date: https://github.com/lasrod/assurance-forge/commits/main |
| `repo_interim` | MUST | Met | Each change is merged to main through a pull request as it is made, between releases: https://github.com/lasrod/assurance-forge/commits/main |
| `repo_distributed` | SUGGESTED | Met | Git: https://github.com/lasrod/assurance-forge |
| `version_unique` | MUST | Met | Each release has its own version and tag: https://github.com/lasrod/assurance-forge/releases |
| `version_semver` | SUGGESTED | Met | Semantic Versioning, with pre-release labels (0.3.0-alpha.3); the workspace is at 0.4.0-dev: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `version_tags` | SUGGESTED | Met | Each release is a git tag of its version: https://github.com/lasrod/assurance-forge/tags |
| `release_notes` | MUST | Unmet | Not yet for every release: there is no CHANGELOG, and 0.1.0-alpha.2 and 0.3.0-alpha.2 have empty notes. #1028 adds a CHANGELOG with a section per release: https://github.com/lasrod/assurance-forge/releases |
| `release_notes_vulns` | MUST | N/A | No release has fixed a publicly known vulnerability with a CVE or similar. |

## Reporting

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `report_process` | MUST | Met | GitHub issues, with a form for bug reports: https://github.com/lasrod/assurance-forge/blob/main/.github/ISSUE_TEMPLATE/bug_report.yml |
| `report_tracker` | SHOULD | Met | GitHub issues: https://github.com/lasrod/assurance-forge/issues |
| `report_responses` | MUST | Met | Each bug report from outside the project in the last twelve months has been answered: one within four days, the other fixed by a pull request: https://github.com/lasrod/assurance-forge/issues?q=is%3Aissue |
| `enhancement_responses` | SHOULD | Met | No enhancement request has come from outside the project in the last twelve months. The project's own are planned in milestones and answered by pull requests: https://github.com/lasrod/assurance-forge/issues?q=is%3Aissue |
| `report_archive` | MUST | Met | GitHub issues, open and closed, are public and searchable: https://github.com/lasrod/assurance-forge/issues?q=is%3Aissue |
| `vulnerability_report_process` | MUST | Met | SECURITY.md says how to report a vulnerability and what to expect: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#reporting-a-vulnerability |
| `vulnerability_report_private` | MUST | Unmet | SECURITY.md names GitHub's private reporting form first, but the form is not turned on; until #1029, only email remains: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#reporting-a-vulnerability |
| `vulnerability_report_response` | MUST | N/A | No vulnerability report has been received in the last six months. SECURITY.md promises an acknowledgement within 7 days. |

## Quality

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `build` | MUST | Met | Cargo builds the core and the desktop application, and pnpm the interface; the README gives the commands: https://github.com/lasrod/assurance-forge/blob/main/README.md#building-and-starting-it |
| `build_common_tools` | SUGGESTED | Met | Cargo, the standard Rust build tool, and pnpm for the interface: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `build_floss_tools` | SHOULD | Met | Rust, Cargo, Node.js, pnpm, wasm-pack, Vite and the Tauri CLI are FLOSS: https://github.com/lasrod/assurance-forge/blob/main/rust-toolchain.toml |
| `test` | MUST | Met | The tests are in the repository under the MIT licence; `cargo test --workspace` runs them, and `pnpm --dir ui check` and `pnpm --dir ui e2e` the interface's: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#before-opening-a-pull-request |
| `test_invocation` | SHOULD | Met | `cargo test`, the standard for Rust, and pnpm scripts for the interface: https://github.com/lasrod/assurance-forge/blob/main/ui/package.json |
| `test_most` | SUGGESTED | Met | The Rust tests cover 90.3% of the workspace's lines; the interface has unit tests and browser tests in three browsers: https://github.com/lasrod/assurance-forge/blob/main/docs/testing/coverage.md |
| `test_continuous_integration` | SUGGESTED | Met | GitHub Actions runs the tests on every pull request and every push to main, on Linux and Windows, and on macOS too on main: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `test_policy` | MUST | Met | A capability is described as supported only when a test shows it, and changes to reading, writing, mapping or editing need tests: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#principles |
| `tests_are_added` | MUST | Met | Each capability cites the tests that show it, and CI fails when a cited test does not exist: https://github.com/lasrod/assurance-forge/blob/main/docs/capabilities.toml |
| `tests_documented_added` | SUGGESTED | Met | The pull request template asks that new or changed behaviour has a test: https://github.com/lasrod/assurance-forge/blob/main/.github/pull_request_template.md |
| `warnings` | MUST | Met | Clippy and rustc's lints, `unsafe_code = "forbid"`, TypeScript in strict mode and ESLint: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `warnings_fixed` | MUST | Met | CI runs clippy with warnings as errors, and the TypeScript and ESLint checks, as required checks on main: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `warnings_strict` | SUGGESTED | Met | Every warning fails CI: clippy's lints with `-D warnings`, TypeScript strict with unused names refused, and ESLint rules that forbid unsafe sinks: https://github.com/lasrod/assurance-forge/blob/main/ui/eslint.config.js |

## Security

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `know_secure_design` | MUST | Maintainer | The maintainer's own answer: see "The maintainer's answers" on this page. |
| `know_common_errors` | MUST | Maintainer | The maintainer's own answer: see "The maintainer's answers" on this page. |
| `crypto_published` | MUST | Met | Only published algorithms: HMAC-SHA-256 and SHA-256, and the system's random generator: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_call` | SHOULD | Met | No cryptography of the project's own: RustCrypto's `hmac`, `sha2` and `subtle`, `getrandom`, and the browser's WebCrypto: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_floss` | MUST | Met | RustCrypto and getrandom are FLOSS, and WebCrypto is in the FLOSS browsers: https://github.com/lasrod/assurance-forge/blob/main/Cargo.lock |
| `crypto_keylength` | MUST | Unmet | The desktop link's token and the nonces have 256 bits, but the web link's pairing code, which keys HMAC-SHA-256, has 80 bits. #920 decides a longer code: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_working` | MUST | Met | No broken algorithm. SHA-1 appears only inside the WebSocket handshake, which the protocol requires and which protects nothing; the threat model records it: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_weaknesses` | SHOULD | Met | No security mechanism depends on SHA-1 or another weak algorithm or mode; SHA-1 is only in the WebSocket handshake: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_pfs` | SHOULD | N/A | Assurance Forge has no key agreement protocol: the web link proves a shared code and derives no session key, and TLS is the web host's. |
| `crypto_password_storage` | MUST | N/A | Assurance Forge has no user accounts and stores no passwords. |
| `crypto_random` | MUST | Met | The token and the nonces come from the operating system's generator (getrandom), and the pairing code from the browser's `crypto.getRandomValues`: https://github.com/lasrod/assurance-forge/blob/main/ui/src/core/webAgents.ts |
| `delivery_mitm` | MUST | Met | The source and the releases are delivered by GitHub over HTTPS, and the documentation by GitHub Pages with HTTPS enforced. The web application will be served over HTTPS only: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#b11-the-build-and-release-path |
| `delivery_unsigned` | MUST | Met | No hash is fetched over HTTP. The checksums a release will carry are served beside it by GitHub over HTTPS, and the tools CI downloads are checked against SHA-256 values it holds: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |
| `vulnerabilities_fixed_60_days` | MUST | Met | No vulnerability in Assurance Forge is publicly known. Its dependencies are checked against RustSec and osv.dev on every change and weekly, and each exception names its reach, its issue and the date it lapses: https://github.com/lasrod/assurance-forge/blob/main/osv-scanner.toml |
| `vulnerabilities_critical_fixed` | SHOULD | Met | None has been reported. SECURITY.md sets a critical vulnerability's fix within 14 days: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#remediation-time-frames |
| `no_leaked_credentials` | MUST | Met | No credential is in the repository: gitleaks reads the whole history on every change, and GitHub secret scanning with push protection is on: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |

## Analysis

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `static_analysis` | MUST | Met | CodeQL on the Rust and TypeScript sources and clippy run on every pull request and on main, as required checks: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |
| `static_analysis_common_vulnerabilities` | SUGGESTED | Met | CodeQL runs its `security-extended` queries: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |
| `static_analysis_fixed` | MUST | Met | Every open code scanning alert is triaged, with an issue or a reason: CodeQL's one finding in a script was fixed, and those on test vectors dismissed as used in tests; the latest of them, alert 36 of 9 December 2026, waits for the same dismissal: https://github.com/lasrod/assurance-forge/blob/main/docs/security/owasp.md#what-is-checked-and-where |
| `static_analysis_often` | SUGGESTED | Met | On every pull request, every push to main, and weekly: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |
| `dynamic_analysis` | SUGGESTED | Met | Five cargo-fuzz targets fuzz the readers of untrusted input under AddressSanitizer each week, and every change runs them over their seeds: https://github.com/lasrod/assurance-forge/tree/main/fuzz/fuzz_targets |
| `dynamic_analysis_unsafe` | SUGGESTED | N/A | Assurance Forge is written in Rust and TypeScript, and `unsafe` code is forbidden in the whole workspace. |
| `dynamic_analysis_enable_assertions` | SUGGESTED | Met | The tests run in Cargo's development profile, with debug assertions and overflow checks on: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `dynamic_analysis_fixed` | MUST | Met | An input that fails a fuzz target is kept as the run's artifact, to become a test in its crate; the last full run, on 8 December 2026, found none: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |

## Silver

The status of each silver criterion for 1.0. **Met**: met now. **N/A**:
not applicable, with why. **Before 1.0**: can be met by 1.0, with what it
takes. **Open**: left open, with why.

Three MUSTs stay open, so silver is not within reach for 1.0:
`access_continuity` needs a second person who can carry on the project,
`build_repeatable` needs two builds compared, and `signed_releases` needs
signing, which is after 1.0.

| Criterion | Level | For 1.0 | What it takes, or why |
|---|---|---|---|
| `achieve_passing` | MUST | Before 1.0 | The passing badge: the three Unmet answers above, and the maintainer's four |
| `contribution_requirements` | MUST | Met | CONTRIBUTING.md names the checks, the code style and when tests are needed: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#code-style |
| `dco` | SHOULD | Before 1.0 | No DCO or CLA. A paragraph in CONTRIBUTING.md adopting the Developer Certificate of Origin, with `git commit -s`: the maintainer's choice |
| `governance` | MUST | Before 1.0 | A GOVERNANCE.md saying how decisions are made (the maintainer decides) and how a dispute is settled, as libSACM has one |
| `code_of_conduct` | MUST | Met | The Contributor Covenant at the root: https://github.com/lasrod/assurance-forge/blob/main/CODE_OF_CONDUCT.md |
| `roles_responsibilities` | MUST | Before 1.0 | GOVERNANCE.md naming the roles (maintainer, contributor, reporter) and what each does, and who has which |
| `access_continuity` | MUST | Open | One person holds the repository, its settings and its releases. It needs a second person who can create and close issues, merge and release within a week. GitHub's successor setting for a personal account is one part of it. The maintainer's decision |
| `bus_factor` | SHOULD | Open | One maintainer. It needs a second person who knows the code |
| `documentation_roadmap` | MUST | Before 1.0 | A roadmap page for the next year: what is intended and what is not. The plans in `docs/roadmap/` are per milestone: https://github.com/lasrod/assurance-forge/blob/main/docs/roadmap/rust-rebuild-phase-0.md |
| `documentation_architecture` | MUST | Met | https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md |
| `documentation_security` | MUST | Met | The security policy, the threat model with its trust boundaries, and the OWASP assessments: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md |
| `documentation_quick_start` | MUST | Before 1.0 | The README's start is for developers. A user's quick start comes with SR13's installation guide, once the packages are released (#793): https://github.com/lasrod/assurance-forge/blob/main/docs/roadmap/security-1-0.md |
| `documentation_current` | MUST | Before 1.0 | Pages are updated in the change that alters what they describe, and CI checks the generated ones. One known defect: SUPPORT.md links two pages of the C++ application (#1030) |
| `documentation_achievements` | MUST | Before 1.0 | The badge in the README within 48 hours of being granted ([By hand](#by-hand)) |
| `accessibility_best_practices` | SHOULD | Before 1.0 | The browser tests drive the interface by role and keyboard, but no assessment against WCAG 2.2 AA is written. One is needed before 1.0: https://github.com/lasrod/assurance-forge/tree/main/ui/e2e |
| `internationalization` | SHOULD | Met | The core returns codes, and the interface makes the words from them in one place, ready for translation: https://github.com/lasrod/assurance-forge/tree/main/ui/src/i18n |
| `sites_password_security` | MUST | N/A | The project's sites are GitHub's; the project stores no passwords |
| `maintenance_or_update` | MUST | Before 1.0 | Only the latest release is supported (SECURITY.md); each release's notes say what it does to existing files, with #1028 |
| `report_tracker` | MUST | Met | GitHub issues: https://github.com/lasrod/assurance-forge/issues |
| `vulnerability_report_credit` | MUST | N/A | No vulnerability has been resolved in the last 12 months. SECURITY.md promises credit in the advisory and the release notes |
| `vulnerability_response_process` | MUST | Met | SECURITY.md: the response times and the remediation time frames by severity: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#what-to-expect |
| `coding_standards` | MUST | Before 1.0 | CONTRIBUTING.md names Rust's style (rustfmt and clippy). The interface's (TypeScript strict and the ESLint configuration) is to be named beside it |
| `coding_standards_enforced` | MUST | Met | rustfmt's check, clippy and ESLint are required checks in CI: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `build_standard_variables` | MUST | Met | Cargo honours `RUSTFLAGS`, C code a dependency builds through the `cc` crate honours `CC` and `CFLAGS`, and the workspace sets no flags of its own: https://github.com/lasrod/assurance-forge/blob/main/.cargo/config.toml |
| `build_preserve_debug` | SHOULD | Met | Cargo keeps debug information when it is asked for (`CARGO_PROFILE_DEV_DEBUG=true`, `CARGO_PROFILE_RELEASE_DEBUG=true`). By default the development profile keeps line tables only, to save disk, as its comment says: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `build_non_recursive` | MUST | Met | One Cargo workspace with one dependency graph: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `build_repeatable` | MUST | Open | Nothing shows that two builds of a tag are the same bit for bit. Once SR12 builds the release in CI, a second build compared with the first would show it, and the packages' time stamps would need fixing first |
| `installation_common` | MUST | Before 1.0 | The Tauri bundler makes an NSIS installer, a `.deb` and a `.dmg`; CI installs and removes the Windows and Linux ones. They are published with the release (#793): https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `installation_standard_variables` | MUST | Before 1.0 | Each package installs where its system's installer is told to (the NSIS installer's folder, dpkg's paths). Answered once the packages are published (#793) |
| `installation_development_quick` | MUST | Met | A clone with its submodules, then `cargo test --workspace`, and `pnpm --dir ui install` for the interface: https://github.com/lasrod/assurance-forge/blob/main/README.md#building-and-starting-it |
| `external_dependencies` | MUST | Met | `Cargo.toml` and `Cargo.lock`, `ui/package.json` and `ui/pnpm-lock.yaml`: https://github.com/lasrod/assurance-forge/blob/main/Cargo.lock |
| `dependency_monitoring` | MUST | Met | cargo-deny and osv-scanner on every change and weekly, and Dependabot for the crates, the submodules and the actions: https://github.com/lasrod/assurance-forge/blob/main/.github/dependabot.yml |
| `updateable_reused_components` | MUST | Met | Every dependency comes through Cargo or pnpm; nothing is vendored: https://github.com/lasrod/assurance-forge/blob/main/deny.toml |
| `interfaces_current` | SHOULD | Met | A deprecated API is a warning, and warnings fail CI: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `automated_integration_testing` | MUST | Met | CI runs the tests on every pull request and every push to main, and reports each result: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `regression_tests_added50` | MUST | Before 1.0 | Fixes come with tests (CONTRIBUTING.md), but nobody has counted them. The bugs fixed in the last six months are to be counted against their tests |
| `test_statement_coverage80` | MUST | Before 1.0 | Rust 90.3% and the interface's unit tests 36.6% of lines: 79.3% together. The browser tests are not measured; measuring them, or more unit tests, would pass 80%: https://github.com/lasrod/assurance-forge/blob/main/docs/testing/coverage.md |
| `test_policy_mandated` | MUST | Before 1.0 | CONTRIBUTING.md requires tests for reading, writing, mapping and editing. One sentence extends it to every new capability |
| `tests_documented_added` | MUST | Met | The pull request template asks for a test of new behaviour: https://github.com/lasrod/assurance-forge/blob/main/.github/pull_request_template.md |
| `warnings_strict` | MUST | Met | Every warning fails CI, in Rust and TypeScript: https://github.com/lasrod/assurance-forge/blob/main/ui/tsconfig.app.json |
| `implement_secure_design` | MUST | Met | Least privilege for agents, deny by default, every access checked: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md |
| `crypto_weaknesses` | MUST | Met | As at passing: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_algorithm_agility` | SHOULD | Open | The algorithms are fixed in code and change only with a release; #920 (V11.2.2) records it as a policy or adds a version to the pairing |
| `crypto_credential_agility` | MUST | Met | The token is in its own instance record and the pairing code in the tab's storage; both are made anew each time, without rebuilding: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#data-v1411-v1412 |
| `crypto_used_network` | SHOULD | Open | The web link is `ws://` on 127.0.0.1: no certificate a browser trusts can be had for the loopback address (GP13; #920) |
| `crypto_tls12` | SHOULD | N/A | The software does not implement TLS; the web host does |
| `crypto_certificate_verification` | MUST | N/A | No code of the project's makes a TLS connection: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#communication-v1311 |
| `crypto_verification_private` | MUST | N/A | No code of the project's makes a TLS connection |
| `signed_releases` | MUST | Open | Signing is after 1.0 (#712's Priority 2; #793 for the bundle). Whether SR12's artifact attestations, with `gh attestation verify` in SR13's guide, count as the signature is the maintainer's question |
| `version_tags_signed` | SUGGESTED | Before 1.0 | The tags so far are not signed. The 1.0 tag can be signed with `git tag -s` |
| `input_validation` | MUST | Met | Each input's rules and what refuses it: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#inputs-and-their-validation-rules-v211-to-v213 |
| `hardening` | SHOULD | Before 1.0 | The desktop's CSP and capabilities are checked in CI; its missing directives and the web build's CSP and headers are SR6 (GP7, GP8): https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#gaps |
| `assurance_case` | MUST | Met | A security assurance case in GSN, built with Assurance Forge, over the threat model's trust boundaries and the OWASP assessments: https://github.com/lasrod/assurance-forge/blob/main/docs/assurance/security-1-0.sacm |
| `static_analysis_common_vulnerabilities` | MUST | Met | CodeQL's `security-extended` queries: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |
| `dynamic_analysis_unsafe` | MUST | N/A | No code of the project's is in a memory-unsafe language; `unsafe` is forbidden |

## Sources

- **Criteria.** The ids, levels and order are those of the badge
  application's `criteria/criteria.yml`, levels 0 and 1, read on 10
  December 2026 from <https://github.com/coreinfrastructure/best-practices-badge>
  at commit `880f1cb943a815f4418980391360d47e707321fa`, the file's last
  change (blob `7804ec1a56e6423d58b23fc67e9ec9d4a6d43e7b`). The criteria's
  words are from its `config/locales/en.yml`.
- **Evidence.** [owasp.md](owasp.md), [asvs-5-l2.md](asvs-5-l2.md),
  [threat-model.md](threat-model.md) and
  [Security for 1.0](../roadmap/security-1-0.md); the repository's settings
  as `gh api` read them on 10 December 2026: private vulnerability reporting
  off, secret scanning and push protection on, GitHub Pages with HTTPS
  enforced.
