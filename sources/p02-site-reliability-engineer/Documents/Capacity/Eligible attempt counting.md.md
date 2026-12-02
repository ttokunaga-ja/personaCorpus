---
path: Documents/Capacity/Eligible attempt counting.md
kind: text
author: Daniel Jennings
derived_from:
---

# Eligible attempt counting

For Carys — 10 June

Use eligible Fare Payments attempts, not retry indications, as the unit. If one eligible attempt has two duplicate retry indications, count the attempt once; neither duplicate adds an attempt. Another eligible attempt is counted separately, even in the same minute. Diagnostic traffic is excluded altogether.

For a complete UTC quarter, add the eligible attempt counts across all 15 valid minutes and divide by 15. For example, 21,000 eligible attempts in 15 valid minutes gives 21,000 / 15 = 1,400 attempts/min. This is the quarter mean, not the busiest individual minute.

Keep the dated start and exclusive end and the valid-minute count alongside the result. If even one minute is missing, retain the observed count and valid-minute count but leave the quarter rate blank: dividing by 15 would imply an unobserved minute was zero, and dividing by 14 would not be the same complete-quarter measure. Flag it for investigation before comparison with Palmer.
