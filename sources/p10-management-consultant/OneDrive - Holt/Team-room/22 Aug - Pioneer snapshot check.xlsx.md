---
path: OneDrive - Holt/Team-room/22 Aug - Pioneer snapshot check.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---

# Pioneer snapshot check

Connor Atkinson · For Neha Patel · 22 Aug 2025

## Sheet: Copy details

| Request reference | Site | Item | Required date | Copy available | Event shown (EDT) | Quantity (cases) | When the copy was kept | Copy holder |
|---|---|---|---|---|---|---:|---|---|
| DSR-214 | Site 1 | Shipping labels | 2025-08-20 | Shared row copy | 2025-08-19 15:17 | 156 | After the quantity edit. This is the earliest site copy in hand. | Site 1 intake |
| DSR-219 | Site 2 | Carton dividers | 2025-08-22 | Retained first notice | 2025-08-21 14:03 | 84 | Before the edit. The first notice had been kept separately. | Site 2 intake |
| DSR-219 | Site 2 | Carton dividers | 2025-08-22 | Retained change copy | 2025-08-21 14:41 | 72 | After the edit. The earlier copy was still available. | Site 2 intake |

The event time comes from the record on the copy. The order of saving is known for these copies. Exact save times are unconfirmed.

## Sheet: Snapshot review

| Request reference | First receipt (EDT) | First quantity (cases) | Change recorded (EDT) | Revised quantity (cases) | Change (cases) | Timing of retained copy | Next contact | Check to make |
|---|---|---:|---|---:|---:|---|---|---|
| DSR-214 | 2025-08-19 14:12 | | 2025-08-19 15:17 | 156 | `=IF(COUNT(C5,E5)=2,E5-C5,"")` | Site 1 copy starts with the changed quantity. The 14:12 receipt time is known separately. | Meera, Buying | Look for the 19 Aug receipt carrying both the reference and the first quantity. |
| DSR-219 | 2025-08-21 14:03 | 84 | 2025-08-21 14:41 | 72 | `=IF(COUNT(C6,E6)=2,E6-C6,"")` | Site 2 kept a separate first notice before the change and a copy after it. | Site 2 intake | Check how they kept the first copy separate so we can reproduce that at the other desk. |

Neha — Site 1's copy gives us the new value but cannot pair a first quantity with the 14:12 receipt. Site 2's two records pair both values with their times. The reduction for Site 2 was recorded before its 15:00 cut-off. The useful distinction is when the first copy was kept relative to the edit.

## Workbook placement

On each sheet, use row 1 for the sheet title and row 2 for the author, recipient and date. Start each table at A4 and apply the filter to A4:I7 on Copy details and A4:I6 on Snapshot review. Include the notes below each table in the print range.
