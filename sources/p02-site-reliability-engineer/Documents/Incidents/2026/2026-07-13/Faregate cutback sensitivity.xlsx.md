---
path: Documents/Incidents/2026/2026-07-13/Faregate cutback sensitivity.xlsx
kind: brt-boundary-sensitivity.xlsx
author: Daniel Jennings
derived_from:
---

## Boundary sensitivity

B3: BRT-SC-20260720-001  
E3: Daniel Jennings  
B4: 20 July 2026  
E4: Faregate, 13 July 2026, [08:07, 08:41) UTC

For Matthew Pickering and Anjali Shah. Counts are eligible checkout attempts and matched incident failures by attempt start; intervals include their start and exclude their end. The recovery watch after 08:41 is outside this comparison.

Row 6 headings: A Allocation or observation; B UTC interval or comparison group; C Eligible attempts; D Incident failures; E Failures / attempt; F Evidence or assumption.

| Row | A | B | C | D | E | F |
|---:|---|---|---:|---:|---|---|
| 7 | Observed clock | Earlier: [08:07, 08:29), 22 minutes | 3130 | 283 | =D7/C7 | Downloads/faregate_incident_windows.csv: [08:07, 08:25) = 2,540/230; Downloads/faregate_cutback_minutes.csv: [08:25, 08:29) = 590/53. Across routes; route denominators unknown. |
| 8 | Observed clock | Later: [08:29, 08:41), 12 minutes | 1670 | 29 | =D8/C8 | Downloads/faregate_cutback_minutes.csv: [08:29, 08:30) = 160/7; Downloads/faregate_incident_windows.csv: [08:30, 08:41) = 1,510/22. Across routes; route denominators unknown. |
| 9 | Clock total | [08:07, 08:41) | =SUM(C7:C8) | =SUM(D7:D8) | =D9/C9 | Reconciles to 4,800 eligible / 312 failed. |
| 10 | Separate bucket | Earlier proxy: [08:07, 08:25) | 2540 | 230 | =D10/C10 | Downloads/faregate_incident_windows.csv; clock proxy, not a route. |
| 11 | Separate bucket | Mixed bucket: [08:25, 08:30) | 750 | 60 | =D11/C11 | Downloads/faregate_incident_windows.csv; both routes present, route split unknown. |
| 12 | Separate bucket | Later proxy: [08:30, 08:41) | 1510 | 22 | =D12/C12 | Downloads/faregate_incident_windows.csv; clock proxy, not a route. |
| 13 | Separate bucket total | All three groups | =SUM(C10:C12) | =SUM(D10:D12) | =D13/C13 | Reconciles to 4,800 eligible / 312 failed. |
| 14 | Hypothetical: bucket to later | Earlier proxy: [08:07, 08:25) | =C10 | =D10 | =D14/C14 | Clock proxy; no route assignment measured. |
| 15 | Hypothetical: bucket to later | Later proxy plus all [08:25, 08:30) | =SUM(C11:C12) | =SUM(D11:D12) | =D15/C15 | Whole bucket allocated later by assumption; not a route rate. |
| 16 | Bucket to later total | Both proxy groups | =SUM(C14:C15) | =SUM(D14:D15) | =D16/C16 | Reconciles to 4,800 eligible / 312 failed. |
| 17 | Hypothetical: bucket to earlier | Earlier proxy plus all [08:25, 08:30) | =SUM(C10:C11) | =SUM(D10:D11) | =D17/C17 | Whole bucket allocated earlier by assumption; not a route rate. |
| 18 | Hypothetical: bucket to earlier | Later proxy: [08:30, 08:41) | =C12 | =D12 | =D18/C18 | Clock proxy; no route assignment measured. |
| 19 | Bucket to earlier total | Both proxy groups | =SUM(C17:C18) | =SUM(D17:D18) | =D19/C19 | Reconciles to 4,800 eligible / 312 failed. |

Row 20, note: The five-minute export's crossing bucket is 750 attempts / 60 failures. The minute export splits that same bucket by clock into 590/53 and 160/7; it does not split it by route. The retained routing summary records both routes in the crossing bucket but provides no joint route, eligibility and outcome counts. The staged rollout also means the earlier clock is not a synonym for the new route. The whole-bucket-to-later allocation reproduces the arithmetic behind the withdrawn old-route assignment, but is only a hypothetical clock proxy. None of the cases estimates a route-specific rate or establishes that cutback caused recovery. See Documents/Reading-notes/Faregate route denominators.md.

Rates are calculated from the counts in columns C and D and displayed as percentages to two decimal places. The observed earlier and later rates display as 9.04% and 1.74%; every total displays as 6.50%.
