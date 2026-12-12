---
path: Documents/Incidents/2025/2025-10-22/Westbury submissions - first pass.xlsx
kind: brt-refund-reconciliation.xlsx
author: Matthew Pickering
derived_from:
---
# Westbury refund submission checkpoint — first pass

Workbook and sheet title: Westbury refund submission checkpoint — first pass
Sheet: Reconciliation
B3: BRT-RF-20251022-001 v0.1
E3: Matthew Pickering
B4: 22 October 2025
E4: Eight awaiting submission at 21 October 10:00 UTC; checked 22 October 12:00 UTC

| Row | A: Group | B: Cases | C: Confirmed submission date UTC | D: Counted as submitted | E: Awaiting submission | F: Basis used |
|---|---|---:|---|---:|---:|---|
| 7 | Confirmation time present | 6 | 2025-10-22 | 6 | =B7-D7 | Processing-side confirmation time present |
| 8 | Scheduled time present | 2 | | 2 | =B8-D8 | Scheduled time present; confirmation time not populated |
| 9 | Total | =SUM(B7:B8) | | =SUM(D7:D8) | =SUM(E7:E8) | |

A10:F10: Working note: first pass counts a value in either the submission time or scheduled time field. Read the field selection with Daniel before distribution. This is a submission count, not evidence of bank arrival.
