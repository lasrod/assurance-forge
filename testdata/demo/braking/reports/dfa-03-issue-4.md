# DFA-03: Dependent failure analysis

*Invented for a demonstration. Issue 4, 4 September 2026. Design baseline 4.2.*

## Section 1: Question
Can one fault in something the electric brakes and the hydraulic backup share
disable both? How fast the backup takes over is not judged here: see FIT-07
and TT-12. The pedal with its linkage, and the brake pads and discs, serve both.
They are mechanical parts, and their strength is shown with the chassis, which
is another item.

## Section 2: Basis
Wiring diagram, housing drawings, hydraulic diagram and maintenance
instructions of baseline 4.2.

## Section 3: What is assumed of the brake control unit
That it can fail in any way: give no output, a wrong one, or hold any output
for ever.

## Section 4: How the backup comes on
A current holds the backup valve closed. The valve opens when the current
stops, and the pedal then acts on the brakes through the fluid, with pressure
stored in the hydraulic unit. Two things stop the current, each on its own:

- the brake control unit, when it detects a failure or loses its power;
- the pedal travel switch, when the pedal is pressed past 60 mm. Full electric
  braking is requested at 45 mm. A driver whose car does not slow presses
  further. The switch is inside the hydraulic unit, on the ground side of the
  valve. It has no software, and the control unit can neither read it nor
  bypass it.

## Section 5: Shared causes
| Shared cause | Can it disable both? | Measure |
|---|---|---|
| Power | No | Without power the valve opens |
| Wiring | No | A cut wire opens the valve. A wire shorted to the supply cannot hold it closed: the travel switch is on the ground side, inside the hydraulic unit |
| Location | No | The control unit is in the cabin, the electric actuators at the wheels, and the hydraulic unit in front of the bulkhead |
| Software | No | Whatever the software does with the current, the travel switch stops it. The backup has no software |
| Maintenance | No | Separate instructions for the two, and the backup is tested by itself after work on either |

No shared cause is left open.
