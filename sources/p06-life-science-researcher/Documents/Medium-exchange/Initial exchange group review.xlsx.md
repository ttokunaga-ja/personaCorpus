---
path: Documents/Medium-exchange/Initial exchange group review.xlsx
kind: bennett-laboratory-records.xlsx
author: Melissa Watkins
derived_from: 
---

# Sheet: Run readings

A2: Initial exchange group readings
B4: BCE-CE-2025-TBL-022-R00 | E4: Melissa Watkins
B5: 2025-06-17 | D5: Source CSV | E5: 2025-06-17_Exchange readings.csv

| Row | A: No. | B: Sample ID | C: Concentration (ng/mL) | D: Measurement date | E: Round | F: Interval (h) | G: Source row |
|---:|---:|---|---:|---|---|---:|---:|
| 8 | 1 | MX24-01 | 9.88 | 2025-06-17 | MX-250617 | 24 | 2 |
| 9 | 2 | MX24-02 | 10.34 | 2025-06-17 | MX-250617 | 24 | 3 |
| 10 | 3 | MX24-03 | 9.45 | 2025-06-17 | MX-250617 | 24 | 4 |
| 11 | 4 | MX24-04 | 10.67 | 2025-06-17 | MX-250617 | 24 | 5 |
| 12 | 5 | MX24-05 | 10.02 | 2025-06-17 | MX-250617 | 24 | 6 |
| 13 | 6 | MX24-06 | 9.61 | 2025-06-17 | MX-250617 | 24 | 7 |
| 14 | 7 | MX24-07 | 10.51 | 2025-06-17 | MX-250617 | 24 | 8 |
| 15 | 8 | MX24-08 | 9.76 | 2025-06-17 | MX-250617 | 24 | 9 |
| 16 | 9 | MX24-09 | 10.19 | 2025-06-17 | MX-250617 | 24 | 10 |
| 17 | 10 | MX24-10 | 9.57 | 2025-06-17 | MX-250617 | 24 | 11 |
| 18 | 11 | MX48-01 | 10.88 | 2025-06-17 | MX-250617 | 48 | 12 |
| 19 | 12 | MX48-02 | 9.12 | 2025-06-17 | MX-250617 | 48 | 13 |
| 20 | 13 | MX48-03 | 10.42 | 2025-06-17 | MX-250617 | 48 | 14 |
| 21 | 14 | MX48-04 | 8.91 | 2025-06-17 | MX-250617 | 48 | 15 |
| 22 | 15 | MX48-05 | 10.15 | 2025-06-17 | MX-250617 | 48 | 16 |
| 23 | 16 | MX48-06 | 9.56 | 2025-06-17 | MX-250617 | 48 | 17 |
| 24 | 17 | MX48-07 | 11.07 | 2025-06-17 | MX-250617 | 48 | 18 |
| 25 | 18 | MX48-08 | 9.34 | 2025-06-17 | MX-250617 | 48 | 19 |
| 26 | 19 | MX48-09 | 10.62 | 2025-06-17 | MX-250617 | 48 | 20 |
| 27 | 20 | MX48-10 | 9.83 | 2025-06-17 | MX-250617 | 48 | 21 |
| 28 | 21 | MX72-01 | 6.36 | 2025-06-17 | MX-250617 | 72 | 22 |
| 29 | 22 | MX72-02 | 7.95 | 2025-06-17 | MX-250617 | 72 | 23 |
| 30 | 23 | MX72-03 | 8.75 | 2025-06-17 | MX-250617 | 72 | 24 |
| 31 | 24 | MX72-04 | 9.32 | 2025-06-17 | MX-250617 | 72 | 25 |
| 32 | 25 | MX72-05 | 9.77 | 2025-06-17 | MX-250617 | 72 | 26 |
| 33 | 26 | MX72-06 | 10.23 | 2025-06-17 | MX-250617 | 72 | 27 |
| 34 | 27 | MX72-07 | 10.45 | 2025-06-17 | MX-250617 | 72 | 28 |
| 35 | 28 | MX72-08 | 11.25 | 2025-06-17 | MX-250617 | 72 | 29 |
| 36 | 29 | MX72-09 | 12.27 | 2025-06-17 | MX-250617 | 72 | 30 |
| 37 | 30 | MX72-10 | 13.64 | 2025-06-17 | MX-250617 | 72 | 31 |

# Sheet: Run summary

A2: Initial exchange group review
B4: BCE-CE-2025-TBL-022-R00 | E4: Melissa Watkins
B5: 2025-06-17 | D5: Round | E5: MX-250617

| Row | A: Interval | B: Measurement date | C: n | D: Mean (ng/mL) | E: Sample SD (ng/mL) | F: CV | G: CV minus 15.0% (percentage points) |
|---:|---|---|---|---|---|---|---|
| 8 | 24 h | 2025-06-17 | =COUNT('Run readings'!C8:C17) | =AVERAGE('Run readings'!C8:C17) | =STDEV.S('Run readings'!C8:C17) | =E8/D8 | =(F8-15%)*100 |
| 9 | 48 h | 2025-06-17 | =COUNT('Run readings'!C18:C27) | =AVERAGE('Run readings'!C18:C27) | =STDEV.S('Run readings'!C18:C27) | =E9/D9 | =(F9-15%)*100 |
| 10 | 72 h | 2025-06-17 | =COUNT('Run readings'!C28:C37) | =AVERAGE('Run readings'!C28:C37) | =STDEV.S('Run readings'!C28:C37) | =E10/D10 | =(F10-15%)*100 |

CV is sample SD divided by the unrounded mean; display CV to one decimal percent. Criterion: CV ≤15.0%. Difference is in percentage points.

On June 17, Patricia Jensen and Melissa Watkins checked observation sheet BCE-CE-2025-LAB-023-R00 against preparation registers BCE-CE-2025-LAB-021-R00 and LAB-022-R00. In each interval, labels 01–05 were prepared June 12 and 06–10 June 13. The 72 h CV is 21.0%, 6.0 percentage points above the criterion. The preparation dates alone do not establish the cause. For Patricia and Lauren.

