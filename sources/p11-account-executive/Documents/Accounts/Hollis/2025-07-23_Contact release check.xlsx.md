---
path: Documents/Accounts/Hollis/2025-07-23_Contact release check.xlsx
kind: halstead-adoption.xlsx
author: Darren Vasquez
derived_from:
---

# Sheet: Contact release check
A3: Hollis contact release check
C4: HBC-HOL-20250723-ADP-01 v1.0
C5: July 23, 2025
C6: Darren Vasquez

11:00 check with Lawrence Sutton. Basis: corrections HBC-HOL-20250718-ADP-01 v1.0 and Lawrence's July 22 administrator approval.

| Row | A: Code | B: Department | C: Approved administrator action | D: Observed selection state | E: Decision | F: Evidence |
|---:|---|---|---|---|---|---|
| 9 | RC-01 | Receiving | Keep Receiving Desk | Selectable: Receiving Desk | Match | Approved label and selectable |
| 10 | RC-02 | Receiving | Keep Receiving Lead | Selectable: Receiving Lead | Match | Approved label and selectable |
| 11 | RC-03 | Receiving | Exclude | Not selectable | Match | Excluded entry unavailable |
| 12 | WH-01 | Warehouse | Keep Inventory Desk | Selectable: Inventory Desk | Match | Approved label and selectable |
| 13 | WH-02 | Warehouse | Keep Dispatch Desk | Selectable: Dispatch Desk | Match | Approved label and selectable |
| 14 | WH-03 | Warehouse | Keep Warehouse Lead | Selectable: Warehouse Lead | Match | Approved label and selectable |
| 15 | WH-04 | Warehouse | Reassign to Warehouse Shift Desk | Selectable: Warehouse Shift Desk | Match | Approved replacement label and selectable |
| 16 | WH-05 | Warehouse | Exclude | Not selectable | Match | Excluded entry unavailable |
| 17 | FA-01 | Facilities | Keep Building Services Desk | Selectable: Building Services Desk | Match | Approved label and selectable |
| 18 | FA-02 | Facilities | Keep Access Desk | Selectable: Access Desk | Match | Approved label and selectable |
| 19 | FA-03 | Facilities | Reassign to Facilities Desk | Selectable: Facilities Desk | Match | Approved replacement label and selectable |
| 20 | FA-04 | Facilities | Exclude | Not selectable | Match | Excluded entry unavailable |

A22: Approved entries selectable; B22: =COUNTIF(D9:D20,"Selectable:*") → 9
A23: Excluded entries unavailable; B23: =COUNTIF(D9:D20,"Not selectable") → 3
A24: Matched decisions; B24: =COUNTIF(E9:E20,"Match") → 12
A25: Total entries; B25: =COUNTA(A9:A20) → 12
A27: Both shifts still need to confirm that they can open the shared table; this check covers the registered choices only.
