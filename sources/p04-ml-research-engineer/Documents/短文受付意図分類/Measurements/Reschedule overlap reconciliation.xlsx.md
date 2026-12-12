---
path: Documents/短文受付意図分類/Measurements/Reschedule overlap reconciliation.xlsx
kind: mercer-adjudication.xlsx
author: Vanessa Nguyen
derived_from:
---

# Reschedule overlap reconciliation

## Sheet: Adjudication

A2: Reschedule overlap reconciliation  
B3: MDR-STI-20260805-AW-01-R01  
E3: August 5, 2026  
B4: Vanessa Nguyen  
E4: With Fatima Rahman; July fixed reference, August join

| Row | A Ref. | B R173 | C R184 | D Count | E Source | F Interpretation |
|---:|---:|---|---|---:|---|---|
| 6 | 1 | Miss | Correct | 5 | August ID join | Recovered by R184 |
| 7 | 2 | Correct | Miss | 16 | August ID join | Newly missed by R184 |
| 8 | 3 | Miss | Miss | 4 | August ID join | Both wrong; predicted labels can differ |
| 9 | 4 | Correct | Correct | 75 | August ID join | Both correct |
| 10 | 5 | Total reference bodies | | =SUM(D6:D9) | July support: 100 | Same 100 reference Reschedule bodies |
| 11 | 6 | R173 false negatives | | =D6+D8 | July fixed result: 9 | Frozen marginal total |
| 12 | 7 | R184 false negatives | | =D7+D8 | July fixed result: 20 | Frozen marginal total |
| 13 | 8 | Correctness changed | | =D6+D7 | August ID join | 5 recovered plus 16 newly missed |
| 14 | 9 | Net increase in false negatives | | =D12-D11 | Derived from July totals | 11 is net, not the number changed |

A16:F16: The July results establish support and run-specific margins, not the cross-run cells. The four cells were established by the August one-to-one join; no July references or predictions were changed.
