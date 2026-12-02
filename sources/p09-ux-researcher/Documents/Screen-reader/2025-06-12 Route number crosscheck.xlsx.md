---
path: Documents/Screen-reader/2025-06-12 Route number crosscheck.xlsx
kind: carver-sort-crosscheck.xlsx
author: Brian Chen
derived_from:
---
# Route number crosscheck

## Sort crosscheck

| Cell | Entry |
|---|---|
| A2 | Route number crosscheck |
| B3 | CWR-SR-20250612-ORD-01 |
| F3 | v1.0 |
| B4 | 2025-06-12 |
| E4 | Brian Chen |

### Path observations (A6:F12)

| Path / sort | Selected before | Focus after sort | Selected after | First route heard | Evidence |
|---|---|---|---|---|---|
| W1 / Window ↑ | R-371 | Window heading | R-371 | R-371 | 10:06. Carver W1 records focus on the Window heading and R-371 still selected. Fuller W1 records R-371 on the first read. |
| W2 / Window ↑ | R-354 | Window heading | R-354 | R-354 | 10:11. Carver W2 starts in the Route cell of R-354 and records focus on the Window heading with R-354 still selected. Fuller W2 records R-354 first. |
| W3 / Window ↑ | R-354 | Window heading | R-354 | R-347 | 10:18. Carver W3 records Window heading focus. The 10:18:24 capture shows R-354 highlighted in row 4 and “Stops — R-354”. Fuller W3 records R-347 first, then R-354 on the next row read. |
| D1 / Route ↓ | R-371 | Route heading | R-371 | R-371 | 10:23. Carver D1 records focus on the Route heading and R-371 still selected. Fuller D1 records R-371 on the first read. |
| D2 / Route ↓ | R-354 | Route heading | R-354 | R-354 | 10:27. Carver D2 starts in the Route cell of R-354 and records focus on the Route heading with R-354 still selected. Fuller D2 records R-354 first. |
| D3 / Route ↓ | R-354 | Route heading | R-369 | R-369 | 10:32. Carver D3 records keyboard focus on the Route heading. Jennifer’s June 9 debrief records the R-369 row highlight and “Stops — R-369”. Fuller D3 records R-369 first, then the original R-354 on the next row read. |

### Counts (A13:F16)

| Row | A | B–F |
|---|---|---|
| 13 | `=COUNTA(A7:A12)` | Paths checked |
| 14 | `=SUMPRODUCT(--(B18:B23<>D18:D23),--(B18:B23<>""),--(D18:D23<>""))` | Paths with a change in row order |
| 15 | `=SUMPRODUCT(--(B7:B12<>E7:E12),--(B7:B12<>""),--(E7:E12<>""))` | First route heard differed from the original selection |
| 16 | `=SUMPRODUCT(--(B7:B12<>D7:D12),--(B7:B12<>""),--(D7:D12<>""))` | Selected route changed |

### Display order by path (A17:F23)

| Row | A | B–C | D–F |
|---|---|---|---|
| 17 | Path | Reset order (top to bottom) | Order just after sort (top to bottom) |
| 18 | W1 | R-371, R-354, R-369, R-347 | R-371, R-369, R-347, R-354 |
| 19 | W2 | R-371, R-354, R-369, R-347 | R-371, R-369, R-347, R-354 |
| 20 | W3 | R-371, R-354, R-369, R-347 | R-371, R-369, R-347, R-354 |
| 21 | D1 | R-371, R-354, R-369, R-347 | R-371, R-369, R-354, R-347 |
| 22 | D2 | R-371, R-354, R-369, R-347 | R-371, R-369, R-354, R-347 |
| 23 | D3 | R-371, R-354, R-369, R-347 | R-371, R-369, R-354, R-347 |

### Source notes (A24:F26)

| Cells | Entry |
|---|---|
| A24:F24 | Carver — Jennifer Salazar, CWR-SR-20250609-OBS-01 v1.0 (June 12, 2025), “Route observations”. June 9 CDT: W1 10:06, W2 10:11, W3 10:18, D1 10:23, D2 10:27, D3 10:32. Use the matched pass for keyboard focus and selection. The reset and resulting sequences are in the session record and the lead-in to the pass table. |
| A25:F25 | Fuller — Amanda Shah, Dispatch Sort Observations, FAL-20250610-OBS-01 (issued June 10, 2025), “First route heard”. June 9 CDT: W1 10:06, W2 10:11, W3 10:18, D1 10:23, D2 10:27, D3 10:32. Use the matched pass for the first spoken route and “Finding the starting route”. |
| A26:F26 | Jennifer and I matched the June 9 runs by path and time. W sorts by Window start time ascending and D by Route number descending. The first read counts the first new route number after activation, excluding heading speech and speech left over from practice. W3 and D3 both took one more row read to reach R-354. The cause of the selection change in D3 is open. |
