# OWASP: the plan and the self-assessment

Assurance Forge is being prepared for enterprise customers, who will ask how
it is built and checked for security. This page says which OWASP standards it
is measured against, where it stands on each today, what CI and the local
nightly run check, and what evidence a customer can be given. The gaps are
tracked in issue #694.
What is done about them before release 1.0, in what order and how each step
is checked, is planned in [Security for 1.0](../roadmap/security-1-0.md)
(issue #712).

This is the maintainer's own assessment, by chapter, checked against the code
on 3 December 2026. It is not an independent assessment, and Assurance Forge
is not certified against any of these standards.

## What is measured, and why

Decided by the user on 3 December 2026.

| Standard | For | Why |
|---|---|---|
| [OWASP ASVS 5.0](https://owasp.org/www-project-application-security-verification-standard/), **Level 2** | The application: the desktop shell, the web application, the core, af-mcp and the link | Level 2 is what ASVS recommends for applications that handle sensitive data, which a safety case is. Level 3 is for the most critical systems and asks for more than a single-maintainer project can show today |
| [OWASP Top 10 for LLM Applications (2025)](https://genai.owasp.org/llm-top-10/) | af-mcp and the agent side | Assurance Forge calls no model itself (RA1), but it hands cases to the user's own agent over MCP, and takes findings and proposals back. ASVS does not cover that |
| [OWASP SAMM 2](https://owaspsamm.org/) | How the project is run | ASVS says what the software does; SAMM says how security is built into the way it is made and released |

No AI review runs in CI and CI holds no API key, as the application holds
none (RA1).

## ASVS 5.0, Level 2, by chapter

Status: **met** (the chapter's Level 2 requirements that apply are met, with
the evidence named), **partly** (some are, the gaps are listed), **not yet**,
or **not applicable** (with why).

Assurance Forge has no server and no accounts. The desktop application runs
as the user, on the user's files. The web application is a static page with
the core as WebAssembly; it is not deployed anywhere yet. af-mcp is started by
the user's agent over stdio, and reaches the desktop application over a local
named pipe or socket (af-link). Several chapters therefore apply only in part.

| Chapter | Status | Evidence | Gaps |
|---|---|---|---|
| V1 Encoding and Sanitization | partly | The interface renders no HTML from data: no `dangerouslySetInnerHTML`, `innerHTML`, `eval` or `new Function` in `ui/src` (CodeQL, `security-extended`, in CI). The diagram is drawn on a canvas. The review's Markdown export escapes a case's text (`ui/src/reviewMarkdown.ts`, `plain`; `reviewMarkdown.test.ts`). XMI is read by libSACM with roxmltree, which refuses any DOCTYPE, so no entity is declared or expanded (SACM-SEC-001); a save is read back as the document before it is written (S-rules, [saving](../roadmap/milestone-2-save.md)) | No test in this repository that a DOCTYPE or an entity is refused: libSACM's own tests hold it |
| V2 Validation and Business Logic | partly | Case files are read strictly, a refusal is a code with a line and column (ARCHITECTURE, "From a file to pixels"). Every edit is checked by the core and refused with a code, all or nothing. An agent's arguments are a closed schema, an unknown or wrong one refused (MF9, AF-MCP-011); a finding is checked against the packet it came from (PK9). Requests carry the `state` they were made from, so a stale one is refused (MF13) | The validation rules are recorded per decision, not as one list per input |
| V3 Web Frontend Security | partly | The desktop's CSP: `default-src 'self'`, no remote source in any fetch directive, no `unsafe-eval`, IPC alone in `connect-src` (`crates/af-desktop/tauri.conf.json`); the release loads only the built interface. All held by the **Desktop configuration** job. The web build fetches same-origin only, loads no third-party script, font or analytics, and `?sample=` reaches only `/samples/<name>.xmi` on the development server (`ui/src/useDocument.ts`, `ui/vite.config.ts`) | No CSP or security headers for the web build; it is not deployed, and they must exist first. Its core runs in a same-origin module worker (`ui/src/core/wasm.worker.ts`, P5 of the [responsiveness plan](../roadmap/responsiveness.md)): that CSP needs `worker-src 'self'` for it, nothing wider, beside the `'wasm-unsafe-eval'` the WebAssembly needed on the page already. No ZAP scan result yet: the baseline is scripted in the [nightly run](../testing/nightly.md), whose first run is pending. The desktop's CSP sets no `form-action`, `base-uri` or `frame-ancestors`, which do not fall back to `default-src`. `style-src 'unsafe-inline'` on the desktop, for React's and DATUM's element styles |
| V4 API and Web Service | partly | No HTTP API. af-mcp speaks MCP over stdio (rmcp, pinned; MF2), af-link one JSON line per call over a pipe or socket. Lines are capped at 16 MiB (af-link `LINE_MAX`; rmcp's limit). Answers are paged and capped (MF6, MF14) | af-link's server has no timeout on the greeting and no cap on connections at once |
| V5 File Handling | partly | libSACM refuses a file over 32 MiB, deeper than 256, or with more than a million nodes (`sacm` `xmi::limits`). Files are written whole or not at all (`af-files`), never over a file changed on disk (S5). af-mcp opens a path only inside the folders it was allowed, resolved first, and writes and reads a review report only in an allowed folder as resolved at that moment, never through a symbolic link or junction, even one put there since the check (MF3; `a_link_is_replaced_not_written_through`, `a_file_is_read_where_it_is_never_through_a_link`, `a_report_that_is_a_link_when_it_is_read_is_refused`, `a_path_out_of_the_allowed_folders_is_refused`, `a_case_linked_from_outside_has_no_report_there`, `a_report_is_not_written_through_a_folder_linked_out`, `a_report_that_is_a_link_refuses_the_case`, #693). The desktop's commands take no path from the page: paths come from the native dialogs, the command line or the open file (`crates/af-desktop/src/lib.rs`) | A file is read whole before the size check; the review report and the recovery copy have no cap. A report that is a hard link to a file outside the allowed folders is read as a file of its own |
| V6 Authentication | not applicable | No accounts and no login: the application runs as the user. The one authenticator is af-link's token, under V11 | |
| V7 Session Management | not applicable | No web sessions. What an agent may do lasts for the open case, in memory (DL6, DL7), under V8 | |
| V8 Authorization | partly | Agents (MCP) is off until the user turns it on (DL5). Each client must be granted reading of each case and allowed to file (DL6, DL7), enforced in `crates/af-desktop/src/link.rs` and held by `an_agent_reads_and_files_only_as_the_user_lets_it`, `not_now_refuses_until_the_case_is_opened_again`, `turned_off_the_link_stops_and_what_was_granted_goes`. An agent's change is a proposal until the user accepts it (DL9). On a file, af-mcp reaches only the allowed folders (MF3) | A client is named by its MCP `clientInfo`, which is not authenticated (DL7): "always allow filing" trusts that name |
| V9 Self-contained Tokens | not applicable | No JWTs or other self-contained tokens | |
| V10 OAuth and OIDC | not applicable | No OAuth or OIDC | |
| V11 Cryptography | partly | af-link's token is 256 bits from the operating system's generator (`getrandom`), compared whole (`a_token_is_compared_whole`, `a_wrong_token_or_another_instance_is_not_let_in`). SHA-256 (`sha2`) names a state of a case (the recovery copy's base, a proposal's case, RR4); it protects nothing secret. No cryptography of the project's own | The token's comparison is a XOR fold, not a constant-time primitive (`subtle`) |
| V12 Secure Communication | met | The application makes no network connection (RA1; no HTTP client in the project's crates). The link is local: on Windows a pipe for its owner and SYSTEM alone, remote clients refused; on Unix a socket in a folder of mode 700 (`crates/af-link`; `the_folder_the_record_and_the_socket_are_the_users_alone`) | TLS for the web application's host, when it is deployed |
| V13 Configuration | partly | The **Desktop configuration** job holds the CSP and the capabilities (only `core:default`, the main window, no remote URL). No secret in the repository or its history (**gitleaks**). Test-only switches act only in the `e2e` build (`ui/src/core/wasmCore.ts`). Dependencies are pinned in the lockfiles and checked (V15) | A release built without `custom-protocol` loads the development URL. That devtools are off in a release build is Tauri's default, not yet checked |
| V14 Data Protection | partly | Nothing leaves the machine without the user's consent (RA1, DL5 to DL7; SECURITY.md). No telemetry. af-mcp logs tool names, codes and timings, never a case's text (MF12); refusals carry codes and ids, not text (MF10) | No data inventory yet: the recovery copy (beside the case, plain), recent files, localStorage, IndexedDB and the instance record with its token are kept in plain form, and the Windows instance record inherits its folder's ACL |
| V15 Secure Coding and Architecture | partly | `unsafe_code = "forbid"` in every crate. The core does no I/O (built for WebAssembly in CI). Dependencies: **cargo-deny** (advisories, licences, sources), **osv-scanner** (both lockfiles), an SBOM per run, Dependabot for Cargo, submodules and actions, actions pinned to commits. **CodeQL** on Rust and TypeScript. The agent's threat model is the MF and DL decisions (ARCHITECTURE.md, [the desktop link](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-the-desktop)) | #687, #688, #690. No fuzzing. No application-wide threat model |
| V16 Security Logging and Error Handling | partly | Errors are codes, never a stack or a case's text (MF10, MF15). af-mcp logs each call to stderr (MF12). The Agents dialog shows each client and its last requests (DL10) | No record of security events the user can audit later: a connection refused, a grant given or refused, with the time |
| V17 WebRTC | not applicable | No WebRTC | |

## OWASP Top 10 for LLM Applications (2025)

Assurance Forge is not an LLM application: it is a tool an LLM agent uses. Each
risk is read for that side: what a case or an agent can make Assurance Forge
do, and what Assurance Forge gives an agent.

| Risk | How it is met | Held by |
|---|---|---|
| LLM01 Prompt injection | A case is untrusted input: its text comes back only in the fields that carry it, never in a tool description, prompt, instruction or refusal; the server's instructions say case text is data (MF2, MF10, issue #673) | `a_cases_text_comes_back_only_in_the_fields_that_carry_it` (`crates/af-mcp/tests/stdio.rs`): every tool, on a file and over the link, on marked samples |
| LLM02 Sensitive information disclosure | No provider and no key (RA1). An agent reads only the allowed folders (MF3), and in the application only a case the user granted (DL6); before that, `status` does not name the case. Logs hold no case text (MF12) | The grant tests in `crates/af-desktop/tests/link.rs`; `a_path_out_of_the_allowed_folders_is_refused` |
| LLM03 Supply chain | rmcp pinned (MF2); cargo-deny, osv-scanner, SBOM, Dependabot, pinned actions; the SCCG catalogue built in from a tagged submodule (SG2) | The Security workflow |
| LLM04 Data and model poisoning | Not applicable: nothing is trained or fine-tuned. A poisoned case is LLM01 | |
| LLM05 Improper output handling | An agent's output is input: arguments in a closed schema (MF9), a finding checked against its packet (PK9), a proposal run on a copy and refused by its command's code (DL9, AF-REVIEW-028, 029), and shown in the interface as text | af-mcp's and af-review's tests |
| LLM06 Excessive agency | A few tools (MF5), the read ones marked read-only; the case file is never written by an agent (MF7); every change is a proposal the user accepts (DL9); reading and filing granted per client and case (DL6, DL7) | The grant tests; `a_preview_is_a_read_and_files_nothing` |
| LLM07 System prompt leakage | The server's instructions and prompts hold no secret and nothing of a case (MF11) | MF10's test reads them before and after |
| LLM08 Vector and embedding weaknesses | Not applicable: no retrieval store or embeddings | |
| LLM09 Misinformation | A finding is a person's to judge: marked as filed by the agent and its client (MF8), citing guidelines from its packet (PK9), and the argument changes only by a proposal the user accepts | MF8, kept in the review report (version 2) |
| LLM10 Unbounded consumption | Pages and depths capped and refused above the cap (MF6), whole guidelines at most 10 (MF14), lines capped at 16 MiB | af-agent's limits; af-link's server has no greeting timeout yet (#694) |

## SAMM 2, where the project stands

Levels 0 to 3. A single maintainer, with agents doing much of the work under
the rules in `CLAUDE.md`.

| Business function | Practice | Level | What is there, and what the next level needs |
|---|---|---|---|
| Governance | Strategy and metrics | 1 | This page sets the targets. No metrics yet |
| | Policy and compliance | 1 | SECURITY.md; the rules in CLAUDE.md (no data leaves without consent, no provider or key); ASVS L2 chosen. Compliance is this self-assessment |
| | Education and guidance | 0 | No security training; the agent rules are the guidance |
| Design | Threat assessment | 1 | The agent's threat model (MF, DL, RA decisions). No application-wide model |
| | Security requirements | 1 | Recorded decisions with codes, the code citing them; dependency rules in `deny.toml` |
| | Security architecture | 1 | A pure core with no I/O, no `unsafe`, consent before anything leaves, allowed folders |
| Implementation | Secure build | 1 | CI on every change, pinned actions, dependency gates, an SBOM per run. Not reproducible, not signed |
| | Secure deployment | 0 | The Rust application has not been released. No signing, checksums or provenance |
| | Defect management | 1 | An issue per finding; code scanning alerts; Dependabot. No targets for fixing by severity |
| Verification | Architecture assessment | 1 | This self-assessment. No independent review |
| | Requirements-driven testing | 1 | Tests hold MF3, MF10, the grants and the link's token |
| | Security testing | 1 | CodeQL, cargo-deny, osv-scanner and gitleaks in CI. No fuzzing. ZAP and a real-agent run scripted in the [nightly run](../testing/nightly.md), first run pending |
| Operations | Incident management | 1 | Private reporting through GitHub advisories, with response targets (SECURITY.md) |
| | Environment management | 1 | Dependabot; the desktop configuration held by CI |
| | Operational management | not applicable | No hosted service: the user runs the application |

## What is checked, and where

| Check | What it finds | Where |
|---|---|---|
| **cargo-deny** (`deny.toml`) | RustSec advisories (vulnerable, unsound, yanked, unmaintained direct dependencies); licences not allowed; crates from anywhere but crates.io | CI, every change and weekly |
| **osv-scanner** (`osv-scanner.toml`) | Known vulnerabilities in `Cargo.lock` and `ui/pnpm-lock.yaml`, from osv.dev; results in code scanning | CI, every change and weekly |
| **gitleaks** (`.gitleaksignore`) | Secrets anywhere in the history of every branch | CI, every change and weekly |
| **CodeQL** (`security-extended`) | Rust and TypeScript, without a build, so the interface is analysed without DATUM | CI, every change and weekly; results in code scanning |
| **Desktop configuration** (`.github/scripts/check_tauri_config.py`) | A CSP weakened or missing, a capability widened, a remote URL allowed to call the shell, a file association claiming another tool's extension (`.xmi`, `.xml`) | CI, every change |
| **SBOM** | CycloneDX: one per Rust crate (`cargo cyclonedx`), one for the interface from its lockfile (`syft`) | CI, an artifact of every run, kept 90 days |
| **OpenSSF Scorecard** | How the repository is run: pinned dependencies, token permissions, branch protection, code review, signed releases | CI, on `main` and weekly; published |
| Rust tests | MF3, MF10, the grants, the link's token, everything else | CI (`ci.yml`) |
| **OWASP ZAP baseline** | The web build's headers and passive findings | The local [nightly run](../testing/nightly.md): CI cannot build the interface, DATUM is private |
| **A real-agent MCP run** | af-mcp driven by a real agent (Claude Code, headless) reviewing one node of a sample case, checked by a scripted client | The local [nightly run](../testing/nightly.md) |

An exception in `deny.toml`, `osv-scanner.toml` or `.gitleaksignore` names
its finding, why it does not reach what is shipped, and its issue. The
osv-scanner ones lapse on a date, when the check fails again and the
exception is looked at anew.

## The evidence pack for a customer

| Evidence | Where | State |
|---|---|---|
| SBOM (CycloneDX) | The Security workflow's artifact | Each run. Not yet attached to a release |
| ASVS self-assessment | This page | By chapter; requirement by requirement is to come (#694) |
| Threat model | The MF and DL decisions (ARCHITECTURE.md, [the desktop link](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-the-desktop)) | The agent side only |
| Vulnerability disclosure | [SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md) | In place |
| Third-party licences | `THIRD-PARTY-NOTICES.md`; cargo-deny's licence check | In place for Rust; the interface's are not checked in CI |
| Scorecard | The OpenSSF API, published from `main` | From the first run on `main` |
| Signed releases | | **Missing**: no code signing, no checksums, no provenance. The Rust application has not been released |
| Independent assessment | | **Missing** |
