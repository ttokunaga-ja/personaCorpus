---
path: Documents/長文点検記録分類/Cost-discussions/Matched input timing conditions.xlsx
kind: mercer-adjudication.xlsx
author: Brandon Romero
derived_from:
---

# Sheet: Adjudication

A2: Matched input timing conditions  
B3: MDR-LDI-20251211-AW-01-R01  
E3: December 11, 2025  
B4: Brandon Romero  
E4: 480 fixed evaluation records; four windows, three passes each

| Row | A: Ref. | B: Comparison condition | C: Evidence source | D: Status | E: Draft location | F: What to verify |
|---:|---:|---|---|---|---|---|
| 6 | 1 | Same 480 records and fixed order | evaluation keys | To check | run log | Match record keys and order in every pass |
| 7 | 2 | Same workstation and parallelism | run settings | To check | run log | Record workstation and concurrency once; check all passes against them |
| 8 | 3 | Four windows, three repetitions each | schedule below | To check | timing log | Twelve completed measured passes; warm-up outside these rows |
| 9 | 4 | Equal selected body-token count within each budget, per record | Window verification by length.csv | To check | input verification | Compare A with B and C with D by key; do not require all bodies to reach the limit |
| 10 | 5 | Serial, non-overlapping timing segments | timing log | To check | sweep times | Preparation begins when body preparation starts; host follows preparation; accelerator follows host; final endpoint is prediction completion for the pass |
| 11 | 6 | Load and warm-up outside measured pass | setup log | To check | setup record | Exclude initial model load and warm-up from all three segments and total |

A12:F12: A = first 2,048; B = first 1,536 + last 512; C = first 2,560; D = first 1,536 + last 1,024. Record seconds without rounding. Leave any absent measurement blank and mark it missing; do not substitute zero. An incomplete pass has no total.

# Sheet: Pass reconciliation

| Row | A: Execution order | B: Window | C: Budget | D: Repeat | E: Preparation seconds | F: Host seconds | G: Accelerator seconds | H: Total seconds | I: Key/order and setting check | J: Missing / notes |
|---:|---:|---|---:|---:|---|---|---|---|---|---|
| 2 | 1 | A | 2048 | 1 |  |  |  | `=IF(COUNT(E2:G2)=3,SUM(E2:G2),"")` |  |  |
| 3 | 2 | B | 2048 | 1 |  |  |  | `=IF(COUNT(E3:G3)=3,SUM(E3:G3),"")` |  |  |
| 4 | 3 | C | 2560 | 1 |  |  |  | `=IF(COUNT(E4:G4)=3,SUM(E4:G4),"")` |  |  |
| 5 | 4 | D | 2560 | 1 |  |  |  | `=IF(COUNT(E5:G5)=3,SUM(E5:G5),"")` |  |  |
| 6 | 5 | B | 2048 | 2 |  |  |  | `=IF(COUNT(E6:G6)=3,SUM(E6:G6),"")` |  |  |
| 7 | 6 | A | 2048 | 2 |  |  |  | `=IF(COUNT(E7:G7)=3,SUM(E7:G7),"")` |  |  |
| 8 | 7 | D | 2560 | 2 |  |  |  | `=IF(COUNT(E8:G8)=3,SUM(E8:G8),"")` |  |  |
| 9 | 8 | C | 2560 | 2 |  |  |  | `=IF(COUNT(E9:G9)=3,SUM(E9:G9),"")` |  |  |
| 10 | 9 | C | 2560 | 3 |  |  |  | `=IF(COUNT(E10:G10)=3,SUM(E10:G10),"")` |  |  |
| 11 | 10 | D | 2560 | 3 |  |  |  | `=IF(COUNT(E11:G11)=3,SUM(E11:G11),"")` |  |  |
| 12 | 11 | A | 2048 | 3 |  |  |  | `=IF(COUNT(E12:G12)=3,SUM(E12:G12),"")` |  |  |
| 13 | 12 | B | 2048 | 3 |  |  |  | `=IF(COUNT(E13:G13)=3,SUM(E13:G13),"")` |  |  |
