---
path: Pictures/Charts/Time by matched input budget.png
kind: chart
author: Brandon Romero
derived_from:
---

# One pass over 480 records: matched input timing

Horizontal axis: body-token budget, 2,048 and 2,560. Vertical axis: seconds per pass over the same 480 records. Offset the first-only and first-plus-last groups slightly within each budget; plot each of the three repetitions as a point and mark the median separately.

| Budget | Window | Three observed totals (seconds) | Median (seconds) |
|---:|---|---|---:|
| 2,048 | First 2,048 | 51.8, 52.0, 52.2 | 52.0 |
| 2,048 | First 1,536 + last 512 | 52.2, 52.3, 52.5 | 52.3 |
| 2,560 | First 2,560 | 59.8, 60.0, 60.2 | 60.0 |
| 2,560 | First 1,536 + last 1,024 | 60.1, 60.3, 60.5 | 60.3 |

Legend: first only; first + last; median. Display a continuous seconds axis spanning at least 51–61 so the observed range and separation between budgets are readable. Preparation through completed predictions; load and warm-up excluded. Three passes per window on the same workstation.
