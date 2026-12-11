---
path: Documents/Review-notes/May 15 - Timing comparison notes.md
kind: text
author: Vanessa Nguyen
derived_from:
---

# Timing: what I can say to Michael

Brandon and Emily used the same 480 records, order, equipment and parallelism, three passes per window. Their median totals cover body preparation through completed predictions, without initial model loading or warm-up.

| Budget, body tokens | Head only | Head + tail | Difference |
|---|---:|---:|---:|
| 2,048 | 52.0 s | 52.3 s | 0.3 s |
| 2,560 | 60.0 s | 60.3 s | 0.3 s |

The 0.3 seconds is the observed difference per sweep within each matched budget on that machine. October's 18% is a cost index comparing different windows on a different cost basis; it is not a conversion of these seconds. The roughly eight seconds between budgets is another comparison.

Neither waiting queues nor staff time was measured. Leave an efficiency-improvement claim out of the presentation section. The useful result here is that the position comparison has a measured timing boundary, not that an operational saving was demonstrated.
