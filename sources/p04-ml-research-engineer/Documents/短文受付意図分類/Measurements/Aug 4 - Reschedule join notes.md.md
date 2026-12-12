---
path: Documents/短文受付意図分類/Measurements/Aug 4 - Reschedule join notes.md
kind: text
author: Fatima Rahman
derived_from:
---

# Reschedule join — August 4

Vanessa,

Selecting predictions labelled Reschedule first answers the reverse question: it includes bodies whose reference is another intent and drops the false negatives we want to read. Start with the common 1,200 July evaluation references and restrict the reference intent to Reschedule, yielding 100 received bodies.

Join each scoring ID once to the received body and once to each run's saved top-one prediction. Check that all 100 IDs occur exactly once on both sides and retain both predicted labels even when both runs miss. Compare each prediction to the frozen reference; do not rewrite a reference or score from the reading.

For the reading copy, assign local IDs RD-01 through RD-100 to those same joined bodies. Keep the scoring-ID correspondence with the working reading material, not in the table circulated with the local IDs. The circulated table needs neither the body nor the internal case key. We'll use it to identify the four correctness combinations before selecting any close controls.

Fatima
