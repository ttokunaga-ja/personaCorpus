---
path: Documents/Accounts/Sutton/2025-09-23_Intake reconciliation.xlsx
kind: halstead-adoption.xlsx
author: Divya Rao
derived_from:
---

# Sheet: Intake reconciliation

A3: Sutton September intake reconciliation  
C4: HBC-SUT-20250923-ADP-01 v1.0  
C5: September 23, 2025  
C6: Divya Rao

| Row | A: Submission row | B: Seat code | C: Department | D: Submissions | E: Initial assessment | F: Check with Reza |
|---|---|---|---|---|---|---|
| 9 | R-01 | S-018 | Receiving | =COUNTIF($B$9:$B$17,B9) | Single submission | Obtain actual end evidence |
| 10 | R-02 | S-043 | Receiving | =COUNTIF($B$9:$B$17,B10) | Single submission | Obtain actual end evidence |
| 11 | R-03 | S-074 | Receiving | =COUNTIF($B$9:$B$17,B11) | Duplicate — unresolved | Which row is authoritative? |
| 12 | R-04 | S-091 | Receiving | =COUNTIF($B$9:$B$17,B12) | Single submission | Obtain actual end evidence |
| 13 | R-05 | S-025 | Receiving | =COUNTIF($B$9:$B$17,B13) | Single submission | Obtain actual end evidence |
| 14 | D-01 | S-108 | Dispatch | =COUNTIF($B$9:$B$17,B14) | Single submission | Obtain actual end evidence |
| 15 | D-02 | S-074 | Dispatch | =COUNTIF($B$9:$B$17,B15) | Duplicate — unresolved | Which row is authoritative? |
| 16 | D-03 | S-127 | Dispatch | =COUNTIF($B$9:$B$17,B16) | Single submission | Obtain actual end evidence |
| 17 | D-04 | S-156 | Dispatch | =COUNTIF($B$9:$B$17,B17) | Single submission | Obtain actual end evidence |

A19: Submitted rows | B19: =COUNTA(A9:A17) (9)  
A20: Distinct seats | B20: =SUMPRODUCT(1/COUNTIF(B9:B17,B9:B17)) (8)  
A21: Duplicate groups to resolve | B21: =SUMPRODUCT((D9:D17>1)/D9:D17) (1)

S-074 appears twice: both counts are 2. Neither row is selected for intake until Reza identifies the authoritative request. A single submission does not establish that an old assignment has ended.
