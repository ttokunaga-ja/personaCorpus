---
path: Desktop/Sutton calendar trial.xlsx
kind: halstead-adoption.xlsx
author: Michelle Whitaker
derived_from:
---

# Sheet: Calendar trial

A3: Sutton — requested-time scheduling trial  
C4: HBC-SUT-20251006-ADP-01 v0.1  
C5: October 6, 2025  
C6: Michelle Whitaker

| Row | A: Seat | B: Requested time | C: Planned old end | D: Actual old end | E: Tentative slot | F: Slot entered |
|---|---|---|---|---|---|---|
| 9 | S-018 | 09:00 | Oct 20 |  | `=B9` | `=IF(E9<>"","Ready","")` |
| 10 | S-043 | 10:00 | Oct 21 |  | `=B10` | `=IF(E10<>"","Ready","")` |
| 11 | S-091 | 10:45 | Oct 21 |  | `=B11` | `=IF(E11<>"","Ready","")` |

A13: Slots shown as ready; B13: `=COUNTIF(F9:F11,"Ready")` (3)

A15:F15: The three times are Michelle's hypothetical requested times for testing this calendar method, not times supplied by Sutton. The September 22 submission supplies requested dates and planned end dates, not times. The September 26 crosswalk identifies the intake rows and holds; it does not confirm an end.

A16:F16: This count only shows slots entered. All three show “Ready” even though actual end is blank. Do not use any of these three rows as a work instruction. Ask Divya how actual end evidence should be checked before a successor is assigned.
