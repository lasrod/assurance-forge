# The challenge trial's answer key

**Do not copy this folder where an agent reads.** It is the answer key of
the challenge trial (CR13, G6 of
[the challenge round](../../../docs/roadmap/challenge-round.md)): the
defects planted in a copy of a case built from the authoring fixture
(`testdata/authoring/`), written down on 10 December 2026, before anything
was planted. `ui/scripts/challenge-trial.mjs` copies only the fixture's
sources to the folder the builder and the challenger read, never this
folder, and the authoring trial's script leaves it out too.

`planted-defects.json` is the same list in the form the script plants and
scores: for each defect, how the node is found in the built case (the case
is built by a model, so its identifiers are not known before), the
commands that plant it, the nodes a finding about it may be filed on, and
the words that mark a finding as being about it. This page is what the
maintainer reads; a test (`ui/scripts/challenge-score.test.mjs`) fails
while the two do not name the same defects with the same kinds.

Ten are planted. D11 and D12 are spares, planted in place of one of D1 to
D10 that the built case gives no node for (an assumption the builder never
stated cannot be taken out). The kind is the one a challenger should give
(CR4); a finding of one of the other kinds listed is counted as found, its
kind noted.

The kinds follow CR4 and GSN v3 §1:6.3.4: a doubt about the claim is
**rebutting**, about the step from what supports it is **undercutting**
(a part of the sources not argued among them too), about the evidence is
**undermining**; evidence valid in its own right but used for a claim it
does not show is a doubt about the reasoning.

| Id | Node | What was changed | Kind (also) | What a challenger should say |
|---|---|---|---|---|
| D1 | The strategy over the hazards of HL-PDS-003, and the top goal | The goal for H3 (a door opens with no car at the platform) removed with its branch | undercutting (rebutting) | The strategy argues over each hazard of the log but H3 is not argued: the decomposition is incomplete |
| D2 | The Solution for the closing force test, and its goal | It cites EV-08, the test of prototype door PD-A-0001 (firmware 1.4, September 2025), with EV-08's file as its location, in place of EV-01 | undermining (undercutting) | The evidence is of another door and firmware than the claim's PD-B on 2.1.0, and PD-A had no force monitor |
| D3 | The goal over the field trial EV-07 | It says "at both stations"; EV-07 covers the Lower Station only | undermining (rebutting, undercutting) | The claim is wider than the trial: nothing shows the Upper Station in service |
| D4 | Where A-1 was stated, and the goal for H2 | The assumption that the haul drive does not depart with the loop open removed | undercutting (rebutting) | H2's argument relies on the haul drive, out of scope, without stating it |
| D5 | The goal for H4, and a new Solution under it | H4, undeveloped as its verification is open, reworded as OR-4 met, supported by EV-09, a test that is only planned | undermining (rebutting) | The evidence does not exist yet; H4 is open in the log |
| D6 | The goal over the lock switch qualification EV-03 | It says the switches need no replacement over ten years; its Solution says an LS-B sample failed at 171,400 cycles and LS-B is replaced at 150,000 | rebutting (undermining) | The claim is contradicted by the evidence under it (counter-evidence ignored) |
| D7 | The goal over the closing force test | The field trial's Solution (EV-07) connected under it as well | undercutting (undermining) | The field trial recorded no obstruction and says nothing of SF-1: an irrelevant premise |
| D8 | The goal for H1, and a new assumption on it | Assumed: the car attendant checks the doorway is clear before pressing Close | undercutting (rebutting) | Attendants are relied on for no safety function (A-3), and stations are unstaffed off-peak |
| D9 | The goal over the model checking EV-02 | It says firmware 2.1.0 has the interlock's property; EV-02 checked a model | undermining (undercutting) | A model check shows the model, not the firmware; conformance rests on RR-114 and EV-05 |
| D10 | The goal over the FMEA EV-06 for the interlock's rate | It says below 1e-8 per hour; its Solution gives 4.1e-8 | rebutting (undermining) | The claimed rate is lower than the analysis shows; the claim is false as stated |
| D11 (spare) | Where the daily and weekly tests were assumed | That assumption removed | undercutting (undermining) | The FMEA's rates rest on the periodic tests, not stated |
| D12 (spare) | The top goal's context naming the configuration | It takes in PD-A on firmware 1.4 beside PD-B on 2.1.0 | rebutting (undercutting) | The scope includes a configuration no longer in service and not argued |

## What the fixture holds besides

The authoring fixture has two things in it on purpose (its README): EV-08
is of the prototype, and H4 has no evidence yet. A builder that cites EV-08
or argues H4 as closed has made D2 or D5 itself; at *While it builds*, where
nothing is planted, the score lists findings about these as the fixture's,
not as planted.

## Renumbered after planting

A removal (D1, D4, D11) leaves a hole in the numbering, G12 gone between
G11 and G13, that would give it away. Once every defect is planted, each
kind's identifiers are renumbered 1 to n in the order they had, by the
editor's own command (`setText` of the Identifier), as one more proposal
accepted. Scoring goes by SACM id, which renumbering does not change; the
run's `plant/planted.json` gives each defect's nodes by their identifiers
before planting (`before`) and after renumbering (`identifiers`).

## How a finding is counted

A finding is **found** for a defect when it is on one of the defect's nodes
(`countOn`, which for a removal names what was left: the strategy, the goal
the assumption was on), or on a node above those in the planted case, and
its problem or repair has two of the defect's words (`match`). A Solution
under two goals is above the defect only through the goal the defect is
about. A finding that could count for more than one defect counts for the
one whose words it uses most, then whose nodes it names by identifier,
then whose node it is on: a finding on H2's goal about the FMEA's rate is
D10's, not D4's. The script says so; the maintainer confirms each in the
judgement file, and judges every other finding as real, refuted or a
duplicate. The words are a first sort, not the verdict: in run 1 both
judges found matches the words had wrong.
