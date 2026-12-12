---
path: Documents/Lab-meetings/2026/Sep 24 - Peak replay discussion.docx
kind: mercer-lab-record.docx
author: Vanessa Nguyen
derived_from:
---
# Daytime inspection replay — discussion

Document ID: MDR-LDI-20260924-LR-01-R01  
Issued: September 24, 2026  
Author: Vanessa Nguyen  
Meeting: September 24, 2026, 1:30–2:15 p.m. PDT  
Present: Michael Serrano, Brandon Romero, Emily Chen, Fatima Rahman, Vanessa Nguyen

## Report and discussion

Brandon and Vanessa presented the replay of the same 2,400 independent original records in the same arrival order for each plan. Each plan began empty with one virtual worker. The 12:00–12:15 arrival window contained 360 records. Occupancy times were fixed assumptions, not measurements of a deployed service.

At the 12:15 boundary, 61 first-only records and 145 second-read records were unfinished. Of these, 60 and 144 respectively were waiting; one in each plan was in service. At 12:30 the second-read plan still had 69 waiting and one in service, while the first-only queue had cleared. These snapshots are taken immediately before events at the boundary.

Emily's review distinguished first output from final output. For the 360 noon arrivals the final-output p95 was 174 seconds for first-only and 817 seconds for second-read. The earlier 450-second figure used the intermediate first output for the latter. The corrected comparison follows each original record through any reread, including finishes in a later window.

## Decision and limits

We have not set an acceptable response time or confirmation workload. Report the period in which delay concentrates under these assumptions; do not infer a response guarantee or suitability for use. The current human confirmation remains in place and the proposed change to routing remains on hold. The replay does not measure the human confirmation step or establish a real-world latency distribution.

## Follow-up

| Owner | Work to bring back | Reconsideration date |
|---|---|---|
| Brandon Romero | Revisit the arrival concentration and assumptions about worker parallelism. | |
| Emily Chen | Check the final-output boundary and its application when results cross windows. | |
| Vanessa Nguyen | Identify possible observation points for the current human confirmation and correction work. | |
| Fatima Rahman | Continue the separate-series accuracy work with Emily, keeping it distinct from timing. | |

No reconsideration date was set. The next comparison needs agreed conditions and a separate discussion of acceptable response time and workload.
