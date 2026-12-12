---
path: Documents/長文点検記録分類/Cost-discussions/Latency by arrival cohort.csv
kind: text
author: Vanessa Nguyen
derived_from:
---
# Latency by arrival cohort

| alternative | arrival_window_start | original_records | second_reads | median_seconds | p95_seconds | max_seconds |
|---|---|---:|---:|---:|---:|---:|
| First only | 11:00:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 11:15:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 11:30:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 11:45:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 12:00:00 | 360 | 0 | 93 | 174 | 183 |
| First only | 12:15:00 | 136 | 0 | 3 | 162 | 183 |
| First only | 12:30:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 12:45:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 13:00:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 13:15:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 13:30:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 13:45:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 14:00:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 14:15:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 14:30:00 | 136 | 0 | 3 | 3 | 3 |
| First only | 14:45:00 | 136 | 0 | 3 | 3 | 3 |
| Second read | 11:00:00 | 136 | 34 | 3 | 8 | 8 |
| Second read | 11:15:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 11:30:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 11:45:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 12:00:00 | 360 | 90 | 281.5 | 817 | 850 |
| Second read | 12:15:00 | 136 | 34 | 413.5 | 770 | 842 |
| Second read | 12:30:00 | 136 | 34 | 133.5 | 337 | 415 |
| Second read | 12:45:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 13:00:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 13:15:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 13:30:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 13:45:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 14:00:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 14:15:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 14:30:00 | 136 | 34 | 3.5 | 8 | 8 |
| Second read | 14:45:00 | 136 | 34 | 3.5 | 8 | 8 |

CSV contains the seven columns and 32 data rows above. Time is virtual PDT. Every record remains in its arrival cohort even if its final output falls in a later window. Elapsed time runs from acceptance to final output. Median is the mean of the two central values; p95 is nearest rank, the ceiling of 0.95 times the cohort size. No title or total row is part of the CSV.
