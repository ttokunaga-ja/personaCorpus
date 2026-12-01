---
path: Desktop/Westbury cutoff boundary checks.txt
kind: text
author: Daniel Jennings
derived_from:
---

For Matthew — check the edges before handing over

Cutoff 17:00 UTC, accepted 16:55:00 → 5 minutes remaining → (0,5], not (5,10].
Cutoff 17:00 UTC, accepted 17:00:00 → zero remaining → outside the comparison.
Cutoff 17:00 UTC, accepted 16:59:00; still unconfirmed at 17:01:00 → delay, (0,5]. The 120-second check crosses the cutoff; the acceptance band does not move.
