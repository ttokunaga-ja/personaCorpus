---
path: Documents/長文点検記録分類/Cost-discussions/Sep 2 - Peak study scope.md
kind: text
author: Vanessa Nguyen
derived_from:
---
# Peak study — discussion with Brandon

September 2, 2026

The August 25 routing check left two related but different questions. Brandon was to look at arrivals by time of day and inference duration; I was to work on who checks and handles a delayed result. Let's first isolate the arrival-to-output measurement. This is a desk replay, not a measurement of the current human confirmation or its handoff.

The August cost review used 100,000 original records in a normal month: $3,600 for first-only and $4,800 for the measured 25% second-read condition. Those monthly figures do not tell us when work arrives or how long a queue might persist. The same monthly total could include a concentrated daytime interval. Keep the August cost calculations as the reference; this exercise does not revise them or the $4,500 ceiling.

Ask Joshua for 2,400 records independent of the August scoring and cost sets. Brandon and I should replay the same ordered arrivals under both input rules, starting each run empty and retaining the final output even after arrivals stop. Record the initial and replacement outputs separately so that we can follow each original record. We need an explicit clock, queue and service assumption before reading a difference in elapsed time.

The result can locate a delay under those assumptions. It cannot establish a response guarantee or settle adoption: no acceptable response time or recovery workload has been agreed, and the present human confirmation remains in place.
