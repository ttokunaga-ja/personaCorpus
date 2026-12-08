---
path: Documents/長文点検記録分類/Long-documents/Dec 19 - Inspection comparison index.md
kind: text
author: Vanessa Nguyen
derived_from:
---

# Inspection comparison index

December 19, 2025 — for Emily and me

All four rows refer to the same fixed long-inspection evaluation: 480 records, 180 with an action-required reference. A miss here is a non-action-required prediction on that group. Do not substitute a score table from another collection or treat a non-miss as proof of the correct eight-class prediction.

| Condition | Body-token budget and selection | Measurement | Where to start |
|---|---|---|---|
| A | 2,048: first 2,048 | October; 37 misses | `Documents/長文点検記録分類/Long-documents/October findings for Michael.pdf` |
| B | 2,048: first 1,536 + last 512 | December 4; 19 misses | `Documents/長文点検記録分類/Long-documents/December matched window comparison.pdf` |
| C | 2,560: first 2,560 | December 5; 26 misses | `Documents/長文点検記録分類/Long-documents/December matched window comparison.pdf` |
| D | 2,560: first 1,536 + last 1,024 | October; 11 misses | `Documents/長文点検記録分類/Long-documents/October findings for Michael.pdf` |

Use `Documents/長文点検記録分類/Long-documents/December prediction switches.csv` for the paired miss counts. Compare A with B and C with D to hold the budget fixed. The October A–D comparison changed both the budget and the placement.

For the endpoint of the effective evidence in the original body among switched calls, open Fatima's `Documents/長文点検記録分類/Long-documents/Evidence positions in switched calls.tsv`, then the individual reading in `Documents/長文点検記録分類/Long-documents/Dec 9 - Opposite inspection outcomes.md`. The TSV is a distribution within each switch direction, not across the full evaluation.

For the seconds and measurement endpoints, use Brandon's `Documents/長文点検記録分類/Cost-discussions/Matched input sweep times.tsv` alongside `Documents/長文点検記録分類/Cost-discussions/Matched input timing conditions.xlsx`. Compare within the same input budget; loading and warm-up are outside the sweep.

The interpretation's history is in `Documents/長文点検記録分類/Long-documents/Window interpretation - Draft.docx` and `Documents/長文点検記録分類/Long-documents/Window interpretation - Fatima markup.docx`. These preserve the initial argument and Fatima's changes, not a replacement for the December comparison report.
