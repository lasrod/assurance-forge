# FIT-07: Fault injection test report

*Invented for a demonstration. Issue 2, 18 September 2026.*

## Section 1: Purpose
To show that each failure FMEA-BRK-12 links to SG1 is detected within 100 ms,
and that no failure it links to SG2 causes braking above the limit for longer
than 150 ms. Issue 1 was made with software before its release. This issue
repeats every test with the released software.

## Section 2: What was tested
On the bench: two production brake control units and a set of production
actuators, design baseline 4.2, with the released software of baseline 4.2.

## Section 3: Method
- Hardware failures were injected at the pins of processor BP-200 and at the
  unit's connectors, and memory failures through the debug port of BP-200.
- Software failures were injected through the same port, by writing over the
  memory of one task.
- Each failure was injected 20 times, at different points of the 10 ms cycle.
- Detection time runs from the injection until the unit cuts the holding
  current of the backup valve.

## Section 4: Failures linked to SG1
23 of 23 failures injected. Each was detected every time.

| Group | Failures | Slowest detection | Limit |
|---|---|---|---|
| Processor and memory | 9 | 82 ms (memory fault, found by the cyclic memory test) | 100 ms |
| Software tasks | 7 | 64 ms | 100 ms |
| Inputs and output drivers | 4 | 41 ms | 100 ms |
| Actuators | 3 | 73 ms | 100 ms |

## Section 5: Failures linked to SG2
14 of 14 failures injected. The time is how long braking was more than
2.0 m/s² above the request. Braking is calculated from the measured force of
the actuators.

| Group | Failures | Longest | Limit |
|---|---|---|---|
| Processor and memory | 3 | 96 ms | 150 ms |
| Software tasks | 6 | 118 ms (force control output stays) | 150 ms |
| Inputs and output drivers | 3 | 77 ms | 150 ms |
| Actuators | 2 | 105 ms | 150 ms |

## Section 6: Limits of these tests
One failure at a time. Failures linked to SG3 were tested in the car: TT-12.
