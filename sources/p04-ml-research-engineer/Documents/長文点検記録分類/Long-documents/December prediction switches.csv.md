---
path: Documents/長文点検記録分類/Long-documents/December prediction switches.csv
kind: text
author: Fatima Rahman
derived_from:
---

```csv
budget_body_tokens,head_window,head_tail_window,miss_pattern,head_miss,head_tail_miss,records,reference_action_required_denominator,reference_action_required,eight_class_prediction_correctness
2048,first 2048,first 1536 plus last 512,head only,Yes,No,22,180,Yes,Not assessed by miss flag
2048,first 2048,first 1536 plus last 512,head-tail only,No,Yes,4,180,Yes,Not assessed by miss flag
2048,first 2048,first 1536 plus last 512,both,Yes,Yes,15,180,Yes,Not assessed by miss flag
2048,first 2048,first 1536 plus last 512,neither,No,No,139,180,Yes,Not assessed by miss flag
2560,first 2560,first 1536 plus last 1024,head only,Yes,No,18,180,Yes,Not assessed by miss flag
2560,first 2560,first 1536 plus last 1024,head-tail only,No,Yes,3,180,Yes,Not assessed by miss flag
2560,first 2560,first 1536 plus last 1024,both,Yes,Yes,8,180,Yes,Not assessed by miss flag
2560,first 2560,first 1536 plus last 1024,neither,No,No,151,180,Yes,Not assessed by miss flag
```

Fatima → Vanessa. A miss means a non-action-required prediction against an action-required reference. “Neither” does not establish eight-class correctness: an action-required prediction may still be the wrong action class. Each four-row group partitions the same 180 references, drawn from 480 evaluation records. Head totals are 37 and 26; head-tail totals are 19 and 11.
