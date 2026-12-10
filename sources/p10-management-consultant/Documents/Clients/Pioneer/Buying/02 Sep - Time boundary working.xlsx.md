---
path: Documents/Clients/Pioneer/Buying/02 Sep - Time boundary working.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---

# Pioneer — time boundary working

Connor Atkinson · For Neha Patel · 02 Sep 2025

## Sheet: Calendar

**Note above the table:** Pioneer Site 1 and Site 2 are closed on Saturday, Sunday and Monday 1 September. The preceding business day for Tuesday 2 September is Friday 29 August. This calendar starts on 29 August and supports the required dates shown on Boundary checks.

| Date | Site status | Previous business day |
|---|---|---|
| 2025-08-29 | Open | |
| 2025-08-30 | Closed | `=IF(B5="Open",A5,C5)` |
| 2025-08-31 | Closed | `=IF(B6="Open",A6,C6)` |
| 2025-09-01 | Closed | `=IF(B7="Open",A7,C7)` |
| 2025-09-02 | Open | `=IF(B8="Open",A8,C8)` |
| 2025-09-03 | Open | `=IF(B9="Open",A9,C9)` |
| 2025-09-04 | Open | `=IF(B10="Open",A10,C10)` |

## Sheet: Boundary checks

**Note above the table:** Worked examples for checking the cut-off, using illustrative quantities and change times. Use Calendar for Pioneer working dates. All times are EDT.

| Required date | Cut-off (EDT) | Change recorded (EDT) | First quantity (cases) | Revised quantity (cases) | Window | After-cut-off increase (cases) |
|---|---|---|---:|---:|---|---:|
| 2025-09-02 | `=INDEX(Calendar!$C$9:$C$11,MATCH(A5,Calendar!$A$9:$A$11,0))+TIME(15,0,0)` | 2025-08-29 15:00 | 40 | 50 | `=IF(C5<=B5,"Regular","After cut-off")` | `=IF(COUNT(D5:E5)<>2,"",IF(F5="After cut-off",MAX(0,E5-D5),0))` |
| 2025-09-02 | `=INDEX(Calendar!$C$9:$C$11,MATCH(A6,Calendar!$A$9:$A$11,0))+TIME(15,0,0)` | 2025-08-29 15:01 | 40 | 50 | `=IF(C6<=B6,"Regular","After cut-off")` | `=IF(COUNT(D6:E6)<>2,"",IF(F6="After cut-off",MAX(0,E6-D6),0))` |
| 2025-09-03 | `=INDEX(Calendar!$C$9:$C$11,MATCH(A7,Calendar!$A$9:$A$11,0))+TIME(15,0,0)` | 2025-09-02 15:01 | | 64 | `=IF(C7<=B7,"Regular","After cut-off")` | `=IF(COUNT(D7:E7)<>2,"",IF(F7="After cut-off",MAX(0,E7-D7),0))` |
| 2025-09-04 | `=INDEX(Calendar!$C$9:$C$11,MATCH(A8,Calendar!$A$9:$A$11,0))+TIME(15,0,0)` | 2025-09-03 14:47 | 28 | 34 | `=IF(C8<=B8,"Regular","After cut-off")` | `=IF(COUNT(D8:E8)<>2,"",IF(F8="After cut-off",MAX(0,E8-D8),0))` |

**Note below the table:** At 15:00 the first example is regular and there are zero cases to pass as a late increase. At 15:01 the second example has 10 additional cases after cut-off. Leave the increase blank when either quantity is unconfirmed and ask for the source. A quantity calculated here still needs the evidence and decision required by Rev 2.

## Workbook placement

Use row 1 for each sheet's title. Put the note above each table in a separate cell range beginning at A2. Put the column names alone on row 4. In Calendar use A4:C11 for the filter and A1:C11 for print. In Boundary checks use A4:G8 for the filter and A1:G10 for print, with the note below the table beginning at A10. Store the dates and times as Excel values so the lookup and comparison use the recorded dates as well as the clock times.
