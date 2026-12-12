---
path: Pictures/Reliability-charts/Fare Payments activation timeline.png
kind: chart
author: Daniel Jennings
derived_from:
---

# Fare Payments activation timeline

Subtitle: 5 January 2026 · Palmer booking PCS-DF-20251205-001

Use one horizontal elapsed-time axis, labelled “Time (UTC)”, with a single lane labelled “Overflow capacity”. Place the ticks in proportion to elapsed minutes, using the positions below. The timeline starts at 23:10 on 5 January and ends at the midnight boundary on 6 January.

| UTC date and time | Minutes from 23:10 | Tick label |
|---|---:|---|
| 5 January 2026 23:10 | 0 | 23:10 Accepted |
| 5 January 2026 23:18 | 8 | 23:18 Active |
| 5 January 2026 23:48 | 38 | 23:48 Released |
| 6 January 2026 00:00 | 50 | 00:00 Booking expiry (6 Jan) |

Mark the first interval “Waiting · 8 min” and the second “Active · 30 min”. Use distinguishable interval marks on the same scale. Leave the 12 minutes between release and expiry unfilled, with expiry marked only by its own boundary tick.

Legend: “Waiting for active confirmation”; “Capacity active”; “Booking boundary”.

Source line: “BRT watch and Palmer duty extract · Fare Payments clock match”.
