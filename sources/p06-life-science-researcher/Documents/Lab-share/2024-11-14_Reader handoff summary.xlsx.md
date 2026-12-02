---
path: Documents/Lab-share/2024-11-14_Reader handoff summary.xlsx
kind: bennett-laboratory-records.xlsx
author: Melissa Watkins
created: 2024-11-04 10:05
derived_from:
---

# Sheet: Run readings
A2: Reader handoff readings — Nov 20 internal handoff, Oct 22, 2024
B4: BCE-CE-2024-TBL-017-R01; E4: Melissa Watkins
B5: Nov 14, 2024; E5: Reader handoff readings Oct 22.csv

| Row | A: No. | B: Result ID | C: Concentration (ng/mL) | D: Acquisition date | E: Run | F: Acquisition time EDT | G: Source |
|---|---:|---|---:|---|---|---|---|
| 8 | 1 | OCT-22-01 | 4.68 | Oct 22, 2024 | OCT-22 | 11:32:00 | 2024-10-22_Post-service readings.csv |
| 9 | 2 | OCT-22-02 | 5.16 | Oct 22, 2024 | OCT-22 | 11:35:26 | 2024-10-22_Post-service readings.csv |
| 10 | 3 | OCT-22-03 | 4.91 | Oct 22, 2024 | OCT-22 | 11:39:03 | 2024-10-22_Post-service readings.csv |
| 11 | 4 | OCT-22-04 | 5.04 | Oct 22, 2024 | OCT-22 | 11:42:29 | 2024-10-22_Post-service readings.csv |

# Sheet: Run summary
A2: Reader handoff summary — Nov 20 internal handoff, Oct 22, 2024
B4: BCE-CE-2024-TBL-017-R01; E4: Melissa Watkins
B5: Nov 14, 2024; E5: CE-Reader-2, Oct 22 only

| Row | A: Group | B: Acquisition date | C: n | D: Mean (ng/mL) | E: Minimum (ng/mL) | F: Maximum (ng/mL) | G: Source |
|---|---|---|---|---|---|---|---|
| 8 | OCT-22 | Oct 22, 2024 | `=COUNT('Run readings'!C8:C11)` | `=AVERAGE('Run readings'!C8:C11)` | `=MIN('Run readings'!C8:C11)` | `=MAX('Run readings'!C8:C11)` | Reader handoff readings Oct 22.csv |

Display the mean to three decimals: n=4, mean 4.948 ng/mL, range 4.68–5.16 ng/mL. Acquisition times are EDT. The four rows are the Oct 22 post-service extract; R00 included Oct 21–22.
