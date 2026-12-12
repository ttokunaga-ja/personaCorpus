---
path: Documents/Recovery-evidence/RJS October archive observations.pdf
kind: tex:rjs-storage-witness.cls
author: Patrick Sutcliffe
derived_from:
---

# October ticket archive witness observations

Report: RJS-WS-20241004-001  
Issued: 04 Oct 2024  
Witness: Patrick Sutcliffe, RJS Data Storage Ltd  
For: Daniel Jennings and Sanjay Mehta, BRT Booking Systems Ltd

## Observation conditions

The isolated archive trials ran on 1 and 3 October, each from 09:00 to 11:00 UTC. The scheduled archive intervals were 15 and 10 minutes respectively. At 08:50 UTC on each day Sanjay and I checked the isolation and empty archive queue. The planned issued load was 120 requests per minute, with three read enquiries to one write request. At 11:00 UTC we identified a completed set and read back its recoverable coverage. Start, completion and coverage are distinct clocks.

## Witness observations

| No. | Evidence checked | Witness observation |
|---:|---|---|
| 1 | 1 October, A-4621; 11:00 UTC reference | Set started at 10:45 UTC and completed at 10:52 UTC. It was complete by the reference. Readback confirmed coverage through 10:43 UTC, 17 minutes before the reference. |
| 2 | 3 October, A-4657; 11:00 UTC reference | Set started at 10:50 UTC and completed at 10:56 UTC. It was complete by the reference. Readback confirmed coverage through 10:48 UTC, 12 minutes before the reference. |
| 3 | Sanjay's issued-request record, 3 October | The intervals 10:40–10:50 and 10:50–11:00 UTC each show 800 requests, or 80/min, against 1,200 planned. The same delivered load across the two trials cannot be confirmed. |

The 15-minute trial target is inclusive: the first observation is two minutes over, the second three minutes within. These are individual observations and do not establish why the points differ.

## Follow-up

Before comparing recovery points in the next trial, Sanjay and I will read the planned and actual intake together for each ten-minute UTC interval, including the request mix. Any difference or missing interval holds the comparison; retain each coverage observation separately. A date for the next trial has not yet been fixed.

Patrick Sutcliffe  
RJS Data Storage Ltd
