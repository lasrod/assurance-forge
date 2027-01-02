# OpenSSF Best Practices: the answers for the badge

This page gives an answer and its evidence for each of the 67 "passing"
criteria of the [OpenSSF Best Practices badge](https://www.bestpractices.dev/en/criteria/0),
with a justification ready to paste into the form. It also gives the
status for 1.0 of each of the 55 [silver](https://www.bestpractices.dev/en/criteria/1)
criteria. The maintainer decided on 10 December 2026 to bring the passing
badge before 1.0 (#1019). Read against the repository on 10 December 2026,
and on 11 December again for `release_notes`, `release_notes_vulns`,
`maintenance_or_update` and `achieve_passing` (#1028), and on 12 December
for `crypto_keylength` (#920). Read again on 15 December 2026 for
`documentation_quick_start`, `installation_common`,
`installation_standard_variables` and `signed_releases`, which the
[installation guide](guide.md) answers (SR13, #1278), and for `governance`,
`roles_responsibilities`, `documentation_current`, `coding_standards`,
`test_policy_mandated` and `hardening` (#1019), and for
`accessibility_best_practices`, which the
[WCAG 2.2 AA assessment](../accessibility/wcag-2-2-aa.md) answers (#1019).
Read again on 2 January 2027 for `floss_license`, since DATUM is under the
Apache License 2.0 (#2034), and the same day for the answers that the
releases since 0.5.0 and the five advisories changed: `sites_https`,
`maintained`, `version_semver`, `release_notes`, `release_notes_vulns`,
`vulnerability_report_response`, `test_most`, `delivery_mitm`,
`delivery_unsigned`, `vulnerabilities_fixed_60_days`,
`vulnerabilities_critical_fixed`, `static_analysis_fixed`,
`dynamic_analysis_fixed`, `accessibility_best_practices` and
`vulnerability_report_credit`. The badge was granted that day, which
answers `achieve_passing` and `documentation_achievements`.

Passing: 63 Met, 4 N/A, 0 Unmet, 0 Maintainer.

Silver: 40 Met, 6 N/A, 4 Before 1.0, 5 Open.

The entry is [project 19163](https://www.bestpractices.dev/en/projects/19163),
made on 2 January 2027 and passing since that day. The badge rests on the
project's own answers: nobody outside the project has checked them. Silver is
not within reach for 1.0: two of its MUSTs stay open, one needing a second
person and one two builds compared ([Silver](#silver)).

A test, `crates/xtask/tests/openssf_best_practices.rs`, keeps this page
true. It checks that the criteria are those of the recorded `criteria.yml`,
in its order and at its levels, that the counts above are the tables',
that every Unmet answer cites an issue, and that every path and anchor
cited in the repository exists.

**`.bestpractices.json`**, at the repository's root, holds the answers Met and
N/A of this page in the form bestpractices.dev reads. It is made from the
tables, never edited, and the same test fails while it differs:

```bash
AF_UPDATE_BADGE=1 cargo test -p xtask --test openssf_best_practices
```

A silver criterion still Before 1.0 or Open is left out of it, so the site
shows it as not answered. A criterion at both levels has one answer there, with
passing's text.

## Unmet

None. `crypto_keylength`, the last, is Met since the web link's pairing
code, HMAC-SHA-256's key, became 130 bits (#920; it had 80, below NIST's
112 for a symmetric key through 2030).

## The maintainer's answers

Four criteria were the maintainer's alone to answer: two about a person
rather than the repository, and two about the licence of what ships. All
four were answered by the maintainer on 10 December 2026:

- `know_secure_design` and `know_common_errors` are Met: the maintainer has
  15 years of experience in secure software design, and knows the common
  kinds of errors in this software and how each is countered. On 2 January
  2027 the maintainer also completed
  [Developing Secure Software (LFD121)](https://openssf.org/training/courses/),
  the course of the Linux Foundation and OpenSSF, which ends with an exam.
  The certificate is valid for two years; its page needs a sign-in, so it is
  not linked. The rows in the tables below give the text.
- `floss_license` and `floss_license_osi` are Met: "the software produced
  by the project" is Assurance Forge's own code, under MIT.
- No vulnerability report has come by email in the last six months
  (`vulnerability_report_response` stays N/A).

### Questions for the maintainer

1. **Silver:** who could carry on the project if you could not
   (`access_continuity`).

## By hand

1. **Private vulnerability reporting** was turned on on 10 December 2026
   (#1029): keep it on.
2. **CodeQL alert 36** was dismissed as used in tests on 10 December 2026.
   It is the test's pairing code in `crates/af-mcp/tests/web.rs`, as alerts
   16 to 27 were ([owasp.md](owasp.md#what-is-checked-and-where)).
3. **The entry** was created on 2 January 2027: project 19163.
4. **Fill it in**: done for passing on 2 January 2027. For
   [silver](https://www.bestpractices.dev/en/projects/19163/silver/edit),
   signed in, "Save (and continue)", the button with the robot, reads
   `.bestpractices.json` from `main` and proposes its answers. Read each before
   saving. It replaces no answer already there: one that changes here is
   changed by hand in the form, for
   [passing](https://www.bestpractices.dev/en/projects/19163/passing/edit) too.
5. **The README badge** was added on 2 January 2027, and Scorecard's beside
   it the same day.
6. **The Scorecard alert** for the badge (8) closed on 2 January 2027.
7. **Keep it true.** Read the answers again before each release. Four
   depend on the date: `report_responses`, `enhancement_responses`,
   `vulnerability_report_response` and `vulnerabilities_fixed_60_days`. An
   advisory published or a report from outside changes the last two.

## Basics

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `description_good` | MUST | Met | The README opens with what Assurance Forge is and does: a tool for building, reviewing and navigating safety cases in GSN, stored as SACM 2.3 XMI: https://github.com/lasrod/assurance-forge/blob/main/README.md |
| `interact` | MUST | Met | The README says how to obtain it (a release to download, or building from source) and where to go to contribute, report a bug or a vulnerability, and ask a question: https://github.com/lasrod/assurance-forge/blob/main/README.md#contributing |
| `contribution` | MUST | Met | CONTRIBUTING.md: anyone reports a problem or an idea in words, and code is not taken from outside the project; changes come as pull requests against main, from contributors the maintainer has accepted, each with one purpose, saying what changed and how it was checked: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#pull-requests |
| `contribution_requirements` | SHOULD | Met | CONTRIBUTING.md names the checks a change must pass (rustfmt, clippy, the tests), the code style, and when tests are required: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#before-opening-a-pull-request |
| `floss_license` | MUST | Met | Assurance Forge's own code (the core, the shells and the interface's code) is under the MIT licence. DATUM, the design system the application also includes, is under the Apache License 2.0, as the README says: https://github.com/lasrod/assurance-forge/blob/main/README.md#licence |
| `floss_license_osi` | SUGGESTED | Met | MIT, which the OSI approves: https://github.com/lasrod/assurance-forge/blob/main/LICENSE.md |
| `license_location` | MUST | Met | LICENSE.md at the root of the repository: https://github.com/lasrod/assurance-forge/blob/main/LICENSE.md |
| `documentation_basics` | MUST | Met | The README, the architecture, and the documentation site with the plans, the security pages and the reference: https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md and https://lasrod.github.io/assurance-forge/ |
| `documentation_interface` | MUST | Met | The MCP server's tools, made from the code and checked current by CI: https://github.com/lasrod/assurance-forge/blob/main/docs/reference/mcp.md; the file format is SACM 2.3 XMI, with the GSN mapping recorded: https://github.com/lasrod/assurance-forge/blob/main/docs/standards/sacm-gsn-mapping.md |
| `sites_https` | MUST | Met | The repository and the releases are on GitHub, the documentation is on GitHub Pages with HTTPS enforced (https://lasrod.github.io/assurance-forge/), and the website and the web application are served over HTTPS, to which HTTP redirects: https://www.assurance-forge.com and https://app.assurance-forge.com |
| `discussion` | MUST | Met | GitHub issues, pull requests and Discussions: https://github.com/lasrod/assurance-forge/issues |
| `english` | SHOULD | Met | The documentation is in English, and reports are handled in English: https://github.com/lasrod/assurance-forge/blob/main/README.md |
| `maintained` | MUST | Met | Developed every day: over 2,900 commits, merges not counted, from 10 November 2026 to 2 January 2027, and nine releases from 11 December 2026 to 2 January 2027: https://github.com/lasrod/assurance-forge/commits/main |

## Change Control

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `repo_public` | MUST | Met | A public Git repository: https://github.com/lasrod/assurance-forge |
| `repo_track` | MUST | Met | Git records each change, its author and its date: https://github.com/lasrod/assurance-forge/commits/main |
| `repo_interim` | MUST | Met | Each change is merged to main through a pull request as it is made, between releases: https://github.com/lasrod/assurance-forge/commits/main |
| `repo_distributed` | SUGGESTED | Met | Git: https://github.com/lasrod/assurance-forge |
| `version_unique` | MUST | Met | Each release has its own version and tag: https://github.com/lasrod/assurance-forge/releases |
| `version_semver` | SUGGESTED | Met | Semantic Versioning, with pre-release labels where a release is one (0.4.0-alpha.2): https://github.com/lasrod/assurance-forge/blob/main/CHANGELOG.md |
| `version_tags` | SUGGESTED | Met | Each release is a git tag of its version: https://github.com/lasrod/assurance-forge/tags |
| `release_notes` | MUST | Met | CHANGELOG.md, in the Keep a Changelog form, has a section for each release, written for users: what changed, what the upgrade does to existing files, and each vulnerability fixed with its advisory. The section is the GitHub release's notes, and a test holds that the version to be released has its section, dated: https://github.com/lasrod/assurance-forge/blob/main/CHANGELOG.md |
| `release_notes_vulns` | MUST | Met | Each release that fixed a vulnerability names it in its section of CHANGELOG.md by its GitHub advisory: 0.8.0 (GHSA-6pgw-4gq8-798m, GHSA-cg74-rv8p-pwgj, GHSA-xfcc-2xjx-6hc9), 0.9.0 (GHSA-8pc4-5vmj-c8c6) and 0.10.0 (GHSA-32q3-jhfh-cvgx). None has a CVE: https://github.com/lasrod/assurance-forge/blob/main/CHANGELOG.md |

## Reporting

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `report_process` | MUST | Met | GitHub issues, with a form for bug reports: https://github.com/lasrod/assurance-forge/blob/main/.github/ISSUE_TEMPLATE/bug_report.yml |
| `report_tracker` | SHOULD | Met | GitHub issues: https://github.com/lasrod/assurance-forge/issues |
| `report_responses` | MUST | Met | Each bug report from outside the project in the last twelve months has been answered: one within four days, the other fixed by a pull request: https://github.com/lasrod/assurance-forge/issues?q=is%3Aissue |
| `enhancement_responses` | SHOULD | Met | No enhancement request has come from outside the project in the last twelve months. The project's own are planned in milestones and answered by pull requests: https://github.com/lasrod/assurance-forge/issues?q=is%3Aissue |
| `report_archive` | MUST | Met | GitHub issues, open and closed, are public and searchable: https://github.com/lasrod/assurance-forge/issues?q=is%3Aissue |
| `vulnerability_report_process` | MUST | Met | SECURITY.md says how to report a vulnerability and what to expect: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#reporting-a-vulnerability |
| `vulnerability_report_private` | MUST | Met | Private reports go through GitHub's private vulnerability reporting form, which SECURITY.md names first, or by email to the maintainer; neither is public: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#reporting-a-vulnerability |
| `vulnerability_report_response` | MUST | N/A | No vulnerability report has come from outside the project in the last six months: the five advisories published were each found by the project itself. SECURITY.md promises an acknowledgement within 7 days: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#what-to-expect |

## Quality

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `build` | MUST | Met | Cargo builds the core and the desktop application, and pnpm the interface; the README gives the commands: https://github.com/lasrod/assurance-forge/blob/main/README.md#building-and-starting-it |
| `build_common_tools` | SUGGESTED | Met | Cargo, the standard Rust build tool, and pnpm for the interface: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `build_floss_tools` | SHOULD | Met | Rust, Cargo, Node.js, pnpm, wasm-pack, Vite and the Tauri CLI are FLOSS: https://github.com/lasrod/assurance-forge/blob/main/rust-toolchain.toml |
| `test` | MUST | Met | The tests are in the repository under the MIT licence; `cargo test --workspace` runs them, and `pnpm --dir ui check` and `pnpm --dir ui e2e` the interface's: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#before-opening-a-pull-request |
| `test_invocation` | SHOULD | Met | `cargo test`, the standard for Rust, and pnpm scripts for the interface: https://github.com/lasrod/assurance-forge/blob/main/ui/package.json |
| `test_most` | SUGGESTED | Met | The Rust tests covered 90.3% of the workspace's lines when first measured, on 8 December 2026; the interface has unit tests and browser tests in three browsers: https://github.com/lasrod/assurance-forge/blob/main/docs/testing/coverage.md |
| `test_continuous_integration` | SUGGESTED | Met | GitHub Actions runs the tests on every pull request before it is merged, and on main after its merges, on Linux, Windows and macOS: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `test_policy` | MUST | Met | A capability is described as supported only when a test shows it, and changes to reading, writing, mapping or editing need tests: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#principles |
| `tests_are_added` | MUST | Met | Each capability cites the tests that show it, and CI fails when a cited test does not exist: https://github.com/lasrod/assurance-forge/blob/main/docs/capabilities.toml |
| `tests_documented_added` | SUGGESTED | Met | The pull request template asks that new or changed behaviour has a test: https://github.com/lasrod/assurance-forge/blob/main/.github/pull_request_template.md |
| `warnings` | MUST | Met | Clippy and rustc's lints, `unsafe_code = "forbid"`, TypeScript in strict mode and ESLint: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `warnings_fixed` | MUST | Met | CI runs clippy with warnings as errors, and the TypeScript and ESLint checks, as required checks on main: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `warnings_strict` | SUGGESTED | Met | Every warning fails CI: clippy's lints with `-D warnings`, TypeScript strict with unused names refused, and ESLint, with rules that forbid unsafe sinks, run with `--max-warnings 0` in the interface's `check`: https://github.com/lasrod/assurance-forge/blob/main/ui/package.json |

## Security

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `know_secure_design` | MUST | Met | The maintainer, who develops the software, has 15 years of experience in secure software design, and completed the Linux Foundation and OpenSSF course Developing Secure Software (LFD121) on 2 January 2027. Assurance Forge is designed against a written threat model, with its trust boundaries and the secure design principles it applies (least privilege for agents, fail-safe defaults, complete mediation of each agent's access, no `unsafe` code): https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md |
| `know_common_errors` | MUST | Met | The maintainer knows the common kinds of errors that lead to vulnerabilities in this kind of software and how to counter each, and completed the Linux Foundation and OpenSSF course Developing Secure Software (LFD121) on 2 January 2027. Those errors are mapped requirement by requirement to OWASP ASVS 5.0 Level 2 and the OWASP Top 10 for LLM Applications: https://github.com/lasrod/assurance-forge/blob/main/docs/security/asvs-5-l2.md |
| `crypto_published` | MUST | Met | Only published algorithms: HMAC-SHA-256 and SHA-256, and the system's random generator: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_call` | SHOULD | Met | No cryptography of the project's own: RustCrypto's `hmac`, `sha2` and `subtle`, `getrandom`, and the browser's WebCrypto: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_floss` | MUST | Met | RustCrypto and getrandom are FLOSS, and WebCrypto is in the FLOSS browsers: https://github.com/lasrod/assurance-forge/blob/main/Cargo.lock |
| `crypto_keylength` | MUST | Met | The desktop link's token and the nonces have 256 bits, and the web link's pairing code, which keys HMAC-SHA-256, has 130 bits (26 symbols of 5 bits from the browser's generator), above the 112 bits NIST's minimum sets for a symmetric key through 2030: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_working` | MUST | Met | No broken algorithm. SHA-1 appears only inside the WebSocket handshake, which the protocol requires and which protects nothing; the threat model records it: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_weaknesses` | SHOULD | Met | No security mechanism depends on SHA-1 or another weak algorithm or mode; SHA-1 is only in the WebSocket handshake: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_pfs` | SHOULD | N/A | Assurance Forge has no key agreement protocol: the web link proves a shared code and derives no session key, and TLS is the web host's: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_password_storage` | MUST | N/A | Assurance Forge has no user accounts and stores no passwords: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md |
| `crypto_random` | MUST | Met | The token and the nonces come from the operating system's generator (getrandom), and the pairing code from the browser's `crypto.getRandomValues`: https://github.com/lasrod/assurance-forge/blob/main/ui/src/core/webAgents.ts |
| `delivery_mitm` | MUST | Met | The source and the releases are delivered by GitHub over HTTPS, the documentation by GitHub Pages with HTTPS enforced, and the web application over HTTPS with HSTS: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#b11-the-build-and-release-path |
| `delivery_unsigned` | MUST | Met | No hash is fetched over HTTP. A release's SHA256SUMS is served beside its files by GitHub over HTTPS and has GitHub's signed attestation, which the guide shows how to check: https://github.com/lasrod/assurance-forge/blob/main/docs/security/guide.md#checking-a-package-before-you-open-it |
| `vulnerabilities_fixed_60_days` | MUST | Met | No unpatched vulnerability in Assurance Forge is publicly known. The five of medium severity published so far were each published once a release had fixed them: https://github.com/lasrod/assurance-forge/security/advisories . Its dependencies are checked against RustSec and osv.dev on every change and weekly, and each exception names its reach, its issue and the date it lapses: https://github.com/lasrod/assurance-forge/blob/main/osv-scanner.toml |
| `vulnerabilities_critical_fixed` | SHOULD | Met | No critical vulnerability has been found or reported: the five published are of medium severity. SECURITY.md sets a critical one's fix within 14 days: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#remediation-time-frames |
| `no_leaked_credentials` | MUST | Met | No credential is in the repository: gitleaks reads the whole history on every change, and GitHub secret scanning with push protection is on: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |

## Analysis

| Criterion | Level | Answer | Justification to paste |
|---|---|---|---|
| `static_analysis` | MUST | Met | CodeQL on the Rust and TypeScript sources runs on every pull request before it is merged, clippy on each that touches what the Rust crates are built from, and both on main, as required checks: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |
| `static_analysis_common_vulnerabilities` | SUGGESTED | Met | CodeQL runs its `security-extended` queries: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |
| `static_analysis_fixed` | MUST | Met | Every code scanning alert is triaged, with an issue or a reason: none open is an exploitable vulnerability. CodeQL's two open ones, of medium severity, are in a build check that writes a package with a locked hash to a temporary folder and runs nothing in it: https://github.com/lasrod/assurance-forge/blob/main/docs/security/owasp.md |
| `static_analysis_often` | SUGGESTED | Met | On every pull request before it is merged, every push to main, and weekly: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |
| `dynamic_analysis` | SUGGESTED | Met | Five cargo-fuzz targets fuzz the readers of untrusted input under AddressSanitizer each week, and every change runs them over their seeds: https://github.com/lasrod/assurance-forge/tree/main/fuzz/fuzz_targets |
| `dynamic_analysis_unsafe` | SUGGESTED | N/A | Assurance Forge is written in Rust and TypeScript, and `unsafe` code is forbidden in the whole workspace: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `dynamic_analysis_enable_assertions` | SUGGESTED | Met | The tests run in Cargo's development profile, with debug assertions and overflow checks on: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `dynamic_analysis_fixed` | MUST | Met | An input that fails a fuzz target is kept as the run's artifact, to become a test in its crate; the weekly run of 28 December 2026 found none: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |

## Silver

The status of each silver criterion for 1.0. **Met**: met now. **N/A**:
not applicable, with why. **Before 1.0**: can be met by 1.0, with what it
takes. **Open**: left open, with why.

Two MUSTs stay open, so silver is not within reach for 1.0:
`access_continuity` needs a second person who can carry on the project,
and `build_repeatable` needs the desktop packages' two builds to be the same.

| Criterion | Level | For 1.0 | What it takes, or why |
|---|---|---|---|
| `achieve_passing` | MUST | Met | Passing since 2 January 2027: https://www.bestpractices.dev/en/projects/19163/passing |
| `contribution_requirements` | MUST | Met | CONTRIBUTING.md names the checks, the code style and when tests are needed: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#code-style |
| `dco` | SHOULD | Met | The Developer Certificate of Origin, adopted by the maintainer on 15 December 2026: a commit signed off with `git commit -s` certifies it, every commit is asked to carry one, and the maintainer's do. Not yet required: CI will check the sign-off once contributions come from others (CONTRIBUTING.md, "Signing off"): https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#signing-off |
| `governance` | MUST | Met | GOVERNANCE.md: the maintainer decides; each decision is written down in the repository, in its plan, rules or security page and the issue that asked for it, with the date the maintainer made it; a disagreement is discussed in its issue or pull request and, if not settled there, the maintainer decides and says why: https://github.com/lasrod/assurance-forge/blob/main/GOVERNANCE.md#decisions |
| `code_of_conduct` | MUST | Met | The Contributor Covenant at the root: https://github.com/lasrod/assurance-forge/blob/main/CODE_OF_CONDUCT.md |
| `roles_responsibilities` | MUST | Met | GOVERNANCE.md names the roles, what each does and who holds it: one maintainer (`lasrod`, the repository's owner), contributors, security reporters, and the agents the maintainer runs, whose commits carry the maintainer's sign-off: https://github.com/lasrod/assurance-forge/blob/main/GOVERNANCE.md#roles |
| `access_continuity` | MUST | Open | One person holds the repository, its settings and its releases. It needs a second person who can create and close issues, merge and release within a week. GitHub's successor setting for a personal account is one part of it. The maintainer's decision |
| `bus_factor` | SHOULD | Open | One maintainer. It needs a second person who knows the code |
| `documentation_roadmap` | MUST | Before 1.0 | A roadmap page for the next year: what is intended and what is not. The plans in `docs/roadmap/` are per milestone: https://github.com/lasrod/assurance-forge/blob/main/docs/roadmap/rust-rebuild-phase-0.md |
| `documentation_architecture` | MUST | Met | ARCHITECTURE.md gives the shape of the code, its parts and the rules between them, with a page for each part: https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md |
| `documentation_security` | MUST | Met | The security policy, the threat model with its trust boundaries, and the OWASP assessments: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md |
| `documentation_quick_start` | MUST | Met | The quick start, from download and checking the package to a first case and an agent's review, linked from the README's Download row: https://github.com/lasrod/assurance-forge/blob/main/docs/user-guide/quick-start.md |
| `documentation_current` | MUST | Met | Pages are updated in the change that alters what they describe, and CI checks the generated ones (the capabilities, the MCP reference, the website's files) and the links of this page. SUPPORT.md links no page of the C++ application (#1030, closed); read again on 15 December 2026, the site's home page said saving was still to come, the pull request template asked for a line in CHANGELOG.md, not a fragment, and ARCHITECTURE.md called the web application not yet live: all three corrected (#1019): https://github.com/lasrod/assurance-forge/blob/main/docs/index.md |
| `documentation_achievements` | MUST | Met | The README shows this badge, added within 48 hours of it being granted on 2 January 2027: https://github.com/lasrod/assurance-forge/blob/main/README.md |
| `accessibility_best_practices` | SHOULD | Met | The interface is assessed against WCAG 2.2 Level AA, criterion by criterion: 42 supported, 1 in part with its issue, 12 not applicable, as a self-assessment with what was not checked said. The browser tests drive the interface by role and keyboard: https://github.com/lasrod/assurance-forge/blob/main/docs/accessibility/wcag-2-2-aa.md |
| `internationalization` | SHOULD | Met | The core returns codes, and the interface makes the words from them in one place, ready for translation: https://github.com/lasrod/assurance-forge/tree/main/ui/src/i18n |
| `sites_password_security` | MUST | N/A | The project's sites have no accounts of their own and store no passwords; the repository's is GitHub's: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md |
| `maintenance_or_update` | MUST | Met | Only the latest release is supported (SECURITY.md), and the upgrade is the path: each release's section of CHANGELOG.md says under Upgrading what it does to the files of the one before, and what is not carried over: https://github.com/lasrod/assurance-forge/blob/main/CHANGELOG.md |
| `report_tracker` | MUST | Met | GitHub issues: https://github.com/lasrod/assurance-forge/issues |
| `vulnerability_report_credit` | MUST | N/A | No vulnerability reported from outside has been resolved in the last 12 months: the five published were found by the project itself. SECURITY.md promises credit in the advisory and the release notes: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#what-to-expect |
| `vulnerability_response_process` | MUST | Met | SECURITY.md: the response times and the remediation time frames by severity: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#what-to-expect |
| `coding_standards` | MUST | Met | CONTRIBUTING.md names Rust's style (rustfmt and clippy, every warning an error) and the interface's: TypeScript under `strict` and ESLint's configuration in `ui/`, which `pnpm --dir ui check` runs: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#code-style |
| `coding_standards_enforced` | MUST | Met | rustfmt's check, clippy and ESLint are required checks in CI: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `build_standard_variables` | MUST | Met | Cargo honours `RUSTFLAGS`, C code a dependency builds through the `cc` crate honours `CC` and `CFLAGS`, and the workspace sets no flags of its own: https://github.com/lasrod/assurance-forge/blob/main/.cargo/config.toml |
| `build_preserve_debug` | SHOULD | Met | Cargo keeps debug information when it is asked for (`CARGO_PROFILE_DEV_DEBUG=true`, `CARGO_PROFILE_RELEASE_DEBUG=true`). By default the development profile keeps line tables only, to save disk, as its comment says: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `build_non_recursive` | MUST | Met | One Cargo workspace with one dependency graph: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |
| `build_repeatable` | MUST | Open | Two builds of af-mcp on Linux and of the web application are the same bit for bit, compared each week by the **Reproducible build** workflow (docs/engineering/reproducing.md). The desktop packages are not compared, and their time stamps would need fixing first |
| `installation_common` | MUST | Met | Each release publishes an NSIS installer for Windows, a `.dmg` for macOS and a `.deb` for Linux, each installed and removed as its system does it (the uninstaller in Installed apps, the Trash, `apt purge`); CI installs and removes the Windows and Linux ones. The guide says how, and how to remove what the application keeps: https://github.com/lasrod/assurance-forge/blob/main/docs/security/guide.md#installing |
| `installation_standard_variables` | MUST | Met | Each package installs where its system's installer is told to: the NSIS installer's folder, chosen in its window or with `/D=`; dpkg's standard paths and its own options (`--instdir`, `--root`); a macOS application wherever it is dragged. Nothing is built at installation: https://github.com/lasrod/assurance-forge/blob/main/docs/security/guide.md#installing |
| `installation_development_quick` | MUST | Met | A clone with its submodule, then `cargo xtask doctor` for what is missing and `cargo xtask check`, and `pnpm --dir ui install` for the interface: https://github.com/lasrod/assurance-forge/blob/main/README.md#building-and-starting-it |
| `external_dependencies` | MUST | Met | `Cargo.toml` and `Cargo.lock`, `ui/package.json` and `ui/pnpm-lock.yaml`: https://github.com/lasrod/assurance-forge/blob/main/Cargo.lock |
| `dependency_monitoring` | MUST | Met | cargo-deny and osv-scanner on every change and weekly, and Dependabot for the crates, the npm packages, the submodules and the actions: https://github.com/lasrod/assurance-forge/blob/main/.github/dependabot.yml |
| `updateable_reused_components` | MUST | Met | Every dependency comes through Cargo or pnpm; nothing is vendored: https://github.com/lasrod/assurance-forge/blob/main/deny.toml |
| `interfaces_current` | SHOULD | Met | A deprecated API is a warning, and warnings fail CI: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `automated_integration_testing` | MUST | Met | CI runs the tests on every pull request before it is merged, and on main after its merges, and reports each result: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/ci.yml |
| `regression_tests_added50` | MUST | Before 1.0 | Fixes come with tests (CONTRIBUTING.md), but nobody has counted them. The bugs fixed in the last six months are to be counted against their tests |
| `test_statement_coverage80` | MUST | Before 1.0 | Rust 90.3% and the interface's unit tests 36.6% of lines: 79.3% together. The browser tests are not measured; measuring them, or more unit tests, would pass 80%: https://github.com/lasrod/assurance-forge/blob/main/docs/testing/coverage.md |
| `test_policy_mandated` | MUST | Met | CONTRIBUTING.md requires tests for reading, writing, mapping and editing, for every new capability, and a regression test for every bug fix: https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#before-opening-a-pull-request |
| `tests_documented_added` | MUST | Met | The pull request template asks for a test of new behaviour: https://github.com/lasrod/assurance-forge/blob/main/.github/pull_request_template.md |
| `warnings_strict` | MUST | Met | Every warning fails CI, in Rust and TypeScript: clippy with `-D warnings`, and the interface's `check`, ESLint with `--max-warnings 0`: https://github.com/lasrod/assurance-forge/blob/main/ui/package.json |
| `implement_secure_design` | MUST | Met | Least privilege for agents, deny by default, every access checked: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md |
| `crypto_weaknesses` | MUST | Met | As at passing: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#cryptography-v1112 |
| `crypto_algorithm_agility` | SHOULD | Open | One algorithm for each use, fixed in code: it changes only with a release, af-mcp and the interface together for the pairing, which has no version, so a mismatch is refused both ways. The policy: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#key-management-v1111-v1122 (#920, V11.2.2). Left open: no second algorithm is offered to switch to |
| `crypto_credential_agility` | MUST | Met | The token is in its own instance record and the pairing code in the tab's storage; both are made anew each time, without rebuilding: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#data-v1411-v1412 |
| `crypto_used_network` | SHOULD | Open | The web link is `ws://` on 127.0.0.1: no certificate a browser trusts can be had for the loopback address (GP13; #920) |
| `crypto_tls12` | SHOULD | N/A | The software does not implement TLS; the web host does: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#communication-v1311 |
| `crypto_certificate_verification` | MUST | N/A | No code of the project's makes a TLS connection: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#communication-v1311 |
| `crypto_verification_private` | MUST | N/A | No code of the project's makes a TLS connection: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#communication-v1311 |
| `signed_releases` | MUST | Met | Every file of a release has GitHub's artifact attestation, signed through Sigstore with the release workflow's identity (SR12); decided by the maintainer on 15 December 2026 to be the release's signature. Users check it with `gh attestation verify`, as the guide shows. Code signing of the installers stays after 1.0 (#793): https://github.com/lasrod/assurance-forge/blob/main/docs/security/guide.md#2-the-attestation |
| `version_tags_signed` | SUGGESTED | Before 1.0 | The tags so far are not signed. The 1.0 tag can be signed with `git tag -s` |
| `input_validation` | MUST | Met | Each input's rules and what refuses it: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#inputs-and-their-validation-rules-v211-to-v213 |
| `hardening` | SHOULD | Met | The desktop's CSP (`default-src 'self'`, `form-action`, `frame-ancestors`, `base-uri` and `object-src` at `'none'`), devtools off and a release that cannot load the development server, each checked in CI, the CSP also in the running release build (SR6's desktop part, 14 December 2026; GP7, closed); the web application's CSP, HSTS, `nosniff`, COOP, COEP and CORP in `deploy/web/_headers`, checked in CI, in the browser tests and after each deploy, and sent by `daily.assurance-forge.com` (GP8, closed); `unsafe` forbidden: https://github.com/lasrod/assurance-forge/blob/main/docs/security/threat-model.md#b2-the-page-and-the-core |
| `assurance_case` | MUST | Met | A security assurance case in GSN, built with Assurance Forge, over the threat model's trust boundaries and the OWASP assessments: https://github.com/lasrod/assurance-forge/blob/main/docs/assurance/security-1-0.sacm |
| `static_analysis_common_vulnerabilities` | MUST | Met | CodeQL's `security-extended` queries: https://github.com/lasrod/assurance-forge/blob/main/.github/workflows/security.yml |
| `dynamic_analysis_unsafe` | MUST | N/A | No code of the project's is in a memory-unsafe language; `unsafe` is forbidden: https://github.com/lasrod/assurance-forge/blob/main/Cargo.toml |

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
