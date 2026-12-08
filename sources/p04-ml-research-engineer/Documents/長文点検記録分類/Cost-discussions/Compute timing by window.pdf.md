---
path: Documents/長文点検記録分類/Cost-discussions/Compute timing by window.pdf
kind: tex:mercer-research-brief.cls
author: Brandon Romero
derived_from:
---

# Compute timing by matched window

Document ID: MDR-LDI-20251212-RM-01-R01  
Issued: December 12, 2025  
Author: Brandon Romero  
To: Vanessa Nguyen and Michael Serrano

## Comparison

Emily and I timed three passes for each of four windows over the same 480 records in the same order, on the same workstation and at the same parallelism. Within each budget the number of selected body tokens was equal for each record, although a shorter body was passed only once and need not fill the budget. The table reports the median of the three pass totals and the components of the pass giving that median.

| Body-token budget | Window | Input preparation (s) | Host (s) | Accelerator (s) | Median total (s) |
|---:|---|---:|---:|---:|---:|
| 2,048 | First 2,048 | 4.0 | 6.2 | 41.8 | 52.0 |
| 2,048 | First 1,536 + last 512 | 4.2 | 6.2 | 41.9 | 52.3 |
| 2,560 | First 2,560 | 4.3 | 6.5 | 49.2 | 60.0 |
| 2,560 | First 1,536 + last 1,024 | 4.5 | 6.5 | 49.3 | 60.3 |

Table note: A pass starts at body preparation and ends when predictions for all 480 records complete. Preparation, host and accelerator are successive non-overlapping intervals. Initial model load and warm-up are excluded. Components shown are from the median-total pass, not independent component medians.

## Reading the difference

The ends window took 0.3 seconds more than the first-only window within each budget on this workstation. The roughly eight-second difference between budgets is a different comparison and should not be added to that within-budget observation. October's 18% cost index used a different pair of windows and cost basis; it is not this timing difference. These passes do not estimate waiting queues, human work, or throughput under a live arrival stream.
