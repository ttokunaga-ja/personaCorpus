---
path: Documents/長文点検記録分類/Cost-discussions/Noon timings - working draft.docx
kind: mercer-research-note.docx
author: Vanessa Nguyen
derived_from:
---
# Noon timings — working draft

Document ID: MDR-LDI-20260910-RM-01-R01  
Issued: September 10, 2026  
Author: Vanessa Nguyen  
To: Brandon Romero and Emily Chen

## Comparison for reading

The September 9 desk replay placed 360 original records in the 12:00–12:15 virtual PDT arrival interval. Both alternatives used the same arrival order and one virtual worker, starting empty at 11:00. The table follows that arrival cohort, including output after the end of its arrival interval. Durations are measured from acceptance in seconds; p95 is the 342nd value in ascending order.

| Measure | First only | Second read |
|---|---:|---:|
| Records in cohort | 360 | 360 |
| Completed: p95 elapsed seconds | 174 | 450 |
| Not completed immediately before 12:15 | 61 | 124 |

The noon interval creates a backlog in both runs. I would like to check the endpoint and boundary calculation before using this comparison in the lab meeting. These are virtual timings under fixed occupancy assumptions; the current human confirmation is not included, and no acceptable response time has been set.

Margin note: Aggregated from the initial-output column.
