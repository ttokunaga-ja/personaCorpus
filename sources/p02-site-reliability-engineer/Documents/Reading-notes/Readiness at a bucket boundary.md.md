---
path: Documents/Reading-notes/Readiness at a bucket boundary.md
kind: text
author: Daniel Jennings
derived_from:
---

# Readiness at a bucket boundary

25 June 2025 — for Carys

Use the start of the observed quarter against the recorded ready acknowledgement. A pass needs the start to be strictly later than ready. Ready itself means the queue view is open, the watch owner has acknowledged ownership and the first status check is complete.

On 14 June the 11:00–11:15 UTC quarter began at 11:00; Matthew acknowledged ready at 11:08. Its start was eight minutes before ready, so it does not pass. Using 11:15, the end of the bucket, would count it as after readiness even though the first eight minutes started before the acknowledgement. Matthew caught this in the draft timing table; the agreed check uses the start instead.

Equality is a second trap. If a future quarter starts at exactly the recorded ready time, the difference is zero, not a proven lead. Under the strict rule it does not pass. Keep the event and the bucket boundary separate rather than rounding either to make a positive interval.

If the readiness acknowledgement is missing, leave the pass field unresolved. A preparation start alone does not establish that the view, ownership and first check were complete; nor does a later quarter end fill in the missing ready time. Find the watch record or retain the gap explicitly.

See Saturday ramp review.csv and Matthew's comments on Weekend readiness - Matthew marks.docx.
