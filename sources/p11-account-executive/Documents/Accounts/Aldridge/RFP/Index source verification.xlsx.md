---
path: Documents/Accounts/Aldridge/RFP/Index source verification.xlsx
kind: halstead-rfp-matrix.xlsx
author: Michelle Whitaker
derived_from:
---

# Sheet: Source verification

A3: Aldridge index source verification  
C4: HBC-ALD-20250605-MAT-01 v1.0  
C5: June 5, 2025  
C6: Michelle Whitaker

Use with Bradley to check HBC-ALD-20241023-RFP-01 v1.0 against HBC-ALD-20241023-MAT-01 v1.0. Search the matrix by the original requirement number; the exception is in response §3 under that number.

| Row | A: First number | B: Last number | C: Group | D: Response section | E: Matrix search key | F: Exception number |
|---|---:|---|---|---|---|---|
| 9 | 1 | 10 | Sites and directory | §2.1 | Original requirement number 1–10 | #5 |
| 10 | 11 | 20 | Access | §2.2 | Original requirement number 11–20 | #14 |
| 11 | 21 | 30 | Handoffs | §2.3 | Original requirement number 21–30 | #24 |
| 12 | 31 | 40 | Reporting | §2.4 | Original requirement number 31–40 | #34 |
| 13 | 41 | 48 | Rollout | §2.5 | Original requirement number 41–48 | #43 |
| 14 | 49 | 56 | Support | §2.6 | Original requirement number 49–56 | #51 |

A16: Total requirements  
B16: `=SUM(B9-A9+1,B10-A10+1,B11-A11+1,B12-A12+1,B13-A13+1,B14-A14+1)` → 56  
D16: Exception entries  
F16: `=COUNTA(F9:F14)` → 6

A18: Separate check  
B18:F18: #35 is the administrator's CSV export, answered in §2.4. #34 is the seven-year in-service retention exception in §3. Export is not the same as in-service custody. Check the November 7 supplement for the custody boundary.
