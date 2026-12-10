---
path: Documents/Screen-reader/2025-12-10 Paired stop comparison.xlsx
kind: carver-stop-pairs.xlsx
author: Jennifer Salazar
derived_from:
---

# Paired stop comparison

Document CWR-SR-20251210-ORD-01 · v1.0  
Date 2025-12-10 · Prepared by Jennifer Salazar  
For Brian Chen and Jeremy Sutton

## Sheet — Paired stops

Headers on row 6. Details on rows 7–10 in the order shown. Store C7:D10 as text to retain the leading zeros.

| Route | Repeated stop | Outbound stop | Return stop | Return note | First attribution |
|---|---|---|---|---|---|
| R-684 | Harbor Gate | 02 | 07 | Call the gatehouse before entry | Both legs |
| R-697 | Canal Depot | 03 | 08 | On the return leg, notify the dock lead before unloading. | Return leg only |
| R-712 | Mason Yard | 02 | 06 | Hand in the signed manifest after the last delivery. | Return leg only |
| R-726 | Quarry Annex | 04 | 09 | Use bay 2 | Both legs |

| Row | A · Formula | B–F · Label |
|---|---|---|
| 11 | =COUNTA(A7:A10) | Routes checked |
| 12 | =COUNTIF(F7:F10,"Both legs") | Routes heard as applying to both legs on first listen |

Expected formula results: 4 routes checked and 2 heard as applying to both legs.

Row 13, A–F: “First attribution is from the December 5 excerpts with numbers omitted (Stop attribution checks). The stop numbers are from the full Stops pass, recorded with the outbound pairs in Listening notes draft and confirmed in Fuller’s Round Trip Stop Observations (FAL-20251208-OBS-01).”

Row 14, A–F: “The outbound Note was blank on all four routes during the full pass. The December 5 R-726 Stops reference shows the blank beside 04 and the original Note beside 09.”

Row 15, A–F: “Prepared for Brian Chen and Jeremy Sutton.”
