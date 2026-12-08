---
path: Documents/長文点検記録分類/Long-documents/Inspection evidence reading brief.pdf
kind: tex:mercer-research-brief.cls
author: Fatima Rahman
derived_from:
---

# Reading evidence in switched inspection calls

Document ID: MDR-LDI-20251210-RM-01-R01  
Issued: December 10, 2025  
Author: Fatima Rahman  
To: Inspection research team

## What moved

Among the fixed 480 evaluation records, 180 have an action-required reference. At 2,048 body tokens, the end window recovered 22 misses and newly missed four; at 2,560 it recovered 18 and newly missed three. The end of the effective evidence lies in the final quarter of the uncut body for 18 of the 22 recovered at 2,048 and 14 of the 18 recovered at 2,560. These are distributions within switched records, not distributions across the evaluation.

## Two readings

A is first 2,048; B first 1,536 plus last 512; C first 2,560; D first 1,536 plus last 1,024. Each reference below is action required.

| Record | Effective action in original | Windows retaining complete phrase | Prediction: A / B / C / D |
|---|---|---|---|
| LD-214 | Remove from service at signing, tokens 2,842–2,860 of 3,000; earlier entry left it in service | B, D | no / yes / no / yes |
| LD-409 | Repeat inspection with deadline condition, tokens 1,750–1,770 of 3,000; earlier inspection disposition competes with it | A, C | yes / yes / yes / no |

LD-214 illustrates the access gained at the end. In LD-409 both end windows omit the middle deadline condition, yet B predicts action required and D does not. LD-367 supplies another reverse example: the middle repair instruction is absent from B and D, both of which miss it, while A and C predict action required. The three newly missed at 2,560, and all four at 2,048, have their effective evidence endpoint in the middle >50–75% band.

Visibility is a property of the selected text, not proof that the classifier used a phrase internally. Conversely, an action-required prediction does not establish that the full condition survived. Keep both fields when interpreting individual outcomes.
