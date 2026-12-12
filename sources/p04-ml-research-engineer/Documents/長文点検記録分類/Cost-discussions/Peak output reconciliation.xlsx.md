---
path: Documents/長文点検記録分類/Cost-discussions/Peak output reconciliation.xlsx
kind: mercer-adjudication.xlsx
author: Vanessa Nguyen
derived_from:
---
# Peak output reconciliation

## Sheet: Adjudication

A2: Noon arrival cohort — second-read output reconciliation  
B3: MDR-LDI-20260914-AW-01-R01  
E3: September 14, 2026  
B4: Vanessa Nguyen  
E4: Second-read run; accepted 12:00:00–12:14:59 virtual PDT; 360 original records

Row 5 headers A:F: `Record key`, `Accepted`, `Initial output`, `Final output`, `Second read`, `Initial to final (seconds)`. Rows 6–365 contain LD-0545 through LD-0904 in arrival order from Inspection replay timings.csv, Second read. B:D are Excel time values; E is Yes when second_start is present and No otherwise. F6 is `=(D6-C6)*86400`, filled down through F365. All times on the same day. The detailed timings are determined by the full replay sequence in that CSV's source, including records arriving before noon; do not restart the worker at noon.

| Excel row | Record key | Accepted | Initial output | Final output | Second read | Initial to final (seconds) |
|---:|---|---|---|---|---|---|
| 6 | LD-0545 | 12:00:00 | 12:00:04 | 12:00:04 | No | `=(D6-C6)*86400` → 0 |
| 7 | LD-0546 | 12:00:02 | 12:00:07 | 12:00:07 | No | `=(D7-C7)*86400` → 0 |
| 8 | LD-0547 | 12:00:05 | 12:00:10 | 12:00:10 | No | `=(D8-C8)*86400` → 0 |
| 9 | LD-0548 | 12:00:07 | 12:00:13 | 12:00:24 | Yes | `=(D9-C9)*86400` → 11 |
| 10 | LD-0549 | 12:00:10 | 12:00:16 | 12:00:16 | No | `=(D10-C10)*86400` → 0 |
| 11 | LD-0550 | 12:00:12 | 12:00:19 | 12:00:19 | No | `=(D11-C11)*86400` → 0 |
| 12 | LD-0551 | 12:00:15 | 12:00:27 | 12:00:27 | No | `=(D12-C12)*86400` → 0 |
| 13 | LD-0552 | 12:00:17 | 12:00:30 | 12:00:50 | Yes | `=(D13-C13)*86400` → 20 |
| 14 | LD-0553 | 12:00:20 | 12:00:33 | 12:00:33 | No | `=(D14-C14)*86400` → 0 |
| 181 | LD-0720 | 12:07:17 | 12:11:09 | 12:17:05 | Yes | `=(D181-C181)*86400` → 356 |

## Sheet: Summary

| Cell | Measure | Formula | Expected value |
|---|---|---|---:|
| B2 | Noon arrivals | `=COUNTA(Adjudication!A6:A365)` | 360 |
| B3 | Second reads | `=COUNTIF(Adjudication!E6:E365,"Yes")` | 90 |
| B4 | Initial outputs before 12:15 | `=COUNTIF(Adjudication!C6:C365,"<"&TIME(12,15,0))` | 236 |
| B5 | Final outputs before 12:15 | `=COUNTIF(Adjudication!D6:D365,"<"&TIME(12,15,0))` | 215 |
| B6 | Initial elapsed p95, seconds | `=PERCENTILE.INC` is not used; sort the 360 values `(C-B)*86400` ascending and take value 342 | 450 |
| B7 | Final elapsed p95, seconds | Sort the 360 values `(D-B)*86400` ascending and take value 342 | 817 |

For B6 and B7 place initial and final elapsed seconds in helper columns A and B of a `Durations` sheet, rows 2–361, using `=(Adjudication!C6-Adjudication!B6)*86400` and `=(Adjudication!D6-Adjudication!B6)*86400`, filled down. B6 is `=SMALL(Durations!A2:A361,342)` and B7 is `=SMALL(Durations!B2:B361,342)`. The nearest-rank convention selects the 342nd of 360, without interpolation. The 21-record difference between initial and final counts is not an additional arrival cohort.
