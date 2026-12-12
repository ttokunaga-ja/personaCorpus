---
path: Documents/Incidents/2025/2025-10-22/Westbury submissions - corrected.xlsx
kind: brt-refund-reconciliation.xlsx
author: Matthew Pickering
modified_by: Daniel Jennings
created: 2025-10-22 13:12 BST
derived_from: Documents/Incidents/2025/2025-10-22/Westbury submissions - first pass.xlsx
---
# Changes to the Reconciliation sheet

Keep the 22 October 12:00 UTC snapshot, group sizes, confirmed date for row 7, and the column structure from v0.1. This is an internal reference for Matthew and Claire.

- Workbook and sheet title: Westbury refund submission checkpoint — corrected.
- B3: `BRT-RF-20251022-001 v0.2`; E3: `Daniel Jennings`.
- D8: change `2` to `0`. The scheduled time is not a submission confirmation. Leave C8 blank; E8 remains `=B8-D8` and therefore shows 2.
- F7: `Processing-side submission confirmation time present; indicative 3–5 UK working days: 27–29 October`.
- F8: `Scheduled time only; confirmation time not populated. Await submission confirmation before giving a window.`
- D9 remains `=SUM(D7:D8)` and shows 6; E9 remains `=SUM(E7:E8)` and shows 2. B9 remains `=SUM(B7:B8)` and shows 8.
- Replace A10:F10 note with: `v0.1 included scheduled times in the submitted count. v0.2 counts only confirmed submission times at 12:00 UTC on 22 October. The two scheduled-only cases remain pending. Submission is not evidence of bank arrival.`
- Mark F7:F8 and corrected cells D8, E8, D9 and E9 pale red to make the evidence and correction visible.
