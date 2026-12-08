---
path: Documents/長文点検記録分類/Long-documents/Window interpretation - Draft.docx
kind: mercer-research-note.docx
author: Vanessa Nguyen
derived_from:
---

# Window interpretation — draft for Fatima

Document ID: MDR-LDI-20251215-RM-01-R01  
Issued: December 15, 2025  
Author: Vanessa Nguyen  
To: Fatima Rahman

## Matched comparisons

The fixed evaluation contains 480 inspection records, including 180 with an action-required reference. A miss means a non-action prediction for one of those 180; it does not count an incorrect choice among the action-required classes. We held the model and reference fixed and truncated the records to the stated budgets.

| Body-token budget | First only: misses | First + last: misses | End window |
|---:|---:|---:|---|
| 2,048 | 37 | 19 | first 1,536 + last 512 |
| 2,560 | 26 | 11 | first 1,536 + last 1,024 |

At the same budget the end window reduces the total by 18 and 15 respectively. At the larger budget, first-only misses fall by 11 and the end-window misses by eight. The two comparisons have the same evaluation and are not independent samples.

## Working explanation

The improvement may be explained by retaining the effective evidence at the end: including that evidence lets the classifier recover the missed action. On this reading, the observed benefit is principally the consequence of the end phrase remaining in the selected text. Fatima, please challenge this paragraph against the reverse switches before we use it as the explanation in the report.

## Question for the reading

The paired counts show 22 recovered and four newly missed at 2,048, and 18 recovered and three newly missed at 2,560. The middle instruction in LD-367 and the deadline condition in LD-409 deserve separate inspection. Is the wording above defensible for both examples, and does the retained text alone explain the prediction? I would also like to check how the shorter records should be described in the opening paragraph.
