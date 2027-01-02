# Security for 1.0 (plan)

**Authority: plan, decided.** This page says what security work Assurance
Forge does before release 1.0, planned for 9 February 2027, in what order, and
how each step is checked. The user decided its scope on 5 December 2026: "a
plan page that extends owasp.md and takes only #712's Priority 1 list for
1.0; Priority 2 comes after 1.0. #712 becomes that plan's tracking issue."
The same day the user decided SD21 and SD22, accepted every remaining
proposal as a set (SD3's additions and SD4 to SD17), and decided SD18 and
SD19 on a condition: DATUM is to become public under a licence tied to
Assurance Forge. It did the same day ([lasrod/datum-ui#38](https://github.com/lasrod/datum-ui/issues/38)),
so SD18 and SD19 take their "once DATUM is public" answers. The user also decided SD20: the web application is in 1.0's
scope, hosted well before the release
([decided by the user](#decided-by-the-user)). Every decision is now made:
each below is marked **settled** (by a standard, an earlier decision or the
code) or **decided** (by the user, on the date given). SR1, SR2, SR7 and SR8
are built. SR3's page is written, was read by a fresh reviewer, and its proposed
decisions are confirmed (TM1 and TM2 on 15 December 2026, TM3 on 14
December).

Tracked in issue #712. Written on 5 December 2026 against `main` at
`2bdab3d8`. It builds on [OWASP: the plan and the self-assessment](../security/owasp.md)
(issue #694), which stays the standing assessment: each step here ends by
bringing that page up to date, and what is decided is folded into it and
into [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
when the steps are done.

**Why a page of its own.** `owasp.md` says where Assurance Forge stands, by
standard and chapter, and a customer reads it after 1.0 as before. This page
is work with an end: decisions, an order and the checks of each step, as the
other plans in this folder are. Written into `owasp.md`, the plan would
outlive its use there and mix what is true with what is intended, which
#712's own Definition of Done asks the documentation to keep apart. This
page extends `owasp.md` in scope; `owasp.md` points here.

## The need

Issue #712 asks for documented, verifiable evidence that Assurance Forge is
secure by design and can be evaluated by enterprise IT, security and
engineering organizations. Its Priority 1 list (section 11) is the release
acceptance for 1.0:

1. Security architecture and threat model documented.
2. Applicable OWASP/NIST security requirements identified and assessed.
3. Security-critical MCP and AI permissions verified.
4. Human approval boundaries verified through automated tests.
5. Data preservation and recovery behaviour verified.
6. Relevant static analysis, dependency scanning and memory-safety testing completed.
7. AI risks and known limitations documented.
8. Version-specific SBOM generated.
9. Security assurance case created with traceable evidence.
10. Critical and high-severity unresolved security issues fixed or explicitly evaluated through documented release-risk acceptance.
11. Security verification report and release security statement published.
12. Installation, configuration and security guidance available.

Most of what these need exists already and is listed, with its tests, in
`owasp.md`: the pure core, `unsafe_code = "forbid"`, the grants (DL5 to
DL7), the allowed folders (MF3), case text kept to its fields (MF10), and
the Security workflow. This plan names what is missing for each item and
the order in which to add it.

### What #712 says, checked against the repository

Checked on 5 December 2026. The proposed body of #712 corrects the first
two rows and makes the others precise.

| #712 says | What is true |
|---|---|
| "Desktop application and native C++ components"; sanitizers; "fuzz testing of relevant C++ parsers" | `main` is Rust, and the C++ application is on the `cpp` branch only: nothing of it ships in 1.0. Memory safety on `main` has three parts, assessed apart. **First-party code**: `unsafe_code = "forbid"` in every crate of the workspace (`Cargo.toml`, workspace lints), held by the compiler. **Dependencies**: the lint does not reach them, and several use `unsafe` (libSACM's XML reader, the shaper, Tauri); they are checked by cargo-deny and osv-scanner, and their code runs under AddressSanitizer when the readers of untrusted input are fuzzed ([SD12](#decisions)), so sanitizers are not a C++ concern only. **The native boundary**: Tauri reaches native code through FFI, the system WebView (WebView2 on Windows, WebKitGTK through GTK 3 and `glib` on Linux, as #690 shows); it is a trust boundary of the threat model (SR3), covered by the dependency checks and the platform's updates, not by the lint |
| "AI provider connections", "API keys, tokens and credential management", "protect credentials using operating-system security mechanisms"; #562 says "later a provider key may be" kept in IndexedDB | The application calls no provider and stores no key ([RA1](review-and-agents.md)). The one secret is af-link's 256-bit token, in the instance record in a folder of the user's own. Threats 2 and 6 of #712's list are read for that: what the user's agent sends to its model is the user's agent's (RA11), and the credential is the token |
| The security gates are "required on `main`" | True for the Security workflow's gates. The repository ruleset `main-protection` (active, no bypass actors; read with `gh api repos/lasrod/assurance-forge/rulesets`) requires a pull request with its review threads resolved and 13 checks (14 since 25 December 2026, with Outside contribution accepted): Changed areas; Rust (fmt, clippy, test, wasm); Desktop (Windows build and smoke test); Docs (strict build); Capabilities (cited tests, JSON current); Interface (every shard of the browser tests, added on 8 December 2026 with #895); cargo-deny; osv-scanner; gitleaks; CodeQL for JavaScript/TypeScript and for Rust; Desktop configuration; SBOM. Not required: OpenSSF Scorecard, which runs only on `main` and reports, and the Rust tests on Linux and macOS (`rust-platforms`), which ran on `main` only until 23 December 2026. No approving review is required (0), and a branch need not be up to date before merging. The branch protection API answers "Branch not protected": the ruleset is what applies. #694's item "make the Security workflow's gates required checks on `main`" is therefore done |
| "Dependabot updates Cargo, submodules and actions" | So it does (`.github/dependabot.yml`), and the interface's npm packages since #1932. Dependabot alerts, off when this was written, are on (read on 2 January 2027). osv-scanner covers every lockfile |
| The real-agent and ZAP steps of the nightly run "are built but have not run yet" | They first ran on 11 December 2026, by hand, on `release/0.4.0-alpha.1` (`d03c1e94`): the agent's review passed and ZAP's baseline warned, with no failure; the night failed on ten browser tests, all passing on `main` (#1183). The first night on its own, on `main`, was 15 December 2026: the agent passed and ZAP warned (2 informational) ([SR1](#steps)) |

## The 1.0 list

Each of #712's Priority 1 items, made concrete for the Rust workspace and
the two shells. "ASVS" is OWASP ASVS 5.0.0, Level 2, read from its
`v5.0.0` tag; a requirement named is one at Level 1 or 2. #694's open items
are folded in where they belong and not repeated elsewhere.

| # | What it means here | ASVS L2, owasp.md | #694 items folded in | Step |
|---|---|---|---|---|
| 1 | **The security architecture and the threat model**, one page: the components (the interface, the pure core down to `af-api`, `af-desktop`, `af-wasm` in the browser, `af-mcp`, `af-link`, `af-files`), the data flows and trust boundaries (a case file into libSACM, the page and the core over Tauri IPC or WebAssembly, the agent and af-mcp over stdio, af-mcp and the desktop over af-link, the file system, browser storage, the native boundary of Tauri's WebView and its dependencies' `unsafe` code, release artifacts), and #712's ten threats, each restated for the code as it is, with its mitigation by decision id and test, its residual risk and its owner. With it the inventories ASVS asks to be documented | V15.1.3 (resource-demanding functions), V13.1.1 (communication needs), V2.1.1 to V2.1.3 (validation rules), V8.1.1, V8.1.2 (authorization rules), V11.1.2 (cryptographic inventory), V14.1.1, V14.1.2 (data inventory and protection levels), V16.1.1 (log inventory); owasp.md V2, V14, V15 gaps, SAMM Threat assessment | "An application-wide threat model"; "a data inventory … and an explicit ACL on the Windows instance record" (the ACL is code, in SR5) | SR3 |
| 2 | **The requirements identified and assessed**: ASVS 5.0 L2 requirement by requirement, each met, partly, not yet or not applicable with why and the evidence; the LLM Top 10 table kept; NIST SSDF (SP 800-218) by practice; the OWASP MCP Top 10 by risk; the OWASP Top 10 for Agentic Applications, NIST AI RMF and NIST AI 600-1 as applicability statements | All chapters | "Assess ASVS 5.0 L2 requirement by requirement, not only by chapter" | SR10 |
| 3 | **MCP and AI permissions verified**: #693 merged; the grant tests, MF3 and MF10's tests indexed against each permission; the nightly real-agent run passing; DL7's unauthenticated client name decided; the link hardened; security events recorded where the user can audit them | V8.2.1, V8.2.2, V8.3.1, V4 (af-link), V16.3.1, V16.3.2, V16.2.1, V16.2.2, V16.4.1; LLM01, LLM02, LLM06, LLM10 | #693; greeting timeout and connection cap; `subtle`; DL7; "a real-agent MCP run in the local nightly run"; "security events kept where the user can audit them" | SR1, SR2, SR5, SR11 |
| 4 | **Human approval boundaries tested**: for each boundary (no MCP tool accepts or applies; a proposal is previewed on the diagram when chosen, as intended (RT9), but changes the case only when the user accepts it in the Review tab; af-mcp on a file never writes the case; a preview files nothing), the test that holds it, and a test added where none does | V8.2.1, V8.3.1, V2.3.1; LLM06 | | SR11 |
| 5 | **Data preservation and recovery verified**: the tests that hold it indexed (a file written whole or not at all, never over a file changed on disk, every sample written and read back as itself, the recovery copy restored), and the gaps closed: a file read whole only up to its cap, the review report and the recovery copy capped | V5.2.1, V2.3.3, V15.2.2 | "Refuse a file larger than the core reads … before reading it whole"; "a test … that a case with a DOCTYPE or an entity is refused" | SR4, SR11 |
| 6 | **Static analysis, dependency scanning, memory safety**: CodeQL, cargo-deny, osv-scanner and gitleaks as now, required; every open finding triaged; the readers of untrusted input fuzzed under AddressSanitizer, which checks the dependencies' `unsafe` code they reach; first-party code, dependencies and the native boundary assessed apart, as [above](#what-712-says-checked-against-the-repository) | V15.1.1, V15.2.1, V1.4.1 to V1.4.3, V1.5.1, V5.2.1 | "Look at the first CodeQL and Scorecard results on `main` and file what they find"; "fuzz the readers"; #687, #688, #690 | SR1, SR6, SR7, SR8, SR9 |
| 7 | **AI risks and limitations documented**: what an agent's findings are and are not (advisory, possibly wrong or incomplete, a person judges), prompt injection's residual risk (Assurance Forge keeps an agent to its tools; it cannot stop a case's text from misleading the agent), what leaves the machine through the user's agent (RA11), and that no model is evaluated by Assurance Forge for 1.0 | LLM01 to LLM10; V14.2.3 | | SR10, SR13 |
| 8 | **A version-specific SBOM**: CycloneDX for each shipped artifact (each desktop package, af-mcp, the web build), made from the release commit and attached to the release, with SHA-256 checksums of the artifacts and a licence report for the interface's packages | V15.1.2; owasp.md evidence pack, "SBOM … not yet attached to a release" | The SBOM attached to each release, the web build's from the release after 0.7.0 (#1688) (checksums with it; attestations once the build runs in CI, SD18; signing is Priority 2) | SR12 |
| 9 | **The security assurance case**, built with Assurance Forge, its claims linked to evidence at the release commit, its unsupported claims and challenges shown | owasp.md, SAMM Architecture assessment | | SR14 |
| 10 | **Critical and high issues fixed or accepted**: the open issues and exceptions below each removed or accepted in writing, by remediation time frames the project documents | V15.1.1, V15.2.1 | #687, #688, #690 | SR7, SR8, SR15 |
| 11 | **The verification report and the release security statement**, one page per release: scope, methods, results tied to the release commit and its CI runs and nightly report, findings and residual risks; then the posture, supported configurations, limitations and unresolved findings | V15.1.1 | | SR15 |
| 12 | **Installation, configuration and security guidance**: installing and checking a package's checksum, what is stored where (from item 1's data inventory), setting af-mcp up with the fewest folders, the grants, turning agents off, what leaves the machine, removing what the application keeps | V14.3.3, V13.4.2 | | SR13 |

#694's web frontend items (a CSP and headers for the web build, the
desktop's `form-action`, `base-uri` and `frame-ancestors`, the ZAP baseline,
a release without `custom-protocol`, devtools off) belong to item 6's
"relevant static analysis" and to item 12's configuration: SR6 takes them.

## Open findings and exceptions

What must be gone, or accepted in writing, before 1.0. Read on 5 December
2026 from the issues, `deny.toml`, `osv-scanner.toml`, `.gitleaksignore` and
the repository's code scanning alerts.

| Finding | Reach | For 1.0 | Step |
|---|---|---|---|
| #693: af-mcp can write a review report outside the allowed folders through a link | af-mcp on a file; hardening of MF3, not an exploitable vulnerability under SECURITY.md | Done in #728 (SR2), with its tests beside `a_path_out_of_the_allowed_folders_is_refused` | SR2 |
| #687: `rustybuzz` (RUSTSEC-2026-0206) and `ttf-parser` (RUSTSEC-2026-0192) unmaintained | `af-layout`, every diagram; fonts the application ships, no known vulnerability | Done in #833 (SR7): moved to `harfrust`; the ignore removed from `deny.toml` and both from `osv-scanner.toml` | SR7 |
| #688: vitest 3, `@vitest/mocker`, tinypool (four GHSA advisories) | Development only: none is in `ui/dist` | vitest 4; the four ignores removed. Also Scorecard's one Vulnerabilities alert. Done in #823 (vitest 4.1.12, no tinypool); the Scorecard alert (5) closed on 7 December 2026 | SR8 |
| #690: `glib` 0.18 unsound (RUSTSEC-2024-0429), `proc-macro-error` unmaintained (RUSTSEC-2024-0370) | The Linux desktop only, through Tauri's GTK 3; upstream | Cannot be fixed here. Whether Tauri, wry or tao reach `VariantStrIter` was checked in their sources on 25 December 2026: nothing calls it. Accepted for 1.0 by the maintainer that day, and named in the release statement ([SD9](#decisions)) | SR15 |
| RUSTSEC-2026-0543: `chrono` unmaintained, ignored in `osv-scanner.toml` **without an issue** | None: in `Cargo.lock` as an optional dependency no crate enables (`cargo tree -i chrono --target all -e all` prints nothing) | An issue opened, as every other exception has, and a check that fails if `chrono` enters the build ([SD8](#decisions)). Done in SR1: #896, and the cargo-deny job's step "chrono is in no build (SD8)", which the exception's reason names | SR1 |
| CodeQL alert 9, `js/incomplete-sanitization` (high), `ui/scripts/verify.mjs` line 46, open since 3 December 2026, no issue | A development script; not in what ships | Fixed (it escapes no backslash), or dismissed with its reason. Fixed in SR1: the backslashes before a quote, and before the closing quote, are doubled | SR1 |
| Scorecard alerts: Branch-Protection, Code-Review, CII-Best-Practices, Fuzzing, Pinned-Dependencies (`pip install` in `ci.yml` and `docs-pages.yml`) | How the repository is run | Fuzzing is cleared by SR9 and Vulnerabilities by SR8; the rest are Priority 2 ("OpenSSF Scorecard improvements"), each recorded with why in SR1. Done in SR1, in `owasp.md`'s triage: Branch-Protection, Code-Review, CII-Best-Practices and the two `pip install` alerts in #897 (after 1.0); Pinned-Dependencies in `website-kit.yml` (alerts 31 to 35, since 7 December 2026) in #865 | SR1 |

**Every exception in `osv-scanner.toml` lapses, on 2027-03-31.** The three entries in
`osv-scanner.toml`'s `IgnoredVulns` carry `ignoreUntil = 2027-03-31`;
`minimatch`'s, added on 30 December 2026, was taken out on 2 January 2027 (#1910);
`deny.toml` has one since 27 December 2026, the withdrawn `field-offset`
0.3.6, until 3 January 2027 (#1859). Of the nine there were, SR8 removed four (#823) and
SR7 two, with `deny.toml`'s one entry (RUSTSEC-2026-0206, #833).
`.gitleaksignore` holds one fingerprint, a made-up fixture on the `cpp`
branch, with no date. What remains (#690's two, `chrono` unless SD8's
check replaces it, and #1859's if it is still there) is read again at the release checkpoint and named in the
release statement (SD7).

| Exception | Where | Removed by |
|---|---|---|
| RUSTSEC-2026-0206 `rustybuzz` | `deny.toml`, `osv-scanner.toml` | #687, SR7: removed in #833 |
| `field-offset` 0.3.6, withdrawn | `deny.toml` | #1859: the update to 0.3.8, from 3 January 2027 |
| GHSA-p9q2-3w37-w9wr `minimatch`, the lint tool's | `osv-scanner.toml` | #1910: the update to 11.0.25, removed on 2 January 2027 |
| RUSTSEC-2026-0192 `ttf-parser` | `osv-scanner.toml` | #687, SR7: removed in #833 |
| RUSTSEC-2026-0543 `chrono` | `osv-scanner.toml` | SD8: an issue and a check, SR1: #896 and the check; the exception stays, its reason naming them |
| GHSA-wrw7-89jp-8q8g (RUSTSEC-2024-0429) `glib` | `osv-scanner.toml` | Upstream (#690); accepted, SR15 |
| RUSTSEC-2024-0370 `proc-macro-error` | `osv-scanner.toml` | Upstream (#690); accepted, SR15 |
| GHSA-82fw-gwwq-j7x9, GHSA-qxg6-89mg-rqv8 `vitest`, `@vitest/mocker` | `osv-scanner.toml` | #688, SR8: removed in #823 |
| GHSA-5gmw-xhrv-c9v3, GHSA-85c8-ppgw-ccpr `tinypool` | `osv-scanner.toml` | #688, SR8: removed in #823 |

## Decisions

| | Question | Status | Answer | Why |
|---|---|---|---|---|
| SD1 | **One plan page, apart from `owasp.md`** | settled | This page, in the roadmap; `owasp.md` points to it and is brought up to date by each step | The user, 5 December 2026; why a page of its own is said at the top of this page |
| SD2 | **Scope** | settled | #712's Priority 1 list only. Priority 2 is listed [after 1.0](#after-10) and nothing of it is planned | The user, 5 December 2026 |
| SD3 | **What is measured** | settled; the additions decided | ASVS 5.0 Level 2, the OWASP Top 10 for LLM Applications (2025) and SAMM 2, as decided on 3 December 2026. #712's frameworks are added for 1.0 as follows: NIST SSDF by practice (it overlaps SAMM, and enterprise buyers ask for it); the OWASP MCP Top 10 by risk, in the version current when assessed, named with its date (af-mcp is an MCP server); the OWASP Top 10 for Agentic Applications, NIST AI RMF and NIST AI 600-1 as applicability statements only. *The additions: decided by the user on 5 December 2026 (accepted as a set)* | Assurance Forge contains no model and is not an agent (RA1): the AI frameworks are about the user's agent, which is outside its boundary. A statement saying so, and what Assurance Forge does at the boundary (MF, DL, LLM table), is the honest assessment; a full mapping would assess the wrong system |
| SD4 | **Where the requirement-level assessment goes** | decided | Decided by the user on 5 December 2026 (accepted as a set). A page of its own, `docs/security/asvs-5-l2.md`, one row per ASVS requirement at Level 1 or 2; `owasp.md` keeps its chapter table as the summary and links each chapter there. SSDF and the MCP Top 10 are sections of `owasp.md` | ASVS 5.0.0 has 253 requirements at Level 1 or 2: so many rows would bury `owasp.md`'s summary. #712 asks for no second document that conflicts: the summary is derived from the rows |
| SD5 | **The threat model's form** | decided | Decided by the user on 5 December 2026 (accepted as a set). `docs/security/threat-model.md`: the security architecture first (components, data flows, trust boundaries, the inventories of item 1), then threats per trust boundary by STRIDE, then #712's ten threats each as a row pointing to the boundaries' rows. Markdown tables, no modelling tool. The MF and DL decisions stay in `ARCHITECTURE.md` and are cited, not copied. It is also #712's "Security Whitepaper": one page, not two | One maintainer keeps one page current; a tool's file is another format to keep. #712 §8: "avoid creating duplicate documents" |
| SD6 | **What "critical or high" means, and who accepts** | decided | Decided by the user on 5 December 2026 (accepted as a set). The advisory's own severity (GHSA or CVSS), or CodeQL's `security-severity`; an "unmaintained" advisory with no known vulnerability is not high. The maintainer accepts in writing, in the release statement, each with its reach (as `osv-scanner.toml`'s reasons do), its issue and when it is looked at again | #712 asks for "documented release-risk acceptance"; ASVS V15.1.1 for documented time frames, which [SD22](#sd22-remediation-time-frames) sets |
| SD7 | **The exceptions' dates** | decided | Decided by the user on 5 December 2026 (accepted as a set). Kept at 2027-03-31. The release checkpoint (SR15) reads every exception again whatever its date, and each still there is named in the release statement | Since then the maintainer agreed to two that end sooner: #1859's on 27 December and #1910's on 30 December 2026. The date is after 1.0, so the release, not the lapse, is when they are looked at anew; moving the dates earlier would fail CI on a date rather than on a decision |
| SD8 | **`chrono` (RUSTSEC-2026-0543)** | decided | Decided by the user on 5 December 2026 (accepted as a set). An issue, as every other exception has, naming rmcp's optional `chrono` that af-mcp leaves out; and a step in the cargo-deny job that fails if `cargo tree -i chrono --target all -e all` prints anything. The exception's reason then names the check | `osv-scanner.toml`'s own rule: an exception names "the issue that removes it". The check turns "no crate enables it" from a statement into a gate |
| SD9 | **#690 for 1.0** | decided | Decided by the user on 5 December 2026 (accepted as a set). The Linux desktop ships with #690 accepted in the release statement, after its reach is checked: whether Tauri, wry or tao call `VariantStrIter` | Upstream only: Tauri 2 builds on gtk-rs 0.18. Assurance Forge calls no `glib` API; `proc-macro-error` runs at build time only. The check is what turns "has not been checked" (#690) into a reason |
| SD10 | **"Always allow filing" for a client named by its unauthenticated `clientInfo.name` (DL7)** | decided | Decided by the user on 5 December 2026 (accepted as a set). Kept, and recorded as a residual risk in the threat model: a process that names itself as an allowed client files under that name | Only a process of the same user holding the token reaches the link (owner-only pipe or a mode-700 folder). Such a process can already write the user's files, which SECURITY.md puts out of scope ("an already-compromised machine"). Filing does change something: a finding, a mark or a proposal is a change to the review at once, shown in the Review tab and kept in the review report when saved, with no Accept (DL8). What waits for the user is a change to the argument: a proposal is applied only when the user accepts it (DL9, RA5). So a forged name can misattribute and add review entries, which the user sees, judges and can remove, but cannot change the case. Binding the name to a binary's hash would break on every af-mcp update |
| SD11 | **The token's comparison** | decided | Decided by the user on 5 December 2026 (accepted as a set). `subtle`'s `ConstantTimeEq` in `af_link::same`, replacing the XOR fold | ASVS V11.2.4 (constant time) is Level 3, and the fold already reads every byte. The crate is small and widely used, and it ends a question every reviewer asks |
| SD12 | **Fuzzing** | decided | Decided by the user on 5 December 2026 (accepted as a set). `cargo-fuzz` targets in a `fuzz/` folder outside the workspace (it needs a nightly toolchain; the workspace stays on stable): libSACM's XMI reader as Assurance Forge calls it, the review report, the recovery copy's envelope, af-mcp's tool arguments, af-link's lines. Run for a fixed time per target in the weekly Security workflow on Linux, not on every change; each input that once failed kept as a regular test. The targets build with AddressSanitizer (`cargo-fuzz`'s default), so `unsafe` code in the dependencies they reach, libSACM's reader among them, runs under a sanitizer | ASVS V1.4.1 to V1.4.3, V1.5.1, V5.2.1, V15.2.2; #694. The nightly run is on Windows, where `cargo-fuzz` is not dependable; the weekly CI job needs no secret and no DATUM. Scorecard's Fuzzing check reads it |
| SD13 | **Security events** | decided | Decided by the user on 5 December 2026 (accepted as a set). `af-desktop` appends each to a log in its data folder, one JSON line each, with UTC time, a code, the client's name and session, never a case's text: a link connection accepted, and one refused (wrong token, another user, too many), a grant given or refused, filing allowed or refused, agents turned on or off. Capped by size, oldest dropped. af-mcp logs to stderr as now (MF12). The web application keeps none until it has a link. **Changed by the maintainer on 14 December 2026 (#1180), built the same day:** af-mcp's log lines on stderr have a UTC time and the security event log's JSON-lines form (`af_link::log`, shared with the desktop's log file; MF12): each call answered or refused with the refusal's code (an argument refused, a path outside the allowed folders, a stale `state`), the web link's pairing and each refusal, a panic; never a case's text, a token or a pairing code. Every af-link connection let in is logged, where it was once a minute at most (`ACCEPTED_EVERY`, removed). So that waiting does not push the grants out of the capped log, af-mcp holds one connection for the whole of a `review_changes` wait, where it made one for each ask, one a second (`a_wait_holds_one_connection_to_the_application`): an agent that only waits adds about one line in 50 seconds, which the log holds for days, and `BYTES_MAX` stays 512 KiB. The web application still keeps none, and the log is not made tamper-evident (AS5, accepted) | ASVS V16.3.1, which asks for authentication that succeeds as well as that which fails (af-link's token is the one authenticator), V16.3.2, V16.2.1, V16.2.2, V16.4.1; #694. A file, not a new panel: agent data is for the user's own audit |
| SD14 | **Size before and while reading** | decided | Decided by the user on 5 December 2026 (accepted as a set). Wherever `af-desktop`, `af-mcp` or af-link reads a file whole, it reads at most the cap plus one byte (`Read::take`) and refuses the file if it got more, with the code libSACM gives for a file over its 32 MiB; a length read first refuses a file that is plainly too large before anything is read. The review report and the recovery copy get caps of their own, refused the same way | ASVS V5.2.1; owasp.md V5. A length read first does not bound memory: the file can grow between the check and the read, and a pipe or a special file reports no useful length. The bounded read is the cap; the early check only spares reading a file already known to be too large |
| SD15 | **The desktop's configuration** | decided | Decided by the user on 5 December 2026 (accepted as a set). The CSP adds `form-action 'none'`, `base-uri 'none'` and `frame-ancestors 'none'`, checked in the running application (a release build, with `custom-protocol`: a debug build enforces no CSP, #1167) by CI's **Desktop** job, whose release build embeds a probe page and fails unless a `<base>` and an `<object>` it adds on its own origin are blocked, a form it submits there is stopped, and it cannot frame itself (`crates/af-desktop/packaging/csp-check.mjs`; Tauri sends the policy as a response header, so `frame-ancestors` counts), then held by `.github/scripts/check_tauri_config.py`; a release build without `custom-protocol` fails to compile (`compile_error!` when `debug_assertions` is off and the feature is absent, read from Tauri itself, `cfg(dev)`, as the Tauri CLI gives the packages Tauri's own feature and not af-desktop's); devtools off in a release build checked once in the built application and recorded. All built on 14 December 2026 (#1180), and the devtools check runs on every change instead of once: the probe page asks Tauri to open them, and the command must not exist | owasp.md V3, V13; ASVS V13.4.2, V15.2.3. A build that cannot be made is surer than a start that refuses |
| SD16 | **The web build's headers** | decided | Decided by the user on 5 December 2026 (accepted as a set); the file and its CI check built on 12 December 2026 (`deploy/web/_headers`, [web hosting](../security/web-hosting.md)). In place as soon as the web application's hosting goes live, well before 1.0 (SD20): the headers #562 lists (CSP with `script-src 'self' 'wasm-unsafe-eval'` and nothing off the origin, `frame-ancestors 'none'`, `X-Content-Type-Options: nosniff`, HSTS, a referrer policy), kept in one file that the hosting configuration is made from. Held three ways: a CI check of that file, as the desktop's is; the nightly ZAP baseline against a local server that serves the build with that same header file, whose header warnings then fail; and, before 1.0 is announced and after each release is deployed, a header check and a ZAP baseline against the HTTPS deployment itself, recorded in the release's verification report | ASVS V3.4.1, V3.4.3 to V3.4.6, V14.3.2. The nightly scan targets Vite's preview over plain HTTP on `127.0.0.1`, which sends the header file's headers (`AF_PREVIEW_HEADERS=1`) with ZAP's header rules made FAIL (`scripts/nightly/zap-rules.tsv`, 12 December 2026; all four passing in a scan of `main` on 13 December 2026, [owasp.md](../security/owasp.md#the-zap-baseline-read)), but cannot show HSTS, nor what the deployment itself sends. SD20 puts the web application in 1.0 and its hosting live well before it, so these hold from its first deployment |
| SD17 | **The verification evidence** | decided | Decided by the user on 5 December 2026 (accepted as a set). Each claim in the verification report names the test, the CI run (by its URL and the release commit) or the nightly report that holds it. Since 25 December 2026, by the user's decision, the security case cites a check's result, not its code: a page of results in plain words, made from what CI said (`docs/assurance/results/`, `cargo xtask results`), begun with the Architecture module. Heavy runs (the workspace's tests, `pnpm --dir ui verify`, the nightly run with the agent and ZAP) run at the batch checkpoints and the release checkpoint, not per change | #712 §9: "every item must be associated with the software version tested"; the user's testing rule |
| SD18 | **Where release artifacts are built** | decided | Decided by the user on 5 December 2026, on a condition: once DATUM is public, in CI from a clean checkout of the tag, with GitHub's artifact attestations; until then, on the maintainer's machine by a script ([SD18](#sd18-where-release-artifacts-are-built)) | |
| SD19 | **The release SBOM and DATUM** | decided | Decided by the user on 5 December 2026, on a condition: once DATUM is public, its packages are named like any other dependency, by name, version and licence; until then, by name and version, with no download location, marked private ([SD19](#sd19-datum-in-the-release-sbom)) | |
| SD20 | **Whether the web application is in 1.0** | decided | Decided by the user on 5 December 2026: yes. It is hosted under the assurance-forge.com website, probably on a subdomain, well before 1.0, with a daily build of `main` and a released build; the web link is in 1.0 only if its plan is decided by mid-January 2027 ([SD20](#sd20-the-web-application-in-10)) | |
| SD21 | **The security assurance case** | decided | Decided by the user on 5 December 2026: in this repository, `docs/assurance/security-1-0.sacm`; G1 and G1.1 to G1.8 developed as far as the evidence goes, the rest undeveloped, evidence at the release commit ([SD21](#sd21-the-security-assurance-case)) | |
| SD22 | **Remediation time frames** | decided | Decided by the user on 5 December 2026: for what ships, critical 14 days, high 30, medium 90, low with the next release, an unmaintained dependency replaced within 6 months or accepted in writing; development-only dependencies best effort ([SD22](#sd22-remediation-time-frames)) | |

## Steps

In order; each is one pull request (or a few), shippable on its own. Per
change, only the tests that cover it run (`cargo test -p <crate>`, the one
Playwright spec); the whole workspace, `pnpm --dir ui verify` and the
nightly run go at the two batch checkpoints, after SR6 and at SR15. Each
step ends with `owasp.md` brought up to date.

- [x] **SR1. What is true today.** `owasp.md` and #694 say the gates are
      required (the ruleset); the first CodeQL and Scorecard results are
      triaged: CodeQL alert 9 fixed or dismissed with its reason, each
      Scorecard alert recorded as SR8's, SR9's or Priority 2; the `chrono`
      issue opened and SD8's check added to the cargo-deny job; the first
      full nightly run, with the agent and ZAP steps, recorded;
      SECURITY.md states SD22's remediation time frames.
      *Checked:* code scanning lists no alert without an issue or a reason;
      the cargo-deny job fails on a branch that enables `chrono` and passes
      without it; the nightly summary's agent and zap rows.
      **Built** on 8 December 2026 but for the nightly run: code scanning's
      twelve open alerts triaged in `owasp.md` (CodeQL alert 9 fixed; the
      Scorecard alerts to SR9, #897 and #865; none dismissed); #896 opened
      and the cargo-deny job's step "chrono is in no build (SD8)" added,
      SD8's command with `--all-features` (as `deny.toml`'s graph), so
      that no feature of the workspace's crates brings it in unseen,
      seen failing with rmcp's `chrono` feature turned on in af-mcp (and
      `Cargo.lock` updated to match), where `cargo deny check` alone
      passes, and passing without it; `owasp.md` and #694 say which checks
      the ruleset requires; SECURITY.md states SD22's time frames.
      **Left, for the user:** the first full nightly run with the agent and
      ZAP steps, recorded with the summary's agent and zap rows. The run
      of 11 December 2026, by hand on `release/0.4.0-alpha.1`, had both:
      agent passed (sonnet, 10 turns, 0.27 USD), zap warned (2 medium,
      5 low, 2 informational, all but the informational a header that
      build's preview did not send; [owasp.md](../security/owasp.md#the-zap-baseline-read)),
      but failed on browser tests since passing on `main` (#1183). Left:
      the scheduled task registered (`scripts/nightly/register.ps1`, by
      the maintainer) and a night on `main` recorded.
      **Done** on 15 December 2026: the task "Assurance Forge nightly" is
      registered and ran on its own at 02:00 on `main` (`b7b251b1`): the
      agent passed (sonnet, 9 turns, 0.29 USD, a finding in three of the
      four passes), ZAP warned with 2 informational alerts and no failure,
      and the budgets held (54 within, 3 known over). One WebKit browser
      test failed, reading the diagram before its revision's had come;
      #1274 fixed it, and #1183 and #1210 are closed.
- [x] **SR2. #693.** *Checked:* its test in
      `crates/af-mcp/tests/stdio.rs`, seen failing with the fix removed;
      `cargo test -p af-mcp`.
      **Built in #728** (`141714ab`, 5 December 2026): beside
      `a_path_out_of_the_allowed_folders_is_refused`, the tests
      `a_case_linked_from_outside_has_no_report_there`,
      `a_report_is_not_written_through_a_folder_linked_out` and
      `a_report_that_is_a_link_refuses_the_case`, all three seen failing
      with the fix to `crates/af-mcp/src/lib.rs` taken back (the pull
      request records the break check), and in af-files
      `a_link_is_replaced_not_written_through`. **Checked on `main`** on
      8 December 2026 (`927efc60`): `cargo test -p af-mcp` passed on
      Windows, those four among them, none skipped for want of the right
      to make a link.
- [x] **SR3. The security architecture and the threat model** (item 1,
      SD5). Written before the remaining code steps, so that anything it
      finds joins them. *Checked:* `mkdocs build --strict`; every
      mitigation row names a decision id and a test or check that exists,
      read once by a reviewer who has not seen the code changes.
      **Written** on 8 December 2026:
      [the security architecture and the threat model](../security/threat-model.md),
      eleven trust boundaries by STRIDE, the inventories, and #712's ten
      threats. Of the gaps it found, those not already in a step were filed
      to join one: #902 (SR6), #903 and #908 (SR11), #904 and #905 (SR5),
      #906 (SR6, with #562). It proposes TM1 to TM3, controls the
      repository already has that no decision recorded. Read once, against
      the code, by a reviewer that had not seen the work (a fresh agent);
      what it found was corrected in the same pull request.
      **Done** on 15 December 2026: TM1 and TM2 decided by the maintainer
      that day, TM3 on 14 December 2026 (#1180).
- [x] **SR4. Files** (item 5, SD14): a file read whole, wherever `af-desktop`,
      `af-mcp` or af-link reads one, read at most to its cap plus one byte
      and refused beyond it, with a length check first (SD14); caps on the review report
      and the recovery copy; a test in this repository that a case with a
      DOCTYPE or an entity is refused. *Checked:* a test per refusal in
      the crate it belongs to, each seen failing once with its check
      removed, among them a file that grows past the cap after its length
      was read.
      **Built** on 8 December 2026: `af_files::read_capped` (and
      `read_here`, which af-mcp reads the report with) reads a file's
      length first, refuses one plainly too large unread, then reads at
      most the cap and one byte; every whole read in af-desktop, af-mcp
      and af-link goes through it, held by
      `the_shells_read_no_file_whole_but_through_a_cap`, which finds any
      other. A case is read to libSACM's 32 MiB (`af_api::case_bytes_max`)
      and refused with libSACM's SACM-SEC-003, as its strict read refuses
      it (`Core::open_too_large`); a review report to 64 MiB
      (`af_review::report::BYTES_MAX`, AF-REPORT-012, refused by the core
      too, so the browser holds it); a recovery copy to 128 MiB
      (`af_api::RECOVERY_BYTES_MAX`, AF-RECOVER-005, set aside unread, and
      one that large never kept); a pattern to 4 MiB; an instance record to
      64 KiB; the desktop's own lists to 1 MiB. A file grown past a case's
      cap on disk is taken as changed, and Save does not write over it.
      In this repository, `a_case_with_a_doctype_or_an_entity_is_refused`
      (a DOCTYPE, an entity, an external entity, one that expands without
      end) and the size and node limits (`crates/af-api/tests/core.rs`).
      The tests are listed in the threat model's FL1, FL2, FL6 and MC7.
- [x] **SR5. The link** (item 3, SD10, SD11, SD13): a timeout on the
      greeting and a cap on connections at once; `subtle`; an explicit ACL
      on the Windows instance record (owner and SYSTEM, as the pipe); the
      security event log. *Checked:* `cargo test -p af-link -p af-desktop`,
      with a test per event and per limit; the ACL read back in a Windows
      test.
      **Built** on 9 December 2026: af-link's server closes a connection
      that has not greeted in 5 s (`af_link::GREETING_LIMIT`), or whose
      greeting runs past 1 KiB, and keeps at most 16 connections at once
      (`CONNECTIONS_AT_ONCE`), closing one more unread; the token is
      compared by `subtle`'s `ConstantTimeEq`; on Windows the instance
      record is given its owner and SYSTEM alone, nothing inherited, before
      the token is written into it. Each connection let in or refused is
      told (`af_link::Event`) to af-desktop's security event log,
      `security-events.jsonl` in the application's data folder
      (`af_desktop::security_log`): a JSON line per event with its UTC
      time, a code (AF-SEC-001 to 010), the client's name and session,
      never a case's text, for Agents (MCP) turned on or off, a connection
      let in (once a minute at most, until SD13 was changed on 14
      December 2026: each one since) or refused, a grant given or refused, a filing allowed or
      refused; at most 512 KiB, then kept as `security-events.1.jsonl`
      and a new one begun. The user opens it in a text editor. #904: the
      pipe's and the record's access lists read back as Windows holds
      them, and the pipe refused through `\\localhost`; #905: af-link's
      16 MiB line both ways, and the web link's 16 MiB message, 4
      handshakes at once and 45 s silence (shortened for the test by
      `ASSURANCE_FORGE_WEB_SILENCE`), each held by a test, with the values
      held apart.
- [ ] **SR6. The desktop's configuration** (SD15), and the web build's
      headers (SD16, SD20). The web part is due when the hosting goes
      live: if that comes before this step in the order, the web part is
      done first, on its own.
      *Checked:* `check_tauri_config.py` in CI; a release build without
      the feature fails; the CSP and devtools checked once in the built
      application, with what was seen recorded; for the web build, the
      nightly ZAP baseline against a server with the release header file,
      and the deployment's own scan at SR15. **Batch checkpoint:**
      `cargo test --workspace`, `pnpm --dir ui verify`, a nightly run.
      **The web part built** on 12 December 2026 (#562, #906), live once
      the maintainer sets up Cloudflare and GitHub's environments
      ([web hosting](../security/web-hosting.md)): the release header file
      is `deploy/web/_headers`, which the hosting is made from; CI holds
      it (`crates/xtask/tests/web_hosting.rs`, and `deploy/web/site.mjs
      check` in the **Web application** workflow's build); the browser
      tests run the page under it with no CSP violation in the three
      browsers (`ui/e2e/csp.spec.ts`); the nightly ZAP baseline serves the
      build with it (`AF_PREVIEW_HEADERS=1`); and each deploy checks that
      the site sends it (`site.mjs live`). The deployment's own ZAP scan
      stays SR15's. **The desktop's part built** on 14 December 2026
      (#1167, #1180): `form-action 'none'` and `frame-ancestors 'none'`
      joined the CSP, held with the other two by `check_tauri_config.py`;
      a release build without `custom-protocol` does not compile
      (`crates/af-desktop/src/main.rs`); and CI's **Desktop** job checks
      both the refusal and the running release build on every change to the
      Rust code. **What was seen**, over the probe page
      (`crates/af-desktop/packaging/csp-check.mjs`), on Windows with
      WebView2: a `<base>`, an `<object>` and a form on the page's own
      origin stopped, each with its violation reported; the page's frame of
      itself empty, while a text file beside it, served with no policy,
      showed; and no command for the page to open the devtools with, while
      another answered. Not seen: macOS and Linux running, which are sent
      the same header and built with the same features, and the key and the
      menu that open devtools on Windows, which the webview's setting turns
      off with the same feature. Left of this step: its batch checkpoint.
- [x] **SR7. #687, `harfrust`.** *Checked:* `cargo test -p af-layout`; the
      gallery's geometry beside the last run's
      (`cargo run --release -p af-layout --example gallery`), differing
      only where the shaper explains it; `cargo deny check` with the
      ignores gone.
      **Built on** 7 December 2026: `af-layout` shapes with `harfrust`
      0.16.2, which reads the faces with `read-fonts` 0.47; `rustybuzz` and
      `ttf-parser` are out of `Cargo.lock`. Every node text of every sample,
      in both languages and each of the three stacks, shaped by both with
      DATUM's faces and the test faces, gave the same glyphs, positions and
      widths; the gallery's SVGs are byte for byte the same with either set
      of faces. A layout's shaping is faster (the faces are read once, not
      at every layout). Built in #833.
- [x] **SR8. #688, vitest 4.** *Checked:* `pnpm --dir ui check` locally
      (CI cannot: DATUM); osv-scanner with the four ignores gone; Scorecard's
      Vulnerabilities alert closed on the next run on `main`.
      *Built in #823:* vitest 4.1.12, 546 unit tests before and after, the
      four ignores gone.
      **Checked on `main`** on 8 December 2026 (`927efc60`): `ui/package.json`
      pins vitest `^4.1.12` and `ui/pnpm-lock.yaml` holds no tinypool;
      `osv-scanner.toml` names none of the four; the Security workflow,
      osv-scanner among its jobs, passed on `main` at that commit; Scorecard's
      Vulnerabilities alert (5) is fixed, since 7 December 2026;
      `pnpm --dir ui check` passed locally (633 unit tests).
- [x] **SR9. Fuzzing** (SD12). *Checked:* the weekly job run once by
      `workflow_dispatch` on the branch; each target finds nothing in its
      time or what it finds becomes a test and a fix; Scorecard's Fuzzing
      alert closed.
      **Built** on 9 December 2026: five `cargo-fuzz` targets in `fuzz/`,
      a workspace of its own (the root's `exclude`s it) on
      `nightly-2026-11-25` (`fuzz/rust-toolchain.toml`): `xmi_open`, a
      case file as a shell opens it (`Core::open`, libSACM's strict read,
      then the diagram laid out with the test faces, so the shaper reads
      the case's text, the problem list and the checked write);
      `review_report` (`Core::open_review` on a case, then the review
      written again); `recovery_copy` (`Core::read_recovery`, then
      `Core::restore` and its undo); `mcp_arguments`, a tool call as af-mcp
      is handed it, read by `af_agent::call` and, for a request of the
      case, answered on a case with a review as af-mcp answers on a file;
      `link_lines`, a connection's bytes read a line at a time by
      `af_link::read_line` (public for it), the first as the greeting, each
      after it as a call the desktop answers (`AgentSide::reply`) for a
      client granted reading and filing, and each as af-mcp reads the
      application's side. Each starts from a core of its own, so a failing
      input fails alone. Seeds the core makes (`cargo run --example
      seeds`), the samples and af-review's report fixtures (`seed.sh`, which
      also copies the workspace's `Cargo.lock`, so the versions fuzzed are
      those that ship); `cargo test` in `fuzz/` checks that each seed
      reaches what its target fuzzes and that the seeds kept are those the
      core makes. The Security workflow's **Fuzzing** job runs each for
      600 s under AddressSanitizer on Linux, on its weekly schedule and by
      hand, never on a change; a failing input is the job's artifact. On
      each change, its **Fuzz targets** job builds them, runs each once
      over its seeds with its dictionary, and runs `cargo test` in `fuzz/`.
      **Checked** on 9 December 2026: the job run by `workflow_dispatch` on
      the branch (run 48114903215, `2f2aac07`); each target ran its 600 s
      and found nothing: `xmi_open` 132,081 inputs, `review_report`
      221,513, `recovery_copy` 289,466, `mcp_arguments` 6,360,247,
      `link_lines` 96,792; no input took a second, at most 633 MB. So no
      input became a test, and nothing was filed on libSACM. An earlier
      dispatch found the JSON dictionary refused by libFuzzer, which the
      change job now catches.
      **Left, after merge:** Scorecard's Fuzzing alert (6) closing on its
      first run on `main`.
- [x] **SR10. The assessment** (items 2 and 7, SD3, SD4): ASVS 5.0 L2 row
      by row; SSDF; the MCP Top 10; the applicability statements; the AI
      risks and limitations in `owasp.md`'s LLM section. *Checked:*
      `mkdocs build --strict`; the page holds one row for each Level 1 and
      2 requirement of ASVS 5.0.0, counted against the standard's own
      tables; each "met" names its evidence.
      **Written** on 9 December 2026:
      [ASVS 5.0, Level 2, requirement by requirement](../security/asvs-5-l2.md),
      253 rows (70 at Level 1, 183 at Level 2), the count of ASVS's own
      chapter tables at its tag `v5.0.0_release`, which its CSV and JSON
      exports match; a script compared the page's ids with the standard's,
      none missing or extra. 62 met, 28 partly, 15 not yet, 148 not
      applicable; each met names a test, a CI job, a decision or a section,
      every name found in the repository. In `owasp.md`: each chapter
      linked to its rows, SSDF 1.1 by practice, the OWASP MCP Top 10
      (v0.1, 2025) by risk, the applicability statements for the agentic
      Top 10, NIST AI RMF and AI 600-1, and the AI risks and known
      limitations. The gaps no step closed are #920; one defect, af-mcp's
      log written unescaped, #921. It proposes AS1 to AS5 and SS1, SS2.
      Read once by a reviewer that had not seen the work (a fresh agent),
      75 rows checked; what it found was corrected in the same pull
      request.
- [x] **SR11. Permissions, approval boundaries and preservation indexed**
      (items 3, 4, 5): each boundary and each preservation rule with the
      test that holds it, in the verification report's draft; a test added
      where none does, among them one that no sequence of af-mcp's tools on
      a file changes the case's bytes. *Checked:* the new tests in
      `cargo test -p af-mcp -p af-api -p af-files`, each seen failing once;
      the browser test that previewing a proposal and closing it leaves the
      case as it was (its text, its revision, and whether it is saved), and
      that only Accept applies it to the case, in Chromium alone per
      change, all three browsers at the checkpoint.
      **Built** on 9 December 2026: [the verification report's
      draft](../security/releases/1.0.md), at the path SR15 writes the
      report to, indexes 21 boundaries (A1 to A21) and 11 preservation
      rules (P1 to P11), each with the tests that hold it, every one found
      in the code. Four had none, and have one now, each seen failing once
      with what it holds broken: `no_sequence_of_af_mcps_tools_on_a_file_changes_the_case`
      (GP11; every tool `af_agent` lists, in seeded sequences, each file in
      the folder compared after each call; failed with `save_review`
      writing the case); af-mcp's log kept and read in MF10's test and the
      web link's (GP16, #903; failed with each answer logged);
      `no_command_takes_a_path_from_the_page` in af-desktop (GP20, #908;
      failed with a `PathBuf` and a `folder` parameter added, and with a
      text parameter on a command of the recent files);
      `ui/e2e/proposal-boundary.spec.ts` (GP12; a person's proposal and one
      the scripted agent filed; failed with closing the preview accepting
      it). The new Rust tests are in af-mcp and af-desktop: the rules of
      af-api and af-files each had theirs. The case's revision is read as
      the core's state of the case (`Session::state`, an agent's
      `of.state`), not the revision the page draws, which counts every
      document shown, a preview's too. `cargo test -p af-mcp -p af-api
      -p af-files -p af-desktop`; the browser test in Chromium.
      **Left, at the checkpoint:** the browser test in Firefox and WebKit.
- [x] **SR12. The release build** (item 8, SD18, SD19): a script that builds
      each artifact from a clean checkout of a tag, in CI with GitHub's
      artifact attestations (SD18: DATUM is public), and writes beside it its
      CycloneDX SBOM, SHA-256 checksums, the interface's licence report and
      a manifest naming the commit, the toolchain and the DATUM version.
      The release's notes are its section of `CHANGELOG.md` (#1028).
      *Checked:* run on a release-candidate tag; the checksums verified
      from a second download; the SBOM of the Windows package holds
      `widestring` (a Windows-only dependency, as the CI job checks); the
      licence report holds only licences `deny.toml` allows, or each other
      one named.
      **Built** on 11 December 2026 (#1041, R1) and run on its first tag the
      same day: [0.4.0-alpha.1](https://github.com/lasrod/assurance-forge/releases/tag/0.4.0-alpha.1), published as a
      pre-release. The
      **Release** workflow (`.github/workflows/release.yml`), its logic in
      `ui/scripts/release.mjs` and tested by `ui/scripts/release.test.mjs`
      (`node --test`). A pushed tag, bare as the earlier ones
      (`0.4.0-alpha.1`), is refused unless it is the workspace version and
      `tauri.conf.json`'s, not a `-dev` version, on `main`, with a dated
      section in `CHANGELOG.md`, which becomes the notes, followed by how to
      open the unsigned packages and check them. From a clean checkout of
      the tag, with no cache, Windows, macOS (Apple silicon) and Linux each
      build the interface and `pnpm --dir ui package`: the NSIS installer,
      the `.dmg` (the application signed ad hoc, with no certificate, so
      Gatekeeper offers Open Anyway) and the `.deb`, its version in apt's
      order (`0.4.0~alpha.1`, checked with `dpkg --compare-versions`, its
      files unchanged). Each is installed or mounted and checked as CI's
      package jobs check theirs (`windows-package-check.ps1`,
      `macos-dmg-check.sh`, `linux-package-cycle.sh`). Beside each, a
      CycloneDX 1.6 SBOM: af-desktop and af-mcp for that system's target
      (cargo-cyclonedx 0.5.10) and the interface's production packages
      (syft 1.57.2 over `ui/pnpm-lock.yaml`, kept to what `pnpm --prod`
      installs), with DATUM named by name, version and licence (SD19). The
      interface's licence report is `pnpm licenses list --prod`, each
      licence one `deny.toml` allows or one named in the script (ISC,
      OFL-1.1, DATUM's own); the manifest names the commit, the tag, each
      system's runner image and toolchain (rustc, cargo, Node, pnpm,
      wasm-pack, the Tauri CLI, the SBOM tools) and DATUM's version, with
      each file's SHA-256. A job with no write permission checks each
      file's SHA-256 against what its build recorded and writes
      `SHA256SUMS`, read back by `sha256sum`; only then does the one job
      with write permissions attest every file
      (`actions/attest-build-provenance`) and make a **draft** release,
      marked pre-release for a pre-release version, which the maintainer
      publishes. A pull request that changes the workflow or what it runs,
      or a run by hand, is the same build and every check with no release,
      no attestation and no write permission. *Checked:* the script's tests,
      each seen failing once with what it holds broken; the dry run on the
      pull request that built it, green on the three systems; `actionlint`
      and `zizmor`.
      *Checked on the tag* (#1041, R5): the run green on the three systems;
      from a second download of the draft (`gh release download`), every
      file matched `SHA256SUMS` (`sha256sum -c`) and every file's
      attestation verified (`gh attestation verify`: `release.yml` at
      the tag, its commit, a GitHub-hosted runner); the Windows SBOM
      holds `widestring`; the Windows installer installed and opened a
      case by hand. Not in this release: the web build (#562), an Intel
      `.dmg`, and af-mcp, the bundle and the plugin as files of their own;
      the NSIS installer's own stub is not in its SBOM, and cargo-cyclonedx
      may list an optional dependency the build leaves out (chrono, under
      serde_with; SD8).
- [ ] **SR13. The installation, configuration and security guide** (items
      7 and 12): from SR3's data inventory and SR12's artifacts.
      *Checked:* `mkdocs build --strict`; followed once on a Windows
      account that has never run the application, from download to
      checksum to an agent's grant to removing what it kept.
      **Written** on 15 December 2026 (#1278):
      [installing, configuring and securing Assurance Forge](../security/guide.md),
      and a [quick start](../user-guide/quick-start.md) linked from the
      README's Download row and the site's home page. The guide: what is
      installed; checking a package by `SHA256SUMS` and by
      `gh attestation verify` with the release workflow, the tag and
      GitHub's runners required (run against 0.4.0-alpha.2's `SHA256SUMS`,
      and refused for a changed copy); opening the unsigned packages;
      installing on each system, the Windows installer's `/S` and `/D=`;
      what is kept and where, on each system and in the browser (AS4,
      V14.3.3), from the threat model's inventory and each path read in
      the code (Tauri's folders for the identifier, the WebView2 profile
      `webview-1`, af-link's `instances`); setting af-mcp up with no folder,
      or one; the grants; the web link's pairing; turning agents off; the
      security event log; what leaves the computer; what an agent's review
      is and is not (item 7, from `owasp.md`'s AI risks); removing what the
      application keeps, from the application, each system (the NSIS
      uninstaller's **Delete the application data**, read from the Tauri
      CLI's template) and the browser. Written, it found the inventory
      missing the browser's kept review reports and the desktop's earlier
      recovery copies (#1279, the rows added here), and that **Always for
      this client** cannot be withdrawn but by clearing every setting
      (#1280, since fixed: **Ask before filing** in the Agents dialog,
      which the guide says). OpenSSF's `documentation_quick_start`,
      `installation_common`, `installation_standard_variables` and, by the
      maintainer's decision of 15 December 2026 that the attestations are
      the release's signature, `signed_releases` are Met. Read once,
      against the code, by a reviewer that had not seen the work (a fresh
      agent); what it found was corrected in the same pull request. The
      macOS webview's folders are macOS's usual ones, not seen on a Mac.
      On 23 December 2026 the guide was brought up to release 0.6.0 (the
      files af-mcp comes in, and Codex, Gemini CLI and Cursor), and
      [Your first case](../user-guide/first-case.md) added: built step by
      step, with pictures, and followed by a browser test
      (`ui/e2e/first-case.spec.ts`), which makes the pictures too.
      Checked again against `main` on 17 December 2026: every label it
      names is in the interface, and nothing kept was added since. The
      inventory now names the settings it had left out, the view's
      **Draw shared elements once** and the agents' own, and the guide
      names them one by one; the VS Code setup is the one VS Code's MCP
      reference gives.
      **Left, for the maintainer:** following it once on a Windows account
      that has never run the application, from download to checksum to an
      agent's grant to removing what it kept.
- [ ] **SR14. The security assurance case** (item 9, SD21), at
      `docs/assurance/security-1-0.sacm`. *Checked:*
      opened in Assurance Forge with no problem but those it reports on
      purpose (undeveloped claims, challenges); every evidence node
      locates an artifact at the release commit; SCCG's pre-checks run.
      **Built** on 9 December 2026: 195 nodes, made by the core's own
      commands (a new case, adds, texts, undeveloped marks, challenges and
      evidence locations) from the argument written as data in
      `crates/af-api/examples/common/security_case.rs`, and written by the
      checked write (`cargo run -p af-api --example security_case`). G1
      and G1.1 to G1.8 are #712's; under them 52 claims, 11 strategies, 97
      Solutions, 12 contexts, 3 assumptions and a justification. The
      strategies follow the threat model's boundaries (B1 to B11) and the
      verification report's index (A1 to A21). 9 claims are undeveloped,
      each a gap the threat model or the ASVS page lists as open (GP7,
      GP8, GP10, GP19, SR6, SR12, SR13, SR15) or one this case found
      (nothing checks that no crate makes an outbound connection); 10
      counter-claims challenge what is not met or is accepted (GP13, GP14,
      LK3, DE2, ASVS's not-yet rows and #920, the threat model's own
      authority, no independent assessment, no AI evaluation, unsigned
      binaries, an agent misled by a case's text), each supported by where
      it is recorded. Each Solution's location is `path#name` from the
      repository's root: a test's function, a workflow's job, a TOML
      table, a Python function, a heading's anchor, or a browser test's
      title or a lint rule as its anchor. Since 25 December 2026 the case
      gives it as its address on GitHub at a fixed commit, looked up in
      `docs/assurance/links.json`, so that a reader opens it from the app and
      from the website. `crates/af-api/tests/security_case.rs`
      holds that the file is what the generator makes, and is written
      again unchanged after a strict read; that its problem list holds
      nothing but SCCG's EV.8 (the evidence's state not fixed), and once
      pinned nothing at all; and that every location names a file that
      exists and the name in it: a Rust function marked `#[test]` and not
      ignored, a browser test not skipped, a lint rule not turned off. CI
      runs it in the Rust job, or in the **Security case** job when only
      what it cites changed. Seen
      failing with a Solution pointed at a missing file, at a function
      that is not in its file, at one that is not a test, at a browser
      test's title and a heading that are not there, and with the
      generator changed and the file not made again. Undeveloped claims
      and challenges are no problem in the list: GSN v3 has them for what
      is not yet shown.
      **Edited in Assurance Forge since 30 December 2026**, decided by the
      user: the generator above is gone, and the saved file is the case. A
      change is proposed there and accepted or rejected by a person
      ([how](../testing/test-results.md#how-the-security-case-changes)). The
      tests read the file.
      **Left, at the release checkpoint (SR15):** the evidence of
      `docs/assurance/baseline.json` looked at again and the baseline moved to
      the release (#1503, [the pilot](../security/releases/0.5.0.md)); the
      evidence moved to the release
      (`cargo run -p af-api --example evidence_links -- <release commit>
      --results <commit>`, the second the one that adds the release's page of
      results, which is made after the release); each
      Solution given an artifact whose version is the release commit and whose
      date the release's (SD17), by a proposal in Assurance Forge, as the
      generator's `--pin` did; no result cited of another commit than the
      release's (`a_case_tied_to_a_release_is_tied_to_it_whole` fails on a
      Solution left out); and a person's review and acceptance (G1.8.5).
      Before that, the search for threats the threat model leaves out
      (G1.1.5): for each trust boundary, a reviewer who has not read the
      case tries to break its security goals in the code, and what was
      tried and found is written down, for the case to open.
- [ ] **SR15. The release checkpoint** (items 10 and 11): the
      [nightly run](../testing/nightly.md) green on the release candidate,
      ZAP among it, and `run.ps1 -BeforeRelease` with the agent passing; every
      exception and open finding read again (SD7), the HTTPS deployment's
      header check and ZAP baseline if the web application ships (SD16), none past SD22's time
      frame, and each still open
      accepted (SD6, SD9); the verification report and the release
      security statement written for the release, at
      `docs/security/releases/1.0.md`, and attached to the GitHub release
      with the SBOMs and checksums; the release's notes its section of
      `CHANGELOG.md`, dated, which names each vulnerability the release
      fixes with its advisory and says under Upgrading what the release
      does to existing files (#1028). *Checked:* the Security workflow green
      on the tagged commit; the nightly run's link and the `-BeforeRelease` summary in the
      release pull request; the statement names every open finding and exception;
      `cargo test -p xtask --test changelog` green on the tagged commit,
      whose version has no `-dev`, so the section is there and dated.

## After 1.0

#712's Priority 2, by name; nothing of it is planned here:

- Independent security assessment or penetration testing.
- Expanded AI performance benchmarking.
- OpenSSF Best Practices Passing badge: brought before 1.0 by the user on
  10 December 2026, and held since 2 January 2027 (#1019).
- OpenSSF Scorecard improvements.
- Signed and verifiable release binaries.
- Expanded build provenance and software supply-chain controls.
- Additional enterprise deployment and configuration guidance.
- Examples demonstrating assurance for multiple engineering standards and disciplines.

#712's sections 4 (the AI evaluation suite), 9 (the full evidence package)
and 10 (the demonstration, with #657) go beyond Priority 1 and fall under
these.

## Decided by the user

Decided by the user on 5 December 2026, from the questions this plan first
asked as Q1 to Q5. On the same day the user decided that DATUM is
to become public, under a licence tied to Assurance Forge, and it became
public: its packages are on npm as `@assurance-forge/datum-*`, with
provenance, and CI installs them. SD18 and SD19 take their "once DATUM is
public" answers.

### SD18. Where release artifacts are built

Decided: **once DATUM is public, in CI**, from a clean checkout of the tag,
with GitHub's artifact attestations for each artifact. **Until then, on the
maintainer's machine** by a script, as the nightly run is: a clean
checkout of the tag, its own target folder, the SBOMs, checksums and
manifest written beside the artifacts, and uploaded with `gh release`.

The options were (a) the maintainer's machine, (b) CI with DATUM fetched
through a secret, and (c) a split, with CI building af-mcp and the Rust
parts. The desktop package embeds the built interface, which needs DATUM;
while DATUM is private it never enters CI, and #562's release workflow,
which read it through a secret, is not taken. Once DATUM is public, CI can
build everything from the tag, and the attestations give the provenance
that a local build cannot. SR12's script is written so that the same steps
run in both places.

### SD19. DATUM in the release SBOM

Decided: **once DATUM is public**, its packages are named like any other
dependency, by name, version and licence. **Until then**, by name and
version, with no download location, marked private.

The options were (a) the interim answer, (b) leaving them out with a note,
and (c) one component, "DATUM". The interface's SBOM is made from
`ui/pnpm-lock.yaml`, where DATUM's packages are local tarballs; ASVS V15.1.2
asks for an inventory of every third-party library, and the package names
were already public in `osv-scanner.toml`. Now that DATUM is published, its
`PackageOverrides` entries are gone, and osv.dev is asked about its packages
as about any other.

On 1 January 2027 DATUM moved to the Apache License 2.0, from its version
0.6.8 (#2034). Its packages now report their licence themselves, and the SBOM
names it with no case of its own.

### SD20. The web application in 1.0

Decided: **the web application ships**, hosted under the assurance-forge.com
website, probably on a subdomain, well before 1.0: a daily build of `main`
and a released build (#562). It is in 1.0's scope **without the web link**,
unless the web link's plan is decided by mid-January 2027.

The options were (a) the desktop and af-mcp only, (b) the web application
without the web link, and (c) both. A deployed web application brings in
ASVS V3's headers, V12's TLS and V14.3's browser storage; because it goes
live well before 1.0, SD16's headers and SR6's web part are due when the
hosting goes live, not at the release. The daily and released builds on
hosts of their own keep each one's browser storage apart (ASVS V3.5.4,
#562). How the builds reach the host follows SD18: from CI. The web link (RA9: a
loopback WebSocket, an `Origin` allowlist, a pairing code) is new attack
surface; if its plan is decided in time, that plan carries its checks
(ASVS V4.4.2, V4.4.3, V16.3.1 for the pairing), and the threat model (SR3)
gains its boundary.

The web link was built on 6 December 2026 (milestone 5, step 3), with its
open details since decided by the user (WL3 and WL5 on 14 December 2026, WL4,
WL7 and WL10 on 25 December, in [ARCHITECTURE.md](../architecture/web-link.md)).
Its threats, controls and tests are [the OWASP plan's](../security/owasp.md#the-web-link):
V4.4.2 and V4.4.3 are held by tests; V4.4.1 is a recorded gap (`ws://` on
the loopback address); V16.3.1 is met only as far as af-mcp's log on stderr
goes. Whether it is in 1.0 still waits on that decision.

On 14 December 2026 the maintainer decided WL3 (a released af-mcp lets in
only the deployed sites; the development server's origins only in a debug
build) and accepted WL5 as built, and accepted V4.4.1 and V12.3.3 (`ws://`
on the loopback address, GP13) in writing (#1180). The same day af-mcp's
log took the security event log's form with a UTC time, the pairing and
each refusal among its events (SD13, changed). WL4, WL7 and WL10 were
decided on 25 December, as built.

How the web application is built and deployed was decided by the user on
8 December 2026 (#562): **from this repository**, the deploy being the exact
commit that passed its checks. One job builds `ui/dist` with a
`contents: read` token and no secret, and attests its provenance; a separate
deploy job, the only one that sees the host's token, uploads that artifact,
in GitHub Environments: `daily` from `main` only, `production` from a
release tag only, each deploy approved by the maintainer as a required
reviewer. A fork's pull request never gets the token, and
`pull_request_target` is not used. Since #1688 a release's site is built by the
**Release** workflow and deployed from the release itself. The host's token can deploy and cannot
change DNS or the account. The site is static, with no server code, cookies
or analytics, on two origins apart. The threat model takes it as its
boundary B8. Built on 12 December 2026 ([web hosting](../security/web-hosting.md)):
the **Web application** workflow and `deploy/web/`, held by
`crates/xtask/tests/web_hosting.rs` (#906). The maintainer approves each
release's deploy, as #562's decision says of `production`; the daily
deploy of `main` runs unattended each night, when `main` changed and its
checks passed, since a required reviewer on it would hold every night's
build until someone approved it (the environment can take one). The sites
are live once the maintainer has set up Cloudflare and GitHub's
environments.

### SD21. The security assurance case

Decided: in this repository, at `docs/assurance/security-1-0.sacm`. G1 and
its eight parts, G1.1 to G1.8, are developed as far as the evidence
goes, and the rest is marked undeveloped; its evidence nodes locate tests
and reports at the release commit.

The options were (a) this, (b) the examples repository, and (c) only G1.3,
G1.4, G1.6 and G1.7 developed for 1.0. Issue #670 was found "while building
a security assurance case for Assurance Forge itself", but no such case was
in this repository or the examples submodule. An argument kept with the
code it argues about changes with it, and claims shown as undeveloped are
honest evidence of what 1.0 does not yet show. Whether an agent builds it
over MCP (#657) is still the user's to say.

The eight parts are the architecture (G1.1), the user's data (G1.2), the agents'
access (G1.3), human accountability (G1.4), how the software is developed
(G1.5), what it is made of and how it ships (G1.6), what is left (G1.7), and
the case itself (G1.8). G1.1 to G1.4 are about the product: how it is built,
what it protects, and the two things an AI-assisted tool adds, an agent's access
and a person's responsibility. G1.5 and G1.6 are about how it is made and
delivered, G1.7 about what the others leave open, and G1.8 about whether the
case can be relied on.

On 24 December 2026 the maintainer asked for the case in modules, with the
contexts and the glossary it lacked: G1 is the top module, and G1.1 to G1.8 a
module each, cited from it by an away goal. The threats and decisions it names
are terms of its glossary.

On 25 December 2026 the maintainer accepted 28 proposals from an agent's review
of the case against SCCG. G1 now claims security alone. Two goals beside the
eight parts state the two conditions that "sufficiently" sets: every threat is
answered or accepted in writing (G1.9), and every requirement of ASVS Level 2
that applies is met or accepted (G1.10). Twelve claims stay undeveloped: those two;
a case file within the limits that freezes the application (G1.2.15, asked for by
the maintainer with G1.2.13, on files from someone else);
the webview while the application is used, or left open for longer, on Windows
(G1.1.3.6, narrowed out of G1.1.3.3 the same day); file associations after a
removal on macOS and Linux (G1.6.14, narrowed out of G1.6.5);
the system's webview on macOS and Linux (G1.1.3.4); connections by a dependency
(G1.1.3.5); acceptance of SSDF's gaps (G1.5.6); a check that each Solution shows
what its goal claims (G1.8.6); and three that wait for the release (G1.7.4,
G1.8.4 and G1.8.5). Later that day G1.10 was developed on the count of the ASVS
assessment, which left eleven.

On 30 and 31 December 2026 the maintainer accepted the proposals from a second
review of the whole case. "Sufficiently" now sets a third condition: no
vulnerability known in what ships is past its time to be fixed, unless accepted in
writing (G1.7). Goals that said more than their evidence were narrowed, and what
they left out was given undeveloped goals and challenges of its own.

On 28 December 2026 the maintainer accepted five proposals made after four
vulnerabilities were published on 26 and 27 December. The case had divided its
argument by the threats already known, so what the threat model left out was
missing from it too. Five claims were added, all undeveloped until a result
supports them: no case file, and no link on the disk, makes the desktop application or
af-mcp contact another computer by a lookup, but for one on the share or drive that the
case itself or a folder the user allowed is on (G1.1.3.7); no value in a case file that is accepted stops it when the case is opened, edited, saved or exported (G1.2.16); no review
report that is accepted causes later review work to be lost (G1.2.17); a malformed or hostile pattern or
GSN Metamodel file does no harm (G1.2.18); and before the release each trust
boundary is searched for threats the threat model leaves out (G1.1.5), by a reviewer
who has not read the argument.

On 29 December 2026 the maintainer added saving and exporting to G1.2.16, kept the
words a review had changed in the contexts of G1.1.3.7 and G1.1.5, and had the top module's
context on what is not yet established name all sixteen undeveloped claims. On
30 December 2026 the maintainer removed that context, which repeated what the
undeveloped marks say, and with it the test that held the two together.

### SD22. Remediation time frames

Decided: for what ships, a **critical** finding is fixed within 14 days, a
**high** one within 30, a **medium** one within 90, and a **low** one with
the next release; an **unmaintained** dependency is replaced within 6
months or accepted in writing. For **development-only** dependencies, best
effort.

The options were (a) those time frames for everything, (b) best effort
throughout, and (c) this. ASVS V15.1.1 asks for documented, risk-based time
frames for vulnerable dependencies, and V15.2.1 that none is breached;
SECURITY.md promised acknowledgement in 7 days and assessment in 14, but
no time to fix. (c) gives an enterprise reader a number for what reaches
them, is one a single maintainer can keep, and does not hold a release on
a test runner's advisory. Severity is read as SD6 says. SR1 writes the
time frames into SECURITY.md, and SR15 checks that no shipped finding has
outlived its time frame or has been accepted in writing.
