---
path: Documents/長文点検記録分類/Long-documents/December input verification.pdf
kind: tex:mercer-research-brief.cls
author: Emily Chen
derived_from:
---

# December input verification

Document ID: MDR-LDI-20251203-RM-01-R01  
Issued: December 3, 2025  
Author: Emily Chen  
To: Vanessa Nguyen and Joshua Ramirez

## Boundary check

The checks below used development records only. Body positions are one-based and inclusive; the body-token budget excludes the common control tokens. The first-and-last windows are 1,536 + 512 and 1,536 + 1,024. At or below a budget the complete body is passed once in order. Above it, the two ranges are concatenated in original order.

| Budget | Body length | Selected original positions | Selected | Omitted | Overlap |
|---|---:|---|---:|---|---:|
| 2,048 | 2,047 | 1–2,047 | 2,047 | none | 0 |
| 2,048 | 2,048 | 1–2,048 | 2,048 | none | 0 |
| 2,048 | 2,049 | 1–1,536; 1,538–2,049 | 2,048 | 1,537 | 0 |
| 2,560 | 2,559 | 1–2,559 | 2,559 | none | 0 |
| 2,560 | 2,560 | 1–2,560 | 2,560 | none | 0 |
| 2,560 | 2,561 | 1–1,536; 1,538–2,561 | 2,560 | 1,537 | 0 |

The exact-2,048 probe initially entered the split path and produced 2,047 tokens because the tail start was one position late. The revised branch splits only above the budget. The table records the recheck after that correction: the exact-budget bodies appear once, and the one-token excess is omitted between the windows.

## Scoring readiness

The boundary checks support proceeding with the two scheduled scoring passes. The fixed evaluation reference, model, tokenizer and non-body control tokens remain the same as in October; the development probe did not change the evaluation reference or overwrite the existing scores. After scoring, compare selected counts and input sequences by fixed record key before interpreting differences in predictions.
