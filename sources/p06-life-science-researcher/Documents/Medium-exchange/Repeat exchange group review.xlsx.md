---
path: Documents/Medium-exchange/Repeat exchange group review.xlsx
kind: bennett-laboratory-records.xlsx
author: Melissa Watkins
derived_from: 
---

# Sheet: Run readings

A2: Repeat exchange group readings
B4: BCE-CE-2025-TBL-024-R00 | E4: Melissa Watkins
B5: 2025-06-26 | D5: Source CSV | E5: 2025-06-26_Exchange readings.csv

| Row | A: No. | B: Sample ID | C: Concentration (ng/mL) | D: Measurement date | E: Round | F: Interval (h) | G: Source row |
|---:|---:|---|---:|---|---|---:|---:|
| 8 | 1 | MX24-01 | 10.40 | 2025-06-26 | MX-250626 | 24 | 2 |
| 9 | 2 | MX24-02 | 9.08 | 2025-06-26 | MX-250626 | 24 | 3 |
| 10 | 3 | MX24-03 | 10.92 | 2025-06-26 | MX-250626 | 24 | 4 |
| 11 | 4 | MX24-04 | 9.60 | 2025-06-26 | MX-250626 | 24 | 5 |
| 12 | 5 | MX24-05 | 10.13 | 2025-06-26 | MX-250626 | 24 | 6 |
| 13 | 6 | MX24-06 | 8.81 | 2025-06-26 | MX-250626 | 24 | 7 |
| 14 | 7 | MX24-07 | 10.66 | 2025-06-26 | MX-250626 | 24 | 8 |
| 15 | 8 | MX24-08 | 9.87 | 2025-06-26 | MX-250626 | 24 | 9 |
| 16 | 9 | MX24-09 | 11.19 | 2025-06-26 | MX-250626 | 24 | 10 |
| 17 | 10 | MX24-10 | 9.34 | 2025-06-26 | MX-250626 | 24 | 11 |
| 18 | 11 | MX48-01 | 10.99 | 2025-06-26 | MX-250626 | 48 | 12 |
| 19 | 12 | MX48-02 | 8.61 | 2025-06-26 | MX-250626 | 48 | 13 |
| 20 | 13 | MX48-03 | 10.20 | 2025-06-26 | MX-250626 | 48 | 14 |
| 21 | 14 | MX48-04 | 11.78 | 2025-06-26 | MX-250626 | 48 | 15 |
| 22 | 15 | MX48-05 | 9.41 | 2025-06-26 | MX-250626 | 48 | 16 |
| 23 | 16 | MX48-06 | 10.59 | 2025-06-26 | MX-250626 | 48 | 17 |
| 24 | 17 | MX48-07 | 8.22 | 2025-06-26 | MX-250626 | 48 | 18 |
| 25 | 18 | MX48-08 | 11.39 | 2025-06-26 | MX-250626 | 48 | 19 |
| 26 | 19 | MX48-09 | 9.80 | 2025-06-26 | MX-250626 | 48 | 20 |
| 27 | 20 | MX48-10 | 9.01 | 2025-06-26 | MX-250626 | 48 | 21 |
| 28 | 21 | MX72-01 | 11.73 | 2025-06-26 | MX-250626 | 72 | 22 |
| 29 | 22 | MX72-02 | 8.27 | 2025-06-26 | MX-250626 | 72 | 23 |
| 30 | 23 | MX72-03 | 13.12 | 2025-06-26 | MX-250626 | 72 | 24 |
| 31 | 24 | MX72-04 | 9.65 | 2025-06-26 | MX-250626 | 72 | 25 |
| 32 | 25 | MX72-05 | 7.57 | 2025-06-26 | MX-250626 | 72 | 26 |
| 33 | 26 | MX72-06 | 10.35 | 2025-06-26 | MX-250626 | 72 | 27 |
| 34 | 27 | MX72-07 | 6.88 | 2025-06-26 | MX-250626 | 72 | 28 |
| 35 | 28 | MX72-08 | 12.43 | 2025-06-26 | MX-250626 | 72 | 29 |
| 36 | 29 | MX72-09 | 8.96 | 2025-06-26 | MX-250626 | 72 | 30 |
| 37 | 30 | MX72-10 | 11.04 | 2025-06-26 | MX-250626 | 72 | 31 |

# Sheet: Run summary

A2: Repeat exchange group review
B4: BCE-CE-2025-TBL-024-R00 | E4: Melissa Watkins
B5: 2025-06-26 | D5: Round | E5: MX-250626

| Row | A: Interval | B: Measurement date | C: n | D: Mean (ng/mL) | E: Sample SD (ng/mL) | F: CV | G: CV minus 15.0% (percentage points) |
|---:|---|---|---|---|---|---|---|
| 8 | 24 h | 2025-06-26 | =COUNT('Run readings'!C8:C17) | =AVERAGE('Run readings'!C8:C17) | =STDEV.S('Run readings'!C8:C17) | =E8/D8 | =(F8-15%)*100 |
| 9 | 48 h | 2025-06-26 | =COUNT('Run readings'!C18:C27) | =AVERAGE('Run readings'!C18:C27) | =STDEV.S('Run readings'!C18:C27) | =E9/D9 | =(F9-15%)*100 |
| 10 | 72 h | 2025-06-26 | =COUNT('Run readings'!C28:C37) | =AVERAGE('Run readings'!C28:C37) | =STDEV.S('Run readings'!C28:C37) | =E10/D10 | =(F10-15%)*100 |

CV is sample SD divided by the unrounded mean; display CV to one decimal percent. Criterion: CV ≤15.0%. Difference is in percentage points.

All 30 entries were prepared June 23. The 24, 48 and 72 h CVs are 8.0%, 12.0% and 21.0%, respectively; their differences from the criterion are −7.0, −3.0 and +6.0 percentage points. For Patricia and Lauren.

