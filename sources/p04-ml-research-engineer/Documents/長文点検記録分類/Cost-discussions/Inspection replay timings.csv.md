---
path: Documents/長文点検記録分類/Cost-discussions/Inspection replay timings.csv
kind: text
author: Brandon Romero
derived_from:
---
# Inspection replay timings

The CSV has exactly these columns: `alternative,record_key,body_tokens,accepted,first_start,first_output,second_start,final_output`. Times are virtual PDT, `HH:MM:SS`, at second precision. Empty second_start means no second pass. There are 4,800 data rows: first all 2,400 First only rows in key/arrival order, then all 2,400 Second read rows in the same order.

To reconstruct every row, start at virtual 11:00:00. For window w = 0…15, use start 11:00 + 15w minutes and N = 360 for w=4, otherwise 136. For j = 0…N−1, assign the next key LD-0001…LD-2400, accepted = window start + floor(900j/N) seconds, and body_tokens = 1800, 2600, 3200, 3600 in a cycle restarted at j=0 in each window. For each alternative independently, enqueue all first passes at their accepted times. A single initially idle worker takes the entry with earliest registration; ties put first passes before second passes, then smaller record key first. Start at the later of worker availability and entry registration. A first pass occupies 3 seconds. In Second read only, a record whose body_tokens exceeds 3200 registers a second pass at first_output and joins the same queue; it occupies 5 seconds. No work is interrupted. For that record final_output is the second pass end; for all others it is first_output and second_start is blank. Continue until every final output is recorded.

Representative data rows, exactly as in the CSV:

| alternative | record_key | body_tokens | accepted | first_start | first_output | second_start | final_output |
|---|---|---:|---|---|---|---|---|
| Second read | LD-0545 | 1800 | 12:00:00 | 12:00:01 | 12:00:04 | | 12:00:04 |
| Second read | LD-0546 | 2600 | 12:00:02 | 12:00:04 | 12:00:07 | | 12:00:07 |
| Second read | LD-0547 | 3200 | 12:00:05 | 12:00:07 | 12:00:10 | | 12:00:10 |
| Second read | LD-0548 | 3600 | 12:00:07 | 12:00:10 | 12:00:13 | 12:00:19 | 12:00:24 |
| Second read | LD-0549 | 1800 | 12:00:10 | 12:00:13 | 12:00:16 | | 12:00:16 |
| Second read | LD-0550 | 2600 | 12:00:12 | 12:00:16 | 12:00:19 | | 12:00:19 |
| Second read | LD-0551 | 3200 | 12:00:15 | 12:00:24 | 12:00:27 | | 12:00:27 |
| Second read | LD-0552 | 3600 | 12:00:17 | 12:00:27 | 12:00:30 | 12:00:45 | 12:00:50 |
| Second read | LD-0553 | 1800 | 12:00:20 | 12:00:30 | 12:00:33 | | 12:00:33 |
| Second read | LD-0720 | 3600 | 12:07:17 | 12:11:06 | 12:11:09 | 12:17:00 | 12:17:05 |

Reconciliation: 2,400 unique keys per alternative, 600 second starts in Second read and none in First only; all 4,800 records have a final mark. The last marks are 14:59:56 and 15:00:01 respectively. First-only LD-0720 is accepted 12:07:17, starts 12:08:45 and finishes 12:08:48.
