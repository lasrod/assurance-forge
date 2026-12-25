# TT-12: Track test report

*Invented for a demonstration. Issue 3, 2 October 2026.*

## Table 1: Cars
| Car | Brakes |
|---|---|
| A | Design baseline 4.2, released software |
| B | Design baseline 4.2, released software |

## Table 2: Conditions
| | From | To |
|---|---|---|
| Speed at the start of the stop | 30 km/h | 130 km/h |
| Road | Dry | Wet |
| Air | 0 °C | +45 °C |
| Brake fluid, cooled or heated before the stop | −20 °C | +45 °C |

## Table 3: Stops on the hydraulic backup alone
The control unit was made to report a failure. The time runs from its report,
when it cuts the holding current of the backup valve, until the car brakes at
5.0 m/s². The pedal was pressed by a robot, the same way in each stop.

| Brake fluid | Stops | Slowest | Limit |
|---|---|---|---|
| −20 °C | 48 | 170 ms | 200 ms |
| +20 °C | 48 | 134 ms | 200 ms |
| +45 °C | 48 | 121 ms | 200 ms |

## Table 4: Not tested
| What | Why |
|---|---|
| Failures linked to SG3 with the air below 0 °C | No frost during the tests. Planned as winter test WT-01 |
| The backup with the air below 0 °C | As above. Its fluid, which the cold makes slower, was cooled to −20 °C instead |
| The travel switch with the pedal pressed more slowly, or already pressed when a failure comes | The driver first has to press past 60 mm, and how soon differs from driver to driver |

## Table 5: Stops with a failure linked to SG3
Each of the 17 failures FMEA-BRK-12 links to SG3 was switched on in the car
during braking. The brake control unit had to detect it and make up for it. The time is
how long braking was more than 20 % below the request.

| Failure in | Failures | Stops | Longest | Limit |
|---|---|---|---|---|
| Pedal sensors | 5 | 60 | 180 ms | 300 ms |
| Brake control unit | 7 | 84 | 240 ms | 300 ms |
| Electric actuators | 5 | 60 | 210 ms | 300 ms |

Air from 0 °C to +45 °C, dry and wet road, up to 130 km/h. None over the limit.

## Table 6: Stops brought on by the pedal travel switch
The electric brakes were switched off, and the control unit was made to report
nothing and to keep the holding current of the backup valve on. Only the travel
switch, at 60 mm, could stop the current. The time runs from the pedal position
that requests 5.0 m/s², 25 mm, until the car brakes at 5.0 m/s². The robot
pressed the pedal at 400 mm/s, as in an emergency stop.

| Brake fluid | Stops | Slowest | Limit |
|---|---|---|---|
| −20 °C | 48 | 259 ms | 300 ms |
| +20 °C | 48 | 224 ms | 300 ms |
| +45 °C | 48 | 210 ms | 300 ms |
