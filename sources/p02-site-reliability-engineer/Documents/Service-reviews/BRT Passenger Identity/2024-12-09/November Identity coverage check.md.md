---
path: Documents/Service-reviews/BRT Passenger Identity/2024-12-09/November Identity coverage check.md
kind: text
author: Daniel Jennings
derived_from:
---

# November Identity — outcome coverage

4 December 2024 · Daniel to Emma

I checked the scheduled end-to-end sign-in outcomes independently of the recovery-date outage export. Each UTC date from 1 to 30 November has 1,440 scheduled minute slots and 1,440 matched outcomes. The window is 1 November 00:00 inclusive to 1 December 00:00 exclusive.

| UTC date or dates | Days | Eligible per day | Successes per day | Failures per day | Unobserved per day |
|---|---:|---:|---:|---:|---:|
| 1 Nov | 1 | 1,440 | 1,432 | 8 | 0 |
| 18 Nov | 1 | 1,440 | 1,409 | 31 | 0 |
| 2–17 and 19–30 Nov | 28 | 1,440 | 1,440 | 0 | 0 |
| November total | 30 | 43,200 | 43,161 | 39 | 0 |

All scheduled slots have an outcome, so zero unobserved is an observed result, not an assumption from an empty outage list. The recovery extract only lists events that recovered in the period and cannot establish coverage by itself. The eight and 31 failures also agree with the month-boundary allocation; the six minutes before midnight belong to October.
