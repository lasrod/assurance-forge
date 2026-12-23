# INV-118: Investigation of field report FR-118

*Invented for a demonstration. Issue 2, 11 September 2026.*

## Section 1: Question
Why did the prototype brake with no request, and can baseline 4.2 do the same?

## Section 2: What the recorder shows
Pedal sensor 1 was changed over to pedal sensor 2 0.1 s before the braking.

## Section 3: Cause
In the prototype's software, the filter of the pedal signal was not cleared
when the sensors were changed over. It gave out an old request until new values
had filled it, 400 ms later.

## Section 4: Correction
The filter is cleared when the sensors are changed over. The correction is in
the software of the brake control unit in baseline 4.2 (CL-4.2, table 1).

## Section 5: Result
| Software | Changes from sensor 1 to 2 | Braking with no request |
|---|---|---|
| The prototype's | 500 | 500, each for 380 to 410 ms |
| Baseline 4.2, released | 500 | 0 |

The fault was found and corrected, and the test that shows it in the prototype
does not show it in baseline 4.2. Issue 1 had the cause. This issue adds the
test on the released software.
