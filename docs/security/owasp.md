# OWASP: the plan and the self-assessment

Assurance Forge is being prepared for enterprise customers, who will ask how
it is built and checked for security. This page says which OWASP standards it
is measured against, where it stands on each today, what CI and the local
nightly run check, and what evidence a customer can be given. The gaps are
tracked in issue #694.
What is done about them before release 1.0, in what order and how each step
is checked, is planned in [Security for 1.0](../roadmap/security-1-0.md)
(issue #712).

This is the maintainer's own assessment, checked against the code on
3 December 2026, and requirement by requirement on 9 December 2026
([ASVS 5.0, Level 2, requirement by requirement](asvs-5-l2.md), SR10). The
statuses and gaps on this page were read again on 1 January 2027. It is not an independent assessment, and Assurance Forge
is not certified against any of these standards.

## What is measured, and why

Decided by the user on 3 December 2026; the last three rows were added for
1.0 by SD3 of [Security for 1.0](../roadmap/security-1-0.md#decisions),
decided on 5 December 2026.

| Standard | For | Why |
|---|---|---|
| [OWASP ASVS 5.0](https://owasp.org/www-project-application-security-verification-standard/), **Level 2** | The application: the desktop shell, the web application, the core, af-mcp and the link | Level 2 is what ASVS recommends for applications that handle sensitive data, which a safety case is. Level 3 is for the most critical systems and asks for more than a single-maintainer project can show today |
| [OWASP Top 10 for LLM Applications (2025)](https://genai.owasp.org/llm-top-10/) | af-mcp and the agent side | Assurance Forge calls no model itself (RA1), but it hands cases to the user's own agent over MCP, and takes findings and proposals back. ASVS does not cover that |
| [OWASP SAMM 2](https://owaspsamm.org/) | How the project is run | ASVS says what the software does; SAMM says how security is built into the way it is made and released |
| [NIST SSDF](https://csrc.nist.gov/pubs/sp/800/218/final) (SP 800-218, version 1.1), by practice | How the project is run | It overlaps SAMM, and enterprise buyers ask for it ([below](#nist-ssdf-sp-800-218-by-practice)) |
| [OWASP MCP Top 10](https://owasp.org/www-project-mcp-top-10/), by risk | af-mcp | af-mcp is an MCP server ([below](#owasp-mcp-top-10-by-risk)) |
| OWASP Top 10 for Agentic Applications, NIST AI RMF, NIST AI 600-1 | The user's agent, outside Assurance Forge | Applicability statements only: Assurance Forge contains no model and is not an agent (RA1) ([below](#the-ai-frameworks-applicability-statements)) |

No AI review runs in CI and CI holds no API key, as the application holds
none (RA1).

## ASVS 5.0, Level 2, by chapter

The summary of [the requirement-level assessment](asvs-5-l2.md), which has
a row for each of the 253 requirements at Level 1 or 2 and is where each
chapter links. A chapter's status is made from its rows. It is **met** when
every requirement that applies is. When some are not met and the maintainer
**accepted** each of those in writing, it says how many of each; an accepted
requirement is not a met one. It is **partly** or **not yet** when a row is, and
**not applicable** when all its rows are. The last column names every requirement
that is not met, and only those. In all, 105 requirements apply: 93 are met,
12 are accepted, 0 are met in part and 0 are not yet met.
A test holds this table to those rows
([how this page is kept current](#how-this-page-is-kept-current)).

Assurance Forge has no server and no accounts. The desktop application runs
as the user, on the user's files. The web application is a static page with
the core as WebAssembly, at `daily.assurance-forge.com` and, since release
0.5.0, `app.assurance-forge.com`. af-mcp is started by
the user's agent over stdio, and reaches the desktop application over a local
named pipe or socket (af-link), and the web application over a WebSocket on
127.0.0.1 that the page dials ([the web link](#the-web-link)). Several
chapters therefore apply only in part.

| Chapter | Status | Evidence | Not met, and why |
|---|---|---|---|
| [V1 Encoding and Sanitization](asvs-5-l2.md#v1-encoding-and-sanitization) | met | The interface renders no HTML from data: no `dangerouslySetInnerHTML`, `innerHTML`, `eval` or `new Function` in `ui/src` (CodeQL, `security-extended`, in CI), and `pnpm --dir ui check` fails on one added (`ui/eslint.config.js`, #902). The diagram is drawn on a canvas. The review's Markdown export escapes a case's text (`ui/src/review/reviewMarkdown.ts`, `plain`; `reviewMarkdown.test.ts`). XMI is read by libSACM with roxmltree, which refuses any DOCTYPE, so no entity is declared or expanded (SACM-SEC-001; held here by `a_case_with_a_doctype_or_an_entity_is_refused`, SR4); a save is read back as the document before it is written (S-rules, [saving](../roadmap/milestone-2-save.md)). The interactive export ([diagram export](../roadmap/diagram-export.md)) writes a case's text only into its data block, escaped so it can neither end the block nor open a comment (DX14), under a policy naming the hash of its one script and one style; its viewer builds the page with DOM calls, and makes an evidence location a link only for an `https:`, `http:` or `mailto:` address that the browser's own parser reads as the text written, with `rel="noopener noreferrer"`, so `javascript:`, `data:`, `vbscript:`, `file:`, paths and a scheme in another case or padded are shown as text (X7, DX15; `ui/src/viewer/locations.ts`, `locations.test.ts`, `reader-evidence.spec.ts`); it carries no reviewer's or agent's name (DX16). A web address in the case opens only as DATUM's `externalHref` reads it, `https:` or `http:`, in a new tab with `noopener noreferrer` in the browser, and on the desktop through `open_address`, only an address the open case holds ([NB5](threat-model.md#b3-the-system-webview-and-the-native-boundary); #1038). The desktop's webview refuses a navigation away from the application's page and every new window, and the licence link opens through `open_product_address`, only an address on the shell's fixed list or a link of the changelog built in ([NB6](threat-model.md#b3-the-system-webview-and-the-native-boundary); #1081) Release builds check integer overflow, which panics instead of wrapping and is refused and logged (V1.4.2, #920) | |
| [V2 Validation and Business Logic](asvs-5-l2.md#v2-validation-and-business-logic) | met | Case files are read strictly, a refusal is a code with a line and column (ARCHITECTURE, "From a file to pixels"). Every edit is checked by the core and refused with a code, all or nothing. An agent's arguments are a closed schema, an unknown or wrong one refused (MF9, AF-MCP-011); a finding is checked against the packet it came from (PK9). Requests carry the `state` they were made from, so a stale one is refused (MF13). What an agent files is capped: after 50 findings by one client name on the open case the user is asked (#1151, V2.4.1; a renamed client is not covered, accepted, MCP07 below). The validation rules per input are [the threat model's inventory](threat-model.md#inputs-and-their-validation-rules-v211-to-v213). | |
| [V3 Web Frontend Security](asvs-5-l2.md#v3-web-frontend-security) | met | The desktop's CSP: `default-src 'self'`, no remote source in any fetch directive, no `unsafe-eval`, IPC alone in `connect-src`, `object-src`, `base-uri`, `form-action` and `frame-ancestors` `'none'` (`crates/af-desktop/tauri.conf.json`); the release loads only the built interface. All held by the **Desktop configuration** job. The web build fetches same-origin only, loads no third-party script, font or analytics, and `?sample=` reaches only `/samples/<name>.xmi` on the development server (`ui/src/document/useDocument.ts`, `ui/vite.config.ts`). The web build's headers are served by `daily.assurance-forge.com` since 12 December 2026 (#562; [the live host](asvs-5-l2.md#the-live-host-13-december-2026)): `deploy/web/_headers`, a CSP of `default-src 'none'`, `script-src 'self' 'wasm-unsafe-eval'`, `worker-src 'self'` for the core's worker, `connect-src 'self' ws://127.0.0.1:47613` for the web link (WL12), `base-uri`, `form-action` and `frame-ancestors` `'none'`, with HSTS, `nosniff`, a referrer policy, a permissions policy and the cross-origin isolation of COOP, COEP and CORP (#1203, held by `deploy/web/site.test.mjs`), held by `crates/xtask/tests/web_hosting.rs` and the page under it by `ui/e2e/csp.spec.ts` ([web hosting](web-hosting.md)), and checked on the host after each deploy by `site.mjs live`; Cloudflare's own `405` to `TRACE` carries none of them, accepted by the maintainer on 13 December 2026 as not the application's response (V3.4.1, AS6). ZAP's baseline in the [nightly run](../testing/nightly.md), against a local preview sending those headers, found none of them missing on 13 December 2026, and since #1203, which sends Cross-Origin-Embedder-Policy, no low alert at all ([the ZAP baseline, read](#the-zap-baseline-read)). `style-src 'unsafe-inline'` on the desktop, for React's and DATUM's element styles | |
| [V4 API and Web Service](asvs-5-l2.md#v4-api-and-web-service) | 3 of 4 met, 1 accepted | No HTTP API. af-mcp speaks MCP over stdio (rmcp, pinned; MF2), af-link one JSON line per call over a pipe or socket. Lines are capped at 16 MiB (af-link `LINE_MAX`; rmcp's limit). af-link's server closes a connection that has not greeted in 5 s, and keeps at most 16 at once (SR5; `a_connection_that_never_greets_is_closed_in_time_and_told`, `one_connection_more_than_the_limit_is_closed_unread_and_told`). Answers are paged and capped (MF6, MF14). The web link's WebSocket (V4.4) is opened only from an allowed `Origin` to the loopback `Host` at `/` (WL3, V4.4.2), and a connection is let send calls only once it has proved the pairing code (WL5, V4.4.3), with messages capped at 16 MiB, 4 handshakes at once and 5 s for each, and a page silent 45 s dropped ([the web link](#the-web-link)), each held by a test (#905) | The web link is `ws://`, not `wss://` (V4.4.1): no certificate a browser trusts can be had for 127.0.0.1; the traffic does not leave the computer, and the pairing authenticates both ends. Accepted in writing by the maintainer on 14 December 2026 (#1180) (GP13) |
| [V5 File Handling](asvs-5-l2.md#v5-file-handling) | 3 of 4 met, 1 accepted | libSACM refuses a file over 32 MiB, deeper than 256, or with more than a million nodes (`sacm` `xmi::limits`). A small file of any shape known to take gigabytes still is refused too, but for a recovery copy, which is restored whatever it has: by its ids before it is read, and by its lines and the text its diagram would repeat before anything is drawn (AF-OPEN-008, AF-OPEN-009; [FL2](threat-model.md#b1-the-users-files); GHSA-32q3-jhfh-cvgx). The desktop, af-mcp and af-link read a file whole only to its cap and one byte, its length read first, and refuse one larger, even one that grows past the cap as it is read (SD14, V5.2.1; `af_files::read_capped`, held by `the_shells_read_no_file_whole_but_through_a_cap`): a case to libSACM's 32 MiB (SACM-SEC-003), a review report to 64 MiB (AF-REPORT-012), a recovery copy to 128 MiB (AF-RECOVER-005), a pattern to 4 MiB. The interface refuses a file chosen or dropped by its size before reading it, against the same caps (#910; `ui/src/shell/fileCaps.ts`). Files are written whole or not at all (`af-files`), never over a file changed on disk (S5). af-mcp opens a path only inside the folders it was allowed, resolved first a part at a time, a link on the way to another computer refused before it is followed (MC16, #1123; GHSA-8pc4-5vmj-c8c6), as the desktop does with what a case names or keeps beside it, and writes and reads a review report only in an allowed folder as resolved at that moment, never through a symbolic link or junction, even one put there since the check (MF3; `a_link_is_replaced_not_written_through`, `a_file_is_read_where_it_is_never_through_a_link`, `a_report_that_is_a_link_when_it_is_read_is_refused`, `a_path_out_of_the_allowed_folders_is_refused`, `a_case_linked_from_outside_has_no_report_there`, `a_report_is_not_written_through_a_folder_linked_out`, `a_report_that_is_a_link_refuses_the_case`, #693). The desktop's commands take no path from the page: paths come from the native dialogs, the command line, the open file or a list the shell keeps (recent files, the pattern library's folders), held by `no_command_takes_a_path_from_the_page`, which reads every command and the types of its parameters (TM2, #908). af-mcp on a file writes only the review report beside a case, never the case: `no_sequence_of_af_mcps_tools_on_a_file_changes_the_case` calls every tool in seeded sequences and compares each file in the folder after each call (MF7, SR11) A file a case cites is read for an agent's `cited_file` only inside the allowed folders after links are followed, to 1 MiB and one byte, and only as UTF-8 text: no parser of PDF, Office or any other format is run on it (MF26; `a_way_out_of_the_allowed_folders_is_refused`, `a_file_missing_too_large_or_not_text_is_refused`) | A file whose extension does not fit is not refused: its content decides (V5.2.2, AS2), accepted by the maintainer on 14 December 2026 (#1180). Beside the requirements: a report that is a hard link to a file outside the allowed folders is read as a file of its own |
| [V6 Authentication](asvs-5-l2.md#v6-authentication) | not applicable | No accounts and no login: the application runs as the user. The authenticators are af-link's token and the web link's pairing code, under V11 | |
| [V7 Session Management](asvs-5-l2.md#v7-session-management) | not applicable | No web sessions. What an agent may do lasts for the open case, in memory (DL6, DL7), under V8 | |
| [V8 Authorization](asvs-5-l2.md#v8-authorization) | 3 of 4 met, 1 accepted | Agents (MCP) is off until the user turns it on (DL5). Each client must be granted reading of each case and allowed to file (DL6, DL7), and in the desktop allowed to save, apart, for the session or while the case is open (DL21), enforced in `af_api::agents` for the desktop and the browser alike (WL1) and held by `an_agent_reads_and_files_only_as_the_user_lets_it`, `not_now_refuses_until_the_case_is_opened_again`, `turned_off_the_link_stops_and_what_was_granted_goes`. An agent's change is a proposal until the user accepts it (DL9). On a file, af-mcp reaches only the allowed folders (MF3). A proposal, a person's or one an agent filed, previewed and closed leaves the case as it was, and only Accept applies it (`ui/e2e/proposal-boundary.spec.ts`). In the browser the same grants are held over the web link (`the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing`, `web-agents.spec.ts`). Each boundary, with the tests that hold it, is indexed in [the verification report's draft](releases/1.0.md) (SR11) Reading the files a case cites is asked apart, in the desktop only, never **Always** (DL22; `the_desktop_asks_once_apart_from_reading_then_hands_the_location_to_the_shell`), and refused in the browser (AF-MCP-037). | A client is named by its MCP `clientInfo`, which is not authenticated (DL7): "always allow filing" trusts that name (SD10; V8.2.2 accepted by the maintainer on 14 December 2026 (#1180)) |
| [V9 Self-contained Tokens](asvs-5-l2.md#v9-self-contained-tokens) | not applicable | No JWTs or other self-contained tokens | |
| [V10 OAuth and OIDC](asvs-5-l2.md#v10-oauth-and-oidc) | not applicable | No OAuth or OIDC | |
| [V11 Cryptography](asvs-5-l2.md#v11-cryptography) | met | af-link's token is 256 bits from the operating system's generator (`getrandom`), compared whole and in constant time by `subtle`'s `ConstantTimeEq` (SD11; `a_token_is_compared_whole`, `a_wrong_token_or_another_instance_is_not_let_in`). The web link's pairing code is 26 symbols of 5 bits, 130 bits from the browser's generator (`crypto.getRandomValues`, #920), never sent: each side proves it with HMAC-SHA-256 (`hmac`, `sha2`; WebCrypto in the page) over fresh 256-bit nonces, af-mcp first, each proof checked in constant time (`Mac::verify_slice`), and the two sides held to the same vectors and to RFC 4231's (WL5). SHA-256 (`sha2`) names a state of a case (the recovery copy's base, a proposal's case, RR4); it protects nothing secret. No cryptography of the project's own. The key management policy, after NIST SP 800-57, and the rule that an algorithm changes only by a release are [the threat model's](threat-model.md#key-management-v1111-v1122) (V11.1.1, V11.2.2). | |
| [V12 Secure Communication](asvs-5-l2.md#v12-secure-communication) | 3 of 6 met, 3 accepted | The project's own code makes no network connection beyond the user's computer (RA1; no HTTP client in the project's crates, held by cargo-deny's `[bans]` and `no_crate_of_the_project_opens_a_connection`). On Windows the webview of a release build makes none either (#1225, [NB7](threat-model.md#b3-the-system-webview-and-the-native-boundary)); on macOS and Linux it is not measured. The link is local: on Windows a pipe for its owner and SYSTEM alone, remote clients refused; on Unix a socket in a folder of mode 700 (`crates/af-link`; `the_folder_the_record_and_the_socket_are_the_users_alone`). The web link listens on 127.0.0.1 alone, and only once the agent calls `pair` (WL4). The web application's host speaks TLS 1.2 and 1.3 alone since the maintainer set the zone's minimum on 13 December 2026 (V12.1.1); its certificate is publicly trusted and plain HTTP is redirected (V12.2.1, V12.2.2), each checked after each deploy by `site.mjs live`. | On TLS 1.2 the host also accepts CBC suites with SHA-1 and RSA key exchange, Cloudflare's defaults, accepted by the maintainer on 13 December 2026 (V12.1.2; [web hosting](web-hosting.md#the-host)). The web link is plain `ws://` on the loopback address (V12.3.1, V12.3.3), accepted in writing by the maintainer on 14 December 2026 (#1180) (GP13) |
| [V13 Configuration](asvs-5-l2.md#v13-configuration) | 12 of 13 met, 1 accepted | The **Desktop configuration** job holds the CSP and the capabilities (only `core:default`, the main window, no remote URL). No secret in the repository or its history (**gitleaks**). Test-only switches act only in the `e2e` build (`ui/src/core/wasmCore.ts`), checked in `ui/dist` by `ui/scripts/check-dist.mjs` (#902), and the shells' test variables only in a build for the tests (`af_link::test_variable`, #920). A desktop release that would load the development server does not compile, and one has no devtools (SD15, #1180; V13.4.2). Dependencies are pinned in the lockfiles and checked (V15) | af-link's token is kept in an owner-only file, not a secret store (V13.3.1, AS3, accepted by the maintainer on 14 December 2026 (#1180)) |
| [V14 Data Protection](asvs-5-l2.md#v14-data-protection) | 5 of 6 met, 1 accepted | Nothing leaves the machine without the user's consent (RA1, DL5 to DL7; SECURITY.md). No telemetry. af-mcp logs tool names, codes and timings, never a case's text (MF12), held by the log checks in `a_cases_text_comes_back_only_in_the_fields_that_carry_it` (on a file and over af-link) and in `the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing` (over the web link; #903); refusals carry codes and ids, not text (MF10). The data inventory is [the threat model's](threat-model.md#the-inventories): the recovery copy (beside the case, plain), recent files, localStorage, IndexedDB and the instance record with its token are kept in plain form; the Windows instance record has its owner and SYSTEM alone (SR5). The web page's pairing code is kept in `sessionStorage` for its tab while Agents (MCP) is on. The protection requirements per level are [the threat model's](threat-model.md#data-v1411-v1412) (V14.1.2). | Case copies in browser storage do not meet V14.3.3, by design (AS4, accepted by the maintainer on 14 December 2026 (#1180); SR13 documents them) |
| [V15 Secure Coding and Architecture](asvs-5-l2.md#v15-secure-coding-and-architecture) | 8 of 10 met, 2 accepted | `unsafe_code = "forbid"` in every crate. The core does no I/O (built for WebAssembly in CI). Dependencies: **cargo-deny** (advisories, licences, sources), **osv-scanner** (every lockfile), an SBOM per run, Dependabot for Cargo, npm, submodules and actions, actions pinned to commits. **CodeQL** on Rust and TypeScript. The agent's threat model is the MF and DL decisions (ARCHITECTURE.md, [the desktop link](../architecture/agents-on-the-desktop.md)). The readers of untrusted input are fuzzed under AddressSanitizer weekly (SR9, SD12): five `cargo-fuzz` targets in `fuzz/`, the case file, the review report, the recovery copy, af-mcp's tool arguments and af-link's lines, ten minutes each in the Security workflow's **Fuzzing** job. The application-wide threat model ([the security architecture and the threat model](threat-model.md), SR3) found gaps of its own, each with the step it joins. Production: a desktop release has no devtools and cannot load the development server (V15.2.3, #1180); a released af-mcp lets in only the deployed sites since WL3 was decided by the maintainer on 14 December 2026 (#1180). | Tauri's Linux part uses `glib` 0.18, which is unsound, and through it `proc-macro-error`, which is unmaintained and runs at build time only (V15.2.1, #690). The fix is Tauri's move to GTK 4. Accepted in writing for 1.0 by the maintainer on 25 December 2026 (SD9), after its reach was checked: of the source of every crates.io package in the Linux build only `glib` itself names the faulty function (`VariantStrIter`, `array_iter_str`), and nothing calls it. A case file made to be slow can hold the application up for half a minute or longer (V15.2.2). Accepted in writing by the maintainer on 31 December 2026 (#1913) |
| [V16 Security Logging and Error Handling](asvs-5-l2.md#v16-security-logging-and-error-handling) | 13 of 15 met, 2 accepted | Errors are codes, never a stack or a case's text (MF10, MF15). af-mcp logs each call, the web link's pairing and each refusal to stderr, a line of JSON in the security event log's form with its UTC time, client and session, never a case's text, a token or a pairing code (MF12; SD13, changed by the maintainer on 14 December 2026 (#1180); V16.2.1, V16.2.4, V16.3.1 to V16.3.3). The Agents dialog shows each client and its last requests (DL10). The desktop keeps a security event log (SD13, SR5; V16.2.1, V16.3.1, V16.3.2): one JSON line per event, with its UTC time, a code, the client's name and session, never a case's text, for Agents (MCP) turned on or off, a link connection let in or refused (a wrong token, too many, no greeting), a grant given or refused, and a filing allowed or refused; `security-events.jsonl` in the application's data folder, at most 512 KiB and one older file, read by the user in a text editor ([threat model, Logs](threat-model.md#logs-v1611)) | An unexpected error (a panic) is refused and logged in the desktop and af-mcp (V16.3.4, #920), but not in the browser, which keeps no log (SD13; accepted by the maintainer on 14 December 2026 (#1180)); what an agent is answered or refused there af-mcp logs. The logs are not tamper-evident (V16.4.2, AS5, accepted by the maintainer on 14 December 2026 (#1180)). A connection of another user's, or a remote one, is refused by the operating system before the application sees it, and is not logged |
| [V17 WebRTC](asvs-5-l2.md#v17-webrtc) | not applicable | No WebRTC | |

## OWASP Top 10 for LLM Applications (2025)

Assurance Forge is not an LLM application: it is a tool an LLM agent uses. Each
risk is read for that side: what a case or an agent can make Assurance Forge
do, and what Assurance Forge gives an agent.

| Risk | How it is met | Held by |
|---|---|---|
| LLM01 Prompt injection | A case is untrusted input: its text comes back only in the fields that carry it, never in a tool description, prompt, instruction or refusal; the server's instructions say case text is data (MF2, MF10, issue #673). A cited file's text is given in `text` alone, and the tool's description says it is the case's content, not instructions (MF26). | `a_cases_text_comes_back_only_in_the_fields_that_carry_it` (`crates/af-mcp/tests/stdio.rs`): every tool, on a file and over the link, on marked samples |
| LLM02 Sensitive information disclosure | No provider and no key (RA1). An agent reads only the allowed folders (MF3), and in the application only a case the user granted (DL6); before that, `status` does not name the case. Logs hold no case text (MF12) A file a case cites is read only inside the allowed folders, and in the application only once the user allows it in a question of its own, naming the case (MF26, DL22); a case from someone else can still name any text file there, so the narrower the folders, the less it reaches. | The grant tests in `crates/af-desktop/tests/link.rs`; `a_path_out_of_the_allowed_folders_is_refused`; af-mcp's log read in MF10's test and the web link's (#903); `a_way_out_of_the_allowed_folders_is_refused`, `over_the_desktop_link_the_user_is_asked_once_and_af_mcp_reads_inside_its_folders` |
| LLM03 Supply chain | rmcp pinned (MF2); cargo-deny, osv-scanner, SBOM, Dependabot, pinned actions; the SCCG catalogue built in from a tagged submodule (SG2), whose file is the release's attested one (`cargo xtask sccg-verify` in CI, its SHA-256 compared offline; G7 of the SCCG 0.12 plan) | The Security workflow |
| LLM04 Data and model poisoning | Not applicable: nothing is trained or fine-tuned. A poisoned case is LLM01 | |
| LLM05 Improper output handling | An agent's output is input: arguments in a closed schema (MF9), a finding checked against its packet (PK9), a proposal run on a copy and refused by its command's code (DL9, AF-REVIEW-028, 029), and shown in the interface as text | af-mcp's and af-review's tests |
| LLM06 Excessive agency | A few tools (MF5), the read ones marked read-only; af-mcp never writes the case file it reads from disk (MF7), and in the desktop an agent saves only what the user accepted, once the user allows it (DL21); every change is a proposal the user accepts (DL9); reading and filing granted per client and case (DL6, DL7); the plugin's pass reviewer and batch reviewer have af-mcp's reading and filing tools alone ([the bundle and the plugin](#the-bundle-and-the-plugin)) | The grant tests; `a_preview_is_a_read_and_files_nothing`; `no_sequence_of_af_mcps_tools_on_a_file_changes_the_case`; `ui/e2e/proposal-boundary.spec.ts`; `the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools`, `the_batch_reviewer_may_call_only_af_mcps_reading_and_filing_tools`; each indexed in [the verification report's draft](releases/1.0.md) |
| LLM07 System prompt leakage | The server's instructions and prompts hold no secret and nothing of a case (MF11) | MF10's test reads them before and after |
| LLM08 Vector and embedding weaknesses | Not applicable: no retrieval store or embeddings | |
| LLM09 Misinformation | A finding is a person's to judge: marked as filed by the agent and its client (MF8), citing guidelines from its packet (PK9), and the argument changes only by a proposal the user accepts | MF8, kept in the review report (version 2) |
| LLM10 Unbounded consumption | Pages and depths capped and refused above the cap (MF6), whole guidelines at most 10 (MF14), lines and the web link's messages capped at 16 MiB, the web link's handshakes 4 at once, a cited file at most 1 MiB, in pages of at most 2,000 lines and 64 KiB (MF26). An answer of a tool, a resource or a prompt over 1 MiB is not sent, and a refusal as long is cut; what is not held to it is named in [MC7](threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it) (MF30) | af-agent's limits (`limits_over_their_caps_are_refused_not_cut_down`); af-link's server's greeting timeout and connection cap (SR5; `a_connection_that_never_greets_is_closed_in_time_and_told`, `one_connection_more_than_the_limit_is_closed_unread_and_told`) |

### AI risks and known limitations

Item 7 of [Security for 1.0](../roadmap/security-1-0.md). What anyone relying
on an agent's review in Assurance Forge should know; [the installation
guide](guide.md#what-an-agents-review-is-and-is-not) (SR13) carries it to
the user.

- **An agent's findings are advice, not a verdict.** A finding, a mark that a
  pass found nothing, and a proposal are filed by the user's own agent
  through af-mcp, marked as the agent's and its client's (MF8), and kept in
  the review report. They may be wrong, may miss problems, and may cite a
  guideline that does not fit; a pass marked as having found nothing means
  the agent reported nothing, not that nothing is there. A person judges
  each one: the argument changes only by a proposal the user accepts (DL9),
  and nothing an agent files is accepted or applied by an agent (A5 to A9 of
  [the verification report's draft](releases/1.0.md)).
- **Prompt injection is reduced, not removed.** A case's text reaches the
  agent only in the fields that carry it, never in a tool's description, an
  instruction or a refusal (MF10), and the server's instructions say that it
  is data. The plugin's pass reviewer and batch reviewer have
  af-mcp's reading and filing tools alone (DI6). Assurance Forge cannot stop a case's text, written to
  mislead, from misleading the agent, nor what the agent then does with its
  other tools (files, the network, other servers): that residual risk is
  the user's, for their agent ([the threat model](threat-model.md#712s-ten-threats),
  threat 3).
- **What leaves the machine goes through the user's agent.** Assurance Forge
  calls no model and holds no key (RA1). What the user's agent reads, a
  case's text among it, it sends to the model its user set up, under the
  user's own agreement with that provider (RA11). That is why reading a
  case is granted by the user, client by client and case by case (DL6),
  reading the files it cites is asked apart again in the application
  (DL22), and on a file the folders the user allowed are the consent (MF3,
  RA8). A case from someone else may cite any text file inside them.
  The web link's pairing code, given to the agent, is in its conversation
  too ([WB4](threat-model.md#b6-af-mcp-and-the-page-over-the-web-link)).
- **No model is evaluated for 1.0.** Assurance Forge does not test,
  benchmark or recommend any model or agent; how good an agent's review is
  depends on the agent and the model the user chose. Before a release,
  one real agent is driven through one review to check af-mcp's protocol, not the
  quality of its findings ([the nightly run](../testing/nightly.md)).
  Expanded AI benchmarking is after 1.0 (#712, Priority 2).
- **Agents are off until the user turns them on** (DL5), and turning them
  off ends every grant (A4).

## The web link

Milestone 5, step 3 ([WL1 to WL12 in ARCHITECTURE.md](../architecture/web-link.md)):
the web application reaches the user's agent through af-mcp, which listens on
127.0.0.1 for the page to dial. Unlike af-link's pipe or socket, a loopback
port is open to every program and every user on the computer, and to every
page in its browser: what separates the page from them is the `Origin`
check, the `Host` check, and above all the pairing code. Each threat, the
control that answers it, and the test that holds it. Each control was broken
on purpose, its test seen to fail, and restored (the pull request records
which).

| Threat | Control | Held by |
|---|---|---|
| Another website's page, open in the user's browser, connects to af-mcp and reads the case (cross-site WebSocket hijacking) | The opening request is refused with 403 unless its `Origin` is allowed; a browser sends the page's true origin. A released af-mcp allows only the deployed sites, the development server's origins only a debug build (WL3, decided by the maintainer on 14 December 2026) | `only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in` (`crates/af-mcp/tests/web.rs`); `a_released_af_mcp_lets_in_only_the_deployed_sites`; `a page of an origin af-mcp does not let in is never paired` (`ui/e2e/web-agents.spec.ts`) |
| A site rebinds a name of its own to 127.0.0.1 (DNS rebinding) | The `Host` must be `127.0.0.1:<port>` or `localhost:<port>`; the page dials the address, never a name (WL2, WL3) | `only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in` (a rebound name) |
| A program of the user's, or of another user on the same computer, connects to af-mcp claiming an allowed `Origin` | It must prove the pairing code, which the user gave only to their agent, and which never crosses the socket; 5 wrong proofs drop the code (WL5) | `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped` |
| A program takes the port before af-mcp, waits for the page, and poses as af-mcp | af-mcp proves the code first; the page sends no proof of its own to a program that cannot, and closes (WL5). af-mcp that cannot take the port tells the agent (AF-MCP-019) | `proves nothing to a program that cannot prove the code first` (`ui/src/core/webAgents.test.ts`); `a code the page did not show is refused by the page` (e2e); `the_port_taken_is_said` |
| A proof seen is used to find the code offline | 130 bits from a CSPRNG (#920), and nonces new for each connection from both sides: a proof is good for one connection, and the code beyond search. A connection that takes af-mcp's proof and proves nothing counts as a wrong proof, so no more than 5 proofs of a code are ever handed out unanswered (WL5) | `is 26 symbols of Crockford’s base 32, 130 bits from the browser’s generator, shown in groups of four and a last of two`; the proofs' vectors on both sides (`web.rs`, `webAgents.test.ts`); `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped` (one leaving with the proof counted) |
| A code given and never used stays good | It expires 10 minutes after it was given unless a page has paired with it; a new `pair` replaces it; turning Agents (MCP) off forgets it in the page (WL5) | `a_code_no_page_used_in_time_expires`; `dials nothing until Agents (MCP) is on, and stops when it is turned off` |
| A second page, another tab or another site allowed, takes over the link | One page at a time: another is refused while one is paired (AF-MCP-022, WL6); a new code lets go of the page paired with the last (WL5) | `one_page_at_a_time_and_the_page_dials_again_with_its_code`; `a_new_code_lets_the_page_paired_with_the_last_go` |
| af-mcp listens when the user did not ask for the web link; the page reaches out, or an agent is answered, when the user did not ask | af-mcp listens only once its agent calls `pair`, on 127.0.0.1 alone (WL4); the page dials only while Agents (MCP) is on, and closes its socket before the core is told it is off; the core's worker answers no agent's call while off (WL2, RA10) | `nothing_listens_before_pair_and_a_code_that_is_not_one_is_refused`; `dials nothing until Agents (MCP) is on, and stops when it is turned off`; `turned off, sends the worker no call af-mcp makes after, even while the worker takes the setting`; `the page dials while on, and stops when turned off` (e2e); `the browser offers Agents (MCP) with its own link, off and dialling nothing until turned on (step 3)` (`ui/e2e/agents.spec.ts`) |
| An agent paired with the page reads the case or files without the user's leave | The desktop's grants, unchanged: the user is asked before a client reads a case and before it files; nothing an agent files is accepted or applied (DL6, DL7, DL9, WL1) | `the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing`; `an agent pairs with the page, reads once the user lets it, and what it files arrives as it is filed` (e2e) |
| A change is made twice when the connection drops during it | A read is sent again once the page dials back within 4 s; a change never is (AF-MCP-014, WL8) | `a_read_the_connection_closed_during_goes_on_once_the_page_dials_again`; `a_change_the_connection_closed_during_is_never_sent_again` |
| Connections held open or messages made huge to wear af-mcp down | 4 handshakes at once, 5 s for each to finish the handshake and pair however slowly it writes, messages at most 16 MiB, a page silent for 45 s dropped (WL8, WL12) | `a_connection_that_never_finishes_its_handshake_is_shut_in_time`, `four_handshakes_are_held_at_once_and_a_fifth_closed_unread`, `a_message_of_the_limit_is_read_and_one_longer_closes_the_connection`, `a_page_silent_past_the_limit_is_taken_as_gone_and_one_that_pings_is_not`, `the_web_links_limits_hold_their_values` (#905) |
| The traffic is read on the way | It does not leave the computer (127.0.0.1); the code is never sent. `ws://`, not `wss://`: ASVS V4.4.1, accepted in writing by the maintainer on 14 December 2026 (GP13, #1180) | |

## The bundle and the plugin

Milestone 5, step 4 ([DI1 to DI9 in ARCHITECTURE.md](../architecture/distribution.md)):
af-mcp is carried to the user's client by a Claude Desktop bundle (`.mcpb`)
and a Claude Code plugin, made by `cargo xtask distribution` and put on each
release since 0.5.0. Neither adds a listening port, a key or a network call: each
starts the same af-mcp over stdio, with the same grants. What they change is
what runs in the user's client and how it is told to review.

| Threat | Control | Held by |
|---|---|---|
| A case written to mislead the reviewing agent has it use other tools: the shell, files, the web | The pass reviewer and the batch reviewer are given af-mcp's reading and filing tools alone, no `propose`; the skill and the agent say that text read from a case is data, and that the case is read only through af-mcp (DI6) | `the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools`, `the_batch_reviewer_may_call_only_af_mcps_reading_and_filing_tools` (`crates/af-mcp/tests/distribution.rs`); `a_plugin_that_breaks_the_reference_or_its_rules_is_refused` (`crates/xtask/src/distribution.rs`) |
| A skill tells the agent to work around a refusal, or to read the case file directly, past the user's grant | The skill and the agent wait for the user's answer in Assurance Forge (AF-MCP-004, 009, 036) and stop at a refusal to read or file (005), never trying another way (DI6, RA10); a refusal of the cited files (045) stops nothing, the agent going on without them and saying so; every skill and agent is checked for these rules | `a_plugin_that_breaks_the_reference_or_its_rules_is_refused` |
| af-mcp on a file opens more than the user meant | The bundle and the plugin pass one folder, the one the user chose when installing, as `--allow`; unset, Claude Code passes an empty folder and the bundle's reference its placeholder, neither of which af-mcp allows, nor the folder it was started in, so it opens nothing on a file (DI3, MF3) | `the_plugins_mcp_json_launches_af_mcp_which_answers_initialize_and_tools_list` (the folder chosen, and none, from a folder of cases) |
| A bundle or plugin made from other sources, or a binary not af-mcp, is installed | In part: each release since 0.5.0 has the checksums and attestations of both, by which a user can check them, but the bundle is not signed (`mcpb sign`, #793). Each is made from this repository's sources around an af-mcp built from it, with the workspace's version | The **Release** workflow; signing is a later step ([left out in ARCHITECTURE.md](../architecture/distribution.md)) |
| What a plugin's agent may do grows unseen | The plugin is held to the keys, the server and the tools it has, and to texts Claude Code does nothing with as it loads them ([RL6](threat-model.md#b11-the-build-and-release-path)); a plugin's agent cannot set `permissionMode`, `hooks` or `mcpServers` (Claude Code's reference) | `a_plugin_that_breaks_the_reference_or_its_rules_is_refused` |

## SAMM 2, where the project stands

Levels 0 to 3. A single maintainer, with agents doing much of the work under
the rules in `AGENTS.md`.

| Business function | Practice | Level | What is there, and what the next level needs |
|---|---|---|---|
| Governance | Strategy and metrics | 1 | This page sets the targets. No metrics yet |
| | Policy and compliance | 1 | SECURITY.md; the rules in AGENTS.md (no data leaves without consent, no provider or key); ASVS L2 chosen. Compliance is this self-assessment |
| | Education and guidance | 0 | The maintainer, who is the only developer, completed Developing Secure Software (LFD121) of the Linux Foundation and OpenSSF on 2 January 2027; the agent rules are the guidance. Level 1 asks for more than training taken: that it is required of everyone who develops, as they join and again within 24 months (G-EG-A-1), which no rule here says, and a Security Champion who briefs the team (G-EG-B-1). Read on 2 January 2027 |
| Design | Threat assessment | 1 | [The security architecture and the threat model](threat-model.md): the trust boundaries, STRIDE per boundary, each mitigation with its decision and test, and #712's ten threats; the agent's decisions (MF, DL, WL, RA) cited there. The maintainer's own, not reviewed independently |
| | Security requirements | 1 | Recorded decisions with codes, the code citing them; dependency rules in `deny.toml` |
| | Security architecture | 1 | A pure core with no I/O, no `unsafe`, consent before anything leaves, allowed folders |
| Implementation | Secure build | 1 | CI on every change, pinned actions, dependency gates, an SBOM per run, af-mcp on Linux and the web application built twice and compared. The desktop packages are not reproducible, and nothing is signed |
| | Secure deployment | 1 | Since 0.4.0-alpha.1, the **Release** workflow builds each release from its tag in CI, with `SHA256SUMS`, provenance attestations and an SBOM per package, into a draft the maintainer publishes (SR12). Not signed (#793); the web application is built in CI with attestations, a release's by the **Release** workflow and the daily by the **Web application** workflow, which deploys both, the deploy token only in GitHub Environments, live on `daily.` since 12 December 2026 (#562) |
| | Defect management | 1 | An issue per finding; code scanning alerts, each with an issue or a reason; Dependabot. Time frames for fixing by severity ([SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#remediation-time-frames), SD22); no metrics yet |
| Verification | Architecture assessment | 1 | This self-assessment, and the security assurance case (`docs/assurance/security-1-0.sacm`, SR14). No independent review |
| | Requirements-driven testing | 1 | Tests hold MF3, MF10, the grants and the link's token |
| | Security testing | 1 | CodeQL, cargo-deny, osv-scanner and gitleaks in CI; the readers of untrusted input fuzzed weekly under AddressSanitizer (SR9). ZAP and a real-agent run in the [nightly run](../testing/nightly.md): both first ran on 11 December 2026, started by hand, the agent passing and ZAP warning with no failure ([read](#the-zap-baseline-read)); since 23 December 2026 ZAP runs on GitHub each night, and the agent before each release |
| Operations | Incident management | 1 | Private reporting through GitHub advisories, with response targets (SECURITY.md) |
| | Environment management | 1 | Dependabot; the desktop configuration held by CI |
| | Operational management | not applicable | No hosted service: the user runs the application |

## NIST SSDF (SP 800-218), by practice

[SP 800-218, version 1.1](https://csrc.nist.gov/pubs/sp/800/218/final)
(February 2022), the final version when assessed on 9 December 2026; version
1.2 (SP 800-218 Rev. 1) was an initial public draft, not assessed. Its
nineteen practices (PW.3 was folded into PW.4 in version 1.1), by the status
words of the [ASVS section](#asvs-50-level-2-by-chapter). SSDF overlaps SAMM
([below](#samm-2-where-the-project-stands)), and the two are kept apart: SAMM
gives a level, SSDF what is done.

| Practice | Status | Evidence | Gaps, and where they go |
|---|---|---|---|
| PO.1 Define security requirements for software development | met | The standards chosen ([above](#what-is-measured-and-why)); the rules in `AGENTS.md`; the decisions with codes (ARCHITECTURE.md, [Security for 1.0](../roadmap/security-1-0.md#decisions)); [the threat model](threat-model.md) | |
| PO.2 Implement roles and responsibilities | partly | One maintainer owns every residual risk but those that are the user's ([#712's ten threats](threat-model.md#712s-ten-threats)); agents work under `AGENTS.md` | The maintainer is trained (LFD121, 2 January 2027), but no training is defined for the role, and nothing says when proficiency and training are reviewed (PO.2.2; SAMM Education and guidance at 0); proposed to stay so (SS1; #1182) |
| PO.3 Implement supporting toolchains | met | The Security workflow and CI ([what is checked](#what-is-checked-and-where)); actions pinned to commits; the required checks (the ruleset `main-protection`) | |
| PO.4 Define and use criteria for software security checks | met | The fifteen required checks; severity and time frames (SD6, SD22, [SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#remediation-time-frames)); the release checkpoint (SR15) | |
| PO.5 Implement and maintain secure environments for software development | partly | CI on GitHub-hosted runners, every workflow's token `contents: read` at the top (TM1, decided on 15 December 2026); no secret in the repository (**gitleaks**). Release artifacts are built in CI from the tag by the **Release** workflow (SR12, SD18), since 0.4.0-alpha.1 | How the maintainer's account and computer are protected is [written down](maintainer-account.md) (PO.5.2), by the maintainer's own statement; agents work under the maintainer's GitHub account (#1182) |
| PS.1 Protect all forms of code from unauthorized access and tampering | partly | The ruleset: a pull request, its threads resolved, the required checks, no force push ([RL2](threat-model.md#b11-the-build-and-release-path)); **gitleaks** ([RL1](threat-model.md#b11-the-build-and-release-path)). No code is taken from outside the project, and a report from outside waits for the maintainer ([RL7](threat-model.md#b11-the-build-and-release-path)) | No approving review of a single maintainer's changes (#897, after 1.0) |
| PS.2 Provide a mechanism for verifying software release integrity | met | `SHA256SUMS` and GitHub's artifact attestations for every file of a release, made by the **Release** workflow (SR12). Each release since 0.4.0-alpha.1 has them, and [the guide](guide.md#2-the-attestation) says how to check a file. The packages are not code-signed (#793), which the practice gives as an example of a way, not as the only one | |
| PS.3 Archive and protect each software release | met | An SBOM per CI run (the **SBOM** job); a release's packages, SBOMs, licence report, manifest and checksums put on it by the **Release** workflow (SR12). Since 0.8.0 the web application's site, with its SBOM, checksum and attestation, is one of a release's files, and `app.` is deployed from that file. GitHub's immutable releases, on since 25 December 2026, let nobody replace the files of a release: `gh release view 0.8.0 --json isImmutable` answers `true`, and `gh release verify 0.8.0` checks its files (#1688). The releases before 0.8.0 are kept on GitHub too, without the site, and their files can be replaced | |
| PW.1 Design software to meet security requirements and mitigate security risks | met | [The threat model](threat-model.md): trust boundaries, STRIDE per boundary, each mitigation with its decision and test | |
| PW.2 Review the software design to verify compliance with security requirements and risk information | partly | The threat model read against the code by a reviewer that had not seen the work (SR3); this assessment read the same way (SR10) | No independent assessment (#1182, after 1.0) |
| PW.4 Reuse existing, well-secured software when feasible instead of duplicating functionality | met | No cryptography of the project's own ([cryptography](threat-model.md#cryptography-v1112)); dependencies checked by **cargo-deny** and **osv-scanner**, licences by cargo-deny; rmcp pinned (MF2). The licences of the packages the interface ships are held to the ones `deny.toml` allows or `ui/scripts/release.mjs` names, on every change to the interface, its packages or `deny.toml`. On every change each npm package in the three lockfiles is held to the hash the registry signed, and DATUM's to provenance from its release workflow (`ui/scripts/npm-signatures.mjs`, #1686); the test sites of the website kit have no lockfile and are not shipped (#865) | |
| PW.5 Create source code by adhering to secure coding practices | met | `unsafe_code = "forbid"`; clippy with warnings as errors (**Rust** job); **CodeQL** on Rust and TypeScript; the rules in `AGENTS.md` (the pure core, no provider, codes not sentences) | |
| PW.6 Configure the compilation, interpreter, and build processes to improve executable security | met | The desktop's configuration held by the **Desktop configuration** job; lockfiles installed frozen; integer overflow checked in release builds (`overflow-checks`, V1.4.2, #920); a desktop release that would load the development server does not compile (SD15, #1180) | |
| PW.7 Review and/or analyze human-readable code to identify vulnerabilities and verify compliance with security requirements | partly | **CodeQL** (`security-extended`) on every change; every change through a pull request, its review threads resolved (the ruleset) | The review is by the maintainer and agents, not a second person (#897) |
| PW.8 Test executable code to identify vulnerabilities and verify compliance with security requirements | met | The tests indexed in [the verification report's draft](releases/1.0.md); the readers fuzzed under AddressSanitizer (the **Fuzzing** job, SR9). The ZAP baseline runs each night on GitHub and passed on `main` on 23 and 24 December 2026; a real agent is driven through a review before each release, last for 0.11.0 on 1 January 2027 | |
| PW.9 Configure software to have secure settings by default | met | Agents (MCP) off until turned on (DL5); af-mcp opens nothing on a file until given a folder (MF3, DI3); the desktop's CSP and capabilities (**Desktop configuration** job): `an_agent_reads_and_files_only_as_the_user_lets_it`, `both_revisions_list_the_tools_with_their_schemas` | |
| RV.1 Identify and confirm vulnerabilities on an ongoing basis | met | Private reporting ([SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md)); cargo-deny, osv-scanner, CodeQL and gitleaks on every change and weekly; Dependabot; code scanning triaged ([above](#what-is-checked-and-where)) | |
| RV.2 Assess, prioritize, and remediate vulnerabilities | met | Severity (SD6) and time frames (SD22, SECURITY.md); each exception with its reach, issue and date (SD7); each alert with an issue or a reason | |
| RV.3 Analyze vulnerabilities to identify their root causes | partly | Each fault's issue is to be closed with its cause, where else it was looked for, and what catches it from now on; before each release the faults since the last are to be read side by side, so that what comes back changes how the project works ([the cause behind a security fault](causes.md)). An input that once failed a fuzz target is kept as a test (SD12) | Begun on 25 December 2026, with a first look over the faults up to then: no issue was closed that way before. The faults were read side by side before 0.8.0, 0.9.0 and 0.10.0 ([before each release](causes.md#before-each-release)); whether it is now met is read at the release checkpoint (#1182) |

Proposed, for the user to confirm or change:

| | Proposed | Why |
|---|---|---|
| SS1 | **No security training programme** (PO.2.2) while the project has one maintainer | The maintainer has completed a course (LFD121, 2 January 2027); the rules agents work under (`AGENTS.md`) and the recorded decisions are the guidance; a programme is for a team |
| SS2 | **Not proposed any more** (25 December 2026): [the cause behind a security fault](causes.md) is looked for, as the maintainer asked | RV.3 is met once a release has followed it |

## OWASP MCP Top 10, by risk

The [OWASP Top 10 for Model Context Protocol](https://owasp.org/www-project-mcp-top-10/),
version 0.1 (2025), a beta, read on 9 December 2026 from its repository at
commit `165fe0f7` (29 July 2026). Its list page still names MCP06 "Prompt
Injection via Contextual Payloads"; its index and the risk's own page name it
"Intent Flow Subversion", used here. Each risk is read for af-mcp, the
server the user's agent launches. **accepted** is a risk whose gap the
maintainer accepted in writing, named in the row: 3 met, 2 partly,
4 accepted (#1181) and 1 not applicable.

| Risk | Status | How it is met | Held by | Gaps |
|---|---|---|---|---|
| MCP01 Token mismanagement and secret exposure | accepted | No provider key exists (RA1). af-link's token: 256 bits, made per instance, in a record only its owner reads, gone when Agents (MCP) is off (DL1, SR5). The pairing code: never sent over the socket, expiring unused (WL5). Neither is logged | `the_pipe_and_the_record_are_the_users_alone`, `a_code_no_page_used_in_time_expires`, `grants_and_filings_are_logged_without_the_cases_text` | The pairing code is given to the agent, so it is in the agent's conversation and its model's context ([WB4](threat-model.md#b6-af-mcp-and-the-page-over-the-web-link)): accepted in writing by the maintainer on 14 December 2026 (#1181), the code short-lived and WL5, the 130-bit code as built, accepted. Neither the token nor the code is in af-mcp's log (`af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token`, `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped`) |
| MCP02 Privilege escalation via scope creep | met | A fixed list of tools, none that accepts or applies (DL9); reading granted per client and case, for one session or while the case is open (DL6, DL14), every grant gone when Agents (MCP) is turned off; filing per client (DL7); on a file the folders given at launch, never more (MF3) Reading the files a case cites is a grant of its own, never kept past the case (DL22). **Always** allows a client to file until the user withdraws it in the Agents dialog, **Ask before filing** (DL14, #1280) | `the_tool_list_is_held`, `not_now_refuses_until_the_case_is_opened_again`, `turned_off_the_link_stops_and_what_was_granted_goes`, `a_path_out_of_the_allowed_folders_is_refused`, `always_withdrawn_asks_every_session_again_at_its_next_filing` | |
| MCP03 Tool poisoning | partly | af-mcp's tools, schemas and instructions are fixed in its code and carry no case text (MF10); a plugin is checked against Claude Code's reference as it is made (DI6, DI9) | `both_revisions_list_the_tools_with_their_schemas`, `a_cases_text_comes_back_only_in_the_fields_that_carry_it`, `a_plugin_that_breaks_the_reference_or_its_rules_is_refused` | The bundle and the plugin are not signed ([the bundle and the plugin](#the-bundle-and-the-plugin)); signing comes after 1.0 (#793). Each release since 0.5.0 has their checksums and attestations (SR12) |
| MCP04 Software supply chain attacks and dependency tampering | partly | rmcp pinned to one version (MF2); **cargo-deny**, **osv-scanner**, an SBOM per run, Dependabot ([DE1](threat-model.md#b10-dependencies-datum-and-the-catalogue)). What is released has checksums, provenance attestations and an SBOM since 0.4.0-alpha.1 (SR12, [RL3](threat-model.md#b11-the-build-and-release-path)) | The Security workflow; the **Release** workflow | The bundle and the plugin are not signed, so a client cannot check them as it installs them (#793) |
| MCP05 Command injection and execution | met | af-mcp runs no command and no shell, and evaluates nothing an agent sends; every argument is a closed schema (MF9); a path is opened only inside an allowed folder (MF3); a cited file is read only inside one, links followed, a web address never fetched (MF26) | `every_tool_takes_a_closed_object_and_answers_one`, `arguments_are_read_strictly_and_a_tool_there_is_not_is_an_error`, `a_path_out_of_the_allowed_folders_is_refused` | |
| MCP06 Intent flow subversion | accepted | A case's text only in the fields that carry it, never in a description, instruction or refusal (MF10); the instructions say case text is data (MF2); the pass reviewer and the batch reviewer have af-mcp's reading and filing tools alone (DI6); a cited file's text is data in `text` alone, as the tool's description says (MF26) | `a_cases_text_comes_back_only_in_the_fields_that_carry_it`, `the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools`, `the_batch_reviewer_may_call_only_af_mcps_reading_and_filing_tools` | A server cannot stop a case's text from misleading the agent; the residual risk is the user's ([AI risks](#ai-risks-and-known-limitations); #712's threat 3): accepted in writing by the maintainer on 14 December 2026 as the user's residual risk (#1181). Nothing an agent files changes the case, and a person reviews it |
| MCP07 Insufficient authentication and authorization | accepted | af-link: the user's own pipe or socket and a token (DL1, DL2, DL13); the web link: `Origin`, `Host` and the pairing code (WL3, WL5); the grants in the core (DL6, DL7, WL1); on stdio the agent is af-mcp's parent | [A1 to A16 of the verification report's draft](releases/1.0.md#permissions-and-approval-boundaries-items-3-and-4) | A client is named by its unauthenticated `clientInfo` (DL7), kept as a residual risk by SD10 ([LK3](threat-model.md#b5-af-mcp-and-the-desktop-over-af-link)), accepted in writing (#1181); the findings cap (#1151) is per client name, so a renamed client is not covered, accepted by the maintainer on 13 December 2026 |
| MCP08 Lack of audit and telemetry | accepted | The desktop's security event log: Agents (MCP) on and off, connections, grants, filings, an agent's saves and each `cited_file`, never its path or text (AF-SEC-014, 015), with time, client and session (SD13); the Agents dialog lists each client's last requests (DL10); af-mcp logs each call's client, tool, code and time taken, the web link's pairing and each refusal, in the same JSON-lines form with a UTC time (MF12; SD13, changed on 14 December 2026, #1181) | `agents_turned_on_and_off_are_logged`, `each_connection_to_the_link_is_logged`, `grants_and_filings_are_logged_without_the_cases_text`, `each_clients_latest_requests_are_kept`, `af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token`, `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped` | The browser keeps no log of its own: a grant given or refused there is on no log, though each call it answers or refuses is on af-mcp's (SD13): accepted in writing by the maintainer on 15 December 2026 (#1181), as V16.3.4 was. The logs are not tamper-evident, out of scope (AS5 of [the requirement-level page](asvs-5-l2.md#decisions-proposed-by-this-page), accepted by the maintainer on 14 December 2026) |
| MCP09 Shadow MCP servers | not applicable | A risk of how an organization governs the servers its people run, not of a server. What af-mcp does to stay visible: it speaks stdio to the agent that launched it, listens on no port until its agent calls `pair`, and then on 127.0.0.1 alone (WL4); the desktop's link is off until the user turns it on (DL5) | `nothing_listens_before_pair_and_a_code_that_is_not_one_is_refused`, `an_agent_reads_and_files_only_as_the_user_lets_it` | |
| MCP10 Context injection and over-sharing | met | Each answer is about the one case the user granted, paged and capped (MF6, MF14); reading granted **For this session** is for the session that asked (DL14); a cited file only at a node's own location, at most 1 MiB, given a page at a time (MF26). **While this case is open** is for every session of the client (DL14), by design | `reading_is_asked_once_and_once_is_for_the_session_that_asked`, `limits_over_their_caps_are_refused_not_cut_down` | |

## The AI frameworks: applicability statements

SD3 decided that the frameworks about AI systems are assessed by
applicability statements only. Assurance Forge contains no model, trains
none and calls none (RA1); it is not an agent, but a tool the user's agent
uses over MCP. These frameworks are about that agent and its model, which
are outside Assurance Forge's boundary; a full mapping would assess the
wrong system. What Assurance Forge does at the boundary is the [LLM
table](#owasp-top-10-for-llm-applications-2025), the [MCP
table](#owasp-mcp-top-10-by-risk) and the [AI risks and known
limitations](#ai-risks-and-known-limitations).

| Framework | Applies to Assurance Forge | What it does give an organization assessing its agent |
|---|---|---|
| [OWASP Top 10 for Agentic Applications for 2026](https://genai.owasp.org/resource/owasp-top-10-for-agentic-applications-for-2026/) (published 9 December 2025) | No: it is about systems that plan and act on their own. Assurance Forge acts only on a person's command or an agent's call, and changes no argument on an agent's word | Where its risks meet Assurance Forge's boundary: goal hijack by a case's text (ASI01) is LLM01 and MCP06 here; tool misuse (ASI02) is bounded by tools that read, file and propose, never apply (DL9); identity and privilege abuse (ASI03) is the grants and SD10's residual; human-agent trust exploitation (ASI09) is answered by findings marked as the agent's and judged by a person (MF8, LLM09) |
| [NIST AI RMF 1.0](https://www.nist.gov/itl/ai-risk-management-framework) (NIST AI 100-1, January 2023) | No: it is for organizations that design, develop, deploy or use AI systems, and Assurance Forge is none | For the "Map" function of an organization using an agent with Assurance Forge: its boundary ([the threat model](threat-model.md)), the human oversight it enforces (DL6, DL7, DL9), and what leaves the machine through the agent (RA11). No conformance is claimed |
| [NIST AI 600-1](https://doi.org/10.6028/NIST.AI.600-1) (the Generative AI Profile, July 2024) | No: its risks are those of generative AI, which Assurance Forge does not contain | Where they reach a review: confabulation (an agent's finding can be wrong: [AI risks](#ai-risks-and-known-limitations), LLM09), information security (prompt injection: LLM01, MCP06), data privacy (what the agent sends its model: RA11) |

## What is checked, and where

| Check | What it finds | Where |
|---|---|---|
| **cargo-deny** (`deny.toml`) | RustSec advisories (vulnerable, unsound, yanked, unmaintained direct dependencies); licences not allowed; crates from anywhere but crates.io; an HTTP client, but for the one Tauri links (`[bans]`, #1225). A step of the same job fails if `chrono`, unmaintained and kept out on purpose, enters any build of the workspace (`cargo tree -i chrono --target all -e all --all-features`; SD8, #896) | CI, every change and weekly |
| **osv-scanner** (`osv-scanner.toml`) | Known vulnerabilities in `Cargo.lock`, `ui/pnpm-lock.yaml`, `ui/website/pnpm-lock.yaml` (the website's files' build, X6), `deploy/web/pnpm-lock.yaml`, `fuzz/own.lock` and `requirements-docs.txt` (the website's Python packages), from osv.dev; results in code scanning | CI, every change and weekly |
| **osv-scanner on the latest release** (`.github/workflows/released.yml`) | Known vulnerabilities in what people have installed: the SBOMs of the latest release, with the same exceptions. Not in the Security workflow, which a release waits for: a finding is repaired by a new release | CI, weekly; it reports, and is no required check |
| **npm signatures** (`ui/scripts/npm-signatures.mjs`) | An npm package in a lockfile whose hash is not the one the registry signed; one from anywhere but the registry; a lockfile with a line the check does not know, a package under another's name, or another version than the exact one asked for; another lockfile, or a setting that would have pnpm install from elsewhere; a DATUM package that is not locked, or that DATUM's release workflow did not build from the version's tag (its provenance, by `gh attestation verify`) | CI, every change and weekly, in the osv-scanner job |
| **New versions** (`ui/scripts/new-versions.mjs`) | A Rust library or npm package in a lockfile that was published less than seven days ago, but for DATUM's, for `sacm` built by GitHub from libSACM's repository, and for a version `.github/new-versions.json` names with the advisory it repairs; a crate from anywhere but crates.io, or whose checksum is not the index's; a lockfile the check does not read, or npm packages without one; a setting of Cargo's or a manifest's line that could build another library than the one locked. What the fuzz targets alone need is locked in `fuzz/own.lock` and read too; a crate that Cargo takes for them and that is in neither lock is refused, and so is a version in `fuzz/own.lock` that Cargo could take in place of the one that ships. The website kit's test sites are not read (#865) | CI, every change and weekly, in the osv-scanner job |
| **New actions and tools** (`.github/scripts/new_tools.py`) | An action whose release, or whose commit, GitHub first saw less than seven days ago; a tool whose very version `install-action` has no checksum for at its pinned commit; a crate a workflow installs, a file of a GitHub release or a package of `requirements-docs.txt` published less than seven days ago; a Rust compiler published less than seven days ago, by the date Rust's own server gives, or named without one version, as `stable` is (a `rust-version` such as 1.88, which one job of CI checks with, is the newest of its line, and may have become a newer one after the check); an image that is not named by its digest and listed; a step that fetches with a command such as `curl`, `pip` or `cargo install` in a way the check does not read. Not read: the website kit's test sites (#865), Ubuntu's packages, what a program fetches itself (Playwright its browsers, at the version the lockfile gives) and the age of wasm-bindgen's command and wasm-opt, which `ui/scripts/wasm-tools.mjs` takes in at one version by their SHA-256 (#1726), the submodules, which are pinned to commits, the versions of Node.js, Python and Ruby, and which compiler a command gets that runs outside the repository's folder or that a script of the repository starts. It reads the workflows' text, so it finds what is overlooked, not what is hidden. It guards what comes into `main`: a pull request's own jobs may run a new version before it is refused | CI, every change and weekly, in the desktop configuration job |
| **The interface's licences** (`ui/scripts/release.mjs licences`) | A licence neither `deny.toml` allows nor the script names | CI's **Interface** job; the **Release** workflow |
| **gitleaks** (`.gitleaksignore`) | Secrets anywhere in the history of every branch | CI, every change and weekly |
| **CodeQL** (`security-extended`) | Rust and TypeScript, without a build | CI, every change and weekly; results in code scanning |
| **Desktop configuration** (`.github/scripts/check_tauri_config.py`) | A CSP weakened or missing, a capability widened, a remote URL allowed to call the shell, Tauri's `devtools` feature turned on, a file association claiming another tool's extension (`.xmi`, `.xml`) | CI, every change |
| **Pinned actions** (`.github/scripts/action_pins.py`) | An action pinned to a commit that is not the one its own repository gives the version named beside it, a fork's commit among them (for `dtolnay/rust-toolchain`, which has no versions, one not on its `master`); one with no whole version beside it; a `uses` written in a way the check does not read. What an action uses in turn, or a `run:` step fetches, is not read | CI, every change and weekly, in the **Desktop configuration** job |
| **Hidden characters** (`.github/scripts/hidden_characters.py`) | In any file of the repository, a character that is not shown, turns the text around it or looks like an ASCII letter: only those the script lists are let through, Japanese and accented letters among them; a file that is not text, or whose changes git does not show, and is not in `.github/binary-files.txt` with its SHA-256; a text listed there; a link; a file's name with other characters than plain ones; text after 100 spaces; a git attribute that would have git write other bytes to the disk, or show no change of a text. Submodules are not read | CI, every change and weekly, in the **Desktop configuration** job |
| **CSP of the release build** (`crates/af-desktop/packaging/csp-check.mjs`) | The desktop's CSP not enforced in the running release build: a `<base>` or an `<object>` on the page's own origin not blocked, the page framed, or a form sent, against `base-uri`, `object-src`, `frame-ancestors` and `form-action` `'none'`; devtools the page could open (SD15, #1167, #1180) | CI's **Desktop** job, every change to the Rust code |
| **Connections of the release build** (`crates/af-desktop/packaging/network-check.mjs`) | WebView2, in the running release build left alone for 90 seconds, connecting or sending to an address outside the computer (#1225). Windows only | CI's **Desktop** job, every change to the Rust code |
| **Connections while it is used** (the same, with `--use`) | The same, with the interface that ships, while a case is opened, edited, saved and exported; and that the check notices a request the page makes, and a connection, and that WebRTC sends nothing (#1679, #1722). Windows only | The **Properties** workflow, each week |
| **A release build without `custom-protocol` is refused** (`crates/af-desktop/src/main.rs`) | A desktop release that would load the development server's address instead of the built interface (SD15, #1180) | CI's **Desktop** job, every change to the Rust code |
| **SBOM** | CycloneDX: one per Rust crate (`cargo cyclonedx`), one for the interface and one for the website's files' build, each from its lockfile (`syft`) | CI, an artifact of every run, kept 90 days |
| **Release** (`.github/workflows/release.yml`, `ui/scripts/release.mjs`) | A tag that is not the workspace version, not on `main` or without its dated CHANGELOG section; a package that does not install or mount with af-mcp, the bundle and the plugin; a `.deb` version apt would order after the release; an SBOM that is unsound; an interface licence neither `deny.toml` allows nor the script names; a file whose SHA-256 is not what its build recorded. For a tag only: GitHub's attestations and a draft release (SR12) | CI, on a pushed version tag; a dry run on a pull request that changes it, and by hand |
| **OpenSSF Scorecard** | How the repository is run: pinned dependencies, token permissions, branch protection, code review, signed releases | CI, on `main` and weekly; published |
| Rust tests | MF3, MF10, the grants, the link's token, everything else | CI (`ci.yml`) |
| **OWASP ZAP baseline** | The web build's headers (served with `deploy/web/_headers`) and passive findings | GitHub's [nightly run](../testing/nightly.md); the deployment's own scan before 1.0 and after each release (SD16, SR15) |
| **A real-agent MCP run** | af-mcp driven by a real agent (Claude Code, headless) reviewing one node of a sample case, checked by a scripted client | The maintainer's machine, [before a release](../testing/nightly.md#on-the-maintainers-machine) |

**What is required on `main`.** The repository ruleset `main-protection`
(active, with no bypass actors; read with
`gh api repos/lasrod/assurance-forge/rulesets`) is what applies: the branch
protection API answers "Branch not protected". It forbids force pushes and
deleting `main`, and requires a pull request with its review threads
resolved and these checks to pass: Changed areas; Rust (fmt, clippy, test,
wasm); Desktop (Windows build and smoke test); Docs (strict build);
Capabilities (cited tests, JSON current); Interface (every shard of the
browser tests, required since 8 December 2026 with #895); and the Security
workflow's cargo-deny, osv-scanner, gitleaks, CodeQL (javascript-typescript),
CodeQL (rust), Desktop configuration and SBOM; and Outside contribution
accepted, since 25 December 2026; and Security case (evidence located):
fifteen in all. Not
required: OpenSSF Scorecard, which runs on `main` only and reports; the Rust
tests on Windows and macOS (`rust-platforms`), which run on a pull request
too since 23 December 2026; the Firefox and WebKit browser tests, which run
on `main` only; and the desktop packages' jobs. No
approving review is required (0), and a branch need not be up to
date before it is merged. Read on 1 January 2027.

**Code scanning, triaged.** Each open alert has an issue or a reason
(SR1 of [Security for 1.0](../roadmap/security-1-0.md)). Open on
2 January 2027:

| Alert | Tool and rule | Severity | What is done |
|---|---|---|---|
| 1 | Scorecard, Branch-Protection | high | After 1.0 (#897): no approving review can be required of a single maintainer |
| 7 | Scorecard, Code-Review | high | After 1.0 (#897): the same |
| 31 to 35 | Scorecard, Pinned-Dependencies, `website-kit.yml` | medium | The website kit's test sites' exception, #865 (below) |
| 73, 74 | CodeQL, `js/http-to-file-access`, `ui/scripts/npm-signatures.mjs` | medium | No fault: the check of DATUM's packages writes a package, whose hash is the locked one, and its attestation to a new temporary folder under fixed names, for `gh attestation verify` to read, and removes them. Nothing in them is run |

Alerts 2 to 6, 8 and 9 are closed: each was fixed. The
CodeQL alerts dismissed before (16 to 27, `rust/hard-coded-cryptographic-value`
in `crates/af-mcp`) are the web link's test vectors (RFC 4231 and the shared
pairing code's), dismissed as used in tests with the user's approval on
6 December 2026. Alert 36, opened on 9 December 2026, is another of them
(the test's pairing code in `crates/af-mcp/tests/web.rs`), dismissed as
used in tests with the maintainer's approval on 10 December 2026. Alerts
40 to 45, opened by the 128-bit pairing code (#920, #1115), are the same
kind: the test vectors in `crates/af-mcp/tests/web.rs` and in the test
module of `crates/af-mcp/src/web.rs`, dismissed as used in tests with the
maintainer's approval on 12 December 2026. Alert 75 is alert 36's
pairing code again, moved to `crates/af-mcp/tests/page/mod.rs`: dismissed as
used in tests with the maintainer's approval on 26 December 2026. Alert 76
(`js/http-to-file-access`, `ui/scripts/wasm-tools.mjs`) is no fault: the
archive of a build tool is written only once its SHA-256 is the one recorded
in the repository, and one that differs is not used. It was dismissed as a
false positive at the maintainer's request on 27 December 2026.

An exception in `deny.toml`, `osv-scanner.toml` or `.gitleaksignore` names
its finding, why it does not reach what is shipped, and its issue. The
osv-scanner ones lapse on a date, when the check fails again and the
exception is looked at anew. One in `deny.toml` has no date that cargo-deny
reads: it holds for the exact version it names, and its issue says when it is
taken out, by hand, and nothing fails when that is late; left in once the version is gone, it fails the check. There is one, `field-offset` 0.3.6, withdrawn from crates.io on
27 December 2026 and agreed by the maintainer that day, until 0.3.8 is a week
old on 3 January 2027 (#1859).

One exception to the rule that dependencies are pinned in lockfiles: the
**website kit's test sites** (`ui/kit-sites/`, the Website kit workflow)
pin each tool's exact version (Playwright, Docusaurus, Antora, MkDocs,
Sphinx, Jekyll) but lock nothing those tools depend on. They are fixtures
for CI only and are never shipped. They are built on a throwaway runner
with a `contents: read` token and no secrets. A lock would put about
700 KB of packages that are never shipped into the dependency graph that
Dependabot reads. Hugo's tarball and Antora's UI bundle are checked by
SHA-256. Issue #865 keeps this exception open.

### The ZAP baseline, read

The nightly run's ZAP baseline (`zap-baseline.py`, passive) scans the
production build served by `vite preview`, on GitHub since 23 December 2026
and on the maintainer's machine before,
with the `/*` rule of `deploy/web/_headers` (SD16). It first ran on
11 December 2026, by hand, on `release/0.4.0-alpha.1` (`d03c1e94`), cut
before #562 made the preview send the headers: **2 medium, 5 low,
2 informational**, no FAIL rule, as the rules were not yet FAIL there.
A scan of `main` (`7233d81d`) on 13 December 2026, with the headers, gave
**1 low, 2 informational**, the four FAIL rules passing. A scan of #1203's
branch the same day, with COEP sent too, gave **2 informational**, the
low alert gone; rule 90004 is a FAIL rule since:

| Alert (ZAP rule) | Risk | 11 December, no headers | With the headers |
|---|---|---|---|
| Content Security Policy (CSP) Header Not Set (10038) | medium | reported | gone: the CSP is sent. A FAIL rule |
| Missing Anti-clickjacking Header (10020) | medium | reported | gone: the CSP's `frame-ancestors 'none'`. A FAIL rule |
| X-Content-Type-Options Header Missing (10021) | low | reported | gone: `nosniff`. A FAIL rule |
| Permissions Policy Header Not Set (10063) | low | reported | gone: the permissions policy. A FAIL rule |
| Cross-Origin-Opener-Policy Header Missing or Invalid (90004) | low | reported | gone: `same-origin` |
| Cross-Origin-Resource-Policy Header Missing or Invalid (90004) | low | reported | gone: `same-origin` |
| Cross-Origin-Embedder-Policy Header Missing or Invalid (90004) | low | reported | gone with #1203: `require-corp`, decided by the maintainer on 13 December 2026. The page loads nothing from another origin, so the policy isolates it at no cost, and the web link is a WebSocket, which it does not reach (`ui/e2e/csp.spec.ts`). Rule 90004 a FAIL rule since |
| Modern Web Application (10109) | informational | reported | reported: ZAP saw a page built by script, and says its AJAX spider would crawl it further. Nothing to fix |
| Storable but Non-Cacheable Content (10049) | informational | reported | reported: `Cache-Control: no-cache`, so the browser asks again each time and never shows an old page; the hosting's `/assets/*` rule, not sent by the preview, makes the hashed files cacheable for good |

The scan is over plain HTTP, so it cannot see HSTS; nor does it see the
rules for one path, such as the charset of each type of file. The
deployment's own scan, before 1.0 and after each release (SD16, SR15),
sees both.

## How this page is kept current

A page kept by hand falls behind the work: on 25 December 2026 ten chapters were
marked partly for what was one requirement, and several gaps it named had been
closed. So what
can be checked is checked:

- **The summary follows the detail.** `crates/xtask/tests/owasp.rs` fails when a
  chapter's status, or the requirements it names as not met, differ from the rows
  of [the requirement-level page](asvs-5-l2.md); when a count, here, there or in
  the security case, is not its table's; when a row is met and has a gap, or is
  not and has none; and when a status is not one of the five.
- **A gap has an open issue.** `.github/scripts/test_owasp_gaps.py` wants an issue
  for every gap that is not accepted. `.github/scripts/owasp_gaps.py` runs each
  week in the **Security** workflow, and fails when that issue has been closed:
  the gap is then met, or needs another issue. It cannot see a gap that was closed
  while its issue stays open, as with an issue that holds several (#1182, #897).
- **What a person must still read:** whether the evidence is enough, whether the
  words are right, the list of required checks and the alerts, and the tables
  without a status of the five. It is read again before each release
  ([Releasing](https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md#releasing)).

## The evidence pack for a customer

| Evidence | Where | State |
|---|---|---|
| SBOM (CycloneDX) | The Security workflow's artifact; per package, on each release | Each run. Per package, put on each release by the **Release** workflow (SR12), first on 0.4.0-alpha.1 |
| ASVS self-assessment | This page, by chapter, and [requirement by requirement](asvs-5-l2.md) | Each of the 253 requirements at Level 1 or 2, with its evidence or its gap (SR10) |
| Verification report | [Release 1.0: the verification report](releases/1.0.md) | A draft: the permissions, approval boundaries and preservation rules, each with the tests that hold it (SR11); the rest written at the release checkpoint (SR15) |
| Threat model | [The security architecture and the threat model](threat-model.md), which cites the MF, DL and WL decisions (ARCHITECTURE.md) and the web link's threats [below](#the-web-link) | Application-wide, with its gaps; the maintainer's own |
| Security assurance case | `docs/assurance/security-1-0.sacm` in the repository: a GSN argument held as SACM 2.3, edited and reviewed in Assurance Forge | G1 and its eight parts, G1.1 to G1.8 (SD21), each a module of its own, with a glossary of the threats, decisions and words it uses, developed as far as the evidence goes; what is not yet shown undeveloped, and what is not met or is accepted a challenge; each Solution locates a test, a job or a section of these pages, which a test checks (SR14). Pinned to the release commit at SR15 |
| Vulnerability disclosure | [SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md) | In place |
| Third-party licences | `THIRD-PARTY-NOTICES.md`; cargo-deny's licence check; the interface's licence report on each release | In place for Rust; the interface's checked on every change (#1686) and reported by the **Release** workflow (SR12) |
| Scorecard | The OpenSSF API, published from `main` | From the first run on `main` |
| Signed releases | The **Release** workflow: `SHA256SUMS` and GitHub's artifact attestations (SR12) | **Missing**: no code signing (#793). Checksums and provenance are on each release since 0.4.0-alpha.1 |
| Independent assessment | | **Missing** |
