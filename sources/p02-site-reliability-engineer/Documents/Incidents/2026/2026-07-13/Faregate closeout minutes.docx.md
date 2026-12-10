---
path: Documents/Incidents/2026/2026-07-13/Faregate closeout minutes.docx
kind: brt-reliability-meeting.docx
author: Daniel Jennings
derived_from:
---
# Faregate evidence review — closeout

Reference: BRT-MT-20260724-001  
Issued: 24 July 2026  
Recorded by: Daniel Jennings

## Agenda

Meeting: 24 July 2026, 10:30 UTC (11:30 BST).  
Present: Anjali Shah, Matthew Pickering, Daniel Jennings.

Reconcile the retained comparison, consider the boundary allocation and decide what can close and what must return to change review.

## Evidence reviewed

Matthew's 17 July readback compared eligible attempts by start time: [08:07, 08:29) had 283 failures in 3,130 attempts (9.04%); [08:29, 08:41) had 29 in 1,670 (1.74%). Together these give 312 in 4,800 (6.50%). The group accepted this as a comparison by time, with the post-recovery watch excluded.

The retained [08:25, 08:30) bucket contains 750 attempts and 60 failures across both routes. The minute extract splits it into 590/53 before 08:29 and 160/7 after, but neither export contains the route/outcome join or route denominators. The group accepted withdrawal of Daniel's 16 July inference that allocated the whole bucket to the old route. The workbook's whole-bucket allocations remain hypothetical sensitivity cases.

## Decisions and owners

Anjali closed this July evidence review. The effect of the cutback on recovery remains undetermined; the lower later clock rate alone does not establish causation. Closing the review does not settle the effect question or release the held rollout.

| Owner | Action | When / condition |
|---|---|---|
| Matthew Pickering | Supply old- and new-route eligible attempt and incident failure counts in matching half-open one-minute UTC windows, under common rules, with coverage and unassigned counts explicit. Reconcile them to the all-route totals. | Prerequisite to another staged rollout review; no rollout date set. |
| Daniel Jennings | Issue the incident investigation addendum recording the time comparison, limitation and decision. | Following this meeting. |
| Anjali Shah | Decide when the returned evidence is ready to put the review on the agenda. | After Matthew supplies the evidence. |
