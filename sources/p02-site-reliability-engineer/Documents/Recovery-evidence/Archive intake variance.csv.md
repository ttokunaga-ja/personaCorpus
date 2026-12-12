---
path: Documents/Recovery-evidence/Archive intake variance.csv
kind: text
author: Daniel Jennings
derived_from:
---

```csv
window_start_utc,window_end_utc,planned_requests,actual_requests,actual_minus_planned,window_note
2024-10-03T10:30:00Z,2024-10-03T10:40:00Z,1200,1200,=D2-C2,10-minute window; start inclusive and end exclusive
2024-10-03T10:40:00Z,2024-10-03T10:50:00Z,1200,800,=D3-C3,10-minute window; start inclusive and end exclusive
2024-10-03T10:50:00Z,2024-10-03T11:00:00Z,1200,800,=D4-C4,10-minute window; start inclusive and end exclusive
```

The differences evaluate to 0, -400 and -400 requests respectively. Actuals are issued requests from Sanjay's intake export.
