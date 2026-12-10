# The challenge round: finding the gaps in a case

**Authority: plan.** This page says how a safety case is challenged once it
is written: a round the user asks for, in which their own agent, or a
person, looks for what could make each claim, each step of reasoning and
each piece of evidence fail, and files what it finds as findings; how each
finding is then fixed, refuted or recorded in the case as a known issue; and
how the findings are taken out for a report or a meeting. It is short-lived:
when the last goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

Tracked in issue #775. It builds on findings
([FI1 to FI13](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-findings)),
review requests
([DL16, DL17](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#agents-over-mcp-on-the-desktop)),
review reports
([RR1 to RR10](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-reports)),
[challenges](milestone-2-challenges.md) (C1 to C4, W29 to W32) and
[a case built by an agent](agent-authoring.md). Some of its decisions amend
decisions recorded there; each says which.

## The need

Asked by the product owner on 6 December 2026, after using the application
with an agent over MCP. An agent writes a sound argument quickly, and the
user accepts most of it quickly. What the user gains most from is what
comes after: challenging the claims, and judging whether each is true and
its support enough. Before agents this was slow, and seldom done well. Now
a case can be written from a hazard analysis in minutes and challenged at
once, and the challenges become the list of work.

Three things are in the way today:

- **An agent challenges while it builds.** It adds counter goals among its
  proposals, in the same breath as the argument they challenge. The writer
  of an argument is the one least able to doubt it, and a diagram half
  built is filled with doubts not yet judged.
- **A doubt has one place to go: the case.** A counter goal (W31) is part
  of the argument, proposed, accepted and then drawn. Most doubts are
  settled in minutes, by a fix or by saying why they do not hold; only
  those left belong in the argument.
- **A finding ends one way.** It is open, then resolved with a note (FI1).
  Whether the doubt held, did not hold, or was accepted as it is cannot be
  told apart, counted or reported.

This is support for a person, not automation: every finding is judged by
the user, and nothing an agent files changes the case (RA5, RA10). It must
serve a user who trusts an agent little, and one who asks more than an
agent can give.

## The outcome

1. **The case is written first**, top-down and bottom-up as GSN describes,
   by the user or by their agent in proposals. The agent challenges nothing
   while it builds; what it doubts it leaves undeveloped.
2. **The user asks for a challenge**: of an element, a branch or the whole
   case, as they ask for a review. Their agent, in a context that has not
   seen the argument being written, works through each node: could the
   claim be false, does the reasoning follow, does the evidence show what
   is claimed, is everything in the sources argued. Each doubt is filed as
   a finding that says what kind it is, what is doubted and what would
   settle it.
3. **The user works through the findings.** Each ends one of three ways:
   **fixed** (the case is changed), **refuted** (it does not hold, and
   why), or **recorded** (it holds and stays: a counter goal in the case,
   so the argument itself shows the known issue).
4. **The findings are taken out**, as a table for a report, a meeting or a
   presentation: all of them, or those still open, or those recorded.

### Done when

1. A challenge is asked for as a review is, and an agent reads the request
   and what to do with it.
2. A finding says which kind of doubt it is; an agent's is checked, and a
   node challenged with nothing found is marked so.
3. A finding is resolved as fixed, refuted or recorded; a refutation has a
   reason; recording makes the counter goal and names it.
4. The Review tab lists the challenges and counts them by outcome; a
   request shows how far it has come.
5. What the list shows is exported as Markdown and as CSV.
6. When an agent may challenge is a setting, held by the core.
7. A real client builds a case from a hazard analysis and then challenges
   it, with defects planted in it, written up as the earlier trials were.
8. It works in the desktop and the web application, in English and
   Japanese.

### Out of scope

| Left out | Why |
|---|---|
| An agent resolving, refuting or recording a finding | The user judges every finding (RA10) |
| A measure of confidence (a count of doubts eliminated, a probability) | The literature does not agree on one ([Graydon and Holloway, 2016](https://ntrs.nasa.gov/api/citations/20160006526/downloads/20160006526.pdf)); the counts by outcome are shown and no figure is made of them |
| A severity or priority | As FI's "left out": SCCG publishes none and a model's was meaningless |
| Several agents' findings compared or merged | Consensus review is out of scope of milestones 4 and 5; reopened if the trial shows many duplicates |
| A finding on a line | As FI's "left out". Doubt about reasoning is filed on the Strategy, or on the Goal where there is none |
| The defeated decorator | [Defeat](milestone-2-challenges.md#defeat-decided) (G5 to G8); CR8 says what waits on it |
| Reading source documents in the application | The agent reads them with its own tools (AU9) |

## What we learned before deciding

Read on 6 December 2026.

**The published approaches.**

- **Eliminative argumentation** (Goodenough, Weinstock and Klein, SEI,
  [2012](https://apps.dtic.mil/sti/pdfs/ADA586021.pdf) and
  [2015](https://www.sei.cmu.edu/library/eliminative-argumentation-a-basis-for-arguing-confidence-in-system-properties/)):
  confidence in a claim comes from the doubts found and eliminated, not
  from the support gathered. A doubt is a *defeater*, of three kinds:
  **rebutting** (the claim is false), **undercutting** (the reasoning does
  not follow) and **undermining** (the evidence is not what it seems).
- **Assurance 2.0** (Bloomfield and Rushby,
  [the manifesto](https://arxiv.org/abs/2004.10474),
  [confidence](https://arxiv.org/abs/2205.04522),
  [defeaters](https://arxiv.org/abs/2405.15800)): the search for defeaters,
  and their own defeat, is to be systematic and kept as part of the case.
  Confidence is judged from the positive argument, from the doubts explored
  and resolved, and from the **residual doubts** left and accepted.
- **Assurance deficits** (Hawkins, Kelly, Knight and Graydon,
  [2011](https://www-users.york.ac.uk/~rdh2/papers/HawkinsSSS11.pdf); the
  [Assuring Autonomy guidance](https://york.ac.uk/assuring-autonomy/guidance/body-of-knowledge/deviations/3-2/3-2-2)):
  there are always gaps in what is known, and each is handled by
  mitigation, by new information, or as an accepted risk.
- **A model finding defeaters**:
  [CoDefeater](https://arxiv.org/abs/2407.13717) (2024) found a model could
  give known and unforeseen defeaters on two real cases, as support for an
  analyst; the York University study with GPT-4 Turbo
  ([2024](https://www.arxiv.org/abs/2401.17991)) rated them moderate; a
  [later paper](https://arxiv.org/pdf/2607.06039) scores a generated
  defeater on what the flaw is, where it applies and why it matters. All
  used earlier models, and none made the round a tool's main way of
  working.

**SCCG 0.11.0 has the guidelines already.**

- **SU.1**, "Identify and address plausible challenges to claims,
  reasoning, and evidence", is in the claim, strategy and evidence review
  profiles: the three places the three kinds of defeater are aimed at. Its
  review prompts are the challenger's questions ("What could invalidate
  this claim or reasoning step?", "Could this evidence be incomplete,
  misleading, or outside the supported scope?"), and its repair is to
  "raise the plausible challenge as an explicit challenge element and
  resolve it".
- **SU.11**, "Make plausible reviewer challenges explicit and resolve
  them": "The resolution may reject the challenge, narrow or revise the
  original claim, add supporting evidence, introduce assumptions and
  monitoring, or leave a visible open issue if the matter is not yet
  resolved." Its rationale: "A credible safety case should not leave
  plausible challenges only in review comments or reviewer intuition."
- **LF.7**, "Avoid cherry-picking and ignoring counter-evidence".

So a challenge finding cites a guideline as every finding does (RA3, FI3),
and the SCCG review of a node already asks SU.1's questions as one
guideline among its profile's. What the round adds is the method: after the
case is written, by someone who did not write it, one kind of doubt at a
time, against the sources.

**GSN v3** (the Dialectic Extension, as read for
[challenges](milestone-2-challenges.md)): a challenge is a counter goal or
counter evidence (§1:6.2.2); one not resolved leaves its target "in doubt"
(§1:6.3.8); one that is valid defeats it (§1:6.3.7).

**The application today.** A finding names one node, cites guidelines of
one pass, and is open or resolved with a note; "dismissing a finding as not
applicable" was left out on 30 November 2026. A review request (DL16) has a
scope and nodes, and its progress is read from the marks and findings since
it was asked. A mark says a pass of a node's profile found nothing (PK7):
there is none for "challenged, nothing found", and a pass's mark would say
more than a challenge looked at. The Markdown export (RR10) writes the
whole review by node. An agent's `propose` takes Add Counter Goal and Add
Counter Evidence (DL9), and nothing tells it when.

## Decisions

**Decided by the user on 6 December 2026.** CR1, CR2, CR8, CR9 and CR11
each on its own ([the questions asked](#decided-by-the-user)); the rest
accepted as a set the same day. **When**: after the GSN work and the other
tasks planned before it; nothing of it is started until then.

| | Decision | Who | Why |
|---|---|---|---|
| CR1 | **A doubt arrives as a finding**, not as a counter goal. A finding is the list of what is to be looked into; the case is changed only by what the user decides about it | Decided by the user on 6 December 2026 | Most doubts are settled quickly, and a counter goal is proposed, accepted and drawn before it can be judged |
| CR2 | **A counter goal is made from a finding** the user decides to keep in the case as a known issue (CR7) | Decided by the user on 6 December 2026 | GSN v3: a challenge not resolved leaves its target in doubt (§1:6.3.8), and the argument should show it. SU.11: "leave a visible open issue" |
| CR3 | **A challenge is asked for as a review is**: a review request (DL16) gains a `kind`, `review` or `challenge`. **Ask an agent to challenge…** is offered where Ask an agent to review… is, with the same scopes. One request is active at a time, of either kind. `review_request` (DL17) gives the kind, and the server's instructions and a prompt, `challenge_request`, say what to do with it (CR5) | Decided by the user on 6 December 2026 (accepted as a set) | The user starts where they are looking, and the agent learns what was meant (DL16). A challenge is a kind of review, with the same record, strip and marking on the diagram. Amends DL16 and DL17; the report and the recovery copy get a new version |
| CR4 | **A finding says its kind of doubt**: `doubt`, optional, one of `rebutting` (the claim may be false), `undercutting` (the reasoning may not follow, a part of the sources not argued among them) and `undermining` (the evidence may not show what is claimed). It cites its guidelines as before, SU.1 where the doubt is not raised in the argument. The problem says what is doubted; the repair says what would settle it. A finding with a `doubt` is a **challenge**. A person may give it when filing; an agent filing under a challenge request must (a new code) | Decided by the user on 6 December 2026 (accepted as a set) | The three kinds are the literature's, and SU.1's own question ("Is the challenge really against the claim, the reasoning, the evidence…"). They say where to look for the answer. No fourth kind for coverage: a hazard not argued is a doubt about the decomposition. Amends FI1; a finding with no `doubt` is as it was |
| CR5 | **The method** is given to an agent as prompts beside `review_node` and `review_case` (MF11): `challenge_node` and `challenge_request`. For each node with a profile that has SU.1: read the node with what is under it and its context; take one kind of doubt at a time; for evidence, read the file cited where it can be reached; for a decomposition, compare it with the sources the user named; file one finding for each doubt that a reviewer could reasonably hold, saying what, where and why it matters, and what would settle it; mark the node when nothing is found (CR6). It says to challenge in a context that has not seen the case being written, and not to propose a counter goal. The plugin (RA17) runs it in a fresh agent | Decided by the user on 6 December 2026 (accepted as a set) | SCCG's review method is its passes; this is SU.1 applied on its own. RA17 already asks for "a reviewer that has not seen the author's reasoning". The server cannot check what a client has seen: the method and the plugin are what make it so |
| CR6 | **Challenged, nothing found**: a mark of its own, by node, beside the pass marks (PK7), filed by `mark_nothing_found` with `challenge` in place of a pass. A node of a challenge request is **checked** when it has this mark or a challenge filed since the request. It goes stale as a mark does | Decided by the user on 6 December 2026 (accepted as a set) | A pass's mark says its guidelines were all looked at; a challenge looks at one. "Nothing found" means something only against what was looked at (RT3) |
| CR7 | **A challenge ends one of three ways.** Resolving a finding with a `doubt` asks which: **Fixed** (the case was changed; a proposal that answers the finding and is accepted resolves it so, as now), **Refuted** (it does not hold; the note is required) or **Recorded in the case**. Recording makes a counter goal on the finding's node (W31), or on the first line into a Strategy (W29), its statement the finding's problem for the user to edit, as one undo step, and the finding names the counter goal. A recorded finding whose counter goal is no longer in the case is shown open again, worked out at each revision as stale is (FI4). A finding with no `doubt` is resolved as before | Decided by the user on 6 December 2026 (accepted as a set) | SU.11's resolutions, and the three of the assurance deficit guidance. A refutation without a reason is a doubt set aside, not eliminated. Derived, so Undo cannot leave a finding recorded with nothing in the case (FI6). Amends FI1, and the decision of 30 November 2026 that left dismissal out: a refutation is a judgement that is kept and counted, not a dismissal |
| CR8 | **A refuted challenge stays in the review**, with its reason, and in the report and the exports. Once [Defeat](milestone-2-challenges.md#defeat-decided) is built (G6), refuting offers **Also record in the case**: the counter goal, and the challenge line marked defeated. Until then a refutation worth showing in the argument is recorded by hand | Decided by the user on 6 December 2026 (Q1) | SU.11 asks that a challenge be resolved "visibly in the safety case", and eliminative argumentation counts the doubts eliminated as the grounds of confidence. But every refuted doubt drawn would bury the argument: the user chooses which are worth it |
| CR9 | **The findings are taken out.** **Export Findings…** writes what the Review tab's list shows, with its filters, as Markdown (a table, and each finding in full under it) and as CSV: the id, the element's identifier and statement, the kind of doubt, the guidelines, the problem, what would settle it, the outcome with its note, who filed it and when. Made by the interface, in its language (RR10); the reviewer's text escaped, and a CSV cell that begins with `=`, `+`, `-` or `@` written so that a spreadsheet does not run it | Decided by the user on 6 December 2026, the formats with Q3 | For a report, a meeting or a presentation, where it is decided what is addressed. RR10 writes the whole review by node; this is a table of what was asked for. CSV injection is OWASP's; a finding's text is an agent's or a file's |
| CR10 | **The Review tab**: a filter **Challenges** beside Findings and From agents (RT1), which lists the findings with a `doubt` and counts those open; with Show done, those done are grouped as fixed, refuted and recorded, each with its count. The View menu orders by kind of doubt as it does by element and by guideline. A challenge request's strip says "Challenge request R3 · Goal G1 and the 12 under it · 7 of 13 challenged · 9 open" | Decided by the user on 6 December 2026 (accepted as a set) | One list that answers "what do I need to decide?" (RT1); a kind is a filter, not a place. The counts by outcome are what Assurance 2.0 reads confidence from, shown and not summed |
| CR11 | **When an agent may challenge** is a setting in the Agents (MCP) dialog, kept per user as that dialog's setting is (DL14): **When I ask** (the default), **While it builds** or **Never**. With *When I ask*, an agent's finding with a `doubt` is taken only under an active challenge request, on a node of it, and an agent's `propose` with Add Counter Goal or Add Counter Evidence is refused (a new code each, with its meaning for the agent, MF15). With *While it builds*, both are taken at any time, as today. With *Never*, neither is. A person's are never refused | Decided by the user on 6 December 2026 (Q2) | Decided by the user on 6 December 2026 that there are options, "so that the user can choose and that we ourselves can try out what works best". Held by the core, since a method an agent is only told is one it may not follow. The trial (CR13) compares the first two |
| CR12 | **The build method** is the prompt AU12 leaves to be written, `build_case`: GSN's method for writing an argument top-down and bottom-up, read from GSN v3 and cited when it is written (with the `gsn-expert` skill, not from memory); a proposal for each piece (AU1); and no counter goal or challenge: a claim the agent cannot support is left undeveloped, and a doubt is left for the challenge round. This holds at every setting of CR11: with *While it builds*, it is another agent, in a context that has not seen the argument written, that challenges while the build goes on, never the builder | Decided by the user on 6 December 2026 (accepted as a set); at every setting, decided by the user on 10 December 2026 | The writer does not challenge its own argument. An undeveloped goal is GSN's way to say support is still to come |
| CR13 | **The trial**: the authoring trial's fixture (AU12), with a hazard analysis among its files. A case is built from it; then **defects are planted** in a copy: a hazard left out of a decomposition, evidence that tests another configuration, a claim stronger than its evidence, an assumption not stated, about ten in all, written down first. A fresh client challenges the whole case. Measured: the planted defects found; the other findings, each judged by the user as real, refuted or a duplicate; what/where/why given by each; turns, time and cost; and the same again with the setting at *While it builds*, a fresh client challenging while the case is still being built (CR12), to compare | Decided by the user on 6 December 2026 (accepted as a set) | Planted defects give a figure for what is missed, which findings alone cannot. A real client in the real window, as the earlier trials (step 2's, AU12). No model is called in CI (RA1) |
| CR14 | **Nothing an agent files is taken as true.** A challenge is shown as a finding from the agent, marked new (RT8), and stays open until the user ends it; no count or status calls a case challenged "enough" | Decided by the user on 6 December 2026 (accepted as a set) | Support, not automation. A round that finds nothing has not shown there is nothing to find |

### The codes

Numbered when built, each with its English meaning in `af_agent::meanings`
(MF15).

| When |
|---|
| A finding filed under a challenge request with no kind of doubt (CR4) |
| An agent's finding with a kind of doubt while no challenge request is active, or on a node not of it, with the setting at When I ask; or at any time with Never (CR11) |
| An agent's `propose` with Add Counter Goal or Add Counter Evidence, with the setting at When I ask or Never (CR11) |
| A challenge resolved as refuted with no note (CR7) |
| A finding recorded whose node cannot be challenged (W29), with W29's code as its argument (CR7) |
| The mark of CR6 on a node whose profile has no SU.1, or with an open challenge on it |

## The pieces

| Piece | Where |
|---|---|
| A request's kind; a finding's `doubt` and outcome; the mark of CR6; the report's and the recovery copy's next version | `af-review` |
| Recording: the counter goal made from a finding, as one undo step | `af-session`, `af-api` (W31's command, and the finding's change with it) |
| The setting, the checks of CR4 and CR11, `review_request`'s kind, the prompts, the instructions, the meanings | `af-agent`, `af-api`, `af-mcp` |
| Ask an agent to challenge…, the strip, the Challenges filter and its groups, the three ways to resolve, the setting in the dialog, Export Findings…, both languages | `ui/` |
| The method as a skill, run in a fresh agent | the Claude Code plugin (milestone 5, step 4) |
| The fixture's hazard analysis, the planted defects and the trial's script | `testdata/authoring/`, `ui/scripts/` |

## The goals

- [x] **G1.** In the core: a request's kind, a finding's `doubt`, the mark
      of CR6, and the three outcomes with their checks; the report's and
      the recovery copy's new version, earlier ones still read; fixtures
      for each. Built on 9 December 2026: the codes are AF-REVIEW-045 (an
      agent's finding with no doubt under a challenge request), 046 (refuted
      with no note), 047 (recorded on a node that cannot be challenged, the
      rule's code its argument), 048 (the mark on a profile without SU.1),
      049 (the mark while a challenge is open), 050 (a challenge resolved as
      a finding with no doubt is, or the other way round) and 051 (recorded
      again while its counter goal is there); the report is version 10, the
      recovery copy version 13; `af-api` has the calls G3's interface
      makes (`ask_challenge`, `file_challenge`, `resolve_challenge`,
      `mark_challenged`, `record_challenge`).
- [x] **G2.** For an agent: the setting and its two refusals,
      `review_request`'s kind, `file_finding` and `mark_nothing_found` for
      a challenge, the prompts `challenge_node` and `challenge_request`,
      the instructions and the meanings; a scripted client in the tests.
      Built on 10 December 2026 (ARCHITECTURE MF21): the refusals are
      AF-MCP-029 (an agent's challenge, or its node marked as challenged,
      that the setting does not take) and AF-MCP-030 (an agent's counter
      goal or counter evidence in a proposal); the setting is held by the
      core, kept by the page and handed to both shells, and on a file given
      to af-mcp as `--challenges`; its control in the Agents dialog is
      G3's. The plugin carries the method as the `challenge` skill and a
      `challenger` agent per node. A recorded challenge whose counter goal
      is gone is open for an agent too, and cited as open.
- [x] **G3.** The interface: Ask an agent to challenge…, the strip, the
      Challenges filter with its groups and counts, resolving as fixed,
      refuted or recorded, and the setting; both languages, browser tests.
      Built on 10 December 2026 (ARCHITECTURE FI14 and the `ui/` row): a
      challenge request counts only the nodes whose profile has SU.1, and
      leaves what a review counts as checked as it was; its open count is
      of the challenges open on its nodes, whenever filed. A node marked as
      challenged with nothing found keeps its mark beside a challenge shown
      open again, which counts among those open (G1's question). A person
      gives a kind of doubt in the finding dialog, which cites SU.1 where
      nothing else is chosen.
- [x] **G4.** Export Findings…, Markdown and CSV, of what the list shows.
      Built on 10 December 2026 (the `ui/` row of ARCHITECTURE): the
      Review tab's Export menu writes the findings listed, in the list's
      order and groups, with what it shows; an amended finding with its
      earlier text, a withdrawn one only while the list shows what is done;
      a CSV cell that begins with `=`, `+`, `-`, `@`, a tab or a carriage
      return written after a `'`, and a byte order mark first, so a
      spreadsheet reads it as UTF-8. Export Review as Markdown… says a
      challenge's kind of doubt and how it ended too.
- [x] **G5.** `build_case` (CR12), with the authoring plan's G6.
      Built on 10 December 2026 (ARCHITECTURE MF11): a prompt beside
      `review_case`, with no arguments, named by the server's instructions.
      Its method is GSN v3 Part 2's, read from the standard and cited by
      section: top-down by the six steps (2:3.1.1; the top goal 2:3.2.1,
      its context 2:3.3, the strategy 2:3.4 and 2:5.2.4, its context,
      assumptions and justifications 2:3.5, its goals 2:3.6, the Solution
      under an evidence assertion 2:3.7.3, 2:3.7.4 and 2:3.7.6) and
      bottom-up from the evidence (2:4.1.2; 2:4.3.1, 2:4.4.2, 2:4.4.4,
      2:4.7, 2:4.8); one claim to a goal (2:5.2.1, 2:5.2.2, 2:5.3), scoped to
      what its evidence covers (2:3.8.1, 2:4.9.1); a Solution under a Goal
      only (Table 1:2-2). A claim the files give no evidence for is an
      undeveloped goal (Table 1:2-1), saying in why what it waits on. From
      the authoring trial (AU12): the top goal with its context and
      strategy first, then a goal with its evidence to a proposal, about
      ten changes at most; why naming the reports by identifier, issue and
      date; a Solution connected rather than added again, with its file's
      path as its location and the report's issue and date; local names;
      the next piece built on the last with `after`; `review_changes` and a
      rejection's note answered. It proposes no counter goal or counter
      evidence and files no finding on what it builds, whatever the
      setting: a doubt is left for the round. No code is new. The plugin
      carries no skill for it: af-mcp serves the prompt to any client.
- [ ] **G6.** The trial (CR13), written up here, and the setting's default
      confirmed or changed by what it shows.
      **Prepared** on 10 December 2026, not yet run ([below](#the-trial-prepared)).
- [ ] **G7.** Also record in the case, for a refuted challenge (CR8), once
      Defeat's G6 is built.

G1 to G4 need nothing that is not built. G5 and G6 wait on the authoring
plan's G2, G3 and G6. The web application gets all of it with the web link
(milestone 5, step 3).

### The trial, prepared

What CR13 needs is in place; no model has been called, and the paid run
waits for the maintainer.

- **The hazard analysis** is the fixture's hazard log,
  `testdata/authoring/hazard-log.txt`: four hazards, each with its causes,
  severity, mitigation, evidence and status. Nothing new was written for it.
- **No built case was kept** by the authoring trial (its runs kept
  transcripts and screenshots, not the case), so the trial builds one first,
  with `build_case`.
- **The planted defects**, written before anything was planted:
  `testdata/authoring/challenge-trial/planted-defects.md` in words and
  `planted-defects.json` as the script plants and scores them. Ten, of the
  kinds CR13 names and others in their spirit, each with the node, what is
  changed, its kind of doubt (CR4) and what a challenger should say; and
  two spares for a defect the built case gives no node for. The folder is
  the answer key: neither script copies it where a client reads.
- **The script**, `ui/scripts/challenge-trial.mjs`, modelled on the
  authoring trial's and driving the release application as it does, in
  stages, each to a folder of its own: `build` (a fresh client builds the
  case with `build_case` at *When I ask*, the user deciding each proposal by
  the authoring trial's rules; saved as `built.sacm`), `plant` (the defects
  found in the built case by kind, words and place, proposed by a scripted
  af-mcp session and accepted, then each kind's identifiers renumbered so
  that no removal leaves a hole; saved as `planted.sacm`, the review left
  behind), `challenge` (the planted case opened, **Ask an agent to
  challenge…** on the top goal and everything under it, and a fresh client
  with the plugin's `challenge` skill asked to challenge the request, the
  hazard log and the operator's requirements named as its sources),
  `while` (a new case at *While it builds*: a fresh client builds it while
  fresh clients with the `challenge` skill challenge the nodes accepted so
  far, round after round, and once more when it has ended; nothing is
  planted) and `score` (each finding against the key, by node and words,
  for the maintainer to confirm, and every other finding listed to judge as
  real, refuted or a duplicate, with `--judged` taking the judgements). Each
  session's turns, time and cost (the CLI's usage) and the refusals met are
  recorded. `ui/scripts/challenge-score.mjs` plants and scores, with no
  I/O, and `challenge-score.test.mjs` tests it and keeps the key's two
  forms as one.

To run it, on Windows with Claude Code signed in to the subscription:

```bash
pnpm --dir ui exec vite build --mode e2e --outDir dist
cargo build -p af-desktop --release --features custom-protocol,test-variables
cargo build -p af-mcp && cargo xtask distribution target/debug/af-mcp
node ui/scripts/challenge-trial.mjs <out-dir> --dry-run   # no model: scripted clients, and the checks
node ui/scripts/challenge-trial.mjs <out-dir>             # build, plant, challenge, while, score
node ui/scripts/challenge-trial.mjs <out-dir> score --judged <judgements.json>
```

A stage runs alone when named (`build`, `plant`, ...). From the authoring
trial and the live review, a real run is expected to cost about $15 to $20,
notional on the subscription, and take about an hour: about $3 and 15
minutes for each build, and about $0.25 and half a minute a node for a
fresh challenger, some twenty nodes for each round of the whole case.

## Decided by the user

Asked as questions on 6 December 2026; the answer to each is (a).

- **Q1. A refuted challenge (CR8).** **(a)** Kept in the review and its
  exports; recording it in the case is offered once Defeat is built, and
  chosen each time. (b) Always recorded in the case, as SU.11 reads most
  strictly. (c) Never in the case.
- **Q2. The setting (CR11).** **(a)** Three choices, *When I ask* the
  default, held by the core. (b) The same, held only by the method the
  agent is given. (c) No setting: always when asked.
- **Q3. What Export Findings… writes (CR9).** **(a)** Markdown and CSV.
  (b) Markdown only. (c) Also a page of slides or a document.
- **Q4. When.** **(a)** G1 to G4 for 1.0, the trial after the authoring
  trial. (b) The same, ahead of the work queued. (c) All of it after 1.0.
  The user added the same day that it waits its turn: it is built when the
  GSN work and the other planned tasks are done.

## Open questions

For the step pages and the trial:

- **The sources a challenge was made against.** Whether a challenge
  request names the files the agent is to compare the case with (the
  hazard analysis), kept with the request, or the user names them in the
  chat. The authoring plan asks the same of a proposal.
- **Duplicates.** A second round will find again what the first found and
  the user refuted. Whether the agent is given the refuted challenges of a
  node, so that it does not file them again, and whether that biases it
  against a doubt that deserves a second look.
- **One agent for each kind of doubt**, as SCCG's passes are one reviewer
  each (RA17), or one agent for all three. The trial compares cost against
  what is found.
- **A person's round.** The method serves a person as it does an agent; it
  is written for the agent first. Whether the application should lead a
  person through it, node by node, is asked after the trial.
- **SCCG.** Whether the kinds of doubt and the planted-defect trial belong
  in SCCG itself, as a review profile or a pass of their own, is raised
  there once the trial has shown what works.
