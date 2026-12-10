---
path: Documents/Incidents/2026/2026-07-13/Faregate investigation addendum.docx
kind: brt-incident-review.docx
author: Daniel Jennings
derived_from:
---
# Faregate investigation addendum

Reference: BRT-IR-20260724-001 | Issued: 24 July 2026  
Prepared by: Daniel Jennings  
Version: 1.0 | Incident: INC-260713 | For: Anjali Shah and Matthew Pickering  
Addendum to: BRT-IR-20260714-001, issued 14 July 2026

## Purpose and finding

This addendum records the follow-up comparison requested in the issued incident review. Matthew brought the retained counts to the 17 July 12:00 UTC readback. The two clock windows show a lower observed failure rate after the 08:29 cutback, but they do not establish its effect on recovery. The incident review's account remains the reference for the incident and its original impact reconciliation.

## Comparison by attempt-start time

All intervals are 13 July 2026 UTC, start inclusive and end exclusive. Eligible attempts and incident failures use the common population and matching rules in the retained extracts. The comparison ends at observed recovery; the subsequent watch is not included. Rates are calculated as failed divided by eligible, then rounded to two decimal places.

| Interval UTC | Minutes | Eligible attempts | Incident failures | Failure rate |
|---|---:|---:|---:|---:|
| [08:07, 08:29) | 22 | 3,130 | 283 | 9.04% |
| [08:29, 08:41) | 12 | 1,670 | 29 | 1.74% |
| [08:07, 08:41) combined | 34 | 4,800 | 312 | 6.50% |

The combined counts reconcile to the issued review's 4,800 eligible attempts and 312 failures. A time-window rate is not a route rate.

## Boundary and interpretation

The retained five-minute bucket [08:25, 08:30) contains 750 eligible attempts and 60 failures. The minute extract places 590 attempts and 53 failures before 08:29 and 160 attempts and 7 failures from 08:29 to 08:30. Those are time partitions across routes. The retained routing summary flags both routes in the bucket but supplies neither route counts nor join keys, and the exports do not join route, eligibility and outcome for each attempt. The route denominators and failure numerators cannot be recovered from these margins.

My unissued 16 July draft assigned the whole bucket to the later group and described it as an old-route result. I withdrew that inference after Matthew's review. BRT-SC-20260720-001 retains whole-to-earlier and whole-to-later allocations only as hypothetical sensitivity comparisons; reconciliation of their totals does not make either allocation a route measurement. The staged rollout also prevents treating the earlier clock window as entirely new-route traffic. Other changes in traffic or conditions could also affect the observed difference.

## Closeout and next evidence

On 24 July at 10:30 UTC Anjali, Matthew and I closed this evidence review with the effect of cutback undetermined. Before the next staged rollout review, Matthew will supply eligible attempt and incident failure counts for old and new routes over the same half-open one-minute UTC windows, applying common rules and showing coverage and separately unassigned counts. These must reconcile to the all-route totals. Anjali will decide when the evidence is ready to return to the agenda. This requirement sets no rollout date and does not release the existing hold.

Daniel Jennings
