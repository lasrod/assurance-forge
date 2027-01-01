# ASVS 5.0, Level 2, requirement by requirement

**Authority: the maintainer's own assessment, checked against the code.**
This page is item 2 of [Security for 1.0](../roadmap/security-1-0.md) (step
SR10, issue #712), where SD4 put it: one row for each requirement of OWASP
ASVS 5.0.0 at Level 1 or 2. [OWASP: the plan and the self-assessment](owasp.md)
keeps the chapter table as the summary and links each chapter here; the
summary is derived from these rows. It is not an independent assessment, and
Assurance Forge is not certified against ASVS.

Written on 9 December 2026 against `main` at `773e608f`. The rows of the
web build's hosting and #920's documentation rows were brought up to date
on 13 December 2026, against `main` at `7dcd8be9` and the live host
([below](#the-live-host-13-december-2026)). The maintainer's decisions of
14 December 2026 (#1180, #1181), and the change that built WL3 and SD13's
new logging, against `main` at `441dad60`.

## How to read it

**The standard.** [ASVS 5.0.0](https://github.com/OWASP/ASVS/tree/v5.0.0_release/5.0/en),
read from the OWASP ASVS repository at its tag `v5.0.0_release` (the release
of 30 May 2025; the repository has no tag named `v5.0.0`). Its seventeen
chapter tables hold 345 requirements, of which **253 are at Level 1 or 2: 70
at Level 1 and 183 at Level 2**. The release's CSV and JSON exports give the
same 345 ids with the same levels. The requirement column below is a short
paraphrase; the standard's own text is the authority.

**The status**, as owasp.md uses it:

- **met**: the requirement holds, and the row names the evidence: a test by
  its name (a Rust `fn`, a test file of the interface or a test's title in
  it), a CI job by its name, a decision by its id, or a section of these
  pages. Where a row of [the threat model](threat-model.md) already names the
  tests, the row links it rather than repeating them.
- **partly**: some of it holds, and the row names what does not.
- **not yet**: it does not hold.
- **accepted**: it does not hold, or not wholly, and the maintainer accepted
  that in writing; the row names the decision and what is accepted.
- **not applicable**: it cannot apply to Assurance Forge, with why.

Every row that is partly or not yet names where it goes: an SR step of the
plan, an issue, or a decision that keeps it as it is. The gaps no step closed
were filed as #920 (and one defect as #921).

**What is assessed.** The desktop application (`af-desktop` with the
interface), the web application (the interface with the core as WebAssembly,
in 1.0's scope, SD20; `daily.assurance-forge.com` since 12 December 2026,
`app.` since release 0.5.0), af-mcp, af-link and the web
link. Assurance Forge has no server and no accounts: the desktop application
runs as the user, on the user's files; the web application is a static page;
af-mcp is started by the user's agent over stdio. Many requirements about
servers, accounts and sessions are therefore not applicable, and each says
why. The process authenticators it does have (af-link's token and the web
link's pairing code) are assessed under V4.4, V11 and V13.2; the V6 rows
that resemble them say where.

## The count

Counted from the rows below.

| Chapter | Rows | met | partly | not yet | accepted | not applicable |
|---|---|---|---|---|---|---|
| [V1 Encoding and Sanitization](#v1-encoding-and-sanitization) | 27 | 15 | 0 | 0 | 0 | 12 |
| [V2 Validation and Business Logic](#v2-validation-and-business-logic) | 11 | 10 | 0 | 0 | 0 | 1 |
| [V3 Web Frontend Security](#v3-web-frontend-security) | 19 | 10 | 0 | 0 | 0 | 9 |
| [V4 API and Web Service](#v4-api-and-web-service) | 10 | 3 | 0 | 0 | 1 | 6 |
| [V5 File Handling](#v5-file-handling) | 9 | 3 | 0 | 0 | 1 | 5 |
| [V6 Authentication](#v6-authentication) | 35 | 0 | 0 | 0 | 0 | 35 |
| [V7 Session Management](#v7-session-management) | 18 | 0 | 0 | 0 | 0 | 18 |
| [V8 Authorization](#v8-authorization) | 7 | 3 | 0 | 0 | 1 | 3 |
| [V9 Self-contained Tokens](#v9-self-contained-tokens) | 7 | 0 | 0 | 0 | 0 | 7 |
| [V10 OAuth and OIDC](#v10-oauth-and-oidc) | 29 | 0 | 0 | 0 | 0 | 29 |
| [V11 Cryptography](#v11-cryptography) | 14 | 8 | 0 | 0 | 0 | 6 |
| [V12 Secure Communication](#v12-secure-communication) | 9 | 3 | 0 | 0 | 3 | 3 |
| [V13 Configuration](#v13-configuration) | 13 | 12 | 0 | 0 | 1 | 0 |
| [V14 Data Protection](#v14-data-protection) | 9 | 5 | 0 | 0 | 1 | 3 |
| [V15 Secure Coding and Architecture](#v15-secure-coding-and-architecture) | 13 | 8 | 0 | 0 | 2 | 3 |
| [V16 Security Logging and Error Handling](#v16-security-logging-and-error-handling) | 16 | 13 | 0 | 0 | 2 | 1 |
| [V17 WebRTC](#v17-webrtc) | 7 | 0 | 0 | 0 | 0 | 7 |
| **All** | **253** | **93** | **0** | **0** | **12** | **148** |

## Where the gaps go

| Goes to | Rows |
|---|---|
| Kept as they are by a decision | V2.4.1 in part (an agent's read calls are not capped, and a client deliberately renamed is counted as another, accepted by the maintainer on 13 December 2026, #1151); V4.1.1 in part (Cloudflare's own `405`, AS6, accepted on 13 December 2026); V3.4.6 in part (the desktop's policy is sent with the page only, accepted by the maintainer on 14 December 2026 (#1180)) |
| Accepted by the maintainer on 13 December 2026, looked at again at SR15 | V12.1.2 (Cloudflare's default cipher suites) |
| Accepted by the maintainer on 25 December 2026 for 1.0, looked at again when Tauri moves to GTK 4 | V15.2.1 (`glib` on Linux, #690, SD9) |
| Accepted by the maintainer on 31 December 2026 (#1913) | V15.2.2 (a case file made to be slow holds the application up for half a minute or longer) |
| Accepted by the maintainer on 14 December 2026 (#1180) | V4.4.1, V12.3.1, V12.3.3 (`ws://` on the loopback address, GP13); V5.2.2 (AS2), V13.3.1 (AS3), V14.3.3 (AS4; [the guide](guide.md#in-your-browser-web-application) documents it, SR13), V16.4.2 (AS5); V8.2.2 (SD10 for filing; reading out of scope under SECURITY.md); V16.3.4 (the browser keeps no log, SD13); V13.4.2 and V15.2.3 in part (TM3) |

## The live host, 13 December 2026

The hosting rows rest on what `https://daily.assurance-forge.com` answered on
13 December 2026, serving `main` at `f036aa73` (deployed by the **Web
application** workflow's run 48971691382 on 12 December). Read-only
requests, a handful, no scanner; the curl is Schannel's, so the TLS
versions and suites were asked with OpenSSL 3.5, whose own floor
(`@SECLEVEL=0`) was lowered so that a refusal would be the host's:

| Asked | Command | Answer |
|---|---|---|
| The page's headers | `curl -sSI https://daily.assurance-forge.com/` | `200`; every header of `deploy/web/_headers`' `/*` rule as the file has it; `Content-Type: text/html`, no charset; Cloudflare's `Report-To` and `NEL` |
| A 404's headers | `curl -sSI https://daily.assurance-forge.com/no-such-file` | `404`, no body, with the `/*` rule's headers |
| Each type of file | `curl -sSI` on the page's script and style sheet, the example `.xmi`, a `.png`, `/version.json` | `text/javascript`, `text/css`, no charset; the `.xmi` no `Content-Type`; `image/png`; `application/json` |
| TLS 1.0, 1.1 | `openssl s_client -connect daily.assurance-forge.com:443 -servername daily.assurance-forge.com -tls1_1 -cipher 'DEFAULT:@SECLEVEL=0'` (and `-tls1`) | **Accepted** (`ECDHE-RSA-AES128-SHA`) |
| TLS 1.0, 1.1, after the maintainer set the zone's minimum to TLS 1.2 the same day | the same | **Refused**: `tlsv1 alert protocol version` (alert 70) |
| TLS 1.2, 1.3 | the same with `-tls1_2`, `-tls1_3` | Accepted: `ECDHE-ECDSA-CHACHA20-POLY1305`, `TLS_AES_256_GCM_SHA384`; `Verify return code: 0 (ok)` |
| Suites on TLS 1.2 | the same with `-tls1_2 -cipher '<suite>:@SECLEVEL=0'` | Accepted: `ECDHE-ECDSA-AES128-SHA`, `ECDHE-RSA-AES128-SHA`, `AES128-GCM-SHA256`, `AES128-SHA`; refused: `DES-CBC3-SHA` |
| The certificate | `openssl s_client … \| openssl x509 -noout -issuer -subject -dates -ext subjectAltName` | Google Trust Services WE1; `assurance-forge.com`, `daily.assurance-forge.com`, `*.daily.assurance-forge.com`; 12 December 2026 to 10 February 2027 |
| Plain HTTP | `curl -sSI http://daily.assurance-forge.com/version.json` | `301`, `Location: https://daily.assurance-forge.com/version.json` |
| `TRACE` | `curl -sS -X TRACE -o /dev/null -D - https://daily.assurance-forge.com/` | `405`, `text/html` without a charset, none of the header file's headers |
| A folder | `curl -sSI https://daily.assurance-forge.com/assets/` | `404`, no body |
| Source control | `curl -sSI https://daily.assurance-forge.com/.git/HEAD` | `404` |

`site.mjs live` (`hostProblems`) asked the same of the TLS versions, plain
HTTP, `TRACE` and `/assets/` with Node 24. It found TLS 1.0 and 1.1
accepted; after the zone's minimum was set, nothing. The zone's HSTS,
enabled the same day, reached the website at the apex
(`max-age=31536000; includeSubDomains`) but neither the Workers' responses
(`app.`'s placeholder sent none; `daily.` sends the header file's) nor the
`405` to `TRACE` (AS6). It now asks them after each deploy, reporting the
zone's settings as warnings.

**14 December 2026**, serving `main` at `133beb3a` (the workflow's run
49253137686): `site.mjs live` found every header of the file, the
`Cross-Origin-Embedder-Policy` added since among them, and a file of each
type with its `Content-Type`. Asked again by hand: `text/html`,
`text/javascript`, `text/css`, `image/svg+xml` and `text/plain`, each with
`charset=utf-8`, and `application/json`; a `404` has no body. `app.` still
answers with Cloudflare's placeholder, not the application: its first deploy
waits for a release, and is asked the same.

## V1 Encoding and Sanitization

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V1.1.1 | 2 | Input decoded to its canonical form once, before it is validated | met | Each input is decoded once, by its parser, before anything reads it: a case by libSACM's strict XML read (D8), every JSON input (a review report, a recovery copy's envelope, an agent's arguments, a link line, a web link message) by `serde_json` into the types it must be; nothing is unescaped after ([inputs][tm-inputs]). `a_case_with_a_doctype_or_an_entity_is_refused`, `a_call_is_read_strictly_naming_the_argument_wrong` |
| V1.1.2 | 2 | Output encoded as the last step, for the interpreter it goes to | met | Each export escapes as it writes: SVG (DX1), the interactive page's data block (DX14), the review's Markdown (RR10); the interface draws text on a canvas or as React's text. [EX1, EX4, EX5][tm-b9]: `text_and_attributes_are_escaped_and_characters_xml_forbids_left_out`, `a_cases_text_cannot_end_the_data_block_or_open_a_comment_in_it`, `ui/src/review/reviewMarkdown.test.ts` |
| V1.2.1 | 1 | Output encoding for HTTP, HTML or XML fits its context | met | XML: the save is libSACM's strict save, read back before it is given out (S1), and the SVG escapes every text and attribute (DX1); HTML: the interactive page's data block (DX14). [FL3][tm-b1], [EX1, EX5][tm-b9] |
| V1.2.2 | 1 | URLs built from data are encoded; only safe schemes | met | A URL made from a case's text is a link only for `https:`, `http:` (and, in the interactive export alone, `mailto:`) as the browser's parser reads it, `rel="noopener noreferrer"`; anything else is text: in the interactive export (DX15, [EX2][tm-b9]: `ui/src/viewer/locations.test.ts`, `ui/e2e/reader-evidence.spec.ts`) and in the application, by DATUM's `externalHref` (#1038, [NB5][tm-b3]: `ui/src/shared/addresses.test.ts`, `ui/e2e/clickable-solutions.spec.ts`) |
| V1.2.3 | 1 | JavaScript and JSON built with encoding | met | The one place JSON is put into a script's context, the interactive page's data block, is escaped so it can neither end the block nor open a comment (DX14): `data_block_escapes_exactly_what_dx14_names_and_reads_back_the_same`. Elsewhere JSON is written by `serde_json` or `JSON.stringify` |
| V1.2.4 | 1 | Database queries parameterized | not applicable | No database and no query language. Browser storage (IndexedDB, localStorage) is read and written by key through its API |
| V1.2.5 | 1 | No OS command injection | met | No shell. The shells, the application and Assurance Forge Connect, start four programs: Claude Code's `claude`, from its installer's folder or an absolute folder of `PATH`, never a `.cmd`, with its arguments as a list, once the user has confirmed the commands shown (af-connect, DI16, [NB8][tm-b3]); `icacls.exe` from `%SystemRoot%\System32` (falling back to `C:\Windows`), with its arguments as a list (af-link, the record's access list, SR5; a process that sets af-desktop's environment is the user's, out of scope under SECURITY.md), the system's opener for a file the package carries, which the page names by a choice, never a path (DI11, `open_agent_file`), and the system's opener for an `http` or `https` address the open case holds, or one on the product's fixed list, parsed first, never a path or a command line ([NB5][tm-b3], `open_address`; [NB6][tm-b3], `open_product_address`). af-mcp starts none. `no_command_takes_a_path_from_the_page`, `the_pipe_and_the_record_are_the_users_alone` |
| V1.2.6 | 2 | No LDAP injection | not applicable | No LDAP |
| V1.2.7 | 2 | No XPath injection | not applicable | No XPath or XQuery: libSACM reads XMI as a tree |
| V1.2.8 | 2 | LaTeX processors configured safely | not applicable | No LaTeX |
| V1.2.9 | 2 | Special characters escaped in regular expressions | not applicable | No regular expression is built from data: no `new RegExp` in `ui/src` outside a test with a literal, no regex crate in the workspace's crates |
| V1.3.1 | 1 | HTML from a WYSIWYG editor sanitized | not applicable | No HTML is taken in: every text of a case is plain text, drawn on a canvas or by React as text |
| V1.3.2 | 1 | No `eval` or dynamic code execution | met | None in `ui/src` and none in Rust. Neither CSP has `'unsafe-eval'`, so no `eval` can run: the desktop's (**Desktop configuration** job) and the web build's, `script-src 'self' 'wasm-unsafe-eval'` (`deploy/web/_headers`, `deploy/web/site.test.mjs`; sent by the live host, [the live host](#the-live-host-13-december-2026)). [PG1][tm-b2]. `pnpm --dir ui check` fails on an `eval`, a `new Function` or a timer given text in `ui/src` (`ui/eslint.config.js`, #902) |
| V1.3.3 | 2 | Data sanitized before a dangerous context; too long cut | met | Case text escaped for each export's context ([EX1, EX4, EX5][tm-b9]); every input capped and refused above its cap, not cut down (SD14, MF6), but for a client's name in the security event log, kept to 256 bytes (`a_name_is_kept_to_its_cap_at_a_characters_end`): `limits_over_their_caps_are_refused_not_cut_down`, `a_file_over_its_cap_is_refused_and_one_at_it_read` |
| V1.3.4 | 2 | User-supplied SVG sanitized | not applicable | No SVG is taken from a user: the application only writes SVG ([EX5][tm-b9]) |
| V1.3.5 | 2 | User-supplied Markdown, CSS, XSL sanitized or disabled | not applicable | No such content is rendered: a case's text is plain; the review's Markdown is written for others, escaped ([EX4][tm-b9]), and never rendered by the application |
| V1.3.6 | 2 | No server-side request forgery | not applicable | No request is made from data: no HTTP client in the project's crates (RA1, [communication][tm-comm]); the web build fetches from its own origin only |
| V1.3.7 | 2 | No templates built from untrusted input | met | A pattern's statements are templates the user writes; their tokens are filled in one pass, a value never read as a template ('replaces the tokens given a value, once, as the core reads tokens', `ui/src/patterns/patternUse.test.ts`). The interactive page is a fixed template with the case only in its data block (DX14, [EX1][tm-b9]) |
| V1.3.8 | 2 | JNDI queries sanitized | not applicable | No JNDI (no Java) |
| V1.3.9 | 2 | Memcache input sanitized | not applicable | No memcache |
| V1.3.10 | 2 | Format strings sanitized | met | Rust's format strings are literals, checked by the compiler (**Rust** job). The interface fills its own fixed texts, never a case's, and puts each value in once (`fill` in `ui/src/viewer/words.ts`; `filled`, tested in `ui/src/patterns/patternUse.test.ts`) |
| V1.3.11 | 2 | Mail input sanitized | not applicable | No mail is sent |
| V1.4.1 | 2 | Memory-safe strings and copies against overflows | met | `unsafe_code = "forbid"` in every crate ([NB2][tm-b3]; the compiler in the **Rust** job). The dependencies' `unsafe` code reached by the five readers [NB3][tm-b3] names runs under AddressSanitizer when they are fuzzed (the **Fuzzing** job); the web link's opening and messages (`tungstenite`) are not fuzzed. The system WebView's native code is the platform's ([NB1][tm-b3]) |
| V1.4.2 | 2 | Integer overflows prevented | met | In safe Rust an overflow cannot reach memory, every index being checked, and inputs are bounded in size, depth and count ([FL2][tm-b1], [MC7][tm-b4]). Integer arithmetic is checked in every build of the workspace and its dependencies: `overflow-checks = true` in the release profile (`Cargo.toml`, #920), so an overflow panics instead of wrapping (not an `as` conversion, which truncates by definition, nor the standard library, which comes built), and the shells refuse and log that panic (V16.3.4, [PG3][tm-b2]). Measured when it was set: the native bench's 2,000-node case, best of four interleaved runs each, no change beyond the machine's noise (open 67.4 to 67.5 ms, first diagram 614 to 602 ms, an edit and the page's reads 45.0 to 44.9 ms, checked write 61.2 to 61.9 ms); the core as WebAssembly 0.9% larger (10.93 to 11.03 MB, 1.2% gzipped) |
| V1.4.3 | 2 | Freed memory released; no dangling pointers | met | No `unsafe` in first-party code, so ownership is the compiler's ([NB2][tm-b3]); a use after free in a dependency reached by a fuzzed reader is what AddressSanitizer reports ([NB3][tm-b3]) |
| V1.5.1 | 1 | XML parsers restrictive; no external entities (XXE) | met | libSACM refuses any DOCTYPE, so no entity is declared (D8, SACM-SEC-001): [FL1][tm-b1], `a_case_with_a_doctype_or_an_entity_is_refused`. It is the only XML reader in what ships (`roxmltree` in `af-export` is a test dependency) |
| V1.5.2 | 2 | Deserialization of untrusted data safe | met | Into fixed types only, no type named by the input; unknown fields, versions and commands refused: `rr3_each_refusal_fires_and_the_report_reads_without_it`, `a_call_is_read_strictly_naming_the_argument_wrong`, `arguments_are_read_strictly_and_a_tool_there_is_not_is_an_error`, `an_envelope_reads_back_and_a_later_version_or_another_format_does_not` |

## V2 Validation and Business Logic

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V2.1.1 | 1 | Input validation rules documented | met | [Inputs and their validation rules][tm-inputs] |
| V2.1.2 | 2 | Consistency of combined data documented | met | [Inputs][tm-inputs]: a filing's `state` must be the case's (MF13); a proposal's elements must be in the case or created before (AF-REVIEW-028, 029); a report's proposal is current only on the case of its digest (RR4); libSACM validates the document as a whole |
| V2.1.3 | 2 | Business logic limits documented, per user and overall | met | [Resource-demanding functions][tm-resources] and [inputs][tm-inputs]: pages, depths and guidelines (MF6, MF14), file caps (SD14), the link's and the web link's limits (SR5, WL8, WL12) |
| V2.2.1 | 1 | Input validated against expected structure (L2: all input) | met | Every input in [the inventory][tm-inputs] has its rule and its refusal: `a_case_with_a_doctype_or_an_entity_is_refused`, `rr3_each_refusal_fires_and_the_report_reads_without_it`, `arguments_are_read_strictly_and_a_tool_there_is_not_is_an_error`, `a_line_of_the_limit_is_read_and_one_longer_closes_the_connection` |
| V2.2.2 | 1 | Validation enforced at a trusted layer | met | The core checks every command and refuses it with a code; the page's checks only shape the menus ([B2][tm-b2]). `a_text_a_file_cannot_hold_is_refused_and_the_case_still_saves`, `an_unknown_command_and_a_panic_are_refused_and_the_thread_goes_on` |
| V2.2.3 | 2 | Combinations of related data checked | met | `rr4_what_comes_back_is_checked_against_the_case_as_it_is`, `a_finding_is_filed_from_its_packet_with_its_client_and_checked_against_it`, `a_proposal_is_refused_whole_naming_what_is_wrong` |
| V2.3.1 | 1 | Business flows in order, no step skipped | met | An agent reads only after the user grants it, files only after filing is allowed and saves only after saving is allowed (DL6, DL7, DL21; [A2, A3, A22][report-a]); a link connection is answered only after its greeting with the token (DL2), a web page only after it proves the code (WL5). `reading_is_asked_once_and_once_is_for_the_session_that_asked`, `a_wrong_token_or_another_instance_is_not_let_in`, `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped` |
| V2.3.2 | 2 | Business logic limits implemented as documented | met | `limits_over_their_caps_are_refused_not_cut_down`, `one_connection_more_than_the_limit_is_closed_unread_and_told`, `four_handshakes_are_held_at_once_and_a_fifth_closed_unread`, `a_file_over_its_cap_is_refused_and_one_at_it_read` |
| V2.3.3 | 2 | Operations all or nothing | met | An edit or a proposal is applied whole or refused whole, the case as it was; a file written whole or not at all ([P1, P6][report-p]): `a_proposal_is_refused_whole_naming_what_is_wrong`, `a_file_is_written_whole_and_nothing_is_left_beside_it` |
| V2.3.4 | 2 | Limited resources cannot be double-booked | not applicable | Nothing of limited quantity is allocated. Two writers to one case are V2.2.3's (MF13) and [FL4][tm-b1]'s (S5) |
| V2.4.1 | 2 | Anti-automation against excessive calls | met | Each request, connection, handshake and wrong proof is capped (MF6, SR5, WL5, WL8; the tests in [LK8][tm-b5] and [WB8][tm-b6]). What an agent files is capped too (#1151, decided by the maintainer on 13 December 2026): once an agent has filed 50 findings on the case open (a challenge's doubts among them; marks, citations and proposals not), counted per client by its MCP name across its sessions, so a reconnect or a new af-mcp process goes on with the count, or the number the user set in the Agents (MCP) dialog, from 1 to 500, its next is refused (AF-MCP-048) and the application asks the user whether it may file another batch of the same size; Not now refuses the client's later findings (AF-MCP-049), in every session, until the case is closed or opened again, and keeps what it filed. One code for the desktop and the browser (`af_agent::grants`, answered by `af_api::agents::AgentSide`; `crates/af-api/tests/findings_cap.rs`). af-mcp on a file, with no application to ask, does not cap. Accepted in writing by the maintainer on 13 December 2026: a client deliberately renamed is counted as another, and is not covered; and an agent's read calls are not capped, as a read changes nothing, the user grants reading per client and per case (DL7), and turning Agents (MCP) off stops the client (DL5) |

## V3 Web Frontend Security

The web application is a static page, deployed to `daily.` since 12
December 2026 (SD20); its headers are SD16's and SR6's. The desktop's interface is served by Tauri's own
protocol, not over HTTP. Neither sets a cookie.

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V3.2.1 | 1 | Responses not rendered in the wrong context | not applicable | No user's file and no API answer is served over HTTP: the hosting serves only the built interface ([B8][tm-b8]), the desktop its embedded build; a case is opened from the user's disk into the core |
| V3.2.2 | 1 | Text shown with safe rendering functions | met | A case's text is drawn on a canvas, put in by React as text, or in the interactive viewer by DOM calls; no `dangerouslySetInnerHTML`, `innerHTML` or the like in `ui/src` ([PG1][tm-b2]); the **CodeQL (javascript-typescript)** job (`security-extended`). `pnpm --dir ui check` fails on any of them added to `ui/src` (`ui/eslint.config.js`: `dangerouslySetInnerHTML`, `srcDoc`, `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `createContextualFragment`, `document.write`; #902) |
| V3.3.1 | 1 | Cookies `Secure`, with a prefix | not applicable | No cookies ([B8][tm-b8]; no `document.cookie` in `ui/src`) |
| V3.3.2 | 2 | Cookies' `SameSite` set by purpose | not applicable | No cookies |
| V3.3.3 | 2 | Cookies `__Host-` prefixed | not applicable | No cookies |
| V3.3.4 | 2 | Cookies `HttpOnly` where scripts need not read them | not applicable | No cookies |
| V3.4.1 | 1 | HSTS on every response, a year, subdomains | met | `Strict-Transport-Security: max-age=63072000; includeSubDomains` on every response the site serves, a page, a file or a 404 (`deploy/web/_headers`, held by `crates/xtask/tests/web_hosting.rs` and `deploy/web/site.test.mjs`, which asks for a year and `includeSubDomains`; sent by the live host, [the live host](#the-live-host-13-december-2026); checked after each deploy by `site.mjs live`). Cloudflare's edge answers `TRACE` itself, with a `405` without it, accepted by the maintainer on 13 December 2026 as not the application's response (AS6); the zone's HSTS, enabled the same day, does not reach that answer |
| V3.4.2 | 1 | CORS `Access-Control-Allow-Origin` fixed or allowlisted | not applicable | Nothing the project serves sets `Access-Control-Allow-Origin`. The web link's WebSocket checks `Origin` itself (V4.4.2) |
| V3.4.3 | 2 | CSP with `object-src 'none'`, `base-uri 'none'` and an allowlist | met | The web build's CSP is `default-src 'none'` (so `object-src` is none), `base-uri 'none'`, and nothing off the origin but the web link (`deploy/web/_headers`, held by `crates/xtask/tests/web_hosting.rs` and the page under it by `ui/e2e/csp.spec.ts` ([web hosting](web-hosting.md)); sent by the live host, [the live host](#the-live-host-13-december-2026)). The desktop's CSP is an allowlist (`default-src 'self'`, no remote source, no `'unsafe-eval'`) with `object-src 'none'` and `base-uri 'none'` (`crates/af-desktop/tauri.conf.json`, #920), held by the **Desktop configuration** job (`.github/scripts/check_tauri_config.py`, which refuses a policy without either). The policy is enforced in a release build (`custom-protocol`), which embeds the interface, and is checked there: a debug build loads the development server with no CSP at all (#1167). The **Desktop** job's release build embeds a probe page that adds a `<base>` and an `<object>`, both on its own origin, and reports through the application's navigation guard; the job starts it and fails unless `base-uri 'none'` kept the document's base address and `object-src 'none'` blocked the object, each with a violation reported (`crates/af-desktop/packaging/csp-check.mjs`, #1167; a debug build, which loads the development server, gives no report and fails). Its one loosening is `style-src 'unsafe-inline'`, for React's and DATUM's element styles ([PG1][tm-b2]) |
| V3.4.4 | 2 | `X-Content-Type-Options: nosniff` | met | On every response of the web build (`deploy/web/_headers`, held by `crates/xtask/tests/web_hosting.rs` and the page under it by `ui/e2e/csp.spec.ts` ([web hosting](web-hosting.md)); sent by the live host, [the live host](#the-live-host-13-december-2026); checked after each deploy by `site.mjs live`) |
| V3.4.5 | 2 | A referrer policy | met | `Referrer-Policy: no-referrer` on every response of the web build (`deploy/web/_headers`, held by `crates/xtask/tests/web_hosting.rs` and the page under it by `ui/e2e/csp.spec.ts` ([web hosting](web-hosting.md)); sent by the live host, [the live host](#the-live-host-13-december-2026); checked after each deploy by `site.mjs live`) |
| V3.4.6 | 2 | CSP `frame-ancestors` on every response | met | The web build's: `frame-ancestors 'none'` (`deploy/web/_headers`, held by `crates/xtask/tests/web_hosting.rs` and the page under it by `ui/e2e/csp.spec.ts` ([web hosting](web-hosting.md)); sent by the live host, [the live host](#the-live-host-13-december-2026)). The desktop's: `frame-ancestors 'none'` (`crates/af-desktop/tauri.conf.json`, SD15, #1180), held by the **Desktop configuration** job (`.github/scripts/check_tauri_config.py`, `test_a_policy_without_each_directive_at_none_is_refused`). Tauri sends the policy as a response header, where `frame-ancestors` counts, not in a `<meta>` element, where a browser ignores it; the **Desktop** job's release build shows it, on Windows: the page cannot be framed even by itself, while a text file of its origin, served with no policy, shows in a frame (`crates/af-desktop/packaging/csp-check.mjs`). Tauri sends the header with the page and not with its scripts, style sheets and fonts, which hold nothing to press and which only the page could frame: no other site reaches the desktop's origin: the row counted as met so by the maintainer on 14 December 2026 (#1180). macOS and Linux are sent the same header, not checked running |
| V3.5.1 | 1 | Cross-origin requests not relying on preflight are checked | met | The one entry another origin can reach, the web link, checks `Origin` and `Host`, then the pairing code (WL3, WL5): `only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in`, `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped`. A released af-mcp allows only the deployed sites; the development server's origins only a debug build (WL3, decided by the maintainer on 14 December 2026 (#1180)): `a_released_af_mcp_lets_in_only_the_deployed_sites` ([WB1][tm-b6]) |
| V3.5.2 | 1 | Functionality relying on preflight cannot be called without it | not applicable | Nothing relies on CORS preflight |
| V3.5.3 | 1 | Sensitive functions not on safe HTTP methods | not applicable | No HTTP request performs a sensitive function. The web link's one HTTP request is the WebSocket opening `GET` RFC 6455 requires, which grants nothing until the pairing code is proved (WL5) |
| V3.5.4 | 2 | Separate applications on separate hostnames | met | `app.` and `daily.` on hosts of their own (SD20, #562): two Workers, each deployed only from the **Web application** workflow with a token for it alone, held by `crates/xtask/tests/web_hosting.rs` (#906); each deploy checks that its host serves the commit deployed ([web hosting](web-hosting.md)). `daily.assurance-forge.com` serves `main` since 12 December 2026 (run 48971691382); `app.assurance-forge.com` answers from its own Worker, a placeholder until the next release is deployed to it |
| V3.5.5 | 2 | `postMessage` from untrusted origins or of bad syntax discarded | met | The core's worker takes a message only from its own origin and only when it is a call: `ui/src/core/wasmWorker.test.ts` ('takes no message from another origin, and none that is not a call') |
| V3.7.1 | 2 | Only supported client-side technology | met | React, TypeScript and WebAssembly in current browsers and the system WebView; no plugin technology. The browser tests run in Chromium, Firefox and WebKit (**Interface** job; Chromium on a pull request, all three on `main`) |
| V3.7.2 | 2 | Automatic redirects only to an allowlist | not applicable | The application redirects nowhere. A link from an export's evidence location is the reader's click, and only to `https:`, `http:` or `mailto:` ([EX2][tm-b9]); a web address in the application opens only on the user's click, only `https:` or `http:`, and on the desktop only one the open case holds ([NB5][tm-b3]) or one of the product's own on a fixed list; the desktop's webview refuses any navigation away from the application's page and any new window ([NB6][tm-b3], #1081) |

## V4 API and Web Service

No HTTP API. af-mcp speaks MCP over stdio; af-link one JSON line per call
over a pipe or socket; the web link a WebSocket on 127.0.0.1 ([the web
link][weblink]).

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V4.1.1 | 1 | `Content-Type` with charset on every response with a body | met | The header file gives each file a browser reads as text its type with `charset=utf-8` (HTML, JavaScript, CSS, SVG, the example `.xmi`); the rest are binary or JSON ([web hosting](web-hosting.md#the-headers)). `site.mjs stage` refuses a build with a file the header file does not type, and `site.mjs live` asks for a file of each type after each deploy (`deploy/web/site.test.mjs`: 'each file a browser reads as text is given its type with its charset', 'a build with a file the header file gives no type with its charset is refused'); `wrangler dev` served each so on 13 December 2026. The live host has sent them since the deploy of 14 December 2026, whose `site.mjs live` asked it for a file of each type ([the live host](#the-live-host-13-december-2026)); the deploy before it sent no charset, and the `.xmi` no type. Cloudflare's own `405` to `TRACE` is `text/html` without one, accepted as not the application's response (AS6) |
| V4.1.2 | 2 | Only user-facing endpoints redirect HTTP to HTTPS | not applicable | The one HTTP endpoint besides the user-facing site is the web link on 127.0.0.1, which redirects nothing |
| V4.1.3 | 2 | Intermediary-set headers cannot be overridden | not applicable | No intermediary, and no decision on a forwarded header. af-mcp reads `Host` and `Origin` as the browser sends them (WL3) |
| V4.2.1 | 2 | Message boundaries determined against request smuggling | not applicable | No component forwards HTTP to another: the web link's opening is read by `tungstenite` itself, with nothing in front; the static host is its provider's |
| V4.3.1 | 2 | GraphQL queries limited | not applicable | No GraphQL |
| V4.3.2 | 2 | GraphQL introspection off | not applicable | No GraphQL |
| V4.4.1 | 1 | WebSocket over TLS (`wss://`) | accepted | The web link is `ws://` on 127.0.0.1: no certificate a browser trusts can be had for the loopback address; the traffic does not leave the computer, and the code is never sent, an HMAC proof is ([WB9][tm-b6], GP13). Accepted in writing by the maintainer on 14 December 2026 (#1180)) |
| V4.4.2 | 2 | WebSocket `Origin` checked against an allowlist | met | WL3: `only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in`; `ui/e2e/web-agents.spec.ts` |
| V4.4.3 | 2 | Dedicated WebSocket session tokens | met | The pairing code, proved both ways by HMAC over fresh nonces for each connection, af-mcp first; it expires unused after 10 minutes; one page at a time (WL5, WL6): `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped`, `a_code_no_page_used_in_time_expires` (with the lifetime shortened; `the_web_links_limits_hold_their_values` holds the 10 minutes), `one_page_at_a_time_and_the_page_dials_again_with_its_code`. Its strength is V11.5.1's |
| V4.4.4 | 2 | WebSocket tokens from an authenticated HTTPS session | not applicable | There is no HTTPS session to pass from: the page is static, and the pairing is the WebSocket's own (V4.4.3) |

## V5 File Handling

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V5.1.1 | 2 | File types, extensions and sizes documented | met | [Inputs][tm-inputs] names each file read, the extensions it expects, its cap and what is refused |
| V5.2.1 | 1 | Only files of a size that can be processed | met | The desktop, af-mcp and af-link read a file at most to its cap and one byte (SD14; [P3][report-p], [FL2][tm-b1]): `a_file_over_its_cap_is_refused_and_one_at_it_read`, `a_file_that_grows_past_its_cap_after_its_length_was_read_is_refused`, `the_shells_read_no_file_whole_but_through_a_cap`. The interface refuses a file chosen or dropped by its size (`File.size`) before reading it, against the core's caps: a case with SACM-SEC-003, nothing open after it; a report with AF-REPORT-012; a pattern as no pattern (#910; `ui/src/shell/fileCaps.ts`, held equal to the core's by `the_pages_caps_are_the_cores`): `ui/src/shell/fileCaps.test.ts`, `ui/e2e/file-size.spec.ts` |
| V5.2.2 | 1 | Extension checked and content matches it (L2: every file) | accepted | Every file is read strictly by its content ([P2][report-p], [FL6][tm-b1]); the dialogs offer the expected extensions (`CASE_EXTENSIONS`, the file inputs' `accept`). A file dropped or named on the command line is not refused for its extension, the content deciding: AS2, accepted by the maintainer on 14 December 2026 (#1180) |
| V5.2.3 | 2 | Archives checked before they are unpacked | not applicable | No archive is read; a `.zip` is only written (the website kit's export) |
| V5.3.1 | 1 | Uploaded files not executed by the server | not applicable | No server |
| V5.3.2 | 1 | File paths not from user-submitted names, or validated | met | af-mcp opens a path an agent names only inside an allowed folder, resolved first, never through a link (MF3; [MC1, MC2][tm-b4]); the desktop's commands take no path from the page (TM2): `a_path_out_of_the_allowed_folders_is_refused`, `no_command_takes_a_path_from_the_page`; a file a case cites, for `cited_file`, likewise: its location joined to the case's folder and canonicalised, links followed, and read only inside an allowed folder (MF26; [MC11][tm-b4]) |
| V5.4.1 | 2 | Downloaded file names validated; `Content-Disposition` set | not applicable | No file is served over HTTP: a download in the browser is made by the page itself, from the case in its core |
| V5.4.2 | 2 | Served file names encoded | not applicable | No file is served over HTTP or mail |
| V5.4.3 | 2 | Files from untrusted sources scanned for malware | not applicable | Assurance Forge serves no file to anyone. The files it reads are the user's, read strictly by their content and never run |

## V6 Authentication

Assurance Forge has no user authentication: no accounts, passwords or
login. The application runs as the operating system's user, who signed in
to it. Two processes do authenticate each other, af-mcp and the desktop by
af-link's token and af-mcp and the page by the pairing code; they are
assessed under V4.4.3, V11 and V13.2.1, and the rows below that resemble
them say how they compare. Reading V6 and V7 so is proposed (AS1).

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V6.1.1 | 1 | Defences against credential stuffing and brute force documented | not applicable | No user credentials. For the process authenticators: the token's 256 bits (V11.5.1), the pairing code's five wrong proofs ([the web link][weblink]) |
| V6.1.2 | 2 | Context-specific words listed against passwords | not applicable | No passwords |
| V6.1.3 | 2 | Several authentication pathways documented | not applicable | No user authentication. How each process reaching another is authenticated is in [communication][tm-comm] |
| V6.2.1 | 1 | Passwords at least 8 characters | not applicable | No passwords |
| V6.2.2 | 1 | Users can change their password | not applicable | No passwords |
| V6.2.3 | 1 | Change asks the current and new password | not applicable | No passwords |
| V6.2.4 | 1 | Passwords checked against the top 3000 | not applicable | No passwords |
| V6.2.5 | 1 | Passwords of any composition allowed | not applicable | No passwords |
| V6.2.6 | 1 | Password fields masked | not applicable | No passwords |
| V6.2.7 | 1 | Paste and password managers allowed | not applicable | No passwords |
| V6.2.8 | 1 | Password verified exactly as received | not applicable | No passwords |
| V6.2.9 | 2 | Passwords of 64 characters allowed | not applicable | No passwords |
| V6.2.10 | 2 | No periodic password rotation | not applicable | No passwords |
| V6.2.11 | 2 | Context-specific words refused in passwords | not applicable | No passwords |
| V6.2.12 | 2 | Passwords checked against breached sets | not applicable | No passwords |
| V6.3.1 | 1 | Brute force controls implemented as documented | not applicable | No user login. The pairing code is dropped after five wrong proofs (`a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped`); the token is beyond guessing |
| V6.3.2 | 1 | No default accounts | not applicable | No accounts |
| V6.3.3 | 2 | Multi-factor authentication | not applicable | No login to the application; the operating system authenticates the user |
| V6.3.4 | 2 | No undocumented authentication pathways | not applicable | No user authentication. Every connection the project makes or takes is in [communication][tm-comm] |
| V6.4.1 | 1 | Initial passwords and activation codes random and short-lived | not applicable | No accounts to activate. The pairing code is random and expires 10 minutes after it is given unless a page pairs (WL5) |
| V6.4.2 | 1 | No password hints or secret questions | not applicable | No passwords |
| V6.4.3 | 2 | Secure password reset | not applicable | No passwords |
| V6.4.4 | 2 | A lost factor needs identity proofing | not applicable | No authentication factors |
| V6.5.1 | 2 | Lookup secrets and one-time codes usable once | not applicable | No multi-factor login. The pairing code stays good for its page to dial again (WL5, WL6); each proof is good for one connection, being over fresh nonces |
| V6.5.2 | 2 | Weak lookup secrets hashed in the backend | not applicable | No lookup secrets are stored. The pairing code is held in af-mcp's memory and the tab's `sessionStorage` ([data][tm-data]) |
| V6.5.3 | 2 | One-time secrets from a CSPRNG | not applicable | No multi-factor login. The pairing code comes from `crypto.getRandomValues` ([cryptography][tm-crypto]) |
| V6.5.4 | 2 | Lookup secrets and codes of at least 20 bits | not applicable | No multi-factor login. The pairing code has 130 bits (V11.5.1) |
| V6.5.5 | 2 | Out-of-band codes live at most 10 minutes | not applicable | No out-of-band login. An unused pairing code expires after 10 minutes (`a_code_no_page_used_in_time_expires`, `the_web_links_limits_hold_their_values`) |
| V6.6.1 | 2 | Phone OTPs only with a validated number | not applicable | No phone or SMS |
| V6.6.2 | 2 | Out-of-band codes bound to their request | not applicable | No out-of-band login. Each pairing proof is bound to both sides' nonces for that connection (WL5) |
| V6.6.3 | 2 | Out-of-band codes rate-limited | not applicable | No out-of-band login. The pairing code is dropped after five wrong proofs (WL5) |
| V6.8.1 | 2 | Identity cannot be spoofed across identity providers | not applicable | No identity provider |
| V6.8.2 | 2 | Signatures on assertions validated | not applicable | No identity provider or assertions |
| V6.8.3 | 2 | SAML assertions used once | not applicable | No SAML |
| V6.8.4 | 2 | Authentication strength from the identity provider checked | not applicable | No identity provider |

## V7 Session Management

No user sessions. What an agent may do lasts for the open case, in memory
(DL6, DL14), and is V8's; the web link's connection is V4.4's.

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V7.1.1 | 2 | Inactivity and absolute session lifetimes documented | not applicable | No user sessions |
| V7.1.2 | 2 | Concurrent sessions per account documented | not applicable | No accounts |
| V7.1.3 | 2 | Federated session systems documented | not applicable | No federation |
| V7.2.1 | 1 | Session tokens verified by a trusted backend | not applicable | No session tokens |
| V7.2.2 | 1 | Dynamic session tokens, not static keys | not applicable | No session tokens. af-link's token is made anew for each instance (DL1) |
| V7.2.3 | 1 | Reference tokens from a CSPRNG, 128 bits | not applicable | No session tokens. af-link's token has 256 bits from `getrandom` ([cryptography][tm-crypto]) |
| V7.2.4 | 1 | A new token on authentication | not applicable | No user authentication |
| V7.3.1 | 2 | Inactivity timeout | not applicable | No user sessions |
| V7.3.2 | 2 | Absolute session lifetime | not applicable | No user sessions |
| V7.4.1 | 1 | Terminated sessions cannot be used | not applicable | No user sessions. What an agent was allowed **For this session** ends when the application notices that its session has ended (`what_was_allowed_for_a_session_ends_when_its_af_mcp_does_and_not_with_a_call`); where it does not, the permission stays with that session alone (`a_session_whose_end_is_not_heard_keeps_what_it_was_allowed_and_no_other_gets_it`, #1815). Turning Agents (MCP) off ends every grant to read (`turned_off_the_link_stops_and_what_was_granted_goes`); the clients always allowed to file are kept (DL7, DL14) until the user withdraws one in the Agents dialog (#1280) |
| V7.4.2 | 1 | Sessions end when an account is disabled | not applicable | No accounts |
| V7.4.3 | 2 | Other sessions can be ended after a factor changes | not applicable | No authentication factors |
| V7.4.4 | 2 | Logout visible on authenticated pages | not applicable | No login |
| V7.4.5 | 2 | Administrators can end users' sessions | not applicable | No administrators or users |
| V7.5.1 | 2 | Re-authentication before sensitive account changes | not applicable | No accounts |
| V7.5.2 | 2 | Users see and end their active sessions | not applicable | No user sessions. The Agents dialog lists each client, its grants and its last requests (DL10), and stops a client's share of the pattern library (TP15, #900) |
| V7.6.1 | 2 | Relying party and IdP session lifetimes as documented | not applicable | No federation |
| V7.6.2 | 2 | A session created only with consent or an explicit action | not applicable | No federation. An agent reads a case only once the user grants it (DL6) |

## V8 Authorization

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V8.1.1 | 1 | Function-level and data-specific access rules documented | met | [Authorization][tm-authz] |
| V8.1.2 | 2 | Field-level access rules documented | not applicable | No permission is per field: a grant to read reads the whole case and writes none of it, a grant to save (DL21) writes the case and its review as the user left them, to their own files, and the user's pattern library, which is not the case's, only when the user includes it in the grant (TP15, #900); an agent's change is a proposal the user accepts (DL9; [authorization][tm-authz]) |
| V8.2.1 | 1 | Function-level access only with explicit permission | met | No tool accepts, rejects or applies; on a file `propose` is refused; in the application an agent never opens or closes a case, and saves only once the user allows it, never in the browser ([A5, A9, A12, A22][report-a]): `the_tool_list_is_held`, `arguments_are_read_strictly_and_a_tool_there_is_not_is_an_error`, `an_agent_reads_and_files_only_as_the_user_lets_it` |
| V8.2.2 | 1 | Data access only with explicit permission (IDOR, BOLA) | accepted | Reading granted per client and case (DL6), the pattern library only when the user includes it in that grant (TP15, #900), filing per client (DL7), saving per client and session in the desktop (DL21), on a file only the allowed folders (MF3) ([A2, A3, A10, A22][report-a]): `while_open_is_for_every_session_until_the_case_changes`, `not_now_refuses_until_the_case_is_opened_again`, `the_library_is_read_only_when_the_user_included_it_with_reading`, `a_path_out_of_the_allowed_folders_is_refused`. Missing: the client is named by its unauthenticated MCP `clientInfo`, so a process holding the token that names itself as a granted client gets that client's grants: filing under the name, kept as a residual risk by SD10, and reading while the case is open, out of scope under SECURITY.md ([LK3][tm-b5]); accepted by the maintainer on 14 December 2026 (#1180) |
| V8.2.3 | 2 | Field-level access only with explicit permission (BOPLA) | not applicable | No permission is per field (V8.1.2). What a proposal may hold is limited by command: no Undo, Redo, Restore or Accept (PP1, `pp1_a_proposal_does_not_hold_undo_redo_restore_or_accept`) |
| V8.3.1 | 1 | Authorization enforced at a trusted layer | met | The grants are held in the core (`crates/af-api/src/agents.rs`), the desktop's and the browser's worker's alike (WL1), not in the page: `an_agent_reads_and_files_only_as_the_user_lets_it`, `the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing` |
| V8.4.1 | 2 | Cross-tenant controls | not applicable | Not multi-tenant: each installation is one user's |

## V9 Self-contained Tokens

No self-contained token is made or accepted: no JWT, PASETO or SAML. The
web link's proofs are MACs over nonces, not tokens carrying claims.

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V9.1.1 | 1 | Tokens validated by signature or MAC | not applicable | No self-contained tokens |
| V9.1.2 | 1 | Token algorithms from an allowlist, not `none` | not applicable | No self-contained tokens |
| V9.1.3 | 1 | Token keys from trusted sources | not applicable | No self-contained tokens |
| V9.2.1 | 1 | Token validity time checked | not applicable | No self-contained tokens |
| V9.2.2 | 2 | Token type and purpose checked | not applicable | No self-contained tokens |
| V9.2.3 | 2 | Token audience checked | not applicable | No self-contained tokens |
| V9.2.4 | 2 | Audience restriction when a key serves several | not applicable | No self-contained tokens |

## V10 OAuth and OIDC

Assurance Forge is no OAuth client, resource server or authorization server,
and no OpenID provider or relying party. MCP's own authorization (OAuth) is
for its HTTP transport; af-mcp speaks only stdio, to which it does not apply.

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V10.1.1 | 2 | Tokens sent only to components that need them | not applicable | No OAuth |
| V10.1.2 | 2 | Values accepted only from the flow this agent started | not applicable | No OAuth |
| V10.2.1 | 2 | OAuth client protected against CSRF (PKCE, state) | not applicable | No OAuth client |
| V10.2.2 | 2 | OAuth client defends against mix-up | not applicable | No OAuth client |
| V10.3.1 | 2 | Resource server checks the audience | not applicable | No resource server |
| V10.3.2 | 2 | Resource server decides from delegated claims | not applicable | No resource server |
| V10.3.3 | 2 | Resource server identifies users by claims that cannot be reassigned | not applicable | No resource server |
| V10.3.4 | 2 | Resource server checks authentication strength | not applicable | No resource server |
| V10.4.1 | 1 | Redirect URIs matched exactly | not applicable | No authorization server |
| V10.4.2 | 1 | Authorization codes used once | not applicable | No authorization server |
| V10.4.3 | 1 | Authorization codes short-lived | not applicable | No authorization server |
| V10.4.4 | 1 | Only the grants a client needs | not applicable | No authorization server |
| V10.4.5 | 1 | Refresh token replay mitigated | not applicable | No authorization server |
| V10.4.6 | 2 | PKCE required | not applicable | No authorization server |
| V10.4.7 | 2 | Dynamic client registration controlled | not applicable | No authorization server |
| V10.4.8 | 2 | Refresh tokens expire absolutely | not applicable | No authorization server |
| V10.4.9 | 2 | Tokens revocable by the user | not applicable | No authorization server |
| V10.4.10 | 2 | Confidential clients authenticated on the back channel | not applicable | No authorization server |
| V10.4.11 | 2 | Only required scopes assigned | not applicable | No authorization server |
| V10.5.1 | 2 | ID token replay mitigated | not applicable | No OIDC client |
| V10.5.2 | 2 | User identified by a claim that cannot be reassigned | not applicable | No OIDC client |
| V10.5.3 | 2 | Authorization server metadata issuer checked | not applicable | No OIDC client |
| V10.5.4 | 2 | ID token audience checked | not applicable | No OIDC client |
| V10.5.5 | 2 | Back-channel logout protected | not applicable | No OIDC client |
| V10.6.1 | 2 | Only safe response modes | not applicable | No OpenID provider |
| V10.6.2 | 2 | Forced logout mitigated | not applicable | No OpenID provider |
| V10.7.1 | 2 | Consent for each authorization request | not applicable | No authorization server |
| V10.7.2 | 2 | Consent prompts say clearly what is consented to | not applicable | No authorization server |
| V10.7.3 | 2 | Users review, change and revoke consents | not applicable | No authorization server |

## V11 Cryptography

What the project uses, and for what, is [the cryptographic
inventory][tm-crypto]. It has no cryptography of its own and encrypts
nothing.

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V11.1.1 | 2 | Key management policy and lifecycle, after a standard | met | [Key management][tm-keys], accepted by the maintainer on 13 December 2026: one rule for every secret, after NIST SP 800-57 Part 1 Rev. 5, and each secret's making, use, keeping, cryptoperiod and destruction, the deploy tokens' no expiry (decided 12 December 2026) among them |
| V11.1.2 | 2 | Cryptographic inventory kept | met | [Cryptography][tm-crypto]: each key, algorithm and use, and whether it protects a secret |
| V11.2.1 | 2 | Industry-validated implementations | met | No cryptography of the project's own: `getrandom`, `hmac`, `sha2` and `subtle` (RustCrypto) and WebCrypto in the page ([cryptography][tm-crypto]). No FIPS-validated module is claimed |
| V11.2.2 | 2 | Crypto agility: algorithms and keys replaceable | met | [Key management][tm-keys], the rule accepted by the maintainer on 13 December 2026: every key can be replaced at any time; the algorithms are changed only by a release, af-mcp and the interface together for the pairing, which has no version, so a mismatch is refused both ways (AF-MCP-021), never accepted; a digest is kept only in a review report, whose format is versioned (RR3); nothing is encrypted |
| V11.2.3 | 2 | At least 128 bits of security | met | The token and the nonces have 256 bits; HMAC-SHA-256 and SHA-256; HMAC's key, the pairing code, has 130 bits, so a proof seen leaves an offline search of 130 bits (WL5; #920): `a_code_is_read_as_the_page_writes_it`, 'is 26 symbols of Crockford’s base 32, 130 bits from the browser’s generator, shown in groups of four and a last of two' (`ui/src/core/webAgents.test.ts`) |
| V11.3.1 | 1 | No insecure block modes or padding | not applicable | Nothing is encrypted by the project; TLS is the host's (V12.1.2) |
| V11.3.2 | 1 | Only approved ciphers and modes | not applicable | Nothing is encrypted by the project |
| V11.3.3 | 2 | Encrypted data protected against change | not applicable | Nothing is encrypted by the project |
| V11.4.1 | 1 | Only approved hash functions for cryptographic uses | met | SHA-256 and HMAC-SHA-256 (`sha2`, `hmac`; `a_proof_is_hmac_sha256_of_the_label_and_both_nonces`, with RFC 4231's test case 2). SHA-1 only inside the WebSocket opening RFC 6455 requires (`tungstenite`), and `DefaultHasher` only to notice a file changed on disk (S5); neither protects anything ([cryptography][tm-crypto]) |
| V11.4.2 | 2 | Passwords stored with a password hashing function | not applicable | No passwords |
| V11.4.3 | 2 | Integrity hashes collision-resistant, 256 bits | met | A case's state is named by SHA-256 of its strict XMI (`af_review::report::digest`, RR4; checked against the case by `rr4_what_comes_back_is_checked_against_the_case_as_it_is`), and the recovery copy's base likewise (`the_digest_is_sha256_in_hex`, of the recovery copy's digest). The 64-bit `DefaultHasher` guards against another program's change, not an adversary (S5) |
| V11.4.4 | 2 | Keys from passwords by a key-stretching KDF | not applicable | No key is derived from a password. The pairing code is 130 random bits used as HMAC's key, not a password a person chose |
| V11.5.1 | 2 | Non-guessable values from a CSPRNG, 128 bits | met | af-link's token, 256 bits from `getrandom`; the web link's nonces, 256 bits ([cryptography][tm-crypto]). The pairing code, 26 symbols of 5 bits, 130 bits from `crypto.getRandomValues` ('is 26 symbols of Crockford’s base 32, 130 bits from the browser’s generator, shown in groups of four and a last of two', `ui/src/core/webAgents.test.ts`; WL5; #920) |
| V11.6.1 | 2 | Approved public-key algorithms | not applicable | No public-key cryptography of the project's; TLS is the host's (V12.1.2) |

## V12 Secure Communication

No code of the project's makes a network connection beyond the computer
(RA1; [communication][tm-comm]). The only TLS is the web build's host's,
Cloudflare's.

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V12.1.1 | 1 | Only TLS 1.2 and 1.3 | met | The zone's minimum is TLS 1.2, set by the maintainer on 13 December 2026 (step 6 of [In Cloudflare](web-hosting.md#in-cloudflare)): TLS 1.0 and 1.1 are refused with the protocol version alert, 1.2 and 1.3 accepted ([the live host](#the-live-host-13-december-2026)). `site.mjs live` checks it after each deploy, as a warning on the run, a zone setting failing no deploy (`hostProblems`, `liveCheck`: 'the host is checked for its TLS versions and certificate, the redirect, TRACE and listings', "the deploy fails for what the repository sets, and only reports the zone's settings") |
| V12.1.2 | 2 | Only recommended cipher suites | accepted | The strongest are preferred (ECDHE with AES-GCM or ChaCha20-Poly1305), and nothing below TLS 1.2 is spoken (V12.1.1). On TLS 1.2 the host also accepts CBC suites with SHA-1 and RSA key exchange without forward secrecy ([the live host](#the-live-host-13-december-2026)), Cloudflare's defaults, which it lets be restricted only with Advanced Certificate Manager, a paid add-on. Accepted in writing by the maintainer on 13 December 2026, and counted so by their decision of 14 December 2026 (#1180); the release checkpoint, SR15, looks at it again ([web hosting](web-hosting.md#the-host)) |
| V12.1.3 | 2 | mTLS client certificates validated | not applicable | No client certificates |
| V12.2.1 | 1 | TLS for every external HTTP service, no fallback | met | The site over HTTPS alone: plain HTTP is a `301` to the same address over HTTPS, with HSTS of two years ([the live host](#the-live-host-13-december-2026)); checked after each deploy by `site.mjs live`. The application calls no external service (RA1) |
| V12.2.2 | 1 | Publicly trusted certificates | met | Google Trust Services (WE1), made and renewed by Cloudflare, for the zone and `daily.`, trusted by OpenSSL's and Node's default stores ([the live host](#the-live-host-13-december-2026)); `site.mjs live` connects with Node's defaults, which refuse a certificate not trusted for the name |
| V12.3.1 | 2 | Every connection encrypted | accepted | Nothing leaves the computer (RA1); af-link is a pipe or socket for the user alone ([LK1][tm-b5]). The web link is plain `ws://` on 127.0.0.1 (V4.4.1, GP13), accepted in writing by the maintainer on 14 December 2026 (#1180)) |
| V12.3.2 | 2 | TLS clients validate certificates | not applicable | No TLS client: no HTTP client in the project's crates (RA1) |
| V12.3.3 | 2 | Internal HTTP-based services encrypted | accepted | The web link, af-mcp's one HTTP-based service, is `ws://` on the loopback address ([WB9][tm-b6], GP13), accepted in writing by the maintainer on 14 December 2026 (#1180)) |
| V12.3.4 | 2 | Internal TLS uses trusted certificates | not applicable | No internal TLS |

## V13 Configuration

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V13.1.1 | 2 | Communication needs documented | met | [Communication][tm-comm] |
| V13.2.1 | 2 | Components authenticated by short-term or per-service credentials | met | af-link by a token made for each instance (DL1, DL2): `a_wrong_token_or_another_instance_is_not_let_in`; the web link by a code made for each `pair` (WL5): `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped`; af-mcp on stdio is its agent's child |
| V13.2.2 | 2 | Components run with least privilege | met | The page has `core:default` alone ([PG2][tm-b2]; **Desktop configuration** job); af-mcp reaches only the allowed folders (MF3, `a_path_out_of_the_allowed_folders_is_refused`); the pipe is its owner's and SYSTEM's alone ([LK1][tm-b5]) |
| V13.2.3 | 2 | No default credentials | met | No credential is shipped: the token is made per instance (DL1) and the code per `pair` (WL5); `a_wrong_token_or_another_instance_is_not_let_in` |
| V13.2.4 | 2 | An allowlist of external resources | met | The desktop's `connect-src` allows its own origin and IPC alone (**Desktop configuration** job); af-mcp opens only the allowed folders (MF3). The web build's CSP allows its own origin and the web link's loopback address alone (`deploy/web/_headers`, `crates/xtask/tests/web_hosting.rs`, `deploy/web/site.test.mjs`), as the live host sends it ([the live host](#the-live-host-13-december-2026)) |
| V13.2.5 | 2 | The server's sources and destinations allowlisted | met | af-mcp loads files only from the allowed folders (MF3; [MC1][tm-b4]) and sends nothing but its answers; its web link listens only once `pair` is called, binding 127.0.0.1 (WL4; `nothing_listens_before_pair_and_a_code_that_is_not_one_is_refused`). af-desktop's af-link server reads nothing but its connections' lines and the files the user opens |
| V13.3.1 | 2 | Secrets in a secrets manager; none in source or artifacts | accepted | No secret in the repository or its history (**gitleaks**). The host's deploy tokens are GitHub Environment secrets, one to an environment, each able to edit one Worker, seen only by that environment's deploy job (held by `crates/xtask/tests/web_hosting.rs`, #906; set up on 12 December 2026, [web hosting](web-hosting.md)). af-link's token is made at run time and kept in a record only its owner can read ([LK10][tm-b5]), not in an operating system's secret store: AS3, accepted by the maintainer on 14 December 2026 (#1180) |
| V13.3.2 | 2 | Access to secrets least privilege | met | The instance record its owner's and SYSTEM's alone on Windows, a folder of mode 700 elsewhere: `the_pipe_and_the_record_are_the_users_alone`, `the_folder_the_record_and_the_socket_are_the_users_alone`; the pairing code in its tab's `sessionStorage`; each deploy token in its environment, seen by its deploy job alone, able to edit one Worker (#906, [key management][tm-keys]) |
| V13.4.1 | 1 | No source control metadata deployed | met | The desktop package embeds `ui/dist` alone (`frontendDist`, held by the **Desktop configuration** job). The web build's site is `ui/dist`, its header file and nothing else (`deploy/web/site.mjs stage`, tested by `deploy/web/site.test.mjs`); its Worker serves `public/` alone, and the live host answers `/.git/HEAD` with `404` ([the live host](#the-live-host-13-december-2026)) |
| V13.4.2 | 2 | Debug modes off in production | met | The interface's test-only switches act only in the `e2e` build, `?sample=` in development too, and the bundler leaves their code out of any other (TM3, accepted by the maintainer on 14 December 2026 (#1180)): `pnpm --dir ui build` fails when `ui/dist` names one (`ui/scripts/check-dist.mjs`, run in the **Interface** job; #902). The shells' three variables kept for the tests, `ASSURANCE_FORGE_INSTANCES` (af-link, where the instance record is kept), `ASSURANCE_FORGE_PAIRING_LIFETIME` and `ASSURANCE_FORGE_WEB_SILENCE` (af-mcp), are read only through `af_link::test_variable`, which a shipped build (release, without the `test-variables` feature the local desktop scripts use) compiles to nothing read (TM3, #920): `the_release_build_reads_no_test_variable`, `test_variable_reads_only_in_a_build_for_the_tests`. A release build that would load the development server's address, one whose Tauri has no `custom-protocol`, does not compile (`compile_error!` in `crates/af-desktop/src/main.rs`, SD15, #1180): the **Desktop** job's step 'A release build without custom-protocol is refused'. Devtools are off in a release build: the webview's own setting and the command that opens them are compiled in only in a debug build or with Tauri's `devtools` feature, which the **Desktop configuration** job refuses (`test_a_manifest_that_turns_devtools_on_is_refused`); the **Desktop** job's running release build has no such command for the page to call, while another answers (`crates/af-desktop/packaging/csp-check.mjs`; not checked: the key and the menu that open them, which the page cannot press). A debug build enforces no CSP; the release build's is checked running by the same probe (#1167; V3.4.3) |
| V13.4.3 | 2 | No directory listings | met | The host lists no folder: `/assets/` is a `404` with no body ([the live host](#the-live-host-13-december-2026)), the Worker's static assets having no listing; checked after each deploy by `site.mjs live`. The desktop and af-mcp serve no directory |
| V13.4.4 | 2 | HTTP `TRACE` not supported | met | The host answers `TRACE` with `405` ([the live host](#the-live-host-13-december-2026)); checked after each deploy by `site.mjs live`. af-mcp's web link takes only a WebSocket opening, which `tungstenite` refuses for any method but `GET` (`WrongHttpMethod`), with no test of its own here |
| V13.4.5 | 2 | Documentation and monitoring endpoints not exposed | met | No endpoint but the web link's `/`, every other path refused (WL3, `only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in`); the build has no source maps (`ui/vite.config.ts` turns none on) |

## V14 Data Protection

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V14.1.1 | 2 | Sensitive data identified and classified | met | [Data][tm-data]: each item at the level case, secret or setting |
| V14.1.2 | 2 | Protection requirements per level documented | met | [Data][tm-data]: what each level, case, secret and setting, requires wherever it is kept (where, leaving the machine, logs, URLs, lifetime, integrity, at rest), and each item's place, retention and removal |
| V14.2.1 | 1 | No sensitive data in URLs | met | No URL carries a case, the token or the code: the pairing code is never sent (WL5), the web link dials `ws://127.0.0.1:47613/` (WL2), and `?sample=` names a sample file, served only by the development and preview servers ([the web link][weblink]) |
| V14.2.2 | 2 | Sensitive data not cached in server components | not applicable | No server handles a case |
| V14.2.3 | 2 | Sensitive data not sent to untrusted parties | met | No telemetry, analytics or HTTP client (RA1); the desktop's `connect-src` its own origin and IPC alone (**Desktop configuration** job); a case reaches an agent only by the user's grant (DL6) or an allowed folder (MF3) ([LLM02](owasp.md#owasp-top-10-for-llm-applications-2025)) |
| V14.2.4 | 2 | Data controls implemented as documented | met | What [data][tm-data] and [logs][tm-logs] define holds: no case text in af-mcp's log or the security log (`a_cases_text_comes_back_only_in_the_fields_that_carry_it`, `grants_and_filings_are_logged_without_the_cases_text`); the browser keeps the latest 10 files (`ui/src/core/webRecent.test.ts`); a recovery copy goes when saved (`ui/src/core/webRecovery.test.ts`) |
| V14.3.1 | 1 | Authenticated data cleared when the session ends | not applicable | No login session. What the browser keeps is the user's working copies, kept on purpose ([data][tm-data], [BS3][tm-b7]); the pairing code is forgotten when Agents (MCP) is turned off ('dials nothing until Agents (MCP) is on, and stops when it is turned off', `ui/src/core/webAgents.test.ts`) |
| V14.3.2 | 2 | Anti-caching headers | not applicable | No HTTP response carries sensitive data: the host serves only the build, and a case is opened from disk |
| V14.3.3 | 2 | No sensitive data in browser storage | accepted | By design the web application keeps case copies (recent files, patterns, recovery copies) in IndexedDB, settings in `localStorage` and the pairing code in `sessionStorage` ([data][tm-data], [BS1 to BS3][tm-b7]). [The installation, configuration and security guide](guide.md#in-your-browser-web-application) (SR13) tells the user what is kept, and [how to remove it](guide.md#in-the-browser); keeping it is AS4, accepted by the maintainer on 14 December 2026 (#1180) |

## V15 Secure Coding and Architecture

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V15.1.1 | 1 | Remediation time frames documented | met | [SECURITY.md, remediation time frames][security-md] (SD22) |
| V15.1.2 | 2 | SBOM of every third-party library, from trusted repositories | met | The **SBOM** job, CycloneDX for each crate, the interface and the website's files, every run; crates from crates.io alone (**cargo-deny**, `deny.toml` sources); packages locked with their integrity hashes ([DE1, DE2][tm-b10]). The release's SBOM per artifact is SR12's |
| V15.1.3 | 2 | Resource-demanding functions documented | met | [Resource-demanding functions][tm-resources] |
| V15.2.1 | 1 | No component past its remediation time frame | accepted | Gated by **cargo-deny** and **osv-scanner** on every change. #690 (`glib` 0.18 unsound, `proc-macro-error` unmaintained and run at build time only; Linux, upstream) is accepted in writing for 1.0 by the maintainer on 25 December 2026 (SD9), its reach checked that day: of the source of every crates.io package in the Linux build only `glib` itself names the faulty function, and nothing calls it |
| V15.2.2 | 2 | Defences against loss of availability | accepted | The limits held by tests: [FL2][tm-b1], [MC7][tm-b4], [LK8][tm-b5], [WB8][tm-b6]; the core off the page's thread, a panic refused and the thread going on ([PG3][tm-b2]). Missing: a case file within the limits that was made to be slow can still hold the application up for half a minute or longer; such files are timed each week, and the run fails when one takes over two minutes. Accepted in writing by the maintainer on 31 December 2026 (#1913): it delays the user and damages nothing |
| V15.2.3 | 2 | Production holds only required functionality | met | The interface's test-only switches only in the `e2e` build, checked in `ui/dist` (`ui/scripts/check-dist.mjs`, #902); the shells' test variables only in a build for the tests (`af_link::test_variable`, #920) (TM3, accepted by the maintainer on 14 December 2026 (#1180)); the development server's origins only in a debug af-mcp (WL3, decided by the maintainer on 14 December 2026 (#1180): `a_released_af_mcp_lets_in_only_the_deployed_sites`). The desktop's release build has no devtools and cannot be built to load the development server (SD15, #1180: the checks in V13.4.2) |
| V15.3.1 | 1 | Only the required fields returned | met | A case's text reaches an agent only in the fields that carry it (MF10), answers paged (MF6): `a_cases_text_comes_back_only_in_the_fields_that_carry_it`, `the_tree_is_cut_to_its_depth_and_paged_and_a_cap_is_refused` |
| V15.3.2 | 2 | Backend calls do not follow redirects | not applicable | No backend call to a URL (RA1) |
| V15.3.3 | 2 | No mass assignment | met | Closed schemas, an unknown field refused (MF9, RR3); a proposal's commands from the edit vocabulary less Undo, Redo, Restore and Accept (PP1): `every_tool_takes_a_closed_object_and_answers_one` (each schema closed), `a_call_is_read_strictly_naming_the_argument_wrong` (an unknown argument refused), `rr3_each_refusal_fires_and_the_report_reads_without_it`, `pp1_a_proposal_does_not_hold_undo_redo_restore_or_accept` |
| V15.3.4 | 2 | Original IP address passed correctly through proxies | not applicable | No proxy, and no decision by IP address |
| V15.3.5 | 2 | Types checked; strict comparisons | met | Rust's types (**Rust** job); TypeScript `strict` (`ui/tsconfig.app.json`), checked by `pnpm --dir ui check` in the **Interface** job; loose equality appears only as `!= null`. No lint enforces `===` |
| V15.3.6 | 2 | No prototype pollution | met | The **CodeQL (javascript-typescript)** job's `security-extended` queries, prototype pollution among them, with no open alert (code scanning, read 9 December 2026); the worker takes only calls of its own shape (V3.5.5) |
| V15.3.7 | 2 | No HTTP parameter pollution | not applicable | No server reads a request's parameters. The page itself reads `?sample=` (in every build; the samples are served only by the development and preview servers) and, in the `e2e` build alone, its test switches (TM3) |

## V16 Security Logging and Error Handling

The logs are [the threat model's inventory][tm-logs]. The desktop keeps a
security event log (SD13); af-mcp logs to its standard error in the same
form, a line of JSON with its UTC time (SD13, changed on 14 December 2026);
the web application keeps none, and what an agent is refused there is on
af-mcp's log.

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V16.1.1 | 2 | Log inventory | met | [Logs][tm-logs] |
| V16.2.1 | 2 | Each entry says when, where, who, what | met | Both logs, in one form (`af_link::log`): the security event log's UTC time, code, client and session ([LK9][tm-b5]; `agents_turned_on_and_off_are_logged`, `each_connection_to_the_link_is_logged`), and af-mcp's lines on stderr the same, with af-mcp's session and the tool, refusal or web link event (SD13, changed by the maintainer on 14 December 2026 (#1180)): `a_line_has_the_security_logs_form_with_a_utc_time`, `af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token`. The browser keeps no log of its own; what an agent is refused there af-mcp logs (V16.3.2) |
| V16.2.2 | 2 | Timestamps in UTC | met | `times_are_utc_to_the_second` (`crates/af-link/src/log.rs`, the one function both logs stamp with); the time is the operating system's clock, read by the shell that writes the line; af-mcp's lines checked by `af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token` |
| V16.2.3 | 2 | Logs only where the inventory says | met | [Logs][tm-logs]: af-mcp's stderr, af-desktop's stderr, the Agents dialog's list in memory, the security event log; no log leaves the machine (RA1) |
| V16.2.4 | 2 | A common log format | met | The security event log and af-mcp's stderr are both JSON lines of one form, time, code, client and session first, with the codes of `af_link::log::codes` (SD13, changed by the maintainer on 14 December 2026 (#1180); MF12): `each_connection_to_the_link_is_logged` reads the desktop's back; `a_line_has_the_security_logs_form_with_a_utc_time`, `af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token` and the web link's tests read af-mcp's |
| V16.2.5 | 2 | Sensitive data logged by its protection level | met | Never a case's text, never the token: an entry holds time, code, client, session, need, answer, tool and refusal (`af_desktop::security_log`); `grants_and_filings_are_logged_without_the_cases_text`; af-mcp's log in `a_cases_text_comes_back_only_in_the_fields_that_carry_it`; never af-link's token nor the pairing code, as given or as read, nor a proof: `af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token`, `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped` |
| V16.3.1 | 2 | Every authentication logged, success and failure | met | af-link: each connection let in, and each one refused (AF-SEC-003 to 006), the once-a-minute cap removed (SD13, changed by the maintainer on 14 December 2026 (#1180)): `each_connection_to_the_link_is_logged`. The web link, on af-mcp's log: a page paired (AF-SEC-020) and each refusal, before the WebSocket opened with its `Origin` (021), at the pairing with its code (022: AF-MCP-020, 021, 022), no greeting (023), the code dropped (024): `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped`, `one_page_at_a_time_and_the_page_dials_again_with_its_code`, `only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in` |
| V16.3.2 | 2 | Failed authorization logged | met | In the desktop, a grant refused and a filing refused (AF-SEC-008, 010): `a_grant_refused_is_logged`, `grants_and_filings_are_logged_without_the_cases_text`. af-mcp logs each call refused with its code (AF-SEC-018), on a file a path out of the allowed folders (AF-MCP-002), and in the browser, which keeps no log, a read before the user's grant (AF-MCP-004) and every other refusal the page gives: `af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token`, `the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing` (SD13, changed by the maintainer on 14 December 2026 (#1180)) |
| V16.3.3 | 2 | Documented security events and bypass attempts logged | met | SD13's events are logged ([LK9][tm-b5]); an agent's refused arguments (AF-MCP-011), a stale `state` (AF-MCP-006) and every other refusal on af-mcp's log with its time, client and session, on a file, over the link and in the browser (SD13, changed by the maintainer on 14 December 2026 (#1180); MF12): `af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token`, `a_tool_name_cannot_forge_a_line_of_the_log` |
| V16.3.4 | 2 | Unexpected errors and control failures logged | accepted | A panic is refused with a code and the thread goes on; a trapped core refuses every call after ([PG3][tm-b2]). The desktop writes a page's command or an agent's call that panicked to the security event log (AF-SEC-016: the command or the client, session and tool, where in the source the panic began, and its message only when Rust hands it over as fixed text (a `panic!` or `assert!` with a literal and nothing to format, an `unwrap` of `None`, an overflow), never one formatted as the program ran, nor an `expect`'s, which may quote the case), and a panic outside them (an `async` command on Tauri's runtime, a thread of its own) with no command, or, when the log cannot take it (not kept yet, or being written on the thread that panicked), one line on standard error; af-mcp writes its call's, and any other, to its standard error as a line of the security event log's form (AF-SEC-016), the call refused with AF-MCP-046 (#920): `a_command_that_panics_leaves_one_entry_in_the_security_log`, `a_call_that_panics_is_refused_and_leaves_one_entry_in_the_security_log` (af-desktop), `a_call_that_panics_is_refused_and_leaves_one_line_with_its_place` (af-mcp), `a_panic_outside_the_commands_catch_leaves_one_entry_in_the_security_log` (af-desktop), `a_message_formatted_as_it_ran_is_not_kept`, `a_panic_outside_catch_is_heard_once_and_one_inside_is_not`, `a_panic_not_recorded_is_written_on_standard_error` (`af_link::panics`), `a_panic_waits_for_another_threads_write_but_not_its_own` (af-desktop). Missing: the browser keeps no log (SD13): a trapped core is told to the page, which refuses every call after with `core-poisoned` and writes it nowhere; the WebAssembly has no standard error, so the panic's message goes nowhere; accepted by the maintainer on 14 December 2026 (#1180) |
| V16.4.1 | 2 | Log data encoded against log injection | met | Both logs are written by one function, `af_link::log::line`: JSON by `serde_json`, and every control character, line or paragraph separator and direction mark or override as an escape, so a client's name, a tool's name or an `Origin` can neither start a line nor make one read as another. af-mcp cuts a client's text besides: an unknown tool's name to 64 characters, the protocol's error, which may quote what the client sent, to 1,024, and a name to 256 bytes. af-link writes no log. `a_line_is_one_line_of_json_that_reads_back_as_written`, `a_tool_name_cannot_forge_a_line_of_the_log`, `a_clients_text_is_cut_and_written_on_one_line` |
| V16.4.2 | 2 | Logs protected from access and change | accepted | The security event log is in the user's data folder, kept from other accounts by the operating system ([logs][tm-logs]); af-mcp's log is its client's to keep. The user's own processes can change the file, and nothing shows that they did; such a process is out of scope (SECURITY.md): AS5, accepted by the maintainer on 14 December 2026 (#1180) |
| V16.4.3 | 2 | Logs sent to a separate system | not applicable | A desktop application with no service; nothing leaves the machine without the user's consent (RA1). An organization collects the log file itself if it wants |
| V16.5.1 | 2 | Generic messages; no stack traces or internals | met | Refusals are codes with arguments, never a stack or a case's text (MF10, MF15): `an_unknown_command_and_a_panic_are_refused_and_the_thread_goes_on`, `a_cases_text_comes_back_only_in_the_fields_that_carry_it` |
| V16.5.2 | 2 | Secure when external resources fail | met | A link or web link that drops: a read sent again, a change never ([LK7][tm-b5], [WB7][tm-b6]): `a_read_is_tried_again_and_a_change_is_never_sent_twice`, `a_call_not_answered_in_time_is_given_up_and_the_link_not_used_again` |
| V16.5.3 | 2 | Fails closed | met | An edit applied whole or refused whole ([P1][report-p]); no grant until given ([A1, A2][report-a]); an unknown argument refused, not ignored (MF9); after a panic that may have left the case half changed, every call refused, an agent's too, a read or a save (AF-MCP-047, [PG3][tm-b2], #1144): `a_proposal_is_refused_whole_naming_what_is_wrong`, `an_agent_reads_and_files_only_as_the_user_lets_it`, `arguments_are_read_strictly_and_a_tool_there_is_not_is_an_error`, `after_a_page_command_panicked_an_agents_save_and_read_are_refused_and_write_nothing`, `after_an_agents_call_panicked_every_call_after_it_is_refused` (af-desktop), `after_a_call_panicked_every_call_is_refused_and_none_runs` (af-mcp) |

## V17 WebRTC

| Id | L | Requirement | Status | Evidence, or why |
|---|---|---|---|---|
| V17.1.1 | 2 | TURN reaches no reserved addresses | not applicable | No WebRTC: no TURN, media or signalling server |
| V17.2.1 | 2 | DTLS key managed by policy | not applicable | No WebRTC |
| V17.2.2 | 2 | Approved DTLS suites and SRTP profile | not applicable | No WebRTC |
| V17.2.3 | 2 | SRTP authentication checked | not applicable | No WebRTC |
| V17.2.4 | 2 | Malformed SRTP survived | not applicable | No WebRTC |
| V17.3.1 | 2 | Signalling survives a flood | not applicable | No WebRTC |
| V17.3.2 | 2 | Signalling survives malformed messages | not applicable | No WebRTC |

## Decisions proposed by this page

Readings this page takes that no decision recorded. Each is proposed, for the
user to confirm or change, but where it says it was accepted; a row resting on
one names it.

| | Proposed | Why |
|---|---|---|
| AS1 | **V6 and V7 are about people signing in, and are not applicable.** af-link's token and the web link's pairing code authenticate one process to another; they are assessed under V4.4.3, V11 and V13.2.1, and each V6 row they resemble says how they compare | ASVS's authentication and session chapters assume accounts and logins; the application runs as the operating system's user and has neither. Assessing the pairing code as a multi-factor code would hold it to rules for something it is not, and the requirements that do fit it (its entropy, its lifetime, its five wrong proofs) are assessed where they apply |
| AS2 | **Accepted by the maintainer on 14 December 2026 (#1180).** **A file's content decides, not its extension** (V5.2.2). The dialogs offer the expected extensions, and a file dropped or named on the command line is read whatever its name, strictly, and refused by its content | Every file is parsed strictly by its content, and refused whole if it is not what it must be (D8, RR3, R1); refusing a valid case for its name adds no safety and refuses files other tools name `.xml` |
| AS3 | **Accepted by the maintainer on 14 December 2026 (#1180).** **af-link's token is kept in a file only its owner can read, not in an operating system's secret store** (V13.3.1) | The token is made when Agents (MCP) is turned on and removed when it is off; af-mcp, a separate process, must find it. The record's access list (SR5) keeps other accounts out, and a process of the same user is out of scope (SECURITY.md) |
| AS4 | **Accepted by the maintainer on 14 December 2026 (#1180).** **The web application keeps the user's case copies in the browser** (V14.3.3): recent files, patterns and recovery copies in IndexedDB, settings in `localStorage`, the pairing code in `sessionStorage` | A static page with no server has nowhere else to keep them; they are the user's own working copies, in the page's origin alone (BS1). [The guide](guide.md#in-your-browser-web-application) (SR13) says what is kept and how to remove it |
| AS5 | **Accepted by the maintainer on 14 December 2026 (#1180).** **The security event log is protected by the account's file permissions, not made tamper-evident** (V16.4.2) | Only a process of the same user can change it, which SECURITY.md puts out of scope; the log is for the user's own audit (SD13) |
| AS6 | **Accepted by the maintainer on 13 December 2026. Cloudflare's own answers are not the application's responses** (V3.4.1, V4.1.1): its edge answers `TRACE` with a `405` of its own, before the Worker, with none of the header file's headers, no HSTS and `text/html` without a charset | No browser sends `TRACE` (the Fetch standard forbids it), so no page is shown from that answer and nothing runs in it; every response the site serves carries the header file's HSTS and its types. The zone's HSTS, enabled the same day for the website at the apex, does not reach that answer ([web hosting](web-hosting.md#in-cloudflare), step 7) |

[tm-b1]: threat-model.md#b1-the-users-files
[tm-b2]: threat-model.md#b2-the-page-and-the-core
[tm-b3]: threat-model.md#b3-the-system-webview-and-the-native-boundary
[tm-b4]: threat-model.md#b4-the-agent-and-af-mcp-on-stdio-and-the-folders-allowed-to-it
[tm-b5]: threat-model.md#b5-af-mcp-and-the-desktop-over-af-link
[tm-b6]: threat-model.md#b6-af-mcp-and-the-page-over-the-web-link
[tm-b7]: threat-model.md#b7-browser-storage
[tm-b8]: threat-model.md#b8-the-hosting-and-its-deploy
[tm-b9]: threat-model.md#b9-exports-and-copies-the-user-gives-away
[tm-b10]: threat-model.md#b10-dependencies-datum-and-the-catalogue
[tm-data]: threat-model.md#data-v1411-v1412
[tm-comm]: threat-model.md#communication-v1311
[tm-crypto]: threat-model.md#cryptography-v1112
[tm-keys]: threat-model.md#key-management-v1111-v1122
[tm-logs]: threat-model.md#logs-v1611
[tm-inputs]: threat-model.md#inputs-and-their-validation-rules-v211-to-v213
[tm-authz]: threat-model.md#authorization-v811-v812
[tm-resources]: threat-model.md#resource-demanding-functions-v1513
[tm-gaps]: threat-model.md#gaps
[weblink]: owasp.md#the-web-link
[report-a]: releases/1.0.md#permissions-and-approval-boundaries-items-3-and-4
[report-p]: releases/1.0.md#preservation-item-5-and-never-changing-an-argument-silently
[security-md]: https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#remediation-time-frames
