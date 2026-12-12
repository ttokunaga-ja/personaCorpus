---
path: Documents/長文点検記録分類/Cost-discussions/Sep 14 - Timing correction.md
kind: text
author: Vanessa Nguyen
derived_from:
---
# Correcting the noon timing endpoint

September 14, 2026  
Emily and Brandon,

Emily's September 11 comments caught my error in the September 10 draft: I called the second-read initial output a completion even when it was only an intermediate result. The initial-output p95 of 450 seconds must not be compared as the final endpoint. The final-output p95 for the same 360 noon arrivals is 817 seconds; first-only remains 174 seconds.

LD-0720 makes the boundary visible. Acceptance was 12:07:17, initial output 12:11:09, and replacement final output 12:17:05 virtual PDT. The replacement is 356 seconds after the initial output and is the endpoint to use. It had an initial result before 12:15 but was not complete immediately before that boundary.

For the noon arrival cohort, 236 of 360 had an initial output before 12:15, giving my draft's 124 apparently unfinished. Only 215 had a final output before the boundary, leaving 145 genuinely unfinished. Those 145 consist of 144 waiting for their next inference and one in execution; unfinished is not the same thing as waiting. One final output in the 12:00 time window belongs to an earlier arrival, LD-0544, so the window's 216 outputs and the cohort's 215 are both correct.

The arrival column and the greater-than-3,200-token second-read threshold have not changed. This is a reaggregation of the final timestamps already saved in Brandon's run, not a new replay. The reconciliation workbook retains the key-level initial and final marks so the calculation can be retraced.
