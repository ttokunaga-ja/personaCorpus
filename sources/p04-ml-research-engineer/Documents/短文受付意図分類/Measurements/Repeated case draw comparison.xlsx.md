---
path: Documents/短文受付意図分類/Measurements/Repeated case draw comparison.xlsx
kind: mercer-adjudication.xlsx
author: Fatima Rahman
derived_from:
---

# Repeated case draw comparison

Document ID: MDR-STI-20251111-AW-01-R01  
Issued: November 11, 2025  
Author: Fatima Rahman  
Scope: April fixed evaluation, examples for lab discussion

## Sheet: Position counts

| Example | Received position | Body | Fixed reference | Saved prediction | Document / case counts |
|---|---:|---|---|---|---|
| A-143 | 1 | Weekday enquiry | Schedule check | Schedule check | 184: 1 / 417: 3 |
| A-143 | 2 | “Is that still the time on your calendar?” | Schedule check | Reschedule | 184: 0 / 417: 3 |
| A-286 | 1 | Cannot enter the portal | Access issue | Access issue | 1328: 0 / 1362: 2 |
| A-286 | 2 | Number rejected | Access issue | Access issue | 1328: 1 / 1362: 2 |
| A-286 | 3 | “Please correct the contact listed on the record.” | Correct record | Access issue | 1328: 1 / 1362: 2 |

Positions are receipt order within the fixed evaluation. Counts are body appearances in the scoring matrix, not distinct bodies.

## Sheet: Repetition totals

| Example | Method | Repetition | Example body appearances | All body appearances | Macro-F1 |
|---|---|---:|---:|---:|---:|
| A-143 | Document | 184 | 1 | 935 | 0.812 |
| A-143 | Case | 417 | 6 | 951 | 0.798 |
| A-286 | Document | 1328 | 2 | 935 | 0.841 |
| A-286 | Case | 1362 | 6 | 924 | 0.857 |

The example subtotal is only the named case; the total includes every body appearance in that repetition. Document and case repetition numbers are independent, not matched pairs. The case method moves the bodies together; these examples do not establish a common direction of score change. References and predictions remain fixed.

Sources: Follow-up draw multiplicities.tsv, for position counts; Intake resampling runs.csv, for repetition totals and scores; Nov 10 - Follow-ups in two draws.md, for the reference and prediction readings.
