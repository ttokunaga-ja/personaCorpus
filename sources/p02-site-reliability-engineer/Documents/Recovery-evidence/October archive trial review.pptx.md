---
path: Documents/Recovery-evidence/October archive trial review.pptx
kind: brt-reliability-briefing.pptx
author: Daniel Jennings
derived_from:
---

# Slide 1 — Cover

Layout: Cover

Title: October ticket archive trial review

Management fields:
BRT-RB-20241004-001  
04 Oct 2024 · Daniel Jennings

Document reference: BRT-RB-20241004-001

Speaker notes: For the 4 October 10:00 UTC review with Anjali Shah, Sanjay Mehta, Patrick Sutcliffe and Claire Hutchinson. I would like a decision on whether the observations support an interval comparison.

# Slide 2 — Witness conditions

Layout: Two columns

Title: Two isolated runs, one planned profile

Left column:
- 1 October: 15-minute archive interval
- 3 October: 10-minute archive interval
- Both runs: 09:00–11:00 UTC, isolated environment

Right column:
- Isolation and empty archive queue checked at 08:50 UTC
- Planned 120 issued requests/min: 90 read enquiries and 30 write requests
- At 11:00 UTC identify a completed set and read back its coverage limit

Document reference: BRT-RB-20241004-001

Speaker notes: Patrick and Sanjay witnessed the initial checks. The profile describes what was planned; the intake export is needed to establish what was actually issued. The witness report is RJS-WS-20241004-001.

# Slide 3 — Coverage at the reference

Layout: Table

Title: Completed sets and coverage at 11:00 UTC

| Trial | Set: start / completion UTC | Coverage through UTC | Age at 11:00 | 15-minute target |
|---|---|---|---:|---|
| 1 Oct · 15-minute interval | A-4621: 10:45 / 10:52 | 10:43 | 17 min | 2 min over |
| 3 Oct · 10-minute interval | A-4657: 10:50 / 10:56 | 10:48 | 12 min | 3 min within |

Document reference: BRT-RB-20241004-001

Speaker notes: Both sets had completed by 11:00 UTC. Completion establishes eligibility; subtract the coverage limit from the reference, not the completion time. The target is inclusive. The workbook is BRT-RP-20241003-001. These are individual observations.

# Slide 4 — Issued request rate

Layout: Figure

Title: Actual intake diverged at 10:40 UTC

Figure: Archive trial request rate. Horizontal axis UTC 09:00–11:00, ticks every ten minutes including 11:00; vertical axis issued requests/minute, 0–140. Step series in start-inclusive, end-exclusive ten-minute windows:

| UTC window | 1 Oct actual | 3 Oct actual | Planned both days |
|---|---:|---:|---:|
| 09:00–09:10 | 120 | 120 | 120 |
| 09:10–09:20 | 120 | 120 | 120 |
| 09:20–09:30 | 120 | 120 | 120 |
| 09:30–09:40 | 120 | 120 | 120 |
| 09:40–09:50 | 120 | 120 | 120 |
| 09:50–10:00 | 120 | 120 | 120 |
| 10:00–10:10 | 120 | 120 | 120 |
| 10:10–10:20 | 120 | 120 | 120 |
| 10:20–10:30 | 120 | 120 | 120 |
| 10:30–10:40 | 120 | 120 | 120 |
| 10:40–10:50 | 120 | 80 | 120 |
| 10:50–11:00 | 120 | 80 | 120 |

Legend: 1 October actual; 3 October actual; planned 120/min. Distinguish overlapping series and mark the 10:40 step. Figure source: Pictures/Reliability-charts/Archive trial request rate.png.

Figure caption: Issued requests per ten-minute window divided by ten; 11:00 is the end boundary.

Document reference: BRT-RB-20241004-001

Speaker notes: From 10:40 to 11:00 on 3 October the source issued 80/min. We cannot establish the same actual load conditions. The reason for the five-minute difference in recovery points cannot be determined from these runs.

# Slide 5 — Proposed decision

Layout: Heading and body

Title: Retain observations; defer interval decision

- Keep 17 minutes and 12 minutes as the respective observed coverage ages against the 15-minute target.
- Do not treat the two runs as a matched-load comparison; defer deciding whether to shorten the interval.
- Before the next recovery-point comparison, Patrick and Sanjay should read planned and actual intake and mix together for each ten-minute UTC window. Hold comparison for a mismatch or missing window.
- Continue the existing operator explanation while the decision remains open.

Document reference: BRT-RB-20241004-001

Speaker notes: Ask Anjali, Sanjay, Patrick and Claire whether they agree with this treatment. No next trial date is fixed. This proposal does not change the live interval or operator recovery terms.
