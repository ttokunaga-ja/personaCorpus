---
path: Documents/Accounts/Sutton/2025-11-05_Open handover checks.xlsx
kind: halstead-adoption.xlsx
author: Divya Rao
derived_from:
---

# Sheet: Open handover checks

A3: Sutton — November handover checks  
C4: HBC-SUT-20251105-ADP-01 v1.0  
C5: November 5, 2025  
C6: Divya Rao

| Row | A: Seat | B: Window | C: Actual old end (MST) | D: Divya check (MST) | E: Successor assigned (MST) | F: Result |
|---|---|---|---|---|---|---|
| 9 | S-025 | Nov 5 | 09:05 | 09:20 | 09:35 | Complete |
| 10 | S-074 | Nov 5 | 09:30 | 09:47 | 10:02 | Complete |
| 11 | S-108 | Nov 5 | 10:10 | 10:25 | 10:40 | Complete |
| 12 | S-156 | Nov 5 | 10:45 | 11:00 | 11:15 | Complete |
| 13 | S-127 | Nov 12, separate |  |  |  | Hold — actual end not yet confirmed |

C15: Completed this window; D15: `=COUNTIF(F9:F13,"Complete")` (4)  
C16: Held; D16: `=COUNTIF(F9:F13,"Hold*")` (1)  
C17: October trial completed; D17: 3  
C18: Cumulative completed; D18: `=SUM(D15,D17)` (7)

Note: Times are Denver local. Each completed row records the end before the check and the check before assignment. S-127 has no confirmed end, check or assignment at this point. S-074 is the retained Receiving R-03; duplicate D-02 was returned.
