---
path: Documents/Recovery-evidence/Archive set and coverage checks.xlsx
kind: brt-recovery-point-comparison.xlsx
author: Daniel Jennings
derived_from:
---

# Ticket archive recovery point comparison

For Sanjay Mehta and Anjali Shah. All date-times in both sheets are UTC.

## Sheet: Recovery points

Management fields: B3 `BRT-RP-20241003-001`; E3 `Daniel Jennings`; B4 Excel date `2024-10-03`; E4 `Ticket archive • 1 and 3 October 2024`.

| Row | A: No. | B: Reference UTC | C: Restorable through UTC | D: Age (min) | E: Target (min) | F: Individual result |
|---|---:|---|---|---|---:|---|
| 7 | 1 | 2024-10-01 11:00 | 2024-10-01 10:43 | =ROUND((B7-C7)*1440,0) | 15 | Over target (17 min) |
| 8 | 2 | 2024-10-03 11:00 | 2024-10-03 10:48 | =ROUND((B8-C8)*1440,0) | 15 | Within target (12 min) |

Both coverage markers precede their reference. The target is inclusive; the age is not restore duration. These are individual observations, not a matched-load comparison. See Set evidence for the completion checks and issued-request evidence.

## Sheet: Set evidence

| Row | A: Set | B: Reference UTC | C: Write start UTC | D: Write complete UTC | E: Restorable through UTC | F: Complete by reference? | G: Issued requests and evidence | H: Comparison condition |
|---|---|---|---|---|---|---|---|---|
| 7 | A-4621 | 2024-10-01 11:00 | 2024-10-01 10:45 | 2024-10-01 10:52 | 2024-10-01 10:43 | =IF(D7<=B7,"Yes","No") | Downloads/archive_ingress_october.csv: 09:00–11:00, each 10-minute window 1,200 issued (900 reads + 300 writes); 14,400 total. | Planned profile observed across recorded windows |
| 8 | A-4657 | 2024-10-03 11:00 | 2024-10-03 10:50 | 2024-10-03 10:56 | 2024-10-03 10:48 | =IF(D8<=B8,"Yes","No") | Downloads/archive_ingress_october.csv: 10:40–10:50 and 10:50–11:00 each 800 issued (600 reads + 200 writes), 80/min; earlier windows 1,200 each. 13,600 total. | Matched-load comparison not established |

The planned rate was 120/min in each run, or 1,200 per ten-minute window. Windows include the start and exclude the end. The 1 October set clocks are from `Documents/Recovery-evidence/2024-10-01_Archive set clocks.csv`; the 3 October set clocks and Patrick's coverage readback are in `Desktop/2024-10-03_Archive witness notes.txt`. The issued-request source for both rows is `Downloads/archive_ingress_october.csv`. Completion establishes eligibility; it is not the coverage marker. The 3 October observation is within target, but the final 20 minutes had a different delivered load, so the difference between the two ages cannot establish the effect of interval or explain its cause.
