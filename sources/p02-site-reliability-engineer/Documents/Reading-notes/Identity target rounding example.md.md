---
path: Documents/Reading-notes/Identity target rounding example.md
kind: text
author: Daniel Jennings
derived_from:
---

# Identity target: compare before rounding

November 2024 UTC: 30 × 1,440 = 43,200 eligible minutes. At 99.9%, the maximum failed time is 0.001 × 43,200 = 43.2 minutes, assuming no unobserved minutes.

The recovery-month flash charged 45 minutes. 1 − 45/43,200 = 99.895833…%; displayed to two decimal places this is 99.90%. That display matches the target's appearance but the unrounded value is below 99.9%, and 45 exceeds 43.2 by 1.8 minutes. Do not infer a pass from the displayed figure.

The boundary reconciliation leaves 39 failed minutes: 8 after midnight plus 31 on 18 November. 1 − 39/43,200 = 99.909722…%, displayed as 99.91%. The exact value is above 99.9%, so this passes. 43.2 − 39 = 4.2 minutes of arithmetic headroom; since outcomes are whole minutes, four additional whole failed minutes would still fit. This calculation uses the independently checked zero unobserved minutes.

See BRT-AB-20241204-001 for the interval allocation and coverage totals. Publication decision is for Monday's review.
