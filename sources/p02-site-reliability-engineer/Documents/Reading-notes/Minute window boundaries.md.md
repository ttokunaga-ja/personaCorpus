---
path: Documents/Reading-notes/Minute window boundaries.md
kind: text
author: Daniel Jennings
derived_from:
---

# Minute window boundaries

26 September 2024

Use UTC throughout. Each counting window includes its start and excludes its end. The ten one-minute rows in [10:50, 11:00) begin at 10:50, 10:51, 10:52, 10:53, 10:54, 10:55, 10:56, 10:57, 10:58 and 10:59 UTC. The row beginning at 11:00 belongs to the next interval; leave it out of this window.

For a ten-minute window at the planned 120 issued requests/min, the expected count is 10 × 120 = 1,200 requests. Compare that with requests actually issued by the load source over those same boundaries. Archive writes count only one part of the request mix, so they cannot stand in for all issued requests. The setting on the run screen is the intention, not a count of requests actually sent.

Keep missing source counts open until found; do not infer them from the setting or the archive.
