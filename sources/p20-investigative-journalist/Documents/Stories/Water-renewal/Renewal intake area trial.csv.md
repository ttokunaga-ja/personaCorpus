---
path: Documents/Stories/Water-renewal/Renewal intake area trial.csv
kind: text
author: Leslie Crawford
derived_from:
---

```csv
Service Area,Renewal ledger rows,Intake rows,Renewal rows / intake rows,Verified individual matches,Assessment,Note
North Bench,5,14,0.3571,,Area totals only,Share of reports leading to renewal unverified
Canal Ward,4,10,0.4000,,Area totals only,Share of reports leading to renewal unverified
South Flats,3,7,0.4286,,Area totals only,Share of reports leading to renewal unverified
```

## Calculation notes outside the CSV

Count rows by Service Area separately in 2024 Main Renewal Ledger.csv and 2024 Leak Intake by Area.csv. Column D, rows 2–4, uses `=ROUND(B2/C2,4)`, `=ROUND(B3/C3,4)` and `=ROUND(B4/C4,4)`. Store the results as decimal values in the CSV. Leave E2:E4 empty pending a record-level check. The caveat travels with each row in column G.

Checks outside the table: `=SUM(B2:B4)` gives 12 ledger entries and `=SUM(C2:C4)` gives 31 intake entries.
