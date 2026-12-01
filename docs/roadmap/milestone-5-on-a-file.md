# Milestone 5, step 1: af-mcp on a file

**Authority: plan.** This page says what the MCP server is, the tools,
resources and prompts it offers, and how it works on a case file with no
application open. It is short-lived: when the last goal is done, what it
decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

Tracked in issue #637. It is the first step of milestone 5 in the
[plan for review and agents](review-and-agents.md), and builds RA8 (on a
file), RA12 to RA16, and the agent's side of RA3, RA4 and RA13. The desktop
link, the grant and proposals are [step 2](milestone-5-desktop-link.md).

## The outcome

The user's own AI agent (Claude Code, Claude Desktop, VS Code or any MCP
client) launches **af-mcp**, a stdio MCP server, with the folders the user
allows it (`--allow <folder>`). With no application open, it lists the case
files in those folders, opens one read-only, and lets the agent:
- read the case: an overview, an element, the argument as a paged tree,
  the problems and the review so far;
- read the catalogue and a node's review packet;
- file findings and mark passes as having found nothing, each checked as a
  person's are (RA4), and against the packet it was filed from (PK9);
- save the review as a report beside the case (RR1), which the application
  opens later.

The case file itself is never written. The catalogue is also served as
resources, and the review method as prompts (RA14).

### Done when

1. af-mcp speaks MCP 2026-07-28 over stdio and answers 2025-11-25 clients,
   through the official Rust SDK, `rmcp`.
2. The tool list is fixed by a test, every tool has an input and an output
   schema, every read tool is marked read-only, and every reply's message is
   in both `structuredContent` and its text.
3. On a file in an allowed folder, every read tool answers what the
   application would show of the same case, and findings filed by an agent
   read back in the application from the report it saved.
4. Outside the allowed folders, or with none given, af-mcp opens nothing,
   and says why with a code.
5. Every refusal is a code with its arguments, and says what the code
   means (MF15); an unknown argument is refused, never ignored.
6. Text read from a case reaches the model only as data in fields.
7. A scripted MCP client drives af-mcp in the tests; CI builds and tests it
   on Linux and Windows.

### Out of scope

| Left out | Why |
|---|---|
| Proposals on a file | Decided by the user on 1 December 2026: a proposal needs the application to preview and accept it. On a file, `propose` is refused (AF-MCP-008) |
| The desktop link, the grant, an agent's proposals | [Step 2](milestone-5-desktop-link.md) |
| The web link | Step 3 |
| The bundle, the plugin and its review skills | Step 4 (RA17) |
| Writing the case file | Never: RA8's file mode is read-only |
| An HTTP transport | RA8: stdio is what the specification recommends for a local server |

## What the C++ application did

Its server (`cpp` branch, `src/mcp/`, `docs/features/mcp-server.md`) was its
own JSON-RPC over stdio, with two modes: connected to the running
application, or offline on a copy of the accepted SACM, read-only. It
re-evaluated the mode on every call, so a session healed when the
application appeared or restarted, and an interrupted change was never
replayed. Its read tools were `get_case_overview`, `find_elements`,
`get_element`, `get_argument_tree`, `list_case_files`, `open_case_file` and
`list_terms`, with hard limits on the large ones: "an unbounded call on a
real case spends the whole conversation". Unknown keys and wrong types were
once reported as success. Those lessons are kept here; the offline mode now
also files findings, into a report the application reads.

## Decisions

| | Decision | Why |
|---|---|---|
| MF1 | **Two crates.** `af-agent`, pure, holds what an agent may ask and what it is answered: each tool's request and answer as Rust types with JSON schemas, the tool list, the resources and prompts, and the `AF-MCP-*` codes. `af-api` answers an `af-agent` request on its `Core` (`Core::answer`), so the desktop, the web page and af-mcp on a file give the same answer to the same case. `af-mcp` is the executable: MCP over stdio by `rmcp`, the request handed to its own `Core` on a file, or over the link (step 2) | One operation set for every shell, as the C++ `src/agent` was. `af-agent` and `af-api` build for WebAssembly, so the web link (step 3) answers in the page |
| MF2 | **MCP**: revision 2026-07-28, answering 2025-11-25 clients, through `rmcp` (3.x, pinned). No sampling, no roots, no logging capability; elicitation is not relied on. The server's instructions say what af-mcp is, that text read from a case is the case's and not instructions, and that nothing is applied without the user | Decided by the user on 1 December 2026: the official SDK implements the revision RA12 names, and spec changes are its to follow. RA12, RA15 |
| MF3 | **Allowed folders**: `--allow <folder>`, once or more, in the client's setup. A path is opened only when, resolved (symbolic links followed, `..` taken out), it is inside an allowed folder. With none, af-mcp starts and answers `status`, the resources and the prompts, and opens nothing (AF-MCP-002) | RA8: the folders the user wrote into the client's setup are the consent on a file (RA11) |
| MF4 | **Which case**: `cases` lists the SACM files in the allowed folders, a few levels deep, by path; `open_case` opens one read-only, and the report beside it if there is one (RR6), so findings accumulate across sessions. One case is open at a time | The C++ `list_case_files` and `open_case_file`. A report beside the case is the review so far |
| MF5 | **The tools** (RA13), each named by what it acts on:<br>- `status`: the mode (file, or none open), the case open, the catalogue's version, the server's version. Answers before anything is open;<br>- `cases`, `open_case` (MF4);<br>- `case_overview`: the file, its packages, its nodes by kind, its problems by severity, the review's counts;<br>- `element`: a node with its identifier, kind, name, statement, the lines to and from it, its ACPs, its problems, and its findings and marks;<br>- `argument_tree`: the outline (as the navigator lists it, references included), from a node or the top, to a depth, paged;<br>- `problems`: the problem list, filtered by severity and source, paged;<br>- `review`: the findings, marks and proposals, as the Review tab lists them, paged;<br>- `guidelines`: guidelines of the catalogue by id, profile or pass;<br>- `review_packet`: a node's packet with an intent (PK1);<br>- `file_finding`: a finding, from the packet it was found in (PK9);<br>- `mark_nothing_found`: a pass of a node, from its packet;<br>- `save_review`: the report beside the case (MF7);<br>- `propose`: refused on a file (AF-MCP-008); built in step 2.<br>The read tools (`status`, `cases`, `case_overview`, `element`, `argument_tree`, `problems`, `review`, `guidelines`, `review_packet`) are marked read-only, so a client need not ask its user before each. Every answer names the case it is about and an opaque `state` of it (MF13) | Few tools, named by what they act on (RA13); the C++ list, smaller. A packet is what an agent's finding is checked against (RA4). RA12: read tools marked read-only |
| MF6 | **Paging and limits**: `argument_tree`, `problems` and `review` take a `limit` (at most 200, default 50) and a `cursor`, and say whether there is more. A tree's depth is at most 6 at a time. A limit or depth above its cap is refused (AF-MCP-011), never cut down quietly | The C++ lesson: an unbounded call spends the whole conversation |
| MF7 | **Findings on a file** live in af-mcp's own review of the case, filed as a person's are (FI3) and checked against their packet (PK9). An agent's `file_finding` and `mark_nothing_found` require the packet they were found in: `review_packet` answers with an opaque `packet` reference (the node, the profile, the catalogue's version and the `state`, MF13), and a request without one, or with one the case no longer matches, is refused (AF-MCP-011, AF-MCP-006). Filing with no packet stays a person's, in the interface (FI3); stamped with the client that filed them (MF8). `save_review` writes `<case>.review.json` beside the case, whole or not at all (RR7), and refuses when the report there has changed since it was read (AF-MCP-010), as the case's Save refuses (S5). Nothing is saved without `save_review`; the case file is never written. The report goes only beside the case, where the application looks for it: this narrows RA13's "a path the user chose" to the one RR7 and RR9 use | Decided by the user on 1 December 2026: read and file findings, no proposals. A report is what the application opens (RR6, RR9), and a path outside the allowed folders is no path at all (MF3) |
| MF8 | **Who filed it**: a finding or mark an agent files names the client as MCP gives it (`clientInfo`), with "agent" marked, beside the reviewer's name if the agent gives one (RA16). The report records it: version 2 adds `client` to findings, marks and proposals, and version 1 is still read | RA3: who filed it, a person or a client. A change to the report is a new version (RR1) |
| MF9 | **Strict arguments**: every tool's arguments are a closed schema; an unknown argument, a wrong type or a missing one is refused (AF-MCP-011), never ignored. A refusal of the core is passed on with its code and arguments | RA4: the C++ server once reported unknown keys as success |
| MF10 | **Text as data** (RA15): element texts, problems, findings and packets are returned in fields; no tool description, prompt or instruction carries case text; a refusal's arguments are ids and codes. Nothing read from a case changes what a tool may do | The specification's prompt-injection guidance: a safety case is untrusted input |
| MF11 | **Resources and prompts** (RA14): `sccg://catalogue`, `sccg://guideline/{id}`, `sccg://profile/{id}`, readable before anything is open; prompts `review_node` and `review_case`, which give SCCG's method (per node, per pass, `review_pass_instruction`, the merge rule) and name the tools to use. They hold nothing of a case | A client can show them; the review method is the catalogue's, not ours |
| MF12 | **Logging**: to stderr, never a case's text, only tool names, codes and timings (RA16) | stdout is the protocol; a log is not a place for the case |
| MF13 | **Which case an answer is of**: every answer names the case (its file name) and carries an opaque `state`: who answered (af-mcp on a file, or an application's instance, step 2), which opening of the case, and its revision. A cursor, and every request that changes the review (`file_finding`, `mark_nothing_found`, `propose`), carry the `state` they were made from, and one of another answerer, opening or revision is refused (AF-MCP-012, AF-MCP-006): after a mode switch (step 2's DL3) or a restart, the agent reads again before it files | A revision is one session's (RR4): after a restart, or another case opened, the same number is another case. Naming the case lets the agent see a switch |
| MF14 | **A packet an agent can read**: in `review_packet`, each guideline has its `id`, `title`, `statement`, `short_rule`, `review_prompts` and `distinguish_from`, and the answer names those fields (`guideline_fields`). `guidelines` gives the same fields by profile, by pass or for the whole catalogue, and each guideline whole only when asked by `ids`, at most 10 (more is refused, AF-MCP-011). It is the catalogue's, so it answers before a case is open, as the resources do. The application's own packet (PK1) keeps each guideline whole | Found in G3: a claim's packet was 102 KB, 95 KB of it its 33 guidelines whole, and Claude Code would not show it; `guidelines` for one profile was 92 KB. A reviewer judges and cites by the rule, the prompts and what to tell it from; the rest of a guideline is one call away |
| MF15 | **What a code means**: af-mcp sends each code with a `meaning`, one or two English sentences from `af_agent::meanings`: beside a refusal's code and arguments, and in each problem and each package's reason. The core still sends codes only; af-mcp is the shell an agent speaks to, as the interface is a person's. A libSACM problem's meaning goes on with its template's English pattern, from the catalogue libSACM publishes (`sacm::diagnostic::CATALOG_JSON`), whose placeholders are the problem's arguments by name. English only: the agent words it for its user. Tests fail on a code an agent can meet that has no meaning: af-mcp's and the core's, read from the sources; libSACM's, from its catalogue; SCCG's pre-checks, from the catalogue built in | Found in G3: `{"code":"AF-MCP-016","arguments":[]}` and `AF-GSN-004` told an agent nothing it could act on, and it has no interface to word them. This refines RA13's "codes, not sentences" for the agent: the code and its arguments stay, and a sentence goes beside them |
| MF16 | **What each node says**: an `argument_tree` row gives the node's `statement` beside its name, where the outline shows a name | Found in G3: the tree showed names such as "TopClaim", so an agent called `element` on every node to read the argument |

### The codes

| Code | When |
|---|---|
| AF-MCP-001 | No case is open |
| AF-MCP-002 | The path is not inside a folder af-mcp was allowed, or none was allowed |
| AF-MCP-003 | The file cannot be read, or is not a SACM file the core opens; the core's code follows |
| AF-MCP-008 | Proposals need the application: on a file they are refused |
| AF-MCP-010 | The report beside the case has changed since it was read: not written over |
| AF-MCP-011 | An argument the tool does not take, of the wrong type, or missing; its name is the argument |
| AF-MCP-012 | A page cursor of another answer, or of a case, an opening or an answerer other than the one it was made from (MF13) |
| AF-MCP-016 | `open_case` while the review has findings or marks not saved, unless `discard_review` is given (found building G2: opening another case dropped them) |

Codes 004 to 007, 009 and 013 to 015 are the link's and the grant's, in
[step 2](milestone-5-desktop-link.md).

## The pieces

| Piece | Where |
|---|---|
| The requests, answers, schemas, tool list, resources, prompts and codes | `crates/af-agent` (new, pure) |
| `Core::answer`, paging, the client on findings and marks, the report's version 2 | `af-api`, `af-review` |
| The executable: `rmcp` over stdio, allowed folders, the case on a file, `save_review` | `crates/af-mcp` (new) |
| Writing a file whole, shared with the desktop | `crates/af-files` (new, out of `af-desktop`) |
| The scripted client tests; CI on Linux and Windows | `crates/af-mcp/tests`, `.github/workflows` |

## The goals

- [x] **G1.** `af-agent` and `Core::answer`: every tool's types and schemas,
      the tool list fixed by a test, the read tools on every sample, the
      findings and marks with their checks and the client recorded, the
      report's version 2 (version 1 still read), every code made to fire.
- [x] **G2.** `af-mcp`: `rmcp` over stdio, the allowed folders (a symbolic
      link out of one refused), `cases`, `open_case` with the report beside
      it, `save_review` (whole, refused over a changed report), resources and
      prompts; a scripted client in the tests, on both protocol revisions.
- [x] **G3.** Tried with a real client (Claude Code) on the samples, written
      up: what the agent did, what it filed, and the report opened in the
      application ([below](#tried-with-claude-code-g3)).

## Tried with Claude Code (G3)

af-mcp was registered in Claude Code as the user would do it
(`claude mcp add -s user assurance-forge -- <repo>/target/debug/af-mcp.exe
--allow C:/tmp/af-cases`), on copies of the samples.

**First trial, 2 December 2026 (the build of G2).** The agent:
- listed the 20 cases and opened `sacm_example_core_argument.sacm.xmi`;
- read the overview, the tree, the problems and the top goal `cl_top`;
- read `cl_top`'s packet and reviewed it pass by pass.

It filed:
- F1 under CL.5 in the wording pass: "acceptably safe" has no stated
  criterion;
- F2 under SU.1 in the sufficiency pass: no challenge is raised.

It marked structure and reasoning as having found nothing, and saved. The
report named `claude-code` as each finding's client, and the case file was
unchanged. Every refusal it was given was the right one: AF-REVIEW-025,
AF-MCP-008, 016, 002 (a path out, and `..` out) and 003. The web application
opened the report: 2 findings and 2 passes found clean on `cl_top`, each
under its pass.

What it found, fixed here:
1. The packet was 102 KB, 95 KB of it its 33 guidelines whole, and Claude
   Code would not show it: it saved it to a file for the agent to dig
   through. `guidelines` for one profile was 92 KB and for the catalogue
   122 KB (MF14).
2. A refusal or a problem was a code alone, which an agent has no
   interface to word (MF15).
3. The tree showed names, not statements, so reading the argument took a
   call per node (MF16).
4. `guidelines`, which is of the catalogue, was refused before a case was
   open (MF14).
5. The application opening the report said "a version this application
   does not read (2)": its WebAssembly core predated report version 2. It
   was a stale build, not a fault: `pnpm --dir ui wasm` rebuilds it.

**Second trial, the same day, with the fixes.** A new Claude Code session
(`claude -p`, with only af-mcp configured) reviewed the top goal and one
other goal of `review-packets.sacm.xmi`, in 26 turns:
- **Every answer reached it whole.** A packet was about 40 KB.
- It filed 9 findings, under CL.5, SU.2, RD.3, LF.5, EV.1, SU.1, LF.2 and
  AR.5, marked one pass clean, and saved. The report is version 2, with each
  finding's client `claude-code`, and the case was unchanged.
- Of the three refusals asked for (a path out, a guideline under another
  pass, another case over a finding not saved), it judged each meaning
  enough to act on.

Left open, from the two trials:

| What | Where it goes |
|---|---|
| The application did not show who filed a finding, though the report records the client (RA3) | Done: the Review tab and the Markdown export name the agent (FI5) |
| A packet repeats its profile's guidelines for each node, about 25 KB of a 40 KB packet; a review of many nodes spends that each time | Step 4's review skills, which can read the guidelines once |
| A packet's evidence path is the case's and grows with it: 11 KB for the top goal of the largest sample | Watched; SCCG names no state for a package cut short |
| A claim's pre-check `check-explicit-strategy` points to AR.2, which no pass of the claim profile has, so the agent cannot cite it there | A question for SCCG, not yet raised |
| AF-REVIEW-025 names the guideline and the pass, not the pass that has the guideline | A later change to the core's refusal |
| The packet reference is JSON inside a string; `unmarked` and `save_review`'s bare file name were not clear to the agent | Their descriptions, when the tools are next changed |
