---
path: Documents/長文点検記録分類/Long-documents/Misses by body length.csv
kind: text
author: Emily Chen
derived_from:
---

```csv
body_length_band,evaluation_records,reference_action_required,first_2048_misses,first_1536_last_512_misses,first_2560_misses,first_1536_last_1024_misses,miss_denominator
<=2048,136,50,2,2,2,2,50
2049-2560,92,34,7,3,1,1,34
>=2561,252,96,28,14,23,8,96
```

Emily → Fatima. The denominator for each miss count is the action-required reference count in that band, not all records in the band. The 136 shortest bodies fit all four windows and therefore have identical inputs. The middle band fits both 2,560 windows; it does not fit the 2,048 budget. Totals across bands are 37, 19, 26 and 11 out of 180 action-required references, from 480 evaluation records. These are descriptive counts; identical input does not by itself explain the errors.
