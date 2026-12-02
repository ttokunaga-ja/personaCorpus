---
path: Documents/Change-decisions/August closeout evidence.xlsx
kind: brt-closeout-evidence.xlsx
author: Daniel Jennings
derived_from:
---
# Closeout evidence

Both sheets: B3 BRT-CD-20250828-001; E3 Daniel Jennings; B4 28 Aug 2025; E4 Fare Payments changes marked Complete 10 Jul–22 Aug 2025. For Matthew Pickering and Anjali Shah. All timestamps UTC.

## Night

Row 6 headings: Change | Check | Observed UTC | Checker | Result | Retained entry

| Row | Change | Check | Observed UTC | Checker | Result | Retained entry |
|---|---|---|---|---|---|---|
| 7 | CHG-4172 | Fallback | 2025-07-15 19:34 | Matthew Pickering | Verified | CHG-4172-F |
| 8 | CHG-4172 | First watched checkout | 2025-07-15 19:42 | Matthew Pickering | Verified | CHG-4172-C |
| 9 | CHG-4172 | Second-engineer readback | 2025-07-15 19:46 | Daniel Jennings | Verified | CHG-4172-R |
| 10 | CHG-4211 | Fallback | 2025-07-23 19:14 | Daniel Jennings | Verified | CHG-4211-F |
| 11 | CHG-4211 | First watched checkout | 2025-07-23 19:24 | Daniel Jennings | Verified | CHG-4211-C |
| 12 | CHG-4211 | Second-engineer readback | 2025-07-23 19:27 | Matthew Pickering | Verified | CHG-4211-R |
| 13 | CHG-4263 | Fallback | 2025-07-31 20:02 | Matthew Pickering | Verified | CHG-4263-F |
| 14 | CHG-4263 | First watched checkout | 2025-07-31 20:11 | Matthew Pickering | Verified | CHG-4263-C |
| 15 | CHG-4263 | Second-engineer readback | 2025-07-31 20:15 | Carys Morgan | Verified | CHG-4263-R |
| 16 | CHG-4304 | Fallback | 2025-08-07 19:48 | Matthew Pickering | Verified | CHG-4304-F |
| 17 | CHG-4304 | First watched checkout | 2025-08-07 19:57 | Matthew Pickering | Verified | CHG-4304-C |
| 18 | CHG-4304 | Second-engineer readback | 2025-08-07 20:02 | Andrew Cartwright | Verified | CHG-4304-R |
| 19 | CHG-4368 | Fallback |  |  | Pending |  |
| 20 | CHG-4368 | First watched checkout |  |  | Pending |  |
| 21 | CHG-4368 | Second-engineer readback |  |  | Pending |  |
| 22 | CHG-4412 | Fallback | 2025-08-22 17:46 | Daniel Jennings | Verified | CHG-4412-F |
| 23 | CHG-4412 | First watched checkout | 2025-08-22 17:53 | Daniel Jennings | Verified | CHG-4412-C |
| 24 | CHG-4412 | Second-engineer readback | 2025-08-22 17:56 | Matthew Pickering | Verified | CHG-4412-R |

Row 25: A25 Verified checks; E25 `=COUNTIF(E7:E24,"Verified")`; F25 of 18.
Row 26: A26 Changes with all three verified; E26 `=IF(COUNTIF(E7:E9,"Verified")=3,1,0)+IF(COUNTIF(E10:E12,"Verified")=3,1,0)+IF(COUNTIF(E13:E15,"Verified")=3,1,0)+IF(COUNTIF(E16:E18,"Verified")=3,1,0)+IF(COUNTIF(E19:E21,"Verified")=3,1,0)+IF(COUNTIF(E22:E24,"Verified")=3,1,0)`; F26 of 6.
Row 27 note: CHG-4368 RR-2 is the original register Complete stamp at 20:49 UTC on 20 August, not a night check. Later observations appear on Follow-up and do not resolve the night.

## Follow-up

Row 6 headings: Change | Observed UTC | Entered UTC | Checker | Outcome | Record

| Row | Change | Observed UTC | Entered UTC | Checker | Outcome | Record |
|---|---|---|---|---|---|---|
| 7 | CHG-4368 | 2025-08-21 07:12 | 2025-08-21 07:12 | Andrew Cartwright | Accepted checkout, morning round | CHG-4368 retained record, AM-1 |
| 8 | CHG-4368 | 2025-08-28 09:18 | 2025-08-28 09:32 | Daniel Jennings | Accepted checkout, controlled service check | CHG-4368 verification addendum, V-1 |

Row 9 note: Both observations are later than the 20 August night. The three night checks remain Pending.
