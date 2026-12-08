---
path: Documents/Lab-meetings/2025/Dec 18 - Inspection window review.docx
kind: mercer-lab-record.docx
author: Vanessa Nguyen
derived_from:
---

# Inspection window review

Document ID: MDR-LDI-20251218-LR-01-R01  
Issued: December 18, 2025  
Author: Vanessa Nguyen

Meeting: December 18, 2025, 2:00 p.m. PST  
Present: Michael Serrano, Emily Chen, Fatima Rahman, Brandon Romero, Vanessa Nguyen

## Comparison reviewed

Vanessa presented the fixed 480-record long-inspection evaluation, including 180 action-required references. Emily confirmed that the December additions completed the two matched-budget pairs: at 2,048 body tokens, head and head-plus-tail missed 37 and 19; at 2,560, they missed 26 and 11. The head-only 2,048 and head-plus-tail 2,560 results were measured in October; the other two were measured in December. Within each budget the selected token count matches for each record.

Fatima reviewed the paired changes: 22 recovered and four newly missed at 2,048; 18 recovered and three newly missed at 2,560. The LD-409 deadline condition is absent from both end windows, although the 2,048 end window still predicts action required. The visible phrase and the predicted action are separate observations; a non-miss does not establish eight-class correctness.

Brandon reviewed three repetitions per window on the same equipment, sequence and parallelism. Median sweep times were 52.0 and 52.3 seconds at 2,048, and 60.0 and 60.3 seconds at 2,560. Each pair differs by 0.3 seconds on that setup. The interval starts with body preparation and ends at completion of the sweep's predictions; model loading and warm-up are excluded.

## Decision

Michael accepted the matched-budget results as evidence against the hypothesis that length alone explains the whole October difference, and recognized the contribution of access to action text at the tail. The reverse switches and the limits of the evidence reading remain part of the internal research result. Adoption for a use remains on hold; this meeting did not authorize deployment or infer operating throughput from the sweep.

## Filing by December 19

| Owner | Action | Due |
|---|---|---|
| Fatima Rahman | File an index of the examples in the reverse direction, including the position of the effective evidence. | December 19 |
| Brandon Romero | File the matched-input timing conditions and observed sweep times. | December 19 |
| Vanessa Nguyen | File the versions of all four conditions and the separate table for circulation. | December 19 |

References: December matched window comparison.pdf; Dec 18 - Matched window findings.pptx; Matched input timing conditions.xlsx.
