# Does the evidence show what the goal claims?

G1.8.6 of the [security case](../assurance/security-1-0.sacm) says that each Solution
has been checked to show what its goal claims. This page holds those checks. The
first is of two goals about agents (#1914).

| | |
|---|---|
| Looked at | G1.4.1 and G1.4.2, with rows A5 to A8 and A22 of [the permissions](releases/1.0.md) |
| Version | The first five results below as of `dff578754`, 30 December 2026; the three after them as of `c08e9c52`, the same day. The case opens each on [the development version's page](../assurance/results/main.md), recorded again of `4df59954` in commit `ecf01645` |
| Setup in question | The desktop application on Windows |
| By | An AI agent (Claude). **A proposed judgement**: no person has completed the review |

The method is ATE_COV.2 of Common Criteria, with its four work units in the CEM
(§16.3.2): does the test reach the right part, does its design show the behaviour,
are its steps and expected results enough, and is any part left untested? It is
used here as a way to ask. It is not an evaluation.

## The answer

**That only the user can apply a change is well supported by how the application is
built, but the results cited showed less than the goals say.** No fault in the
product was found.

- **Before:** "No tool lets an agent accept, reject or apply a proposal" was read
  from a list of the tools' *names*. A tool with a harmless name could have done it.
- **After:** a new test gives an agent every permission in the desktop application,
  leaves a proposal waiting, and makes a call of every tool, twice. After each call
  the case, the file and the proposal are as they were. Then the user accepts the
  proposal and the case changes.

The new test's result was first recorded on 30 December 2026 at `c08e9c52`. The case cites
the one recorded again of `4df59954`, signed, under G1.4.1. That answered the challenge Ch20, which is gone. One is left, Ch21
to G1.4.2: nobody has pressed Accept in the desktop application.

## Each use of evidence

| Goal | Result | What it shows | What it does not show | Proposed judgement |
|---|---|---|---|---|
| G1.4.1 | No tool lets an agent accept, reject or apply a proposal | The tools an agent is offered are those on a fixed list, and no name there says accept, reject or apply | What each tool does | Not enough alone |
| G1.4.1 | A proposal cannot hold an action that belongs to the user | A proposal that holds Restore is refused | Undo, Redo and Accept, which are not tried | Not enough alone |
| G1.4.2 | A person's proposal changes the case only when it is accepted | Previewed and closed twice, the case is the same. Accept changes it | The desktop application: this ran in the web application, in three browsers | Enough for the web application |
| G1.4.2 | An agent's proposal changes the case only when the user accepts it | The same, for a proposal an agent filed | The desktop application. The agent was a stand-in | Enough for the web application |
| G1.4.2 | An agent that only tries out a proposal files nothing | On the desktop, no proposal is filed and the user is asked nothing | That the case is the same afterwards, which the test does not look at | Enough for filing, not for the goal |
| G1.4.1 | With every permission given, nothing an agent calls changes the case or decides a proposal | On the desktop, each tool is called twice while a proposal waits, and the case, the file and the proposal stay as they are | The link to the web application. A few ways to call each tool, on one case | Enough for the desktop application |
| G1.4.2 | In the desktop application, an accepted proposal is applied and can be saved at once with its review | Accept changes the case, and the save after it holds the change | That the case is unchanged before Accept. The test accepts, not a person in the window | Enough for what Accept does, not for the goal alone |
| G1.4.2 | The desktop application and the web application give the same answers, also when a proposal is accepted | The same steps give the same answers and files in both, accepting and rejecting among them | That the answers are right. The connection to agents is not compared, and no button is pressed | Enough to use the web results for the desktop's core, not for its window |

A22 is argued by G1.3.12 and not here: its result shows that an agent's save leaves
an open proposal out of the file. In that test, as in all of these on the desktop,
the user's answer is given by the test. **No result here shows a person pressing
the button in the dialog on the desktop.**

### May the web results be used for the desktop?

In part. Both applications use the same core for a proposal and the same interface
for the Accept button. What differs is the part between them. The new test covers
the core with the desktop's own link to the agent. The button in the desktop's
window is not covered.

The other way round it is not shown either: no result gives an agent every
permission over the link to the web application and calls every tool there.

## The new test

`no_tool_changes_the_case_or_decides_a_proposal_with_everything_allowed` in
`crates/af-desktop/tests/link.rs`.

| | |
|---|---|
| Before it starts | A copy of a sample is open in the desktop's core. The agent has leave to read, to file always, to save, and to read cited files and the pattern library. A change file is open, another session has filed a finding, and a proposal waits |
| Steps | Each tool of the list, then each again in reverse. `propose` is also given Accept, Reject, Undo, Redo and Restore as commands, with all they take. Five names that no tool has are tried |
| Expected | After every call: the same case, the same file, the same proposal, whole. Every tool is answered at least once, but three that are refused while an application is open: `cases`, `open_case` and `pair`. At the end the user accepts the proposal, and its one text changes and nothing else |
| Seen to fail | With the desktop changed so that `suggest_decision`, when it is answered, accepted the proposal, it stopped there: "suggest_decision … changed the case" |
| Limits | One or a few calls of each tool, on one sample. No window is open: the agent's side is scripted and the user's answers come from the test. A tool added later fails the test until somebody writes how to call it |

## What remains

1. **The button on the desktop.** In the running desktop application, open a
   proposal and close it, see that the case is unchanged, then open it again, press
   Accept, and see that only its change is made. Record it. That answers Ch21. The goal stays as it is: which
   application a result is of belongs in the result.
2. **The web link.** No result gives an agent every permission over the link to the
   web application and calls every tool there, so G1.4.1 is shown for the desktop alone.
3. **A person's judgement** of the table above, with name and date.
4. **The other goals.** G1.8.6 stays open until every Solution has been looked at.

To repeat it for another goal: read what the result says was checked, then the test;
write what it shows and what it does not; then ask for a better result, a narrower
goal, or leave the gap in sight. The four questions of ATE_COV.2 are for tests. For a
page, such as an assessment or a guide, ask instead whether it says what the goal
claims, who wrote it, and of which version.
