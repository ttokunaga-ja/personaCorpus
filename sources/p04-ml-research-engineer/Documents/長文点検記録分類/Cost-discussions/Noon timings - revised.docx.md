---
path: Documents/長文点検記録分類/Cost-discussions/Noon timings - revised.docx
kind: mercer-research-note.docx
author: Vanessa Nguyen
modified_by: Vanessa Nguyen
created: 2026-09-10 13:54
derived_from: Documents/長文点検記録分類/Cost-discussions/Noon timings - working draft.docx
---
# Changes from the September 10 working draft

Replace the Document ID with `MDR-LDI-20260910-RM-01-R02` and Issued with `September 14, 2026`. Retain the title, author and addressees.

In “Comparison for reading”, retain the first two sentences and replace the remainder of that paragraph with:

“The table follows that arrival cohort through final output, including finishes after the end of its arrival interval. For records selected for a second pass, the first output is an intermediate result; the later output replaces it. Durations run from acceptance to final output in seconds. The median is the mean of the two central values and p95 is the 342nd value in ascending order.”

Replace the table with:

| Measure | First only | Second read |
|---|---:|---:|
| Records in noon arrival cohort | 360 | 360 |
| Final output: median elapsed seconds | 93 | 281.5 |
| Final output: p95 elapsed seconds | 174 | 817 |
| Final output: maximum elapsed seconds | 183 | 850 |
| Unfinished immediately before 12:15 | 61 | 145 |
| Of unfinished, waiting for inference | 60 | 144 |

Replace the paragraph following the table and its margin note with:

“The noon interval creates a backlog in both runs; immediately before 12:15, one unfinished record in each run is in service rather than waiting. The earlier 450-second p95 for the second-read run was calculated from initial outputs and is an internal intermediate measure, not final completion. The first-output count before 12:15 was 236; the final-output count for the same 360 arrivals was 215, leaving 145 unfinished. LD-0720 was accepted at 12:07:17, initially output at 12:11:09 and finally output at 12:17:05. The correction uses the saved final marks, with the arrival sequence and second-read rule unchanged (Peak output reconciliation, MDR-LDI-20260914-AW-01-R01).”

“These are virtual timings under fixed occupancy assumptions. They locate the concentration of delay under those conditions; they do not establish a real-world response time. The current human confirmation is outside the replay, and no acceptable response time has been set.”
