---
path: Documents/Service-reviews/BRT Passenger Identity/2024-12-09/December close check - Draft.md
kind: text
author: Emma Wilkinson
derived_from:
---

# December close check — discussion draft

Emma Wilkinson · 6 December 2024 · for Monday's review with Anjali and Daniel

## Proposed check

At the UTC month boundary, keep a capture of Passenger Identity sign-in outages still open, including their start and open status at the cutoff. Compare it with the first extract of recoveries in the new month. Match the event and cut its interval at midnight before the monthly posting is reconciled against the previous issued position. Keep the open and recovery references with the check; retain the separate unobserved-minutes field.

## Why the two views

A pull restricted to recoveries in the outgoing month would omit an outage still open at midnight. For the October/November event, that pull would not reveal the 23:54–00:00 October portion: recovery came at 00:08 on 1 November. The November recovery pull by itself carries the full 14 minutes, including six already in October. Matching both sides lets us retain the eight November minutes without counting the first six twice. BRT-AB-20241204-001 sets out the November reconciliation.

## For Anjali on Monday

Who owns the release after the check? What should happen if an open interval and the recovery extract cannot be matched? Leave both points open until agreed; do not assume a mismatch is resolved or that a report can go out while it is outstanding.
