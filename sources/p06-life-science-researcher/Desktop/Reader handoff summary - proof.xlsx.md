---
path: Desktop/Reader handoff summary - proof.xlsx
kind: bennett-laboratory-records.xlsx
author: Melissa Watkins
derived_from:
---

# Sheet: Run readings
A2: Reader handoff readings — proof, Oct 21–22, 2024
B4: BCE-CE-2024-TBL-017-R00; E4: Melissa Watkins
B5: Nov 4, 2024; E5: CE-Reader-2_2024-10-21.csv; 2024-10-22_Post-service readings.csv

| Row | A: No. | B: Result ID | C: Concentration (ng/mL) | D: Acquisition date | E: Run | F: Acquisition time EDT | G: Source |
|---|---:|---|---:|---|---|---|---|
| 8 | 1 | OCT-21-01 | 4.86 | Oct 21, 2024 | OCT-21 | 10:04:12 | CE-Reader-2_2024-10-21.csv |
| 9 | 2 | OCT-21-02 | 5.23 | Oct 21, 2024 | OCT-21 | 10:07:38 | CE-Reader-2_2024-10-21.csv |
| 10 | 3 | OCT-21-03 | 4.97 | Oct 21, 2024 | OCT-21 | 10:11:05 | CE-Reader-2_2024-10-21.csv |
| 11 | 4 | OCT-21-04 | 5.31 | Oct 21, 2024 | OCT-21 | 10:14:41 | CE-Reader-2_2024-10-21.csv |
| 12 | 5 | OCT-21-05 | 4.72 | Oct 21, 2024 | OCT-21 | 10:18:09 | CE-Reader-2_2024-10-21.csv |
| 13 | 6 | OCT-21-06 | 5.08 | Oct 21, 2024 | OCT-21 | 10:21:34 | CE-Reader-2_2024-10-21.csv |
| 14 | 7 | OCT-22-01 | 4.68 | Oct 22, 2024 | OCT-22 | 11:32:00 | 2024-10-22_Post-service readings.csv |
| 15 | 8 | OCT-22-02 | 5.16 | Oct 22, 2024 | OCT-22 | 11:35:26 | 2024-10-22_Post-service readings.csv |
| 16 | 9 | OCT-22-03 | 4.91 | Oct 22, 2024 | OCT-22 | 11:39:03 | 2024-10-22_Post-service readings.csv |
| 17 | 10 | OCT-22-04 | 5.04 | Oct 22, 2024 | OCT-22 | 11:42:29 | 2024-10-22_Post-service readings.csv |

# Sheet: Run summary
A2: Reader handoff summary — PROOF, Oct 21–22, 2024
B4: BCE-CE-2024-TBL-017-R00; E4: Melissa Watkins
B5: Nov 4, 2024; E5: CE-Reader-2, Oct 21–22 inclusive

| Row | A: Group | B: Acquisition date | C: n | D: Mean (ng/mL) | E: Minimum (ng/mL) | F: Maximum (ng/mL) | G: Source |
|---|---|---|---|---|---|---|---|
| 8 | OCT-21 | Oct 21, 2024 | `=COUNT('Run readings'!C8:C13)` | `=AVERAGE('Run readings'!C8:C13)` | `=MIN('Run readings'!C8:C13)` | `=MAX('Run readings'!C8:C13)` | CE-Reader-2_2024-10-21.csv |
| 9 | OCT-22 | Oct 22, 2024 | `=COUNT('Run readings'!C14:C17)` | `=AVERAGE('Run readings'!C14:C17)` | `=MIN('Run readings'!C14:C17)` | `=MAX('Run readings'!C14:C17)` | 2024-10-22_Post-service readings.csv |
| 10 | Pooled proof | Oct 21–22, 2024 | `=COUNT('Run readings'!C8:C17)` | `=AVERAGE('Run readings'!C8:C17)` | `=MIN('Run readings'!C8:C17)` | `=MAX('Run readings'!C8:C17)` | Nov 20 bench handoff proof |

Display means to three decimals. The pooled result is n=10, mean 4.996 ng/mL. Source acquisition times are EDT. Proof for review.
