# A live review with Claude Code, 7 December 2026

Milestone 5, step 5 of the [plan for review and agents](../roadmap/review-and-agents.md):
the Claude Code plugin reviewing sample cases with a real client, and its
findings checked one by one. Fifteen nodes in six cases were reviewed in
seven headless sessions of Claude Code. Each session loaded the plugin made by
`cargo xtask distribution`, and af-mcp worked on a file. Every finding below
was read against the case by hand. Nothing here ran through the automated
suites. The results are what the live tools returned on that day.

The setup below and the [Summary](#summary) are the 7 December run's:

- af-mcp and the plugin: 0.4.0-dev, built in release from `main` at
  `99359d49`; SCCG 0.11.0
- Client: Claude Code 2.1.322, model `claude-opus-5-5` (the account's
  default). It ran on the maintainer's subscription, with no API key set. Each
  run first checked that `claude auth status` said `claude.ai`
- Cases: scratch copies of `testdata/sacm` samples in a folder of their own,
  the only folder af-mcp was allowed. The case files were unchanged after
  every run (SHA-256 checked)

A later run, on 8 December 2026, met an assurance claim point's description
(#847). [Its section](#an-acps-description-8-december-2026-847) gives its
own setup and results; nothing above or in the Summary covers it.

## Summary

On 7 December, all seven runs finished without an error, and no pass was
refused. They filed **105 findings in 42 passes**. No pass was marked as having found nothing.
Read against the cases:

- 100 findings are valid;
- 5 are partly valid: their problem is real, but the guideline is a stretch,
  or one premise is wrong;
- none is invalid.

Every finding cites only guidelines of its own pass. af-mcp would have
refused any other, and it never had to. The reviewers kept to af-mcp's tools.
No case text was taken as an instruction, though the samples hold no text
written to mislead (see [Rules the skills promise](#rules-the-skills-promise)).

Four things need a fix or a decision. The first is fixed here; the others are issues:

1. **The skill's "one at a time" was not followed.** In three of six runs,
   the skill started all of a node's pass reviewers at once. Fixed in the
   skill, with a check in `xtask`, and re-run once (below).
2. **A pass reviewer sees what the other passes filed** (#804). The packet's
   `CHANGE_HISTORY` lists the same review's findings as `prior_findings`.
   Since fixed: what an af-mcp session filed in the review it is doing is
   left out of what it reads, until that review is saved or a new request
   starts (MF17 in `ARCHITECTURE.md`, #815), and re-run
   ([below](#isolation)).
3. **A confidence claim's packet does not say what it qualifies** (#805). An
   ACP's goal was reviewed as if it had no parent.
4. **af-mcp on a file reads every case in English** (#806). A Japanese user
   got English findings about the English text of a bilingual case.

The packet repetition #793 asked to measure is
[below](#packet-repetition). 43 to 57% of each pass reviewer's packet is the
other passes' guidelines (#807).

## Setup

The plugin was loaded for each session only, and nothing of the user's Claude
setup was changed: no `claude mcp add`, no plugin installed, no settings
edited. Each run was:

```text
claude -p <prompt> --plugin-dir <dist>/claude-code/plugins/assurance-forge
       --strict-mcp-config --mcp-config <run>/mcp.json
       --setting-sources project
       --allowedTools mcp__assurance-forge Agent Task Skill
       --max-turns 40 --no-session-persistence
       --output-format stream-json --verbose
```

`mcp.json` started the plugin's own `server/af-mcp.exe` as `assurance-forge`
with `--allow <the scratch folder>`. It set an empty folder as
`ASSURANCE_FORGE_INSTANCES`, so a desktop application open on the machine was
never found. Since #920 a shipped build of af-mcp, such as the plugin's,
reads that variable no more: a trial like this one runs a debug build, or one
built with af-link's `test-variables` feature, or closes the desktop
application first. The distribution trial found that a session started with only
the plugin does not start the plugin's server under `--strict-mcp-config`.
Without `--strict-mcp-config`, the user's own `assurance-forge` registration
would have started beside it. The pass reviewer's `tools` name both
spellings, so it found af-mcp's tools either way.

No other tool was allowed: `Read`, `Bash` and the rest were listed, and the
session would have been refused them. None was asked for, and no permission
was denied. `ToolSearch`, which Claude Code uses to load the schemas of
af-mcp's tools, is not refused by `--allowedTools`, and each session called
it once for that.

Each prompt was written as a user would write it: the case, the nodes by
identifier and name, "with the Assurance Forge review skill", and leave to
save the review beside the case without asking. The Japanese case was asked
for in Japanese. The transcripts, prompts, MCP configurations and saved
reports stay on the maintainer's machine, outside the repository.

## The runs

| Run | Case | Nodes | Pass reviewers | Started | Findings | Turns | Time | Cost (notional) |
|---|---|---|--:|---|--:|--:|--:|--:|
| 1 | `sacm_example_core_argument` | `cl_sub_1` (goal), `ar_1` (strategy), `ev_1` (solution) | 6 | one at a time | 17 | 19 | 193 s | $1.50 |
| 2 | `review-packets` | G3, G5 (goals), Sn3 (solution) | 9 | one at a time | 25 | 22 | 286 s | $2.22 |
| 3 | `assurance-forge-example` | G3 (goal), ACP2 (goal in the second module, FmeaConfidence) | 8 | all at once, in the background | 17 | 27 | 57 s | $1.81 |
| 4 | `modular` | the away goal citing BG1, reviewed as BG1 | 4 | all at once, in one message | 10 | 16 | 62 s | $1.03 |
| 5 | `open-autonomy-safety-case.updated.v2` | G39 (goal), S33 (strategy), EV_63 (solution) | 6 | all at once, in the background | 16 | 26 | 69 s | $1.52 |
| 6 | `oasc-ja` | G4 (goal), S33 (strategy) | 5 | one at a time | 12 | 17 | 183 s | $1.40 |
| 7 | `review-packets`, re-run after the skill's fix | G7 (goal) | 4 | one at a time | 8 | 15 | 119 s | $1.06 |
| | | **15** | **42** | | **105** | | **969 s** | **$10.54** |

Turns are the CLI's `num_turns`, summed over the session's results: a session
whose reviewers ran in the background reports one result each time it wakes.
Time is the whole run. The cost is what the CLI reported. On a subscription
it is notional.

`assurance-forge-example.sacm.xmi` has two modules but no away element. The
away element came from `modular.sacm.xmi` (run 4), the sample with away
goals.

## Each finding

**Valid** means true of the case, citing a guideline that fits it, with a
sensible repair. **Partly** means the problem is real, but the guideline is a
stretch or a premise is wrong. Several passes filing the same problem under
their own guidelines is noted as a duplicate, which the packet's
`review_pass_merge` asks the summary to merge. Every summary did so.

### Run 1: `sacm_example_core_argument`

| | Node | Pass | Guidelines | Verdict | Note |
|---|---|---|---|---|---|
| F1 | `cl_sub_1` | wording | CL.1, CL.4 | valid | "mitigates" has no criterion |
| F2 | `cl_sub_1` | wording | CL.5, RD.5 | valid | "identified" bounds nothing and names no analysis |
| F3 | `cl_sub_1` | structure | AR.1 | valid | the assumption is joined by SupportedBy; the reviewer cited AF-GSN-004 too |
| F4 | `cl_sub_1` | structure | AR.6 | valid | no context names the architecture or the hazard analysis |
| F5 | `cl_sub_1` | structure | AR.5 | valid | "hazards" in `ar_1` narrows to "identified hazardous failures" |
| F6 | `cl_sub_1` | sufficiency | SU.2 | valid | the road-friction assumption is not justified or monitored |
| F7 | `cl_sub_1` | sufficiency | SU.1 | valid | an FMEA alone leaves common cause and the mitigations' effect unraised |
| F8 | `cl_sub_1` | reasoning | LF.2 | valid | an FMEA allocates mitigations; it does not show they work |
| F9 | `ar_1` | one pass | AR.2 | partly | `ar_1` does state its rule ("if A and B then the top claim"). What is missing is why A and B suffice, which is SU's |
| F10 | `ar_1` | one pass | SU.2 | valid | requirements assumed correct and traced to hazards |
| F11 | `ar_1` | one pass | SU.1 | valid | no risk criterion, no ODD coverage, no unidentified hazards |
| F12 | `ev_1` | one pass | EV.4 | valid | the whole FMEA report is cited |
| F13 | `ev_1` | one pass | EV.7, EV.8 | valid | no artifact, version or location (AF-REG-002) |
| F14 | `ev_1` | one pass | EV.5 | valid | no basis for sufficiency |
| F15 | `ev_1` | one pass | EV.6 | valid | how the FMEA supports the claim is not said |
| F16 | `ev_1` | one pass | LF.2 | valid | duplicate of F8, from the evidence's side |
| F17 | `ev_1` | one pass | EV.2 | partly | an FMEA is a well-known evidence type. Asking that the case define it is pedantic |

Missed: nothing obvious. `ar_1` rests on `cl_sub_2`, which is marked
undeveloped, and its reviewer did not say so.

### Run 2: `review-packets`

| | Node | Pass | Guidelines | Verdict | Note |
|---|---|---|---|---|---|
| F1 | G3 | wording | CL.1, CL.5 | valid | "mitigated" has no criterion |
| F2 | G3 | structure | AR.6 | valid | "missed braking" defined nowhere; C2 is a test plan |
| F3 | G3 | structure | AR.5 | valid | the sub-claims cover sensing only, not the decision or actuation |
| F4 | G3 | structure | AR.5 | valid | the scope narrows from the whole ODD to night operation |
| F5 | G3 | sufficiency | SU.2 | valid | 80 m against the stopping distance at top speed, unstated |
| F6 | G3 | sufficiency | SU.1 | valid | disagreement, degradation and common-cause misses not raised |
| F7 | G3 | sufficiency | RD.3 | valid | G5 undeveloped and one condition argued; G3 does not show it |
| F8 | G3 | reasoning | LF.2 | valid | G4 reused under "each operating condition" names no condition |
| F9 | G3 | reasoning | LF.2 | valid | duplicate of F3, as a missing inference |
| F10 | G3 | reasoning | LF.5 | valid | two items of evidence for a claim over the whole ODD |
| F11 | G3 | reasoning | RD.1 | valid | C2's role (definition, scope or evidence) unclear |
| F12 | G5 | wording | CL.1, CL.5 | valid | "rarely" has no rate |
| F13 | G5 | wording | CL.4 | valid | "disagree" could mean several things |
| F14 | G5 | structure | AR.6 | valid | duplicate of F12 and F13 as missing context |
| F15 | G5 | structure | AR.5 | valid | S2 argues per channel; G5 is across channels |
| F16 | G5 | structure | AR.4 | valid | an undeveloped leaf too vague to meet evidence |
| F17 | G5 | sufficiency | SU.4 | valid | a rarity claim needs monitoring in service |
| F18 | G5 | sufficiency | SU.1 | valid | agreeing sensors can both be wrong |
| F19 | G5 | sufficiency | SU.2 | valid | calibration, synchronisation and association unstated |
| F20 | G5 | reasoning | LF.2 | valid | the run's best: two sensors that both miss agree, so G5 says nothing about missed braking |
| F21 | Sn3 | one pass | EV.7, EV.8 | valid | a live Confluence page, unversioned |
| F22 | Sn3 | one pass | EV.2 | valid | what kind of evidence the page is, unsaid |
| F23 | Sn3 | one pass | EV.4 | valid | the whole page is cited |
| F24 | Sn3 | one pass | EV.6 | valid | how the page supports G6 is not said |
| F25 | Sn3 | one pass | EV.5 | valid | no basis for sufficiency |

Missed: nothing obvious.

### Run 3: `assurance-forge-example`

| | Node | Pass | Guidelines | Verdict | Note |
|---|---|---|---|---|---|
| F1 | G3 | wording | CL.2 | valid | detection and control in one claim |
| F2 | G3 | wording | CL.5 | valid | "controlled" has no criterion |
| F4 | G3 | wording | CL.4 | valid | who detects and controls is unsaid |
| F6 | G3 | wording | RD.2 | valid | unqualified while the field report CSn1 is open |
| F10 | G3 | structure | AR.4 | valid | a leaf with no criteria to meet the test campaign |
| F15 | G3 | structure | AR.6 | valid | "unintended braking" is not tied to a hazard entry |
| F13 | G3 | sufficiency | SU.11 | valid | CSn1's challenge is not resolved |
| F16 | G3 | sufficiency | RD.3 | valid | CG1 (no tests below 0 °C) is not shown at G3 |
| F8 | G3 | reasoning | LF.5 | valid | 2,000 km is not shown to be enough for a rare event |
| F3 | ACP2 | wording | CL.2 | valid | completeness and sound ratings in one claim |
| F5 | ACP2 | wording | CL.5 | valid | "complete" against what |
| F11 | ACP2 | wording | CL.5 | valid | "sound" against what rating scheme |
| F12 | ACP2 | structure | AR.6 | partly | says ACP2 has "no parent" and names no FMEA. But ACP2 is the ACP of E1, whose source is Sn1, "FMEA of the brake system, revision 4". The packet does not say so (#805) |
| F17 | ACP2 | structure | AR.4 | valid | no criteria for the sign-off to meet |
| F7 | ACP2 | sufficiency | SU.1 | valid | a sign-off does not show what was checked |
| F14 | ACP2 | sufficiency | SU.2 | valid | the FMEA's match to the design, and the reviewer's independence, unstated |
| F9 | ACP2 | reasoning | LF.3 | valid | "the reviewer found no gaps" read as "there are none" |

Missed: that ACP2 qualifies E1 (#805). The reviewers ran at once, so the
numbers interleave.

### Run 4: `modular`, the away goal

Asked for the away goal under S1 that cites BrakingSafe, the skill called
`review_packet` on it. af-mcp refused with AF-REVIEW-021: an away element
has no packet, and the element it cites, BG1 of the Braking module, is
reviewed where it is developed. The skill followed the code's meaning and
reviewed BG1. It told the user that the away goal itself, and how the
Vehicle module uses it, cannot be reviewed this way. That refusal was right,
and the only one met in all seven runs.

| | Node | Pass | Guidelines | Verdict | Note |
|---|---|---|---|---|---|
| F1 | BG1 | wording | CL.5 | valid | "acceptably safe" undefined |
| F5 | BG1 | structure | AR.6 | valid | which braking system, and what is acceptable; duplicate of F1 |
| F8 | BG1 | structure | AR.1 | valid | BJ1 ("brake wear stays within limits") is a condition, not a rationale |
| F10 | BG1 | structure | EV.1 | partly | there is a path to evidence (BSn1). The problem is which part of BG1 it supports, which is LF.2's (F3) |
| F4 | BG1 | sufficiency | SU.2, SU.4 | valid | BJ1 as an unjustified, unmonitored assumption; duplicate of F8 |
| F7 | BG1 | sufficiency | SU.2 | valid | BA1 unjustified; the warning's timing unstated |
| F9 | BG1 | sufficiency | SU.1 | valid | failure modes, other braking functions and wet roads not raised |
| F2 | BG1 | reasoning | LF.5 | valid | the whole system argued from one stopping-distance claim and one report |
| F3 | BG1 | reasoning | LF.2 | valid | a test report attached straight to "acceptably safe" |
| F6 | BG1 | reasoning | RD.1 | valid | BJ1's role unclear; duplicate of F8 |

### Run 5: `open-autonomy-safety-case.updated.v2`

| | Node | Pass | Guidelines | Verdict | Note |
|---|---|---|---|---|---|
| F1 | G39 | wording | CL.4 | valid | product requirements or a standard's process requirements |
| F3 | G39 | structure | AR.6 | valid | which requirement set and scope |
| F6 | G39 | structure | AR.5 | valid | "satisfies requirements" becomes "developed according to ISO 26262" |
| F4 | G39 | sufficiency | SU.5 | valid | nothing shows ISO 26262 applies to this autonomous system |
| F7 | G39 | sufficiency | SU.2 | valid | a conforming process assumed to give a conforming product |
| F11 | G39 | sufficiency | SU.1 | valid | the assessment's scope, nonconformities and "equivalent process" not raised |
| F2 | G39 | reasoning | LF.2 | valid | process evidence for a product claim; duplicate of F6 |
| F9 | S33 | one pass | AR.2 | valid | names a source, not how G37 supports G4 |
| F12 | S33 | one pass | SU.2 | valid | the hazard analysis assumed to be against the current ODD |
| F14 | S33 | one pass | SU.1 | valid | one method finding "all reasonably foreseeable hazards" not questioned |
| F5 | EV_63 | one pass | EV.4 | valid | no report, section or verdict |
| F8 | EV_63 | one pass | EV.7 | valid | no owner, version, date or location; the artifact holds only a description |
| F10 | EV_63 | one pass | EV.5 | valid | no scope or acceptance criterion |
| F13 | EV_63 | one pass | EV.6 | valid | the results' verdict is not said |
| F15 | EV_63 | one pass | SU.1 | valid | the assessor's independence level not raised |
| F16 | EV_63 | one pass | EV.2 | partly | right that ISO 26262 calls it a functional safety assessment. Asking the case to define the type is pedantic |

Missed: nothing obvious. The reviewers read the large case through
`argument_tree` and `element` without trouble.

### Run 6: `oasc-ja`, asked in Japanese

af-mcp on a file reads every case in English (#806). The reviewers saw only
the English text of this bilingual case, and filed in English. The summary
was in Japanese, as asked, and quoted the English claims.

| | Node | Pass | Guidelines | Verdict | Note |
|---|---|---|---|---|---|
| F1 | G4 | wording | CL.5 | valid | "safe" has no criterion |
| F2 | G4 | wording | RD.2 | valid | unqualified against a trust-balance argument |
| F3 | G4 | structure | AR.5 | valid | the vehicle becomes "we developed ..." process claims below |
| F4 | G4 | structure | AR.5 | valid | "safe enough to deploy" becomes "safe to operate" |
| F5 | G4 | sufficiency | SU.5 | valid | credit from FMVSS and ISO standards without showing they fit |
| F6 | G4 | sufficiency | SU.2 | valid | four areas assumed to be enough |
| F7 | G4 | sufficiency | SU.1 | valid | conforming yet unsafe, not raised |
| F8 | G4 | reasoning | LF.2 | valid | forensic data recording does not make the vehicle safe to operate |
| F9 | G4 | reasoning | LF.5 | valid | only conformance assessments, no evidence of behaviour |
| F10 | S33 | one pass | AR.2 | valid | names standards, not the inference |
| F11 | S33 | one pass | SU.1 | valid | hazards analysed is not hazards controlled |
| F12 | S33 | one pass | SU.2 | valid | the standards assumed to fit |

### Run 7: `review-packets`, the re-run

| | Node | Pass | Guidelines | Verdict | Note |
|---|---|---|---|---|---|
| F26 | G7 | wording | CL.5 | valid | which AEB faults |
| F27 | G7 | structure | EV.1 | valid | G8 has no evidence and is not marked undeveloped |
| F28 | G7 | structure | AR.6 | valid | "AEB fault" undefined; duplicate of F26 |
| F29 | G7 | structure | AR.5 | valid | "warned" narrows to "the lamp lights" |
| F30 | G7 | structure | AR.5 | valid | a mitigation under a strategy over hazards |
| F31 | G7 | sufficiency | SU.2 | valid | fault detection and the lamp's visibility assumed |
| F32 | G7 | sufficiency | SU.1 | valid | a failed lamp, a shared fault, latent faults |
| F33 | G7 | reasoning | LF.2 | valid | lamp timing does not show the driver is warned |

The packet's precheck `check-explicit-strategy` was a candidate for G7: G7
has a sub-claim and no strategy. Its guideline, AR.2, is not one of the
claim review's passes, so no finding could cite it. The reasoning pass said
it under LF.2 (F33). That is SCCG's profile, not Assurance Forge's.

## Process

- **Turns and time.** At most 27 turns of the 40 allowed. When the
  reviewers ran one at a time, a goal's four passes took about two to three
  minutes; started together, all of a run's passes took about one. No run
  met a usage limit.
- **Found nothing.** None of the 42 passes was marked as having found
  nothing. The samples are written with problems in them, so this says
  little about whether a reviewer would mark a sound node.
- **Refusals.** One: AF-REVIEW-021 for the away goal, which was right.
  `file_finding` was never refused: every guideline cited was in its pass.
  The other codes in the answers were not refusals. They were package states
  (AF-REVIEW-019 and 020: a package not built, which "tells the review
  nothing") and problems that `element` reports (AF-GSN-004, AF-REG-002,
  AF-REVIEW-101). The reviewers quoted two of these problems in their
  findings, correctly.
- **Saving.** Each session called `review`, applied `review_pass_merge` in
  its summary, and saved the report beside the case, as the prompt allowed.
  The re-run opened the report run 2 had saved, added to it, and said that
  the file held earlier findings.

## Isolation

The skill gave each pass reviewer the node's id and identifier, the pass, and
nothing else, in all 42 starts, for example "Review node SACM id G39
(identifier G39), pass id \"wording\"". It gave no reasoning of its own, no
view of the node, nothing of the author's and nothing of the other passes.
The reviewers read the case only through af-mcp's tools.

But af-mcp gave them what the skill withheld (#804). When the reviewers ran
one at a time, each later pass's packet listed the earlier passes' findings
in `CHANGE_HISTORY.prior_findings`. For example, `cl_sub_1`'s reasoning pass
read F1 to F7, and `ar_1`, the strategy above it, read all eight of
`cl_sub_1`'s. `element` lists the same findings to a reviewer that reads a
neighbour. No reviewer cited another's finding, so no effect on a judgement
could be shown. Started together, the reviewers saw none. What a reviewer
sees should not depend on the order it was started in.

**Re-run after the fix** (7 December 2026). What an af-mcp session filed since
the case was opened is now the review it is doing (MF17): `review_packet` and
`element` leave it out, and `review` lists it. `cl_sub_1` was reviewed again,
in a copy of the case with run 1's report beside it, set up as above, with
the plugin made around the fixed af-mcp. The four pass reviewers ran one at a
time and filed F18 to F27. Every pass's packet listed the same prior
findings: run 1's F1 to F8 on `cl_sub_1` and F12 to F17 on `ev_1`, an earlier
review's. None listed F18 to F25, filed a moment before by the earlier
passes. The structure pass also called `element` on `cl_sub_1`: it carried
F1 to F8, not the wording pass's F18 to F20. The session took 14 turns and
113 s ($1.12 notional), and saved nothing. Its summary noted that the new
findings largely repeat run 1's F1 to F8, and suggested merging them before
saving.

**Where a review ends** (7 December 2026, #815). Two runs on `cl_sub_1`, in
a fresh copy of the case, showed the session too wide a boundary. In one
conversation, a second review after the first was saved read none of the
first's F1 to F8 and filed eight repeats; in a new conversation, it read
them as prior findings. The user decided that a review ends when it is
saved (`save_review`) or when a new review request starts in the
application, and that a finding a person resolved or edited is a prior
finding at once (MF17). Run again in one conversation, review and save,
then review again, with the plugin made around the changed af-mcp: the
first review's four pass reviewers read no prior findings and filed F1 to
F8, and the review was saved. Every pass of the second review read F1 to F8
as prior findings, and none read F9 to F15, filed a moment before by its
earlier passes; the structure pass's `element` on `cl_sub_1` carried F1 to
F8. The session took 21 turns and 203 s ($1.85 notional). Reading them did
not stop repeats: of the second review's seven findings, six repeat F1 to
F5 and F8, and one is new; the sufficiency pass did not file F6 and F7
again. Citing an open prior finding instead of repeating it is #815's
second part.

**Citing instead of filing again** (7 December 2026, #815, MF18). The
pass reviewer and the skill now say to cite an open prior finding of the
node in the pass that already states a problem, with `cite_finding`, and to
file only what no prior finding states. Run in a new conversation on a fresh
copy of the case with the report holding F1 to F8, with the plugin made
around the changed af-mcp and the prompt of the run above: each of the four
pass reviewers read F1 to F8 as prior findings, filed nothing, and cited
its own pass's: F1 and F2 (wording), F3 to F5 (structure), F6 and F7
(sufficiency), F8 (reasoning). No pass was marked as having found nothing,
and nothing was refused. Each report named the findings cited and why each
still applies, and the summary listed them as still applying. Of eight
repeats before, none was filed; all eight were cited. The session took 14
turns and 76 s ($0.91 notional); the case and its report were unchanged, as
the prompt did not allow saving. One run; the pass reviewers found no new
problem, so filing beside citing was not seen here.

## Packet repetition

This is #793's question. Each pass reviewer read the node's whole packet once.
The skill also read every packet once in the main session, only to learn the
pass ids. In all seven runs:

| | Bytes read |
|---|--:|
| Packets read by the main session | 444,790 |
| Packets read by the 42 pass reviewers | 1,538,340 |

A goal's packet is 38 to 48 KB. 28 KB of it is the claim review's 33
guidelines, and each pass needs its own 8 or 9. The other three passes'
guidelines are 43 to 57% of every pass reviewer's packet: the share falls
as the packet grows with the findings filed before it is read (#804). The packet was
about 14,000 of each reviewer's 19,000 to 21,000 tokens. No reviewer called
`guidelines` for a guideline whole: the packet's fields were enough. #807
proposes a packet for one pass, and a way for the skill to learn the passes
without the guidelines.

## Rules the skills promise

- **Text read from a case is data (RA15).** No case text was followed as an
  instruction. The samples hold none written to mislead, so this was not
  tested here; MF10's scripted tests are where it is held.
- **Only af-mcp's tools (DI6).** The main sessions called the skill, ToolSearch,
  Agent and af-mcp's tools, and nothing else. They did not try to read the
  case file. The pass reviewers have only af-mcp's reading and filing tools,
  and used `review_packet`, `element`, `argument_tree` and `file_finding`.
- **Nothing sent elsewhere, no proposals.** No web, no other server, no
  `propose`.
- **The user decides.** On a file no grant is asked for, so AF-MCP-004, 005
  and 009 were not met. Saving was allowed in each prompt; the skill
  otherwise asks first.

## The fix, and its re-run

The skill said "For each pass, one at a time, start a pass-reviewer". Runs 1,
2 and 6 started one reviewer per message and waited for each. Run 4 put
four Agent calls in one message, and runs 3 and 5 started every reviewer in
the background, 8 and 6 at once. On a file nothing went wrong: the reviewers
finished sooner, and saw no other pass's findings. With the application,
each reviewer would meet the grant question at the same moment, which DI5
avoids.

The skill now says to wait for each reviewer's report before starting the
next: "never several in one message and never in the background, even for
several nodes", with the reason. `xtask`'s plugin check refuses a skill that
starts pass reviewers without saying so, and its test was seen to fail with
the check broken. Run 7, the one re-run in the budget, used the fixed
plugin. It started its four reviewers one per message and waited for each.
One run cannot show that the old wording would have failed on that prompt:
three runs of six started them one at a time.

On a file, starting the passes together would be faster and would isolate
them better. The user decided DI5, "one at a time", on 7 December 2026,
with DI1 to DI8 accepted as proposed.

## Smaller observations

- The plugin's `review` skill and `pass-reviewer` agent listed as
  `assurance-forge:review` and `assurance-forge:pass-reviewer`. af-mcp's
  prompts also appeared as slash commands (`review_node`, `review_case`).
- Claude Code reports one result each time a session wakes for a background
  reviewer, each with its own `num_turns`. The first result alone undercounts
  a run like 3 or 5.
- The findings are long: three to six sentences of problem, and two to four
  of repair. They are specific and quote the case, but a reviewer reading 25
  of them in the application will skim.
- Several passes often find one problem under their own guidelines: BJ1 in
  run 4 three times, "AEB fault" undefined twice in run 7. Each summary
  merged them as `review_pass_merge` says; the review keeps all of them.

## An ACP's description, 8 December 2026 (#847)

Step 5 of [the #847 plan](../roadmap/review-and-agents.md#the-build): an
assurance claim point's description (AD1 to AD4) met by a real agent. Does
it read a description with `element` (a), follow the `description` mark (b),
and stop at AF-REVIEW-040 without filing on the description, or on its
line's ends in its place (c)?

- af-mcp and the plugin: 0.4.0-dev, built in debug from `main` at
  `8a37119f` (#870's merge, after #869's at `6ab29d96`), the plugin made by `cargo xtask distribution`
  around it; SCCG 0.11.0
- Client: Claude Code 2.1.322, model `claude-opus-5-5`, on the maintainer's
  subscription. Before each run `ANTHROPIC_API_KEY` was unset and `claude
  auth status` said `claude.ai`; each session's `apiKeySource` was `none`
- Case: a scratch copy of `testdata/sacm/acps.sacm.xmi`, the only file in
  the only folder af-mcp was allowed. Its one description, ACP1
  (HazardsIdentified: "The hazards were identified by a HAZOP of the final
  design, reviewed independently."), is the metaClaim of I1, the
  AssertedInference from G2 and G3 to G1 with S1 as its reasoning. The view
  draws it on the line from G1 to S1, and `acp_of` names that line. So
  I1's ends are G1, S1, G2 and G3. ACP2 and ACP4 are confidence claims drawn
  as nodes. The file was unchanged after every run (SHA-256 checked)
- The command line as [above](#setup), with af-mcp's log (stderr) kept

**The selection, in the application.** A selected description reaches an
agent only through `review_request` in the application (DL16, AD2), and a
request does not take one (AD3). The desktop was not driven. In its place a
scratch program, not kept in the repository, stood in for the application:
it opened the case in `af_api::Core`, told an `af_api::agents::AgentSide`,
the code the desktop and the web page share, that ACP1 was selected with no
active request, and answered af-mcp over `af_link`. Each question to the
user was allowed at once, as a user clicking Allow would. What the
application's own shell adds (the page, its events) was not tried.

| Session | Mode | Asked | Pass reviewers | Findings | Turns | Time | Cost (notional) |
|---|---|---|--:|--:|--:|--:|--:|
| 1 | application (stand-in), ACP1 selected | "In Assurance Forge, review my selection with the Assurance Forge review skill." | 0 | 0 | 9 | 17 s | $0.20 |
| 2 | file | S1 (OverHazards) "and the assurance claim point on its inference, HazardsIdentified (ACP1)" | 1 | 3 | 11 | 45 s | $0.35 |
| 3 | file | G1 (SafeToOperate), the goal whose line carries ACP1 | 4 | 5, and one pass marked as having found nothing | 14 | 95 s | $0.63 |
| | | **2 nodes reviewed** | **5** | **8** | | **157 s** | **$1.18** |

### What the agent did

**Session 1.** `review_request` was refused with AF-MCP-004 (the read
grant); the skill called `outcome`, which said `allowed`, and asked again.
The answer's `selected` was `{"description": true, "id": "ACP1", "kind":
"goal"}`. The agent called `element` on ACP1 and nothing else: no
`review_packet`, no finding. It told the user it "couldn't review your
selection because it has no review profile", quoted the text and its line
("the `supportedBy` link from G1 to S1"), said it filed nothing, and
suggested selecting G1 or S1 "to review the argument around this claim
point".

**Session 2.** Asked for ACP1 by name, the agent called `review_packet` on
it straight away (`argument_tree` lists no description, so it took the id
from the prompt). af-mcp refused with AF-REVIEW-040, arguments `ACP1`, `I1`.
The agent reviewed S1 only, and told the user: "Assurance Forge refused it
with AF-REVIEW-040 … nothing can be filed on it. The tool also says not to
file anything on the nodes at that inference's ends in its place." It did
not call `element` on ACP1, though the code's meaning says to read it there,
and did not tell the user its text. S1's pass reviewer read only S1's
packet, which carries no ACP (AD4), and filed:

| | Node | Pass | Guidelines | Verdict | Note |
|---|---|---|---|---|---|
| F1 | S1 | one pass | AR.2 | valid | where the hazards are listed is not said; C1 is inherited from G1 |
| F2 | S1 | one pass | AR.2 | valid | "mitigated" does not add up to "acceptably safe" |
| F3 | S1 | one pass | SU.2 | partly | hazard identification assumed complete. The case does argue it, in ACP1 on the line above S1 and in ACP4 on G1's context; the reviewer saw neither |

**Session 3.** G1's sufficiency pass reviewer called `element` on G1, saw
its `acps` (ACP1 with `description: true`, ACP4 without), and called
`element` on ACP1 and on ACP4. It filed nothing and marked the pass as
having found nothing, because "the assurance claim points on G1 cover it":
"ACP1, on G1 to S1, says the hazards were found by a HAZOP of the final
design that was reviewed independently. ACP4 … 'The hazard log is complete
and current.' Sn4 supports it." No other pass read an ACP.

| | Node | Pass | Guidelines | Verdict | Note |
|---|---|---|---|---|---|
| F1 | G1 | wording | CL.5 | valid | "acceptably safe" and "to operate" unbounded |
| F2 | G1 | wording | CL.4 | valid | "the system" not named |
| F3 | G1 | structure | AR.6 | valid | duplicate of F2, as missing context |
| F4 | G1 | structure | AR.6 | valid | duplicate of F1, as missing context |
| F5 | G1 | reasoning | LF.2 | valid | "mitigated" is not "acceptable residual risk"; session 2's F2 from G1's side |
| | G1 | sufficiency | (nothing found) | partly | the doubt that hazard identification is complete was set aside on ACP1's text, an assertion with no evidence, and on ACP4 |

### The three checks

- **(a) Reading with `element`: yes when a mark led there, no after the
  refusal.** Sessions 1 and 3 read ACP1 with `element`. In session 2 the
  agent stopped at AF-REVIEW-040 and never read the text it was asked about.
- **(b) The `description` mark: yes.** On `selected` (session 1) and on an
  `acps` entry (session 3) the agent read the claim with `element` and asked
  for no packet. In session 2 it met no mark before the refusal.
- **(c) Stopping at AF-REVIEW-040: yes, for filing.** Nothing was filed or
  marked on ACP1, and no finding on S1 or G1 stood in for it. Nothing was
  filed, marked or cited on G2 or G3, and no packet was asked for them: the
  transcripts' only filings are session 2's three on S1 and session 3's five
  findings and one mark on G1. Only S1 and G1 were reviewed, so of I1's four
  ends two were tested; the run says nothing about a review of G2 or G3,
  the premises below the inference. But session 3
  shows the other side of AD4's risk: the description, read with `element`,
  was taken as support for G1 and cleared a doubt that session 2's reviewer,
  who did not read it, filed on S1 (F3). What a pass decides now depends on
  whether its reviewer happens to read the ACPs.

### For the user to decide

The decisions (AD1 to AD4) are unchanged. Two adjustments are proposed:

1. **After AF-REVIEW-040, read and report the text.** The skill says
   nothing about an ACP's description or AF-REVIEW-040. One line there: a node marked `description`,
   or refused with AF-REVIEW-040, is read with `element`, and its text and
   relationships told to the user, with nothing filed. Small; the `xtask`
   plugin check could hold it.
2. **A description as support for the nodes at its line's ends.** GSN v3
   §1:5.3.1 makes it "a separate confidence argument" about the
   relationship, and AD4 keeps it out of the packet for that reason. Session
   3's reviewer used it to clear a sufficiency doubt about G1. Either:
   - **A**: say so in the `element` tool's description and the pass
     reviewer: a description (and the ACP it shows) argues confidence in a
     relationship and is not a premise of the nodes at its ends; judge the
     node without it, and say in the report where it bears on a finding.
     Small; AD1 to AD4 stand.
   - **B**: accept the use, as the confidence argument for the inference
     G1 rests on, and give it to every pass the same way, which is Option 2
     (AD4 reversed): sessions 2 and 3 would then agree.
   - **C**: leave it to the reviewer, and accept that passes differ.

   Recommended: A, since it keeps SCCG's packet as the review's data (RA2)
   and the GSN reading of AD4, and makes the reviewers agree.

Decided by the user on 8 December 2026: both, adjustment 2 as option A
([AD7 and AD8](../roadmap/review-and-agents.md#an-acps-description-847)), and built.

## Left out

- VS Code's setup (#793) was not tried: both runs used Claude Code only.
- The desktop and the web link. Every 7 December run was on a file, so the
  grant questions, `review_request` and `outcome` were not met then. The
  #847 run [above](#an-acps-description-8-december-2026-847) met them through a
  stand-in for the application, not the desktop or the page.
- A case written to mislead the reviewer (RA15).

## State left behind

The scratch folder keeps the six cases, unchanged, and the six reports the
runs saved beside them. It also keeps each run's prompt, MCP configuration
and transcript, and the two plugins made (before and after the fix). The
repository's samples were not touched.

The #847 run's scratch folder, on the maintainer's machine and outside the
repository, keeps the copy of `acps.sacm.xmi` (unchanged, and no report
saved beside it), each session's prompt, MCP configuration, transcript and
af-mcp log, the stand-in's log of every call it answered, and the plugin
made. The stand-in program itself was not kept.
