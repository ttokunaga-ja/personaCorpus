---
path: Documents/Incidents/2026/2026-07-13/Faregate cutback comparison.pptx
kind: brt-reliability-briefing.pptx
author: Daniel Jennings
derived_from:
---
# Faregate cutback comparison

## Slide 1 — Cover

Layout: Cover  
Title: Faregate cutback comparison  
Management field: BRT-RB-20260723-001  
23 July 2026 · Daniel Jennings  
For Anjali Shah and Matthew Pickering · 24 July evidence review  
Document reference: BRT-RB-20260723-001

Speaker notes: We are reviewing what the retained counts can support about the cutback, and what must be brought back before another rollout review.

## Slide 2 — Boundary on the clock

Layout: Figure  
Title: The crossing bucket includes the cutback  
Figure: Horizontal UTC time strip from 08:07 to 08:41 on 13 July. Bracket [08:07, 08:29) as 22 minutes and [08:29, 08:41) as 12 minutes. Mark the cutback at 08:29 and observed recovery at 08:41. Hatch the retained [08:25, 08:30) bucket, 750 eligible / 60 failed. Label its time portions [08:25, 08:29) 590 / 53 and [08:29, 08:30) 160 / 7, across routes.  
Caption: Attempt-start time; endpoints are start-inclusive and end-exclusive. The hatched bucket contains both routes.  
Document reference: BRT-RB-20260723-001

Speaker notes: The minute extract divides the bucket on time. It does not attach route and outcome to each attempt. The routing summary records both route labels in the bucket but provides neither their counts nor join keys.

## Slide 3 — Observed comparison

Layout: Table  
Title: Rates by clock window, not by route  
Document reference: BRT-RB-20260723-001

| 13 July UTC | Minutes | Eligible | Failed | Failed / eligible |
|---|---:|---:|---:|---:|
| [08:07, 08:29) | 22 | 3,130 | 283 | 9.04% |
| [08:29, 08:41) | 12 | 1,670 | 29 | 1.74% |
| Combined | 34 | 4,800 | 312 | 6.50% |

Speaker notes: These are the values Matthew brought on 17 July. The later rate is lower, but the windows need not have comparable traffic or background conditions. Timing and the drop do not establish that cutback caused recovery. The post-recovery watch is outside these windows.

## Slide 4 — Allocation sensitivity

Layout: Table  
Title: Three treatments of the 750 / 60 mixed bucket  
Document reference: BRT-RB-20260723-001

| Scenario | Earlier time proxy eligible / failed (rate) | Mixed eligible / failed (rate) | Later time proxy eligible / failed (rate) | Total eligible / failed |
|---|---|---|---|---|
| Keep separate | 2,540 / 230 (9.06%) | 750 / 60 (8.00%) | 1,510 / 22 (1.46%) | 4,800 / 312 |
| Hypothetically all to earlier | 3,290 / 290 (8.81%) | included earlier | 1,510 / 22 (1.46%) | 4,800 / 312 |
| Hypothetically all to later | 2,540 / 230 (9.06%) | included later | 2,260 / 82 (3.63%) | 4,800 / 312 |

Speaker notes: Daniel withdrew the 16 July draft's whole-to-later allocation presented as an old-route result. This panel retains the arithmetic as a hypothetical allocation only. Neither proxy is a measured route population; the staged rollout also prevents treating all earlier attempts as new-route traffic. Totals reconcile in every case, but that does not validate an allocation.

## Slide 5 — Evidence to return

Layout: Two columns  
Title: Proposal for the next rollout review  
Left: Matthew to bring old and new route eligible attempts and matched incident failures in the same half-open one-minute UTC windows, using common inclusion rules.  
Right: Show coverage, distinguish measured zero from missing, keep unknown or unassigned counts separate, and reconcile to the all-route total. Ask Anjali when evidence is ready to return to the agenda.  
Document reference: BRT-RB-20260723-001

Speaker notes: This is a proposal for the meeting, not a decision to run traffic or schedule a rollout. Ask what the counters can demonstrate and where this inquiry should stop.
