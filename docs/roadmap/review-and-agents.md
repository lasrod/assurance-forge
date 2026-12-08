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
- How an agent reads and reviews an ACP's description (#847). Decided by
  the user on 7 December 2026, AD1 to AD6, in
  [the section below](#an-acps-description-847).

## An ACP's description (#847)

**Status: decided by the user on 7 December 2026**, with the
recommendations below accepted as proposed (AD1 to AD6). The build's
steps 1 to 3 are built (7 December 2026); step 4 is done, the issue filed
as [lasrod/safety-case-core-guidelines#30](https://github.com/lasrod/safety-case-core-guidelines/issues/30) once the user approved its text; step 5, the live run, was run on 8 December 2026, and the user decided the two adjustments it proposes on 8 December 2026 (AD7, AD8), which are built. "Before the build"
says what the build replaced. The user's condition: "later on we need to do proper testing to
see if anything needs further adjustments": the build's last step is a
live review that checks it.

### Before the build (#847)

Add ACP's first choice (W34, the ACP plan's A3) writes a *description*: a
`Claim` tagged `assuranceForge.gsn.acp` = `description` that only `metaClaim`
references name. The view does not draw it as a node (R17). It keeps it in
`view.descriptions`, not `view.nodes`. So:

- The details panel reads it (`Core::element` looks in both lists). The
  editor sets its text as a node's (`set_text` in `af-gsn` looks in both).
- af-mcp's `element` refuses it with AF-REVIEW-001 (unknown node): the agent
  looks only in `view.nodes` (`agent_element` in `crates/af-api/src/agent.rs`).
  An agent reading the line's ends sees the ACP in `acps`, with the claim's id
  and label, and cannot read its text. Yet the editor's text command, which
  `propose` sends, sets that text.
- `review_packet` refuses it with AF-REVIEW-001 too (`af_review::packet`
  finds no node). The person cannot review it either: Element Properties has
  no Review section for it, and a finding names a node with a profile (RA4).
- #846 gave `acp_of` (V33) to a confidence claim drawn as a node only.

### What the standards say

- GSN v3 §1:5.2.3: "The corresponding argument could be located in a
  paragraph of accompanying text, a goal in the local argument, or a goal in
  a separate module." A description is the first: text, not a goal (R17's
  basis in the mapping record).
- GSN v3 §1:5.3.1: an ACP shows that "a separate confidence argument
  documenting the reasons for having confidence in the relationship" is
  provided. §1:5.3.2: its identifier "may be a reference to a goal, a section
  in a document, or other form of unique reference". So the text is an
  argument about a relationship, or a pointer to one. It is not a premise of
  the risk argument.
- SACM 2.3 §11.10: `Assertion.metaClaim`, claims about an assertion. The
  `Claim` is only the carrier the editor chose (A3).
- SCCG 0.11.0 has no element for it. Its `selectable_elements` are Goal,
  Strategy, Solution, Context, Assumption, Justification and Counter Claim
  (and CAE's). Its seven profiles each apply to some of those. No profile,
  package or field names an ACP or a confidence argument. V14 gives a role
  only to what the view draws as a node of a known kind.

What the view builds is a Goal's `Node`, so `af_sccg::role` would call it a
`claim` if it were asked. Under `claim_review` its `PARENT`, `CHILDREN`,
`STRATEGY`, both contexts and `EVIDENCE_PATH` would be empty, as R17 lets
nothing else name it. `check-evidence-trace` (V16) would report it as a
claim no Solution supports. `check-explicit-strategy` (V15) would be clear:
it fires only on a sub-claim with no Strategy between.

### The options

**Option 1: read it; no packet.** `element` answers for a description as for
a node. A packet is refused with a code that says what it is.

- Core: `agent_element` looks in `view.descriptions` after `view.nodes`, and
  so does `node_ref`, which gives the answer's identifier and kind. The
  answer has its identifier, name, statement, `acp_of` (V33, already worked
  out from `view.acps` by the claim's id), its pattern tokens (R34), its
  problems, and a mark that it is a description (`description: true`, as the
  details panel's `acpDescription`). Its `kind` stays `goal`, as the view
  builds it, so the contract's kinds do not change; the mark says what it
  is. `above` and `below` are empty: R17 lets no line reach it. Findings and
  marks are empty: it has no profile. Each entry of `acps` on other nodes
  says whether its claim is a description.
  `af_review` tells a description from an unknown node: `review_packet`,
  `file_finding`, `mark_nothing_found` and `cite_finding` refuse one with a
  new code, AF-REVIEW-040, with the description's id and each relationship
  it is the ACP of. A review request does not take one (AF-REVIEW-040 too).
- af-mcp: no new tool. The `element` tool's description, AF-REVIEW-040's
  meaning in `af_agent::meanings` (a test fails without one), and the MF10
  test's entry for `element`.
- SCCG passes: none.
- Interface: the details panel already reads it and shows no Review
  section. AF-REVIEW-040 gets words, in English and Japanese, where the
  interface words review refusals (`reviewRefusal`,
  `ui/src/FindingDialog.tsx`): the core may send it on a path the interface
  takes, so it is not left to a code's fallback.
- Records: V14 adds an ACP's description (no role, no profile); V33 says
  `element` reads one; AF-AI-020 in `docs/capabilities.toml`, with
  `cargo xtask capabilities` run; PK1 and MF5 in `ARCHITECTURE.md`.
- Cost: small, about a day with tests. It touches af-api (`agent.rs`),
  af-review (the refusals), af-agent (the answer's fields and the code's
  meaning), af-mcp's stdio and MF10 tests, and the interface's words for
  the code.
- What it leaves: the text is read, never reviewed against SCCG. A person
  reads it, or reviews it when it is turned into a goal.

**Option 2: Option 1, and the text travels with its line.** The packet of
each node at the line's ends carries the ACPs of its lines with their texts,
in the packet's `element`, beside `acp_of`.

- Core: `af_review::packet` gains a field in `Selected`. PK1 changes.
- af-mcp: the packet's schema.
- SCCG passes: no package or field holds it. SCCG says "data under any other
  name is not seen", so a reviewer following SCCG may ignore it. No
  guideline asks for it.
- Interface: the Review packet dialog (Development mode) shows it.
- Cost: small to medium, about a day.
- Risk: GSN v3 §1:5.3.1 calls it "a separate confidence argument", about
  the relationship, not a premise of the goal. A sufficiency pass of the goal
  above may take the confidence text as support for the goal, and file on
  the goal what is wrong with the text.

**Option 3: review it as a claim, with `claim_review` whole.** Give a
description the role `claim`.

- Core: `af_sccg::role` and `af_review`'s `Case::node` look in
  `view.descriptions`. The packet is built as for a top goal with no support.
- af-mcp: Option 1's `element` change, without AF-REVIEW-040: a
  description then has a packet.
- SCCG passes: all four of `claim_review`. The structure and sufficiency
  passes judge a paragraph of argument as an unsupported claim. This is the
  false orphan of #805 again, by construction. `check-evidence-trace` is a
  candidate on every description.
- Interface: a Review section and Ask an agent to review for a description;
  RP2 counts it in a request; V16 adds an EV.1 candidate to the Problems
  panel for every description in every case.
- Records: V14's rule changes (a role for something not drawn as a node).
- Cost: medium. It reads GSN's accompanying text as a goal, which §1:5.2.3
  tells apart.

**Option 4: review its wording only.** The role `claim`, and a packet of
`claim_review`'s `wording` pass alone (MF19's mechanism).

- Evidence for it: in the live review, the wording pass found three valid
  defects in ACP2, a confidence goal (F3, F5, F11 in
  [the live review](../testing/live-review.md)).
- Against it: a profile cut to one pass is a profile SCCG does not publish
  (RA2: everything from the catalogue, nothing kept by hand). RP2 would never
  count the node as checked. The pass asks for "one falsifiable and
  unambiguous proposition", and a description is a paragraph of argument.
- Core, af-mcp and interface: as Option 3, with the pass fixed.
- Cost: medium.

### Recommendation

**Option 1 now, and raise the rest with SCCG.** Reading is a question with
no review semantics; it closes the gap where an agent can write a text it
cannot read. Which profile reviews a confidence argument written as text is
SCCG's question, as which package carries an ACP's relationship already is
(V33). Options 3 and 4 decide it for SCCG, and Option 3 against GSN's text.
Option 2 puts unnamed data into another node's review. When SCCG publishes
an element or profile for it, the packet follows, as PK5 and V33 say.

### Decisions

| | Decision | Why |
|---|---|---|
| AD1 | **`element` reads an ACP's description** (R17): as a node, with its identifier, `acp_of`, its tokens and its problems, its kind `goal` as the view builds it, and `description: true`; no lines, findings or marks | Decided by the user on 7 December 2026. Issue question 1: reading has no review semantics. The details panel and the editor's commands already reach it |
| AD2 | **An agent is told the claim is a description** wherever it meets one: each `acps` entry carries `description: true`, and so do `review_request`'s `selected` and each of its requested nodes, read on `view.descriptions` too (clicking an ACP selects its description, so "review the selection" can name one), with no profile; the text is read with `element` | Decided by the user on 7 December 2026, with the kind kept `goal` (AD1). One call more, and no case text in a new field (MF10) |
| AD3 | **A description has no role and no packet** (V14): `review_packet`, `file_finding`, `mark_nothing_found`, `cite_finding` and a review request refuse it with AF-REVIEW-040, naming the description and its relationships, in place of AF-REVIEW-001; its meaning says to read it with `element` | Decided by the user on 7 December 2026. Issue question 2: GSN v3 §1:5.2.3 and §1:5.3.1 make it accompanying text, an argument about a relationship; SCCG names no element for it |
| AD4 | **Not carried in another node's packet** (Option 2 rejected) | Decided by the user on 7 December 2026. SCCG names no field for it, and GSN v3 §1:5.3.1 calls it "a separate confidence argument", about the relationship |
| AD5 | **Raised with SCCG**, as one issue: an element and profile for a confidence argument written as text, and a field for the assertion a confidence claim is about (V33). The packet follows what SCCG publishes | Decided by the user on 7 December 2026; the issue's text is put to the user before it is filed. Filed as [lasrod/safety-case-core-guidelines#30](https://github.com/lasrod/safety-case-core-guidelines/issues/30) on 7 December 2026, the user having approved it. A profile's semantics are SCCG's, and V33's open point is the same question |
| AD6 | **The records follow the decision**: V14 and V33 in the mapping record, AF-AI-020 in `docs/capabilities.toml`, PK1 and MF5 in `ARCHITECTURE.md` | Decided by the user on 7 December 2026. As #847 asks |
| AD7 | **The review skill reads a description**: a node marked `description`, or refused with AF-REVIEW-040, is read with `element`; its text and relationships are told to the user, and nothing is filed | Decided by the user on 8 December 2026, after the live review: its first adjustment. The run stopped at AF-REVIEW-040 and never told the user the text it was asked about. Built: the skill's line, held by the `xtask` plugin check |
| AD8 | **A description is no premise** (the live review's option A): the `element` tool's description and the pass reviewer say that a description argues confidence in a relationship (GSN v3 §1:5.3.1) and is not a premise of the nodes at its line's ends; the reviewer judges the node without it, and says in its report where it bears on a finding. AD1 to AD4 stand | Decided by the user on 8 December 2026, after the live review: its second adjustment, option A. One reviewer took the text as support and found nothing where another, not reading it, filed the same doubt. Built: the tool's description, the pass reviewer's rule and report (and its stop on AF-REVIEW-040 for its own node), and the skill's passes judged without agents, held by the `xtask` plugin check |

### The build

1. **Reading** (AD1, AD2): `element` and `node_ref` look in
   `view.descriptions`, and so does `agent_review_request`'s `by_id`, which
   reads each requested node; the `description` mark on the answer, on each
   `acps` entry, and on `review_request`'s `selected` and requested nodes.
   Tests in af-api's `agent.rs`, one with a description selected.
2. **Refusing** (AD3): AF-REVIEW-040 from `review_packet`, `file_finding`,
   `mark_nothing_found`, `cite_finding` and a review request, with its
   meaning in `af_agent::meanings`; its words in English and Japanese in
   `reviewRefusal` and the interface's messages. af-mcp's stdio test, and
   MF10's probe (`a_cases_text_comes_back_only_in_the_fields_that_carry_it`)
   also calls `element`, `review_packet` and `file_finding` on each `acps`
   entry's claim, so a description's text is held to the fields that carry
   it.
3. **Records** (AD6): V14 and V33, AF-AI-020 with `cargo xtask
   capabilities`, PK1 and MF5.
4. **SCCG** (AD5): the issue filed once the user has read its text. Done:
   [lasrod/safety-case-core-guidelines#30](https://github.com/lasrod/safety-case-core-guidelines/issues/30), 7 December 2026.
5. **A live review**, the user's condition: over MCP with a real agent, on a
   case with ACP descriptions, as [the live review](../testing/live-review.md)
   was run. It checks that the agent reads a description with `element`,
   follows the `description` mark, and stops at AF-REVIEW-040 without filing
   on the description, or on its line's ends in its place. Where it does
   not, AD1 to AD4 are adjusted. Run on 8 December 2026
   ([its record](../testing/live-review.md#an-acps-description-8-december-2026-847)),
   three sessions on `acps.sacm.xmi`, one with the description selected in
   a stand-in for the application. The agent followed the mark and read
   the description with `element` where a mark led it, and filed nothing on
   it or in its place. It did not read the text after AF-REVIEW-040, and one
   pass reviewer of the goal above took the text as support and found
   nothing where another node's reviewer, not reading it, filed the same
   doubt. The user decided the two adjustments the record proposes on 8
   December 2026, the skill's line (AD7) and option A (AD8), AD1 to AD4
   standing.
6. **The adjustments** (AD7, AD8): built. The review skill reads a
   description with `element`, tells the user its text and relationships,
   and files nothing; the `element` tool's description and the pass
   reviewer say a description argues confidence in a relationship and is
   no premise of its line's ends, and the reviewer judges the node without
   it and says where it bears on a finding. `cargo xtask distribution`'s
   plugin check refuses a skill or a pass reviewer that drops either. Not
   yet run again with a real agent.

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
