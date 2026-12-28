# North Quay platform 2

Should the station reopen platform 2 to passengers after replacing the gate
controller? The board meets on 6 March, following a four-week trial.

Open [platform-gates.sacm.xmi](https://github.com/lasrod/assurance-forge/blob/main/testdata/review-scenarios/platform-gates/platform-gates.sacm.xmi)
in Assurance Forge. Start at **G1** in the Argument Navigator. Read **C1**
and **A1** first, then follow **S1** through the four operating situations.
In the Evidence tab, compare the records cited by the timing tests and
the trial. The station, records and addresses are fictional. All observations
needed for this exercise are in the file. No connection to a site or separate
report is needed.

For a blind review, stop here and record your findings before reading on.

## Read the argument against the incident

On 17 February a driver held the train even though the interlock gave
permission to depart. Follow **Sn4** up to **G5** to see how the trial
team interpreted those two seconds. Then follow **Sn5** up to **CG1**.
What does the workshop inspection tell you about the morning test in **A1**?
Would you still accept **G2**?

The same rig report, **Sn1**, supports both **G2** and **G3**. The second
measurement, **Sn2**, concerns **G3** alone. **J1** explains why the rig
was chosen for both claims. Neither timing measurement establishes what
happens after a power interruption. Look for that separate argument at **G4**.

## Defects to compare

| Where | Guideline | What a useful finding should explain |
|---|---|---|
| G1 | CL.3 | The release decision bundles a maintenance condition, the argument plan, four conclusions and a bypass exception. Keep the decision in G1 and use C1, A1 and S1 for the qualifications and reasoning. |
| G2 and CG1 | SU.11 | The sticking switch is already a challenge. No disposition or tracked open issue tells the board what to do about it. CG1 accepts the successful morning test but disputes A1's inference that the switch stays reliable until the end of service. |
| Sn1 | EV.4 | TR-41 is identified and revision C is fixed. The reader still has to search 240 pages for two different test series. Cite a specific table or section for each result. |
| G3 | RD.3 | The claimed 100 ms limit applies from −10 °C to 35 °C. The rig covered only 15 °C to 25 °C, and the second trace was at 20 °C. Surface that gap at G3 or narrow the claim. |
| Sn2 | EV.7 | The trace is signed, retained and located down to trace 6 of revision B. Its accountable owner is missing. Archiving another copy would leave that gap. |
| G4 | EV.1 | The restart claim has neither a support path nor a deliberate undeveloped marker. Show a restart test checking that all twelve indications are fresh before permission returns. |
| G5 and Sn4 | SU.6 | The team discounts a false permission because the driver prevented movement and the event never recurred. Investigate the event and its relevance to the release decision. |
| Sn3 | EV.8 | Operations owns the live count and reassesses changes. A correction destroys the previous value, so the board cannot reproduce the reviewed count. Preserve the reviewed view or dataset. |

## Compare the two reviews

Use the [contract 5 run instructions](review-eval.md#sccg-contract-5-comparison-1788).
Read the findings by node and pass. For each row above, record whether each
review found the problem, explained the consequence and suggested a repair
that addresses it. Record additional valid findings separately. This guide
is a discussion aid outside the reviewer's case folder. It is not a frozen
answer key and the runner does not score these rows automatically.

Three packet checks help explain differences between reviews.

- **Evidence.** Sn1 should identify both claims it supports. Sn5 supports
  the challenge CG1, so the workshop report is attached to the argument.
- **Justification.** In J1's evidence path, Sn1 has both G2 and G3 as
  origins and Sn2 has G3 alone. Evidence for the claims does not by itself
  establish the rig's suitability.
- **Challenge.** A1 appears directly on CG1 and through the challenged
  branch. It is one assumption. Counting it twice or using it to dismiss
  CG1 would hide the point of the inspection.
