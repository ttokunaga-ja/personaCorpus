---
path: Downloads/recon_shadow_capacity_0819.csv
kind: text
author: Daniel Jennings
derived_from:
---
CSV の全内容。各観測範囲は UTC の開始を含み終了を含まない直前15分。headroom_pct は (ceiling − p95) / ceiling × 100。

```csv
checkpoint_utc,interval_start_utc,interval_end_utc,p95_eligible_attempts_per_min,normal_pool_ceiling_per_min,headroom_pct,floor_pct
2026-08-19T09:00:00Z,2026-08-19T08:45:00Z,2026-08-19T09:00:00Z,1960,2800,30,25
2026-08-19T09:15:00Z,2026-08-19T09:00:00Z,2026-08-19T09:15:00Z,2016,2800,28,25
2026-08-19T09:30:00Z,2026-08-19T09:15:00Z,2026-08-19T09:30:00Z,2044,2800,27,25
```

Louise との照合用。2,800/min は比較可能な通常プールと負荷構成での上限。
