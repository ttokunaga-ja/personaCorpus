---
path: Documents/Capacity/January overflow usage check.xlsx
kind: brt-overflow-usage-check.xlsx
author: Daniel Jennings
derived_from:
---
# Usage check

Overflow usage check

B3: BRT-CP-20260115-001  
E3: Daniel Jennings  
B4: 15 January 2026  
E4: For Richard Fenner · Fare Payments usage on 5 January 2026, booking PCS-DF-20251205-001

| Row | A: Statement version | B: Start (UTC) | C: End (UTC) | D: Minutes | E: GBP/min | F: Charge (GBP) | G: Statement / evidence |
|---:|---|---|---|---:|---:|---:|---|
| 7 | v1.0 | 2026-01-05 23:10 | 2026-01-05 23:48 | =ROUND((C7-B7)*1440,0) | 2.40 | =ROUND(D7*E7,2) | PCS-US-20260108-001 v1.0, 8 Jan. The printed start is acceptance. The printed line checks to 38 min and GBP 91.20. Superseded. |
| 8 | v2.0 | 2026-01-05 23:18 | 2026-01-05 23:48 | =ROUND((C8-B8)*1440,0) | 2.40 | =ROUND(D8*E8,2) | PCS-US-20260108-001 v2.0, 15 Jan. The printed start is active confirmation. The replacement line checks to 30 min and GBP 72.00. |
| 9 | v2.0 less v1.0 | | | =D8-D7 | | =F8-F7 | Removing the wait changes the line by −8 min and −GBP 19.20. |

A10:G10 note: Palmer's Overflow charging terms (22 December 2025 revision, Activation) specify GBP 2.40 per whole elapsed minute from active confirmation to release. That excludes the eight minutes from acceptance at 23:10 to active confirmation at 23:18. Reserved cover and payment are outside this usage check.

Cell entries: B7:C8 are Excel UTC datetime values transcribed from the two statements. Their endpoints are on whole minutes. D7:D8 convert the Excel day difference to minutes and round away floating-point noise. Row 9 is a signed change in minutes and GBP. Its endpoint and rate cells are empty.
