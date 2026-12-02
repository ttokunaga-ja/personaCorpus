---
path: Documents/Accounts/Hollis/2025-07-18_Destination corrections.xlsx
kind: halstead-adoption.xlsx
author: Darren Vasquez
derived_from:
---

# Sheet: Destination corrections
A3: Hollis destination corrections
C4: HBC-HOL-20250718-ADP-01 v1.0
C5: July 18, 2025
C6: Darren Vasquez

| Row | A: Code | B: Department | C: Registered category / display | D: Proposed category / display | E: Action | F: Basis |
|---:|---|---|---|---|---|---|
| 9 | RC-01 | Receiving | Role / Receiving Desk | Role / Receiving Desk | Keep | Receiving return Jul 15: entrance and delivery time changes |
| 10 | RC-02 | Receiving | Role / Receiving Lead | Role / Receiving Lead | Keep | Receiving return Jul 15: escalation when entrance unavailable |
| 11 | RC-03 | Receiving | Role / Old Night Receiving Desk | Excluded | Exclude | Receiving return Jul 15: separate desk discontinued; stopped Jul 9 |
| 12 | WH-01 | Warehouse | Role / Inventory Desk | Role / Inventory Desk | Keep | Warehouse return Jul 16: current purpose |
| 13 | WH-02 | Warehouse | Role / Dispatch Desk | Role / Dispatch Desk | Keep | Warehouse return Jul 16: current purpose |
| 14 | WH-03 | Warehouse | Role / Warehouse Lead | Role / Warehouse Lead | Keep | Warehouse return Jul 16: current purpose |
| 15 | WH-04 | Warehouse | Individual / Overnight Warehouse Contact | Role / Warehouse Shift Desk | Reassign | Warehouse return Jul 16: shift handoffs |
| 16 | WH-05 | Warehouse | Team / Inventory Count Team | Excluded | Exclude | Warehouse return Jul 16: former count team |
| 17 | FA-01 | Facilities | Role / Building Services Desk | Role / Building Services Desk | Keep | Facilities return Jul 17: retain |
| 18 | FA-02 | Facilities | Role / Access Desk | Role / Access Desk | Keep | Facilities return Jul 17: retain |
| 19 | FA-03 | Facilities | Display / Dock Notice Board | Role / Facilities Desk | Reassign | Facilities return Jul 17: entrance equipment faults |
| 20 | FA-04 | Facilities | General / General Facilities | Excluded | Exclude | Facilities return Jul 17: administrator approval basis not established |

A22: Keep; B22: =COUNTIF(E9:E20,"Keep") → 7
A23: Reassign; B23: =COUNTIF(E9:E20,"Reassign") → 2
A24: Exclude; B24: =COUNTIF(E9:E20,"Exclude") → 3
A25: Proposed total; B25: =B22+B23 → 9
A27: Receiving proposed; B27: =COUNTIFS(B9:B20,"Receiving",E9:E20,"<>Exclude") → 2
A28: Warehouse proposed; B28: =COUNTIFS(B9:B20,"Warehouse",E9:E20,"<>Exclude") → 4
A29: Facilities proposed; B29: =COUNTIFS(B9:B20,"Facilities",E9:E20,"<>Exclude") → 3
A30: Department total; B30: =SUM(B27:B29) → 9
A32: Hollis IT administrator approval: awaiting response. Do not announce a changeover date until approval is received.
