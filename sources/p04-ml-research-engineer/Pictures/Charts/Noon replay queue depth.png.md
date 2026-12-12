---
path: Pictures/Charts/Noon replay queue depth.png
kind: chart
author: Vanessa Nguyen
derived_from:
---
# Noon replay: records waiting for inference

Line chart. Horizontal axis: Virtual time (PDT), 12:00–12:45 at one-minute boundaries. Vertical axis: Original records waiting. Legend: First only; Second read. Shade 12:00–12:15 and label “360 arrivals”. Both runs use the same 2,400 records. Values are immediately before events at each boundary; exclude the record in execution.

| Boundary | First only | Second read |
|---|---:|---:|
| 12:00:00 | 0 | 0 |
| 12:01:00 | 4 | 9 |
| 12:02:00 | 8 | 18 |
| 12:03:00 | 12 | 28 |
| 12:04:00 | 16 | 38 |
| 12:05:00 | 20 | 47 |
| 12:06:00 | 24 | 57 |
| 12:07:00 | 28 | 67 |
| 12:08:00 | 32 | 76 |
| 12:09:00 | 36 | 86 |
| 12:10:00 | 40 | 96 |
| 12:11:00 | 44 | 106 |
| 12:12:00 | 48 | 115 |
| 12:13:00 | 52 | 125 |
| 12:14:00 | 56 | 135 |
| 12:15:00 | 60 | 144 |
| 12:16:00 | 50 | 139 |
| 12:17:00 | 39 | 134 |
| 12:18:00 | 28 | 129 |
| 12:19:00 | 17 | 123 |
| 12:20:00 | 6 | 118 |
| 12:21:00 | 0 | 113 |
| 12:22:00 | 0 | 107 |
| 12:23:00 | 0 | 102 |
| 12:24:00 | 0 | 98 |
| 12:25:00 | 0 | 93 |
| 12:26:00 | 0 | 88 |
| 12:27:00 | 0 | 83 |
| 12:28:00 | 0 | 78 |
| 12:29:00 | 0 | 73 |
| 12:30:00 | 0 | 69 |
| 12:31:00 | 0 | 65 |
| 12:32:00 | 0 | 60 |
| 12:33:00 | 0 | 55 |
| 12:34:00 | 0 | 50 |
| 12:35:00 | 0 | 45 |
| 12:36:00 | 0 | 40 |
| 12:37:00 | 0 | 36 |
| 12:38:00 | 0 | 30 |
| 12:39:00 | 0 | 25 |
| 12:40:00 | 0 | 20 |
| 12:41:00 | 0 | 16 |
| 12:42:00 | 0 | 11 |
| 12:43:00 | 0 | 6 |
| 12:44:00 | 0 | 1 |
| 12:45:00 | 0 | 0 |

Mark 12:15: 60 / 144 and 12:30: 0 / 69. These are waiting counts, not all unfinished records.
