---
path: Documents/Recovery-evidence/October archive run sheet.md
kind: text
author: Sanjay Mehta
derived_from:
---

# October ticket archive load trial — run sheet

24 September 2024

Patrick, Daniel — the RJS witness windows are confirmed. Please use the same reference and foreground profile on both days. All times below are UTC.

| Date | Archive interval | Load window | Reference |
|---|---:|---|---|
| 1 October | 15 minutes | 09:00–11:00 | 11:00 |
| 3 October | 10 minutes | 09:00–11:00 | 11:00 |

## Before starting

At 08:50 on each day Patrick and I will confirm that the archive is isolated and the archive queue is empty. Check the day's interval and the common request profile before starting; if isolation or the empty queue is not confirmed, wait rather than start the run.

## Run and evidence

From 09:00 until 11:00, plan to issue 90 read enquiries and 30 write requests per minute, 120 requests per minute in all. The planned mix and rate are the same for both runs. Daniel, please save the load source's actual issued requests separately from the planned settings, by UTC interval, including the start and excluding the end of each interval. We need the delivered profile to assess whether the runs can be compared.

I will record each archive set reference and its write start and completion times. At the 11:00 reference, consider only sets completed by 11:00; among those, select the set with the latest restorable coverage limit. Patrick will read back the coverage marker and confirm which records the selected set covers. Keep the completion evidence and the coverage marker with the selected set reference. If completion or latest restorable coverage cannot be established, leave the readback and target assessment unverified.

Compare 11:00 with the selected coverage limit, not the write completion time. The existing trial target is an age of no more than 15 minutes; exactly 15 minutes is within target. Record the age for each run separately. Restore duration is a different measurement. Check the actual load by interval before treating the two points as a matched-load comparison.

Sanjay
