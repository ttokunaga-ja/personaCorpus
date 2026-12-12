---
path: Documents/長文点検記録分類/Cost-discussions/Daytime replay conditions.pdf
kind: tex:mercer-research-brief.cls
author: Vanessa Nguyen
derived_from:
---
# Daytime replay conditions

Document ID: MDR-LDI-20260908-RP-01-R01  
Issued: September 8, 2026  
Author: Vanessa Nguyen  
To: Brandon Romero and Emily Chen

## Purpose and input

Compare arrival-to-final-output times under two reading rules, holding the ordered arrivals and worker assumption fixed. Joshua's September set contains 2,400 original records independent of the August evaluation and cost sets. This is a virtual replay, not a measurement of actual deployment. Start each alternative with an empty queue.

| Window start, virtual PDT | Arrivals | Placement within window | Second-read candidates |
|---|---:|---|---:|
| 11:00, 11:15, 11:30, 11:45 | 136 each | floor(900 × j / 136) seconds from start, j = 0…135 | 34 each |
| 12:00 | 360 | floor(900 × j / 360) seconds from start, j = 0…359 | 90 |
| 12:15, 12:30, 12:45 | 136 each | floor(900 × j / 136) seconds from start, j = 0…135 | 34 each |
| 13:00, 13:15, 13:30, 13:45 | 136 each | floor(900 × j / 136) seconds from start, j = 0…135 | 34 each |
| 14:00, 14:15, 14:30, 14:45 | 136 each | floor(900 × j / 136) seconds from start, j = 0…135 | 34 each |
| Total | 2,400 | 16 windows, 11:00 through 15:00 | 600 |

In every window, body lengths repeat 1,800, 2,600, 3,200 and 3,600 tokens in arrival order. Number records LD-0001 to LD-2400 in that order. The length distribution is a designed condition, not an estimate of use.

| Alternative | Input and final output | Worker occupancy |
|---|---|---|
| First only | First up to 2,048 body tokens; first output is final | 3 seconds |
| Second read | Same first pass; if body length exceeds 3,200, run first 1,536 plus last 1,024 tokens and replace the first output. Otherwise first output is final. | 3 seconds first pass; 5 seconds second pass |

Each alternative has one identical virtual worker. Work runs without interruption. Queue entries are ordered by registration time; a second pass joins the back at the first output time. At equal registration time, first passes precede second passes, then original-record key breaks ties. Continue after the arrival window until every record has a final output; the dry run showed why a boundary stop loses pending second passes.

## Measures and boundaries

Elapsed time is acceptance to final output for each original record. Count arrivals and final outputs in half-open 15-minute intervals, including an extra 15:00 interval if needed. At each boundary take the snapshot immediately before events at that second: unfinished means accepted but not finally output; waiting is the subset waiting for its next inference, excluding any record in execution. Distinguish an arrival cohort from all outputs occurring in a time window.

The current human confirmation is outside this replay. No acceptable response time has been set. These fixed occupancy seconds are assumptions, not hardware measurements or an assurance about real response times.
