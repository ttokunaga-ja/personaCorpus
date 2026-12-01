---
path: Documents/Confidence-abstention/March within-band weights.xlsx
kind: mercer-adjudication.xlsx
author: Vanessa Nguyen
derived_from:
---

# Sheet: Adjudication

A2: Top band: alternative weights  
B3: MDR-CA-20250317-AW-01-R01  
E3: March 17, 2025  
B4: Vanessa Nguyen  
E4: For Emily Chen and Fatima Rahman; [0.90, 1.00]

| Row | A: Channel | B: Correct | C: Support | D: Accuracy | E: Support weight | F: Weighted rate |
|---:|---|---:|---:|---|---|---|
| 6 | Web form | 84 | 88 | =B6/C6 | =C6/SUM($C$6:$C$8) | =D6*E6 |
| 7 | Shared inbox | 56 | 64 | =B7/C7 | =C7/SUM($C$6:$C$8) | =D7*E7 |
| 8 | Service desk relay | 20 | 28 | =B8/C8 | =C8/SUM($C$6:$C$8) | =D8*E8 |
| 9 | Totals | =SUM(B6:B8) | =SUM(C6:C8) | | =SUM(E6:E8) | =SUM(F6:F8) |
| 10 | Equal-channel mean | | | =AVERAGE(D6:D8) | | |
| 11 | Correct / support | | | =B9/C9 | | |
| 12 | Difference: weighted sum minus pooled | | | =F9-D11 | | |

D6:D8, E6:E9, F6:F9 and D10:D12 are proportions. The weighted sum and pooled rate both yield 88.89%; the equal-channel mean is 84.79%. The difference in row 12 is zero subject to calculation precision. If the original draw sizes of 200 per channel were used as weights, each would receive one third and the result would equal the equal-channel mean. The within-band support weights instead are 88/180, 64/180 and 28/180. Neither weighting is an estimate of operational accuracy from this balanced draw.
