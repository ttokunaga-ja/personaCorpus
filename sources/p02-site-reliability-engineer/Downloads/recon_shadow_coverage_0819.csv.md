---
path: Downloads/recon_shadow_coverage_0819.csv
kind: text
author: Matthew Pickering
derived_from:
---
CSV の全内容。時刻は 2026-08-19 UTC、各区間は開始を含み終了を含まない。coverage_pct は compared / eligible × 100、小数第2位に丸める。

```csv
start_utc,end_utc,eligible,compared,unselected,coverage_pct
2026-08-19T09:00:00Z,2026-08-19T09:10:00Z,640,58,582,9.06
2026-08-19T09:10:00Z,2026-08-19T09:20:00Z,810,73,737,9.01
2026-08-19T09:20:00Z,2026-08-19T09:30:00Z,950,85,865,8.95
TOTAL,,2400,216,2184,9.00
```

合計行は全区間の eligible と compared の合計から計算。11:00 UTC の照合に使う分母の集計。
