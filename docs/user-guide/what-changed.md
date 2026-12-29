# When the product changes

The safety case says baseline 4.2. The team wants to build 4.3. Which
evidence still holds? This page shows how Assurance Forge helps to answer
that, on an invented car's braking function. It takes about ten minutes.

It needs release 0.6.0 or later, and your agent the af-mcp that comes with
it.

## What you need

The folder
[`testdata/demo/braking`](https://github.com/lasrod/assurance-forge/tree/main/testdata/demo/braking)
from the repository, on your computer:

| File | What it is |
|---|---|
| `braking.sacm` | The safety case, for baseline 4.2 |
| `reports/` | The nine documents its evidence cites |
| `baseline-4.3.changes.json` | The version each part has in baseline 4.3 |
| `change-note-4.3.md` | What changed, in words |

Everything in it is invented.

## See what is affected

1. Open `braking.sacm`.
2. Choose **Review ▸ Open Change File…** and open
   `baseline-4.3.changes.json`.

The Overview now shows:

- **Changed**: the brake control unit, 4.2 → 4.3.
- **Evidence to look at again**: the reports that examined version 4.2. The
  small diagrams below mark them, and every goal that rests on them. The
  Diagram view shows the argument itself, without these marks.
- **Not known**: reports for which the case does not say what they examined.
  They are never shown as unaffected. INV-118 is one: the report says that it
  tested baseline 4.2, but the case does not. To add that, open INV-118 in the
  list and choose Sn6. In Element Properties, under **Covers**, choose
  **Add covered item…**, then Brake control unit, version 4.2. Back in the
  Overview, INV-118 is among the reports to look at again.
- **Not affected**: reports on things that are the same in 4.3.

"Look at again" does not mean wrong. Somebody has to read the report.

## Decide on each report

Open a report in the list. If it has no name, look for the report’s SACM
ID and the identifiers of the evidence items that cite it.

Choose one:

- **Still valid**, with your reason. Its marks go away.
- **Needs an update**. Its marks stay. Say in the reason what is to be updated:
  the evidence, or the claim it supports.

CL-4.2 shows why the claim matters. The log is as true as before, but the goal
it supports, FG6, says that every design change *up to baseline 4.2* was
assessed in the FMEA. Nothing says so of 4.3 yet, so it needs an update.

There is one decision for each report, so say in the reason which part of it
you mean. TT-12 is an example: in table 5 the control unit has to detect the
failures, while tables 3 and 6 mostly time the hydraulics.

The decision goes into the review file, with your name and the time. The
safety case itself is not changed. If the part gets yet another version, you
are asked again.

## Let your agent read the reports

Your agent can read the reports and suggest a decision on each. You decide.

1. Start your agent in the demonstration folder, so that it can read the
   files there. [The quick start](quick-start.md#5-connect-your-agent) says how
   to set it up.
2. In Assurance Forge, choose **Review ▸ Agents…** and tick **Let my agents
   reach this case**. In a browser, give your agent the pairing code shown.
3. Ask your agent:

    > Assess what the change open in Assurance Forge affects. What changed is
    > described in change-note-4.3.md in this folder.

    In Claude Code, `/mcp__assurance-forge__assess_change` gives it the whole
    method.

4. Assurance Forge asks you before the agent reads the case and before it
   files anything.
5. Open a report with a suggestion. Read the agent's reason, and the report.
   Then **Accept Suggestion**, **Dismiss Suggestion**, or decide otherwise.

An agent can be wrong, and sound sure. The reason names the part of the report
it rests on, so that you can check it.

## In your own case

- In **Element Properties**, under a cited report's version and date, say what
  the report covers, and at which version. Without this, the report is **Not
  known**.
- Write a change file in the form of `baseline-4.3.changes.json`. Name the
  parts that did not change too: one you leave out is not known.

[The plan](../roadmap/change-impact.md) has the form of the file and the
reasons behind the design.
