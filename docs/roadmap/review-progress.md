# A review in progress: seeing it, and cancelling it

Status: **decided by the user on 7 December 2026**, with the
recommendations below accepted as proposed. Step 1 was built the same
day; step 2 on 9 December 2026, with the choices it left open marked
PROPOSED below.
Tracking issue: #826.

The product owner's request: "Make it more obvious to the user that a review
is ongoing", with "a way for the user to easily cancel an ongoing review".
The design comes from DATUM's interaction designer, working to DATUM's design
contract. It was read from the code; usability has not been studied.

## Seeing the first call and long reads (#1858)

In a scripted Chromium run with 57 nodes (the prechecks case with 45
extra goals), the status bar initially said “waiting for your agent”.
Relative to that observation, the agent called `review_request` at 14 ms,
`argument_tree` at 968 ms and `review_packet` for G3 at 1,789 ms.
After each call the bar said “0 of 57 checked”. This reproduces the
ambiguous display. The original session's call times are unknown.

In the repeat run, `review_request` at 55 ms showed “started” before
`argument_tree` at 1,219 ms. The packet at 2,289 ms showed “Checking G3”.
A reported read at 3,439 ms showed “Agent reports reading file for Sn1”.
All four observations showed zero checked. These are scripted call times,
including pauses to sample the bar, and do not measure app latency.

For a review or challenge in the application, the agent takes the request
before planning or reading. The bar says “started” at pickup, then names
the node while work is under way. Its tooltip gives the last call time.
After two minutes with no call and nothing filed, by an agent or a person,
the bar gives the minutes since the last activity in a neutral tone.
The last action can remain visible during a long read.

- A desktop `cited_file` call for a requested node counts from any session.
  “Reading file for Sn4” means the desktop handed off the location.
  It cannot confirm what the agent read. Permission prompts and refusals
  do not show a file read.
- The browser cannot hand off local files. When an agent is independently
  permitted to read a cited file with its own tools, it can say so in
  either shell with `review_request` and the active `request` id and
  `reading` node id. The bar attributes that report to the agent.
  This gives no file access and passes no path or free text to the bar.
  A later call for the request replaces that activity.
- Neither kind of read completes a check. Only filings determine coverage
  and completion. The activity lives with the active request.

## The problem

1. **A review shows only in the Review tab, in a dock that is closed by
   default.** With the dock closed, an active request shows only as outlines
   on the canvas. For two minutes after any agent call, the status bar also
   shows "Agent: X" (`connectedAgent`, `ui/src/agents/agents.ts`).
2. **Waiting and working look the same.** Both read "0 of 5 checked". Nothing
   says when the agent has picked the request up, and the user is usually in
   the agent's chat window at that moment.
3. **"Checked" comes too early.** `requestProgress`
   (`ui/src/review/reviewRequest.ts`) counts a node as checked at its first finding
   or mark. A claim has four passes that run over 2–3 minutes, so it is ticked
   after the first, and Dismiss is offered while three passes still run.
4. **A quiet or disconnected agent is not reported.** "Agent: X" just
   disappears.
5. **Withdraw stops nothing.** It marks the request withdrawn, but
   `file_finding`, `mark_nothing_found`, `propose` and `review_packet` are not
   bound to a request (`crates/af-api/src/agent.rs`). An agent that already
   has its node list keeps filing, and each filing still asks "View it now?".
6. **The end is not announced.** The strip's button changes from Withdraw to
   Dismiss, and that is all.

## The task model

| State | Derived from | What the person can do |
|---|---|---|
| Idle | no active request | ask |
| Requested, waiting | active; no call for it since it was asked | go to the agent; or cancel, losing nothing |
| In progress | a call for it since it was asked, the last less than 2 min ago | wait, read filings as they arrive, or cancel |
| Agent quiet | in progress; last call more than 2 min ago | look at the agent's chat; wait or cancel |
| Disconnected | Agents (MCP) off, the link not listening, or web pairing lost: known, not guessed | turn it on or pair again; or cancel |
| Cancelled | the person cancelled the request | nothing; asking again makes a new request |
| Done | every reviewable node has filed for every pass of its profile | read the findings; Dismiss |

Each state is derived from the review and the agent's calls, and never set by
hand.

Things that look alike and are not:

- **The request and the agent's run.** The request is what the person asked;
  the run is what the agent does. Cancel acts on the request, and the
  agent's process belongs to the user.
- **A node with one filing and a node whose checks are all in.**
- **An agent connected and an agent working on this request.**
- **Cancel, Dismiss, and the review ending.**

"3 of 5" counts filings; it is not a promise about the agent. "Quiet for
4 min" reports when the link last heard from it. Neither is a share of time
or cost.

## Questions decided

The interaction designer asked eight questions. The user accepted the recommended answer to each:

1. Does cancelling end the review? Yes (RP7).
2. Is a replaced request's agent refused too? Yes (RP8).
3. Is "finished" inferred, or said by the agent? Inferred (RP10).
4. Does the window or taskbar title show progress? Not now (RP14).
5. Is the stored word "withdrawn" or "cancelled"? It stays "withdrawn" (RP12).
6. Are per-filing notices held during a run? Yes (RP11).
7. Is there a cancel in the status bar too? No; it is in the Review tab only (RP4).
8. Does the Ask dialog give the time and cost? Yes, behind a (?) (RP13).

## Decisions

| | Decision |
|---|---|
| RP1 | **The state is said once in the window frame, in the status bar**, whatever panel is open. The Review tab keeps the detail and the controls. The status-bar item is a button that opens the Review tab at the request. |
| RP2 | **A node is "checked" only when every pass of its profile has filed.** A node with some passes filed is "being checked", and so is one an agent is on before it has filed anything (#2040): from when it is given the node's packet, until the node is checked, the agent's session is heard to end, Agents (MCP) is turned off, or the request ends. Two quiet minutes do not end it, as an agent that reads several nodes may file nothing for longer; fifteen do, as the desktop hears the end only of a session that asked its user something (#1761). A profile with no passes (every profile but `claim_review` today) counts as checked at its first finding or mark. This fixes the early tick and the early Dismiss. What counts is filed since the node was last asked for in a request, or since the review began if it never was (#850); a request the person cancelled does not count as asking, picked up or not: a cancel means stop, not start over. |
| RP3 | **Waiting, quiet and disconnected are said in words**, with a warning tone only for disconnection. There is no animation: the count changing is the motion. |
| RP4 | **Cancel review** replaces Withdraw in the request strip. It shows in every state from waiting to disconnected; at done, Dismiss replaces it. It stays available while a proposal is open: an agent still files then (AU5), so the person must be able to stop it. It is not in the status bar (question 7). |
| RP5 | **A confirmation appears only once something has been picked up.** It uses DATUM's ConsequencePopover in confirm mode, with focus on **Keep reviewing**. While the request is still waiting, Cancel review acts at once and the status line says so. |
| RP6 | **Cancel is a real stop on the app's side.** After a cancel, the core refuses `review_packet`, `file_finding`, `mark_nothing_found` and `propose` on the cancelled request's nodes, from every af-mcp session, with a new AF-MCP code. The code's meaning tells the agent the user cancelled, to stop, and to say what it had filed. The refusal holds until the person starts a new request. Calling `review_request` does not lift it, so an agent told to review the selection cannot carry on with the same nodes. It covers sessions that never called `review_request`, such as a pass reviewer in a process of its own. Plain reads (`element`, `argument_tree`) are not refused. The server instructions and the pass reviewer each get one line: on that code, stop. |
| RP7 | **Cancelling ends the review** (question 1). Nothing more is filed in it, so its findings count as earlier findings from then on. This amends MF17: a review ends when it is saved, when a new request starts, or when its request is cancelled. |
| RP8 | **A replaced request's agent is refused too** (question 2). When the person asks again while R2 runs, a session that answered R2 with `review_request` is refused, with the same code naming the new request, until it calls `review_request` and takes the new one. A session that never called `review_request` cannot be told apart from one working on the new request, so it is not refused. |
| RP9 | **What was filed before a cancel is kept**: findings, marks and proposals, exactly as filed. Each finding stands on its own node; the person may already have read, resolved or edited some; they were paid for; and discarding them would be a second, destructive change that "cancel" does not announce. A node with only some passes filed does not count as checked (RP2), so nothing claims the review was complete. |
| RP10 | **"Finished" is inferred from the filings** (question 3): every reviewable node is checked (RP2), so each has at least one finding or mark. No completion call is needed. An optional report of file reading on `review_request` affects only the activity display (#1858). |
| RP11 | **One Notice replaces the per-filing ones.** During a run, the per-filing "View it now?" notices are held (question 6). They are let go as one Notice, with View, when the run finishes ("Review R2 finished…"), goes quiet, or is cancelled, so findings that arrived are never left unannounced. |
| RP12 | **The stored word stays "withdrawn"** in review reports and the Markdown export, so the file format stays stable. The interface says "cancelled" (question 5). |
| RP13 | **The Ask dialog gets a (?)** saying a review takes about 2–3 minutes a claim on the user's own subscription (question 8). |
| RP14 | **Not now: the window or taskbar title** ("3/5"). Revisit after using step 1 (question 4). |

Rejected, with reasons:

- **A banner across the canvas, as proposals have.** That banner means "what
  you see is not the case". A review changes nothing, blocks no editing, and
  should not take canvas height for minutes.
- **A modal progress dialog.** The person can keep working.
- **A spinner or pulsing nodes.** The app knows when the agent last called,
  not that it is alive.
- **A time or cost estimate as progress.** The app sees neither the agent's
  tokens nor its plan.
- **Discarding filings on cancel.** See RP9.
- **"Stop agent" as the label.** The app cannot stop the agent.
- **A label that switches between "Withdraw" and "Cancel review".** It would
  change under the pointer at the moment the agent picks up.

## The words

| English | Japanese (to be checked by a native speaker) |
|---|---|
| Review {id}: waiting for your agent | レビュー {id}：エージェント待ち |
| Review {id} / {checked} of {total} checked | レビュー {id} / {total} 件中 {checked} 件を確認済み |
| started | 開始 |
| Reading file for {node} | {node} のファイルを確認中 |
| Agent reports reading file for {node} | エージェントの報告：{node} のファイルを確認中 |
| last activity {minutes} min ago | 最後の動きは {minutes} 分前 |
| Review {id}: agents are off | レビュー {id}：エージェントがオフです |
| Review {id}: agents can't connect | レビュー {id}：エージェントが接続できません |
| Review {id}: pairing lost | レビュー {id}：ペアリングが切れました |
| Review {id} finished: {checked} of {total} checked | レビュー {id} 完了：{total} 件中 {checked} 件を確認済み |
| Checking {node} | {node} を確認中 |
| Being checked | 確認中 |
| Cancel review | レビューを中止 |
| Keep reviewing | レビューを続ける |
| Cancel review {id}? Nothing more is filed. {count} findings stay. Stop your agent in its own chat. | レビュー {id} を中止しますか？以後は何も記録されません。指摘 {count} 件は残ります。エージェントはチャット側で止めてください。 |
| Cancel review {id}? Nothing has been filed. Stop your agent in its own chat. | レビュー {id} を中止しますか？まだ何も記録されていません。エージェントはチャット側で止めてください。 |
| Review {id} cancelled. {count} findings kept. | レビュー {id} を中止しました。指摘 {count} 件は残ります。 |

Counts go through `messageForm`, with the singular forms the plural rule
asks for. The second button is never "Cancel", because two buttons with that
word are a known trap.

## Sketches

The status bar, in its right-hand group:

```
waiting       | Review R2: waiting for your agent                 | Agent: … | Zoom 82% |
in progress   | Review R2  [######....]  3 of 5 checked           | Agent: Claude Code | Zoom 82% |
quiet         | Review R2: 3 of 5 checked, last activity 4 min ago | Zoom 82% |
disconnected  | ! Review R2: agents are off (or: agents can't connect, pairing lost) | Zoom 82% |
done          | Review R2 finished: 5 of 5 checked                | Zoom 82% |
```

The Review tab's request strip:

```
 Review request R2 · Goal G3 and the 4 under it · 3 of 5 checked · Checking G5   [Cancel review]
                                        On the diagram: [ ] To check  [~] Being checked  [v] Checked
```

The canvas, at the corner of a requested node (step 2):

```
 +- - - - - -+      +- - - - - -(~)     +- - - - - -(v)
 |    G4     |      |    G5     |       |    G3     |
 +- - - - - -+      +- - - - - -+       +- - - - - -+
   to check          being checked         checked
```

## What it needs

- **DATUM.** These exist: `Status`, `StatusBar`, `ProgressBar` (inline, with
  `valueLabel`), `Notice`, `Button` with its unavailable reason, and
  `ConsequencePopover` in confirm mode with `risky`. `ui/src/design/Consequence.tsx`
  exposes only the informing mode, so it needs the confirm mode passed
  through.
- **A gap in DATUM:** a status-bar item that is a button. It shows a standing
  state in the frame and opens that state's panel. It is a native button
  inside `Status`, with the default, hover, focus-visible and pressed states,
  in the neutral, warning, error and success tones, and optionally holding an
  inline progress bar. The app makes its own in three places today. This is
  raised with DATUM.
- **From the core:**
  - which request each af-mcp session answered (RP6);
  - the passes of each requested node's profile, to the page (RP2);
  - for step 2, the review's activity: request id, client, when it was picked
    up, the last call's time, and the node of the last `review_packet` or
    filing. This is ids only, never the case's text (DL10).

## The goals

- [x] **Step 1: seeing it, and cancelling it.** Built on 7 December 2026:
  the status-bar item in each state, opening the Review tab; Cancel review,
  asking first once picked up and taken while a proposal is open; AF-MCP-024
  from af-api on a cancelled request's nodes and to a replaced request's
  session, with its meaning and a line in the server instructions, the pass
  reviewer and the review skill; the review ended at a cancel; RP2's count
  from `requestNodes` in `review`; the notices held while a run waits or is
  worked on, and one Notice when it finishes; the Ask dialog's (?). Besides
  the four tools named in RP6, `cite_finding` is refused too, as it files,
  and so are `amend_finding` and `withdraw_finding` (#997) and
  `no_longer_applies` (#832).
  - RP1 to RP13, built in desktop and web.
  - "Checked" means one thing in the strip, the status bar, the diagram
    and the Review tab's Checked filter (#850), in one function
    (`nodeChecks`, `ui/src/review/reviewRequest.ts`): **a node is checked when
    every pass of its current profile has filed since the node was last
    asked for in a request the user did not cancel, or since the review
    began if it never was.** A cancelled request, picked up or not, leaves
    earlier checks as they were (RP2).
    A finding (or a citation of one, MF18, or an agent's word that it no
    longer applies, #832) or a mark counts only if it was
    made under the node's current profile and in one of its passes: one
    gone stale by a change of role or of pass does not; one stale only by
    a change of statement or identifier does. A profile without passes
    counts only a filing in none. A profile's passes come from
    `requestNodes`, else the SCCG catalogue; while neither has them, the
    node is not called being checked; while the catalogue is still being
    read, the tab's count is shown as unknown ("Checked –/12"), and once it
    is read or unavailable, such a node is left out of the count. The tab
    lists every node it counts, and those being checked, findings-only
    included, and "changed since" counts those of them whose counted
    filings were made before the node last changed. A finding that counts
    by being cited again shows when and by whom it was cited.
  - Waiting and quiet are inferred from the calls the page already hears.
  - Tests:
    - RP2's count;
    - each state;
    - the refusal after a cancel and after a replacement, over af-mcp on a pipe;
    - the review ending at a cancel (RP7, with MF17's tests);
    - the kept filings.
  - Checked in the running application, and by DATUM's design reviewer and
    accessibility auditor.
- [x] **Step 2: where the agent is.** Built on 9 December 2026.
  - The review's activity from the core, and the three node marks on the
    canvas (`ui/src/canvas/draw.ts`, the `requested` colour, told apart by
    shape).
    - `AgentSide` measures it from the calls it answers, the same code in
      the desktop's link and the web page's worker, and gives it with the
      agents (`Agents.activity`, `ReviewActivity`): the request, the client,
      when it was picked up, the last call's time, the node of the last
      `review_packet` or filing, and every node agents are on (#2040). Ids
      and times only (DL10).
    - The marks: a ring to check, a ring half filled being checked, a disc
      with a tick checked, at the top left corner of the request's dotted
      outline. They are status over the diagram, as the problem marks are,
      not GSN notation: the node's shape, border and decorators are as they
      were, and the marks show only while a request is open. Whether that
      holds is for the user to say (the pull request asks).
  - "Checking G5" in the strip, and quiet measured from real activity.
  - The three marks checked at 25% zoom beside problem marks: by the
    browser tests, which read each mark's halves from the canvas at 100% and
    at 25%, and by eye in their screenshots.
  - Tests:
    - the activity, its calls and its resets (`af-api`, `review_activity`);
    - the activity given to the page by the desktop's link and over the web
      link;
    - the marks and their sizes (`draw.test.ts`), and "Checking" and the
      state (`reviewRequest.test.ts`);
    - the strip, the marks and quiet in the browser, in English and Japanese
      (`review-checking.spec.ts`).

## Step 2: PROPOSED

Choices step 2 made where the plan left them open, each the option closest
to it. Each stands until the user decides otherwise.

- **PROPOSED: the marks at the top left corner.** The sketch puts them at
  the top right, where the problem mark already is (PL4). At the top left of
  the request's outline, 6 px outside the shape, they cover nothing GSN
  draws, and the two are seen side by side at every zoom.
- **PROPOSED: one dotted outline for all three.** As the sketch draws it.
  Step 1 drew a checked node's outline whole; the corner mark now says the
  check, so the outline only says "in the request".
- **PROPOSED: the shapes.** A ring, a ring half filled from the left, a disc
  with a tick: the legend's "[ ] [~] [v]" as shapes that hold at 8 px. 14 px
  across from 50% up, shrinking to 8 px by about 29%, as a problem mark
  shrinks to 8 px.
- **PROPOSED: "Checking G5" while worked on or quiet, until that node is
  checked.** Not while waiting, done, or disconnected; by the node's
  identifier, as the sketch has it. Once the node is checked the agent has
  moved on or is about to, so the strip says nothing rather than a node
  already done.
- **PROPOSED: what counts as a call for the request.** One made since the
  request was asked: `review_request` itself, any call from a session that
  took the request with it, or reading a packet of one of its nodes or
  filing on one from any session (a pass reviewer in a process of its own
  never calls `review_request`). Not `status` or `outcome`, which a client
  polls. Not a refused call, but one refused because the user has not
  answered a question to read or file yet: the agent is on it, and it is
  the user's turn. Refused as stopped (AF-MCP-024) or Not now, it is not.
  The node said is only ever one of the request's.
- **PROPOSED: filings are activity too.** Waiting, in progress and quiet are
  read from the core's activity and from what was filed on the request's
  nodes since it was asked. The activity is the application's, held while
  it runs and not saved; a request brought back from a report, or a page
  reloaded, still knows from its filings that it was picked up.
- **PROPOSED: "Agent: X" in the status bar is unchanged.** It names the
  client that called last, for any call (DL10): it says who is connected,
  not who works on the request.

## Unvalidated

- That people miss an ongoing review today. This rests on the owner's report
  and on reading the code.
- The two-minute quiet threshold (`CONNECTED_FOR`). In the live-review runs,
  passes take about 30–45 s, but a slow pass could cross it.
- That an agent stops on the refusal code.
- That pass reviewers share one af-mcp session in every client. RP6 does not depend on it; RP8 does.
- That "all passes filed" means finished. A pass can file a second finding
  after its first, so done may be said a few seconds early. Late filings are
  still taken.
