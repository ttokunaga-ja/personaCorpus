---
path: Documents/Reading-notes/Faregate population checks.md
kind: text
author: Matthew Pickering
derived_from:
---

# Faregate population checks

15 July 2026 — Matthew, for Daniel

For the 17 July comparison, use the same eligible Faregate checkout population as the incident reconciliation. Assign each attempt to a half-open UTC window by its start time. Apply the same eligibility filter to the attempt counter and to the incident failures matched to those attempts. A failure indication's own timestamp is not a second way to put an attempt into a window; otherwise a late indication could enter a different bucket from its denominator.

The 10:20 UTC reconciliation on 13 July accounted for the 384 initial indications. Of these, 312 were unique eligible failed attempts. The 48 additional retry indications belonged to those same attempts and are excluded from the failure count as duplicates; the 24 diagnostic indications were outside the eligible population and are excluded altogether. Neither disposition is a subtraction from the 4,800 eligible attempts. The count is attempts across the Faregate service, not people or a Westbury-only population.

The incident population is [08:07, 08:41) UTC: 4,800 eligible attempts and 312 matched failures. The 08:00–09:00 hourly row has 8,640 eligible attempts and 312 confirmed incident failures. It covers more time, including the post-recovery watch, so its denominator cannot be substituted for the 34-minute incident population even though its failure numerator is also 312. Equally, 4,800 cannot be used as the denominator for the entire hour.

For each side of 08:29, take both counts from the same time membership and eligibility rule. Check that the two parts sum to 4,800 and 312; identify any row that crosses the boundary rather than silently treating the whole row as one side. The subsequent 08:41–08:56 watch is a separate population.
