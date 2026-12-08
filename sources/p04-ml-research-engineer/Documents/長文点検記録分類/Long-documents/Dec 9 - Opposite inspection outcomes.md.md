---
path: Documents/長文点検記録分類/Long-documents/Dec 9 - Opposite inspection outcomes.md
kind: text
author: Fatima Rahman
derived_from:
---

# Opposite inspection outcomes

December 9, 2025, 2:00 p.m. — Vanessa and I read the full records first and then checked the saved predictions. All three references require action at signing. The earlier entries below compete with the later effective instructions; they are not the disposition to use at signing.

## What the records say

| Record | Earlier entry | Effective action at signing | Reading |
|---|---|---|---|
| LD-214 | The equipment was left in service after the earlier check. | Remove from service; the later signed instruction is at tokens 2,842–2,860 of 3,000. | The later removal supersedes the earlier permission to continue using it. |
| LD-367 | The earlier entry records the condition for observation at the next service. | Repair required; the instruction is at tokens 1,790–1,813 of 2,970. | The middle instruction calls for repair, not merely continued observation. |
| LD-409 | The earlier disposition calls for a routine reinspection at the next scheduled service. | Repeat inspection; the middle condition at tokens 1,750–1,770 of 3,000 requires reinspection within seven days if the observed condition persists. | When that condition is met, seven days governs the deadline rather than the next scheduled service. Reading the reinspection wording without its condition leaves out the timing that makes the later instruction operative. |

These are reading notes, not quotations of the complete records. Positions count from one in the original body.

## Phrase retained and prediction

A = first 2,048; B = first 1,536 plus last 512; C = first 2,560; D = first 1,536 plus last 1,024. Each pair has the same body-token budget. “Present” means the complete effective phrase or condition identified above is in the selected input; it does not say what the model used.

| Record | A phrase / prediction | B phrase / prediction | C phrase / prediction | D phrase / prediction |
|---|---|---|---|---|
| LD-214 | Absent / non-action | Present / action | Absent / non-action | Present / action |
| LD-367 | Present / action | Absent / non-action | Present / action | Absent / non-action |
| LD-409 | Present / action | Absent / action | Present / action | Absent / non-action |

For LD-214 both end windows reach the later removal; neither head window does. For LD-367 neither end window reaches the middle repair instruction. LD-409 is the useful qualification: both end windows omit the deadline condition, but B still predicts an action-required class and D does not. We cannot infer from B's outcome that the missing condition was used, or that its eight-class prediction was the correct action. Likewise, retaining a phrase does not guarantee a correct prediction.

The October comparison put LD-367 and LD-409 among the two records missed by D but not A. At equal budgets, LD-367 is missed by each end window; LD-409 switches in the C–D pair but not the A–B pair. These individual readings explain neither every switch nor the overall evidence-position distribution.
