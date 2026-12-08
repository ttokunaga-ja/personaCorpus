---
path: Documents/長文点検記録分類/Long-documents/Window verification by length.csv
kind: text
author: Emily Chen
derived_from:
---

```csv
body_length_band,budget_body_tokens,compared_windows,records,selected_count_mismatches,full_body_sequence_mismatches,head_tail_overlap_records
<=2048,2048,first 2048 vs first 1536 plus last 512,136,0,0,0
2049-2560,2048,first 2048 vs first 1536 plus last 512,92,0,,0
>=2561,2048,first 2048 vs first 1536 plus last 512,252,0,,0
<=2048,2560,first 2560 vs first 1536 plus last 1024,136,0,0,0
2049-2560,2560,first 2560 vs first 1536 plus last 1024,92,0,0,0
>=2561,2560,first 2560 vs first 1536 plus last 1024,252,0,,0
```

Emily → Vanessa and Joshua. Each budget covers the same 480 fixed evaluation records, joined by record key. Blank sequence-mismatch cells mean the full body does not fit that budget; they are not zero observations. Selected counts compare the two windows for each record. Overlap counts concern the first-and-last window. For the 136 shortest bodies all four inputs are identical; for the middle 92 the two 2,560-budget inputs are identical.
