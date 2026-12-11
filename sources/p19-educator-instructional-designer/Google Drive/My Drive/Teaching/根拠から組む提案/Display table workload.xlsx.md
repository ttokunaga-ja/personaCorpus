---
path: Google Drive/My Drive/Teaching/根拠から組む提案/Display table workload.xlsx
kind: elmwood-item-alignment.xlsx
author: Heather Callahan
derived_from:
---

# Display table workload

## Sheet — Workload

| Cell | Entry |
|---|---|
| A2 | Display table workload |
| C3 | ELM-BPE-2025-MAP-004 v1.0 |
| G3 | Heather Callahan |
| C4 | 03 Dec 2025 |
| G4 | Building Proposals from Evidence |

Enter C4 as a date value and the clock inputs as time values. B7:B11 are numbers. The calculated joining and departure times display as HH:MM. All durations and totals display as whole numbers. Empty entries in the tables below are blank cells.

| Row | A | B | C | D | E | F | G |
|---:|---|---|---|---|---|---|---|
| 6 | Input | Value | Unit | | | | Where to look |
| 7 | Ordinary coverage | 90 | staff-minutes/day | | | | Time estimates. One lead on duty throughout the morning. |
| 8 | Handoffs | 2 | handoffs/day | | | | Rota. A to B, then B to C. |
| 9 | Incoming time per handoff | 5 | minutes/handoff | | | | Time estimates. Try 8 here, then return to 5. |
| 10 | Daily limit | 105 | staff-minutes/day | | | | Coverage brief. Count everyone at the table. |
| 11 | Continuous limit | 40 | minutes | | | | Coverage brief. Apply to each person's uninterrupted stint. |
| 12 | Additional daily duty | `=IF(COUNT(B8:B9)=2,B8*B9,"")` | staff-minutes/day | | | | Add the incoming person's time at each handoff. The outgoing lead's time is in ordinary coverage. |

| Row | A | B | C | D | E | F | G |
|---:|---|---|---|---|---|---|---|
| 14 | Staff role | Lead starts | Lead ends | Joins table | Leaves table | Stint (min) | Coverage |
| 15 | A | 09:30 | 10:00 | `=IF(COUNT(B15)=1,B15,"")` | `=IF(COUNT(C15)=1,C15,"")` | `=IF(COUNT(D15:E15)=2,ROUND((E15-D15)*1440,0),"")` | Opens the table. |
| 16 | B | 10:00 | 10:30 | `=IF(COUNT(B16,$B$9)=2,B16-$B$9/1440,"")` | `=IF(COUNT(C16)=1,C16,"")` | `=IF(COUNT(D16:E16)=2,ROUND((E16-D16)*1440,0),"")` | Joins before taking over from A. |
| 17 | C | 10:30 | 11:00 | `=IF(COUNT(B17,$B$9)=2,B17-$B$9/1440,"")` | `=IF(COUNT(C17)=1,C17,"")` | `=IF(COUNT(D17:E17)=2,ROUND((E17-D17)*1440,0),"")` | Joins before taking over from B. |

| Row | A | B | C | D | E | F | G |
|---:|---|---|---|---|---|---|---|
| 19 | Arrangement | Staff-min/day | Daily check | Longest (min) | Stint check | | Rota basis |
| 20 | Concentrated | `=IF(COUNT(B7)=1,B7,"")` | `=IF(COUNT(B20,$B$10)=2,IF(B20<=$B$10,"Within","Over"),"")` | `=IF(COUNT(B15,C17)=2,ROUND((C17-B15)*1440,0),"")` | `=IF(COUNT(D20,$B$11)=2,IF(D20<=$B$11,"Within","Over"),"")` | | One person from opening to close. |
| 21 | Rotating | `=IF(COUNT(B7,B12)=2,SUM(B7,B12),"")` | `=IF(COUNT(B21,$B$10)=2,IF(B21<=$B$10,"Within","Over"),"")` | `=IF(COUNT(F15:F17)=3,MAX(F15:F17),"")` | `=IF(COUNT(D21,$B$11)=2,IF(D21<=$B$11,"Within","Over"),"")` | | Three separate stints including incoming time. |

| Cell | Worksheet note |
|---|---|
| A23 | Try 8 in B9. Read the two resulting join times and check which limit changes from Within to Over. Compare the result with your five-minute calculation, then return B9 to 5. |
| A24 | The checks cover the time limits. The operations lead still has to confirm the three placements before setup. |

Each worksheet note spans its own row from A to G.

### Calculation check

At the saved input of 5, B12 is 10. D16 and D17 show 09:55 and 10:25. F15:F17 gives 30, 35 and 35 minutes. The summary reads 90 / Within / 90 / Over for concentrated and 100 / Within / 35 / Within for rotating.

At 8, B12 is 16. D16 and D17 move three minutes earlier to 09:52 and 10:22. F15:F17 gives 30, 38 and 38 minutes. The rotating summary reads 106 / Over / 38 / Within. The concentrated summary is the same as at 5. Save at 5. Clearing B9 leaves B12, D16:D17, F16:F17 and B21:E21 blank until a value is entered.
