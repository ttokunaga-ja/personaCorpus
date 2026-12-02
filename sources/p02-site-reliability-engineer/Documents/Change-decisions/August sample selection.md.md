---
path: Documents/Change-decisions/August sample selection.md
kind: text
author: Daniel Jennings
derived_from:
---

# August closeout sample selection

26 August 2025 · Daniel → Matthew

The register slice covers Fare Payments changes from 10 July through 22 August inclusive. For this first check I am taking every row marked Complete: CHG-4172, CHG-4211, CHG-4263, CHG-4304, CHG-4368 and CHG-4412. That is six of the eight rows. CHG-4395 is deferred and CHG-4421 withdrawn, so neither is a completed change in this slice.

The export is the register state as extracted on 26 August. In particular it marks CHG-4368 Complete at 20:49 UTC on 20 August. That stamp determines inclusion; it does not establish that the closeout evidence exists.

For each selected change we should open the underlying entries and look for the confirmed fallback route and its time, the first watched checkout time and outcome, and the named second engineer's timed readback of what they confirmed. Those are the three records in the 9 July checklist. Record the evidence judgement separately from the exported disposition; an absent entry remains unresolved, not proof that the check did not happen. Let's compare the actual entries together before reporting the results.
