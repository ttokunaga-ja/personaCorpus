---
path: Documents/Reading-notes/Faregate route denominators.md
kind: text
author: Daniel Jennings
derived_from:
---

# Faregate: what the route join cannot recover

17 July 2026 — Daniel, for Matthew and my follow-up

The minute counters split the retained [08:25, 08:30) UTC bucket by attempt-start time: [08:25, 08:29) contains 590 eligible attempts and 53 incident failures; [08:29, 08:30) contains 160 and 7. Together they reproduce the five-minute 750 and 60. These are totals across routes, not route counts.

The switch record supplies the 08:29 UTC intervention time. The retained routing summary flags both route labels in the crossing bucket, but has neither counts nor join keys. The minute counters have eligible and failed marginal totals by start time, without route. None of these retained records supplies route, eligibility and outcome together for each attempt. There is therefore no defensible way to assign the 750 eligible attempts and 60 failures to the two routes, or to obtain their route-specific denominators and numerators.

Rounding 08:29 to either end of the bucket and giving it all to one side inserts an allocation assumption. Dividing by the four minutes before and one after would also assume traffic and failures follow elapsed time and that time identifies route; the actual minute counts themselves are not proportional to duration. Neither procedure reconstructs the joint data. The earlier window is not a synonym for the new route either: this was a staged rollout, so a clock period before the intervention need not contain only the new route.

The by-time comparison reconciles exactly: [08:07, 08:29) is 283 failures / 3,130 eligible attempts (9.04%); [08:29, 08:41) is 29 / 1,670 (1.74%); combined 312 / 4,800 (6.50%). That agreement establishes the accounting by time, not the missing route split or a causal effect. The 16 July whole-bucket route comparison has been withdrawn; retain the allocation only as a scenario for checking sensitivity.
