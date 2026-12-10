---
path: Documents/Change-decisions/Faregate evidence - working notes.md
kind: text
author: Matthew Pickering
derived_from:
---
# Faregate review evidence — working notes

22 July 2026 — for Daniel

For a future rollout review I propose a table with one row for each route in each common one-minute UTC interval, start inclusive and end exclusive. Each row needs window start and end, route, eligible attempts and matched incident failures. Apply the same attempt-start clock, eligibility and failure rules to both routes. State the scope and coverage of the extract and keep unmapped or unknown-route attempts and their failures separately for each interval; reconcile both routes plus that unassigned population to the corresponding all-route total.

A route-level failures-only counter leaves us where we were on 17 July: a numerator without its route denominator. The retained minute counts and routing summary cannot be joined to recover it.

Daniel: how should the evidence show a genuine zero alongside a missing interval? I suggest an explicit coverage status for each route and interval: a covered row with zero counts is different from an absent or incomplete interval, whose counts remain unknown. Reconcile only covered data and disclose gaps rather than filling them with zeros.

This is a paper proposal for the next review, not a request to send production traffic.
