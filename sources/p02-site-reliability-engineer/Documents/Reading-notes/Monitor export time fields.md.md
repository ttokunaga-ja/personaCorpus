---
path: Documents/Reading-notes/Monitor export time fields.md
kind: text
author: Daniel Jennings
derived_from:
---

# Monitor export time fields

23 March 2026

For a duty review, save the existing Fare Payments five-minute monitoring summary as CSV and retain the service and dated UTC window start and end. The end identifies the completed interval: for example, 29 March 01:10–01:15 UTC has a cutoff of 29 March 01:15 UTC. Use the service and dated UTC end to find that interval again.

The duty line needs its observation cutoff in UTC. Keep the receiver's name and acknowledgement time in separate fields: they tell us who received the check and when, not which monitoring interval ended. Even if the two times happen to share a minute, they are not interchangeable.

Use the saved CSV for the evidence comparison; don't copy time labels from a local display into the UTC field. A change-of-cover time is a rota boundary and is not automatically a monitoring cutoff.
