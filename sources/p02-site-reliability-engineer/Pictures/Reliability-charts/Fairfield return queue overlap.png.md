---
path: Pictures/Reliability-charts/Fairfield return queue overlap.png
kind: diagram
author: Daniel Jennings
derived_from:
---

# Fairfield return: where the queues overlap

A two-lane flow, read left to right; arrows carry the following exact labels.

- Upper lane, “Continuity”: `T41 intake` → `Issue copy I41 — matches T41` → `Already issued`. Draw these connections as solid arrows.
- Lower lane, “Normal desk”: `T41 returned to normal queue` → `Front of queue, 10:18 UTC` → `Issue again if old instruction followed`. Draw the path to the proposed issue as a dashed arrow, indicating the second issue was not executed.
- Place a box between the lanes at the point where the normal route is joined: `Old instruction: return all six receipts to the normal queue`. Connect the box to the lower lane. At the meeting of the existing issue and proposed issue, label `Same request: would be a duplicate`.

Legend: solid = existing issue evidence; dashed = proposed, not executed.

Annotation below the lanes: `T41–T44: four confirmed issued receipts exposed by the old rule; T41 walked to the issue step. T46 Riverside: issue unverified, a separate risk. No second ticket printed.`
