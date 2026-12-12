---
path: Documents/Capacity/Fare Payments clock match.csv
kind: text
author: Daniel Jennings
derived_from:
---

```csv
Booking reference,Event,BRT watch evidence,BRT watch UTC,Palmer duty evidence,Palmer duty UTC,Difference (min)
PCS-DF-20251205-001,Acknowledgement,Request acknowledgement,2026-01-05T23:10:00Z,REQUEST_ACCEPTED,2026-01-05T23:10:00Z,0
PCS-DF-20251205-001,Active confirmation,Active confirmation,2026-01-05T23:18:00Z,CAPACITY_ACTIVE,2026-01-05T23:18:00Z,0
PCS-DF-20251205-001,Release,Release readback,2026-01-05T23:48:00Z,CAPACITY_RELEASED,2026-01-05T23:48:00Z,0
```

Reconciliation notes outside the CSV:

- BRT watch evidence is from Matthew Pickering’s January overflow watch extract.md. The Palmer duty evidence column gives the event codes in Palmer duty timing extract.csv.
- Difference is Palmer UTC minus BRT UTC in minutes. The three cells in column G are the exported values of `=(F2-D2)*1440`, `=(F3-D3)*1440` and `=(F4-D4)*1440` after parsing the UTC timestamps as spreadsheet datetimes.
- The booking expiry at 6 January 2026 00:00 UTC is a cover boundary and has no matched duty-event row.
