# HARA-BRK-01: Hazard analysis and risk assessment of the braking function

*Invented for a demonstration. Issue D, 13 February 2026.*

## Section 1: Item
The braking function: it slows the car as the driver requests with the pedal.
Holding the car at standstill is done by the parking brake, which is another
item. The analysis is of the function, not of the parts that carry it out, and
follows the hazard analysis and risk assessment of ISO 26262-3:2018.

## Section 2: Operating conditions
Operating conditions, issue C: paved roads, dry or wet, up to 130 km/h, from
−20 °C to +45 °C.

## Section 3: Malfunctions
| Function | No | Too much | Too little | Late | Unrequested |
|---|---|---|---|---|---|
| Brake as requested | M1 Braking lost | M2 Braking above the request | M3 Braking below the request | Same effect as M1 while it lasts | M4 Braking with no request |
| Release when the pedal is released | M5 Braking stays on: as M4 | Not possible: release is complete or not | Part of the braking stays on: as M2 | Same effect as M5 while it lasts | M1: braking released while requested |

Each cell is answered. Uneven braking between left and right is analysed with
the stability function, which is another item.

## Section 4: Driving situations
| Situation | From the operating conditions | M1 | M2, M4 | M3 |
|---|---|---|---|---|
| Hard braking on a motorway, 130 km/h | Up to 130 km/h, dry | H1 | H4 | H1 |
| Following in dense traffic, 50 to 100 km/h | Paved, dry or wet | H2 | H5 | H7 |
| Approaching a crossing, 50 km/h | Paved, dry or wet | H3 | H6 | H8 |
| Bend on a wet road, 80 km/h | Wet | H2 | H5 | H7 |
| Any of these below 0 °C | From −20 °C | As above | As above | As above |

Dry and wet paved roads below 0 °C were examined on their own. The events are
the same. Ice and snow are outside the operating conditions.

## Section 5: Result
Eight hazardous events, H1 to H8. Seven have an ASIL, and each of those has a
safety goal.

| Safety goal | Text | ASIL |
|---|---|---|
| SG1 | When the driver requests 5.0 m/s² or more, braking is not below 5.0 m/s² for more than 300 ms | D |
| SG2 | Braking is not more than 2.0 m/s² above the request for longer than 150 ms | C |
| SG3 | For requests below 5.0 m/s², braking is not more than 20 % below the request for longer than 300 ms | C |

## Annex B: Ratings
S severity, E exposure, C controllability.

| Event | S | E | C | ASIL | Reason | Safety goal |
|---|---|---|---|---|---|---|
| H1 Collision at motorway speed | S3 | E4 | C3 | D | Frequent; the driver has no other brake that is quick enough | SG1 |
| H2 Collision with the car ahead | S3 | E4 | C3 | D | Daily; the gap is too short to steer away | SG1 |
| H3 Collision at a crossing | S3 | E4 | C3 | D | Too little time to steer away | SG1 |
| H4 Hit from behind on a motorway | S3 | E3 | C3 | C | E3: only while another car follows closely. The driver behind cannot react in time | SG2 |
| H5 Hit from behind in traffic, or loss of the bend | S3 | E3 | C3 | C | E3: only while another car follows closely, or in a wet bend | SG2 |
| H6 Hit from behind at a crossing | S1 | E4 | C2 | A | Low speed; most drivers behind can stop | SG2 |
| H7 Longer stopping distance in traffic | S2 | E4 | C3 | C | The driver notices late that braking is weak | SG3 |
| H8 Longer stopping distance at low speed | S1 | E4 | C1 | QM | The driver presses harder | None needed |
