---
path: Documents/Conferences/Forum run timings.xlsx
kind: bennett-laboratory-records.xlsx
author: Lauren Brooks
derived_from:
---

# Forum run timings

## Sheet: Run readings

- A2: Forum run timings
- B4: BCE-CE-2026-TBL-012-R00
- E4: Lauren Brooks
- B5: Mar 19, 2026 (date value)
- D5: Session
- E5: CMRF-26-041 — review-room timed passes

| Row | A Timed block | B Mar 10, 2026 | C Mar 19, 2026 | D Time saved |
|---|---|---|---|---|
| 8 | Opening | 0:55 | 0:45 | =B8-C8 |
| 9 | July overview | 3:45 | 3:00 | =B9-C9 |
| 10 | Date bridge | 2:00 | 1:25 | =B10-C10 |
| 11 | January comparison | 5:30 | 4:35 | =B11-C11 |
| 12 | Close | 2:50 | 1:55 | =B12-C12 |
| 13 | Speaking total | =SUM(B8:B12) | =SUM(C8:C12) | =B13-C13 |
| 14 | Speaking allowance | 12:00 | =B14 | |
| 15 | Time left on second run | | =C14-C13 | |

A16:G16: For Melissa and Anthony. Each split is the elapsed time within that block. I stopped the clock at the close on both dates. Anthony’s questions followed the timed pass.

## Numeric entries and displayed results

Store B8:C12 and B14 as numeric elapsed durations in spreadsheet day units. The inputs in the table give the exact minute and second displays. For example, store the numeric value of `=TIME(0,0,55)` in B8. Enter formulas in the calculated cells. Apply `[m]:ss` to every used duration cell and leave unused cells empty. The following are the expected displays for the calculated cells. The workbook ends with the note at row 16.

| Cell | Display |
|---|---|
| D8 | 0:10 |
| D9 | 0:45 |
| D10 | 0:35 |
| D11 | 0:55 |
| D12 | 0:55 |
| B13 | 15:00 |
| C13 | 11:40 |
| D13 | 3:20 |
| C14 | 12:00 |
| C15 | 0:20 |
