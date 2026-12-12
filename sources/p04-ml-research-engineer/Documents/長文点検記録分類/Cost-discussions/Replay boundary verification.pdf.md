---
path: Documents/長文点検記録分類/Cost-discussions/Replay boundary verification.pdf
kind: tex:mercer-research-brief.cls
author: Emily Chen
derived_from:
---
# Replay boundary verification

Document ID: MDR-LDI-20260916-RM-01-R01  
Issued: September 16, 2026  
Author: Emily Chen  
To: Vanessa Nguyen and Brandon Romero

## Three boundary records

I checked the second-read run against the record-level replay timings and compared the window totals with Brandon's arrivals and finishes table. Times below are virtual PDT. An interval includes its start and excludes its end; acceptance and final output are assigned independently, so a record can belong to different arrival and output windows.

| Record | Accepted | Arrival window | Final output | Output window | Boundary check |
|---|---|---|---|---|---|
| LD-0544 | 11:59:53 | 11:45–12:00 | 12:00:01 | 12:00–12:15 | Arrived before noon; finishes in the next window. |
| LD-0905 | 12:15:00 | 12:15–12:30 | 12:22:59 | 12:15–12:30 | An arrival exactly at 12:15 belongs to the new window. |
| LD-2400 | 14:59:53 | 14:45–15:00 | 15:00:01 | 15:00–15:15 | Final output falls in the window after arrivals end. |

These three records are outside the noon-arrival detail in the reconciliation workbook, which covers LD-0545 through LD-0904. Their times are checked in the replay timings; the workbook is evidence for the noon arrival cohort, not for these three individual rows.

## Why 216 and 215 both describe noon

The window table counts all final outputs at or after 12:00 and before 12:15, irrespective of arrival time: 216 in the second-read run. The reconciliation workbook instead follows the 360 records accepted during that same interval. Of those, 215 have a final output before 12:15.

| Contribution to 12:00–12:15 final outputs | Records |
|---|---:|
| Accepted in 12:00–12:15 and finished before 12:15 | 215 |
| Accepted in 11:45–12:00, finished in 12:00–12:15: LD-0544 | 1 |
| All final outputs in 12:00–12:15 | 216 |

The one-record difference is a change of grouping, not a missing output. LD-0905 is excluded from the noon arrival cohort because its acceptance is exactly at the next boundary. Keep the 15:00–15:15 row when totaling the run: LD-2400's final output is there even though that window has no arrivals. The two counts address different questions and should retain their labels when quoted.
