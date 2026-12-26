---
path: Documents/Review-notes/Nov 6 - Repeated key check.md
kind: text
author: Fatima Rahman
derived_from:
---

# Repeated key check

November 6, 2025 — Fatima to Vanessa

In the trial I reduced the case occurrence table to unique keys before joining the messages. That loses multiplicity: a three-message case drawn twice became one key, so only its three messages entered the scoring table.

For a hand check, draw that case twice and a different one-message case once. The intended count is 3 × 2 + 1 × 1 = 7 message contributions. The unique-key join instead gives 3 + 1 = 4. This is not a change to the reference labels or predictions; it is a loss of repeated draws.

I will retain the occurrence count for each case and apply it as the weight of every message in that case when constructing the confusion matrix. The total message weight can vary from one replicate to another.
