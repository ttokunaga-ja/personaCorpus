---
path: Documents/Clients/Meadowbank/16 Sep - September check worksheet.xlsx
kind: holt-whitfield-pilot.xlsx
author: Connor Atkinson
derived_from:
---
# September purchasing check worksheet

Prepared for Colin Houghton, Meadowbank Care Cooperative. On each sheet use A4 HRA-MEA-BUY-TIM-2025-004 v1.0, D4 16 Sep 2025 (date), F4 Connor Atkinson. Use September receipts from Site 01, Site 02 and Site 03 as at 03 Oct 2025, 12:00 BST.

## Sheet: September inputs

A2: September 2025 receipts — timing inputs

Row 6 in column order: A Ref., B Purchasing line ref, C Receipt month, D Site code, E Original receipt (BST), F Purchasing decision (BST), G Timing status, H Elapsed days.

H7 is `=IF(AND(G7="Included",ISNUMBER(E7),ISNUMBER(F7),E7>=DATE(2025,9,1),E7<DATE(2025,10,1),F7>=E7,F7<=DATE(2025,10,3)+TIME(12,0,0)),F7-E7,"")`. Fill through H106 with relative row references. A:G are genuinely empty at handover. Store confirmed full times as Excel date-time values on the same BST basis. Keep a date-only receipt in the evidence note and leave E empty. Leave F empty while approval is pending. The formula uses 24 elapsed hours per day and preserves a verified zero interval.

A107:H107: Enter a site code and purchasing reference once. Check any candidate pair against Facility reconciliation before using Included. For a confirmed return, use the original reference, receipt time and single decision. Leave the later reference on Facility reconciliation. For independent approvals enter both references with their own times.

A108:H108: Use Included only for confirmed cases with both full original times at the cut-off. Use Awaiting approval, Receipt date only, Receipt time missing or Evidence pending as appropriate. Refer each unresolved reference and its reason to Colin. Do not set a time from the date or the shift.

## Sheet: Facility reconciliation

A2: Site checks before inclusion

Row 6 in column order: A Site code, B First line, C Later line, D Receipt copy / return link, E Original and later item scopes, F Decision references and scope, G Finding, H Evidence location or question for Colin.

Rows 7–106 are blank on issue. One row per pair under enquiry.

A107:H107: Confirmed same request — the original copy points to the later reference, item and quantity agree, and a single ledger decision covers that scope. Give Colin both references and the original receipt and decision times for one case.

A108:H108: Independent approval — the later goods or extra quantity are identifiable and covered by a separate decision. Give Colin each decision reference with its scope and use separate timing rows.

A109:H109: Evidence pending — a necessary receipt link, scope or decision is unconfirmed. Record the site and both references here, with the missing evidence and where to check in H. Hold the candidate timing until the evidence is confirmed.

A110:H110: Use the three findings above in G. Keep the original copies, ledger and replacement-reference key at the facility. Pass Colin the replacement references and the enquiry, along with any timing status still open on September inputs.

## Sheet: Monthly summary

A2: September 2025 — all three sites

Use the A–H column headings below in row 6.

| Row | A Cohort | B Sites | C Observation window | D Start event | E End event | F Included cases | G Median days | H Basis |
|---|---|---|---|---|---|---|---|---|
| 7 | September receipts | Site 01–03 | 01–30 Sep 2025, as at 03 Oct 12:00 BST | Original receipt | Purchasing decision | `=COUNT('September inputs'!H7:H106)` | `=IF(F7=0,"",MEDIAN('September inputs'!H7:H106))` | Pool all eligible, unrounded intervals. 24 elapsed hours per day. |

A8:H8: At handover there are no September actuals. F7 is 0 and G7 is blank. Colin checks the site dispositions and unresolved references before taking the combined denominator. If more rows are needed, extend the input formula and the two summary ranges together.
