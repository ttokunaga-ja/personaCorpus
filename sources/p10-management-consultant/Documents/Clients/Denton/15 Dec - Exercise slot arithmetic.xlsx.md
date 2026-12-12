---
path: Documents/Clients/Denton/15 Dec - Exercise slot arithmetic.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---
# Sheet: Slot cases

For Neha's sequence exercise | 15 December 2025

D6 and all times below are teaching assumptions, not Denton's calendar, observations or diagnostic results. The next slot is not assigned a time here. Both completion copies are required before circulation.

| Row | A: Case | B: AP complete | C: Stock complete | D: Latest completion | E: Illustrative circulation slot | F: Slot decision |
|---|---|---|---|---|---|---|
| 2 | D6 — stock before slot | 10:00 | 10:30 | =IF(COUNT(B2:C2)=2,MAX(B2:C2),"") | 11:00 | =IF(D2="","Await completion",IF(D2<=E2,"11:00 slot","Next slot")) |
| 3 | D6 — stock after slot | 10:00 | 11:20 | =IF(COUNT(B3:C3)=2,MAX(B3:C3),"") | 11:00 | =IF(D3="","Await completion",IF(D3<=E3,"11:00 slot","Next slot")) |

B:E are Excel time values. Case 2 has latest completion 10:30 and can meet the illustrative 11:00 slot; case 3 has latest completion 11:20 and moves to the next slot. These are comparisons of assumed completion times, not evidence that the reconciliations actually completed. Approval follows circulation separately and is not calculated here. Filter A1:F3.
