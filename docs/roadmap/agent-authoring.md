# Milestone 5, step 6: a case built by an agent

**Authority: plan.** This page says what keeps the user's own agent from
building a whole safety case from a folder of architecture and evidence
files, and how that is fixed. It is short-lived: when the last goal is
done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

Tracked in issue #657. It is a step of milestone 5 in the
[plan for review and agents](review-and-agents.md), and builds on
[step 2, the desktop link](../architecture/agents-on-the-desktop.md) (DL9's `propose`)
and on the proposals of milestone 4
([PP1 to PP11](../architecture/review-proposals.md)).
Some of its decisions amend decisions recorded there; each says which.

## The question

Asked by the product owner on 2 December 2026: can an agent fully author a
safety case through proposals as they are? Does that cover assurance claim
points? Given all the architecture and evidence files, could an agent work
through the evidence one item at a time and build up the case? If not, what
is the main blocker?

### The answer, from the code on main (0e6d47a)

**What an agent can say is enough.** `propose` takes any of the editor's
commands, less Undo, Redo, Restore and Accept
(`crates/af-agent/src/lib.rs:241`, the schema generated from
`af_session::Command`, `crates/af-session/src/command.rs`), with no limit on
how many:

- add each of the six core kinds, a top Goal among them
  (`crates/af-gsn/src/lib.rs:36`);
- set a node's identifier, name or statement;
- remove, move, give a second parent (`connect`), move a challenge to a
  line, remove a line;
- mark a Goal undeveloped, repair a join, fold a Strategy, renumber;
- challenge a node or a line with a counter goal or counter evidence;
- terms, categories and a term as context;
- a Solution's location (`setEvidenceLocation`, W45);
- the version or the date of what a Solution cites (`setEvidenceArtifact`, W53);
- a `Resource` nothing cites removed (`removeResource`, W52), and an
  `Artifact` (`removeArtifact`, W103).

**Assurance claim points are covered**: `addAcp` of either kind, a
description or a confidence argument in a new argument package
(`crates/af-gsn/src/commands/acp.rs:33`), `linkAcp` to the top goal of
another package, and `removeAcp`. What is added under a confidence
argument's goal goes into its package (W9).

**Citing an evidence file needs nothing more.** The agent reads the files
with its own tools; Assurance Forge does not open them. A Solution
(`add`, W4) with a statement saying what the file shows, and the file's
path or URL as its location (W45), is what a person writes. A cited
`Artifact`'s version and date (§12.7, read by V18 and V19) are given by
`setEvidenceArtifact` (W53, issue #671), which makes the `Artifact` when
the Solution cites none.

**The main blocker is that proposals are taken one at a time by the
user**, and the agent cannot see when they are:

1. A proposal is current only while the case is the very document it was
   made against (PP2; `Review::proposal_state`,
   `crates/af-review/src/proposal.rs:148`). Any change of the case, an
   accept or the user's own edit, makes every other open proposal stale. A
   stale one cannot be opened or accepted
   (`proposal.rs:337`, `proposal.rs:418`) until the user chooses Make again
   on it (PP7, `proposal.rs:499`). The agent cannot make one again.
2. A proposal cannot build on another not yet accepted: a command may name
   only an element of the case or one an earlier command of the same
   proposal created (`Review::made`, `proposal.rs:211`; AF-REVIEW-029).
   PP's own list leaves "one built on another" out on purpose
   ([`ARCHITECTURE.md`](../architecture/review-proposals.md)).
   The evidence for a goal the agent proposed waits until that goal is
   accepted.
3. While the user has any proposal open, to look at it, nothing is filed:
   `file_finding`, `mark_nothing_found` and `propose` are refused with
   AF-MCP-015 (PP8, DL8; `crates/af-api/src/agent.rs:171` to `:181`,
   `:189`). Looking at the agent's last proposal stops its next one.
   Answered by AU5.
4. A `propose` carries the `state` it was made from, and any change of the
   case since refuses it (AF-MCP-006, MF13; `agent.rs:210`). Each accept
   sends the agent back to read before it files again. Answered by AU6.
5. The agent learns of a decision only by calling `review` again; nothing
   waits for one. `review` gives a proposal's status and whether it is
   stale (`crates/af-agent/src/lib.rs:481`), not a rejection's note and not
   why it went stale. af-mcp declares tools, resources and prompts only,
   with no subscriptions (`crates/af-mcp/src/lib.rs:664` to `:669`).

So an evidence-by-evidence loop stalls after every item until the user
accepts and the agent reads again, or the agent files one proposal holding
the whole case, which no one can review well.

**Two more gaps**, not the main one:

- **No empty case to start from.** The agent cannot open or create a case
  on the link (AF-MCP-013, DL11), and a top Goal is added only into an
  argument package the case already has (W9, AF-EDIT-005). **File ▸ New
  case** is being added in a change of its own; this step waits on it and
  does not design it.
- **No modules.** The Modular Extension (modules, away goals, contracts) is
  left out on purpose
  ([`ARCHITECTURE.md`, "A second parent"](../architecture/second-parent.md));
  every edit across argument packages is refused (W22, W48, AF-EDIT-020).
  A case is one argument package, with an ACP's confidence arguments
  beside it. A large case split into modules cannot be built yet (AU11).

Proposals need the application: on a file, af-mcp refuses `propose`
(AF-MCP-008; `crates/af-mcp/src/lib.rs:270`). Until the web link (step 3),
an agent builds a case in the desktop application only. Everything this
page changes is in the core and af-mcp, so the web link gets it too.

## The outcome

The user opens a new case, turns on Agents (MCP), and asks their agent to
build the case from a folder of architecture and evidence files. The agent
files a proposal for each piece of the argument: the top goal and its
context, a strategy and its goals, then a Solution per evidence item, each
with why it is proposed. It files the next while the user is still looking
at the last. The user accepts or rejects each in the Review tab, in any
order; the others stay current unless the change accepted touched what they
touch, and then they say why. The agent learns each decision as it is made,
without asking again and again, and answers a rejection by reading its
note.

Nothing is applied without the user, as before (RA5, RA10).

### Done when

1. Accepting a proposal, or any other change of the case, leaves every
   other open proposal current when its commands run unchanged on the case
   now and touch nothing the change touched; any other is stale, with the
   reason.
2. A proposal may be filed after another open one, naming the elements
   that one creates, and is accepted after it.
3. An agent files while the user has a proposal open, and files from a
   `state` a few revisions old when nothing it names has changed since.
4. A proposal carries why it is proposed; the agent reads each decision
   with its note.
5. An agent waits for the next decision with one call, not a poll.
6. A real client builds a small case from a folder of evidence on a new
   case, the user accepting proposal by proposal, written up as step 2's
   trial was.

### Out of scope

| Left out | Why |
|---|---|
| File ▸ New case | Its own change, under way; this step waits on it |
| The Modular Extension | A step of its own, with its own plan (AU11) |
| An agent accepting, applying or making again | RA10: the user accepts every change |
| An agent opening, creating or saving a case | DL11: what is open and saved is the user's |
| Accepting several proposals at once | One accept is one undo step the user chose (PP5). Reopened if the trial shows the user clicking through dozens |
| Reading evidence files in the application | The agent reads them with its own tools; the application records where they are (W45) |
| The web link | Step 3, which gets this step's core with it |

## What the C++ application did

Its agents wrote into one working draft per argument (AF-AI-014 of the
[capability matrix](../reference/cpp-capability-matrix.md)), from which a
group could be accepted alone (AF-AI-015): "Remaining groups are rebased
onto the prospective baseline and validated before anything is written",
and rejecting a group others were built on named them and offered to
reject them too. Each group carried its author's rationale, shown on its
row (AF-AI-018). The draft became a SACM document accepted whole (its
ADR 0016), and selective accept was lost. The rebuild keeps proposals as
separate groups of commands (PP1) and takes from the C++ design the rebase,
the dependent groups and the rationale, not the shared draft.

## Decisions

| | Decision | Why |
|---|---|---|
| AU1 | **An agent builds a case as many proposals**, each a piece of the argument a person can judge: a branch, a strategy and its goals, a Solution for one evidence item. The method an agent is given says so (AU12), and nothing in the core limits a proposal's size | One proposal per item is reviewable; one for the whole case is not. Proposals stay the only way an agent changes a case (RA5, DL9) |
| AU2 | **Rebase**: after every change of the case outside a proposal (an accept, an edit, Undo, Redo, Restore), each open proposal is made again on the case as PP7 makes it, in the order AU4 gives. It stays current when every command runs unchanged and there is no **conflict**. A conflict is judged by what each side touches, not only by the ids a command names: what the change of the case created, changed or deleted (its `ChangeRecord`, `crates/af-session/src/record.rs`), against what the proposal's commands name and what their run on the case now changes and deletes, the nodes and lines under a removed one among them (W18; `crates/af-gsn/src/commands/remove.rs:55` to `:71`); each side mapped to its nodes and lines as PP4 maps them. They conflict when the two meet, and also when a command now changes or deletes something it did not in its last run, as a removal that would now take a node the user added under it. Otherwise it is stale, with the reason: the command's place and its code, or the element and the change that touched it. Make again (PP7) stays for the user, for a proposal held stale by a conflict. Amends PP2 and PP7. Decided by the user on 3 December 2026: "yes, let's try that approach and see if it works"; the trial (AU12) is what shows whether it does. **Built** (G1): a change of the case is what libSACM's comparison finds between the case the proposal was made against and the case now, so an accept, an edit, Undo, Redo and Restore are judged alike, and several changes since together. A relationship is mapped to the lines it gained or lost, not to all it draws: an inference is one SACM element for every Goal under a Strategy, and a Goal added there changes it, so by element two proposals each adding a Goal under one Strategy would always conflict. A command that sets a line's description touches the relationship itself as well, whatever lines the proposal adds to it, so a description the user edited since is never written over (#1751). A command's reach is compared with its last run before the two sides are; a removal that would now take a node the user added is said so (AF-REVIEW-031) rather than as a conflict | Proposals made against different cases are what stops the loop. Running commands unchanged keeps PP7's rule: nothing is adapted to make it apply. A command that runs on a node the user has just changed may still mean something else, and a removal reaches nodes it does not name, so either is a conflict, shown, not taken |
| AU3 | **A rebased proposal's new elements may get other ids and identifiers**: W10 numbers from the case as it is, so a Goal that was G7 is G8 once another G7 is accepted. The proposal's commands are kept with the ids they now name, as Make again keeps them (PP7), and the old-to-new pairs are kept for the proposals after it (AU4). Renumbered again, each pair follows the element that had its id before, as all of them are renumbered at once (#1752). Its changes in words are made again (PP10), and `review` gives each proposal's `created` as it is now, with what changed since it was filed | The agent names what it made by these ids in later proposals (AU4); an id it remembers may no longer be the one. PP7 maps only ids created within the one list it runs again (`crates/af-session/src/replay.rs`), so the pairs must be carried to the proposals after it |
| AU4 | **Built on another**: `propose` may name `after`, an open proposal of the review. Its commands run on the case as that one leaves it, and may name what that one's commands created. It cannot be accepted before the one it is after (a new code); its row says "after P3", and opening it shows P3's changes as P3's. A proposal is after one other at most; a chain may be as long as it needs. **Rebased parent first**: at a change of the case, P3 is made again (AU2) before P4, and P4's commands are given P3's old-to-new ids (AU3) before P4 is made again on what P3 now leaves; the pairs are carried down the chain, each proposal adding its own. One held stale, not made again then, has them written into its commands all the same (#1651), so it never comes to name what another made with an id given up. A command naming an element of P3's that cannot be told apart, because P3's command now creates a different number of elements, holds P4 stale, as PP7 holds a command so. **What P4 is checked against**: the change of the case alone, never what P3 changes, which P4 was made to follow; a P3 that rewords G1 does not hold stale a P4 that adds evidence under the new wording. When P3 is accepted while current, the case becomes what P4 was made on, and P4 is current with nothing to make again. When P3 is rejected, removed or stale, P4 is stale and names P3. Rejecting P3 names the proposals after it and offers to reject them too. `after` a proposal the user has open was refused (AF-MCP-015). **Amended 9 December 2026** (#974, decided by the user after the trial, G6): it is taken, P4 made on P3 as it is when P4 is filed, and if the user edits P3 after that, P3's close holds P4 stale with AF-REVIEW-034 until made again; AF-MCP-015 is no longer sent. **Accepted as a chain**: several proposals are accepted at once only as a chain. On a proposal with others built on it, **Accept P3 and the n after it**, or on one built on another **Accept P3 and P4…** (#1649, 25 December 2026: it and every one it is built on, also where others are built on those, each of which stays and is made against what the one it is built on leaves), lists them in a confirmation first, and applies them as one undo step; each is still recorded as accepted on its own, with its own row and status, and each finding it answers resolved. There is no accepting of all proposals, or of several not built on one another. Amends PP's "left out: one built on another". Decided by the user on 3 December 2026 | The evidence for a goal the agent has proposed does not wait for the goal's accept. The C++ dependent groups (AF-AI-015), whose remaining groups were rebased "onto the prospective baseline". A chain is accepted whole because each proposal in it was made on the one before and judged with it; unrelated proposals are each a piece of argument a person judges on its own (AU1), so none is accepted in a batch. Accepting the ones the user has opened may be considered after the trial (AU12), if accepting one by one proves a burden. **Built** (G5): a proposal built on another is made against the same case as it, and is current while that one is undecided and current. "A chain" is a line: where two proposals are built on one, the chain stops at that one, as each was made on it and not on the other; each is then accepted on its own once that one is. Proposals are made in order, so a rebase makes the one built on first and hands what it left then and leaves now, with its new ids, to those built on it; a command of the second that names an element the first now gives another id runs with the new one, and an element it cannot tell apart holds the first stale (AF-REVIEW-031), which holds the second stale (AF-REVIEW-033). Make again on the first makes those built on it again with it. Edited by the user, the first holds those built on it, and on them, stale until each is made again on it as it is now (AF-REVIEW-034): what they name of it may be gone or another element. An agent built on no proposal the user had open, nor on one built on it, until #974 (9 December 2026): now it does, on that one's commands as they are when it files, which the review keeps until the close, also for one filed on a proposal built on the open one; the close holds it stale only when they changed since then, and one built before the opening when they changed since the opening. A proposal started and closed unchanged is dropped (PP8), and those built on it are then built on none, made on the case. A proposal removed leaves those built on it built on none too, held stale naming it (AF-REVIEW-033) until Make again runs each on the case; those built on them keep what they are built on (#988): a report or a recovery copy naming a proposal it does not hold is not read back. A recovery copy holds them so too, since a crash never closes the open one. A proposal of a chain keeps its `after` once accepted; one built on a proposal accepted alone is made against the case that left, built on none. Rejecting names those built on it, and on them, and rejects them too when the user ticks it, with the same note. Accepting the chain records the first proposal's id in the undo history. The report is version 3 and the recovery copy version 6 with a proposal's `after` |
| AU5 | **An agent files while the user looks**: with a proposal open in the application, an agent's `file_finding`, `mark_nothing_found` and `propose` are taken. They are made against the case, which an agent reads (DL11), not the open proposal, so PP8's reason does not hold for them; they arrive in the Review tab, and the open proposal is not touched. The user's own filing waits as PP8 says. Amends PP8 and DL8: AF-MCP-015 is then only AU4's. The `state` an agent reads and files from is the case's revision, which the user's edits in the open proposal do not move (MF13). Decided by the user on 3 December 2026 | Looking at the agent's last proposal is what the user is meant to do; it should not stop the next one. With the revision of what the application shows as the state, each edit the user made in the proposal they were looking at would refuse the agent's next filing (AF-MCP-006) though the case had not changed |
| AU6 | **A `state` a few revisions old**: `propose` from an earlier revision of the same opening is made against the case now by AU2's rule, from the change records of the revisions since. It is refused with AF-MCP-006 when the state is of another opening or answerer, when the history no longer holds those revisions, or when AU2 would hold it stale, with the reason. Findings and marks keep MF13 as it is: they cite a packet, which is of one revision. Amends MF13 for `propose`. **Built** (G4): as G1 built AU2, the change since is what libSACM's comparison finds between the case at that state and the case now, so the case's document at the state is what is needed: the one the history holds for it (`Session::document_at`), the state now, one undo returns to, or one redo returns to while it is not replaced. The commands are run on that document as `propose` runs them, then made again on the case now as the rebase makes a proposal made against it, and judged by the same rule (`Review::made_since`); the answer's `created` gives the ids they make now, and the proposal is filed with its commands naming them, as a rebased one is (AU3). With `after`, the commands name what the chain left of the case at that state, and are made again on what it leaves now, given its ids now, as AU4 makes one built on another. The reason is AF-MCP-006's third argument, after the state given and the state now, a word of `af_agent::since` with what it names: `answerer`, `opening` (a revision before this opening's: one counter runs over every opening of the application), `history`, `conflict` (the element and its identifier), `command` (the place, and the element it now reaches), `refused` (the place and the rule's code), `empty` or `after` (the proposal built on). Words rather than AU2's codes: those name a proposal, which a refused `propose` does not have. A command's place is the one the agent gave, though a command that changes nothing on the state is not kept. A preview from an earlier state answers as filing would. Built on a proposal whose own was accepted alone since, the chain as it is now does not run on the case then (it is built on none, AU4), so it is refused with `after`; the agent reads `review` and proposes from the state now. Putting back the proposals accepted since was left out: their commands may name ids of a case between | Each accept would otherwise send the agent back to read before its next proposal, for a case it has no reason to read again | Each accept would otherwise send the agent back to read before its next proposal, for a case it has no reason to read again |
| AU7 | **Waiting for a decision**: a tool, `review_changes`, takes `since`, the review's place as an earlier answer gave it, and `wait`, in seconds, at most 50. It answers at once when something has changed since, else when something does or the time is up: proposals accepted, rejected with their notes, rebased with their ids now (AU3), stale with their reasons; findings resolved; questions the user answered (DL6, DL7); and the case's `state` now. af-mcp does the waiting and asks the application only whether anything has changed, over one connection for the whole wait (SD13), so the application holds no lock while it waits; it is not listed among the client's requests, as `status` and `outcome` are not (`crates/af-desktop/src/link.rs:71`). On a file nothing changes but by the agent: it answers at once. **Built** (G2): `since` is the place `review` gives with every page, and `review_changes` gives the next; it is of the answerer and of the review open, so a place of an application started again, of a report opened or a recovery copy restored, or one never given is refused with AF-MCP-012 and `since` (a cursor's code, widened, rather than a new one). The core has no clock, so it looks at the review only when an agent reads it: each proposal and resolved finding that differs from the last look is changed at the next place, a decision is told once, and a proposal filed since is told of once decided, made again or held stale. Each is given as `review` gives it now. `rebased` is a proposal still open and current whose ids or renamed elements changed, or that is current again; `removed` gives the ids of proposals the user removed; a change of the case that moves no proposal is not one, though `of.state` says it. A decided proposal's `state` is `decided`, in `review` too: whether it would still run on the case is asked only of one that waits, and once accepted the case is no longer the one it was made against (#973). The questions are the application's: it adds to the place, after `~`, the number of its last question and of the client's waiting, and a question of the client and session answered since is a change, in `answered`. af-mcp waits by asking again each second, its own lock and the application's taken for each ask alone, and returns early when something changed. While the review's revision and the case's state are as at the last look, and no proposal waits to be made again, an ask is answered from what was told, without putting the case in view in place of a proposal the user has open; on a file, when the answer's mode is `file`, it answers at once | The core has no clock (R2) and the desktop answers under one lock (DL2). 50 s keeps under af-mcp's 60 s for a reply on the link (`crates/af-link/src/lib.rs:40`). A tool call is what every agent can make; a notification reaches the client, which decides what its agent sees, and af-mcp declares none |
| AU8 | **Why**: a proposal carries `why`, a text, optional, written by whoever proposed it, an agent or a person. It is shown in the proposal's detail and banner, written in the report and the recovery copy, and in the Markdown export. `review` and `review_changes` give each proposal's `why`, and a rejected one's note and who rejected it. **Built** (G3): the versions the plan named had been taken by then (the report's 5 by a finding's `stillApplies`, MF18, and 6 and 7 by the pattern templates; the recovery copy's 8 by MF18 and 9 and 10 by the pattern templates), so `why` is the report's version 8 and the recovery copy's version 11, each written only when a proposal holds one, so a build before reads any other; neither earlier version is read with a `why`, not even a null one. An agent gives it with `propose` (a new pattern's too); a person gives their own, made in the interface, with **More ▸ Say why…** in the Review tab's bar while it waits and changes something (one that changes nothing is dropped as it closes, PP8, and would take the why with it: AF-REVIEW-017), and empties it there; an agent's is the agent's, refused there with AF-REVIEW-043. `review` gives each proposal's `why`, `decided_by` (who accepted or rejected it) and a rejection's `note` | A review of the interface asked for it: an agent's proposal says what it changes, not why. A rejection's note is how the agent learns what to do instead. One record whoever made it (PP1) |
| AU9 | **Evidence is cited as a person cites it**: a Solution under the goal it supports (W4), its statement saying what the file shows, and the file's path or URL as its location (W45). The agent reads the file; the application never does. An `Artifact`'s version and date are written in the text until a command for them is planned | The evidence register and the pre-checks read these (V1 to V4, V17 to V19); nothing new to map. Amended on 3 December 2026: `setEvidenceArtifact` gives the version and the date (W53, issue #671) |
| AU10 | **A new case is the user's**: the user makes it with File ▸ New case and turns Agents (MCP) on; the agent builds in it. That case must hold an argument package for a top Goal to go into (W9, AF-EDIT-005): a point to check in that change, not to design here | DL11: what is open is the user's |
| AU11 | **The Modular Extension comes later**, as a step with its own plan, reading first and writing second. The mapping record has its rows already: a Module is an `ArgumentPackage`, a contract an `ArgumentPackageBinding`, a module reference an `ArtifactReference`, an away goal, assumption or justification a `Claim` with `isCitation` and `citedElement`, an away solution an `ArtifactReference`; AwayContext is contested and preserved. What the view does now: a citation is drawn neutral (R12, AF-VIEW-004), an interface or binding is not drawn (R15, AF-VIEW-006), a Strategy's `structure` is not drawn (E12). v2.2's OCL disables `ArgumentPackageInterface`, which GSN v3's module interfaces need (gaps row 10). That plan says how each is drawn and written, with its evidence, before any code | Never invent a mapping (AGENTS.md). A case of one package with ACP packages covers the trial; modules are their own work |
| AU12 | **The trial**: a fixture folder, `testdata/authoring/`, with a small invented system: a description of it, its architecture, a hazard log, and six to ten evidence reports in plain text. A new case; a fresh Claude Code session with only af-mcp (`--strict-mcp-config`); the window driven as its user would, accepting or rejecting each proposal, rejecting at least one with a note. Measured as step 2's G4 was: turns, time and cost; proposals filed, accepted, rejected, rebased and held stale; the refusals met and whether their meanings were enough; and every time the user had to do something other than accept or reject. The method (AU1) is written as a prompt beside `review_node` and `review_case` (MF11) once the trial shows what it needs | A case is built by agents as a review is, with the same proof: the real client in the real window |
| AU13 | **Local names within one proposal** (#999, from the first real use): a command that creates a node may give it a name with `as` (`as: g1`, a letter then letters, digits, `_` or `-`, at most 64), and later commands of the same proposal name that node `$g1` wherever they take an element's id, so a branch of several levels is one `propose` with no preview per level. The names are resolved when the proposal is previewed or filed, on the case it is made on (as AU4 and AU6 choose it), into the ids and `created` an agent would have copied from a preview: the proposal keeps ids, not names, so the rebase (AU2) and making again are as before. The answer's `named` gives each name's id. A name used before its `as` or never given is refused (AF-REVIEW-052), a name given twice (053), an `as` on a command that creates nothing (054), an `as` that is not a name (AF-MCP-011, naming `commands.N.as`). Built |

### The codes

| Code | When |
|---|---|
| AF-MCP-006 | As MF13, and for `propose` (AU6): another opening or answerer, revisions the history no longer holds, or a conflict, with the element. Built: the third argument is a word of `af_agent::since` |
| AF-MCP-015 | No longer sent: `after` named the proposal the user has open (AU4), taken since #974; and filing while one was open (AU5) |
| AF-REVIEW-032 | A proposal accepted before the one it is after, or a list accepted as a chain that is not one: the proposal and the one it is after (AU4) |
| AF-REVIEW-030 | A proposal held stale by a conflict: the node, line or element the change of the case and the proposal both touch, by its id and identifier; not the revision, which a comparison of the two cases does not give (AU2). An agent is given the id alone, an identifier being the case's text (MF10) |
| AF-REVIEW-031 | A proposal held stale because a command does what it did not: its place, and the element it now changes or deletes; none when it now creates another number of elements or changes nothing (AU2). An agent is given the element's id, never its identifier (MF10) |
| AF-REVIEW-033 | A proposal held stale because the one it is after is rejected, removed or stale, that one held so when an element of it cannot be told apart: the proposal and the one it is after (AU4); after a removal, the one it was after, as it is then built on none (#988) |
| AF-REVIEW-034 | A proposal held stale because the user edited the one it is after since it was made: the proposal and the one it is after (AU4); an agent's built on the one the user has open, when edited after it was filed (#974) |
| AF-REVIEW-052 | A command names a local name no earlier command of the same proposal gave with `as`: its place and the name, `$` and all (AU13) |
| AF-REVIEW-053 | Two commands give the same local name: the second's place and the name (AU13) |
| AF-REVIEW-054 | A command gives a local name and creates nothing: its place and the name (AU13) |

The codes are numbered when built, each with its English meaning in
`af_agent::meanings` (MF15).

## The pieces

| Piece | Where |
|---|---|
| The rebase, `after`, the conflict and its reason, `why` | `af-review`, `af-session` (the change records) |
| A proposal's `after`, `why`, `created` now and its reason in the vocabulary; `review_changes`; a `state` a few revisions old | `af-agent`, `af-api` |
| The report's version 3 and the recovery copy's version 6 (`after`, AU4); version 4 and 7 (review requests, DL16 of [the desktop link](../architecture/agents-on-the-desktop.md)); version 8 and 11 (`why`, AU8; 5 to 7 and 8 to 10 were taken by MF18 and the pattern templates first) | `af-review::report`, `af-api` |
| Waiting, and asking the application whether anything changed | `af-mcp`, `af-link`, `af-desktop` |
| The reason a proposal is stale, "after P3", Why in the banner and detail, the offer to reject what is built on a rejected proposal, the Markdown export | `ui/` |
| The fixture and the trial's script | `testdata/authoring/`, `ui/scripts/` |

## The goals

- [x] **G1.** The rebase (AU2, AU3) in the core: every open proposal made
      again after each change of the case, a conflict (what a removal
      reaches included) and a refusal shown with their reasons, the ids
      now; the Review tab shows why one is
      stale. Measured on the largest sample with fifty open proposals:
      a change of the case takes about 0.4 s in a release build, against
      2 ms with none, most of it each proposal's commands run again (see
      What a rebase costs).
- [x] **G2.** `review_changes` (AU7), and the decisions in `review`: a
      rejection's note, a stale proposal's reason, the ids now. Built
      9 December 2026: `review` gives its place as `since`; the note came
      with G3, the reason and the ids now with G1.
- [x] **G3.** `why` (AU8): the core, the report's version 8, the recovery
      copy (version 11), the propose tool, the banner and detail, the Markdown
      export, and `review`'s why, who decided and a rejection's note. Built
      9 December 2026.
- [x] **G4.** Filing while the user looks, and a `state` a few revisions
      old (AU5, AU6): an agent's filing taken while the user has a proposal
      open (#664), and a `propose` from an earlier state of the same
      opening made against the case now by AU2's rule, or refused with
      AF-MCP-006 and why.
- [x] **G5.** Built on another (AU4): `after`, rebased parent first with
      the ids carried down the chain, checked against the change of the
      case alone, accepted in order or as a chain in one undo step, stale
      with the one it is after, rejecting what is built on a rejected one;
      the Review tab's "after P3", Accept P3 and the n after it, and the
      preview showing P3's changes as P3's.
- [x] **G6.** The trial (AU12), on File ▸ New case, written up here
      ([below](#the-trial-g6)). Run 9 December 2026.

G1 is the main blocker and comes first. G6 waits on File ▸ New case and on
G1 to G5. The Modular Extension (AU11) is planned after G6.

## The trial (G6)

**Tried with Claude Code against the desktop** (9 December 2026), as step
2's trial was. The fixture is `testdata/authoring/`: the platform doors of an
invented funicular railway, with a description, an architecture, a hazard
log of four hazards and eight evidence reports. Two things are in it for a
reviewer to notice: `EV-08` tests a prototype door on firmware 1.4, which is
no longer in service, and hazard H4 has no evidence yet. After the runs, a
review of the fixture corrected three slips nobody had meant: EV-05 was dated
before the release it verifies, EV-07's trial began before it, and EV-03's
endurance margin did not add up. No run's agent remarked on any of them.

The release application (`af-desktop`, built with `test-variables`) was
started with no file, on a WebView2 profile of its own, and driven over
WebView2's debugging port as its user would (`ui/scripts/authoring-trial.mjs`,
run locally on Windows): **File ▸ New case**, Agents (MCP) turned on, each
question answered (**While this case is open** to read, **Always for this
client** to file), and each proposal read in the Review tab and accepted or
rejected as it arrived, while the agent went on. A fresh Claude Code session
(`claude -p`, Claude Opus 5.5, on the user's subscription with no API key,
with only af-mcp, `--strict-mcp-config`, and Read, Glob and Grep for the
folder) was asked to build the case from the folder in GSN, about 15 to 30
nodes, proposing it piece by piece. It was not told how, nor given a method
(AU12's prompt is written from this trial). The user's rules were written
before each run: reject a proposal citing EV-08, with a note; make again a
proposal held stale; accept the rest after reading it. From the second run,
reject the first proposal of more than 12 changes, with a note asking for it
to be split.

| Run | User reads a proposal | Turns | Time | Cost | Filed | Accepted | Rejected | Rebased | Held stale | Nodes |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 2.5 s | 55 | 189 s | $1.83 | 6 | 6 | 0 | 0 | 0 | 27 |
| 2 | 6 s and 1 s a change, at most 30 s | 73 | 312 s | $2.47 | 10 | 8 | 2 | 3 | 0 | 22 |
| 3 | 20 s and 2 s a change, at most 60 s | 90 | 810 s | $3.12 | 13 | 12 | 1 | 8 | 1 | 26 |
| | | 218 | 22 min | $7.41 | 29 | 26 | 3 | 11 | 1 | |

The cost is what the CLI reports, summed before rounding; on a subscription
it is notional.
Rebased is a proposal made again on the case after another was accepted and
still current (`rebased` in `review_changes`, with its ids now). The case
in each run had a top goal with its scope and "acceptably safe" as context,
a strategy over the four hazards with the hazard log as context, a goal per
hazard, H2 split by a second strategy, a Solution per report it used, and
assumptions where a report's result rests on one (the haul drive's own case;
the daily and weekly tests the FMEA's rate needs).

**What went well.**

- The case was right. In all three runs the agent never cited EV-08 and said
  why in the proposal's why; it scoped every claim to the PD-B doors on
  firmware 2.1.0; it proposed H4 as an undeveloped goal because the log has
  it open, and added an undeveloped goal for the closing force below 0 °C,
  which EV-01 says it did not test; it worded EV-07's Solution for the Lower
  Station only (in run 1 it left EV-07 out for that reason); it connected an existing Solution as a second parent rather
  than adding it again (EV-05 and EV-06 support two goals each). Every
  proposal carried a why naming the reports, their issue and what they show.
- A rejection's note was read and answered at once. Run 2's P3, 22 changes,
  rejected with "please split this into one proposal per goal with its
  evidence", came back as three proposals; run 3's P2, 16 changes, as eleven,
  of two to eight changes each. Run 2's P1 was rejected wrongly by the
  user's first rule, which matched "prototype" in a scope context that named
  the prototype only to leave it out; the agent said so in the next
  proposal's why, removed the mention, and filed it again.
- Filing while the user looked (AU5) and the rebase (AU2, AU3) did their
  work unseen. In run 3 the agent filed P3 to P13 in two and a half minutes
  while the user read them for twelve, up to nine waiting at once, each
  adding under the same two strategies. Each accept made the rest again;
  eight were renumbered (G4 became G5) and stayed current, and `review`
  gave their ids now; none was held stale by another's accept.
- The agent waited with `review_changes` (`wait` 50, 30 calls in all) and
  did not poll `review`. In run 3 it waited six minutes, five calls, while
  the user's driver had stalled (below), and went on when P2 was decided.
- Every refusal's meaning was enough: the agent said so of each, and acted on
  each in its next call.

| Refusal | Met | What the agent did |
|---|---|---|
| AF-MCP-004, AF-MCP-009 | once each a run | called `outcome` until the user answered |
| AF-MCP-015 | 13 times (2, 5, 6) | proposed on the case instead, or waited for the accept |
| AF-REVIEW-029 | 4 | previewed, and copied `created` into the add |
| AF-REVIEW-028 with AF-EDIT-003 | 2 | moved a Solution from under a Strategy to under a Goal |
| AF-REVIEW-028 with AF-EDIT-006 | 1 | gave a node its parent |
| AF-MCP-006, `conflict` | 1 | proposed again from the state now |

**What went badly.**

- **`after` was never taken.** The agent tried to build on its newest
  proposal 13 times and was refused every time with AF-MCP-015, because
  the user had that proposal open: a user who reads each proposal as it
  arrives has the newest open almost always. No chain was built, and
  "Accept P3 and the n after it" was never offered. AU4's refusal predates
  AF-REVIEW-034, which now holds a proposal stale when the one it is built
  on is edited; issue #974 asks to take `after` an open proposal. Decided
  by the user on 9 December 2026 and built: AU4 is amended.
- **Every accepted proposal is reported stale.** `review` and
  `review_changes` give an accepted proposal `"state": "stale"`: every
  accepted proposal the agent read back, 24 of the 26. The agent read
  `status` and was not misled; issue #973.
- **Two held stale or refused for building on the agent's own accepted
  text.** Run 3's P2 added the hazard strategy under G1 while P1, which set
  G1's statement, waited; P1's accept held P2 stale ("G1 changed in the case
  after this was proposed, and this proposal changes it too", though P2 only
  added under it), and the user chose Check against the case now, which
  made it current. Run 1's P5 connected the EV-05 Solution whose statement
  P4 had just set, from the state before P4's accept, and was refused with
  AF-MCP-006 `conflict`. See the open question below.
- **Proposals were large until the user said so.** Without a method, the
  agent proposed a hazard's whole branch at once, up to 22 changes: run 1's
  six proposals had 7, 13, 19, 4, 9 and 5; run 2's third had 22, and run
  3's second 16. Asked once, it kept to two to eight.
- **No Solution has a location.** AU9 cites evidence by its file's path or
  URL as the Solution's location (W45) and its version and date
  (`setEvidenceArtifact`, W53). In 29 proposals the agent never used either:
  it named the report and its issue in the statement.
- **Naming what a proposal creates costs a preview.** The agent previewed
  73 times for 29 proposals filed, chiefly to learn the ids its adds would
  make before naming them; four times it named one without and met
  AF-REVIEW-029 first.
- **The reject note is one line.** A note of two sentences scrolls out of
  sight as it is typed (issue #975).
- **The trial's driver stalled once.** In run 3, after Check against the
  case now made P2 current, its row read "previewing", not "waiting", and the
  driver did not take it up again; the user's rule (more than 12 changes)
  was applied to it by hand, through the same debugging port, six minutes
  later. The script is fixed. Checking the fix with `--dry` found that
  Check against the case now, on a proposal built on a rejected one, says
  "Nothing is open to review, or the guideline catalogue could not be read."
  (issue #976).

**What the user did other than accept or reject**: answered two questions
in each run (read, then file); chose Check against the case now once (run
3's P2). A notice, "Claude Code proposed P*n* for you to review. View it
now?", came up with each filing, as DL15 says, though the user was in the
Review tab's list already; it went by itself and was never answered.

**What AU12's prompt should say**, from what the agent did without one and
what it was refused or told: build the top goal with its context and
strategy first, then one proposal per goal with its evidence, about ten
changes at most; propose a goal the files give no evidence for as
undeveloped, saying why; put a Solution under a Goal, never a Strategy, and
connect a Solution already in the case rather than add it again; give each
Solution its file's path as its location (`setEvidenceLocation`) and the
report's issue and date (`setEvidenceArtifact`); preview a proposal and copy
`created` into its adds before naming what they make; propose the next piece
without waiting, built on the last with `after`; wait with `review_changes`
and answer a rejection's note. #974 now takes `after` the proposal the
user has open. **Written** on 10 December 2026 as the prompt `build_case`
(the challenge round's CR12 and G5), with GSN v3's method top-down and
bottom-up cited by section, and with all of the above but the preview:
an add's local name (`as`, #999) names what it makes with no preview.

The transcripts, the screenshots and what the user saw and did, timed, were
kept in `ui/test-results/g6/` and not committed.

## Open questions

- **How strict a conflict is (AU2).** By element, an agent's Solution
  under a Goal the user has just reworded is held stale: the evidence may
  not support the new claim. But an add under an undeveloped Goal also
  clears its mark (W11), which changes the Goal, so a second Solution
  proposed under the same Goal is held stale by the first one's accept. A
  rule by field (only a field both set) would let that through. The trial
  says which happens more.
  **Answer from the trial, PROPOSED for the user:** the second happens
  more. In 29 proposals, the user never reworded a node, and the rule held
  stale or refused two, each building on a node whose text the agent's own
  proposal, just accepted, had set (G1's statement under P2 in run 3; the
  EV-05 Solution's statement under P5 in run 1); both were right as they
  were. Eleven other rebases, with up to nine proposals open at once, all
  adding under the same strategies, met no conflict. So: an accept that
  changes only a node's texts does not hold stale a proposal that names the
  node only as the parent it adds under or the element it connects; a
  person's own edit of those texts still does, as the reworded Goal above;
  and any removal or move still does. Kept by element otherwise. Small
  evidence, two cases against none: the user may prefer to wait for more.
- **What a rebase costs.** Each open proposal is a copy of the case
  (`Proposal::against`) and its commands run again at each change. If
  fifty proposals on the largest sample are too slow per keystroke, the
  rebase runs at an accept and lazily as a proposal is shown. Measured
  when G1 was built: about 8 ms a proposal on the largest sample
  (`safety-case-sanitized-strict`), 0.4 s for fifty, at each change of
  the case (a text is changed when it is committed, not per keystroke).
  Each proposal's commands run twice, on the case it was made against and
  on the case now, and each command copies the case for its undo. A
  proposal held stale is worked out again at each change too, so that
  undoing the change that held it, or one that undoes its effect, makes
  it current again. The trial says whether that is felt.
  **From the trial:** not felt, at the trial's size (up to nine open on a
  case of 26 nodes); the trial did not time it.
- **A proposal's sources.** Whether `why` is enough, or a proposal should
  also list the files the agent read for it, which the location (W45) of
  its Solutions partly says already.
  **From the trial, PROPOSED for the user:** `why` is enough. Every why
  named the reports it rests on, by identifier and issue, and said what was
  left out and why (EV-08, every time). What was missing is the Solutions'
  locations (AU9), which the method prompt asks for, not a new field.
- **Accepting a run of proposals.** If the trial has the user accepting
  dozens in a row, whether the Review tab offers to accept the current
  proposals of one client in order, each one undo step.
  **Answer from the trial, PROPOSED for the user:** not now. The most the
  user accepted in a row was eleven (run 3, P3 to P13), of two to eight
  changes each, and reading each was the work, not the two clicks (Accept,
  then the confirmation). Accepting a client's proposals unread would undo
  AU1's point. The chain AU4 accepts as one was never offered, because
  `after` was always refused (#974); look at this again once a chain can
  be built on the proposal the user has open.
- **Waiting in other clients.** Whether 50 s is a wait every client lets a
  tool call take. If one does not, `wait` is shorter there, and the
  agent calls again.
  **From the trial:** Claude Code's `claude -p` took 30 calls of up to
  50 s without a time-out. Other clients are not tried yet.
