---
path: Documents/Confidence-abstention/March band rounding correction.pdf
kind: tex:mercer-research-brief.cls
author: Vanessa Nguyen
derived_from:
---

# Correction: March confidence-band membership

Document ID: MDR-CA-20250314-RM-01-R01  
Issued: March 14, 2025  
Author: Vanessa Nguyen  
For: Emily Chen and Fatima Rahman

## What changed

The March 11 working table, “March bands - Display rounding.csv,” assigned bands after rounding scores to two decimal places. That was not the rule in the sampling design. For example, 0.897 displays as 0.90 but belongs below 0.90; 0.900 also displays as 0.90 and belongs in the top band. The March 14 recalculation assigns each saved score at original precision to [0, 0.60), [0.60, 0.75), [0.75, 0.90), or [0.90, 1.00]. A boundary is included in the band beginning there, and 1.00 is included in the top band.

## Reconciliation

The old top band contained 86/90 correct for Web form, 58/67 for Shared inbox, and 21/30 for Service desk relay: 165 correct of 187. Using original precision gives 84/88, 56/64 and 20/28 respectively, or 160 correct of 180.

| Boundary | Moved upward in March 11 table | Correct among those moved |
|---|---:|---:|
| 0.60 | 4 | 2 |
| 0.75 | 5 | 3 |
| 0.90 | 7 | 5 |
| Total | 16 | 10 |

These are memberships moved upward by the old display-rounding procedure; no messages moved down. Returning to original precision reverses those memberships. The boundary-by-channel counts are in “March rounding transitions.tsv.” The same 600 texts remain, with 418 correct across all bands in both versions. Neither predictions nor reference labels changed.

## Reference from here

Keep the March 11 table for reconciliation with this correction; do not use it as the current band result. Use “March confidence band results.csv,” dated March 14, for subsequent comparisons. It records support and correct counts by band and channel as well as the equal-channel and pooled summaries.
