---
path: Documents/Internal-review/30 Jul - Median verification note.docx
kind: holt-review-memo.docx
author: Deepa Desai
derived_from:
---
# Median verification

Document: HRA-MEA-BUY-REV-2025-002 v1.0  
Date: 30 Jul 2025  
Prepared by: Deepa Desai  
To: Connor Atkinson and Nicholas Hargreaves  
Subject: Independent check of Meadowbank approval timings

## Result

Connor, I reproduce 5.0 and 3.2 calendar days from the two sets of eligible purchasing lines in HRA-MEA-BUY-TIM-2025-001 v1.0. Each value is the middle of 11 elapsed times pooled across the three sites. The totals reconcile to 13 extracted lines, less two excluded, in each period.

## Recalculation

I matched the extracts to the workbook on site code and purchasing line reference, and checked the five queried lines against Colin's 29 July reply. For each confirmed pair I subtracted the original receipt timestamp from the purchasing decision timestamp on the same BST basis. I sorted the resulting intervals within each receipt window and read the sixth value, with five values on either side of that position.

| Receipt window | Sorted eligible intervals in 24-hour days | Sixth value |
|---|---|---|
| 20 May–13 Jun 2025 | 3, 4, 4.5, 5, 5, 5, 5.5, 7, 8, 9, 10 | 120 hours (5.0 days) |
| 01–18 Jul 2025 | 1.5, 2.5, 3, 3.1, 3.2, 3.2, 3.5, 4, 4.5, 5, 6 | 76 hours 48 minutes (3.2 days) |

Site 02 / P-109 is one of the two trial lines tied at 76 hours 48 minutes. From 07 July at 09:00 to 10 July at 09:00 is 72 hours. From there to the decision at 13:48 is another 4 hours 48 minutes. Colin confirmed that the 18:03 entry was made later that day. The approval timestamp in the extract stands.

## Exclusions checked

| Line | Evidence and treatment |
|---|---|
| Site 02 / B-091 | Receipt copy gives a date alone. No verified start time. |
| Site 03 / B-097 | Extract shows approval before receipt. The facility could not establish the correct order. |
| Site 01 / P-116 | Approval still pending at the 25 July extract position. No end time at cut-off. |
| Site 03 / P-118 | Approval recorded, but the facility could not locate the receipt copy. No verified start time. |

All four elapsed cells are blank and contribute neither a count nor a zero to the median. The included counts by site are 3, 3 and 5 in both windows. The withdrawn v0.2 gave the three site medians equal weight and displayed 5.7 and 3.4 days. Use the pooled distribution for the results meeting.

## Results meeting comparison

Nicholas, please put the receipt windows and the 11 included lines per window next to the medians, with the four exclusions visible. Define a calendar day as 24 elapsed hours from receipt to purchase approval, including time over weekends and shift changes. The endpoint is the decision. Later ledger entry and release to ordering are outside the interval.
