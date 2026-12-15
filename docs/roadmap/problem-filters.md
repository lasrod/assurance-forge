# The Problems panel's filters: hiding a kind, not a checker (plan)

**Authority: plan, decided.** This page says how the Problems panel filters
its list once the source filters are gone, and which problem goes with them.
The user decided PF1 to PF7 on 15 December 2026, accepted as proposed. They
amend PL2, PL8 and PL11 of [the full problem list](milestone-3-problems.md)
and CS11's last sentence in [the CSE register](milestone-3-cse.md). Once
built, what they decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

Written on 15 December 2026 against `main` at `a6f017b8`. Tracked in the
issue that links this page.

## The need

The panel filters by severity, and by source: Argument, File, Diagram,
Evidence, Glossary, Guidelines, Review, and Claims and evidence while that
tab is on (PL8). A source names the checker that raised a problem, which a
user has no reason to know. Turning one off hides something, and nothing says
what:

| Source | What it holds |
|---|---|
| Diagram | What the file holds that the diagram does not draw, or draws neutral (AF-VIEW-*), all information |
| Evidence | Evidence that supports nothing, evidence with no location, a resource nothing cites (AF-REG-001 to 003) |
| Guidelines | SCCG's pre-checks: candidates for a reviewer, not defects |
| Claims and evidence | One problem, AF-REG-004: a Goal with nothing under it, not marked undeveloped |

What the sources were for is still needed. PL4 made the diagram's marks
follow the filters because one kind can cover a diagram: the large case PL4
names had 162 SACM-MULT-001 warnings. A user must be able to quiet that kind and
keep the rest.

AF-REG-004 is also raised twice. SCCG's `check-evidence-trace` reports every
claim that no evidence reaches and that is not marked undeveloped or to be
supported by contract (EV.1), which takes in every Goal AF-REG-004 reports.

## Decisions

| | Decision | Why |
|---|---|---|
| PF1 | The source toggles go. The severity toggles stay as they are (PL8, PL9) | Decided by the user on 15 December 2026. Severity is a word a user knows; a checker is not |
| PF2 | A problem's kind is its code. A row's context menu, and the same item in a menu on the chosen row, offers **Hide problems like this**, which hides every problem of that code, and its marks on the diagram (PL4) | Decided by the user on 15 December 2026. The row the user is looking at is what they want gone, and the code is the most exact kind there is |
| PF3 | While kinds are hidden, the panel says how many problems it shows of how many, as PL9 says now, and a control names the hidden kinds, each by its words and code, each shown again on its own, with **Show all** | A hidden problem is not a fixed one (PL9), and a filter that cannot be found cannot be undone |
| PF4 | The kinds hidden are kept per user as the layout is, never in a file (PL7, PL8). A filter of sources kept from before is dropped once, nothing hidden | The old sources cannot be turned into codes without guessing which the user meant |
| PF5 | The core keeps its sources. The MCP `problems` tool still filters by them, and the panel no longer shows them | An agent asks for "the guideline candidates"; the change is to the panel's words, not the core's |
| PF6 | AF-REG-004 is removed: `check-evidence-trace` reports what it reported. Before it goes, a test over every sample checks that each node AF-REG-004 reports, `check-evidence-trace` reports too | Decided by the user on 15 December 2026. One fact, one problem (PL11) |
| PF7 | With AF-REG-004 gone, the CSE register raises no problem, so the core's `Options::cse` and the frontend's setting of it go (PL2), and CS11's "problems that only this register raises" no longer arise | Nothing is left for them to turn on |

## Steps

1. **The interaction**, before anything is built: the
   `datum-ui-experts:ui-interaction-designer` proposes where Hide problems
   like this and the hidden kinds' control go, in DATUM. A part DATUM lacks
   is raised on `lasrod/datum-ui`.
2. **AF-REG-004 removed** (PF6, PF7): the test across the samples first,
   then the rule, `Options::cse`, its meaning in `af_agent::meanings`, the
   `cse` source of the MCP `problems` tool, and `cargo xtask mcp-reference`.
   A changelog fragment.
3. **The panel** (PF1 to PF4): the toggles, the menu, the control, the
   setting and its migration, in English and Japanese, with unit and
   Chromium tests, the accessibility audit (controls change), and the design
   review. A changelog fragment.

## What is not done here

| Left out | Why |
|---|---|
| Problems that are wrong to raise at all | Each is a defect of its own, such as #1327: a public element's interface citation reported as not drawn |
| Searching the list by text | Not asked for; the kinds cover the case PL4 was decided for |
