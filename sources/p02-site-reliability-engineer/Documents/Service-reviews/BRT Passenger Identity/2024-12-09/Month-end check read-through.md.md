---
path: Documents/Service-reviews/BRT Passenger Identity/2024-12-09/Month-end check read-through.md
kind: text
author: Emma Wilkinson
derived_from:
---

# Identity month-end check: read-through

11 December 2024 · Emma Wilkinson, with Daniel Jennings

For the next reviewer: Daniel and I read the steps agreed on 9 December back against the retained November evidence. This is a walk-through of the boundary, not a record of a capture made at the time.

At the 1 November 00:00 UTC cutoff, a still-open list would show the sign-in outage that started on 31 October at 23:54, with no recovery yet. The first recoveries for November show the same start and a recovery at 00:08 on 1 November. Match the service and start time before treating those entries as the same event; retain a reference to each source, not just the resulting total.

The boundary allocation in `Identity month boundary checks.csv` records 23:54–00:00 as six minutes in October and 00:00–00:08 as eight minutes in November. The end of each slice is exclusive. October's issued table already contains those six minutes; compare that posting with the open-side evidence and keep it as issued. The recovery extract retains the full 14-minute elapsed interval. The six-minute subtraction from the November flash is an allocation correction, not a change to the recovery time.

For a future close, record the open-list reference and the recovery-extract reference together with the matched start, recovery, cutoff and each month's slice. If a still-open entry cannot be matched, record its owner and send the item and available references to Daniel for investigation before publication. Daniel refers an unresolved crossing to Anjali before circulation; do not infer a recovery or close the item merely to release the report.

Decision: `November Identity close decision.docx` (BRT-MT-20241209-001). Allocation: `Identity month boundary checks.csv`. The next operational cutoff is 1 January 2025 00:00 UTC; its records have yet to be captured.
