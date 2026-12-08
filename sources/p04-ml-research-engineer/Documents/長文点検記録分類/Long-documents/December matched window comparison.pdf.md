---
path: Documents/長文点検記録分類/Long-documents/December matched window comparison.pdf
kind: tex:mercer-research-brief.cls
author: Vanessa Nguyen
derived_from:
---

# December matched window comparison

Document ID: MDR-LDI-20251217-RM-01-R01  
Issued: December 17, 2025  
Author: Vanessa Nguyen  
To: Michael Serrano and research team

## Question and fixed comparison

The October result compared a 2,048-token head with a 2,560-token head-and-tail input, changing both length and position. Emily and I measured the missing conditions in December so that position can be compared at each budget. The fixed inspection evaluation contains 480 records, of which 180 have an action-required reference. A miss is a non-action-required prediction for one of those 180; it does not measure all eight-class errors. Reference labels and series keys were not model inputs. Model, tokenizer, control tokens and references match October.

| Condition | Body-token selection | Measured | Misses among 180 |
|---|---|---|---:|
| A | First 2,048 | October | 37 |
| B | First 1,536 + last 512 | December 4 | 19 |
| C | First 2,560 | December 5 | 26 |
| D | First 1,536 + last 1,024 | October | 11 |

Bodies within budget are passed once in original order. For each record the selected body-token count matches within a budget; the end segments do not overlap. Of 480 bodies, 136 fit 2,048 and another 92 fit 2,560. Thus all four inputs are identical for the first 136 and C and D are identical for all 228 bodies at or below 2,560.

## Paired outcomes

Each row partitions the same 180 action-required references. “Recovered” means a miss on the head window and no miss on the matched end window; “new miss” is the reverse. No miss does not guarantee the correct one of eight classes.

| Budget | Head misses | End-window misses | Recovered by ends | New misses by ends | Missed by both | Missed by neither | Net reduction |
|---|---:|---:|---:|---:|---:|---:|---:|
| 2,048 | 37 | 19 | 22 | 4 | 15 | 139 | 18 |
| 2,560 | 26 | 11 | 18 | 3 | 8 | 151 | 15 |

Across budgets, the head results are 37 to 26 and the end-window results 19 to 11. Those contrasts change length; the paired comparisons above hold selected length fixed for each record. The end-window reductions at both budgets contradict the hypothesis that length alone explains the entire October difference. They support a contribution from access to the tail, not a universal improvement from including it.

## Reading the changes

Fatima's endpoint table puts 18 of the 22 recoveries at 2,048 and 14 of the 18 at 2,560 in the final quarter of the original body. The four and three new misses, respectively, have their effective evidence endpoints in the >50–75% band. These are distributions within switched records, not the distribution for all 480. LD-214's signed removal is visible in the end windows; LD-367's middle repair instruction is not. In LD-409 the deadline condition is absent from both end windows, yet B predicts action required and D does not. A retained phrase does not guarantee a correct prediction, and visibility does not establish what the model used.

## Timing boundary

Brandon and Emily timed the same 480 records, order, equipment and parallelism, three runs per condition. Median seconds per sweep were 52.0 versus 52.3 at 2,048 and 60.0 versus 60.3 at 2,560: an observed 0.3-second difference within each matched-length pair on this equipment. Timing starts at body preparation and ends when predictions for the sweep are complete; preparation, host processing and accelerator execution are non-overlapping intervals. Model loading and warm-up are outside the measurement. This is not a queue, human-work or production-throughput estimate.

## References

December prediction switches.csv; Evidence positions in switched calls.tsv; Window interpretation - Fatima markup.docx; Compute timing by window.pdf; Inspection misses at equal budgets.png.
