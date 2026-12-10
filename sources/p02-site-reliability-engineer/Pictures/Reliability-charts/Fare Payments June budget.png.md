---
path: Pictures/Reliability-charts/Fare Payments June budget.png
kind: chart
author: Daniel Jennings
derived_from:
---

# Fare Payments — June allowance at each cut

Horizontal stacked bars on a cumulative failure-count axis, labelled “Failures in observed allowance”, from 0 to 40, with origin 0 and ticks at 10, 20, 30 and 40. Legend: Used; Remaining.

| Cumulative cut (UTC) | Eligible attempts | Used | Remaining | Total allowance |
|---|---:|---:|---:|---:|
| 2 June 00:00 | 24,000 | 4 | 20 | 24 |
| 2 June 08:00 | 40,000 | 6 | 34 | 40 |

First bar runs from 0 to 4 for used, then 4 to 24 for remaining; label “4 used / 20 remaining; 24 allowed” and “24,000 eligible attempts”. Second runs from 0 to 6 for used, then 6 to 40 for remaining; label “6/40 used (15%)” and “34/40 remaining (85%)”, and “40,000 eligible attempts; 40 allowed”.

Caption: Observed period 1 June 00:00 to 2 June 08:00 UTC, end exclusive. Each bar starts at 1 June 00:00 UTC and ends at its labelled cut. Objective 99.9%.
