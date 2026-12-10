---
path: Documents/Capacity/Shadow headroom calculation.md
kind: text
author: Daniel Jennings
derived_from:
---
# Shadow window headroom — check for Matthew

20 August 2026

The comparison ceiling is 2,800 eligible attempts/min, verified with the normal worker pool and representative workload. The observed rate is the p95 of one-minute eligible attempt rates in the trailing 15 minutes, not a count of compared jobs.

The minimum headroom is 25%: 2,800 × (1 − 0.25) = 2,100 eligible attempts/min maximum p95. Headroom at each checkpoint is (2,800 − p95) / 2,800.

| 19 August checkpoint UTC | Trailing interval UTC | p95/min | Spare/min | Headroom |
|---|---|---:|---:|---:|
| 09:00 | 08:45–09:00 | 1,960 | 840 | 30% |
| 09:15 | 09:00–09:15 | 2,016 | 784 | 28% |
| 09:30 | 09:15–09:30 | 2,044 | 756 | 27% |

The lowest documented checkpoint is 27%, at 09:30 UTC; 2,044 is 56/min below the 2,100/min floor threshold. Matthew stopped at the scheduled 09:30 UTC end. No floor crossing was observed during the window. These figures address capacity, not the explanation of a display difference.
