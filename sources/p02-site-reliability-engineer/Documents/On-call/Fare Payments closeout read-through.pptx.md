---
path: Documents/On-call/Fare Payments closeout read-through.pptx
kind: brt-reliability-briefing.pptx
author: Daniel Jennings
derived_from:
---

## Slide 1 — Cover

Title: Fare Payments closeout read-through

Management field:
BRT-RB-20250904-001
4 September 2025 · Daniel Jennings

Speaker notes: 11:00 UTC with Anjali, Matthew, Andrew and Carys. We are checking what the records support and how an open evidence item passes between duty engineers.

## Slide 2 — Table

Title: Coverage at the change

| Night check | Supported changes | Required evidence |
|---|---|---|
| Fallback confirmation | 5 of 6 | Route and confirmation time |
| First watched checkout | 5 of 6 | Time and observed result |
| Second-engineer readback | 5 of 6 | Name, time and what was confirmed |

Speaker notes: Six changes marked Complete in the 10 July–22 August register slice. Five have all three entries, giving 15 of 18 checks supported. CHG-4368 has none of these three night entries available. A missing record does not prove the check was not performed.

## Slide 3 — Figure

Title: CHG-4368: three observation periods

Timeline, all UTC:

- 20 August: rollout ended 20:42 (RR-1); Complete status 20:49 (RR-2). Open marker: fallback, first watched checkout and named readback from that night not found.
- 21 August: Andrew's accepted checkout observed and recorded 07:12 (AM-1).
- 28 August: Daniel's accepted checkout observed 09:18; addendum V-1 entered 09:32. Show observation and entry as separate points.

Figure caption: Later accepted checkouts describe their own times; the 20 August night outcome remains pending.

Speaker notes: Ask the group which point is an observation and which is a status or an entry. Neither the next morning nor the later service check supplies the missing night record.

## Slide 4 — Two columns

Title: Try the handover line

Left column — 29 August, first pass:
“Duty to look for checkout record before next review.”
Carys could not identify a person or exact time.

Right column — second pass:
CHG-4368 · missing night fallback, checkout and readback · Daniel · 5 September 09:45 UTC.
Carys read back the owner, missing records and time; her receipt was for the trial.

Speaker notes: Ask a receiving engineer to read back the change, missing item, owner and next UTC check without consulting the rota. Then ask them to acknowledge with their name and time. Receipt passes follow-up; it does not establish the missing result.

## Slide 5 — Heading and body

Title: Carry forward to the next check

- One line for each open item: change reference, missing evidence, named owner, next check in UTC, and receiving engineer's timed acknowledgement.
- Daniel searches for the three CHG-4368 night records at 09:45 UTC on 5 September.
- Anjali checks the handover acknowledgement and any late evidence at 09:00 UTC on 19 September.
- The 20 August night outcome remains pending until evidence supports it.

Speaker notes: Invite Anjali, Matthew, Andrew and Carys to identify any ambiguity in the line. Keep a later observation's time separate from the time it is entered; do not move either back to the night.

Document reference on every slide: BRT-RB-20250904-001.
