# Milestones 4 and 5: review, and agents over MCP

**Authority: plan.** This page says how a safety case is reviewed against the
SCCG catalogue, by a person and by the user's own AI agent; how an agent
reaches Assurance Forge over the Model Context Protocol (MCP); and what keeps
that convenient and secure. It replaces the two rows of the
[Phase 0 release plan](rust-rebuild-phase-0.md#releases) for milestones 4 and
5. Each milestone gets step pages of its own, as milestones 2 and 3 did; this
page is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
when milestone 5 is done.

## The outcome

Review against the Safety Case Core Guidelines is the reason many users will
choose this tool, so it is built to be trusted:

- **Milestone 4, review.** A person reviews a node against the guidelines of
  its SCCG profile and files findings, each citing a guideline. A finding may
  carry a proposed change: SACM operations the user previews on the diagram
  and accepts as one undo step, or rejects. Findings and proposals live in the
  session and are saved as a review report beside the case. The review packet
  of a node, what SCCG says a reviewer is given, is built deterministically by
  the core, and every finding filed is checked against the catalogue.
- **Milestone 5, agents.** The user's own AI agent (Claude Code, Claude
  Desktop, VS Code, or any MCP client) connects to Assurance Forge over MCP,
  reads the case, the catalogue and a node's review packet, runs SCCG's
  review passes with its own model, and files findings and proposals that
  appear in the application for the user to accept or reject. It works with
  the desktop application, with the web application open in a browser, and
  on a file with neither open.

Assurance Forge stores no API key and calls no AI provider. The model, its
account and its terms are the user's, in the client the user chose; the case
reaches it only after the user turns MCP on and grants that client in the
application.

## What we learned before deciding

Read on 30 November 2026.

**The C++ application** (`cpp` branch; AF-METH-002 to 011 and AF-AI-* of the
[capability matrix](../reference/cpp-capability-matrix.md)):

- Its built-in reviewer called OpenAI only, with a key in the system secret
  store; provider profiles (its ADR 0015) were never built. It had no
  per-send consent dialog, and a setting promising data was sent only on
  explicit action was saved and never read.
- Its review prompt and result contract worked once the catalogue supplied
  everything: guideline lists, doctrine and word lists kept by hand drifted
  from the catalogue and cited retired guidelines. Sending `claim_review` as
  its four passes raised findings cited as intended from 18 of 31 to 26, for
  about 47% more input. The model's own severity was "warning" 149 times in
  149, and was dropped. Prompted JSON was parsed after stripping fences;
  structured output was never used.
- Its MCP server was a separate stdio executable linked to the running app
  over a user-only named pipe or socket with a 256-bit token, with two gates
  (MCP on, and a per-session grant), proposals staged into a working draft,
  and no tool that applies a change. Unknown keys and wrong types were once
  reported as success. Drafts and review items lived in side files
  (`.af/drafts`, `reviews/*.af.json`); the rebuild's lesson is that the worst
  defects came from second models kept beside the SACM document.

**Simulation Studio** (another of the user's applications; its decision
record on its local agent bridge and MCP companion, and its live tests):

- A Node companion speaks stdio to the client and a loopback WebSocket that
  the **page dials**, because a browser tab cannot listen: 127.0.0.1 only, an
  `Origin` allowlist, one page at a time, no token. Later clients become
  relays to the first.
- Three modes (read, preview, commit), checked in the document's worker, not
  the companion; the mode resets to read at each page load. A refused call
  makes the page ask the user (Allow, Always allow this assistant, Not now),
  and the agent is told to wait and retry.
- Edits go as a group of operations: one transaction, one undo step,
  `expectedRevision`, a preview key, and an outcome ledger so a timed-out
  write is never applied twice. The operation vocabulary is generated from
  the Rust types. Guides are served beside the tools, and as a Claude Code
  plugin with planner, builder and blind reviewer agents.
- What went wrong: Claude Code shows only `structuredContent`, so every reply
  carries its message in both halves; large documents through the model
  stalled, so tools take and write paths; refusals carried no code.

**MCP and the ways to a model** (the specification and client documentation):

- The current revision, **2026-07-28**, makes the protocol stateless (no
  `initialize` session), replaces server-initiated requests with
  `input_required` results, adds an extensions framework (tasks, MCP Apps),
  and **deprecates sampling**, roots and logging. Claude does not support
  sampling. A server cannot borrow the client's model; the client's agent
  must do the reasoning itself.
- The security guidance prefers **stdio** for local servers; a local HTTP
  server must check `Origin` (DNS rebinding), bind to 127.0.0.1 and
  authenticate. Tool confirmation is the client's SHOULD, so a server that
  must not change an argument silently enforces that itself. Document content
  is untrusted text in the model's context (prompt injection).
- Anthropic does not permit "sign in with Claude" in third-party apps;
  OpenAI's sign-in is a partner trial; OpenRouter offers a user key by PKCE.
  Local models (Ollama, LM Studio) and in-browser models (Chrome's Prompt
  API) need no key and are weak for a review of this kind.
- WebMCP (`document.modelContext`) is a W3C community draft in a Chrome
  origin trial; no agent is documented to consume it yet.

## Decisions

| | Decision | Why |
|---|---|---|
| RA1 | AI review reaches a model only through the user's own agent over MCP. The application holds no API key, has no provider code and sends nothing to a provider. A built-in reviewer is not planned; if users without an MCP client need one, it is reopened as a choice between a local model and a key in the system secret store, never a key in a file | Decided by the user on 30 November 2026: convenient and secure, no stored key unless absolutely necessary. Sampling is deprecated and unsupported by Claude, and no provider offers a sign-in a tool like this can use |
| RA2 | A review is per node, as SCCG prescribes: its role chooses one profile; the core builds the node's **review packet** (the profile, its passes with `review_pass_instruction` filled, `review_pass_merge`, each guideline whole with `distinguish_from`, the data packages under SCCG's exact field names with their availability, and the pre-check results with their interpretations) | SCCG's workflow, and the C++ lessons: everything from the catalogue, nothing kept by hand; a package we have no carrier for is `not_implemented`, never empty |
| RA3 | A **finding** names one node, the guideline(s) it cites, the pass it was found in, what is wrong and the repair, as SCCG's comment format; who filed it (the user, or the client's name) and whether that is a self-review; the SCCG version; and the node's text at the time, so a finding whose node has changed is shown as stale. It has no severity | SCCG publishes no severity, and a model's was meaningless. A record that names its catalogue and reviewer can be checked later |
| RA4 | Every finding filed is checked: the node exists and has a profile; each guideline is published and in that node's profile; a retired id is refused, naming its replacement; unknown fields are refused, not ignored. A finding filed from a review packet (an agent's) is also checked against it: the node was the packet's, and each guideline is in the pass named | The C++ server once reported unknown keys as success; SCCG's merge rule counts a finding only in its own pass. A person filing by hand has no packet, so the packet checks are for packets only |
| RA5 | A **proposal** is a group of commands, the same commands the interface sends (W1 to W46), with the revision it was made against. It is previewed on the diagram and accepted as one undo step, or rejected; one whose revision is stale is refused at accept and can be made again. A proposal may answer a finding | "Never silently change an argument": the user accepts each change; one command vocabulary for the interface, reviews and agents (ARCHITECTURE's change flow) |
| RA6 | Findings and proposals live in the session, not in the SACM file and not in a side folder. **Save Review…** writes a review report beside the case (JSON, and Markdown for people) with the SCCG version, the reviewers, each finding and open proposal, and the node texts reviewed; opening a report brings back its findings: those whose nodes still read the same as they were, and those whose nodes have changed as stale (RA3), with the text they were filed against; those whose nodes are gone are counted and listed apart. Its proposals are checked again. Amended by step 4's RR5 ([in `ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-reports)): accepted and rejected proposals are kept in the report too | Decided by the user on 30 November 2026. The C++ side files were a second model; a report is a record the user keeps or shares |
| RA7 | Manual review comes first (milestone 4): the user files, edits and resolves findings in a **Review** tab, and proposes changes by editing in a proposal instead of the case | The same model for people and agents; usable without any AI; a reviewer of the agent's own work |
| RA8 | **af-mcp** is a stdio MCP server the client launches. It reaches the open case by a link: to the desktop application over a user-only named pipe or Unix socket with a random token from an instance record in the user's runtime directory; to the web application over a loopback WebSocket the page dials. With neither, it opens a file itself, read-only, and may write a review report beside it, but only a file inside a folder the user named when setting af-mcp up (`--allow <folder>`, once or more); with none named, it opens nothing | Decided by the user on 30 November 2026. stdio is what the specification recommends for local servers; the link is the C++ design (desktop) and Simulation Studio's (web); the same binary serves both shells. On a file, no application is there to ask: the folders the user wrote into the client's setup are the consent (RA11), and the client's own approval of each tool call is on top of it |
| RA9 | The web link: 127.0.0.1 only, an `Origin` allowlist (the deployed site and development ports), a pairing code the page shows and af-mcp is given, one page at a time. The page dials only while MCP is on (RA10), from localhost and from the public site alike; the browser asks for local network access the first time | Decided by the user on 30 November 2026, as Simulation Studio did; the pairing code adds the authentication the specification asks for, which Simulation Studio left out |
| RA10 | Permission: MCP is off until the user turns it on (a setting of the user's, kept as the layout is). Each connection is granted in the application ("Allow *client* to read this case": once, while open, or not). A granted client may **read**; it may **propose** (file findings and proposals) when the user allows it, asked in the application the first time, with "always for this client" remembered per user. No client can accept or apply anything | Decided by the user on 30 November 2026. Simulation Studio's prompt instead of a dead end; the C++ two gates; the user accepts every change |
| RA11 | The grant dialog says what reading means: the client will send what it reads to the model its user configured. Nothing else leaves the machine, and nothing does before the grant; on a file without the application, before the user has named its folder (RA8) | No data leaves the machine without the user's explicit consent; with an agent, the consent is to that client |
| RA12 | MCP revision 2026-07-28, answering 2025-11-25 clients too. No sampling, no roots; elicitation not relied on. Tools carry `outputSchema` and give each reply's message in both `structuredContent` and text; read tools are marked read-only; the tool list is fixed by a test | The current specification; Simulation Studio's live-test finding that Claude Code shows one half only |
| RA13 | The tools are few and named by what they act on: status and connection; the case overview, an element, the argument as a paged tree, the problems; the catalogue and a node's review packet; file findings; propose changes (preview, then file), with the command vocabulary described from the Rust types; the outcome of a request. Large results are paged, and a report can be written to a path the user chose | Simulation Studio's conventions; the C++ tool list, smaller. Codes, not sentences, in every refusal (the core's rule); af-mcp, which has no interface to word them, adds what each code means beside it ([MF15](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-a-file)) |
| RA14 | The catalogue is also served as resources (`sccg://catalogue`, `sccg://guideline/{id}`, `sccg://profile/{id}`) and the review method as prompts (review a node, review the case), readable before any grant | A client can show them; nothing of the case is in them |
| RA15 | Document text reaches the model as data: element texts are returned in fields, never in tool descriptions or instructions, and the server's instructions say that text read from a case is the case's, not instructions. Nothing read from a case widens what a tool may do. A test holds it (MF10 in [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-a-file)), and the question that grants reading says what is left to the user's agent (DL6 of [the desktop link](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-the-desktop)) | The specification's prompt-injection guidance; a safety case is untrusted input |
| RA16 | af-mcp logs to stderr, never the case's text. Every finding and proposal is stamped with the client that filed it, and the application shows the connected clients and their recent requests | Simulation Studio's rule; the user can see what an agent did |
| RA17 | Distribution: af-mcp ships inside the desktop packages, the same version as the application; a Claude Desktop bundle (`.mcpb`) and a Claude Code plugin carry it with the review method as skills (SCCG's passes, one reviewer per pass, a reviewer that has not seen the author's reasoning); the application's MCP dialog shows the setup for each client | One-click setup is what makes it convenient; Simulation Studio's plugin; the C++ setup was pinned to a project and copied by hand |
| RA18 | WebMCP is not built now. It is reopened when an agent consumes it | A draft in an origin trial with no documented consumer |

## Open, for the step pages

- How each data package's fields are read from SACM: the mapping record gets
  a row per field, as for the registers (RA2). Decided in
  step 3, PK2 and PK5, now in [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-packets).
- The review report's format, and whether opening one may restore proposals
  across a file's revisions (RA6). Decided in
  step 4, RR1 to RR5, now in [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-reports): proposals come back
  current or stale by a digest of the case, and decided ones are kept (RR5
  amends RA6).
- How a proposal is previewed: on the diagram as the change would leave it,
  marked, while the case stays as it is (RA5). Decided in step 2,
  PP3 and PP4, now in [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-proposals).
- Whether "propose" also allows an agent to write new nodes into a proposal
  from SCCG's `authoring_guidance`, or only to answer findings. Decided by
  the user on 1 December 2026: any of the editor's commands, each proposal
  previewed and accepted or rejected by the user
  ([step 2's DL9](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-the-desktop)).
- The hub and relay of Simulation Studio, if several clients at once prove
  needed (RA8).

## The steps

| Milestone | Step | What | Waits on |
|---|---|---|---|
| 4 | 1 | **Findings** ([in `ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-findings)): the model in `af-review`, the Review tab, manual findings citing guidelines, checked against the catalogue and the node's profile (RA4), stale when their node changes | Milestone 3, step 5 |
| 4 | 2 | **Proposals** ([built](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-proposals)): a group of commands made in a proposal, previewed on the diagram, accepted as one undo step or rejected | Step 1 |
| 4 | 3 | **Review packets** ([in `ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-packets)): a node's packet built from the catalogue and the mapping, with the data package rows in the mapping record, and the packet checks of RA4 | Step 1 |
| 4 | 4 | **Review reports** ([in `ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-reports)): Save Review… and opening a report | Steps 1 and 2 |
| 5 | 1 | **af-mcp on a file** ([in `ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-a-file)): the server, read tools, resources and prompts, headless in the folders the user allowed (RA8), with a scripted client in the tests | Milestone 4 |
| 5 | 2 | **The desktop link** ([in `ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-the-desktop)): the instance record, the pipe or socket and token, the grant and the propose prompt, findings and proposals arriving live | Step 1 |
| 5 | 3 | **The web link** ([in `ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#the-web-link); built on 6 December 2026): the WebSocket the page dials, the pairing code, the same grants. RA9's details left open (the port, the code, its lifetime, the origins) are proposed there, WL1 to WL12 | Step 2 |
| 5 | 4 | **Distribution** ([in `ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#distribution); built on 7 December 2026): the bundle, the Claude Code plugin with the review skill and the pass reviewer, the MCP dialog's setup, made by `cargo xtask distribution` as files and not published. How RA17 is built is decided there, DI1 to DI8, by the user on 7 December 2026 (accepted as proposed): where the sources live, how the bundle and plugin are made (one per system and processor), the bundle's folder option, the plugin, the review skill with one pass reviewer per pass, the setup each client is shown, and where af-mcp is found. The desktop packages that ship af-mcp, the bundle and the plugin are made by `pnpm --dir ui package` (#793; DI10 to DI12 proposed), not signed yet, and publishing is a later step | Step 2 |
| 5 | 5 | **A live review** ([its record](../testing/live-review.md); built on 7 December 2026): the plugin reviewing the sample cases with a real client, its findings checked, written up as Simulation Studio's live tests were | Steps 3 and 4 |
| 5 | 6 | **A case built by an agent** ([its plan](agent-authoring.md)): open proposals rebased when one is accepted, one proposal after another, filing while the user looks, why a proposal is made, waiting for a decision, and a trial building a case from a folder of evidence | Step 2, and File ▸ New case |

## Out of scope

- A built-in reviewer, a provider profile, an API key (RA1).
- Consensus review (several runs compared), translation review, and the C++
  application's confidence assessments.
- An HTTP MCP server inside the application.
- Agents accepting their own proposals (RA10).
