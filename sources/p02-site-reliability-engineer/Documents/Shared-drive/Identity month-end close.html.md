---
path: Documents/Shared-drive/Identity month-end close.html
kind: text
author: Emma Wilkinson
derived_from:
---

# Passenger Identity: month-end availability close

Reliability and Identity teams · Emma Wilkinson · 12 December 2024

Use this flow from the December 2024 reporting window onwards, before the monthly report is circulated. Times and month boundaries are UTC. Treat the start of an outage as inclusive and its recovery as exclusive.

1. **Keep the open list.** At the previous UTC month-end, duty saves the Passenger Identity sign-in outages still open at the cutoff. Preserve each start and its state at the cutoff, even if recovery is recorded later.
2. **Keep early recoveries.** Incoming duty saves the first current-month recovery extract beside the open-list reference. Retain the original start and recovery times; a recovery-month extract can include time already posted in the previous month.
3. **Match and clip.** Emma matches service and event start across the two records, then checks the recovery and divides a crossing interval at 00:00 UTC with Daniel. Record both source references, the cutoff, the two slices and their minutes. Do not discard a row simply because it started in the previous month.
4. **Compare the postings.** Daniel compares the prior slice with the issued prior-month posting and reconciles the current-month slice against the first cut. Preserve the issued prior position where it is correct. Keep unobserved minutes as a separate field; establish their value from outcome coverage rather than assuming a recovery extract proves complete observation.
5. **Record and release.** Emma records the match and her check for Daniel. If an open entry cannot be matched, retain its owner and references and send it to Daniel for investigation. Daniel refers any unresolved crossing to Anjali before circulation; hold the report until the crossing is resolved. Daniel reconciles the postings before he circulates the report.

| Responsibility | Action |
|---|---|
| Duty team at cutoff | Save the still-open list with start and cutoff state. |
| Incoming duty | Save the early recovery extract alongside the open-list reference. |
| Emma Wilkinson | Match the records, check the cut with Daniel and record the check. |
| Daniel Jennings | Investigate unmatched entries, reconcile postings and circulate the report; refer unresolved crossings to Anjali. |
| Anjali Shah | Consider unresolved crossings before release. |

Worked reference: [issued November Identity availability](../Service-reviews/BRT%20Passenger%20Identity/2024-12-09/November%20Identity%20availability.pdf), BRT-AV-20241210-001. The 31 October 23:54–1 November 00:08 outage is 14 minutes elapsed: six already in October and eight in November. With the separate 31-minute November outage, November has 39 failed minutes. The issued report retains zero unobserved minutes on the basis of the outcome coverage check.
