---
path: Pictures/Proposal-diagrams/Sutton handover check order.png
kind: diagram
author: Divya Rao
derived_from:
---

# Sutton handover — check order

Business process diagram for Michelle and the Sutton administrator. Fixed condition displayed at the top: “Existing agreement: 220 seats”.

Four role lanes, with the following boxes and arrows in order:

1. **Intake / Divya:** “Match submissions by seat code” → decision “Duplicate submission?”
2. **Reza:** on “Yes”, arrow to “Return duplicate to Reza for authoritative row”. Arrow from that box back to “Match submissions by seat code”. On “No”, continue to the administrator.
3. **Sutton administrator:** “End old assignment; record seat code, actual end time and evidence” → **Divya:** “Check seat code, actual end time and evidence”.
4. Decision at Divya's check: “End evidence present and matched?” On “No”, arrow to **Sutton administrator:** “Hold incoming assignment; supply or clarify end evidence”, then back to “Check seat code, actual end time and evidence”. On “Yes”, continue.
5. **Sutton administrator:** “Assign incoming holder; record assignment time” → **Divya:** “Reconcile end, check and assignment records”.

The duplicate loop returns to intake with Reza's decision; the missing-evidence loop returns to Divya's end check through the administrator. The diagram shows responsibilities and handoffs, not a software screen.
