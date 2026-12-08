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
named pipe or socket (af-link), and the web application over a WebSocket on
127.0.0.1 that the page dials ([the web link](#the-web-link)). Several
chapters therefore apply only in part.

| Chapter | Status | Evidence | Gaps |
|---|---|---|---|
| V1 Encoding and Sanitization | partly | The interface renders no HTML from data: no `dangerouslySetInnerHTML`, `innerHTML`, `eval` or `new Function` in `ui/src` (CodeQL, `security-extended`, in CI). The diagram is drawn on a canvas. The review's Markdown export escapes a case's text (`ui/src/reviewMarkdown.ts`, `plain`; `reviewMarkdown.test.ts`). XMI is read by libSACM with roxmltree, which refuses any DOCTYPE, so no entity is declared or expanded (SACM-SEC-001); a save is read back as the document before it is written (S-rules, [saving](../roadmap/milestone-2-save.md)). The interactive export ([diagram export](../roadmap/diagram-export.md)) writes a case's text only into its data block, escaped so it can neither end the block nor open a comment (DX14), under a policy naming the hash of its one script and one style; its viewer builds the page with DOM calls, and makes an evidence location a link only for an `https:`, `http:` or `mailto:` address that the browser's own parser reads as the text written, with `rel="noopener noreferrer"`, so `javascript:`, `data:`, `vbscript:`, `file:`, paths and a scheme in another case or padded are shown as text (X7, DX15; `ui/src/viewer/locations.ts`, `locations.test.ts`, `reader-evidence.spec.ts`); it carries no reviewer's or agent's name (DX16) | No test in this repository that a DOCTYPE or an entity is refused: libSACM's own tests hold it |
| V2 Validation and Business Logic | partly | Case files are read strictly, a refusal is a code with a line and column (ARCHITECTURE, "From a file to pixels"). Every edit is checked by the core and refused with a code, all or nothing. An agent's arguments are a closed schema, an unknown or wrong one refused (MF9, AF-MCP-011); a finding is checked against the packet it came from (PK9). Requests carry the `state` they were made from, so a stale one is refused (MF13) | The validation rules are recorded per decision, not as one list per input |
| V3 Web Frontend Security | partly | The desktop's CSP: `default-src 'self'`, no remote source in any fetch directive, no `unsafe-eval`, IPC alone in `connect-src` (`crates/af-desktop/tauri.conf.json`); the release loads only the built interface. All held by the **Desktop configuration** job. The web build fetches same-origin only, loads no third-party script, font or analytics, and `?sample=` reaches only `/samples/<name>.xmi` on the development server (`ui/src/useDocument.ts`, `ui/vite.config.ts`) | No CSP or security headers for the web build; it is not deployed, and they must exist first. Its core runs in a same-origin module worker (`ui/src/core/wasm.worker.ts`, P5 of the [responsiveness plan](../roadmap/responsiveness.md)): that CSP needs `worker-src 'self'` for it, nothing wider, beside the `'wasm-unsafe-eval'` the WebAssembly needed on the page already, and `connect-src 'self' ws://127.0.0.1:47613` for the web link (WL12), nothing wider. No ZAP scan result yet: the baseline is scripted in the [nightly run](../testing/nightly.md), whose first run is pending. The desktop's CSP sets no `form-action`, `base-uri` or `frame-ancestors`, which do not fall back to `default-src`. `style-src 'unsafe-inline'` on the desktop, for React's and DATUM's element styles |
| V4 API and Web Service | partly | No HTTP API. af-mcp speaks MCP over stdio (rmcp, pinned; MF2), af-link one JSON line per call over a pipe or socket. Lines are capped at 16 MiB (af-link `LINE_MAX`; rmcp's limit). af-link's server closes a connection that has not greeted in 5 s, and keeps at most 16 at once (SR5; `a_connection_that_never_greets_is_closed_in_time_and_told`, `one_connection_more_than_the_limit_is_closed_unread_and_told`). Answers are paged and capped (MF6, MF14). The web link's WebSocket (V4.4) is opened only from an allowed `Origin` to the loopback `Host` at `/` (WL3, V4.4.2), and a connection is let send calls only once it has proved the pairing code (WL5, V4.4.3), with messages capped at 16 MiB, 4 handshakes at once and 5 s for each, and a page silent 45 s dropped ([the web link](#the-web-link)), each held by a test (#905) | The web link is `ws://`, not `wss://` (V4.4.1): no certificate a browser trusts can be had for 127.0.0.1; the traffic does not leave the computer, and the pairing authenticates both ends |
| V5 File Handling | partly | libSACM refuses a file over 32 MiB, deeper than 256, or with more than a million nodes (`sacm` `xmi::limits`). The desktop, af-mcp and af-link read a file whole only to its cap and one byte, its length read first, and refuse one larger, even one that grows past the cap as it is read (SD14, V5.2.1; `af_files::read_capped`, held by `the_shells_read_no_file_whole_but_through_a_cap`): a case to libSACM's 32 MiB (SACM-SEC-003), a review report to 64 MiB (AF-REPORT-012), a recovery copy to 128 MiB (AF-RECOVER-005), a pattern to 4 MiB. Files are written whole or not at all (`af-files`), never over a file changed on disk (S5). af-mcp opens a path only inside the folders it was allowed, resolved first, and writes and reads a review report only in an allowed folder as resolved at that moment, never through a symbolic link or junction, even one put there since the check (MF3; `a_link_is_replaced_not_written_through`, `a_file_is_read_where_it_is_never_through_a_link`, `a_report_that_is_a_link_when_it_is_read_is_refused`, `a_path_out_of_the_allowed_folders_is_refused`, `a_case_linked_from_outside_has_no_report_there`, `a_report_is_not_written_through_a_folder_linked_out`, `a_report_that_is_a_link_refuses_the_case`, #693). The desktop's commands take no path from the page: paths come from the native dialogs, the command line, the open file or a list the shell keeps (recent files, the pattern library's folders), held by `no_command_takes_a_path_from_the_page`, which reads every command and the types of its parameters (TM2, #908). af-mcp on a file writes only the review report beside a case, never the case: `no_sequence_of_af_mcps_tools_on_a_file_changes_the_case` calls every tool in seeded sequences and compares each file in the folder after each call (MF7, SR11) | A report that is a hard link to a file outside the allowed folders is read as a file of its own |
| V6 Authentication | not applicable | No accounts and no login: the application runs as the user. The authenticators are af-link's token and the web link's pairing code, under V11 | |
| V7 Session Management | not applicable | No web sessions. What an agent may do lasts for the open case, in memory (DL6, DL7), under V8 | |
| V8 Authorization | partly | Agents (MCP) is off until the user turns it on (DL5). Each client must be granted reading of each case and allowed to file (DL6, DL7), enforced in `af_api::agents` for the desktop and the browser alike (WL1) and held by `an_agent_reads_and_files_only_as_the_user_lets_it`, `not_now_refuses_until_the_case_is_opened_again`, `turned_off_the_link_stops_and_what_was_granted_goes`. An agent's change is a proposal until the user accepts it (DL9). On a file, af-mcp reaches only the allowed folders (MF3). A proposal, a person's or one an agent filed, previewed and closed leaves the case as it was, and only Accept applies it (`ui/e2e/proposal-boundary.spec.ts`). In the browser the same grants are held over the web link (`the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing`, `web-agents.spec.ts`). Each boundary, with the tests that hold it, is indexed in [the verification report's draft](releases/1.0.md) (SR11) | A client is named by its MCP `clientInfo`, which is not authenticated (DL7): "always allow filing" trusts that name |
| V9 Self-contained Tokens | not applicable | No JWTs or other self-contained tokens | |
| V10 OAuth and OIDC | not applicable | No OAuth or OIDC | |
| V11 Cryptography | partly | af-link's token is 256 bits from the operating system's generator (`getrandom`), compared whole and in constant time by `subtle`'s `ConstantTimeEq` (SD11; `a_token_is_compared_whole`, `a_wrong_token_or_another_instance_is_not_let_in`). The web link's pairing code is 80 bits from the browser's generator (`crypto.getRandomValues`), never sent: each side proves it with HMAC-SHA-256 (`hmac`, `sha2`; WebCrypto in the page) over fresh 256-bit nonces, af-mcp first, each proof checked in constant time (`Mac::verify_slice`), and the two sides held to the same vectors and to RFC 4231's (WL5). SHA-256 (`sha2`) names a state of a case (the recovery copy's base, a proposal's case, RR4); it protects nothing secret. No cryptography of the project's own | |
| V12 Secure Communication | partly | The application makes no network connection beyond its own computer (RA1; no HTTP client in the project's crates). The link is local: on Windows a pipe for its owner and SYSTEM alone, remote clients refused; on Unix a socket in a folder of mode 700 (`crates/af-link`; `the_folder_the_record_and_the_socket_are_the_users_alone`). The web link listens on 127.0.0.1 alone, and only once the agent calls `pair` (WL4) | TLS for the web application's host, when it is deployed. The web link is plain `ws://` on the loopback address (V4) |
| V13 Configuration | partly | The **Desktop configuration** job holds the CSP and the capabilities (only `core:default`, the main window, no remote URL). No secret in the repository or its history (**gitleaks**). Test-only switches act only in the `e2e` build (`ui/src/core/wasmCore.ts`). Dependencies are pinned in the lockfiles and checked (V15) | A release built without `custom-protocol` loads the development URL. That devtools are off in a release build is Tauri's default, not yet checked |
| V14 Data Protection | partly | Nothing leaves the machine without the user's consent (RA1, DL5 to DL7; SECURITY.md). No telemetry. af-mcp logs tool names, codes and timings, never a case's text (MF12), held by the log checks in `a_cases_text_comes_back_only_in_the_fields_that_carry_it` (on a file and over af-link) and in `the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing` (over the web link; #903); refusals carry codes and ids, not text (MF10) | The data inventory is [the threat model's](threat-model.md#the-inventories): the recovery copy (beside the case, plain), recent files, localStorage, IndexedDB and the instance record with its token are kept in plain form; the Windows instance record has its owner and SYSTEM alone (SR5). The web page's pairing code is kept in `sessionStorage` for its tab while Agents (MCP) is on |
| V15 Secure Coding and Architecture | partly | `unsafe_code = "forbid"` in every crate. The core does no I/O (built for WebAssembly in CI). Dependencies: **cargo-deny** (advisories, licences, sources), **osv-scanner** (every lockfile), an SBOM per run, Dependabot for Cargo, submodules and actions, actions pinned to commits. **CodeQL** on Rust and TypeScript. The agent's threat model is the MF and DL decisions (ARCHITECTURE.md, [the desktop link](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-the-desktop)) | #690. The readers of untrusted input are fuzzed under AddressSanitizer weekly (SR9, SD12): five `cargo-fuzz` targets in `fuzz/`, the case file, the review report, the recovery copy, af-mcp's tool arguments and af-link's lines, ten minutes each in the Security workflow's **Fuzzing** job. The application-wide threat model ([the security architecture and the threat model](threat-model.md), SR3) found gaps of its own, each with the step it joins |
| V16 Security Logging and Error Handling | partly | Errors are codes, never a stack or a case's text (MF10, MF15). af-mcp logs each call to stderr (MF12). The Agents dialog shows each client and its last requests (DL10). The desktop keeps a security event log (SD13, SR5; V16.2.1, V16.3.1, V16.3.2): one JSON line per event, with its UTC time, a code, the client's name and session, never a case's text, for Agents (MCP) turned on or off, a link connection let in or refused (a wrong token, too many, no greeting), a grant given or refused, and a filing allowed or refused; `security-events.jsonl` in the application's data folder, at most 512 KiB and one older file, read by the user in a text editor ([threat model, Logs](threat-model.md#logs-v1611)) | af-mcp logs a web connection refused and a code dropped on stderr, with no time (MF12, as SD13 decides). The web application keeps no log until it has a link (SD13). A connection of another user's, or a remote one, is refused by the operating system before the application sees it, and is not logged |
| V17 WebRTC | not applicable | No WebRTC | |

## OWASP Top 10 for LLM Applications (2025)

Assurance Forge is not an LLM application: it is a tool an LLM agent uses. Each
risk is read for that side: what a case or an agent can make Assurance Forge
do, and what Assurance Forge gives an agent.

| Risk | How it is met | Held by |
|---|---|---|
| LLM01 Prompt injection | A case is untrusted input: its text comes back only in the fields that carry it, never in a tool description, prompt, instruction or refusal; the server's instructions say case text is data (MF2, MF10, issue #673) | `a_cases_text_comes_back_only_in_the_fields_that_carry_it` (`crates/af-mcp/tests/stdio.rs`): every tool, on a file and over the link, on marked samples |
| LLM02 Sensitive information disclosure | No provider and no key (RA1). An agent reads only the allowed folders (MF3), and in the application only a case the user granted (DL6); before that, `status` does not name the case. Logs hold no case text (MF12) | The grant tests in `crates/af-desktop/tests/link.rs`; `a_path_out_of_the_allowed_folders_is_refused`; af-mcp's log read in MF10's test and the web link's (#903) |
| LLM03 Supply chain | rmcp pinned (MF2); cargo-deny, osv-scanner, SBOM, Dependabot, pinned actions; the SCCG catalogue built in from a tagged submodule (SG2) | The Security workflow |
| LLM04 Data and model poisoning | Not applicable: nothing is trained or fine-tuned. A poisoned case is LLM01 | |
| LLM05 Improper output handling | An agent's output is input: arguments in a closed schema (MF9), a finding checked against its packet (PK9), a proposal run on a copy and refused by its command's code (DL9, AF-REVIEW-028, 029), and shown in the interface as text | af-mcp's and af-review's tests |
| LLM06 Excessive agency | A few tools (MF5), the read ones marked read-only; the case file is never written by an agent (MF7); every change is a proposal the user accepts (DL9); reading and filing granted per client and case (DL6, DL7); the plugin's pass reviewer has af-mcp's reading and filing tools alone ([the bundle and the plugin](#the-bundle-and-the-plugin)) | The grant tests; `a_preview_is_a_read_and_files_nothing`; `no_sequence_of_af_mcps_tools_on_a_file_changes_the_case`; `ui/e2e/proposal-boundary.spec.ts`; `the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools`; each indexed in [the verification report's draft](releases/1.0.md) |
| LLM07 System prompt leakage | The server's instructions and prompts hold no secret and nothing of a case (MF11) | MF10's test reads them before and after |
| LLM08 Vector and embedding weaknesses | Not applicable: no retrieval store or embeddings | |
| LLM09 Misinformation | A finding is a person's to judge: marked as filed by the agent and its client (MF8), citing guidelines from its packet (PK9), and the argument changes only by a proposal the user accepts | MF8, kept in the review report (version 2) |
| LLM10 Unbounded consumption | Pages and depths capped and refused above the cap (MF6), whole guidelines at most 10 (MF14), lines and the web link's messages capped at 16 MiB, the web link's handshakes 4 at once | af-agent's limits; af-link's server has no greeting timeout yet (#694) |

## The web link

Milestone 5, step 3 ([WL1 to WL12 in ARCHITECTURE.md](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#the-web-link)):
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
| Another website's page, open in the user's browser, connects to af-mcp and reads the case (cross-site WebSocket hijacking) | The opening request is refused with 403 unless its `Origin` is allowed; a browser sends the page's true origin (WL3) | `only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in` (`crates/af-mcp/tests/web.rs`); `a page of an origin af-mcp does not let in is never paired` (`ui/e2e/web-agents.spec.ts`) |
| A site rebinds a name of its own to 127.0.0.1 (DNS rebinding) | The `Host` must be `127.0.0.1:<port>` or `localhost:<port>`; the page dials the address, never a name (WL2, WL3) | `only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in` (a rebound name) |
| A program of the user's, or of another user on the same computer, connects to af-mcp claiming an allowed `Origin` | It must prove the pairing code, which the user gave only to their agent, and which never crosses the socket; 5 wrong proofs drop the code (WL5) | `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped` |
| A program takes the port before af-mcp, waits for the page, and poses as af-mcp | af-mcp proves the code first; the page sends no proof of its own to a program that cannot, and closes (WL5). af-mcp that cannot take the port tells the agent (AF-MCP-019) | `proves nothing to a program that cannot prove the code first` (`ui/src/core/webAgents.test.ts`); `a code the page did not show is refused by the page` (e2e); `the_port_taken_is_said` |
| A proof seen is used to find the code offline | 80 bits from a CSPRNG, and nonces new for each connection from both sides: a proof is good for one connection, and the code beyond search. A connection that takes af-mcp's proof and proves nothing counts as a wrong proof, so no more than 5 proofs of a code are ever handed out unanswered (WL5) | `is 16 symbols of Crockford’s base 32, shown in four groups`; the proofs' vectors on both sides (`web.rs`, `webAgents.test.ts`); `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped` (one leaving with the proof counted) |
| A code given and never used stays good | It expires 10 minutes after it was given unless a page has paired with it; a new `pair` replaces it; turning Agents (MCP) off forgets it in the page (WL5) | `a_code_no_page_used_in_time_expires`; `dials nothing until Agents (MCP) is on, and stops when it is turned off` |
| A second page, another tab or another site allowed, takes over the link | One page at a time: another is refused while one is paired (AF-MCP-022, WL6); a new code lets go of the page paired with the last (WL5) | `one_page_at_a_time_and_the_page_dials_again_with_its_code`; `a_new_code_lets_the_page_paired_with_the_last_go` |
| af-mcp listens when the user did not ask for the web link; the page reaches out, or an agent is answered, when the user did not ask | af-mcp listens only once its agent calls `pair`, on 127.0.0.1 alone (WL4); the page dials only while Agents (MCP) is on, and closes its socket before the core is told it is off; the core's worker answers no agent's call while off (WL2, RA10) | `nothing_listens_before_pair_and_a_code_that_is_not_one_is_refused`; `dials nothing until Agents (MCP) is on, and stops when it is turned off`; `turned off, sends the worker no call af-mcp makes after, even while the worker takes the setting`; `the page dials while on, and stops when turned off` (e2e); `the browser offers Agents (MCP) with its own link, off and dialling nothing until turned on (step 3)` (`ui/e2e/agents.spec.ts`) |
| An agent paired with the page reads the case or files without the user's leave | The desktop's grants, unchanged: the user is asked before a client reads a case and before it files; nothing an agent files is accepted or applied (DL6, DL7, DL9, WL1) | `the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing`; `an agent pairs with the page, reads once the user lets it, and what it files arrives as it is filed` (e2e) |
| A change is made twice when the connection drops during it | A read is sent again once the page dials back within 4 s; a change never is (AF-MCP-014, WL8) | `a_read_the_connection_closed_during_goes_on_once_the_page_dials_again`; `a_change_the_connection_closed_during_is_never_sent_again` |
| Connections held open or messages made huge to wear af-mcp down | 4 handshakes at once, 5 s for each to finish the handshake and pair however slowly it writes, messages at most 16 MiB, a page silent for 45 s dropped (WL8, WL12) | `a_connection_that_never_finishes_its_handshake_is_shut_in_time`; the other limits are constants in `crates/af-mcp/src/web.rs`, not held by a test |
| The traffic is read on the way | It does not leave the computer (127.0.0.1); the code is never sent. `ws://`, not `wss://`: ASVS V4.4.1 is a gap recorded under V4 | |

## The bundle and the plugin

Milestone 5, step 4 ([DI1 to DI9 in ARCHITECTURE.md](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#distribution)):
af-mcp is carried to the user's client by a Claude Desktop bundle (`.mcpb`)
and a Claude Code plugin, made by `cargo xtask distribution` and not
published yet. Neither adds a listening port, a key or a network call: each
starts the same af-mcp over stdio, with the same grants. What they change is
what runs in the user's client and how it is told to review.

| Threat | Control | Held by |
|---|---|---|
| A case written to mislead the reviewing agent has it use other tools: the shell, files, the web | The pass reviewer is given af-mcp's reading and filing tools alone, no `propose`; the skill and the agent say that text read from a case is data, and that the case is read only through af-mcp (DI6) | `the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools` (`crates/af-mcp/tests/distribution.rs`); `a_plugin_that_breaks_the_reference_or_its_rules_is_refused` (`crates/xtask/src/distribution.rs`) |
| A skill tells the agent to work around a refusal, or to read the case file directly, past the user's grant | The skill and the agent wait for the user's answer in Assurance Forge (AF-MCP-004, 009) and stop at a refusal (005), never trying another way (DI6, RA10); every skill and agent is checked for both rules | `a_plugin_that_breaks_the_reference_or_its_rules_is_refused` |
| af-mcp on a file opens more than the user meant | The bundle and the plugin pass one folder, the one the user chose when installing, as `--allow`; unset, Claude Code passes an empty folder and the bundle's reference its placeholder, neither of which af-mcp allows, nor the folder it was started in, so it opens nothing on a file (DI3, MF3) | `the_plugins_mcp_json_launches_af_mcp_which_answers_initialize_and_tools_list` (the folder chosen, and none, from a folder of cases) |
| A bundle or plugin made from other sources, or a binary not af-mcp, is installed | Not met yet: nothing is published, and the bundle is not signed (`mcpb sign`). Each is made from this repository's sources around an af-mcp built from it, with the workspace's version | Publishing and signing are a later step ([left out in ARCHITECTURE.md](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#distribution)) |
| What a plugin's agent may do grows unseen | A plugin's agent cannot set `permissionMode`, `hooks` or `mcpServers` (Claude Code's reference); the check refuses any key outside the reference and any tool not af-mcp's | `a_plugin_that_breaks_the_reference_or_its_rules_is_refused` |

## SAMM 2, where the project stands

Levels 0 to 3. A single maintainer, with agents doing much of the work under
the rules in `CLAUDE.md`.

| Business function | Practice | Level | What is there, and what the next level needs |
|---|---|---|---|
| Governance | Strategy and metrics | 1 | This page sets the targets. No metrics yet |
| | Policy and compliance | 1 | SECURITY.md; the rules in CLAUDE.md (no data leaves without consent, no provider or key); ASVS L2 chosen. Compliance is this self-assessment |
| | Education and guidance | 0 | No security training; the agent rules are the guidance |
| Design | Threat assessment | 1 | [The security architecture and the threat model](threat-model.md): the trust boundaries, STRIDE per boundary, each mitigation with its decision and test, and #712's ten threats; the agent's decisions (MF, DL, WL, RA) cited there. The maintainer's own, not reviewed independently |
| | Security requirements | 1 | Recorded decisions with codes, the code citing them; dependency rules in `deny.toml` |
| | Security architecture | 1 | A pure core with no I/O, no `unsafe`, consent before anything leaves, allowed folders |
| Implementation | Secure build | 1 | CI on every change, pinned actions, dependency gates, an SBOM per run. Not reproducible, not signed |
| | Secure deployment | 0 | The Rust application has not been released. No signing, checksums or provenance |
| | Defect management | 1 | An issue per finding; code scanning alerts, each with an issue or a reason; Dependabot. Time frames for fixing by severity ([SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#remediation-time-frames), SD22); no metrics yet |
| Verification | Architecture assessment | 1 | This self-assessment. No independent review |
| | Requirements-driven testing | 1 | Tests hold MF3, MF10, the grants and the link's token |
| | Security testing | 1 | CodeQL, cargo-deny, osv-scanner and gitleaks in CI; the readers of untrusted input fuzzed weekly under AddressSanitizer (SR9). ZAP and a real-agent run scripted in the [nightly run](../testing/nightly.md), first run pending |
| Operations | Incident management | 1 | Private reporting through GitHub advisories, with response targets (SECURITY.md) |
| | Environment management | 1 | Dependabot; the desktop configuration held by CI |
| | Operational management | not applicable | No hosted service: the user runs the application |

## What is checked, and where

| Check | What it finds | Where |
|---|---|---|
| **cargo-deny** (`deny.toml`) | RustSec advisories (vulnerable, unsound, yanked, unmaintained direct dependencies); licences not allowed; crates from anywhere but crates.io. A step of the same job fails if `chrono`, unmaintained and kept out on purpose, enters any build of the workspace (`cargo tree -i chrono --target all -e all --all-features`; SD8, #896) | CI, every change and weekly |
| **osv-scanner** (`osv-scanner.toml`) | Known vulnerabilities in `Cargo.lock`, `ui/pnpm-lock.yaml` and `ui/website/pnpm-lock.yaml` (the website's files' build, X6), from osv.dev; results in code scanning | CI, every change and weekly |
| **gitleaks** (`.gitleaksignore`) | Secrets anywhere in the history of every branch | CI, every change and weekly |
| **CodeQL** (`security-extended`) | Rust and TypeScript, without a build | CI, every change and weekly; results in code scanning |
| **Desktop configuration** (`.github/scripts/check_tauri_config.py`) | A CSP weakened or missing, a capability widened, a remote URL allowed to call the shell, a file association claiming another tool's extension (`.xmi`, `.xml`) | CI, every change |
| **SBOM** | CycloneDX: one per Rust crate (`cargo cyclonedx`), one for the interface and one for the website's files' build, each from its lockfile (`syft`) | CI, an artifact of every run, kept 90 days |
| **OpenSSF Scorecard** | How the repository is run: pinned dependencies, token permissions, branch protection, code review, signed releases | CI, on `main` and weekly; published |
| Rust tests | MF3, MF10, the grants, the link's token, everything else | CI (`ci.yml`) |
| **OWASP ZAP baseline** | The web build's headers and passive findings | The local [nightly run](../testing/nightly.md), until the web application is deployed from CI (#562) |
| **A real-agent MCP run** | af-mcp driven by a real agent (Claude Code, headless) reviewing one node of a sample case, checked by a scripted client | The local [nightly run](../testing/nightly.md) |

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
CodeQL (rust), Desktop configuration and SBOM: thirteen in all. Not
required: OpenSSF Scorecard, which runs on `main` only and reports; the Rust
tests on Windows and macOS (`rust-platforms`) and the Firefox and WebKit
browser tests, which run on `main` only, and the desktop packages' jobs. No
approving review is required (0), and a branch need not be up to
date before it is merged. Read on 8 December 2026.

**Code scanning, triaged.** Each open alert has an issue or a reason,
triaged on 8 December 2026 (SR1 of [Security for 1.0](../roadmap/security-1-0.md)):

| Alert | Tool and rule | Severity | What is done |
|---|---|---|---|
| 9 | CodeQL, `js/incomplete-sanitization`, `ui/scripts/verify.mjs` | high | Fixed in SR1: an argument quoted for Windows now has the backslashes before a quote, and before its closing quote, doubled. A development script; nothing of it ships |
| 6 | Scorecard, Fuzzing | medium | SR9 (SD12): `cargo-fuzz` targets in `fuzz/`, which Scorecard's Fuzzing check recognises; the alert closes on Scorecard's first run on `main` after SR9 is merged |
| 1 | Scorecard, Branch-Protection | high | After 1.0 (#897): no approving review can be required of a single maintainer |
| 7 | Scorecard, Code-Review | high | After 1.0 (#897): the same |
| 8 | Scorecard, CII-Best-Practices | low | After 1.0 (#897): the Best Practices badge is Priority 2 |
| 2, 3 | Scorecard, Pinned-Dependencies, `pip install` in `ci.yml` and `docs-pages.yml` | medium | After 1.0 (#897): the documentation build ships nothing; the requirements pin versions, not hashes |
| 31 to 35 | Scorecard, Pinned-Dependencies, `website-kit.yml` | medium | The website kit's test sites' exception, #865 (below) |

Scorecard's Vulnerabilities alert (5) was fixed on 7 December 2026 by the
move to vitest 4 (#823), and its SAST alert (4) on 4 December 2026. The
CodeQL alerts dismissed before (16 to 27, `rust/hard-coded-cryptographic-value`
in `crates/af-mcp`) are the web link's test vectors (RFC 4231 and the shared
pairing code's), dismissed as used in tests with the user's approval on
6 December 2026.

An exception in `deny.toml`, `osv-scanner.toml` or `.gitleaksignore` names
its finding, why it does not reach what is shipped, and its issue. The
osv-scanner ones lapse on a date, when the check fails again and the
exception is looked at anew.

One exception to the rule that dependencies are pinned in lockfiles: the
**website kit's test sites** (`ui/kit-sites/`, the Website kit workflow)
pin each tool's exact version (Playwright, Docusaurus, Antora, MkDocs,
Sphinx, Jekyll) but lock nothing those tools depend on. They are fixtures
for CI only and are never shipped. They are built on a throwaway runner
with a `contents: read` token and no secrets. A lock would put about
700 KB of packages that are never shipped into the dependency graph that
Dependabot reads. Hugo's tarball and Antora's UI bundle are checked by
SHA-256. Issue #865 keeps this exception open.

## The evidence pack for a customer

| Evidence | Where | State |
|---|---|---|
| SBOM (CycloneDX) | The Security workflow's artifact | Each run. Not yet attached to a release |
| ASVS self-assessment | This page | By chapter; requirement by requirement is to come (#694) |
| Verification report | [Release 1.0: the verification report](releases/1.0.md) | A draft: the permissions, approval boundaries and preservation rules, each with the tests that hold it (SR11); the rest written at the release checkpoint (SR15) |
| Threat model | [The security architecture and the threat model](threat-model.md), which cites the MF, DL and WL decisions (ARCHITECTURE.md) and the web link's threats [below](#the-web-link) | Application-wide, with its gaps; the maintainer's own |
| Vulnerability disclosure | [SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md) | In place |
| Third-party licences | `THIRD-PARTY-NOTICES.md`; cargo-deny's licence check | In place for Rust; the interface's are not checked in CI |
| Scorecard | The OpenSSF API, published from `main` | From the first run on `main` |
| Signed releases | | **Missing**: no code signing, no checksums, no provenance. The Rust application has not been released |
| Independent assessment | | **Missing** |
