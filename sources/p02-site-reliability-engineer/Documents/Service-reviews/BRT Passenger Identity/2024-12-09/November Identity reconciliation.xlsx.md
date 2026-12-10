---
path: Documents/Service-reviews/BRT Passenger Identity/2024-12-09/November Identity reconciliation.xlsx
kind: brt-availability-bounds.xlsx
author: Daniel Jennings
derived_from:
---

# November Identity reconciliation

## Sheet: Bounds

B3: BRT-AB-20241204-001  
E3: Daniel Jennings  
B4: 4 December 2024  
E4: Passenger Identity sign-in · November 2024 UTC [1 November 00:00, 1 December 00:00)

| Row | A: UTC window (start inclusive, end exclusive) | B: Eligible minutes | C: Failed minutes | D: Unobserved minutes | E: Lower availability | F: Upper availability |
|---:|---|---:|---:|---:|---|---|
| 7 | 1 Nov 00:00 – 18 Nov 00:00 | 24480 | 8 | 0 | `=IF(B7=0,"",1-(C7+D7)/B7)` | `=IF(B7=0,"",1-C7/B7)` |
| 8 | 18 Nov 00:00 – 1 Dec 00:00 | 18720 | 31 | 0 | `=IF(B8=0,"",1-(C8+D8)/B8)` | `=IF(B8=0,"",1-C8/B8)` |
| 9 | November total | `=SUM(B7:B8)` | `=SUM(C7:C8)` | `=SUM(D7:D8)` | `=IF(B9=0,"",1-(C9+D9)/B9)` | `=IF(B9=0,"",1-C9/B9)` |

A10: The two windows cover November without overlap. All 43,200 scheduled minute outcomes were matched independently of the recovery export; zero unobserved is a checked result. Both bounds are 43,161 / 43,200 = 99.909722…%. The unrounded result exceeds the 99.9% target: 39 failed minutes against an allowance of 43.2. Publication remains for the review decision. See Reconciliation for the six-minute adjustment.

## Sheet: Reconciliation

B3: BRT-AB-20241204-001  
E3: Daniel Jennings  
B4: 4 December 2024  
E4: Passenger Identity · November flash against issued October entry · UTC

The source interval starts are inclusive and recovery endpoints exclusive. A and B contain date and time values in UTC. J2 holds 1 November 2024 00:00 UTC and J3 holds 1 December 2024 00:00 UTC, as date and time values. The October column measures the part before J2; Emma's lookup confirms the six-minute posting for the overnight event. The adjustment is the negative of that posted part; the November column independently clips each interval to [J2, J3).

| Row | A: Event start UTC | B: Recovery UTC | C: Flash minutes | D: October already posted | E: November adjustment | F: November minutes |
|---:|---|---|---|---|---|---|
| 7 | 2024-10-31 23:54 | 2024-11-01 00:08 | `=ROUND((B7-A7)*1440,0)` | `=ROUND(MAX(0,MIN(B7,$J$2)-A7)*1440,0)` | `=-D7` | `=ROUND(MAX(0,MIN(B7,$J$3)-MAX(A7,$J$2))*1440,0)` |
| 8 | 2024-11-18 07:42 | 2024-11-18 08:13 | `=ROUND((B8-A8)*1440,0)` | `=ROUND(MAX(0,MIN(B8,$J$2)-A8)*1440,0)` | `=-D8` | `=ROUND(MAX(0,MIN(B8,$J$3)-MAX(A8,$J$2))*1440,0)` |
| 9 | Total | | `=SUM(C7:C8)` | `=SUM(D7:D8)` | `=SUM(E7:E8)` | `=SUM(F7:F8)` |

The rows yield 14, 6, −6, 8 and 31, 0, 0, 31 respectively; totals are 45, 6, −6 and 39 minutes. The flash BRT-AV-20241202-001 grouped by recovery date; the October issued entry already contains 23:54–00:00. Keep that entry as issued. The interruption still lasted 14 minutes; only its monthly allocation changes. Sources: Emma's October entry lookup and Identity month boundary checks.
