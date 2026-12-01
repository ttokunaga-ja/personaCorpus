---
path: Documents/Clients/Meadowbank/07 May - Timing admission checks.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---
# Sheet: Admission checks
To Neha and Oliver — 07 May 2025. Procedure checks before the review starts; these examples are not engagement results. Times are BST. The first is the MB-214 worked example; the other rows are illustrative checks of the decision rules.

| Row | Case | Received at | Purchase approved at | Source status | Decision | Elapsed minutes | Reason / next step |
|---|---|---|---|---|---|---|---|
| 2 | MB-214, Site 02 | 10 Apr 2025 09:12 | 10 Apr 2025 11:46 | Both original times confirmed | Calculate | =IF(AND(F2="Calculate",ISNUMBER(C2),ISNUMBER(D2)),(D2-C2)*1440,"") | Receipt counterfoil and approval register; 154 minutes (2 hours 34 minutes). |
| 3 | One end absent, approval not yet given | 10 Apr 2025 09:12 | | Receipt confirmed; approval pending | Awaiting approval | =IF(AND(F3="Calculate",ISNUMBER(C3),ISNUMBER(D3)),(D3-C3)*1440,"") | Do not assume an approval time; await approval. |
| 4 | Approved, original receipt time unavailable | | 10 Apr 2025 11:46 | Receipt source not confirmed | Query | =IF(AND(F4="Calculate",ISNUMBER(C4),ISNUMBER(D4)),(D4-C4)*1440,"") | Ask Colin to check the counterfoil. |
| 5 | Date only | 10 Apr 2025 | 10 Apr 2025 11:46 | Receipt time not recorded | Query | =IF(AND(F5="Calculate",ISNUMBER(C5),ISNUMBER(D5)),(D5-C5)*1440,"") | Date is not a time; do not substitute start of day. |
| 6 | Reversed | 10 Apr 2025 11:46 | 10 Apr 2025 09:12 | Entries require verification | Query | =IF(AND(F6="Calculate",ISNUMBER(C6),ISNUMBER(D6)),(D6-C6)*1440,"") | Ask Colin to check both original events; do not calculate a negative interval. |

Only mark Calculate after both event times have been checked against their original records and their order is valid. Blank elapsed cells are not zero. Date-only cells retain date precision.
