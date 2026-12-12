---
path: Documents/Recovery-evidence/Archive intake readback notes.md
kind: text
author: Sanjay Mehta
derived_from:
---
# Archive intake readback — next trial

4 October 2024

Patrick — before Daniel compares the recovery points, let us read the intake records together. The October review (BRT-MT-20241004-001) left the interval decision open: the 3 October run fell below its planned intake in the last 20 minutes. A point can still be reported for that run, but the two points cannot be treated as a matched-load comparison on the planned rates alone.

## Readback sheet

Trial dates / isolated windows: ______________________________

Use the same ten-minute UTC boundaries for both runs. Each interval includes its start and excludes its end. Read the planned count, actual requests issued by the load source, and read/write mix separately for each run. Do not substitute the configured rate or archive write count for the issued-request record.

| UTC interval, start inclusive / end exclusive | Run 1 planned; reads / writes issued | Run 2 planned; reads / writes issued | Same plan and mix? | Actuals match plan and each other? | Difference or missing record / follow-up |
|---|---|---|---|---|---|
| __________________ | __________________ | __________________ | ______ | ______ | __________________ |
| __________________ | __________________ | __________________ | ______ | ______ | __________________ |

Continue for every interval in the two windows. Mark any missing record, difference in the two runs or departure from the agreed plan as **hold**; identify the interval and establish the actuals before comparison. A planned 120 requests/min is 1,200 requests in ten minutes: 900 read enquiries and 300 writes. An actual 800 in that interval does not meet that comparison condition, even if the other interval has a complete recovery point. For reference, the 3 October variance extract shows 1,200, 800 and 800 for the intervals starting 10:30, 10:40 and 10:50 UTC respectively; the latter two were each 400 below plan.

Once every interval and request mix has been read back, record both confirmations below. If any interval remains on hold, retain the recovery points as individual observations and leave the comparison open. Only move to the recovery-point comparison after the two confirmations and the interval checks are complete. Use the same position in each window as the UTC reference; compare it with the latest restorable coverage of a set completed by that reference, not with the set completion time.

Patrick Sutcliffe — readback completed (date and time UTC): __________________

Sanjay Mehta — readback completed (date and time UTC): __________________

Outstanding intervals / next check: ______________________________
