---
path: Documents/Review-notes/Sep 18 - Replay limits.md
kind: text
author: Vanessa Nguyen
derived_from:
---
# September 18 — limits of the noon replay

I had considered spreading the daytime load evenly across each hour. That would hide the interval we set out to inspect: in this arrival sequence, 360 of the 2,400 records arrive in the 12:00–12:15 window. The queue carries into the next window even though the total is unchanged. Keep the arrival times when discussing the result with Brandon.

I also considered deriving response seconds from the monthly cost measurement. The August figures use a common monthly volume, not a time-ordered queue. They do not tell us when a particular record finishes. Conversely, the single virtual worker's fixed three seconds for the first pass and five seconds for a reread are occupancy assumptions for this exercise, not a measured distribution of production latencies. Neither direction of conversion is justified.

The clock stops at final output, after a reread where required. Human confirmation is outside this replay. We have not set an acceptable response time, so the September result can locate a period of concentrated delay under these assumptions, but cannot establish whether it is acceptable.
