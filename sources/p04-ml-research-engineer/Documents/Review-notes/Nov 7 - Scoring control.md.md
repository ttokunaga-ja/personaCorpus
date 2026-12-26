---
path: Documents/Review-notes/Nov 7 - Scoring control.md
kind: text
author: Fatima Rahman
derived_from:
---

# Scoring control before resampling

November 7, 2025 — for Vanessa

I counted each of the 935 frozen evaluation bodies once using the saved predictions and reference labels. The reference supports in April scored intents.csv sum to 935 and match the April support table; the equally weighted mean of the twelve unrounded class F1 fractions rounds to 0.832.

For Correct record, support is 52 = TP 40 + FN 12; FP is 14. Its F1 is 80 / (80 + 14 + 12) = 0.754716981… . I used the unrounded fraction in the mean, rather than rounding class scores first. Every class has the same weight in the macro average; a class receiving many predictions does not acquire extra weight. This control counts the original bodies once, before either resampling procedure.
