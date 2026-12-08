---
path: Documents/Lab-meetings/2025/Dec 18 - Matched window findings.pptx
kind: mercer-lab-meeting.pptx
author: Vanessa Nguyen
derived_from:
---

## Slide 1

Layout: Cover

Title: Matched window findings

Document ID MDR-LDI-20251218-LM-01-R01 | Issued December 18, 2025 | Author Vanessa Nguyen

Speaker notes: Afternoon research meeting with Michael, Emily, Fatima and Brandon. Today we are deciding how to explain the research result; the use decision remains separate.

## Slide 2

Layout: Heading and Body

Title: Fixed records, four selections

- Same 480 inspection records and references; 180 references require action.
- A miss is a non-action prediction for an action-required reference. It is not every eight-class error.
- A: first 2,048; B: first 1,536 + last 512.
- C: first 2,560; D: first 1,536 + last 1,024.
- A and D measured in October; B and C measured in December. Within a budget, selected body-token counts match record by record.
- Bodies within budget enter once in full: all four inputs match for 136 records; C and D match for 228.

Speaker notes: October compared A with D, changing position and length at once. The December runs complete the two equal-budget comparisons. Labels and series keys were not inputs; model, tokenizer and control tokens match October.

## Slide 3

Layout: Figure

Title: Misses at equal body-token budgets

Figure: Pictures/Charts/Inspection misses at equal budgets.png. Horizontal axis: first only and first + last; vertical axis: misses among 180 action-required references. Join 37 to 19 at 2,048 and 26 to 11 at 2,560. Identify October and December points separately; the full evaluation has 480 records.

Caption: 2,048: first 2,048 → first 1,536 + last 512. 2,560: first 2,560 → first 1,536 + last 1,024. Lines connect only matched budgets.

Speaker notes: The 19 and 26 points are the December additions. At each fixed selected length the end window has fewer misses; the lines do not link different budgets.

## Slide 4

Layout: Table

Title: What changes within each pair?

| Budget | Head misses | Ends misses | Recovered by ends | New misses by ends | Both miss | Neither misses |
|---|---:|---:|---:|---:|---:|---:|
| 2,048 | 37 | 19 | 22 | 4 | 15 | 139 |
| 2,560 | 26 | 11 | 18 | 3 | 8 | 151 |

Table note: Each row partitions the same 180 action-required references. A non-miss does not establish the correct action class.

Speaker notes: Net reductions are 18 and 15, but both directions matter. Fatima found effective evidence ending in the final quarter for 18 of 22 and 14 of 18 recoveries; the new misses end in the 50–75% band.

## Slide 5

Layout: Two Columns

Title: LD-409: what can visibility tell us?

Left: Full body: 3,000 tokens. The effective condition at 1,750–1,770 calls for repeat inspection within seven days if the observed condition persists. A and C retain the condition; B and D omit it.

Right: A: action; B: action; C: action; D: non-action. Why does B still predict action when the condition is absent? What can we say about D without claiming to know what the model used?

Speaker notes: A and C retain the condition. B and D omit it, yet their predictions differ. An action prediction is not proof of correct eight-class classification. Phrase presence is not proof of model use or of a correct prediction.

## Slide 6

Layout: Two Columns

Title: Same-length timing and interpretation

Left: Median seconds per 480-record sweep, three runs per condition: 2,048 head 52.0, ends 52.3; 2,560 head 60.0, ends 60.3. Each matched pair differs by 0.3 seconds on this equipment.

Right: Tail access contributes to recovery; the matched pairs reject length alone as the whole explanation. Reverse switches limit the claim. Keep adoption for a use on hold.

Speaker notes: Timing runs from body preparation to completed predictions, with preparation, host and accelerator intervals separated; model loading and warm-up are excluded. Same equipment, ordering and parallelism. This is not a queue or production throughput estimate. Ask Michael whether this is the appropriate internal research explanation; we are not deciding deployment today.
