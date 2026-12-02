---
path: Documents/上清測定再現性試験/Plans/September repeat readings.xlsx
kind: bennett-laboratory-records.xlsx
author: Melissa Watkins
derived_from:
---

For Anthony Mendoza

Both sheets use the same management fields: B4 BCE-CE-2024-TBL-016-R00, E4 Melissa Watkins, B5 Sep 16, 2024 (date), E5 CE-Reader-2 · Sep 10 and Sep 12, 2024. D5 is Scope.

## By day and condition

A2: September repeat — by day and condition

Header at row 7, followed by data at rows 8–15. Column A contains dates. Columns C–F contain formulas.

| Measured date | Condition | Reviewed n | Above 15% | Within 15% | Above rate | Source |
|---|---|---|---|---|---|---|
| 2024-09-10 | Reference | `=COUNTIFS('September readings'!$D$8:$D$31,A8,'September readings'!$E$8:$E$31,B8)` | `=COUNTIFS('September readings'!$D$8:$D$31,A8,'September readings'!$E$8:$E$31,B8,'September readings'!$F$8:$F$31,">15%")` | `=C8-D8` | `=IF(C8=0,"",D8/C8)` | September readings 8–11 |
| 2024-09-10 | Buffered | `=COUNTIFS('September readings'!$D$8:$D$31,A9,'September readings'!$E$8:$E$31,B9)` | `=COUNTIFS('September readings'!$D$8:$D$31,A9,'September readings'!$E$8:$E$31,B9,'September readings'!$F$8:$F$31,">15%")` | `=C9-D9` | `=IF(C9=0,"",D9/C9)` | September readings 12–15 |
| 2024-09-10 | Supplemented | `=COUNTIFS('September readings'!$D$8:$D$31,A10,'September readings'!$E$8:$E$31,B10)` | `=COUNTIFS('September readings'!$D$8:$D$31,A10,'September readings'!$E$8:$E$31,B10,'September readings'!$F$8:$F$31,">15%")` | `=C10-D10` | `=IF(C10=0,"",D10/C10)` | September readings 16–19 |
| 2024-09-10 | Day total | `=COUNTIFS('September readings'!$D$8:$D$31,A11)` | `=COUNTIFS('September readings'!$D$8:$D$31,A11,'September readings'!$F$8:$F$31,">15%")` | `=C11-D11` | `=IF(C11=0,"",D11/C11)` | September readings 8–19 |
| 2024-09-12 | Reference | `=COUNTIFS('September readings'!$D$8:$D$31,A12,'September readings'!$E$8:$E$31,B12)` | `=COUNTIFS('September readings'!$D$8:$D$31,A12,'September readings'!$E$8:$E$31,B12,'September readings'!$F$8:$F$31,">15%")` | `=C12-D12` | `=IF(C12=0,"",D12/C12)` | September readings 20–23 |
| 2024-09-12 | Buffered | `=COUNTIFS('September readings'!$D$8:$D$31,A13,'September readings'!$E$8:$E$31,B13)` | `=COUNTIFS('September readings'!$D$8:$D$31,A13,'September readings'!$E$8:$E$31,B13,'September readings'!$F$8:$F$31,">15%")` | `=C13-D13` | `=IF(C13=0,"",D13/C13)` | September readings 24–27 |
| 2024-09-12 | Supplemented | `=COUNTIFS('September readings'!$D$8:$D$31,A14,'September readings'!$E$8:$E$31,B14)` | `=COUNTIFS('September readings'!$D$8:$D$31,A14,'September readings'!$E$8:$E$31,B14,'September readings'!$F$8:$F$31,">15%")` | `=C14-D14` | `=IF(C14=0,"",D14/C14)` | September readings 28–31 |
| 2024-09-12 | Day total | `=COUNTIFS('September readings'!$D$8:$D$31,A15)` | `=COUNTIFS('September readings'!$D$8:$D$31,A15,'September readings'!$F$8:$F$31,">15%")` | `=C15-D15` | `=IF(C15=0,"",D15/C15)` | September readings 20–31 |

A16 note: The criterion applies to each reported within-sample CV. A CV of 15% is within criterion. The sole result above criterion is RPT-240910-07 (16%).

Summary check outside the sheet: Each condition has four readings per date. In condition order, the above-limit counts are 0/1/0 on Sep 10 and 0/0/0 on Sep 12, giving day totals of 1/12 and 0/12.

## September readings

A2: September repeat — original readings

Header at row 7, followed by data at rows 8–31. Column D contains dates. Column F contains numeric percentages (16% is stored as 0.16).

| No. | Full record ID | Result (ng/mL) | Measured date | Condition | Reported CV | Source CSV / row |
|---:|---|---:|---|---|---:|---|
| 1 | RPT-240910-01 | 7.08 | 2024-09-10 | Reference | 9% | 2024-09-10_Repeat readings.csv / 2 |
| 2 | RPT-240910-02 | 7.19 | 2024-09-10 | Reference | 11% | 2024-09-10_Repeat readings.csv / 3 |
| 3 | RPT-240910-03 | 7.03 | 2024-09-10 | Reference | 10% | 2024-09-10_Repeat readings.csv / 4 |
| 4 | RPT-240910-04 | 7.22 | 2024-09-10 | Reference | 12% | 2024-09-10_Repeat readings.csv / 5 |
| 5 | RPT-240910-05 | 7.27 | 2024-09-10 | Buffered | 10% | 2024-09-10_Repeat readings.csv / 6 |
| 6 | RPT-240910-06 | 7.31 | 2024-09-10 | Buffered | 13% | 2024-09-10_Repeat readings.csv / 7 |
| 7 | RPT-240910-07 | 7.18 | 2024-09-10 | Buffered | 16% | 2024-09-10_Repeat readings.csv / 8 |
| 8 | RPT-240910-08 | 7.35 | 2024-09-10 | Buffered | 12% | 2024-09-10_Repeat readings.csv / 9 |
| 9 | RPT-240910-09 | 7.44 | 2024-09-10 | Supplemented | 11% | 2024-09-10_Repeat readings.csv / 10 |
| 10 | RPT-240910-10 | 7.37 | 2024-09-10 | Supplemented | 12% | 2024-09-10_Repeat readings.csv / 11 |
| 11 | RPT-240910-11 | 7.51 | 2024-09-10 | Supplemented | 14% | 2024-09-10_Repeat readings.csv / 12 |
| 12 | RPT-240910-12 | 7.46 | 2024-09-10 | Supplemented | 13% | 2024-09-10_Repeat readings.csv / 13 |
| 13 | RPT-240912-01 | 7.16 | 2024-09-12 | Reference | 10% | 2024-09-12_Repeat readings.csv / 2 |
| 14 | RPT-240912-02 | 7.04 | 2024-09-12 | Reference | 9% | 2024-09-12_Repeat readings.csv / 3 |
| 15 | RPT-240912-03 | 7.23 | 2024-09-12 | Reference | 11% | 2024-09-12_Repeat readings.csv / 4 |
| 16 | RPT-240912-04 | 7.11 | 2024-09-12 | Reference | 12% | 2024-09-12_Repeat readings.csv / 5 |
| 17 | RPT-240912-05 | 7.36 | 2024-09-12 | Buffered | 11% | 2024-09-12_Repeat readings.csv / 6 |
| 18 | RPT-240912-06 | 7.25 | 2024-09-12 | Buffered | 15% | 2024-09-12_Repeat readings.csv / 7 |
| 19 | RPT-240912-07 | 7.29 | 2024-09-12 | Buffered | 12% | 2024-09-12_Repeat readings.csv / 8 |
| 20 | RPT-240912-08 | 7.40 | 2024-09-12 | Buffered | 13% | 2024-09-12_Repeat readings.csv / 9 |
| 21 | RPT-240912-09 | 7.42 | 2024-09-12 | Supplemented | 10% | 2024-09-12_Repeat readings.csv / 10 |
| 22 | RPT-240912-10 | 7.54 | 2024-09-12 | Supplemented | 11% | 2024-09-12_Repeat readings.csv / 11 |
| 23 | RPT-240912-11 | 7.39 | 2024-09-12 | Supplemented | 12% | 2024-09-12_Repeat readings.csv / 12 |
| 24 | RPT-240912-12 | 7.48 | 2024-09-12 | Supplemented | 14% | 2024-09-12_Repeat readings.csv / 13 |

A32 note: Source row counts the CSV header as line 1. The original exports are in Downloads. Use Repeat receipt crosswalk.tsv to trace each full ID to its signed work sheet.
