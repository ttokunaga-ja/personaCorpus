---
path: Documents/Capacity/December reserve reconciliation.xlsx
kind: brt-reserve-period-reconciliation.xlsx
author: Daniel Jennings
derived_from:
---
# Reserve periods

B3: BRT-PR-20251219-001
E3: Daniel Jennings
B4: 19 December 2025
E4: Fare Payments year-end renewal — payment and reserved cover by month

| Row | A: Payment month | B: Usage month | C: Days | D: Expected payment (GBP) | E: Reserved cover (GBP) | F: Evidence / period |
|---:|---|---|---:|---:|---:|---|
| 7 | 2025-12-01 | 2025-12-01 | 10 | 1050 | 700 | PCS-DF-20251205-001; 22–31 December 2025 inclusive |
| 8 | 2025-12-01 | 2026-01-01 | 5 | | 350 | PCS-DF-20251205-001; 1–5 January 2026 inclusive |
| 9 | Total | | | =SUM(D7:D8) | =SUM(E7:E8) | One reservation; each total GBP 1,050 |

A10:F10 note: The payment is expected once in December; the empty second payment cell avoids counting it twice. Usage month follows the UTC start date of each reserved day. November evidence covers 1–30 November: 15 booked dates, of which three dates were touched by two activations and 12 were idle. This checks the booked-versus-active date basis; the forward dates and prices come from the quote, not November use. Cover runs continuously to 6 January 00:00 UTC exclusive. Activation charges are outside the quote.
