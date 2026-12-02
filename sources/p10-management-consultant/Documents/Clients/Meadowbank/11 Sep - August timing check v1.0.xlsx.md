---
path: Documents/Clients/Meadowbank/11 Sep - August timing check v1.0.xlsx
kind: holt-whitfield-pilot.xlsx
author: Connor Atkinson
modified_by: Connor Atkinson
created: 2025-09-05 09:08 BST
derived_from: Documents/Clients/Meadowbank/05 Sep - August timing check v0.1.xlsx
---
# Changes from v0.1

Workbook title: August purchasing timing check — Meadowbank

Retain both sheets and their names. The workbook is for Colin Houghton, Meadowbank Care Cooperative. On both sheets update A4 to HRA-MEA-BUY-TIM-2025-003 v1.0 and D4 to 11 Sep 2025 (date). Keep Connor Atkinson in F4. Print footer on both sheets: HRA-MEA-BUY-TIM-2025-003 v1.0 | 11 Sep 2025 | Connor Atkinson.

## Sheet: August inputs

A2: August 2025 purchasing receipts — reconciled timing

Keep all 30 source rows in order, with A7:F36 unchanged. In particular, E25 remains the text `2025-08-27`, F15 and E35 remain empty, and the full times in E and F remain Excel date-times on the same BST basis. Replace these four G cells. All other G values stand.

| Cell | Purchasing line ref | Replacement value |
|---|---|---|
| G8 | A-202 | Superseded |
| G10 | A-204 | Superseded |
| G18 | A-222 | Superseded |
| G30 | A-244 | Superseded |

Keep the H7:H36 formulas, starting with `=IF(AND(G7="Included",COUNTIFS($D$7:$D$36,D7,$B$7:$B$36,B7)=1,ISNUMBER(E7),ISNUMBER(F7),F7>=E7),F7-E7,"")`. The four superseded rows have blank elapsed days. The retained rows use their own original receipt and the corresponding purchasing decision recorded in E and F.

Keep A37:H37 and A38:H38. Add these notes below them.

A39:H39: Colin's 10 September request cross-reference links A-202 to A-201 (D-301), A-204 to A-203 (D-304), A-222 to A-221 (D-311) and A-244 to A-243 (D-321). Each returned copy links to the same goods and quantity under one decision. The original receipt starts the clock. The later reference and repeat decision time remain visible for tracing.

A40:H40: Keep A-223 and A-224 as separate intervals. D-312 covers six boxes of paper towels and D-313 covers two boxes of cleaning wipers. Keep A-245 and A-246 as separate intervals. D-322 covers four boxes of detergent and D-323 covers six refill nozzles. Each added item has its own approval and uses the receipt and decision on its own row.

## Sheet: Monthly summary

Replace A2 with August 2025 — combined timing after site reconciliation. Replace the row 6 headings and the full table below them with the following. Replace the previous summary notes with rows 15 and 16 below.

| Row | A: Treatment | B: Sites | C: Receipt window / cut-off | D: Start event | E: End event | F: Count | G: Median days | H: Basis / follow-up |
|---:|---|---|---|---|---|---|---|---|
| 7 | Included | Site 01–03 | 01–31 Aug 2025 / 04 Sep 12:00 BST | Original facility receipt | Purchasing decision | `=COUNT('August inputs'!H7:H36)` | `=IF(F7=0,"",MEDIAN('August inputs'!H7:H36))` | Pool the eligible intervals across all three sites. |
| 8 | Awaiting approval | Site 01 | Same cut-off | Receipt confirmed | Approval pending | `=COUNTIF('August inputs'!G7:G36,A8)` | | A-209. Colin to confirm approval status at the cut-off. |
| 9 | Receipt date only | Site 02 | Same cut-off | Date only | Approval confirmed | `=COUNTIF('August inputs'!G7:G36,A9)` | | A-229. Colin to obtain the time of day from the original receipt record. |
| 10 | Receipt time missing | Site 03 | Same cut-off | Receipt field blank | Approval confirmed | `=COUNTIF('August inputs'!G7:G36,A10)` | | A-249. Colin to trace the original receipt date and time. |
| 11 | Reconciled cases | Site 01–03 | Same cut-off | | | `=SUM(F7:F10)` | | Includes the one case awaiting approval and both cases with unconfirmed receipt times. |
| 12 | Superseded | Site 01–03 | Same cut-off | | | `=COUNTIF('August inputs'!G7:G36,A12)` | | Later lines kept in the inputs for tracing. |
| 13 | Source rows | Site 01–03 | Same cut-off | | | `=COUNTA('August inputs'!B7:B36)` | | All lines in the 04 September return. |
| 14 | Unaccounted rows | Site 01–03 | Same cut-off | | | `=F13-F11-F12` | | Check treatment and eligibility for a non-zero balance. |

A15:H15: The 30 source lines reconcile to 26 cases and four superseded lines. Of the 26 cases, 23 enter the median, one awaits approval and two have an unconfirmed receipt time. The 05 September version timed 27 lines before the four returns were traced to their original receipts.

A16:H16: One day is 24 elapsed hours, including weekends. The median is 29 hours. G7 uses unrounded intervals and displays 1.2 days to one decimal place.
