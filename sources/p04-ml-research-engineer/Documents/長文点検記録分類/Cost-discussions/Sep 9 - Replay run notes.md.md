---
path: Documents/長文点検記録分類/Cost-discussions/Sep 9 - Replay run notes.md
kind: text
author: Brandon Romero
derived_from:
---
# Wednesday replay — run notes

September 9, 2026, 3:37 p.m. PDT  
For Vanessa

We ran the desk replay at 1:00 p.m. today against the September conditions MDR-LDI-20260908-RP-01-R01. The 11:00–15:00 times in the results are virtual PDT, not the wall-clock time of this session. Each alternative started with its own empty queue and received the same ordered 2,400 keys and body lengths.

| Check | First only | Second read |
|---|---:|---:|
| Arrivals matched to keys | 2,400 | 2,400 |
| Second passes started | 0 | 600 |
| Final marks | 2,400 | 2,400 |
| Last final mark, virtual PDT | 14:59:56 | 15:00:01 |

The second-read run did not end at 15:00. LD-2400's final mark is one second later; retain the extra output interval. The detailed table keeps initial and final marks separately. Please use the final mark for an end-to-end measure when the first output is replaced; I have not included the human confirmation step.
