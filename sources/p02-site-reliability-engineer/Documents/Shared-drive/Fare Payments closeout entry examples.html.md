---
path: Documents/Shared-drive/Fare Payments closeout entry examples.html
kind: text
author: Daniel Jennings
derived_from:
---

# Fare Payments closeout: entry examples

Daniel Jennings · 3 September 2025

For duty engineers recording a closeout or taking an open evidence item. Use UTC throughout. A rollout end or a Complete status is not a substitute for the three checks in the 9 July guidance.

## A complete set: CHG-4263

Fare summary rounding, 31 July 2025. Each entry is in the retained closeout entries under its key.

| Check | Observed or read back (UTC) | Engineer | Record |
|---|---|---|---|
| Fallback | Previous fare summary confirmed, 31 July 20:02 | Matthew Pickering | CHG-4263-F |
| First watched checkout | Accepted, 31 July 20:11 | Matthew Pickering | CHG-4263-C |
| Second-engineer readback | Recorded fallback and observed checkout result confirmed, 31 July 20:15 | Carys Morgan | CHG-4263-R |

The register was marked Complete at 20:17 UTC, referring to CHG-4263-R. Keep the three evidence entries distinct from the status.

## Later observations: CHG-4368

| Entry | Observation time (UTC) | Entry time (UTC) | Engineer | Result |
|---|---|---|---|---|
| AM-1 | 21 August 2025 07:12 | 21 August 2025 07:12 | Andrew Cartwright | Accepted checkout on morning round |
| V-1 | 28 August 2025 09:18 | 28 August 2025 09:32 | Daniel Jennings | Accepted checkout on controlled service check |

These observations support their own times. Neither establishes the result of the night of 20 August. RR-1 records rollout end at 20:42 UTC and RR-2 the 20:49 UTC Complete stamp; neither records the missing checks.

## Carry each open item at handover

Anjali's 3 September decision requires the change, missing evidence, named owner, next check in UTC and the receiving engineer's timed acknowledgement on each line. Receipt transfers follow-up responsibility; it does not resolve the evidence. Ask the recipient to read the line back and enter their name and acknowledgement time when received.

| Change | Missing evidence | Owner | Next check (UTC) | Receiving engineer | Acknowledged at (UTC) |
|---|---|---|---|---|---|
| CHG-4368 | Timed first watched checkout and result, night of 20 August | Daniel Jennings | 5 September 2025 09:45 | | |
| CHG-4368 | Timed fallback confirmation, night of 20 August | Daniel Jennings | 5 September 2025 09:45 | | |
| CHG-4368 | Named, timed second-engineer closeout readback, night of 20 August | Daniel Jennings | 5 September 2025 09:45 | | |

The acknowledgement in the 29 August desk trial was Carys's receipt of the trial line; it is not an acknowledgement of these actual handover lines. Bring the actual acknowledgement and any late evidence to Anjali's 19 September 09:00 UTC spot check.
