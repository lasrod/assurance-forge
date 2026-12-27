# The security architecture and the threat model

**Authority: the maintainer's own assessment, checked against the code.**
This page is item 1 of [Security for 1.0](../roadmap/security-1-0.md)
(step SR3, issue #712), in the form SD5 decided: the security architecture
first (the components, the data flows, the trust boundaries and the
inventories ASVS asks to be documented), then the threats of each trust
boundary by STRIDE, then #712's ten threats, each pointing to the rows that
answer it. It is also #712's "Security Whitepaper": one page, not two.

Written on 8 December 2026 against `main` at `901dd811`. It is not an
independent assessment. The decisions it names (MF, DL, WL, DI, RA, SD and
the others) are recorded where they were made, chiefly in
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and [Milestones 4 and 5](../roadmap/review-and-agents.md); they are cited
here, not copied. Where the standing assessment is, by standard and chapter,
is [OWASP: the plan and the self-assessment](owasp.md).

**How to read a threat row.** Each row names the threat, the decisions that
answer it, and the test or check that holds them: a test by its name (a Rust
`fn`, or a test file of the interface), or a CI job. A row whose threat no
existing test or check holds says so in bold and names its gap
([Gaps](#gaps)). STRIDE is marked by its letters: **S**poofing,
**T**ampering, **R**epudiation, **I**nformation disclosure, **D**enial of
service, **E**levation of privilege. A row's id names its boundary: FL the
user's files, PG the page and the core, NB the native boundary, MC af-mcp on
stdio, LK af-link, WB the web link, BS browser storage, HO the hosting, EX
exports, DE dependencies, RL the build and release path; GP a gap, TM a
decision this page proposes. They are this page's own, apart from the
decisions it cites (R4 is the recovery plan's, RL4 a row here).

## What is protected, and what is assumed

**The assets.** The user's safety cases and what is said of them: the case
files, their recovery copies, review reports, exports, and the copies a
browser keeps. A safety case is sensitive engineering data, and one that
silently changed is a safety problem (SECURITY.md). Then the two secrets
(af-link's token and the web link's pairing code), the user's consent (the
settings and the grants), and the integrity of what is shipped.

**The assumptions.**

- The user's account and computer are not compromised. A process running
  as the user can already read and write the user's files; SECURITY.md puts
  that out of scope, and this model does not try to defend against it.
- The user's agent, and the model it reaches, are outside Assurance Forge.
  The application calls no provider and holds no key (RA1). What an agent
  reads it sends to the model its user set up (RA11): reading a case is
  granted by the user for that reason (DL6), and on a file the folders the
  user allowed are the consent (RA8, MF3).
- A case file, a review report and a pattern file may come from someone
  else, and are untrusted input. So is every argument an agent sends.
- The browser and the system WebView enforce their own rules (the same-origin
  policy, the CSP the page is given) and are kept up to date by their
  vendors or the operating system.

**Out of the model.** The C++ application on the `cpp` branch (nothing of it
ships in 1.0); the maintainer's own checks (`scripts/nightly/`), which run
on the maintainer's machine and ship nothing; the documentation site.

## The components

| Component | What it is | Runs as | Reaches the outside world |
|---|---|---|---|
| The interface (`ui/`) | React and DATUM; draws the render model on a canvas | Inside the system WebView (desktop) or the browser's page (web) | Only through its shell: Tauri commands, or the worker and the browser's storage |
| The core (`sacm` to `af-api`, with `af-agent`, `af-review`, `af-layout`, `af-export` and the rest) | Reading, checking, editing and writing SACM; the review; what an agent may ask and is answered | Inside the shell's process: native in `af-desktop` and `af-mcp`, WebAssembly in a Web Worker (`af-wasm`) | Never: it builds for `wasm32-unknown-unknown` and does no I/O (ARCHITECTURE's first rule) |
| `af-desktop` | The Tauri shell: files, dialogs, recent files, the recovery copy, the link's server | The user, on the desktop | The file system, the system WebView, af-link |
| `af-wasm`, `af-export-wasm` | The core and the export packer as WebAssembly, in a worker | The page's origin, in the browser | Nothing but the page |
| `af-mcp` | The MCP server the user's agent launches, over stdio | The user, a child of the agent's client | The allowed folders (MF3), every path in them resolved a part at a time, a link to another computer refused before it is followed (MC16, `paths`), af-link, a loopback WebSocket once `pair` is called (WL4) |
| `af-link` | The link between af-mcp and the desktop: a named pipe or Unix socket, an instance record with a token | Inside `af-desktop` (server) and `af-mcp` (client) | The record's folder and the pipe or socket |
| `af-files` | A file written whole or not at all (`write_whole`, which the desktop's save uses, following a link as S4 says); for af-mcp, a file written and read at a path checked just before, never through a link (`replace_whole`, `read_here`) | Inside `af-desktop` and `af-mcp` | The file system |
| The desktop packages, the plugin and the bundle | NSIS, `.app`/`.dmg`, `.deb`/AppImage from the Tauri bundler; a Claude Code plugin and a Claude Desktop bundle carrying af-mcp (DI1 to DI15) | Installed by the user, for the user alone | On each release, with checksums and attestations; not signed |
| The web application's hosting | `app.assurance-forge.com` (releases) and `daily.assurance-forge.com` (`main`), static, built and deployed from this repository (SD20; decided by the user on 8 December 2026, #562): a Cloudflare Worker with no script, only the built interface and its headers (`deploy/web/`, [web hosting](web-hosting.md)) | A static host | Built (the **Web application** workflow); `daily.` live since 12 December 2026, `app.` from the next published release |

## The data flows and the trust boundaries

```mermaid
flowchart LR
    subgraph machine["The user's computer, the user's account"]
        files[("Case files, review reports,<br/>recovery copies, patterns")]
        subgraph desktopapp["af-desktop"]
            webview["Interface in the<br/>system WebView"] -- "B2: Tauri IPC" --> dcore["Core (native)"]
        end
        subgraph browser["The browser"]
            page["Interface on<br/>app. / daily. origin"] -- "B2: postMessage" --> worker["Core in a<br/>Web Worker"]
            store[("B7: IndexedDB,<br/>localStorage,<br/>sessionStorage")]
            page --- store
        end
        dcore -- "B1" --- files
        mcp["af-mcp"] -- "B1: allowed folders (MF3)" --- files
        mcp -- "B5: pipe or socket, token" --> dcore
        page -- "B6: ws://127.0.0.1, Origin, pairing code" --> mcp
        agent(["The user's agent<br/>(its client)"]) -- "B4: MCP over stdio" --> mcp
        native["B3: system WebView,<br/>Tauri's native code"] --- webview
    end
    agent -. "outside: its user's own account" .-> model(["The agent's model"])
    host["B8: the static host"] -- "HTTPS" --> page
    exports[/"B9: exports and reports<br/>the user gives away"/]
    dcore --> exports
    worker --> exports
    supply["B10, B11: dependencies, CI,<br/>release artifacts"] -.-> desktopapp
    supply -.-> host
```

| | Boundary | What crosses it | Trusted on each side |
|---|---|---|---|
| B1 | **The user's files** | Case files read whole into libSACM; saves; the recovery copy; review reports; pattern files; paths the native dialogs give | The application trusts no file's content; the user's file system permissions guard the files |
| B2 | **The page and the core**: Tauri IPC on the desktop, the worker's messages in the browser | Every query and command; bytes the page hands the shell (a dropped file, a report, the fonts) | The core trusts nothing the page sends but its own command vocabulary; the page trusts the core's answers |
| B3 | **The system WebView and the native boundary** | The page's rendering and script; Tauri's FFI into WebView2 (Windows), WebKitGTK through GTK 3 (Linux), WKWebView (macOS); dependencies' `unsafe` code | The operating system's WebView and its updates |
| B4 | **The agent and af-mcp on stdio, and the folders allowed to it** | MCP requests and answers; a case's text, and the text of a file it cites inside the allowed folders (MF26), to the agent; findings, marks and proposals, from it | af-mcp trusts nothing an agent sends; the agent is the user's, but may be misled by a case's text |
| B5 | **af-mcp and the desktop over af-link** | One JSON line per call and per reply; the token in the first | Only a process of the same user that holds the token (DL1, DL2) |
| B6 | **af-mcp and the page over the web link** | The pairing proofs, then af-mcp's calls and the page's replies over a loopback WebSocket | Only a page of an allowed origin (WL3) that proves the pairing code (WL5) |
| B7 | **Browser storage** on the two hosting origins | Copies of case files, recovery copies, pattern copies, settings, the pairing code | The page's origin alone (the browser's same-origin policy) |
| B8 | **The hosting and its deploy** | The built interface, from CI to the host, then to the user's browser over HTTPS | CI's build job holds no secret; a deploy job in a GitHub Environment holds the host's token and deploys only the attested site |
| B9 | **Exports and copies the user gives away** | A case's text in SVG, an interactive page, a website kit, Markdown, a review report | The reader of an export is someone else, on their own browser or site |
| B10 | **Dependencies, DATUM and the catalogue** | Crates from crates.io, packages from npm (DATUM's `@assurance-forge/datum-*` among them), GitHub Actions, the SCCG submodule | Each is checked and pinned; none is trusted beyond what the checks show |
| B11 | **The build and release path** | Source to CI to packages, the plugin, the bundle and the web build | The repository's ruleset and CI; release builds in CI from the tag, with attestations (SD18, SR12) |

## The inventories

The inventories ASVS asks to be documented (item 1 of the plan).
[The installation, configuration and security guide](guide.md) (SR13) is
built on the data inventory: what it tells the user is kept, and how to
remove it, follows these rows. Two rows were added on 15 December 2026,
found while writing it (#1279): the desktop's earlier copies and the
browser's kept reports.

### Data (V14.1.1, V14.1.2)

Three levels: **case** (a case's content and what is said of it: confidential
to the user, who decides who sees it), **secret** (lets a process act as an
agent of the user), **setting** (the user's choices, and names of people and
clients). Nothing is encrypted at rest by the application: each item is as
safe as the place it is kept.

| What | Level | Where | Kept for | Removed by |
|---|---|---|---|---|
| The case file | case | Where the user keeps it | The user's | The user |
| The recovery copy, desktop: the case's XMI and the review, in an envelope (R1) | case | `<file name>.af/recovery.json` beside the case, plain (R4) | While the case or the review has changes not saved (R3, RR8) | A save, a close the user chose, undo to the saved state |
| A recovery copy that could not be read, desktop | case | `<file name>.af/recovery.unreadable-<time>.json` (R7) | Never deleted by the application (R7) | The user, by hand |
| Another session's recovery copy, set aside before this session keeps its own beside the file it saved to, desktop (#1062) | case | `<file name>.af/recovery.earlier-<time>.json` | Until the user restores or discards it: offered when the file is next opened (#1088) | Restore or Discard in that question; one the core cannot read is renamed `recovery.unreadable-<time>.json` and kept, as R7 says; the user, by hand |
| The recovery copy, browser | case | IndexedDB `assurance-forge-recovery`, by the file's name (R4) | As the desktop's; one that could not be read is set aside under another key, never deleted (R7); one the storage did not give is set aside once read, until the user restores or discards it at a later open (#1747) | Clearing the site's data |
| The review's report handed over with Save, browser, in case the browser blocked its download (RR11) | case; names reviewers and agents' clients | IndexedDB `assurance-forge-reports`, by the case's name and its file's SHA-256 (`webRecovery.ts`) | Until the review is saved beyond doubt (Save Review, or Open Review… of that report) or, when the case is next opened, the user opens or discards it; one for a case never opened again stays; one for each tab that saved the case, offered one at each opening (#1821) | Open it or Discard when the case is opened; clearing the site's data |
| The review report and its Markdown (RR1, RR10) | case; names reviewers and agents' clients (RA3, MF8) | `<case>.review.json`, `.review.md` beside the case, or where the user chooses; af-mcp writes the report beside the case only (MF7) | The user's | The user |
| Recent files, desktop | setting (paths) | `recent.json` in the application's configuration folder (Tauri's `app_config_dir`) | The latest 10 | Clear recent files, on the start page |
| Recent files, browser: each file's bytes as opened, up to 32 MiB | case | IndexedDB `assurance-forge` (`webRecent.ts`) | The latest 10 | Clear recent files, on the start page; clearing the site's data |
| The pattern library, desktop: the folders kept | setting (paths) | `pattern-folders.json` in the configuration folder (TP9) | Until removed | Remove Folder in the Patterns tab |
| The copy of an AI tool's settings, desktop (DI16) | setting; may hold the keys the user gave that tool | Beside the settings, `<file>.before-assurance-forge-<n>`: the file (Claude Desktop, Codex) or our entry that went (Claude Code), the user's alone to read on macOS and Linux, as its folder says on Windows; removed again where nothing was changed, and the user told where it cannot be (NB8, #1764) | Until removed | The user, by hand |
| The pattern library, browser: each file's bytes | case | IndexedDB `assurance-forge-patterns` (`webPatterns.ts`) | Until removed | Remove from Library in the Patterns tab; clearing the site's data |
| Settings: the layout, panels, development mode (DL18), problem filters, the export's choices and splits by case file name and package id, the reviewer's name (RT10), View ▸ Draw shared elements once (#996), Agents (MCP) on or off and the clients always allowed to file (DL14), and the agents' settings: when an agent may challenge (CR11), the findings before the user is asked (#1151) and **Save when I accept a proposal** | setting | localStorage: on the desktop the WebView's data folder for the application's identifier (a release build on Windows: `webview-2` in it, #1225, #1722); in the browser the page's origin | Until changed | The application's menus; a client always allowed to file, **Ask before filing** in Review ▸ Agents… (#1280); clearing the site's or WebView's data |
| The pairing code (WL5) | secret | sessionStorage, for its tab; and in the user's agent, which the user gives it to for `pair`: its conversation, and so what the agent sends its model (RA11) | Good until a page pairs with it or 10 minutes pass; once a page has paired, the page forgets it when Agents (MCP) is turned off, and af-mcp keeps it until a new `pair` or its process ends | In the page, turning Agents (MCP) off or closing the tab; in af-mcp, a new `pair` or its end |
| The instance record: endpoint, 256-bit token, version (DL1) | secret | `%LOCALAPPDATA%\AssuranceForge\instances` (Windows: the folder's inherited ACL, the user, SYSTEM, administrators, DL13; the record its own, its owner and SYSTEM alone, SR5); `$XDG_RUNTIME_DIR/assurance-forge` or `~/.local/state/assurance-forge` (Linux), `~/Library/Caches/AssuranceForge/instances` (macOS), mode 700; the record names its socket, there, or in `/tmp/assurance-forge-<uid>` when the path would be longer than a socket's may be (#1204) | While Agents (MCP) is on | Turning it off; the application ending; af-mcp's `find` for a record nothing answers at |
| The security event log, desktop (SD13) | setting; names agents' clients and sessions, never a case's text | `security-events.jsonl` and `security-events.1.jsonl` in the application's data folder (Tauri's `app_data_dir`) | At most 512 KiB each; the older replaced when the newer is full | The user, by hand |
| The session: the document, undo, the review, the grants (DL14), each client's last 20 requests (DL10) | case | Memory of `af-desktop`, the browser's worker or `af-mcp` | The run, or the open case | Closing |
| A file a case cites, read for an agent's `cited_file` (MF26): at most 1 MiB, and the page of it given | case | Memory of `af-mcp`, for the call; then the agent's conversation and its model (RA11) | The call | Not kept by the application |
| The pattern library told to the core for agents: each pattern's source (`shipped`, `folder<n>`, `picked`), file name and text, never a path (TP15, #900) | case | Memory of `af-desktop` or the browser's worker | The run; replaced each time the page reads the library | Removing the folder or file in the Patterns tab; closing. An agent is shown it only when the user included it in the grant to read (`Include my pattern library`), until they stop it in the Agents dialog |
| Exports: SVG, the interactive page, the website kit, `.zip` | case; carry no reviewer's or agent's name (DX16) | Where the user chooses, or a download | The user's | The user |
| What the user copies: the pairing code, a review request's sentence (R9 of the UI text plan), a packet as JSON (development mode) | secret or case | The clipboard | The system's | The system |

What each level requires, wherever an item of it is kept (V14.1.2). Each
row of the inventory above, and each new one, meets its level's
requirements:

| Requirement | case | secret | setting |
|---|---|---|---|
| Kept | Only where the user puts it, or in the places above: beside the case, the page's origin, memory | Only in the places above, readable by the user alone: the instance record (LK10), the tab's `sessionStorage`, memory; the pairing code also in the user's agent, which the user gives it to (RA11) | The configuration folder or `localStorage`, the user's account's |
| Leaves the machine | Never by the application (RA1); to the user's agent only by the user's grant (DL6) or a folder the user allowed (MF3), to a reader only in an export the user makes | Never by the application; the pairing code only as the user gives it to their agent (RA11), never over the link it authenticates (WL5) | Never by the application; names of reviewers and clients only in a review report the user gives away (RA3) |
| In a log | Never ([logs](#logs-v1611)) | Never | A client's name and session in the security event log (SD13) |
| In a URL | Never (`?sample=` names a sample, not a case) | Never | Never |
| Lifetime | The user's; a copy the application makes is removed as the table says (a recovery copy when saved, recent files past the latest 10) | Its own, and no longer ([key management](#key-management-v1111-v1122)) | Until the user changes it |
| Integrity | Never changed silently: read strictly, written whole or not at all, never over a file changed on disk (P1, P6, S5); a change that cannot be made correctly is refused | Made by a CSPRNG and compared in constant time; never derived from another or reused | As the file system or the browser keeps it |
| At rest | Not encrypted by the application: as safe as the user's account and browser profile | Not encrypted: protected by the place's access (the record its owner's and SYSTEM's alone, mode 700; the tab) | Not encrypted |

### Communication (V13.1.1)

| From | To | How | Authenticated by |
|---|---|---|---|
| The page | The core | Tauri IPC (desktop), `postMessage` to a same-origin worker (browser) | The process or the origin |
| The user's agent | af-mcp | MCP over stdio (MF2) | Being its parent process |
| af-mcp | af-desktop | A named pipe for its owner and SYSTEM, or a Unix socket in a folder of mode 700: the records' or, under a long home folder, `/tmp/assurance-forge-<uid>`, checked as the user's alone (DL2, DL13, #1204) | The token (DL1) |
| The page | af-mcp | `ws://127.0.0.1:47613/` (WL2, WL4) | The `Origin` and `Host` (WL3), then the pairing code proved both ways (WL5) |
| The host (Cloudflare) | The page | HTTPS; HTTP only to redirect to it (SD16, SD20, [B8](#b8-the-hosting-and-its-deploy)) | The host's certificate, publicly trusted |

No code of the project's makes another connection: no HTTP client in the
project's crates, no telemetry, no update check (RA1; owasp.md V12). Tauri
links an HTTP client of its own into `af-desktop`; the page is given
`core:default` alone, no plugin that would reach it (the **Desktop
configuration** job).

The system's webview is a browser, and connects by itself. On Windows,
WebView2 asked Edge's configuration and update services
(`config.edge.skype.com`, `edge.microsoft.com`) and probed DNS over HTTPS
(`dns.google`) while the application was open, measured on 14 December 2026;
nothing of a case was seen in the addresses or headers logged. A release
build now starts it with arguments that stop this (NB7, #1225); release
0.4.0-alpha.1 does not have them. WKWebView on macOS and WebKitGTK on Linux
have not been measured.

### Cryptography (V11.1.2)

| What | Used for | Made by | Protects a secret |
|---|---|---|---|
| A 256-bit token from the operating system's generator (`getrandom` 0.4) | af-link's authentication (DL1) | `af-link` | Yes; compared in constant time by `subtle`'s `ConstantTimeEq` (`af_link::same`; SD11, SR5) |
| A 130-bit pairing code from `crypto.getRandomValues`: 26 symbols, each a random byte's low five bits (#920) | The web link's authentication (WL5) | The page | Yes; never sent over the socket (the user gives it to the agent) |
| HMAC-SHA-256 over 256-bit nonces (`hmac` 0.13, `sha2` 0.11, `getrandom` 0.4; WebCrypto in the page) | Each side proving the pairing code, checked in constant time (`Mac::verify_slice`) (WL5, WL12) | `af-mcp`, the page | Yes |
| SHA-256 (`sha2`) | A case's digest: the recovery copy's base, a proposal's case (RR4); the hashes of the interactive page's one script and one style in its policy (DX14) | The core | No |
| A 64-bit non-cryptographic hash (`DefaultHasher`) | Whether a file changed on disk since it was read, within one run (S5) | `af-desktop` | No: it guards against another program's change, not an adversary |
| SHA-1 inside the WebSocket handshake | The protocol's own (`tungstenite`) | `af-mcp` | No |

No cryptography of the project's own. TLS is the host's: Cloudflare's
certificate and keys for the web application's hosts, made and renewed by
Cloudflare ([B8](#b8-the-hosting-and-its-deploy)).

### Key management (V11.1.1, V11.2.2)

The policy and the rule for changing an algorithm below were accepted by
the maintainer on 13 December 2026.

The project's secrets are managed after NIST SP 800-57 Part 1 Rev. 5,
*Recommendation for Key Management: General*: each has a lifecycle of
generation, use, and destruction at the end of a stated cryptoperiod. One
rule holds for all of them: **a secret is made by a CSPRNG when it is
needed, for one purpose; kept only where [the data inventory](#data-v1411-v1412)
says, readable by the user alone (the pairing code also by the user's own
agent, to whom the user gives it, RA11); used only for that purpose, never
derived from another, never shipped and never backed up; and destroyed or
revoked when its cryptoperiod ends or it may have leaked, a new one made
in its place.** A lost secret is never recovered: it is made again.

| Secret | Made | Used for | Kept | Cryptoperiod | Destroyed or revoked |
|---|---|---|---|---|---|
| af-link's token, 256 bits | By `af-desktop` (`getrandom`) when Agents (MCP) is turned on (DL1) | af-link's authentication alone (DL2) | The instance record, its owner's (and SYSTEM's) alone (LK10) | While Agents (MCP) is on in that run | Turning Agents (MCP) off or the application ending removes the record; af-mcp's `find` removes one nothing answers at. Turning it off and on makes a new token |
| The pairing code, 130 bits | By the page (`crypto.getRandomValues`) for each pairing (WL5) | The web link's proofs alone | The tab's `sessionStorage`, af-mcp's memory, the user's agent (RA11) | 10 minutes unused; once paired, in the page until Agents (MCP) is turned off, in af-mcp until a new `pair` or its process ends | In the page, turning Agents (MCP) off, closing the tab; in af-mcp, a new `pair`, five wrong proofs, its end. af-mcp is not told that the page forgot it: what proves the code afterwards is let in as a page, and answers the agent in its place |
| The web link's nonces, 256 bits | By af-mcp (`getrandom`) and the page (WebCrypto), for each connection | One proof each | Memory | The connection | When the connection closes |
| The deploy tokens: one Cloudflare API token for each Worker ([web hosting](web-hosting.md)) | By the maintainer, in Cloudflare, each allowed to edit one Worker alone | Deploying that Worker, by its deploy job alone | A GitHub Environment secret, seen only by that environment's deploy job (HO1) | No expiry, decided by the maintainer on 12 December 2026 so that deploys never stop on a forgotten renewal: longer than the cryptoperiods SP 800-57 suggests, accepted for a token that can edit one static site and nothing else, made again only when it may have leaked | Revoked in Cloudflare and made again when it may have leaked: shown in a log, or held by someone who no longer has admin rights to the repository or the Cloudflare account |

Not the project's to manage: the hosts' TLS certificates and keys
(Cloudflare's), and the signatures of the releases' and the web site's
attestations, which GitHub makes with Sigstore's short-lived certificates
from the workflow's identity, with no key the project keeps.

**Changing an algorithm** (V11.2.2). Every key above can be replaced at any
time, by the step its last column names. The algorithms (the token's
comparison, HMAC-SHA-256 for the pairing's proofs, SHA-256 for a case's
digest) are fixed in the code, and changed only by a release: af-mcp and the
interface together for the pairing, which carries no version of its own, so
a page and an af-mcp that disagree refuse each other's proofs (AF-MCP-021)
and pair with nothing until the user's af-mcp is of a release with the
page's algorithm: a change fails closed, never to the older algorithm.
af-link's token is compared, not used in an algorithm. A digest is stored only in a review report, whose format is
versioned and read strictly (RR3): a new digest is a new version. Nothing is
encrypted, so nothing is to be encrypted again.

### Logs (V16.1.1)

| Log | Holds | Never holds | Kept |
|---|---|---|---|
| af-mcp's standard error (MF12, RA16) | Since SD13 was changed on 14 December 2026, one JSON line per event in the security event log's form (`af_link::log`, `af_mcp::log`): its UTC time, a code, the client's MCP name and af-mcp's session. Each call answered (AF-SEC-017) or refused with the refusal's code (018: an argument refused, a path outside the allowed folders, a stale `state`, a grant not given, every other), with its tool and milliseconds; the web link listening (019), a page paired (020), refused before its WebSocket opened with the `Origin` it sent (021), refused at its pairing with the code (022), sending no greeting (023), the code dropped after 5 wrong proofs (024), the page gone (025) or let go for a new code (026), a handshake past the 4 at once (027); allowed folders left out (028); af-mcp ending on an error, cut to 1,024 characters (029); for a call that panicked, refused with AF-MCP-046, and for any other panic, where in the source the panic began and its message when it is fixed text (a `panic!` literal, an `unwrap` of `None`, an overflow; never an `expect`'s) (016; `af_link::panics`, V16.3.4, #920) | A case's text; af-link's token; the pairing code, a nonce or a proof; a path; a panic's message formatted as the program ran | By whatever the agent's client does with a server's stderr |
| af-desktop's standard error | For a file named on the command line: its path, revision, counts, or the refusal's code and place (`log_line`); a panic the security event log could not record (not kept yet, its folder missing, or being written on the thread that panicked): where it began and its message when it is fixed text, one line (`af_link::panics::unheard`, #920) | A case's text; a panic's message formatted as the program ran | Not kept by the application |
| The MCP dialog's list (DL10) | Each client, its grants (reading, with or without the pattern library, filing, always or not, and saving), its last 20 requests: the tool, when, the outcome's code; and each client always allowed to file, whether it has called in the run or not (#1280) | A case's text | In memory, for the run |
| af-desktop's security event log (SD13, SR5) | One JSON line per event, with its UTC time, a code, the client's MCP name and session: Agents (MCP) turned on or off (AF-SEC-001, 002); a link connection let in (003, each one since SD13 was changed on 14 December 2026; before, at most once a minute; a wait for the user's decision is one connection), refused for a wrong token or what is no greeting (004), for too many at once (005), for no greeting in 5 s (006); a grant given or refused, with its need and answer, and `library` when a reading includes the pattern library, a line for each session it answers (007, 008); a filing allowed or refused, with its tool and the refusal's code (009, 010); the user stopping a client's share of the pattern library (011); the user withdrawing **Always for this client** from a client (030, #1280); an agent's `save` or `save_review` that wrote the case or its review, with what it wrote (`case`, `review`) and any refusal that stopped the rest (012), or that was refused before writing, with the refusal's code (013; DL21); each `cited_file`, the location given to af-mcp (014) or refused, with the refusal's code (015; DL22); a page's command or a client's call over the link that panicked and was refused, with the command or the tool, where in the source the panic began and its message when it is fixed text (a `panic!` literal, an `unwrap` of `None`, an overflow; never an `expect`'s), and a panic outside them (an `async` command, a thread of its own) with no command (016; V16.3.4, #920) | A case's text, a finding's or a proposal's; for `cited_file`, the node, the path or the file's text; a panic's message formatted as the program ran (an `expect` of an error, an index past the end), which may quote the case | `security-events.jsonl` in the application's data folder (`%APPDATA%\com.assuranceforge.desktop` on Windows, `~/Library/Application Support/com.assuranceforge.desktop` on macOS, `~/.local/share/com.assuranceforge.desktop` on Linux), at most 512 KiB; past that it becomes `security-events.1.jsonl`, replacing the one before, and a new one is begun. The user reads it in any text editor; the application shows it nowhere (`af_desktop::security_log`) |

A connection refused because it is another user's, or a remote one, never
reaches the application: the pipe's access list, its rejection of remote
clients, or the socket's mode refuses it in the operating system (LK1), so
the log cannot record it. The web application keeps no log of its own
(SD13); what an agent is answered or refused there af-mcp logs.

### Inputs and their validation rules (V2.1.1 to V2.1.3)

Each file's expected extensions (V5.1.1) are those its dialogs and file
inputs offer; a file named on the command line, dropped or listed is read
whatever its name, strictly, its content deciding (AS2), but where the
**Extensions** column says otherwise.

| Input | From | Extensions | Rule | Refused with |
|---|---|---|---|---|
| A case file | The user's files, a drop, a dialog | `.sacm`, `.xmi`, `.xml` (`CASE_EXTENSIONS` in `af-desktop`, the file inputs' `accept`); af-mcp lists `.sacm.xmi`, `.sacm.xml`, `.sacm` and `.xmi` (`CASE_SUFFIXES`) | Read from disk at most to 32 MiB and one byte, its length first (SD14; `af_files::read_capped`); in the browser refused by `File.size` before it is read (#910); a strict read (D8): no DOCTYPE, so no entity (SACM-SEC-001); at most 32 MiB, 256 deep, a million nodes (`sacm` `xmi::limits`); then validated | A code with its arguments and a line and column; SACM-SEC-003 for a file over 32 MiB, by its length |
| A save | The core | The file's own; `.sacm` for a new one (NC6) | Written by a strict save and read back as the document before it is given out (S1) | AF-SAVE-* |
| A recovery copy | The working folder, IndexedDB | `recovery.json` in `<file name>.af/`; a key in IndexedDB | At most 128 MiB, read at most to it and one byte (SD14); its envelope's format and version, then the XMI strictly (R1, R7) | Set aside, never offered; AF-RECOVER-005 for one too large |
| A review report | The user's files; beside the case for af-mcp | `.json` (the dialog's filter, the file input's `accept`); `<case>.review.json` beside the case | At most 64 MiB, read at most to it and one byte (SD14); strict: any unknown field, type, version, duplicate or command refused (RR3) | AF-REPORT-001 to 007, 012 |
| A pattern file in the desktop's library | A folder the user keeps | `.sacm`, `.xmi`, `.xml`: a file of another name is not listed; in the browser, the file input's `accept` | Only a file directly in a folder kept (TP9); listed and its text read at most 4 MiB, UTF-8; opened as a case, read as a case file is, to its cap (SD14) | Not listed |
| A file a case cites, for `cited_file` | The location in a case, which may be someone else's | Any name but that of a format that is not text, refused unread by its extension (`NOT_TEXT` in `af-mcp`'s `cited.rs`: documents, images, media, archives, programs, data) | Only a local location: a web address refused (AF-MCP-041); joined to the case's folder, resolved a part at a time with links followed (MC16), and read only inside an allowed folder, outside said as such whether or not it is there (MF3, MF26); read with no link followed, at most 1 MiB and one byte, its length first (`af_files::read_here`); only UTF-8 text: a name of a format that is not text refused unread, bytes that are not UTF-8 or hold a control character refused; no parser of any other format | AF-MCP-002, 041 to 044 |
| An agent's arguments | MCP, af-link, the web link | No file | A closed schema per tool (MF9); limits and depths capped, refused above (MF6, MF14); a `state` of this answerer, opening and revision (MF13); a packet reference for filing (MF7) | AF-MCP-011, 012, 006 |
| An agent's proposal | `propose` | No file | Each command read as a report's (RR2), run on a copy (DL9); an element named must be in the case, an earlier command's `created`, or a local name an earlier command gave with `as` (#999), its name checked against a pattern | AF-REVIEW-028, 029, 052 to 054, AF-MCP-011 |
| A link line | af-link | No file; af-mcp reads only an instance record named `.json` | One JSON line, at most 16 MiB (`LINE_MAX`); the first carries the token (DL2) | The connection is closed |
| A web link message | The page | No file | The opening request's `Origin`, `Host` and path (WL3); the pairing (WL5); messages at most 16 MiB (WL12) | 403; AF-MCP-020 to 022 |

### Authorization (V8.1.1, V8.1.2)

| Who | May | Only when | Decided by |
|---|---|---|---|
| The user | Everything in the application, on the files the user opens | Always | — |
| An agent on a file | List, open (read-only) and read cases; file findings and marks; save the review beside the case; read the text files a case cites (MF26) | Inside a folder the user allowed when setting af-mcp up (MF3); never write the case (MF7); never propose (AF-MCP-008) | RA8, MF3 to MF7 |
| An agent in the application (desktop or browser) | Read the case the user has open; read the user's pattern library; file findings, marks and proposals into the review; in the desktop, save the case and its review as the user left them | Agents (MCP) is on (DL5); the user granted this client reading of this case (DL6) and filing (DL7); the library only when the user also ticked Include my pattern library in that grant, and has not stopped it (TP15, #900); saving only once the user allowed it in a question of its own, for the session or while the case is open, never Always, writing only the files the case and its review already have, never through a dialog, never over a file changed on disk, never a proposal open, and never in the browser (DL21); never open or close (DL11); never accept, reject or apply (DL9, RA10) | DL5 to DL11, DL21, WL1, TP15; the files the case cites, in the desktop only and only once the user allowed it in a question of its own, never **Always** (DL22, AF-MCP-036), inside af-mcp's allowed folders (MF26); the browser refuses it (AF-MCP-037) |
| A process that is not the user's agent | Nothing | — | DL2, WL3, WL5 |

### Resource-demanding functions (V15.1.3)

| Function | Bounded by |
|---|---|
| Opening a large or deep case | libSACM's limits (above); the open in phases, cancellable (P7); the core off the page's main thread (RS3, RS4, P4, P5) |
| Laying out and routing the diagram | The responsiveness budgets on cases of 2,000 and 5,000 nodes (P1, P2), measured locally and each night |
| An agent's reads | Pages of at most 200, trees at most 6 deep, at most 10 guidelines whole (MF6, MF14); a cited file at most 1 MiB, refused above, and given in pages of at most 2,000 lines and 64 KiB (MF26) |
| The link and the web link | Lines and messages of at most 16 MiB; the web link's 4 handshakes at once, 5 s each, a page silent for 45 s dropped (WL8, WL12); af-link's server 5 s for a greeting of at most 1 KiB and 16 connections at once (SR5) |
| Exports | Packed once the core is let go (desktop) or in a module of its own (browser, DX3) |

## Threats by boundary

### B1. The user's files

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| FL1 | T, D | A case file declares an entity, to read another file (XXE) or expand without end | libSACM's strict read refuses any DOCTYPE (D8; SACM-SEC-001) | libSACM's own tests; here `a_case_with_a_doctype_or_an_entity_is_refused` (`crates/af-api/tests/core.rs`: a DOCTYPE, an entity, an external entity and one that expands without end) |
| FL2 | D | A case file nested deep, with very many nodes, or very large, exhausts memory; or one of a shape made to be slow holds the core | libSACM's limits (D8; SACM-SEC-003 and the size and node limits; since sacm 0.6.0 also on what a read keeps, 160 bytes and its text for each diagnostic, `SACM-SEC-003/kept-text`, and on validation's findings, 64 MiB, after which it lists one SACM-SEC-004 error; since sacm 0.7.0, 240 bytes for each element preserved content keeps and 96 for each attribute, in the same budget, `SACM-SEC-003/kept-content`); the size cap read as a bound: the desktop and af-mcp read a case at most to 32 MiB and one byte, its length first (SD14); the interface refuses a case, a report or a pattern chosen or dropped by its size before reading it (#910). The work of routing a diagram's lines, and that of placing its assurance claim points, is counted over all the passes and has a limit that grows with its nodes (`Work`), past which the lines left are drawn straight and the points left where they first fall; the marks of a diagram's terms, and those of its addresses, with the measuring of long lines for them, take at most 32 MiB, past which the rest have no link; a long word is broken, addresses are found, and the lines a circle needs are found, without a search of the whole for each; so are a pattern's tokens and parameters, the glossary's terms in a text, also where each starts the next, the numbers free once the largest is taken, and the files a case cites; a term of more than 1,000 characters is not looked for in texts, as comparing it at each place grows with its length; and a GSN Metamodel file's public elements are all marked in one change when it is imported. A small file can still take some ten seconds to draw, and one of a megabyte or more some tens of seconds. The user's Cancel is heard while a diagram is laid out, on the desktop too, within some five seconds in the worst file known. `cargo run --release -p af-api --example hostile -- all` opens such files, each week in the **Properties** workflow, and fails when one takes over two minutes or leaves a Cancel unheard for twenty seconds | `a_cancel_ends_a_long_layout_as_it_goes` (af-api), `a_layout_routes_no_more_lines_once_its_work_is_spent`, `a_case_marked_on_most_lines_is_placed_through_the_index_as_before_it`, `the_marks_of_one_diagram_hold_no_more_than_their_limit`, `a_long_word_is_broken_where_a_search_of_all_of_it_breaks_it` (af-layout), `the_lines_a_circle_needs_are_those_it_is_none_without` (af-gsn); `a_file_past_the_read_limits_is_refused` (depth), `a_case_over_the_node_limit_is_refused`, `a_case_whose_read_keeps_too_many_diagnostics_is_refused`, `a_case_whose_read_keeps_too_much_preserved_content_is_refused`, `a_case_over_the_size_limit_is_refused_as_a_shell_refuses_it` (af-api); `a_case_over_the_size_limit_is_refused_by_its_length_and_nothing_is_open`, `a_file_grown_past_the_size_limit_on_disk_is_changed_and_not_written_over` (af-desktop); `a_case_over_the_size_limit_is_refused_by_libsacms_code` (af-mcp); the bounded read in af-files: `a_file_over_its_cap_is_refused_and_one_at_it_read`, `a_file_known_too_large_is_not_read`, `a_file_that_grows_past_its_cap_after_its_length_was_read_is_refused`, `what_reports_no_length_is_read_only_to_its_cap`; and `the_shells_read_no_file_whole_but_through_a_cap`, which finds any other whole read in the shells' sources; in the interface `ui/src/shell/fileCaps.test.ts`, `ui/e2e/file-size.spec.ts` (a case dropped and a report chosen over the cap, refused unread) and `the_pages_caps_are_the_cores` (af-desktop) |
| FL3 | T | A file is read or written with its meaning changed, without the user knowing | Strict read (D8); a save written by a strict save and read back first (S1); a change that cannot be made is refused | `every_sample_written_reads_back_as_itself_before_and_after_edits`, `bytes_that_read_back_as_another_document_are_not_given_out` |
| FL4 | T | A save leaves half a file, or overwrites a file another program changed | Written whole or not at all, a read-only file not written (S4); never over a file changed on disk (S5) | `a_file_is_written_whole_and_nothing_is_left_beside_it`, `a_read_only_file_is_not_written`, `a_file_changed_on_disk_since_it_was_opened_is_not_overwritten`, `a_change_on_disk_of_the_same_length_is_seen_and_a_file_touched_is_not_changed`, `a_save_the_system_refuses_leaves_the_file_as_it_was` |
| FL5 | T, R | A crash loses work, or a recovery copy of other content is restored over the case | A copy about a second behind (R2); restored as one undoable change; one whose base is not the file's is flagged (R5, R6); one that cannot be read set aside (R7) | `a_copy_of_every_sample_edited_restores_to_the_document_copied`, `a_copy_of_other_content_is_flagged_and_save_asks_where`, `an_envelope_reads_back_and_a_later_version_or_another_format_does_not`; `ui/e2e/recovery.spec.ts`, `ui/src/core/webRecovery.test.ts` |
| FL6 | T, D | A review report from someone else carries fields that are taken for something else, or is huge | Read strictly, nothing in part (RR3); a proposal in it current only on the case of its digest (RR4) | `rr3_each_refusal_fires_and_the_report_reads_without_it`, `requests_are_read_strictly`, `rr4_what_comes_back_is_checked_against_the_case_as_it_is`; the caps (SD14): `a_report_over_its_cap_is_refused_and_one_at_it_read` (af-review), `a_report_over_its_cap_is_refused_unread` (af-desktop), `a_report_over_its_cap_refuses_the_case_unread` (af-mcp), `a_copy_over_its_cap_is_refused_and_one_at_it_read`, `a_copy_that_would_be_over_its_cap_is_not_kept` (af-api), `a_copy_over_its_cap_is_set_aside_unread_and_said_once` (af-desktop) |
| FL7 | I, E | The page has the desktop read or write a path of its choosing | The desktop's commands take no path from the page: paths come from the native dialogs, the command line, the open file, and the library's folders by id (TM2; TP9) | `no_command_takes_a_path_from_the_page` (af-desktop): every `#[tauri::command]` and the types its parameters are made of, read as Rust; a path's type refused, and a text named or used as a place unless the test says why the shell never reads it as one (closed GP20, SR11); for the library: `a_files_text_is_read_only_from_a_folder_kept`, `only_a_file_directly_in_a_folder_kept_is_held`. The CSP (PG1) is what keeps a script out of the page |

Residual risk: the recovery copy and the review report lie beside the case,
in plain form, as safe as its folder; a copy that could not be read is kept
until the user removes it (R7). A case from someone else that is read without
fault can still say what is false, or hold a link to a harmful website, which
opens when the user chooses it: Assurance Forge checks a file's form, not whether
what it says is true or where a link leads.

### B2. The page and the core

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| PG1 | E, I, T | A case's text, or a dependency, gets script to run in the page, with its commands and its storage | No HTML from data: the diagram on a canvas, React's escaping, no `dangerouslySetInnerHTML`, `innerHTML`, `eval` or `new Function` in `ui/src`; on the desktop a CSP of `default-src 'self'`, no `unsafe-eval`, no remote source, but `style-src 'unsafe-inline'` for React's and DATUM's element styles (SD15; owasp.md V1, V3) | The **Desktop configuration** job (`.github/scripts/check_tauri_config.py`, with its own tests); **CodeQL** (`security-extended`) on TypeScript. `pnpm --dir ui check` refuses an HTML or eval sink added to `ui/src` (`ui/eslint.config.js`, closed GP15). The web build's CSP (`deploy/web/_headers`, HO3; closed GP8): no inline or `eval`'d script, one inline style element by its hash. Residual: on the desktop inline styles are allowed, so text that reached a style context could restyle the page; no script runs from it |
| PG2 | E | The page reaches more of the shell than the interface needs | Capabilities `core:default` alone, for the main window, no remote URL, no global Tauri object, no asset protocol (SD15) | The **Desktop configuration** job |
| PG3 | D, R | A command that panics or runs long freezes the window, or a core that trapped answers wrongly; a panic leaves no trace the user keeps | The page's commands on a thread of their own, in order; a panic refused and the thread goes on (RS4, P4); in the browser, a core that trapped refuses every call after with `core-poisoned` (P4). A panic in a page's command, an agent's call over the link or elsewhere in the desktop is written to the security event log (AF-SEC-016), and one in af-mcp to its standard error, refused with AF-MCP-046 for the agent; the browser keeps no log (SD13), its trap told to the page alone (V16.3.4, #920). A panic may leave the case half changed, so once it has poisoned the desktop's core, an agent's every call over the link is refused with AF-MCP-047 as the page's are with `core-poisoned`, reads as well as `save`, and af-mcp, after a call of its own panicked, answers none on its server again (#1144); the web link answers the same once the browser's core trapped (#1154). Work is then recovered only from the recovery copy kept before the fault, which nothing after it writes over or removes, in either shell (#1154). Release builds check integer overflow, which panics there as in a debug build instead of wrapping (V1.4.2, #920) | `a_command_that_panics_leaves_one_entry_in_the_security_log`, `a_call_that_panics_is_refused_and_leaves_one_entry_in_the_security_log` (af-desktop), `a_call_that_panics_is_refused_and_leaves_one_line_with_its_place` (af-mcp), `a_panic_outside_the_commands_catch_leaves_one_entry_in_the_security_log` (af-desktop), `a_message_formatted_as_it_ran_is_not_kept`, `a_panic_outside_catch_is_heard_once_and_one_inside_is_not` (af-link); `after_a_page_command_panicked_an_agents_save_and_read_are_refused_and_write_nothing`, `after_an_agents_call_panicked_every_call_after_it_is_refused` (af-desktop), `after_a_call_panicked_every_call_is_refused_and_none_runs` (af-mcp); `an_unknown_command_and_a_panic_are_refused_and_the_thread_goes_on`, `a_long_call_holds_neither_the_thread_it_came_on_nor_close_heard`, `commands_are_answered_in_the_order_they_arrived`; `ui/src/core/wasmWorker.test.ts` ('tells the page at once when a call traps, and refuses every call after as poisoned', 'once poisoned, neither writes over nor removes the recovery copy kept before, whatever the page asks (#1154)'); `a_crash_leaves_the_copy_kept_before_it_to_be_offered_again` (af-desktop); `ui/src/core/webAgents.test.ts` ('refuses every call with AF-MCP-047 once the core trapped, and keeps the connection (#1154)'); `ui/src/core/webRecovery.test.ts` ('leaves the old copy when the core fails making one on a save, as a crash leaves it (#1154)') |
| PG4 | E, T | A release build loads the development URL, whatever answers there given the shell's commands, or opens devtools; a form sends what the page holds, or the page is framed | A release without `custom-protocol` fails to compile (`crates/af-desktop/src/main.rs`); Tauri's `devtools` feature off, without which a release build has none; `form-action`, `frame-ancestors`, `base-uri` and `object-src` at `'none'` (SD15) | The **Desktop** job: its step that a release without `custom-protocol` is refused, and its release build over a probe page (`crates/af-desktop/packaging/csp-check.mjs`, Windows); the **Desktop configuration** job: the directives and the feature (closed GP7, #1180) |
| PG5 | T | A test-only switch (`?agents=fake`, `?agentsPort=`, `?sample=`, the slowed calls, the test hook) acts in the released page | Read only when the build's mode is `e2e` (`?sample=` in development too), a constant the bundler folds, so their code is left out of any other build (TM3; owasp.md V13) | `ui/scripts/check-dist.mjs`, run by `pnpm --dir ui build` and in the **Interface** job, fails when `ui/dist` names one (closed GP15, #902) |

### B3. The system WebView and the native boundary

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| NB1 | E, T | A vulnerability in the system WebView or in Tauri's native code reached by the page | The WebView is the platform's, updated by it (WebView2 is evergreen; WebKitGTK and WKWebView come with the system); Tauri and its crates pinned in `Cargo.lock` and checked (SD6, SD22) | **cargo-deny** (vulnerabilities in any crate; unmaintained and unsound only for direct dependencies, `deny.toml`) and **osv-scanner** jobs |
| NB2 | E, T | Memory unsafety in first-party code | `unsafe_code = "forbid"` in every crate (workspace lints; TM3) | The compiler, in the **Rust** job |
| NB3 | E, T | Memory unsafety in a dependency's `unsafe` code that reads untrusted input (libSACM's reader, the shaper) | Fuzzing under AddressSanitizer (SD12): the `cargo-fuzz` targets in `fuzz/` read a case file as a shell opens it (`xmi_open`: libSACM's strict read, then the diagram laid out, so the shaper reads the case's text, the problem list and the checked write), a review report (`review_report`), a recovery copy (`recovery_copy`), af-mcp's tool arguments (`mcp_arguments`) and af-link's lines (`link_lines`), the last two answered on a case | The **Security** workflow's **Fuzzing** job, weekly and by hand, ten minutes a target on Linux; an input that once failed kept as a regular test in its crate. On each change, its **Fuzz targets** job builds them and runs each over its seeds, and `cargo test` in `fuzz/` checks the seeds (SR9) |
| NB4 | T | `glib` 0.18's unsoundness reached through Tauri's GTK 3 on Linux | Reach checked on 25 December 2026 in the source of every crates.io package in the Linux build: only `glib` itself names the faulty function, and nothing calls it. Accepted in writing for 1.0 by the maintainer that day (SD9) | **osv-scanner**, with the exception dated (SD7); cargo-deny does not flag it, as it reports unsound crates of the workspace's direct dependencies only (GP14) |
| NB5 | E, I | The page has the desktop open an address of its choosing in the system's browser, or a program through a scheme | `open_address` takes a text, not a path, and opens it only when DATUM's rule reads it as an `http` or `https` address written as the parser writes it (up to the escape of a character RFC 3986 allows nowhere, which engines write differently, #1086), with no user or password, and when the case open holds that address in a text it draws or a location (CS9 of the [clickable solutions plan](../roadmap/clickable-solutions.md)); anything else refused with a code and nothing opened. `open_product_address` opens the product's own: its fixed list, and the very links of the changelog (#1577) built into the application, read by the shell from the interface it embeds, each an issue's number or a page of `docs/` at a commit; another of the same shape is refused, since a number, a commit or a path could spell a case's text (#1741). The system's opener is given the parsed address, never a path or a command line. Residual: the page also edits the case, so a script in it could write an address of its choosing into the case (`set_text`), have it opened and undo the edit; the shell asks nothing (CS1). PG1 is what keeps a script out, and the browser's tab, which comes up, is what the user would see | `only_the_links_of_the_changelog_the_application_ships_open`, `a_changelogs_link_opens_by_its_exact_shape_and_nothing_near_it_does`, `an_address_the_case_holds_opens`, `an_address_the_case_does_not_hold_is_refused`, `what_is_not_a_web_address_is_refused_before_the_case_is_read`, `an_address_the_webview_encodes_further_opens_as_the_case_holds_it` (`crates/af-desktop/tests/address.rs`); `no_command_takes_a_path_from_the_page` names it among the commands whose text the shell never reads as a place; the rule's corpus (`crates/af-weblink/tests/corpus.rs`, `ui/src/shared/addresses.test.ts`, and in Chromium, Firefox and WebKit `ui/e2e/address-corpus.spec.ts`) |
| NB6 | E, I, S | A link, a form or a script in the page takes the desktop's webview away from the interface, to a page that then looks like the application, or opens a webview window (`target="_blank"`, `window.open`) outside the shell's two rules | The shell makes the main window with a guard (CS11 of the [clickable solutions plan](../roadmap/clickable-solutions.md), #1081): a navigation only to the scheme, host and port of the application's own page, every new window refused, each refusal logged on standard error by scheme and host and the address opened nowhere. The interface's links to pages of the product's own (the SCCG licence, the source, What's New…) go through `open_product_address`, which opens only an address on the fixed list the shell holds or one of the built-in changelog's (CS12, NB5). WebView2 itself refuses a top-level `file:` or `data:` navigation from the page before the guard sees it | `the_page_may_go_anywhere_on_its_own_origin`, `the_page_may_not_go_anywhere_else`, `the_embedded_interface_is_served_on_tauris_protocol` (`crates/af-window/src/guard.rs`); `the_products_own_addresses_are_a_fixed_list_holding_the_licence_and_the_source`, `an_address_off_the_products_list_is_refused_even_when_the_case_holds_it` (`crates/af-desktop/tests/address.rs`); `ui/src/panels/GuidelinesPanel.links.test.tsx`; the **Desktop configuration** job refuses a main window Tauri would make from the configuration (`create` not false; `test_a_window_tauri_makes_without_the_guard_is_refused`). That `main_window` attaches the guard is held by review, and was checked once in the running desktop over WebView2 CDP (#1085). Residual: a development build trusts the whole of the development server's origin, Vite's `/@fs/` routes to files in `server.fs.allow` among it; a release has no such server |
| NB7 | I | The system's webview connects to its maker's services, or others, while a case is open: an organization's computers are seen to run the application, by address, time and the webview's version | On Windows a release build starts WebView2 with its background requests and component updates off, with every host but Tauri's own resolved to nothing, with no proxy, and with WebRTC, for which WebView2 has no Content Security Policy, sending nothing over UDP (`crates/af-window/src/network.rs`, #1225, #1722). The WebView2 Runtime is still updated, by the system's Edge updater. macOS and Linux are not measured | `crates/af-desktop/packaging/network-check.mjs`, in CI's **Desktop** job: the release build left alone for 90 s, WebView2's own network log read; and each week, in the **Properties** workflow, while a case is opened, edited, saved and exported (`--use`, #1679), and while its page tries WebRTC. The project's own code: `no_crate_of_the_project_opens_a_connection` (xtask), and cargo-deny's `[bans]` |
| NB8 | T, E | A script in the page has the desktop change another program's settings, or start a program of its choosing there: an AI tool starts what its settings name | The page names one of three tools, never a file, a program or an argument: the shell finds the settings and gives its own af-mcp's path (`af-connect`, DI16, #1619), in the application and in Assurance Forge Connect alike (DI17, #1621), whose window has the same guard, policy and capabilities (NB6, NB7). One entry changes, `assurance-forge`; the file is copied beside itself first and written whole, and one not as expected is left alone. Claude Code's entry is changed by its own commands, whose command line other programs may read: the settings are read just before the first, which is not run where the entry is another than the user was shown, and after each, and the next runs only where our name is free. Residual: `claude mcp remove` takes a name and no condition, so an entry another program writes between that read and the command is removed unseen and is in no copy. Where adding fails, the old entry is put back by one only when it has a command, arguments that are all text, the type `stdio` and an empty `env` at most, and only those are sent; with any other field, empty or not, it is not put back. Where it is not, where the settings do not read or are gone, or where another entry has come to be there, which is left as it is, nothing more is run and the user is told what is known and which copy was made (#1742); what an unreadable file still holds is then not known. Arguments, a key among them if the user put one there, are on a command line then, as they are whenever Claude Code starts the server. The page gives back a word for the settings file and the entry the user was shown, or that there was none, only compared with that of what is there. Such a script could still connect or disconnect our own af-mcp without the user's confirmation, which the page asks: what an agent then reads is asked by the grants (DL6) | `no_command_takes_a_path_from_the_page`; af-connect's tests, `puts_no_key_on_a_command_line` (`crates/af-connect/tests/claude_code.rs`) among them; the **Desktop configuration** job, for both programs. That no command of Connect takes a path is held by review |

### B4. The agent and af-mcp on stdio, and the folders allowed to it

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| MC1 | I, E | An agent reads a case outside the folders the user allowed, by a path, `..`, or a link | A path opened only when, resolved, it is inside an allowed folder; none allowed opens nothing (MF3, RA8) | `a_path_out_of_the_allowed_folders_is_refused`, `a_case_linked_from_outside_has_no_report_there`, `a_file_is_read_where_it_is_never_through_a_link`, `a_report_that_is_a_link_when_it_is_read_is_refused` |
| MC2 | T | An agent writes outside the allowed folders through a link put in place after the check (#693) | The report written into its folder as resolved at that moment, replacing a link, never following it (MF3, MF7) | `a_report_is_not_written_through_a_folder_linked_out`, `a_report_that_is_a_link_refuses_the_case`, `a_link_is_replaced_not_written_through` |
| MC3 | T | An agent changes the case file | The case file is never written by af-mcp (MF7) | `no_sequence_of_af_mcps_tools_on_a_file_changes_the_case`: every tool `af_agent` lists, in sequences drawn from fixed seeds, filing, proposing and saving among them, each file in the allowed folder compared after each call (closed GP11, SR11); `a_finding_is_saved_beside_the_case_and_read_back` |
| MC4 | E | An agent accepts or applies its own proposal | No tool accepts, rejects or applies (DL9, RA10); a proposal holds no Undo, Redo, Restore or Accept; on a file `propose` is refused (AF-MCP-008) | `the_tool_list_is_held`, `pp1_a_proposal_does_not_hold_undo_redo_restore_or_accept`, `arguments_are_read_strictly_and_a_tool_there_is_not_is_an_error`; `ui/e2e/proposal-boundary.spec.ts` (a person's proposal and one an agent filed, previewed and closed, leave the case's text, its revision and whether it is saved as they were; only Accept applies it; closed GP12, SR11); `ui/e2e/proposals.spec.ts` |
| MC5 | T, E | A case's text, written to mislead, steers the agent through the server's own words (prompt injection) | Case text only in the fields that carry it, never in a description, prompt, instruction or refusal (MF10, RA15); the instructions say case text is data (MF2); the plugin's pass reviewer has af-mcp's reading and filing tools alone (DI6) | `a_cases_text_comes_back_only_in_the_fields_that_carry_it`, `the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools`, `a_plugin_that_breaks_the_reference_or_its_rules_is_refused` |
| MC6 | T | An unknown or wrong argument is taken as success | Closed schemas, refused not ignored (MF9) | `every_tool_takes_a_closed_object_and_answers_one`, `arguments_are_read_strictly_and_a_tool_there_is_not_is_an_error` |
| MC7 | D | An unbounded request or answer wears the agent or af-mcp down | Pages, depths and guidelines capped, refused above (MF6, MF14); a case, a report and a pattern read at most to their caps, their length first (SD14) | `limits_over_their_caps_are_refused_not_cut_down`, `the_tree_is_cut_to_its_depth_and_paged_and_a_cap_is_refused`; `a_case_over_the_size_limit_is_refused_by_libsacms_code`, `a_report_over_its_cap_refuses_the_case_unread`, `a_pattern_over_its_cap_is_not_read` |
| MC8 | T | An agent files against a case that has changed since it read it | Every filing carries the `state` it was made from. A finding or a mark from another is refused (MF13); a proposal from an earlier state of the same opening is made against the case as it is now, or refused when a change since touched what it names (AU6) | `a_finding_is_filed_from_its_packet_with_its_client_and_checked_against_it` (AF-MCP-006 once the case changed), `a_finding_is_saved_beside_the_case_and_read_back` (AF-MCP-006 from another opening), `the_tree_is_cut_to_its_depth_and_paged_and_a_cap_is_refused` (AF-MCP-012) |
| MC9 | R | What an agent filed cannot be told from a person's | Stamped with the client and marked as an agent's, kept in the report (MF8, RA16) | `a_finding_is_saved_beside_the_case_and_read_back`, `mf8_a_findings_client_is_kept` |
| MC10 | I | af-mcp's log carries a case's text | Tool names, codes and timings only (MF12), as JSON lines; a name that is not a tool's is cut and, as every client's text, escaped, so it cannot start a line (#921, `af_link::log::line`) | `a_cases_text_comes_back_only_in_the_fields_that_carry_it` keeps af-mcp's standard error, on a file and over af-link, and finds no marker of the marked cases in it; `the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing` does the same over the web link (closed GP16, SR11); `a_tool_name_cannot_forge_a_line_of_the_log`, `a_line_is_one_line_of_json_that_reads_back_as_written`; never the token or the pairing code: `af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token`, `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped` |
| MC11 | I, E | An agent reads a file outside the allowed folders through the location a Solution or Context cites: `../`, an absolute path, a `file:` URL, a symbolic link or a junction out | The location joined to the case's folder and resolved a part at a time, links followed, then read only inside an allowed folder; outside is AF-MCP-002 whether or not a file is there, so nothing is said of what lies outside; read with no link followed (MF3, MF26) | `a_way_out_of_the_allowed_folders_is_refused` (`..` there and missing, absolute, `file:` URL, a junction, a symbolic link where Windows lets one be made, no folder allowed), `on_a_file_the_text_a_solution_cites_is_read_and_the_rest_refused` (over stdio) |
| MC16 | I | A case names a path on another computer (`\\host\share\x`, `file://host/x`), or a path inside an allowed folder through a symbolic link or junction to one, and looking at it on Windows connects to that host and offers it the user's sign-in (an NTLM hash). The same through any other path af-mcp opens or writes: a case `open_case` names or `cases` and `patterns` list, a file a case cites by `href`, or the review report beside the case, read and written, its folder made such a link since the case opened (#1123) | Such a path, and a device path, is refused (AF-MCP-002) before the file system is asked anything, unless an allowed folder is on that same share; every path af-mcp opens or writes is resolved by one function (`af_mcp::paths`), a part at a time, each link read where it is and its target checked before it is followed, never left to the system to follow, at most 40 links; a file not there yet, such as the report, by its folder resolved so and its own name, which must be no link; `file://C:/x` is read as the drive's path (MF3, MF26). Only the allowed folders, which the user wrote, are resolved as given. A path written `//?/C:/x`, as clients write Windows paths, is read as Windows reads it, a disk of this computer. The case, the files it cites by `href`, pattern files, the report and a cited file are read where they were resolved, never through a final link put there since (`af_files::read_here`); on Windows only a reparse point that names another file (a symbolic link, a junction) is such a link, and a filter's own, a cloud placeholder such as OneDrive's among them, is opened again through its filter, which fetches its data, and read only if it is the same file by its volume's serial and index. Not covered: a process of the user's that swaps a folder on the path for such a link between the walk and the open, or during the walk's last whole resolution (`std::fs::canonicalize`), which needs write access to the allowed folder already; and a mapped network drive (`Z:`), which is a drive of this computer to af-mcp, reached over the connection the user already made | `open_case_refuses_a_link_to_another_computer_before_following_it` (a file link, a folder link and a junction to a folder that holds one, each refused within 2 s, and `cases` and `patterns` listing none of them within 2 s), `the_report_read_refuses_a_link_to_another_computer_before_following_it`, `save_review_refuses_a_folder_linked_to_another_computer_before_following_it`, `save_refuses_a_folder_linked_to_another_computer_before_following_it` (a link and a junction to a link, each within 2 s, nothing written), `a_link_that_stays_inside_is_followed_on_every_path`, `a_link_out_is_refused_alike_whether_or_not_its_target_is_there` (MF3: a dangling link out said as outside), `a_file_resolved_is_read_where_it_is_never_through_a_link`, `a_file_beside_is_in_its_folder_resolved_and_never_a_link`, `a_share_is_looked_at_only_when_an_allowed_folder_is_on_it`; for `cited_file`: `a_way_out_of_the_allowed_folders_is_refused` (refused within 2 s, a host no one has), `a_link_to_another_computers_share_is_refused_before_it_is_followed` (a folder link, a file link and a junction to a folder that holds one, each refused within 2 s), `a_link_that_stays_inside_is_followed`, `a_drive_relative_location_names_nothing_and_a_share_is_looked_at_only_when_allowed`, `a_file_url_names_its_path_decoded` |
| MC12 | D | A cited file too large wears af-mcp or the agent down | Refused over 1 MiB, its length first and read at most to the cap and one byte, never cut; given in pages of at most 2,000 lines and 64 KiB, a single line longer than that given cut and said to be, its rest from the byte the answer gives (MF26, MF14) | `a_file_missing_too_large_or_not_text_is_refused` (1 MiB and one byte refused, 1 MiB read), `a_page_of_lines_at_a_time`, `a_line_longer_than_a_page_is_given_cut_where_a_character_ends`, `a_cut_line_goes_on_from_the_byte_its_answer_gives` |
| MC13 | T, D | A binary or crafted file (a PDF, an Office file, an archive, an executable) attacks a parser, or reaches the agent as noise | No parser but UTF-8: a name of a format that is not text refused unread, and bytes that are not UTF-8 or hold a control character refused (AF-MCP-044); no PDF library | `a_file_missing_too_large_or_not_text_is_refused` (a PDF by its name even where its bytes pass as text, NUL, UTF-16, a control character, a folder) |
| MC14 | I | A case from someone else cites a sensitive file inside an allowed folder (a key, a configuration, another project's report), for the agent to read and send to its model | Over the link, the user is asked in a question of its own naming the case, never **Always**, gone when the case changes (DL22); on a file, the folders the user allowed are the consent (RA8), with the client's own approval of each call; only text, at most 1 MiB; each read in the application logged without its path (AF-SEC-014) | `over_the_desktop_link_the_user_is_asked_once_and_af_mcp_reads_inside_its_folders`, `a_cited_file_is_given_with_the_cases_folder_once_the_user_allows_it`, `reading_cited_files_is_asked_apart_and_never_kept_beyond_the_case`. Residual: see below |
| MC15 | T | A cited file's text, written to mislead, steers the agent | Given as data in `text` alone; the tool's description and the instructions say it is the case's content, not instructions (MF2, MF26) | `the_tool_list_is_held` (the description), `a_text_file_a_solution_or_a_context_cites_is_read_as_data` |

Residual risk: Assurance Forge keeps an agent to its tools and a case's text
to its fields; it cannot stop the text from misleading the agent, nor what
the agent does with its own tools (files, the network, other servers). The
grant's question says so (DL6). On a file the consent is the folders the
user wrote into the client's setup (RA8), with the client's own approval of
each call on top; what the agent then reads goes to its model (RA11). A
review report that is a hard link to a file outside the allowed folders is
read as a file of its own; its content comes back only as a refusal's code
(MF10, AF-MCP-003) unless it is a review report (owasp.md V5).

A cited file (MF26) is read only inside the allowed folders, but there any
text file a case names can be read once the user allows it: a case from
someone else may name a sensitive one. The question names the case, and
the narrower the folders the user allows af-mcp, the less such a case
can reach. A hard link inside an allowed folder to a file outside it is
read as a file of its own, as a review report is.

### B5. af-mcp and the desktop over af-link

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| LK1 | S | Another user's process, or a remote one, connects to the link | Windows: a pipe for its owner and SYSTEM alone, the first of its name, remote clients rejected; Unix: a socket of mode 600 in a folder of mode 700 (DL2, DL13): the records' folder, or, when the socket's path would be too long there, `/tmp/assurance-forge-<uid>`, made mode 700 and used only while it is a folder, not a link, the user's, with no permission for group or others, in a folder others cannot write to or that is sticky; one that is not is refused (`link-socket-folder`) and left as it is, never loosened or taken over, and af-mcp greets a socket there, with the token, only while the folder passes the same checks (#1204) | `the_folder_the_record_and_the_socket_are_the_users_alone` and `a_link_under_a_long_folder_listens_in_the_short_folder_and_is_found` (Linux and macOS), the short folder's checks in `short_folder` (a link, a folder open to others, another user's, a file, a parent others may write to that is not sticky, and af-mcp's check before it greets); on Windows, `the_pipe_and_the_record_are_the_users_alone` reads the pipe's access list back as Windows holds it, and `a_remote_client_is_rejected` opens the pipe through `\\localhost`, as the network would, where a pipe of the test's own that lets remote clients in is reached |
| LK2 | S | A process of the user's that does not hold the token connects | The token in the first line, compared over every byte (DL1, DL2) | `a_wrong_token_or_another_instance_is_not_let_in`, `a_token_is_compared_whole`, `a_connection_let_in_or_refused_for_its_token_is_told`. Compared in constant time by `subtle` (SD11) |
| LK3 | S | A process of the user's reads the token, or names itself as a client the user always allows to file | Out of scope (SECURITY.md: such a process can already write the user's files). A forged name gets what that name was granted: **While this case is open** is for every session of the client (DL6, DL14), so it reads the open case without a question, and **Always** files under the name until the user withdraws it in the Agents dialog, which drops the name's grants to file on the case open with it (#1280); it can add review entries the user sees and can remove, never change the case (SD10, DL7, DL9) | `while_open_is_for_every_session_until_the_case_changes`, `filing_is_asked_apart_and_always_is_kept_for_the_client`, `always_withdrawn_asks_every_session_again_at_its_next_filing`, `an_agent_reads_and_files_only_as_the_user_lets_it` |
| LK4 | I | An agent reads the case before the user lets it, or after the setting is off; or reads the user's pattern library, whose folders may hold patterns unrelated to the case, on a grant to read the case | Off until turned on, nothing listening (DL5); reading granted per client and case, `status` naming nothing before (DL6); **Not now** until the case is opened again; a grant goes when the link is turned off, and a call that waited then asks and reads nothing (#1737); the library only with its own choice in the question to read, unticked by default, listed and read in `AgentSide` only for the sessions it was given to, refused otherwise with AF-MCP-026, and stopped by the user in the Agents dialog (TP15, #900) | `an_agent_reads_and_files_only_as_the_user_lets_it`, `reading_is_asked_once_and_once_is_for_the_session_that_asked`, `not_now_refuses_until_the_case_is_opened_again`, `turned_off_the_link_stops_and_what_was_granted_goes`, `a_call_that_waited_as_agents_were_turned_off_asks_nothing`, `with_no_case_open_nothing_is_asked_and_polls_are_not_listed`, `the_library_is_read_only_when_the_user_included_it_with_reading`, `an_agent_reads_the_library_the_page_told_over_the_link`, `over_the_web_link_an_agent_reads_the_library_the_page_told`; `ui/e2e/web-agents.spec.ts` |
| LK5 | T, E | An agent files, or changes the case, without the user's leave | Filing allowed per client (DL7); a proposal changes the case only when the user accepts it (DL9, RA10); a preview files nothing | `filing_is_asked_apart_and_always_is_kept_for_the_client`, `a_preview_is_a_read_and_files_nothing`, `the_tool_list_is_held`; `ui/e2e/proposal-boundary.spec.ts` (closed GP12, SR11), `ui/e2e/proposals.spec.ts` |
| LK11 | T, E | An agent writes the user's files without their leave, writes what the user did not accept, or writes over another program's change | Saving asked apart from reading and filing (AF-MCP-032), for the session or while the case is open, never **Always**, gone when the case changes, Not now refusing the client (DL21, SG7); the case's session written, never a proposal open (PP3); only the case's own file and its review's report, no dialog: a case with no file, a report place that is another file and a file changed on disk refused (AF-MCP-033, 034, AF-SAVE-004, AF-SAVE-015, AF-REPORT-016, AF-REPORT-017), though a change made in the moment between that check and the replacement is not seen; each save logged (SD13); refused in the browser, asking nothing (AF-MCP-035) | `saving_is_asked_apart_and_never_kept_beyond_the_case`, `an_agent_saves_what_the_user_accepted_once_they_allow_it`, `an_agents_save_refuses_what_would_need_a_dialog`, `the_browser_refuses_an_agents_save_and_asks_nothing`; `ui/e2e/agents.spec.ts` |
| LK12 | I | An agent reads the files the open case cites without the user's leave, or a reading of the case is taken as leave to read them | Asked apart, once reading is granted (AF-MCP-036), for the session or while the case is open, never **Always**, gone when the case changes, Not now refusing the client (AF-MCP-045, which stops no review: the agent goes on without the file and says so; DL22); an af-mcp allowed no folder refuses before the application is called, so nothing is asked for a read that could not be made; what names no file is refused before anyone is asked; the location given to af-mcp only after; each call logged without node, path or text (AF-SEC-014, 015) | `the_desktop_asks_once_apart_from_reading_then_hands_the_location_to_the_shell`, `while_this_case_is_open_and_not_now`, `a_node_that_cites_no_file_here_is_refused_before_the_user_is_asked`, `a_cited_file_is_given_with_the_cases_folder_once_the_user_allows_it`; `ui/e2e/agents.spec.ts` (the question) |
| LK6 | S, T | af-mcp talks to a stale record, a reused process id, or one of several applications | A record counts only when its endpoint answers with its token and instance (DL1); several applications refused (DL4) | `find_takes_the_one_that_answers_and_removes_records_that_do_not`, `several_applications_are_counted_and_none_chosen`, `several_applications_are_refused_and_counted` |
| LK7 | T | A change is made twice when the link drops during it | A read tried again once; a change never (DL3, AF-MCP-014) | `a_read_is_tried_again_and_a_change_is_never_sent_twice`, `a_call_not_answered_in_time_is_given_up_and_the_link_not_used_again` |
| LK8 | D | A connection that never greets, many connections at once, or an endless line wear the application down | af-mcp waits 5 s for a greeting and 60 s for a reply (DL13); the application closes a connection that has not greeted in 5 s, or whose greeting runs past 1 KiB, and keeps at most 16 connections at once, closing one more unread (SR5), at most 8 of them open for a session that asked its user something (DL14); lines at most 16 MiB | `a_connection_that_never_greets_is_closed_in_time_and_told`, `a_greeting_longer_than_one_is_closed_at_once_and_told`, `one_connection_more_than_the_limit_is_closed_unread_and_told`, `connections_kept_for_sessions_leave_places_for_calls`, `a_line_of_the_limit_is_read_and_one_longer_closes_the_connection`, `a_reply_of_the_limit_is_read_and_one_longer_is_not`, `a_call_not_answered_in_time_is_given_up_and_the_link_not_used_again`. The waits are shortened in the tests (`Limits`, `call_within`); `the_limits_hold_their_values` and `af_mcp_waits_five_seconds_for_the_greeting` hold the values |
| LK9 | R | The user cannot tell later which client connected, was refused or was granted what | The dialog lists each client, its grants and its last 20 requests for the run (DL10); a security event log (SD13) | `each_clients_latest_requests_are_kept`; the log: `agents_turned_on_and_off_are_logged`, `each_connection_to_the_link_is_logged`, `grants_and_filings_are_logged_without_the_cases_text`, `a_grant_refused_is_logged`, `an_agent_saves_what_the_user_accepted_once_they_allow_it`, `the_log_is_capped_and_its_oldest_lines_dropped`; af-mcp's log in the same form: `af_mcps_log_is_json_lines_naming_each_refusal_and_never_the_token` |
| LK10 | I | Another account reads the Windows instance record and its token | The record's folder takes `%LOCALAPPDATA%`'s permissions (DL13); the record itself is given the pipe's access list, its owner and SYSTEM alone, nothing inherited, before the token is written into it (SR5) | `the_pipe_and_the_record_are_the_users_alone` |

### B6. af-mcp and the page over the web link

The threats of the web link, each control and the test that holds it, are
[the OWASP plan's table](owasp.md#the-web-link); each row there was broken on
purpose and its test seen to fail. In short:

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| WB1 | S, I | Another website's page, or a rebound name, connects to af-mcp | `Origin` allowed, `Host` the loopback address, path `/`, else 403 (WL2, WL3) | `only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in`; `ui/e2e/web-agents.spec.ts`; a released af-mcp allows only the deployed sites, the development server's origins (`http://localhost:5183`, `http://127.0.0.1:5183`) only a debug build (WL3, decided by the maintainer on 14 December 2026 (#1180)): `a_released_af_mcp_lets_in_only_the_deployed_sites`. Each refusal logged with its `Origin` (MF12) |
| WB2 | S | A program on the computer claims an allowed `Origin` | It must prove the pairing code, never sent; 5 wrong proofs drop it (WL5) | `a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped` |
| WB3 | S | A program takes the port first and poses as af-mcp | af-mcp proves first; the page proves nothing to a side that cannot (WL5); af-mcp says the port is taken (AF-MCP-019) | `the_port_taken_is_said`; `ui/src/core/webAgents.test.ts` |
| WB4 | I | A code given and never used stays good, or a second page takes over; the code, given to the agent, is in its conversation | It expires in 10 minutes unused; a new `pair` replaces it; one page at a time (WL5, WL6) | `a_code_no_page_used_in_time_expires` (with the lifetime shortened; the 10 minutes are a constant), `a_new_code_lets_the_page_paired_with_the_last_go`, `one_page_at_a_time_and_the_page_dials_again_with_its_code`. Residual: the code is in the agent's conversation and its model's context, short-lived; accepted in writing by the maintainer on 14 December 2026 with WL5 as built (MCP01, #1181) |
| WB5 | E | af-mcp listens, or the page dials, when the user did not ask | Listening only after `pair`, on 127.0.0.1 (WL4); dialling only while Agents (MCP) is on (WL2, RA10) | `nothing_listens_before_pair_and_a_code_that_is_not_one_is_refused`; `ui/src/core/webAgents.test.ts`; `ui/e2e/agents.spec.ts` |
| WB6 | I, E | A paired agent reads or changes the case without the user's leave | The desktop's grants, in the page's worker (DL6, DL7, DL9, WL1); an agent's save refused there before anything is asked (AF-MCP-035, DL21), and so is a cited file, which the page cannot reach (AF-MCP-037, DL22). af-mcp reads no file on the word of a page: one that names a file in place of refusing is answered with AF-MCP-037 | `the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing`, `a_file_the_page_names_is_not_read` |
| WB7 | T | A change is made twice when the connection drops | A read sent again within 4 s; a change never (WL8) | `a_read_the_connection_closed_during_goes_on_once_the_page_dials_again`, `a_change_the_connection_closed_during_is_never_sent_again` |
| WB8 | D | Connections held open or messages made huge | 4 handshakes at once, 5 s each, messages at most 16 MiB, a page silent 45 s dropped (WL8, WL12) | `a_connection_that_never_finishes_its_handshake_is_shut_in_time` (the 5 s), `four_handshakes_are_held_at_once_and_a_fifth_closed_unread`, `a_message_of_the_limit_is_read_and_one_longer_closes_the_connection`, `a_page_silent_past_the_limit_is_taken_as_gone_and_one_that_pings_is_not` (the silence shortened by `ASSURANCE_FORGE_WEB_SILENCE`, which never lengthens it); `the_web_links_limits_hold_their_values` holds the values |
| WB9 | I | The traffic is read on the way | It does not leave the computer: the page dials only `ws://127.0.0.1` (WL2); the code is never sent over it (WL5) | **`ws://`, not `wss://`: ASVS V4.4.1 and V12.3.3, accepted in writing by the maintainer on 14 December 2026 (#1180) (GP13)** |

Residual risk: the web link is in 1.0 only if its plan is decided by
mid-January 2027 (SD20); WL3 and WL5 were decided on 14 December 2026, and
WL4, WL7 and WL10 on 25 December 2026. No security event is
kept in the browser (SD13); af-mcp logs the pairing, each refusal and each
call it sends the page.

### B7. Browser storage

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| BS1 | I | Another site's page reads the copies the browser keeps | The page keeps them in its own origin's storage, no cookies, no server (R4, TP9); the daily and released builds on origins of their own (SD20, #562) | The browser's same-origin policy. The two origins are two Workers, each deployed only from the **Web application** workflow with a token for it alone (HO1); that they serve only this build is checked at each deploy (`site.mjs live`, the commit's `version.json`), not between deploys |
| BS2 | I, T | A script on the origin (PG1) reads the case copies or the pairing code, or adds a client to "always allowed" | PG1's mitigations; the web build's CSP (SD16): no inline or `eval`'d script, nothing off the origin | PG1's lint (closed GP15); the CSP's file and the page under it (HO3) |
| BS3 | I | A shared browser profile keeps case copies after the user is done | Recent files the latest 10 (`webRecent.ts`); patterns until removed (TP9); recovery copies until saved or closed (R3) | `ui/src/core/webRecent.test.ts`, `ui/src/core/webRecovery.test.ts`. Residual: a recovery copy set aside is never deleted (R7); removing what the application keeps is [the guide's](guide.md#removing-what-the-application-keeps) (SR13) |

### B8. The hosting and its deploy

Decided by the user on 8 December 2026 (#562): the web application is built
and deployed **from this repository**. One job builds `ui/dist` with a
`contents: read` token and no secret, and attests its provenance; a separate
deploy job, the only one that sees the host's token, uploads that artifact,
in GitHub Environments: `daily` deploys only from `main`, `production` only
from a release tag, with the maintainer's approval of each deploy (a
required reviewer). Code from a fork's pull request never gets the token,
and `pull_request_target` is not used. The host's token is the narrowest it
allows: it deploys, and cannot change DNS or the account. The site is static:
no server code, cookies or analytics. Built on 12 December 2026 (the **Web
application** workflow, `.github/workflows/web.yml`, and `deploy/web/`;
[web hosting](web-hosting.md)): each environment's token can edit only its
own Worker, and the deploy verifies the site's attestation against the
workflow that built it, the ref and the commit before it deploys it. A release's
site is built by the **Release** workflow and kept with the release (#1688). The daily deploy of
`main` runs unattended, when `main` changed and its checks passed; each
release's is approved by the maintainer. `daily.assurance-forge.com` is live
since 12 December 2026, and `app.assurance-forge.com` serves the published
release since 0.5.0, of 22 December 2026. How the host itself answers (its TLS
versions and certificate, plain HTTP, `TRACE`, a folder) was read from the
live `daily.` on 13 December 2026 ([ASVS, the live host](asvs-5-l2.md#the-live-host-13-december-2026)).

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| HO1 | T, E | A pull request, or a workflow step, reaches the host's token and deploys its own page | The 8 December decision above (SD20, SD18): the token only in the two deploy jobs, each in its environment, which check out nothing and deploy only the attested site; no `pull_request_target` | `crates/xtask/tests/web_hosting.rs` (`the_hosting_holds_the_decisions_of_5_and_8_december`, each rule shown to fire); the environments' branch and tag rules are GitHub's, set by the maintainer ([web hosting](web-hosting.md)), and read by no test |
| HO2 | T | A build nobody approved reaches the released site | `production` from a published release's tag on `main`, never one older than the latest published release (`site.mjs release`, looked at again just before the deploy) and only once its commit's CI and Security runs passed, with the maintainer's approval (SD20); the deploy takes the site the release holds and verifies its attestation against the **Release** workflow, the tag and its commit | `web_hosting.rs` (the production deploy's environment and condition, and what it deploys: `a_release_deployed_from_anything_but_its_own_attested_site_fails`); the required reviewer and the tag rule are the environment's, set by the maintainer |
| HO3 | I, T | The deployment sends no CSP, HSTS or framing headers | SD16's headers, one file the hosting is made from (`deploy/web/_headers`), checked in CI, by the nightly ZAP baseline, and against the deployment before 1.0 and after each release | `web_hosting.rs` and `deploy/web/site.test.mjs` (the file); `ui/e2e/csp.spec.ts` (the page under it, no violation); `site.mjs live`, each deploy's last step (the deployment sends every header of the file). The deployment's ZAP scan: SR15 |
| HO4 | I, T | The host is reached over an old TLS version or by plain HTTP, serves a text without its charset, answers `TRACE` or lists a folder | Every file a browser reads as text given its `Content-Type` with `charset=utf-8` by the header file; plain HTTP redirected; TLS 1.2 and 1.3 alone, the zone's setting in Cloudflare, the maintainer's, not the repository's (set on 13 December 2026) | `deploy/web/site.test.mjs` (`typeProblem`, `hostProblems`); `site.mjs stage` refuses a build with a file the header file does not type; `site.mjs live` asks for a file of each type, then for TLS 1.0, 1.1, 1.2 and 1.3, plain HTTP, `TRACE` and `/assets/`, after each deploy: what the repository sets (the headers, the types, the listing) fails the deploy, the zone's settings are warnings on the run (`liveCheck`). Residual: the cipher suites Cloudflare's defaults, accepted by the maintainer on 13 December 2026; Cloudflare's own `405` to `TRACE` without HSTS or a charset, accepted the same day (AS6 of the ASVS assessment) ([web hosting](web-hosting.md#the-host)) |

### B9. Exports and copies the user gives away

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| EX1 | E, T (for the reader) | A case's text in an interactive page or a website kit ends its data block and runs script in the reader's browser | The data escaped so it cannot end the block or open a comment; a policy naming the hash of its one script and one style; a viewer that could end its element refused (DX14) | `a_cases_text_cannot_end_the_data_block_or_open_a_comment_in_it`, `data_block_escapes_exactly_what_dx14_names_and_reads_back_the_same`, `the_policy_names_the_hash_of_the_one_script_and_the_one_style_and_nothing_else`, `a_viewer_that_could_end_its_element_or_open_a_comment_is_refused` |
| EX2 | E (for the reader) | An evidence location such as `javascript:` becomes a link | A link only for an `https:`, `http:` or `mailto:` address the browser's parser reads as written, `rel="noopener noreferrer"`; anything else text (X7 of the diagram export plan, DX15) | `ui/src/viewer/locations.test.ts`, `ui/e2e/reader-evidence.spec.ts` |
| EX3 | I | An export carries more than the user meant | Descriptions, the glossary, locations, problems and findings each in the data only when chosen; never a reviewer's or an agent's name (X4 and X7 of the diagram export plan, DX16) | `ui/src/export/exportReading.test.ts` ('has evidence locations, problems and review findings off unless turned on'); `x7_locations_problems_and_findings_are_in_the_schema_on_their_nodes_and_escaped`, which checks the data holds no member its schema (`docs/reference/af-diagram-1.schema.json`) does not describe; the schema has no field for a name |
| EX4 | T (for the reader) | The review's Markdown, opened in a renderer, carries markup from a case or a report | The reviewer's text and every id escaped (RR10) | `ui/src/review/reviewMarkdown.test.ts` |
| EX5 | E, T (for the reader) | A case's text in an exported SVG, opened in a browser, adds markup or script | Every text and attribute escaped, characters XML forbids left out (X1 of the diagram export plan, DX1) | `text_and_attributes_are_escaped_and_characters_xml_forbids_left_out` |

Residual risk: a review report names its reviewers and the agents' clients
by design (RA3, MF8); whoever is given it reads them.

### B10. Dependencies, DATUM and the catalogue

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| DE1 | T, E | A vulnerable, unmaintained, substituted or harmful crate | `Cargo.lock` committed, and cargo-deny run `--locked`, so a lock out of date with the manifests fails it; crates from crates.io alone; advisories and licences checked; each exception with a reason and a date (SD6, SD7, SD22). No version in its first week, when a harmful one is most often found, but for one that repairs a vulnerability and is named with its advisory, and for `sacm`, the maintainer's own, when crates.io says GitHub built it from libSACM's repository (decided by the maintainer on 26 December 2026). `chrono` kept out of every build (SD8, #896) | **cargo-deny** (`deny.toml`), with its step "chrono is in no build (SD8)", and **osv-scanner** (`osv-scanner.toml`), both required on `main`; in the latter's job each version's age, and its checksum against the index's (`ui/scripts/new-versions.mjs`); Dependabot for Cargo, which waits seven days too. The fuzz targets' own crates are locked in `fuzz/own.lock`, scanned and checked with them, in the same job (#1712). Residual: a harmful version found after its first week; a pull request's own jobs may build a new version before it is refused |
| DE2 | T, E | A vulnerable, substituted or harmful npm package, DATUM's among them | Every package in `ui/pnpm-lock.yaml` with its integrity hash, installed `--frozen-lockfile`; DATUM's six packages pinned to one exact version, published with npm provenance, named in the SBOM (SD19). No version in its first week, as for crates (DE1), but DATUM's, which are the maintainer's own | **osv-scanner** on the npm lockfiles; in the same job each locked package's hash against the registry's signature, a lockfile that pnpm could read in another way, another lockfile, and a setting that would have it install from elsewhere refused, and the provenance of DATUM's six, by its release workflow and the version's tag (`ui/scripts/npm-signatures.mjs`, #1686), and each version's age (`ui/scripts/new-versions.mjs`); the licences of what the interface ships in the **Interface** job; the **SBOM** job. Residual: npm packages are updated by hand (no Dependabot for npm); the provenance of packages other than DATUM's is counted, not verified |
| DE3 | T | The SCCG catalogue changes under the review | Built in from the submodule at its tag and checked as its contract requires (SG1, SG2) | `sg1_the_built_in_catalogue_is_the_pinned_release`, `sg2_each_check_refuses_what_it_is_for`; Dependabot for submodules |
| DE4 | T | A GitHub Action changes under CI | Actions pinned to commits, updated by Dependabot (TM1) | `crates/xtask/tests/workflows.rs` (`every_action_a_workflow_uses_is_pinned_to_a_commit`), whose job is not a required check for a change to a workflow alone; that the commit is the one the action's own project gave the version (for `dtolnay/rust-toolchain`, which has no versions, one on its `master`), not a fork's, `.github/scripts/action_pins.py`, on every change and weekly (#1701); that no action, tool a workflow installs, Rust compiler or Python package of the website's build is in its first week, by the time GitHub, crates.io, Rust's own server or PyPI gives, and that a tool's checksum is in the pinned installer (`.github/scripts/new_tools.py`, #1712; what it does not read is in [OWASP](owasp.md)), but for a version that `.github/new-versions.json` names with the advisory it repairs. Residual: a version moved to a commit that had been on GitHub for a week, and pinned here before anyone notices; a pull request's own jobs may run a new action or tool before it is refused; **OpenSSF Scorecard** (Pinned-Dependencies), on `main`, reporting |

### B11. The build and release path

| | STRIDE | Threat | Mitigation | Held by |
|---|---|---|---|---|
| RL1 | T | A secret is committed, or a workflow's token can write | No secret in the repository; every workflow's token `contents: read` at the top (TM1) | **gitleaks** (required); **OpenSSF Scorecard** (Token-Permissions), reporting |
| RL2 | T | A change reaches `main` unchecked | The ruleset `main-protection`: a pull request, its threads resolved, the required checks (TM1) | The ruleset itself (`gh api repos/lasrod/assurance-forge/rulesets`). Residual: no approving review is required of a single maintainer (#897, after 1.0) |
| RL3 | T | A package installed is not the one built from the tag | Built in CI from a clean checkout of the tag, with GitHub's artifact attestations, SHA-256 checksums and a CycloneDX SBOM per artifact (SD18 and SD19, in their answers once DATUM is public, which it is) | The **Release** workflow (SR12), run on its first tag, 0.4.0-alpha.1 (#1041): checksums and attestations verified from a second download (closed GP10). Signing is Priority 2 |
| RL4 | T | An update channel replaces the application | No updater: the packages' configuration may set nothing but `bundle`, and an updater is refused (DI11) | The **Desktop configuration** job |
| RL5 | T | A package claims other tools' files, or leaves the system's file associations changed | `.sacm` alone (NC6, DI14); the NSIS hooks put back what was there (DI11) | The **Desktop configuration** job and its tests; `the_nsis_hooks_are_wired_and_name_the_sacm_association`, `the_linux_desktop_entry_and_mime_type_name_the_sacm_association`; the **Desktop package** jobs (`crates/af-desktop/packaging/association-cycle.ps1`, not required) |
| RL6 | E | The plugin or the bundle gives an agent more than af-mcp's tools, or hooks | The plugin is held to what it has, not to all Claude Code's reference allows, as it is made (DI6, DI9): the few keys its manifest, skills and agents use, so no `hooks`, no other server and no `memory` (which brings tools that read and write files); frontmatter of plain texts alone, as Claude Code gives an agent whose frontmatter it cannot read every tool; only plain characters, so that no text hides from who reviews it; each tool of an agent named whole, on af-mcp's server, and in af-mcp's own list (its tests); one server, af-mcp, with its very arguments; no `!`, `$` or `@` in a skill's or agent's text, with which Claude Code runs a command, puts in a value or reads a file as it loads; and no file the plugin is not made of. The bundle starts af-mcp alone and lists its tools | `a_plugin_that_breaks_the_reference_or_its_rules_is_refused`, `each_agent_of_the_plugin_names_only_af_mcps_tools`, `the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools`, `the_bundles_manifest_launches_af_mcp_which_answers_initialize_and_tools_list`. Residual: what a skill asks the agent to do in plain words, and the script that starts af-mcp in the plugin's repository (`distribution/plugin-repository/af-mcp.sh`), are read by a person and an agent in review, not by this check. The bundle is not signed |
| RL7 | T | Someone outside the project gets harmful code into it, by a pull request, or by an issue or comment that tells an agent to write it | No code is taken from outside: only a contributor the maintainer has accepted can open a pull request, a setting of the repository, and there is none; code in a report is not used. Only the maintainer can write to the repository, and reads a report from outside before an agent acts on it ([governance](https://github.com/lasrod/assurance-forge/blob/main/GOVERNANCE.md#what-comes-from-outside)); no `pull_request_target` (TM1), so a stranger's code never runs with a secret or a token that can write | `.github/scripts/test_outside.py`; the **Outside contribution accepted** check; `cargo test -p xtask --test web_hosting`. Residual: whoever takes over the maintainer's account can write, which [its protection](maintainer-account.md) makes unlikely and nothing rules out: accepted in writing by the maintainer for 1.0 on 25 December 2026; agents share that account, so GitHub cannot tell an agent's label or merge from the maintainer's |
| RL8 | T | An AI agent that works on the project puts harmful code in it, misled by something it reads, such as a web page or a library's documentation, or by mistake | A change is made on a branch and merged through a pull request that says its risk; an agent that did not write it, or the same one in a fresh session, reviews it; Codex, another company's agent, reviews a class 3 change too, but for files made from others or not text, and unless it cannot run, which the pull request then says ([how](../engineering/review.md#codexs-review)); what [reviewing by risk](../engineering/review.md) says must wait for the maintainer waits; an agent may not publish a release; what comes from outside is read by the maintainer first (RL7). No file may have a character that is not shown, turns the text around or looks like another, nor be one that is not text and not listed with its hash | The required checks on `main`: the tests, **CodeQL**, **gitleaks**; `.github/scripts/hidden_characters.py`. Residual: for a change below class 3, and for one Codex could not review, the agent that reviews is the same kind of AI as the one that wrote, and may miss the same things; an agent decides the class, and no check sees whether Codex reviewed; Codex may miss harmful code too; the maintainer reads code now and then, not every change (#1182). The maintainer has not accepted it, and is looking into how real it is (GP22) |

## #712's ten threats

#712 (§3) lists ten threats. Each is restated for the code as it is, with the
rows above that answer it. The owner of every residual risk is the
maintainer, but where it lies with the user's own agent, which is the
user's (RA1, RA11).

| # | #712's threat | Here | Rows | Residual risk | Owner |
|---|---|---|---|---|---|
| 1 | Unauthorized access to sensitive engineering data | A case read by an agent the user did not allow, another account or site, or a script in the page | MC1, MC2, LK1, LK2, LK4, LK10, WB1 to WB6, BS1, BS2, PG1 | A process of the same user, which with the token and a granted client's name reads the open case unasked (SD10, LK3; out of scope); the hosting's environments' rules, GitHub settings no test reads, and the zone's TLS settings, the maintainer's in Cloudflare (B8, HO4) | The maintainer |
| 2 | Unintended transmission of proprietary information to AI providers | The application calls no provider and holds no key (RA1); a case reaches a model only through an agent the user granted (DL6) or a folder the user allowed (MF3); the user's pattern library only through an agent the user granted it to, apart from the case (TP15, #900) | MC1, LK4, WB6 | What the user's agent sends to its model once granted (RA11) | The user |
| 3 | Prompt injection through documents, evidence or MCP responses | A case's or report's text written to mislead the user's agent | MC5, FL6, EX1, EX5 | Assurance Forge cannot stop a case's text from misleading the agent, nor what the agent does with its other tools (DL6); accepted in writing as the user's residual risk by the maintainer on 14 December 2026 (MCP06, #1181): nothing an agent files changes the case, and a person reviews it | The user, for their agent; the maintainer, for MF10 |
| 4 | Malicious or compromised MCP clients and tools | A client that lies about its name, sends wrong arguments, or tries to apply its own proposal | MC4, MC6, MC7, LK3, LK5, LK11, WB2, WB6 | A forged client name gets that client's grants: it reads while the case is open and files under the name (SD10, LK3) | The maintainer |
| 5 | Unauthorized modification of assurance arguments | The case changed by an agent, a script, a stale save or a crash | MC3, MC4, LK5, PG1, FL3, FL4, FL5 | A person accepts a harmful proposal: a judgement, shown before it is made | The user |
| 6 | Credential theft and secret exposure | The only secrets are af-link's token and the pairing code; no provider key exists (RA1); the host's token, one to an environment and each for one Worker (B8) | LK2, LK3, LK10, WB2, WB4, BS2, HO1, RL1 | The token readable by the user's own processes (SD10); the host's tokens kept as GitHub environment secrets, which the maintainer sets and rotates | The maintainer |
| 7 | Vulnerabilities in third-party dependencies | Crates, npm packages, Actions, the WebView | DE1 to DE4, NB1, NB3, NB4 | #690 on Linux (SD9); fuzzing reaches only the dependencies the five targets read through (NB3) | The maintainer |
| 8 | Malicious SACM/XML files or other imported data | A case, a report, a recovery copy or a pattern written to attack the reader | FL1, FL2, FL6, PG1, EX1, EX5, MC7, NB3 | A pattern file is not fuzzed apart (it is a case file, read as `xmi_open` reads one); fuzzing finds what its time and seeds reach, not every input | The maintainer |
| 9 | Loss, corruption or incorrect interpretation of assurance data | A save, a read, a crash or a proposal that changes what the argument says | FL3, FL4, FL5, MC3, MC8, LK7, WB7 | A recovery copy that cannot be read is kept, not restored (R7) | The maintainer |
| 10 | Compromised installation packages or software updates | A package, plugin or bundle not built from the tag | RL3, RL4, RL5, RL6, DE2 | Checksums and attestations on each release (SR12), no signature: a user who does not check them is not protected by them; signing after 1.0 | The maintainer |

## Gaps

A threat no existing test or check holds. Those the plan already places in a
step are named with it; those this page found are filed, each naming the
step it joins.

| | Gap | Rows | Where it goes |
|---|---|---|---|
| GP1 | No test in this repository that a case with a DOCTYPE or an entity is refused | FL1 | Closed by SR4: `a_case_with_a_doctype_or_an_entity_is_refused` |
| GP2 | A file is read whole before its size is checked; the review report and the recovery copy have no cap; no test of the size or node limits here | FL2, FL6, MC7 | Closed by SR4 (SD14): the tests in FL2, FL6 and MC7 |
| GP3 | af-link's server has no greeting timeout and no cap on connections at once | LK8 | Closed by SR5: the tests in LK8 |
| GP4 | The token is compared by a XOR fold, not `subtle` | LK2 | Closed by SR5 (SD11) |
| GP5 | The Windows instance record inherits its folder's ACL | LK10 | Closed by SR5: `the_pipe_and_the_record_are_the_users_alone` |
| GP6 | No security event log the user can audit | LK9 | Closed by SR5 (SD13): the tests in LK9 |
| GP7 | The desktop's CSP lacks `form-action`, `frame-ancestors`; a release without `custom-protocol` builds; devtools not checked | PG4 | Closed by #1180 (SR6, SD15): the checks in PG4 |
| GP8 | The web build has no CSP or security headers | PG1, BS2, HO3 | Closed by #562 (SR6, SD16): `deploy/web/_headers`, held as HO3 says; the deployment's own scan at SR15 |
| GP9 | The readers of untrusted input are not fuzzed; dependencies' `unsafe` code not run under a sanitizer | NB3 | Closed by SR9 (SD12): the five targets in NB3 |
| GP10 | No release artifacts, checksums, attestations or per-artifact SBOM | RL3 | Closed by SR12 (SD18): the **Release** workflow, run on the tag 0.4.0-alpha.1 (#1041) |
| GP11 | No test that no sequence of af-mcp's tools on a file changes the case's bytes | MC3 | Closed by SR11: `no_sequence_of_af_mcps_tools_on_a_file_changes_the_case` |
| GP12 | No browser test that previewing and closing a proposal leaves the case's revision as it was, nor of a proposal an agent filed (`proposals.spec.ts` holds a person's: the text and the saved state) | MC4, LK5 | Closed by SR11: `ui/e2e/proposal-boundary.spec.ts`. The case's revision is the core's state of the case, which an agent's `of.state` carries; the revision the page draws counts every document shown, a preview's too ([the verification report's draft](releases/1.0.md)) |
| GP13 | The web link is `ws://` (ASVS V4.4.1) | WB9 | Accepted in writing by the maintainer on 14 December 2026 (#1180), with V12.3.3: no certificate a browser trusts exists for 127.0.0.1, the traffic never leaves the computer, and the code is never sent over it |
| GP14 | `glib` 0.18 unsound on Linux (#690) | NB4 | Accepted by the maintainer on 25 December 2026 (SD9), and named in the release statement (SR15) |
| GP15 | No check forbids an HTML or eval sink in `ui/src`, or a test-only switch in `ui/dist` | PG1, PG5, BS2 | Closed by #902: `ui/eslint.config.js` (PG1), `ui/scripts/check-dist.mjs` (PG5) |
| GP16 | No test that af-mcp's standard error carries no case text | MC10 | Closed by SR11 (#903): the log checks in MC10 |
| GP17 | Nothing reads back the Windows pipe's access list, or that a remote client is rejected | LK1 | Closed by SR5 (#904): the tests in LK1 |
| GP18 | af-link's 16 MiB line, and the web link's 16 MiB message, 4 handshakes at once and 45 s silence, are held by no test; the 5 s greeting and 60 s reply waits and the code's 10 minutes are tested only as mechanisms, with shorter values | LK8, WB8 | Closed by SR5 (#905): the tests in LK8 and WB8 |
| GP19 | The hosting's build and deploy (8 December decision) has no check: the build job without secrets, the deploy job's environments and approval, no `pull_request_target`, the two origins | BS1, HO1, HO2 | Closed by #906: `crates/xtask/tests/web_hosting.rs`. The environments' rules and reviewer are GitHub settings no test reads |
| GP20 | Nothing checks that no Tauri command of the desktop's takes a path from the page (TM2) but the pattern library's tests | FL7 | Closed by SR11 (#908): `no_command_takes_a_path_from_the_page` |
| GP21 | Harmful code in a library or tool may pass the checks: a version older than a week in which nobody has found it, a version of an action moved to an older commit, or what the check of new tools does not read, such as Ubuntu's packages ([OWASP](owasp.md)) | DE1, DE2, DE4 | Open. The maintainer has not accepted it, and is looking into how real it is |
| GP22 | Harmful code in an AI agent's own work may pass the tests and the agents' review (#1182) | RL8 | Open. The maintainer has not accepted it, and is looking into how real it is |

## Decisions made by this page

Controls this page relies on existed in the code or the repository but
were never recorded as decisions. This page proposed them, and the
maintainer accepted each:

| | Decision | Why |
|---|---|---|
| TM1 | **Decided by the maintainer on 15 December 2026.** **How a change reaches `main`, and what CI may hold**: only through a pull request with its review threads resolved and the required checks passed (the ruleset `main-protection`); every workflow's token is `contents: read` at the top, and a job that needs more says so itself (as the Pages deploy does); Actions are pinned to commits and updated by Dependabot; no workflow uses `pull_request_target`; no secret in the repository (gitleaks) | What the repository already does (owasp.md, and SR1's reading of the ruleset); it is what the 8 December hosting decision builds on (B8) |
| TM2 | **Decided by the maintainer on 15 December 2026.** **The desktop's commands take no path from the page**: a path comes from a native dialog, the command line, the file open, or the pattern library's folders by id | What `af-desktop` already does (owasp.md V5): a script in the page could otherwise read or write any file the user can |
| TM3 | **Accepted by the maintainer on 14 December 2026 (#1180).** **Two rules stated without an id**: no `unsafe` in first-party code (`unsafe_code = "forbid"`, ARCHITECTURE.md's Rules), and a test-only switch acts only in the build for the tests (owasp.md V13): the interface's in the `e2e` build, the shells' environment variables in a debug build or one with af-link's `test-variables` feature, never shipped, read through `af_link::test_variable` alone (#920) | Rows NB2 and PG5 rest on them; each is a rule the code keeps, recorded in a table that gives it no number |
