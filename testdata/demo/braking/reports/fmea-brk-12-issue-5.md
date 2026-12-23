# FMEA-BRK-12: Design FMEA of the braking function

*Invented for a demonstration. Issue 5, 7 August 2026. Design baseline 4.2.*

Carried out in the seven steps of the AIAG & VDA FMEA Handbook (2019).

## Section 1: Planning
| Role | Members | Trained in the method |
|---|---|---|
| Moderator | 1 | Yes |
| Hydraulics | 2 | Yes |
| Electronics | 2 | Yes |
| Software | 2 | Yes |
| Production | 1 | Yes |
| Service | 1 | Yes |

In scope: every hardware and software part of baseline 4.2. Not in scope: one
cause that disables two parts. That is analysed in DFA-03.

## Section 2: Structure analysis
Checked against the parts list of baseline 4.2: 38 parts, none missing.

| System element | Parts |
|---|---|
| Pedal sensors | 4 |
| Brake control unit | 19: processor BP-200, memory, watchdog, inputs, output drivers, and 11 software tasks |
| Electric actuators | 8 |
| Hydraulic backup | 7, with its pedal travel switch |

## Section 3: Function analysis
46 functions. Processor BP-200 and its software tasks have 21 of them.

## Section 4: Failure analysis
131 failure modes, each with its effect, its cause and the safety goal it
affects. 58 are of processor BP-200 or its software tasks.

| Safety goal affected | Failure modes |
|---|---|
| SG1 | 23 |
| SG2 | 14 |
| SG3 | 17 |
| None | 77 |

Examples:

| Part | Failure mode | Effect | Cause | Safety goal |
|---|---|---|---|---|
| Processor BP-200 | Clock stops | No command to the actuators | Crystal breaks | SG1 |
| Force control task | Output stays at its last value | Braking stays above the request | Task overruns its time | SG2 |
| Pedal sensor 1 | Reads low | Request taken too low | Magnet moves | SG3 |
| Watchdog | Resets too early | Short loss of the command | Window set wrong | SG1 |

## Section 5: Risk analysis
Action priority (AP) from severity, occurrence and detection. A failure mode
has the highest AP of its causes. 17 failure modes
were rated high. 12 of these are of processor BP-200 or its software tasks.

## Section 6: Optimization
All 17 actions are completed, and each failure mode was rated again. None is
high now.

| Proof of the action | Actions |
|---|---|
| Fault injection test, FIT-07 issue 1 | 12 |
| Track test, TT-12 issue 2 | 3 |
| Calculation | 2 |

## Section 7: Results documentation
Reviewed from outside the project: RR-31. Design changes since issue 1 are
followed in the change log.
