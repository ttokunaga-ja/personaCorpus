---
path: Documents/Clients/Whitfield/Finance/20 Oct - Tooling intake boundary.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---
# Tooling intake boundary

## Sheet: Intake check

| Cell | Value |
|---|---|
| A1 | Case |
| B1 | Department |
| C1 | First eligible 06 (JST) |
| D1 | Later 06 recirculation (JST) |
| E1 | Route to use |
| F1 | Record trace |
| G1 | Intake finding |
| A2 | T-P48 |
| B2 | Tooling |
| C2 | `=IF(ISNUMBER('AP 06 extract'!C2),'AP 06 extract'!C2,"")` |
| D2 | `=IF(ISNUMBER('AP 06 extract'!C3),'AP 06 extract'!C3,"")` |
| E2 | `=IF(ISNUMBER(C2),IF(C2<DATE(2025,10,20),"Existing route to completion","WCL-JP-FIN-PAY-2025-002 v1.0"),"Check first eligible 06 with AP")` |
| F2 | AP 06 extract, rows 2–3. Match T-P48’s first eligible circulation and later recirculation. |
| G2 | Already in progress at cutover. Keep the 17 Oct first eligible time and complete on the existing route after the 20 Oct recirculation. |
| A3 | T-P52 |
| B3 | Tooling |
| C3 | `=IF(ISNUMBER('AP 06 extract'!C4),'AP 06 extract'!C4,"")` |
| D3 | |
| E3 | `=IF(ISNUMBER(C3),IF(C3<DATE(2025,10,20),"Existing route to completion","WCL-JP-FIN-PAY-2025-002 v1.0"),"Check first eligible 06 with AP")` |
| F3 | AP 06 extract, row 4. Match T-P52’s first eligible circulation. |
| G3 | First eligible on the start date. Use the changed Tooling hand-off. |

### Notes below the intake table

| Cell | Value |
|---|---|
| A5 | For Siobhan Barrett |
| B5 | Connor Atkinson · 20 Oct 2025 |
| A6 | Time source |
| B6 | The AP 06 extract tab carries the original JST times from the AP 06 circulation record in Japan Finance’s VDI. Match by department, case and event. For T-P52 the extract has only the first eligible entry, so the recirculation cell is blank. |
| A7 | Cutover |
| B7 | Apply the changed Tooling hand-off from 00:00 JST on 20 Oct 2025. Use the time AP first circulated the complete file at step 06. If the worklist date differs, ask AP to confirm that first entry against the original record. |
| A8 | Decision and guide |
| B8 | Kenneth confirmed the Tooling start at the 17 Oct department start check. See 08 Oct - Five-department payment guide.pdf, step 06 and Returns and records. Treasury keeps both release checks at step 12. |
| A9 | Use of these cases |
| B9 | Two cases for checking route selection at intake. Exclude both from approval-time comparisons. |

## Sheet: AP 06 extract

| Cell | Value |
|---|---|
| A1 | Case |
| B1 | AP 06 event |
| C1 | Event time (JST) |
| D1 | Department |
| A2 | T-P48 |
| B2 | First eligible circulation |
| C2 | 2025-10-17 15:50 |
| D2 | Tooling |
| A3 | T-P48 |
| B3 | Recirculation |
| C3 | 2025-10-20 10:10 |
| D3 | Tooling |
| A4 | T-P52 |
| B4 | First eligible circulation |
| C4 | 2025-10-20 09:12 |
| D4 | Tooling |

In both tables, timestamp cells hold date/time values in JST at minute precision. Apply filters to the headers and event or case rows only (A1:D4 on AP 06 extract and A1:G3 on Intake check).
