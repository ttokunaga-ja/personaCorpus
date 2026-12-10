---
path: Documents/Clients/Pioneer/Buying/16 Sep - Demand revision comparison.xlsx
kind: holt-pioneer-buying.xlsx
author: Connor Atkinson
derived_from:
---

# Pioneer demand revision comparison

For Meera Kulkarni and Buying. Site 1 and Site 2, 18 Aug–10 Sep 2025. Times are EDT and quantities are in cases. First receipt uses the 10 September extract and the evidence Meera confirmed on 15 September. Revision review applies the proposed handling to the recorded changes. Its routing examples do not record historical requests or approvals.

## Sheet: First receipt

A2: First receipt — two-site demand trial  
A4: HRA-PIO-BUY-DCH-2025-001 v1.0  
D4: 16 Sep 2025  
F4: Connor Atkinson

Column headings are in row 6. The eight data rows occupy rows 7–14. Column letters below identify cells and are separate from the heading text. Required dates and both timestamps are Excel date/time values.

| Row | A · Request reference | B · Site | C · Item | D · Required date | E · Cut-off (EDT) | F · Received (EDT) | G · First quantity (cases) | H · Evidence |
|---:|---|---|---|---|---|---|---:|---|
| 7 | DSR-214 | Site 1 | shipping labels | 2025-08-20 | 2025-08-19 15:00 | 2025-08-19 14:12 | 120 | Buying receipt copy, confirmed by Meera on 15 Sep |
| 8 | DSR-219 | Site 2 | carton dividers | 2025-08-22 | 2025-08-21 15:00 | 2025-08-21 14:03 | 84 | 10 Sep extract and Site 2's retained first copy |
| 9 | DSR-226 | Site 2 | sealing tape | 2025-08-27 | 2025-08-26 15:00 | 2025-08-26 13:31 | 60 | Site 2 sent copy matched to Buying receipt, confirmed by Meera on 15 Sep |
| 10 | DSR-233 | Site 1 | pallet wrap | 2025-08-29 | 2025-08-28 15:00 | 2025-08-28 14:09 | | Intake heading confirms receipt time only. Original quantity open with Meera. |
| 11 | DSR-241 | Site 1 | packing sleeves | 2025-09-04 | 2025-09-03 15:00 | 2025-09-03 13:52 | 45 | 10 Sep extract, first quantity retained |
| 12 | DSR-247 | Site 2 | corner boards | 2025-09-05 | 2025-09-04 15:00 | 2025-09-04 14:35 | 100 | 10 Sep extract, first quantity retained |
| 13 | DSR-252 | Site 1 | pallet covers | 2025-09-09 | 2025-09-08 15:00 | 2025-09-08 14:28 | 96 | 10 Sep extract, first quantity retained |
| 14 | DSR-259 | Site 2 | carton inserts | 2025-09-10 | 2025-09-09 15:00 | 2025-09-09 14:20 | 68 | 10 Sep extract, first quantity retained |

Note below table: Cut-off is 15:00 EDT on the business day preceding the required date, inclusive. All eight first receipts arrived before their cut-offs. The extract retains its three blank first quantities. This sheet records the two recoveries separately.

## Sheet: Revision review

A2: Revision review — comparison and routing examples  
A4: HRA-PIO-BUY-DCH-2025-001 v1.0  
D4: 16 Sep 2025  
F4: Connor Atkinson

Row 6 holds the headings and rows 7–14 hold the eight revisions. B is an Excel date/time value. D and G use the unique request reference to match First receipt. D compares the revised total to the evidenced first quantity. G returns the positive difference when the change is later than the cut-off, zero for an evidenced comparison with no exception increase and a blank result when the comparison cannot be made.

| Row | A · Request reference | B · Change recorded (EDT) | C · Revised quantity (cases) | D · Difference (cases) | E · First quantity status | F · Routing example | G · Exception quantity (cases) | H · Basis |
|---:|---|---|---:|---|---|---|---|---|
| 7 | DSR-214 | 2025-08-19 15:17 | 156 | `=IF(AND(ISNUMBER(C7),COUNTIFS('First receipt'!$A$7:$A$14,A7,'First receipt'!$G$7:$G$14,"<>")=1),C7-SUMIF('First receipt'!$A$7:$A$14,A7,'First receipt'!$G$7:$G$14),"")` | Overwritten / restored | Requester submits increase under Rev 2 | `=IF(AND(ISNUMBER(D7),ISNUMBER(B7),COUNTIFS('First receipt'!$A$7:$A$14,A7,'First receipt'!$E$7:$E$14,"<>")=1),IF(AND(B7>SUMIF('First receipt'!$A$7:$A$14,A7,'First receipt'!$E$7:$E$14),D7>0),D7,0),"")` | Buying receipt has 120. The separate 156 total was recorded after 15:00. |
| 8 | DSR-219 | 2025-08-21 14:41 | 72 | Fill from D7 | Retained | Normal quantity adjustment | Fill from G7 | Site 2 kept both copies. The change from 84 to 72 was within the window. |
| 9 | DSR-226 | 2025-08-26 15:24 | 90 | Fill from D7 | Overwritten / restored | Requester submits increase under Rev 2 | Fill from G7 | Site 2 sent copy and Buying receipt support 60. The 90 total was recorded after the cut-off. |
| 10 | DSR-233 | 2025-08-28 15:33 | 110 | Fill from D7 | Overwritten / unconfirmed | Hold for Meera's Site 1 enquiry | Fill from G7 | The 14:09 heading lacks the first quantity. The 15:33 entry establishes the revised total alone. |
| 11 | DSR-241 | 2025-09-03 14:56 | 65 | Fill from D7 | Retained | Normal quantity adjustment | Fill from G7 | The extract has 45 and 65. The revision was recorded at 14:56. |
| 12 | DSR-247 | 2025-09-04 15:06 | 124 | Fill from D7 | Retained | Requester submits increase under Rev 2 | Fill from G7 | The extract has 100 and 124. The rise was recorded six minutes after cut-off. |
| 13 | DSR-252 | 2025-09-08 15:12 | 80 | Fill from D7 | Retained | Notify Buying of reduction | Fill from G7 | The change from 96 to 80 followed the cut-off and reduced the requirement. |
| 14 | DSR-259 | 2025-09-09 15:00 | 80 | Fill from D7 | Retained | Normal quantity adjustment | Fill from G7 | The change from 68 to 80 was entered exactly at 15:00, within the ordinary window. |

Fill D7 and G7 down through row 14, preserving the absolute lookup ranges and advancing the relative row references. Keep the summary and notes below the filter range A6:H14 on both sheets.

| Row | A · Summary label | H · Formula |
|---:|---|---|
| 15 | First quantity overwritten | `=COUNTIF(E7:E14,"Overwritten*")` |
| 16 | Overwritten and restored | `=COUNTIF(E7:E14,"Overwritten / restored")` |
| 17 | Overwritten and unconfirmed | `=COUNTIF(E7:E14,"Overwritten / unconfirmed")` |
| 18 | Confirmed exception increases (cases) | `=SUM(G7:G14)` |

Note below summary: Three originals were overwritten. Two were recovered (DSR-214 and DSR-226), and DSR-233 remains open. Confirmed post-cut-off increases total 90 cases across DSR-214 (36), DSR-226 (30) and DSR-247 (24). Carry the originator, required date, reason, increase and both records with any request under PTD-BUY-EXC-2025-001 Rev 2. Buying checks the evidence and the approver records a decision and time before any order.

## Reconciliation checks outside the workbook body

D7:D14 should display 36, −12, 30, blank, 20, 24, −16, 12. G7:G14 should display 36, 0, 30, blank, 0, 24, 0, 0. H15:H18 should display 3, 2, 1, 90. G10 of First receipt is physically empty. D10 and G10 of Revision review display blank results.
