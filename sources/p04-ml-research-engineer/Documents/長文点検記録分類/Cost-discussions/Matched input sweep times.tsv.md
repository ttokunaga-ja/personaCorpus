---
path: Documents/長文点検記録分類/Cost-discussions/Matched input sweep times.tsv
kind: text
author: Brandon Romero
derived_from:
---

```tsv
execution_order	budget_body_tokens	window	repeat	records	input_preparation_s	host_s	accelerator_s	total_s
1	2048	first_2048	1	480	4.0	6.2	41.6	51.8
2	2048	first_1536_last_512	1	480	4.2	6.2	41.8	52.2
3	2560	first_2560	1	480	4.3	6.5	49.0	59.8
4	2560	first_1536_last_1024	1	480	4.5	6.5	49.1	60.1
5	2048	first_1536_last_512	2	480	4.2	6.2	41.9	52.3
6	2048	first_2048	2	480	4.0	6.2	41.8	52.0
7	2560	first_1536_last_1024	2	480	4.5	6.5	49.3	60.3
8	2560	first_2560	2	480	4.3	6.5	49.2	60.0
9	2560	first_2560	3	480	4.4	6.5	49.3	60.2
10	2560	first_1536_last_1024	3	480	4.5	6.5	49.5	60.5
11	2048	first_2048	3	480	4.1	6.2	41.9	52.2
12	2048	first_1536_last_512	3	480	4.2	6.3	42.0	52.5
```

Each row is one pass of the same 480 records. Segments run serially from body preparation to prediction completion; initial model loading and warm-up are outside the pass. Values are recorded seconds; for comparison, median totals displayed to one decimal are 52.0, 52.3, 60.0 and 60.3 seconds respectively. These are measurements on this workstation, not queue or live-service times.
