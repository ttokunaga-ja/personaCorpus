---
path: Documents/Reading-notes/UTC dates on supplier quotes.md
kind: text
author: Daniel Jennings
derived_from:
---

# Inclusive quote dates and exclusive UTC ends

12 December 2025

Louise's quote includes every date from 22 December to 5 January. In the daily table each row begins at 00:00 UTC on the included date and ends at 00:00 UTC the next day, exclusive. The end is the boundary, not an additional day of cover.

| Included date / interval start | Exclusive end | Usage month | Reserved-day GBP |
|---|---|---|---:|
| 31 Dec 2025 00:00 UTC | 1 Jan 2026 00:00 UTC | December 2025 | 70 |
| 1 Jan 2026 00:00 UTC | 2 Jan 2026 00:00 UTC | January 2026 | 70 |
| 5 Jan 2026 00:00 UTC | 6 Jan 2026 00:00 UTC | January 2026 | 70 |

Key each row to its interval start. That gives ten December days, GBP 700, and five January days, GBP 350. If I group by the exclusive end date instead, the 31 December row moves into January: December becomes nine days / GBP 630 and January six / GBP 420. The overall GBP 1,050 still balances, so the total alone will not expose the shifted day.
