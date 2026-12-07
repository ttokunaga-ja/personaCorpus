---
path: Documents/Reading-notes/Watch cutoff and receipt time.md
kind: text
author: Daniel Jennings
derived_from:
---

# Watch cutoff and receipt time

The two 01:15 UTC entries on 29 March happen to have the same value, but they answer different questions. The Fare Payments monitoring interval ending at 01:15 UTC is the interval Andrew recorded as the cutoff. Carys acknowledged receiving that check at 01:15 UTC; her local clock showed 02:15 BST. Andrew remained the watch owner.

For the export match I need the service and the dated UTC cutoff, compared with the export's UTC window end. Both records already use UTC, so there is no conversion to make. Who acknowledged the check and when belongs to the handover record; it does not identify the monitoring row.

The 05:45 UTC cutoff on 29 March matches its export window end even though there is no named receipt against that line. The only named receipt requested was for the middle check. The 06:00 UTC handover is a change of duty, not another monitoring cutoff in this extract.
