---
path: Google Drive/Shared drives/Elmwood/Planning/Brookdale receipt join - working.xlsx
kind: elmwood-item-alignment.xlsx
author: Heather Callahan
derived_from:
---

# Brookdale receipt join — working

Sheet: Receipt join  
A2: Brookdale receipt join — working  
C3: ELM-CRW-2025-MAP-003 v0.1  
G3: Heather Callahan  
C4: 2025-01-13  
G4: Reading Conditions at Work

## Receipt rows that repeat a learner

The row numbers below identify worksheet cells. Enter C7:C10 as local date-time values. The duplicate group in column A identifies the two rows to compare for each learner.

| Row | A: Duplicate group | B: Learner ref. | C: Received at (EST) | D: Submission version | E: Use in reconciliation |
|---:|---:|---|---|---|---|
| 7 | 1 | B14 | 2024-12-19 10:16 | initial | Keep in receipt history |
| 8 | 1 | B14 | 2025-01-08 14:24 | revised | Use for the instructor decision |
| 9 | 2 | B26 | 2024-12-20 13:08 | initial | Keep in receipt history |
| 10 | 2 | B26 | 2025-01-09 11:36 | revised | Use for the instructor decision |

## Receipt count check

| Row | A: People or events | B:D: Count basis |
|---:|---:|---|
| 11 | =COUNTA(B7:B10) | Receipt events in the two duplicate groups |
| 12 | =MAX(A7:A10) | Learners in the two duplicate groups (one group per learner) |
| 13 | =A11-A12 | Extra rows if events in these groups are counted as people |

Full export: 33 receipt rows for 31 people, an overcount of two if I count joined receipt rows as people. Joining the raw export to the attendance list doubles both of the references shown above. B32 has no receipt row.

Keep the raw history intact. For the learner-level join, select the latest receipt at or before 16:00 on 10 January for each reference, then join those selected records to the attendance list. Keep the row for any participant without a receipt and leave the receipt date blank. Record the instructor decision once per learner against the version reviewed.

Source: final_exercise_receipts_2025-01.csv, Arjun Deshmukh's 10 January export.
