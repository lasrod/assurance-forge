# What a review still has coming, and what it still holds (plan)

**Authority: plan, proposed.** The maintainer asked for this page on
2 January 2027, after reading the advice below. RK1 to RK21 are
proposals until the maintainer has decided them; the questions are
[at the end](#to-be-decided). Once built, what was decided moves to the pages
of the parts it changes.

Written on 2 January 2027 against `main` at `086c7c260`.

## The need

On 2 January 2027 the maintainer had an agent review 15 nodes of the
[security assurance case](../assurance/security-1-0.sacm), and watched how it
was to work with. Six things stood out:

| | What happened | Issue |
|---|---|---|
| 1 | The review was said to be finished while the agent still prepared its proposals | [#2052](https://github.com/lasrod/assurance-forge/issues/2052) |
| 2 | A node stays checked after its text has changed | [#2053](https://github.com/lasrod/assurance-forge/issues/2053) |
| 3 | The agent's af-mcp was two versions older than the application, and nothing said so | [#2054](https://github.com/lasrod/assurance-forge/issues/2054) |
| 4 | The case open in the application was replaced on disk, and nothing said so | [#2055](https://github.com/lasrod/assurance-forge/issues/2055) |
| 5 | What an agent has to read was mostly old proposals | [#2056](https://github.com/lasrod/assurance-forge/issues/2056) |
| 6 | A proposal shows the new text, and not the one it replaces | [#2057](https://github.com/lasrod/assurance-forge/issues/2057) |

They are one subject: what the application says of a review must be true, and
a person must be able to see it. They are built
in this order: 1, 6, 2, 3, 4, 5. The first misled the person that day. The sixth
is met with each proposal that changes a text, and is in the same place on screen
as the first. The second could mislead anyone who relies on a tick. Each is a pull
request of its own.

Two advisers, OpenAI's Codex and Anthropic's Fable, were given the same brief and
did not see each other's answer. They agreed on most of it. Where they did not,
the row says so. The sixth came up afterwards, and they were not asked about it.

## 1. Checked is not finished

This amends RP3 and RP10 of [the plan for a review in
progress](review-progress.md). RP10 infers that a review is finished from its
checks, and a proposal is no check.

| | Proposed | Why |
|---|---|---|
| RK1 | **An agent says with each finding whether a proposal is coming**: an optional word on `file_finding` and on each problem of `record_reviews`, *coming* or *none*. `amend_finding` changes it. Left out, it is not known | Said in a later call, it would come after "finished" was already on screen |
| RK2 | **It is kept with the request's activity, and never saved.** A proposal that answers the finding ends it. So do *none*, the finding being resolved or withdrawn, and the request being cancelled or replaced | It is what an agent means to do, and no part of the review's record |
| RK3 | **No empty proposal.** The finding shows **Preparing proposal** where its proposal will stand | An empty proposal takes an id, is counted as waiting for a decision, makes the review a thing to save, and is left behind when the agent stops. Accepting one would resolve its finding with nothing changed |
| RK4 | **What is said**: "15 of 15 checked · proposals 1 of 4" while one is coming; "finished" when none is and the agent gave its word on each finding; "all checked" when it did not. The 4 are findings, as one proposal may answer several. Cancel review stays until then | The application says what it knows. An older or a simpler agent says nothing, and "finished" would be a guess |
| RK5 | **Silence**: after two minutes the minutes since the last call are given, as now. After fifteen, as for a node being checked (RP2), **Preparing proposal** goes and the review is "all checked". `propose` counts as activity from any session when it answers a finding of the request | One adviser would keep it until the person dismisses it. Fifteen minutes is the rule there is |
| RK6 | **Movement: one short highlight, about half a second, on what has just arrived**: the count, the finding or the proposal. None repeats. Under reduced motion the words change and nothing moves | It stands for something the application knows: this came now. A spinner would say that an agent is at work, which it cannot know (RP3). Whether this draws the eye enough is to be tried in use |

The diagram gets no new mark: the node is checked.

## 2. Checked, and changed since

| | Proposed | Why |
|---|---|---|
| RK7 | **A node whose statement or role changed since a check is *changed since checked***, and is not counted as checked: on the diagram, in the Review tab, the request strip and the status bar. It is worked out at each revision, so an undo makes it checked again | The mark, the assessment and the finding are stale by then (FI4, PK7), but still count. A tick would stand for words nobody reviewed |
| RK8 | **A request that finished stays finished.** Its nodes may be *changed since checked* afterwards, and Review changed nodes asks for them again | Accepting a proposal changes a node. It must not open the review that led to it again |

This covers a node's own text. A change **around** it, such as its evidence or
the goals under it, is RW1 to RW8 of [the recommended review](recommended-review.md)
([#941](https://github.com/lasrod/assurance-forge/issues/941)), decided on
17 December 2026 and planned for after 1.0. RK8's Review changed nodes is RW8's.

## 3. Two versions, and both said

| | Proposed | Why |
|---|---|---|
| RK9 | **`status` gives af-mcp's version and the application's**, and says when af-mcp is the older | af-mcp already knows both: the application's is in its record (DL1). The agent can then say "update" and not "missing" |
| RK10 | **af-mcp gives its version in the greeting**, and **Agents (MCP)** shows an older one with what to update. Nothing is refused | The greeting refuses a field it does not know, so af-mcp sends it only to an application whose record says it is new enough. An af-mcp that gives none is older than this |

## 4. Changed on disk

| | Proposed | Why |
|---|---|---|
| RK11 | **The case's file and the review's are compared when the window comes to the front**, with the hash a save compares already (S5). **Changed on disk** is said, with **Reload**, which asks first when there are changes not saved. An agent sees it in `save_state` | Nothing is lost today, as a save refuses to write over the change (AF-SAVE-004), but the person works on until then. Desktop only: in the browser a case is a copy, with no file to look at again |

## 5. Less to read

| | Proposed | Why |
|---|---|---|
| RK12 | **A decided proposal in a packet is its id, status, reason, the findings it answers and the nodes it touches.** One that waits stays whole. SCCG's contract for `CHANGE_HISTORY` is read first | 175 of the 250 KB of one pass were the commands of 98 earlier proposals |
| RK13 | **`review` takes a kind, a status and a node** | 400 assessments came before the first proposal |
| RK14 | **Asking for a review says what it covers**: "15 to review, 11 in other modules" | The agent is told what has no profile; the person is not |

## 6. Before and after

| | Proposed | Why |
|---|---|---|
| RK15 | **A changed text is shown with what was taken out and what was put in marked**, in the proposal's detail in the Review tab. The whole of each can be read. The marks are not by colour alone | A person decides on the difference, and today has to find it from memory. Most changes are of a few words in a long text |
| RK16 | **Before and After in the proposal's banner** switch the diagram between the case without the proposal and with it. The selection, the zoom and the place are kept, and the proposal stays chosen | **Back to the case** does this today, but it reads as leaving the proposal, and the way back is not shown |

## Git

The maintainer asked whether the application should work towards a git
repository and not a file. Both advisers said: notice changes first, and leave
managing a repository to the programs made for it.

| | What | Proposed |
|---|---|---|
| RK17 | Notice that the file changed on disk | First: RK11. It serves everyone, with git or without |
| RK18 | Show, and change nothing: the branch, what is not committed, and how far the branch is behind another as last fetched | Later. It reads outside the case's folder, so it needs a rule in [the boundaries](../architecture/boundaries.md). It fetches nothing by itself |
| RK19 | Compare two versions of a case as arguments: claims, lines and evidence, not lines of XML | Later, and of most use to a safety engineer. Merging two versions is a larger matter, and waits until somebody asks |
| RK20 | Commit, pull and push | Not planned: logins, use of the network, hooks and conflicts in XMI, for what a git program does well |
| RK21 | Open a case from a hosted repository | Not planned: it needs a login in the browser, and sends the case over the network |

## To be decided

1. **RK1 to RK16 as proposed?** RK1, RK7, RK9 and RK12 change what an agent is
   told or asked: class 3 in [reviewing by risk](../engineering/review.md).
2. **RK5:** is fifteen minutes right, or should **Preparing proposal** stay until
   the person dismisses it?
3. **RK7:** does a changed identifier alone count? Proposed: no, it changes no
   meaning.
4. **#941 before 1.0?** Without it a goal keeps its tick after its evidence was
   replaced. Proposed: yes, its steps 1 and 2 at least, before the case is
   shown to safety experts in February 2027.
5. **RK17 to RK21:** git as in the table?

## How it is built

The interaction designer of DATUM looks at RK3, RK4, RK6, RK7, RK11, RK15
and RK16 before they are built. Each step works in the desktop and in the browser, but for
RK11, and has its words in English and Japanese.
