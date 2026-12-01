---
path: Documents/Review-notes/Mar 3 - Reading reliability diagrams.md
kind: text
author: Vanessa Nguyen
derived_from:
---

# Reading reliability diagrams — March 3

Guo, Pleiss, Sun and Weinberger, “On Calibration of Modern Neural Networks,” ICML 2017, §2. https://proceedings.mlr.press/v70/guo17a.html

A reliability diagram groups predictions by confidence. For each bin, the average confidence and the observed fraction correct are different quantities: the first summarizes the scores, the second compares predictions with reference labels. Agreement is the calibration question, not a definition of accuracy. A point near the diagonal does not say how many examples support it; keep the bin counts alongside the plot.

For our intake comparison I want to distinguish fixing a channel and reading its within-band accuracy from pooling every message in the band. The latter weights channels by their band counts, which need not be equal even if the original draws are equal. Compare both readings before choosing any threshold; neither a curve nor a pooled point alone tells us what a different channel mix would do.
