---
path: Documents/短文受付意図分類/Measurements/Intake interval calculation check.pdf
kind: tex:mercer-research-brief.cls
author: Fatima Rahman
derived_from:
---

# Intake interval calculation check

Document ID: MDR-STI-20251113-RM-01-R01  
Issued: November 13, 2025  
Author: Fatima Rahman  
For: Emily Chen and Vanessa Nguyen

## Calculation path

For each method, take its 2,000 repetition rows, order by the unrounded macro-F1, and select the 50th and 1,950th scores using one-based positions. Round those selected scores to three decimal places for reporting. Each score averages the twelve unrounded class F1 values with equal weight. Document draws and case draws have independent repetition numbering.

| Check | Document draw | Case draw |
|---|---:|---:|
| Repetitions | 2,000 | 2,000 |
| 50th score, reported | 0.805 | 0.796 |
| 1,950th score, reported | 0.858 | 0.866 |
| Reported width | 0.053 | 0.070 |

## Independent bin check

Bins include the left boundary and exclude the right. For document draws, the count below 0.850 is 1,775; adding the 196 scores in [0.850, 0.860) gives 1,971. Thus position 1,950 lies in that bin. For case draws, the count below 0.860 is 1,923; adding the 64 scores in [0.860, 0.870) gives 1,987. Position 1,950 lies in that bin. This checks the upper endpoint's bin, not its exact unrounded value.

## Class support

Use all twelve reference classes in each repetition; do not drop a class from the macro average. Under this resampling convention a class with 2TP + FP + FN equal to zero receives F1 = 0. A reference class with no support still remains in the average, whether or not predictions give it a nonzero denominator. In these results all twelve reference classes had positive support in every repetition, so no class was absent from the reference. The scoring input and fixed April labels and predictions were not changed.
