# The Problems panel's filters: hiding a kind, not a checker (plan)

**Authority: plan, decided.** This page says how the Problems panel filters
its list once the source filters are gone, and which problem goes with them.
The user decided PF1 to PF7 on 15 December 2026, accepted as proposed. They
amend PL2, PL8 and PL11 of [the full problem list](milestone-3-problems.md)
and CS11's last sentence in [the CSE register](milestone-3-cse.md). Once
built, what they decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

Written on 15 December 2026 against `main` at `a6f017b8`. Tracked in
issue #1329.

## The need

The panel filters by severity, and by source: Argument, File, Diagram,
Evidence, Glossary, Guidelines, Review, and Claims and evidence while that
tab is on (PL8). A source names the checker that raised a problem, which a
user has no reason to know. Turning one off hides something, and nothing says
what:

| Source | What it holds |
|---|---|
| Diagram | What the file holds that the diagram does not draw, or draws neutral (AF-VIEW-*), all information |
| Evidence | Evidence that supports nothing, evidence with no location, a resource nothing cites (AF-REG-001 to 003), an artifact nothing cites (AF-REG-005, #1380) |
| Guidelines | SCCG's pre-checks: candidates for a reviewer, not defects |
| Claims and evidence | One problem, AF-REG-004: a Goal with nothing under it, not marked undeveloped |

What the sources were for is still needed. PL4 made the diagram's marks
follow the filters because one kind can cover a diagram: the large case PL4
names had 162 SACM-MULT-001 warnings. A user must be able to quiet that kind and
keep the rest.

AF-REG-004 is also raised twice. SCCG's `check-evidence-trace` reports every
claim that no evidence reaches and that is not marked undeveloped or to be
supported by contract (EV.1), which takes in every Goal AF-REG-004 reports
but a counter goal. SCCG gives a counter goal the role challenge, not claim:
its `GSN Counter Claim` has `element_role: challenge`, EV.1 lists `GSN Goal`
and not `GSN Counter Claim` among its `applicable_elements`, and the
challenge review profile leaves EV.1 out. Across the samples, nine counter
goals were reported by AF-REG-004 alone (#1329).

## Decisions

| | Decision | Why |
|---|---|---|
| PF1 | The source toggles go. The severity toggles stay as they are (PL8, PL9) | Decided by the user on 15 December 2026. Severity is a word a user knows; a checker is not |
| PF2 | A problem's kind is its code. A row's context menu, and the same item in a menu on the chosen row, offers **Hide problems like this**, which hides every problem of that code, and its marks on the diagram (PL4) | Decided by the user on 15 December 2026. The row the user is looking at is what they want gone, and the code is the most exact kind there is |
| PF3 | While kinds are hidden, the panel says how many problems it shows of how many, as PL9 says now, and a control names the hidden kinds, each by its words and code, each shown again on its own, with **Show all** | A hidden problem is not a fixed one (PL9), and a filter that cannot be found cannot be undone |
| PF4 | The kinds hidden are kept per user as the layout is, never in a file (PL7, PL8). A filter of sources kept from before is dropped once, nothing hidden | The old sources cannot be turned into codes without guessing which the user meant |
| PF5 | The core keeps its sources. The MCP `problems` tool still filters by them, and the panel no longer shows them | An agent asks for "the guideline candidates"; the change is to the panel's words, not the core's |
| PF6 | AF-REG-004 is removed: `check-evidence-trace` reports what it reported of a claim, and GSN's AF-GSN-037, information, of a counter goal: a counter goal with nothing under it, not marked undeveloped or to be supported by contract, is still reported, unless its challenge is settled: the counter goal itself defeated, or its every challenge line defeated (rebutted), which is not to be completed and on which the undeveloped mark is refused (DF8). Before it goes, a test over every sample checks that each Goal AF-REG-004 reported, one of the two reports, but a settled challenge (defeat.sacm.xmi's CG3) | Decided by the user on 15 December 2026; the counter goal, (b), on 17 December 2026 (#1329). One fact, one problem (PL11). EV.1 cannot honestly take in a counter goal, as SCCG scopes it to claims; GSN v3 §1:6.3.8 says "the challenge is complete only once an argument to support the assertion is developed and evidenced and so a counter argument is formed", so the rule is GSN's, with the requirement GSN3-DIA-001 |
| PF7 | With AF-REG-004 gone, the CSE register raises no problem, so the core's `Options::cse` and the frontend's setting of it go (PL2), and CS11's "problems that only this register raises" no longer arise | Nothing is left for them to turn on |
| PF8 | Hiding a kind and showing it again are steps of Undo and Redo in the order they were made among the case's edits (#2023). The step is the window's: it makes no revision and the case is no more modified for it. What the status says names what was undone or redone, for an edit too | Decided by the maintainer on 1 January 2027. Undo after a hide took back an edit of the case the user did not mean, and the hide stayed |

## Steps

1. **The interaction**, before anything is built: the
   `datum-ui-experts:ui-interaction-designer` proposes where Hide problems
   like this and the hidden kinds' control go, in DATUM. A part DATUM lacks
   is raised on `lasrod/datum-ui`.
2. **AF-REG-004 removed** (PF6, PF7): the test across the samples first,
   then AF-GSN-037 for a counter goal, then the rule, `Options::cse`, its
   meaning in `af_agent::meanings`, the `cse` source of the MCP `problems`
   tool and of the panel, and `cargo xtask mcp-reference`. A changelog
   fragment.
3. **The panel** (PF1 to PF4): the toggles, the menu, the control, the
   setting and its migration, in English and Japanese, with unit and
   Chromium tests, the accessibility audit (controls change), and the design
   review. A changelog fragment.

Step 1 was proposed on 17 December 2026 and its five questions decided the
same day (#1329): each code has a short wording of its own, in English and
Japanese (`ui/src/i18n/problemKinds.ts`), a pre-check taking SCCG's
catalogue name for it with its guideline; Hide problems like this is in a
row's context menu (right-click, Shift+F10, the Menu key) and in the ⋯ of
DATUM's row action on the chosen row; nothing is said on the first open
after the source filters go; the line's Show all brings back severities and
kinds, the Hidden kinds menu's Show all kinds the kinds alone; and the
words on screen are "Hidden kinds" / 非表示の種類. Step 2 is built (#1372),
and step 3 with this page's decisions.

## What is not done here

| Left out | Why |
|---|---|
| Problems that are wrong to raise at all | Each is a defect of its own, such as #1327: a public element's interface citation reported as not drawn |
| Searching the list by text | Not asked for; the kinds cover the case PL4 was decided for |
