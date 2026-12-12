---
path: Pictures/Reliability-charts/Archive trial request rate.png
kind: chart
author: Daniel Jennings
derived_from:
---

# Archive trial — issued request rate

Horizontal axis: UTC time, 09:00 to 11:00, ticks every 10 minutes including the 11:00 endpoint. Vertical axis: issued requests per minute, 0 to 140. Each point represents the count for a start-inclusive, end-exclusive ten-minute window divided by 10. Draw step lines over the entire interval, not point-to-point interpolation.

| UTC window | 1 October, 15-minute interval | 3 October, 10-minute interval | Planned, both days |
|---|---:|---:|---:|
| 09:00–09:10 | 120 | 120 | 120 |
| 09:10–09:20 | 120 | 120 | 120 |
| 09:20–09:30 | 120 | 120 | 120 |
| 09:30–09:40 | 120 | 120 | 120 |
| 09:40–09:50 | 120 | 120 | 120 |
| 09:50–10:00 | 120 | 120 | 120 |
| 10:00–10:10 | 120 | 120 | 120 |
| 10:10–10:20 | 120 | 120 | 120 |
| 10:20–10:30 | 120 | 120 | 120 |
| 10:30–10:40 | 120 | 120 | 120 |
| 10:40–10:50 | 120 | 80 | 120 |
| 10:50–11:00 | 120 | 80 | 120 |

Legend: 1 October actual, 3 October actual, planned 120/min. Use distinct line patterns and markers for both actual series; planned is dashed. The overlapping 120/min portions must remain distinguishable. Mark the step at 10:40 UTC. Source: intake export, requests issued by the load source.
