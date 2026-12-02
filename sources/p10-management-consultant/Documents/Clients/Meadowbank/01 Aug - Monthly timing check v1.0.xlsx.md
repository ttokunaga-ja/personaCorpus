---
path: Documents/Clients/Meadowbank/01 Aug - Monthly timing check v1.0.xlsx
kind: holt-whitfield-pilot.xlsx
author: Connor Atkinson
derived_from:
---
# Monthly purchasing timing check

For Colin Houghton and facility administrative staff. On each sheet the management fields are A4 HRA-MEA-BUY-TIM-2025-002 v1.0, D4 01 Aug 2025 (date) and F4 Connor Atkinson.

## Sheet: Worked examples

A2: July worked examples

| Row | A: Ref. | B: Purchasing line ref | C: Period | D: Site code | E: Received at (BST) | F: Purchase approved at (BST) | G: Treatment / evidence | H: Elapsed days |
|---|---:|---|---|---|---|---|---|---|
| 7 | 1 | P-109 | July example | Site 02 | 07 Jul 2025 09:00 | 10 Jul 2025 13:48 | Included | `=IF(AND(G7="Included",ISNUMBER(E7),ISNUMBER(F7),F7>=E7),F7-E7,"")` |
| 8 | 2 | P-116 | July example | Site 01 | 18 Jul 2025 10:00 | | Awaiting approval | `=IF(AND(G8="Included",ISNUMBER(E8),ISNUMBER(F8),F8>=E8),F8-E8,"")` |

A9:H9: P-109 takes 76 hours 48 minutes (3.2 calendar days). Colin confirmed on 29 July that 13:48 was the decision. The 18:03 entry on 10 July is outside the measured interval.

A10:H10: P-116 was awaiting approval at 25 July 16:50 BST. Its approval and elapsed days are blank. The Monthly summary draws from August inputs alone.

## Sheet: August inputs

A2: August 2025 purchasing receipts

Row 6 in column order: A Ref., B Purchasing line ref, C Receipt month, D Site code, E Received at (BST), F Purchase approved at (BST), G Treatment / evidence, H Elapsed days.

Rows 7–106 are the input range. A:G are empty on issue. H7 contains `=IF(AND(G7="Included",ISNUMBER(E7),ISNUMBER(F7),F7>=E7),F7-E7,"")`. Fill H8:H106 with that formula using relative row references throughout, ending with `=IF(AND(G106="Included",ISNUMBER(E106),ISNUMBER(F106),F106>=E106),F106-E106,"")`. Every elapsed cell displays blank on issue. E and F hold Excel date-time values when the full original timestamp is confirmed. Use the unrounded elapsed interval for the median and show days to one decimal place.

A107:H107: Enter August receipts from Site 01, Site 02 and Site 03, one row for each site code and purchasing line reference. Record the month as Aug 2025 in C. Use the position at 12:00 BST on 04 September.

A108:H108: In E enter the original timestamp on the receipt copy and in F the purchasing decision timestamp in the approval ledger. Use BST for both. One calendar day is 24 elapsed hours, including weekends and time between shifts.

A109:H109: Use Included in G only after confirming both original times in order as at the cut-off. Use Awaiting approval for open approvals and leave F empty. For other unresolved records, give the reason in G, such as Receipt date only, Receipt time missing or Time order unconfirmed.

A110:H110: Leave an unconfirmed endpoint empty and keep confirmed endpoints visible. Refer the site code and line reference to Colin for each unresolved line.

## Sheet: Monthly summary

A2: August 2025 combined timing check

| Row | A: Cohort | B: Sites | C: Observation window | D: Start event | E: End event | F: Included cases | G: Median days | H: Basis |
|---|---|---|---|---|---|---|---|
| 7 | August receipts | Site 01–03 | 01–31 Aug 2025, position at 04 Sep 12:00 BST | Facility receipt | Purchasing decision | `=COUNT('August inputs'!H7:H106)` | `=IF(F7=0,"",MEDIAN('August inputs'!H7:H106))` | All eligible lines pooled. 24 elapsed hours per day. |

A8:H8: Facility staff provide the four agreed fields and unresolved line references to Colin for the 04 September cut-off. Colin will check the first combined return on 05 September, follow up original times and review awaiting approvals separately from missing or uncertain times.

A9:H9: August has no entries on issue. F7 shows 0 eligible lines and G7 is blank. Check for duplicate site and line pairs before reading the summary. If more input rows are needed, insert them above the input notes, extend column H and check both summary ranges before calculating the monthly figure.
