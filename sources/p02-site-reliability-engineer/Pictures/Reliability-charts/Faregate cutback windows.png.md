---
path: Pictures/Reliability-charts/Faregate cutback windows.png
kind: diagram
author: Daniel Jennings
derived_from:
---

# Faregate cutback: incident windows

A horizontal UTC time ruler for 13 July 2026, running from 08:07 to 08:41 with labelled ticks at 08:07, 08:25, 08:29, 08:30 and 08:41. Place the positions in proportion to elapsed time. Draw a vertical line at 08:29 labelled “Cutback, 08:29 UTC” and finish the ruler at “Observed recovery, 08:41 UTC”.

Above the ruler, bracket [08:07, 08:29) as “22 minutes” and [08:29, 08:41) as “12 minutes”.

Below the ruler, hatch the whole [08:25, 08:30) span and label it “Mixed retained bucket: 750 attempts / 60 failures; both routes”. Show the cutback line passing through the hatch. Mark the partitions [08:25, 08:29) “590 / 53” and [08:29, 08:30) “160 / 7”; a legend reads “eligible attempts / incident failures, across routes”. These are time partitions, not route counts.

On a separate lane aligned with the two brackets, write “08:07–08:29: 283 / 3,130 = 9.04%” and “08:29–08:41: 29 / 1,670 = 1.74%”. Label the lane “Clock-window failure rates”. Add the note “Window starts inclusive, ends exclusive. Route-specific rates unavailable.”
