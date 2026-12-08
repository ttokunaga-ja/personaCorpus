---
path: Desktop/Dec 3 - Boundary probe notes.txt
kind: text
author: Emily Chen
derived_from:
---

Boundary probe — December 3, 10:34
For Vanessa

In a development record with exactly 2,048 body tokens, the first-and-last path was selected when it should have passed the whole body through. The calculated start of the tail was one position too late; the resulting sequence contained 2,047 tokens. This was a boundary-path error, not a scoring result.

Change the branch so the split is used only when body length exceeds the budget. At or below the budget, pass the body once in its original order. Recheck 2,047, 2,048 and 2,049 for the 2,048 budget, and 2,559, 2,560 and 2,561 for the 2,560 budget. Compare the original positions at both ends, selected count and overlap, not only the final length. Keep this probe in the development partition; do not touch the fixed evaluation references.
