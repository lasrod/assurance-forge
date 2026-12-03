# Milestone 5, step 2: the desktop link

**Authority: plan.** This page says how af-mcp reaches the open desktop
application, how the user grants an agent the case and lets it propose, and
how what an agent files arrives in the application. It is short-lived: when
the last goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

Tracked in issue #638. It is the second step of milestone 5 in the
[plan for review and agents](review-and-agents.md), and builds RA8 (the
desktop), RA10, RA11, RA13's `propose`, and RA16. It builds on
[step 1](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-a-file) (MF1 to MF16).

## The outcome

The user turns **Agents (MCP)** on in the desktop application. An agent's
af-mcp then finds the application at the moment it is called, and works on
the case the user has open rather than on a file. The first time a client
reads the case, the application asks the user ("Allow Claude Code to read
brake.sacm.xmi?"). The first time it files a finding or a proposal, it asks
again ("Allow Claude Code to file findings and proposals?", with "always
for this client").

What the agent files appears as it is filed:
- findings and marks in the Review tab and Element Properties;
- proposals in the Review tab, current, for the user to open, accept or
  reject.

No agent accepts or applies anything. The application lists the connected
clients and what each asked for.

### Done when

1. With Agents (MCP) on, af-mcp finds the one running application at each
   call, over a user-only named pipe (Windows) or Unix socket, with a token
   from an instance record. With it off, or no application running, af-mcp
   works on a file as step 1 says.
2. A session heals: the application starting, closing or restarting is an
   ordinary event, not a dead session. An interrupted change is never
   replayed.
3. Reading is granted per client and per case, in the application. Filing
   is allowed per client, once or always.
4. `propose` previews a group of commands against the case as it is, and
   files it as a proposal. Any of the editor's commands may be in it, and it
   is checked command by command. No tool accepts.
5. What an agent files appears in the application at once, stamped with its
   client.
6. The application lists the connected clients and their recent requests,
   never the case's text.
7. There are tests of the link (a scripted client against a desktop core),
   browser tests of the dialogs, and the desktop driven where the session
   allows.

### Out of scope

| Left out | Why |
|---|---|
| The web link | Step 3: the same grants, over a WebSocket the page dials (RA9) |
| Setup per client in the MCP dialog, the bundle and the plugin | Step 4 (RA17) |
| Several clients connected at once to one application, beyond being listed | RA's open question on a hub and relay, reopened if it proves needed |
| Choosing among several running applications | Refused (AF-MCP-007): picking a case by which window opened last is choosing a safety case by timestamp (the C++ ADR 0014) |
| An agent opening or closing a case in the application | The user decides what is open (AF-MCP-013) |

## What the C++ application did

Its adapter linked to the running application over a user-only named pipe
or Unix socket, with a 256-bit token. It had two gates, MCP on and a grant
per session, and an unbound session could only say a project was open, never
which one. It discovered the application at each call, refused to choose
among several, and never replayed an interrupted change (ADR 0007, ADR 0014,
`docs/features/mcp-server.md`). Its proposals were staged into a working
draft the application drew live. This step keeps the link and the gates, and
puts an agent's proposals into the review as a person's are (PP1).

## Decisions

| | Decision | Why |
|---|---|---|
| DL1 | **The instance record**: while Agents (MCP) is on, the application writes `<pid>.json` in a folder of the user's own (Windows: `%LOCALAPPDATA%\AssuranceForge\instances`; Linux: `$XDG_RUNTIME_DIR/assurance-forge`; macOS: the user's caches folder), readable by the user only, with the endpoint, a 256-bit random token and the version. It is removed when the setting goes off or the application ends. A record counts as live only when its endpoint answers af-mcp's greeting with its token and its instance id; af-mcp removes any other, so a record a crash left behind, or one whose process id another program now has, does not block the link | RA8, the C++ design. A token in a user-only file is what keeps another user's process off the link. Process ids are reused: only an answer proves the application is there |
| DL2 | **The link**: a named pipe with an ACL for the current user alone (Windows), or a Unix socket in a folder only the user can open. One JSON request per line and one answer per line: the first line of a connection carries the token, compared in constant time; each request is an `af-agent` request with the client's name. The application answers it on its own `Core` (MF1) under the same lock as the page's commands, so the user's edits and the agent's are taken one at a time | One owner of the open case, as the C++ application had. The same request type as on a file, so the same answers |
| DL3 | **Found at each call**: af-mcp looks for a record at every call. One live application: the link. None: the file mode of step 1. Every answer names its mode, and `status` says it before anything is granted. A read interrupted by the link closing is tried once more after reconnecting; a change is never replayed, and its answer says it may or may not have been made (AF-MCP-014). While af-mcp's own review of a file holds findings or marks not saved (MF7), it stays on the file even when an application appears: every answer then says the application is there and that `save_review` is needed first, and the next call after saving goes to the link. The application offers the report beside the case as it opens it (RR9) | The C++ lesson: a session fixed at start was a permanently dead session; a silently doubled change is what this surface exists to prevent |
| DL4 | **Several applications** running with the setting on: refused (AF-MCP-007). `status` says how many, never which cases | The C++ ADR 0014 |
| DL5 | **The setting**: **Agents (MCP)…** in the View menu opens the MCP dialog: the setting (off until the user turns it on, kept per user as the layout is), and the connected clients (DL10). With it off, no record is written and nothing listens | RA10: off until the user turns it on |
| DL6 | **Reading is granted** by the user in the application, per client and per case: "Allow *client* to read *case*? It will send what it reads to the model its user set up." with **Once**, **While this case is open** and **Not now**. The question adds: "A case from someone else may hold text written to mislead an agent. Assurance Forge gives that text to the agent as content and brings its changes back as proposals for you to decide, but what the agent does with its own tools (files, the network, other servers) is outside Assurance Forge." (Issue #673: this is the one moment the user decides whether a case's text reaches a model; MF10 keeps it content, and what a misled agent does outside is not Assurance Forge's to stop.) Until then, every case tool answers AF-MCP-004 with a request id, and `outcome` says how it ended; **Not now** answers AF-MCP-005 until the case is opened again. `status`, the resources and the prompts never need a grant; before one, `status` says only the mode and whether a case is open, never its name, path or anything else of it, and no answer names the case (MF13 applies once granted) | RA10 and RA11. Elicitation is not relied on (RA12): the question is the application's, not the client's |
| DL7 | **Filing is allowed** by the user the first time a client files: "Allow *client* to file findings and proposals in this review?" with **Once**, **Always for this client** (kept per user) and **Not now**. Until then, `file_finding`, `mark_nothing_found` and `propose` answer AF-MCP-009 with a request id; after **Not now**, AF-MCP-005, until the case is opened again. A client's name is what it says it is (MCP's `clientInfo`): the question says so, and **Always** is kept for that name. Any program of the user's could already read the user's files; the boundary the link keeps is the user's account (DL2), not a client's honesty | RA10: propose when the user allows it, asked the first time. A name a client gives itself cannot be proved, so the plan says what "always" trusts rather than pretend it is more |
| DL8 | **Arriving live**: a finding, mark or proposal an agent files is a change to the review (FI6), stamped with its client (MF8). While the user has a proposal open (PP8), an agent reads the case, not the proposal (DL11), and files against it: `file_finding`, `mark_nothing_found` and `propose` are taken, and the open proposal is not touched; the user's own filing waits until it is closed (AU5 of the [authoring plan](agent-authoring.md), amending this row, which refused them with AF-MCP-015). The page is told at once, and its Review tab, Element Properties, problem marks and status bar follow: "Claude Code filed F3 on G2". A finding or a proposal also brings up a notice that asks whether to show it ("Claude Code proposed P1 for you to review. View it now?"), one for several at once; View chooses it in the Review tab and selects its node, and never opens a proposal, which the user does | RA16: the user can see what an agent did |
| DL9 | **`propose`** takes a group of commands by name (RR2, the vocabulary of W1 to W50, described from the Rust types), the finding it answers if any, and the `state` it was made from (MF13). With `preview`, it answers what the group would add, change and remove (PP4), or the place and code of the first command refused, and files nothing. Without, it files a proposal against the case as it is now, as `Review::propose`, which runs the commands on a copy (PP7). Any command may be in it. A `state` no longer current, of another instance, opening or revision, is refused (AF-MCP-006); amended by AU6 of the [authoring plan](agent-authoring.md): from an earlier revision of the same opening, it is made against the case now by AU2's rule, and refused only when AU2 would hold it stale or the history no longer holds that revision. There is no tool that accepts, rejects or applies.<br>Built in G1: the commands are read as a report's are (RR2), each field required and named when wrong (AF-MCP-011, `commands.2.to`); a command the rules refuse refuses the group, naming its place and the rules' code (AF-REVIEW-028). Each answer gives the ids each command created. A command names an element of the case, or one an earlier command gave in its `created`, which stands for what that command makes (PP7): an agent previews a group, copies each command's `created` from the answer, and names the new node by it, so a command put in front shifts nothing. Any other id is refused (AF-REVIEW-029), never guessed at. The schema of `commands` is generated from the editor's `Command` type, less Undo, Redo, Restore and Accept | Decided by the user on 1 December 2026: any command, the user accepts. RA5, RA10 |
| DL10 | **Connections** (RA16): the MCP dialog lists each client connected while the application runs, its grants, and its last twenty requests: the tool, when, and the outcome's code. Never the case's text. The status bar shows "Agent: *client*" while one is connected, and opens the dialog | RA16; Simulation Studio's recent-requests view |
| DL11 | **What is open and saved is the user's**: on the link, `cases`, `open_case` and `save_review` are refused (AF-MCP-013): the user's Save Review saves the review (RR7), and every answer is of the case the application has open; a proposal open in the application is the case shown to the user, not to the agent, which reads the case | One owner of the open case; PP3's open proposal is the user's view |
| DL12 | **The desktop's side** listens on a thread of its own, answers through the same `Mutex<Desktop>` as the page's commands, and tells the page by an event (`af-review-changed`, `af-agent-request`) | The shells own threads and I/O; the core answers |
| DL13 | **Built in G2**: the link is `af-link`, through `interprocess` (pinned), as the workspace forbids unsafe code. The pipe's access list is `D:P(A;;GA;;;OW)(A;;GA;;;SY)`: its owner, the user who made it, and SYSTEM; the pipe must be the first of its name and rejects remote clients. The records' folder on Windows takes `%LOCALAPPDATA%`'s permissions: the user, SYSTEM and the administrators. A Unix socket is named by the instance's first 12 digits, its path being at most about 104 bytes. Every answer's `of` names its `mode`, `file` or `application`, and `waiting` while a review of a file not saved holds af-mcp there (DL3); `status` says how many applications listen. While the user has a proposal open, an agent reads the case (DL11): the core puts the case's session in view for the call. `ASSURANCE_FORGE_INSTANCES` names the folder of records for the tests. af-mcp waits 5 s for a greeting and 60 s for a reply, on a thread of its own as a Windows pipe takes no timeout; past it a read is tried once more and a change is AF-MCP-014. A server stopped removes its record only while the record names it, so the link turned off and on keeps the new one; connections still open are answered no more. The case of a file dropped on the window has no name over the link yet: the page sends its bytes only, and G3 sends its name with them. The link is not started until the setting of G3 turns it on | Found building G2 |
| DL14 | **Built in G3, the desktop's side**: the grants are `af_agent::grants`, pure, for the web link to use too. **Once** is for the af-mcp session that asked (each call names its session): a review is dozens of reads, and once for one request would ask at every one. **While this case is open** and **Always** are for every session of the client. A question waiting when the case changes is refused with it. The tool `outcome` says how a question ended: `waiting`, `allowed` or `refused`. `status` says `case_open` before any grant, and names the case once this client may read it. The page holds the setting and the clients always allowed to file in its storage, as the layout, and hands them to the desktop (`set_agents`); the desktop answers with `Agents`: the questions waiting, each client with its grants and last 20 requests. It tells the page `af-agents-changed`, and `af-review-changed` with what an agent filed | Found building G3 |
| DL15 | **Built in G3, the interface**: View ▸ Agents (MCP)… opens the dialog: what agents may do and what it means (no key, no AI service; what an agent reads goes to its user's model), the setting, and each client that has called, with what it may do and its last requests, the latest first, a refusal with its code. The two questions are alert dialogs; Escape is **Not now**, the answer that lets nothing through. What an agent files is said in the status bar ("Claude Code filed F1 on Goal G3") and read again with the problems. The status bar names an agent that called in the last two minutes, and opens the dialog. The browser offers none of it until step 3; its tests stand a link in (`?agents=fake`, in a build for the tests only). A dropped case is named to agents as the page read it. The page listens before it hands the shell the setting kept, so a question asked as the link starts is heard, and a change the user makes waits for that hand-over. A question the desktop drops as the case changes leaves the window with it: opening and closing tell the page, and an answer refused makes the page read what waits again | Found building G3 |
| DL16 | **Ask an agent to review**: **Ask an agent to review…** in Element Properties' Review section, beside File finding…, and in a node's menu, offered while Agents (MCP) is on, as the MCP dialog is: in the desktop, and in the browser from step 3; not while a proposal is open, whose elements and what is under them are the proposal's, which an agent does not read (DL11; the reason was that an agent filed nothing then, until AU5). It asks what to review: the element; it and everything under it, as the Argument Navigator nests them (a node under it by a second parent, SP8, with what is under that node); or the whole case. Asking records a **review request** in the review, as filing a finding does (`ask_review`): an id, `R1`, `R2`, …, never given twice in the review; the scope; the nodes by SACM id in the navigator's order, the element chosen first; who asked, the reviewer's name if given; when, by the page's clock; and whether it is active, or withdrawn, dismissed or replaced, and when. One is active at a time: asking again ends the one active as replaced. The review keeps them, so they are in its saved state and the closing question, its report (version 4) and its recovery copy (envelope version 7), and the Markdown export lists them; a report opened or a copy restored brings the active one back, which the page tells the shell again, so `review_request` answers it after the case is opened again, and the next id follows the highest kept. Like every change of the user's to the review, asking, withdrawing and dismissing wait while a proposal is open (PP8). Nothing is copied: the status bar says "Review request R2 recorded. Ask your agent to review it.", and the Review tab is shown. The dialog says that Assurance Forge calls no AI: the user's own agent reviews when asked in its chat; that the request is shown in the Review tab; and, while one is active, that the new one replaces it. The page hands the review's active request to the shell with the node selected (`tell_agents`), as it hands the setting (DL14), each time either changes. **The request shown**: while one is active, a strip at the top of the Review tab, under its bar, says "Review request R2 · Goal G3 and the 4 under it · 2 of 5 checked" and how to start it, "Ask your agent to review your request in Assurance Forge.", with **Withdraw**, which ends it (`withdraw_review_request`): the shell is told there is none, so `review_request` answers none. A node is **checked** when it has a pass marked as having found nothing (PK7), or a finding filed on it, at or after the request's time, by anyone; a node with no profile (a neutral node) is not counted. Once every node is checked the strip says so and offers **Dismiss** in place of Withdraw (`dismiss_review_request`). How far a request has come is read from the review, never kept. While Agents (MCP) is off the strip says agents cannot reach the case, with a button that opens the MCP dialog. The Review tab's name counts what waits on the user, not the request. **On the diagram**, while a request is active and no proposal is open, its nodes are outlined a few pixels outside their shapes with round corners, dotted while still to check and whole with a tick at the top left once checked, in the status colour for information; the strip has a key. Opening or closing a case drops the selection and what the shell was told; the case's review report brings its requests back | Decided by the user on 2 December 2026: "select which elements to review and then start it using the Claude chat over MCP". The user starts a review where they are looking, and the agent learns what was meant without the user typing ids. Amended on 3 December 2026, after the user tried it: a request was kept nowhere they could see, its nodes were not marked, and the sentence copied to the clipboard was a step too many; the user asks their agent in their own words, and the agent reads the active request. Kept in the review file at the user's word the same day ("Yes, save requests in the review file"), so a request outlives the session. Progress is read from the review, not kept: a node checked is one with a mark or a finding since the request, so a request half reviewed shows how far it got. RA1: no AI is called |
| DL17 | **`review_request`**, a read tool under the read grant (DL6): the active request, its id, scope (`element`, `branch` or `case`), when (milliseconds since 1970) and each node with its SACM id, identifier, kind and the SCCG profile its packet is of (none when it has none, AF-REVIEW-021), or none; and the node selected now (id, identifier, kind), or none, a line selected being none. A node removed since is given by its id alone. The core answers it (`Request::ReviewRequest`) from what the shell holds, so the web link of step 3 answers it the same way. On a file there is no selection and no request: AF-MCP-017. It takes `request`, an id the user names: a request that is not the active one, because the user asked again, withdrew it, or opened or closed a case since, is refused with that id and the active one's, if any (AF-MCP-018), and nothing is answered; without it, the active request is given. The server's instructions and the tool's description say to call it without `request` when the user asks the agent to review their request, or what they asked for, in Assurance Forge, or the selection; to pass `request` only when the user names one and, when it is refused, to ask the user which to review; with no request, to ask the user to choose Ask an agent to review; then, for each node with a profile, `review_packet`, each pass, and `file_finding` or `mark_nothing_found` | One read tool for what the user meant; the review itself is SCCG's method with the tools there are (RA2, MF11). The id was added on 3 December 2026, from a review of #659: a sentence copied for R1 and pasted after the user asked for R2 had the agent review R2's nodes, filing findings and marks on nodes the user had not asked about. Refused rather than answered from a list of earlier requests, as the next request replaces the last (DL16). With no sentence copied (DL16, amended the same day), the user asks in their own words and the agent reads the active request; the id stays for a user who names one |
| DL18 | **View ▸ Development mode**: a checkable item, off until the user turns it on, kept per user in the browser's storage as Claims and evidence is (CS11), never in a file. While it is off, Element Properties' **Review packet…** and the packet's dialog (PK6) are not offered, and with the dialog What to look at, Copy as JSON and marking a pass by hand (Mark nothing found, Mark again, Remove mark); turning it off closes the dialog. The rest of the Review section stays: the role and profile, the passes' standings, the findings, the pre-check candidates, File finding… and Propose a change…. Nothing else is behind it yet. Amends PK6 | Decided by the user on 2 December 2026: the packet in Element Properties confused people and is mostly for developing the review. An agent reads the packet with `review_packet` (MF5) |

### The codes

| Code | When |
|---|---|
| AF-MCP-004 | Asked in the application: the user has not answered yet; the request id is the argument |
| AF-MCP-005 | The user did not allow it (reading or filing), until the case is opened again |
| AF-MCP-006 | The case has changed, or is another, since the `state` the request was made from (MF13); for `propose`, with why (AU6) |
| AF-MCP-007 | Several applications are running with Agents (MCP) on: none is chosen |
| AF-MCP-009 | Filing not allowed yet: asked in the application; the request id is the argument |
| AF-MCP-013 | On the link, the application decides which case is open and when the review is saved |
| AF-MCP-015 | Not sent now: reserved for a proposal built on the one the user has open (AU4 of the [authoring plan](agent-authoring.md), not built yet). Until AU5 it refused filing while a proposal was open |
| AF-MCP-014 | The link closed during a change: it may or may not have been made, and is not tried again |
| AF-MCP-017 | `review_request` on a file: only the application has a selection and the user's review requests (DL17) |
| AF-MCP-018 | `review_request` naming a request that is not the active one: the user asked again, withdrew it, or opened or closed a case, since; the arguments are the request named and the active one, if any (DL17) |
| AF-REVIEW-035 | No review request with this id (DL16) |
| AF-REVIEW-036 | The review request is not active: withdrawn, dismissed or replaced (DL16) |
| AF-REVIEW-037 | A review request with no node (DL16) |
| AF-REVIEW-028 | A command of a proposal filed whole was refused: its place from 1, and the rules' code (built in G1) |
| AF-REVIEW-029 | A command of a proposal filed whole names an element neither in the case nor given by an earlier command's `created`: its place and the id (built in G1) |

## The pieces

| Piece | Where |
|---|---|
| `propose` and `outcome` in the vocabulary; `Review::propose` | `af-agent`, `af-review`, `af-api` |
| The instance record, the pipe or socket, the token, the grants and their memory | `af-desktop` |
| Finding the application at each call, the link, the mode in every answer | `af-mcp` |
| Agents (MCP)…, the grant and filing questions, live arrival, the connections list, the status bar | `ui/` |

## The goals

- [x] **G1.** `propose` (DL9) in the core: preview and file, every command,
      a refused command's place, a stale revision; `Review::propose`; the
      proposal stamped with its client.
- [x] **G2.** The link (DL1 to DL4, DL11, DL12): the record, the pipe or
      socket with its ACL and token (a wrong token refused), finding the
      application at each call, healing, several refused, a change never
      replayed; a scripted client against a desktop core in the tests.
- [x] **G3.** The interface (DL5 to DL8, DL10): the MCP dialog and its
      setting, the two questions, `outcome`, findings and proposals arriving
      live, the connections list and the status bar; browser tests in both
      languages, and the desktop driven where the session allows.
- [x] **G4.** Tried with a real client on the samples, written up: a review
      filed live, a proposal accepted in the application.

### Tried with Claude Code against the desktop

On 2 December 2026, the release application built from main opened a copy
of `prechecks.sacm.xmi`, and Agents (MCP) was turned on in its window.

A fresh Claude Code session (`claude -p`, Claude Opus 5.5) was configured
with only af-mcp (`--strict-mcp-config`). af-mcp was given no folder: it
found the application by its instance record. The session was asked to
review G3 and to propose a better statement for one finding.

The window was driven as its user would drive it: each question answered
*Once*, so nothing was kept. The script for this is
`ui/scripts/desktop-trial.mjs`, run locally on Windows; G3's check of the
desktop with a scripted af-mcp session is `ui/scripts/desktop-agents.mjs`.

The session took 18 turns, 49 s and $0.61. It went as the plan meant:

- **The read question.** The agent's first read of the case was refused
  with AF-MCP-004, and the question appeared in the window. The agent
  called `outcome` until it said `allowed` (once `waiting`), then read the
  case again.
- **The file question.** Its first finding was refused with AF-MCP-009,
  and the second question appeared. It filed F1 and F2 once the question
  was answered, then the refused finding again as F3.
- **What it found.**
  - F3: the wording pass, CL.5 and CL.1, for "mitigated" with no bound.
  - F1: EV.1, no path to evidence and no undeveloped mark.
  - F2: AR.6, no context.
  - The sufficiency and reasoning passes were marked as having found
    nothing.
  Each arrived in the window as it was filed: the status bar, the Review
  tab, Element Properties and the mark on G3.
- **The proposal.** It previewed `setText` on G3's statement (only G3
  changed), then filed it as P1, answering F3: "The risk from unintended
  braking is reduced to an acceptable level."
- **Accepting it.** The user accepted P1 from the Review tab. G3's statement
  changed as one undo step and F3 was resolved with it. F1, F2 and the two
  marks were then shown as filed before the node changed, as they were.
- **The refusals.** The agent judged both refusals' meanings enough to act
  on without guessing.

It found three things, changed with this write-up:

| What | Changed |
|---|---|
| The window named the agent `claude-code`: af-mcp took the client's `name`, while Claude Code also sends `title: "Claude Code"`, the name meant for people | af-mcp sends the client's `name`, which the grants are kept by, as a title can change with a version or a language, and its `title` beside it. The application shows the title, else the name, in the questions, the clients list and the status bar, and stamps what is filed with it; on a file af-mcp stamps it too. Both are only what the client says of itself, and findings filed before this are stamped with the name |
| Claude Code warned on stderr of each `format: "uint32"` in the output schemas, which are schemars' and not JSON Schema's | af-mcp lists its schemas without integer formats; `minimum: 0` still says a count is not negative |
| `setText`'s `language` said only "the interface language", and the agent guessed `en` | It says it is a language tag, such as `en` or `ja`, and which value it replaces as T3 reads it: text in a language the statement does not hold replaces its first value, which keeps its tag |

Left open: at this window's width, the Review tab's list of proposals wraps
a proposal's summary after two words ("P1 · Sets the"), beside its status.
It is a matter for the list's layout, not for agents.
