---
path: Documents/長文点検記録分類/Long-documents/Page break extraction comparison.docx
kind: mercer-research-note.docx
author: Vanessa Nguyen
derived_from:
---

# Page break extraction comparison

Document ID: MDR-LDI-20260316-RM-01-R01  
Issued: March 16, 2026  
Author: Vanessa Nguyen  
To: Emily Chen and Michael Serrano

## Purpose and material

Joshua and Emily compared page boundaries with the paper for 300 forms from a separate laboratory series. The collection comprises 120 single-column forms, 100 with continuation panels and 80 with exhibits. It has no series-key overlap with the fixed training, development and evaluation partitions. There is one candidate at a page boundary on each of 48 forms. The other 252 have no candidate. This is a comparison of extracted text against the original forms, not a classifier result.

## Conditions

The no-removal condition retains all candidates. The text-match condition removes every later matching candidate line. The field-position condition removes the later occurrence only when the same label is in the same confirmed fixed field on adjacent pages, within 2 mm of its field baseline, and outside the body and any table or exhibit frame. Candidates in a table or exhibit frame remain for paper review.

| Condition | Forms with body loss | Repeated standard headings removed | Standard headings remaining |
|---|---:|---:|---:|
| No removal | 0 | 0 | 39 |
| Text match | 9 | 39 | 0 |
| Field position | 0 | 31 | 8 |

The last column includes the eight headings in table or exhibit frames that still need manual review. Emily, please check whether this is the most useful way to present the remaining work.

## Layout results

| Layout | Forms | Candidates | Confirmed repeated headings | Body restatements | Text-match body loss | Position: removed | Position: body loss | Position: remaining headings |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Single column | 120 | 20 | 16 | 4 | 4 | 14 | 0 | 2 |
| Continuation panel | 100 | 16 | 13 | 3 | 3 | 11 | 0 | 2 |
| With exhibits | 80 | 12 | 10 | 2 | 2 | 6 | 0 | 4 |
| Total | 300 | 48 | 39 | 9 | 9 | 31 | 0 | 8 |

## Reading the boundary

On PR-074, page 1 records a temporary hold on the return damper. Page 2 opens: “Disposition note: The previous shift placed the return damper out of service.” That sentence restates the earlier hold as history; it is not the repeated fixed-field label. The later instruction, “Lift the hold. Repeat the inspection before the next shift,” changes the signed disposition. Removing the opening line obscures what the later instruction lifts. PR-186 similarly restates the earlier reinspection condition before replacing it with engineering review.

The eight remaining repeated headings occur in table or exhibit frames. In PR-264, “Follow-up” is a continued table column heading and gives the row underneath its meaning. The field-position condition leaves these cases in the text for a paper check rather than deciding from the matching words alone.

## Interpretation

The field-position condition avoids the nine losses observed under text match in this collection while removing 31 fixed-field repetitions. It depends on identifying the layout and its field baseline; a fixed page coordinate alone is insufficient. The 300-form result does not establish model performance. The fixed 480-form evaluation set, its partitions, reference labels and existing outputs remain unchanged.
