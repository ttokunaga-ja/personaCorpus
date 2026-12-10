---
path: Desktop/Faregate route join.txt
kind: text
author: Matthew Pickering
derived_from:
---

Faregate route join — 16 July, 11:43 BST

The retained 08:29 UTC switch record is one event. The 08:25–08:30 row in the incident-window export is one aggregate: 750 eligible attempts, 60 incident failures, no attempt identifier. There is nothing at attempt level to join to the event.

The retained routing summary flags both the new and the last stable route in that five-minute bucket. It has neither counts nor join keys. It confirms a mixture; it does not say how many eligible or failed attempts belong to either route.

~~Round the switch to 08:30 and assign the whole row to the earlier route.~~

That would be an allocation, not a join. Ask whether the retained minute counters can split the row by attempt-start time; even that would not by itself supply route counts.
