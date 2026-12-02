---
path: Documents/Clients/Meadowbank/05 Sep - August timing check v0.1.xlsx
kind: holt-whitfield-pilot.xlsx
author: Connor Atkinson
derived_from:
---
# August purchasing timing check

Prepared for Colin Houghton, Meadowbank Care Cooperative. Both sheets carry A4: HRA-MEA-BUY-TIM-2025-003 v0.1, D4: 05 Sep 2025 (date), F4: Connor Atkinson. The footer uses the same number, date and author.

## Sheet: August inputs

A2: August 2025 purchasing receipts — provisional timing

Row 6 contains the headings. E and F hold Excel date-time values in BST for full timestamps. Keep the date-only entry in E25 as text so it retains its original precision. Empty fields in E and F remain empty.

| Row | A: Ref. | B: Purchasing line ref | C: Receipt month | D: Site code | E: Received at (BST) | F: Purchase approved at (BST) | G: Treatment | H: Elapsed days |
|---:|---:|---|---|---|---|---|---|---|
| 7 | 1 | A-201 | Aug 2025 | Site 01 | 2025-08-06 09:00 | 2025-08-08 10:00 | Included | Formula H7 below |
| 8 | 2 | A-202 | Aug 2025 | Site 01 | 2025-08-07 11:00 | 2025-08-08 10:00 | Included | Fill down |
| 9 | 3 | A-203 | Aug 2025 | Site 01 | 2025-08-12 10:00 | 2025-08-14 14:00 | Included | Fill down |
| 10 | 4 | A-204 | Aug 2025 | Site 01 | 2025-08-13 09:30 | 2025-08-14 14:00 | Included | Fill down |
| 11 | 5 | A-205 | Aug 2025 | Site 01 | 2025-08-04 09:00 | 2025-08-05 11:00 | Included | Fill down |
| 12 | 6 | A-206 | Aug 2025 | Site 01 | 2025-08-11 14:00 | 2025-08-12 10:00 | Included | Fill down |
| 13 | 7 | A-207 | Aug 2025 | Site 01 | 2025-08-18 09:00 | 2025-08-19 12:00 | Included | Fill down |
| 14 | 8 | A-208 | Aug 2025 | Site 01 | 2025-08-22 11:00 | 2025-08-25 09:00 | Included | Fill down |
| 15 | 9 | A-209 | Aug 2025 | Site 01 | 2025-08-29 11:20 | | Awaiting approval | Fill down |
| 16 | 10 | A-210 | Aug 2025 | Site 01 | 2025-08-28 10:00 | 2025-08-29 15:00 | Included | Fill down |
| 17 | 11 | A-221 | Aug 2025 | Site 02 | 2025-08-18 09:15 | 2025-08-20 15:15 | Included | Fill down |
| 18 | 12 | A-222 | Aug 2025 | Site 02 | 2025-08-19 13:00 | 2025-08-20 15:15 | Included | Fill down |
| 19 | 13 | A-223 | Aug 2025 | Site 02 | 2025-08-20 09:00 | 2025-08-21 10:00 | Included | Fill down |
| 20 | 14 | A-224 | Aug 2025 | Site 02 | 2025-08-21 13:00 | 2025-08-22 12:00 | Included | Fill down |
| 21 | 15 | A-225 | Aug 2025 | Site 02 | 2025-08-05 10:00 | 2025-08-06 14:00 | Included | Fill down |
| 22 | 16 | A-226 | Aug 2025 | Site 02 | 2025-08-08 09:00 | 2025-08-11 11:00 | Included | Fill down |
| 23 | 17 | A-227 | Aug 2025 | Site 02 | 2025-08-12 11:00 | 2025-08-13 13:00 | Included | Fill down |
| 24 | 18 | A-228 | Aug 2025 | Site 02 | 2025-08-25 09:00 | 2025-08-26 16:00 | Included | Fill down |
| 25 | 19 | A-229 | Aug 2025 | Site 02 | 2025-08-27 | 2025-08-29 10:00 | Receipt date only | Fill down |
| 26 | 20 | A-230 | Aug 2025 | Site 02 | 2025-08-29 09:00 | 2025-09-01 10:00 | Included | Fill down |
| 27 | 21 | A-241 | Aug 2025 | Site 03 | 2025-08-04 10:00 | 2025-08-05 15:00 | Included | Fill down |
| 28 | 22 | A-242 | Aug 2025 | Site 03 | 2025-08-11 09:00 | 2025-08-12 14:00 | Included | Fill down |
| 29 | 23 | A-243 | Aug 2025 | Site 03 | 2025-08-26 10:00 | 2025-08-28 09:00 | Included | Fill down |
| 30 | 24 | A-244 | Aug 2025 | Site 03 | 2025-08-27 10:30 | 2025-08-28 09:00 | Included | Fill down |
| 31 | 25 | A-245 | Aug 2025 | Site 03 | 2025-08-27 09:30 | 2025-08-28 09:00 | Included | Fill down |
| 32 | 26 | A-246 | Aug 2025 | Site 03 | 2025-08-28 11:00 | 2025-08-29 11:30 | Included | Fill down |
| 33 | 27 | A-247 | Aug 2025 | Site 03 | 2025-08-13 09:00 | 2025-08-14 11:00 | Included | Fill down |
| 34 | 28 | A-248 | Aug 2025 | Site 03 | 2025-08-20 10:00 | 2025-08-21 14:00 | Included | Fill down |
| 35 | 29 | A-249 | Aug 2025 | Site 03 | | 2025-08-28 15:30 | Receipt time missing | Fill down |
| 36 | 30 | A-250 | Aug 2025 | Site 03 | 2025-08-29 09:00 | 2025-09-01 12:00 | Included | Fill down |

H7: `=IF(AND(G7="Included",COUNTIFS($D$7:$D$36,D7,$B$7:$B$36,B7)=1,ISNUMBER(E7),ISNUMBER(F7),F7>=E7),F7-E7,"")`

Fill H8:H36 from H7 with relative row references and the same fixed lookup ranges. H36: `=IF(AND(G36="Included",COUNTIFS($D$7:$D$36,D36,$B$7:$B$36,B36)=1,ISNUMBER(E36),ISNUMBER(F36),F36>=E36),F36-E36,"")`

A37:H37: Source: purchasing_lines_2025-08.csv. August receipt cohort, position at 12:00 BST on 04 September. Receipt and approval times use the offset in the return (+01:00).

A38:H38: Colin to confirm A-209's approval status at the cut-off and obtain the original receipt times for A-229 and A-249.

## Sheet: Monthly summary

A2: August 2025 — first combined timing check

| Row | A: Treatment | B: Sites | C: Receipt window / cut-off | D: Start event | E: End event | F: Rows | G: Median days | H: Basis / follow-up |
|---:|---|---|---|---|---|---|---|---|
| 7 | Provisionally included | Site 01–03 | 01–31 Aug 2025 / 04 Sep 12:00 BST | Facility receipt | Purchasing decision | `=COUNT('August inputs'!H7:H36)` | `=IF(F7=0,"",MEDIAN('August inputs'!H7:H36))` | One interval per distinct site and line reference with both times in order. |
| 8 | Awaiting approval | Site 01 | Same cut-off | Receipt confirmed | Approval pending | `=COUNTIF('August inputs'!G7:G36,A8)` | | A-209. Colin to confirm approval status at the cut-off. |
| 9 | Receipt date only | Site 02 | Same cut-off | Date only | Approval confirmed | `=COUNTIF('August inputs'!G7:G36,A9)` | | A-229. Colin to confirm the time of day on the original receipt. |
| 10 | Receipt time missing | Site 03 | Same cut-off | Receipt field blank | Approval confirmed | `=COUNTIF('August inputs'!G7:G36,A10)` | | A-249. Colin to trace the receipt date and time. |
| 11 | Total classified | Site 01–03 | Same cut-off | | | `=SUM(F7:F10)` | | All treatments above, including open timing enquiries. |
| 12 | Source rows | Site 01–03 | Same cut-off | | | `=COUNTA('August inputs'!B7:B36)` | | Purchasing line references in the return. |
| 13 | Unaccounted rows | Site 01–03 | Same cut-off | | | `=F12-F11` | | Check input keys and timestamp order if the difference is non-zero. |

A14:H14: The pooled median uses unrounded intervals across all three sites. One day is 24 elapsed hours, including weekends. Display the median to one decimal place.

A15:H15: Provisional basis for Colin's first check: 27 of 30 export lines have a complete interval. The three open enquiries have no elapsed days. The unit is a site/line pair. The sheet does not test whether two different references carry the same request after a return.
