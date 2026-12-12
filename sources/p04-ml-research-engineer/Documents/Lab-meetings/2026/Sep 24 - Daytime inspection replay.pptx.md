---
path: Documents/Lab-meetings/2026/Sep 24 - Daytime inspection replay.pptx
kind: mercer-lab-meeting.pptx
author: Vanessa Nguyen
derived_from:
---

## Slide 1

Layout: Cover

# Daytime inspection replay

Document ID MDR-LDI-20260924-LM-01-R01 | Issued September 24, 2026 | Author Vanessa Nguyen and Brandon Romero

Speaker notes — Vanessa: Brandon and I will show where waiting accumulates under the September replay conditions. This follows the August 25 question about timing, not a new monthly cost comparison.

## Slide 2

Layout: Heading and Body

# One arrival sequence, two reading rules

- 2,400 independent original records, in the same order for both alternatives; each run starts empty.
- Virtual 11:00–15:00: 16 quarter-hour arrival windows. The 12:00 window has 360 arrivals; each other window has 136.
- One virtual worker per run: first pass occupies 3 seconds; a second pass occupies 5 seconds. Continue until every record has a final output.
- First only: up to 2,048 body tokens. Second read: for bodies over 3,200 tokens, read the first 1,536 and last 1,024 after the first pass.

Speaker notes — Brandon: Joshua's September records do not share a series with the August evaluation or cost sets. Within each window the body lengths repeat 1,800, 2,600, 3,200 and 3,600 tokens. The 3,600-token records receive the second pass: 600 overall, including 90 in the noon cohort. A second pass joins the back of the same queue at first output. These worker occupancy times are assumptions, not hardware measurements.

## Slide 3

Layout: Two Columns

# What counts as completion?

Left — First output

- First pass ends and produces an output.
- It is final for the first-only run and for records without a second pass.
- For a record selected for a second read, it is an intermediate result.

Right — Final output

- The second output replaces the first when a second pass is required.
- Measure from acceptance to this final output for each original record.
- Follow the arrival cohort across window boundaries; do not stop at 12:15.

Speaker notes — Vanessa: Emily noticed that the September 10 draft used the first-output column for both alternatives. LD-0720 arrived at 12:07:17, had its first output at 12:11:09 and its final output at 12:17:05. We reaggregated the saved final timestamps; the arrival sequence and selection rule did not change.

## Slide 4

Layout: Table

# 12:00 arrivals: time to final output

| Measure | First only | Second read |
|---|---:|---:|
| Arrival cohort, records | 360 | 360 |
| Median, seconds | 93 | 281.5 |
| p95, seconds | 174 | 817 |
| Maximum, seconds | 183 | 850 |
| Unfinished just before 12:15 | 61 | 145 |
| Of those, waiting | 60 | 144 |

Table note: p95 is the 342nd of 360 durations in ascending order. The previous 450-second second-read p95 used first outputs and is an intermediate measure, not final completion.

Speaker notes — Vanessa: The cohort is defined by acceptance in 12:00–12:15, including records completed later. For the second-read cohort, 236 had a first output before 12:15 but only 215 had a final output; 145 were therefore unfinished. One was executing and 144 were waiting. The 216 final outputs in the 12:00 time window include one record from the preceding arrival window, LD-0544; that is why the window count differs from the cohort's 215.

## Slide 5

Layout: Figure

# Waiting extends beyond the noon arrival window

Figure: Pictures/Charts/Noon replay queue depth.png. Line chart “Noon replay: records waiting for inference”; horizontal axis virtual time PDT, 12:00–12:45, one-minute boundaries; vertical axis original records waiting. Legend: First only; Second read. Shade 12:00–12:15, labelled “360 arrivals”. Values are immediately before events at each boundary and exclude the record in execution. Mark 12:15 at 60 / 144 and 12:30 at 0 / 69, first only / second read.

Caption: The second-read queue is still present at 12:30. A waiting count is a snapshot of all arrivals, not a count restricted to the noon cohort.

Speaker notes — Brandon: Both runs use the same 2,400 arrivals. At 12:15 there are 60 and 144 waiting, with one more record executing in each run. The 360-record noon arrival cohort completes by 12:29:07 in the second-read run. Immediately before 12:30, all 69 waiting records arrived during 12:15–12:30; none belongs to the noon cohort. One additional record is in execution, making 70 unfinished. The second-read waiting line reaches zero at 12:45.

## Slide 6

Layout: Heading and Body

# What we need to observe next

- Brandon: revisit the assumed arrival concentration and worker parallelism.
- Vanessa: identify where to measure the current human confirmation step, which is outside this replay.
- Emily and Fatima: keep the separate-series accuracy work distinct from this timing comparison.
- No acceptable response time has been set. For this replay, report where delay concentrates under the stated assumptions.

Speaker notes — Vanessa: The fixed worker times and designed arrival mix do not establish a real-use latency distribution. We cannot judge acceptability without an agreed response time and observation of the human confirmation step. Continue the current confirmation and keep the usage decision on hold; this report identifies a period for further observation.
