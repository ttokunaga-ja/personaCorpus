---
path: Documents/Service-reviews/BRT Passenger Identity/2024-12-09/November Identity readout.pptx
kind: brt-reliability-briefing.pptx
author: Daniel Jennings
derived_from:
---

# November Identity readout

Document reference on every slide: BRT-RB-20241206-001

## Slide 1 — Title

Layout: Title slide

Title: Passenger Identity — November availability  
Subtitle: Monthly service review · 9 December 2024, 10:00 UTC

Cover management details:

- Document reference: BRT-RB-20241206-001
- Document date: 6 December 2024
- Prepared by: Daniel Jennings
- For: Anjali Shah and Emma Wilkinson

Speaker notes: The publication decision is requested at Monday's review. This readout distinguishes the December 6 preparation date from the December 9 meeting.

## Slide 2 — Where the interval crosses midnight

Layout: Title and content

Title: One interruption, two reporting months

Diagram: horizontal UTC minute ruler from 31 October 23:54 to 1 November 00:08, with one tick per minute. Mark 23:54 at the start, 00:00 after six minutes and 00:08 at the end. A bracket spanning the whole interval reads “14 elapsed minutes”. Two adjoining bands show 23:54–00:00 as “6 min · October posting” and 00:00–00:08 as “8 min · November charge”. Label the 00:08 recovery endpoint exclusive. Legend: October posting; November charge.

- Emma matched the same event by service and start time to the October issued entry.
- October already includes the first six minutes; the remaining eight belong to November.

Speaker notes: Service recovered at 00:08 UTC. Midnight is the reporting cutoff, not a recovery time. The elapsed interruption remains fourteen minutes; the cut assigns its minutes to the correct month. Starts are inclusive and endpoints exclusive.

## Slide 3 — From flash to November charge

Layout: Title and content

Title: Reconcile the 45-minute flash

| Source interval, UTC | Flash minutes | Already in October | Adjustment | November minutes |
|---|---:|---:|---:|---:|
| 31 Oct 23:54 – 1 Nov 00:08 | 14 | 6 | −6 | 8 |
| 18 Nov 07:42 – 08:13 | 31 | 0 | 0 | 31 |
| Total | 45 | 6 | −6 | 39 |

- The 18 November event stays at 31 minutes.
- Retain the October issued table; the adjustment is to the November flash.

Speaker notes: BRT-AV-20241202-001 used a recovery-month extract and carried the full fourteen minutes. BRT-AB-20241204-001 matches the issued October entry and clips at the UTC boundary. Dropping the overnight row would wrongly remove eight November minutes.

## Slide 4 — Availability and evidence

Layout: Title and content

Title: Compare against the target before rounding

| November UTC | Minutes |
|---|---:|
| Eligible | 43,200 |
| Successful | 43,161 |
| Failed | 39 |
| Unobserved | 0 |

- 1 − 39 / 43,200 = 99.909722…%; displayed: 99.91%.
- At 99.9%, the allowance is 43.2 failed minutes. The result is 4.2 minutes below that allowance.
- Flash: 1 − 45 / 43,200 = 99.895833…%; its 99.90% display does not establish a pass.

Speaker notes: Compare the unrounded values: 99.909722…% exceeds 99.9%, while 99.895833…% is below it. Zero unobserved is based on independently matched outcomes for all 30 days, 1,440 per day, not an inference from the recovery-only export. Four additional whole failed minutes would still fit within the allowance.

## Slide 5 — Decision requested

Layout: Title and content

Title: Agree the November issue and the next check

- Agree publication of November sign-in availability at 99.91%, with 39 failed and zero unobserved minutes.
- Keep October's issued entry unchanged.
- Before the next issue, compare the month-end still-open list with early recoveries, match the event and reconcile both sides of the boundary.
- For discussion: who owns release, and what happens when an open interval and recovery cannot be matched?

Speaker notes: Emma's 6 December discussion draft proposes retaining both source references and the separate unobserved field. Ask Anjali to decide the release owner and the treatment of an unresolved match. These points are not yet agreed; the next reporting window check remains ahead.
