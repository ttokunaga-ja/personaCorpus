---
path: Documents/短文受付意図分類/Measurements/Sep 28 - Pair join check.md
kind: text
author: Emily Chen
derived_from:
---

# Pair join check — for Vanessa

The first display treated A as the change text in every row. Our source alternates A/B by pair number, so that display put the two sides in the wrong order for even-numbered pairs. I noticed it at WP-28: A is the availability question and B is the slot instruction.

I rebuilt the join on WP key plus A/B, then mapped the independent reading to each text. The 30 retained pairs now account for 60 distinct bodies, each matched once to its own prediction. I checked the two WP-28 texts against the source rather than swapping prediction values by hand.

The initial left/right display error is separate from the model result. After the corrected join, WP-28 still has the two intended labels reversed: the change text receives Schedule check and the availability question receives Reschedule. Keep that result for the pair-level review.
