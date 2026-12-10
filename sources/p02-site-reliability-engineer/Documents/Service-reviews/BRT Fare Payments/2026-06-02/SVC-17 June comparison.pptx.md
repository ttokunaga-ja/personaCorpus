---
path: Documents/Service-reviews/BRT Fare Payments/2026-06-02/SVC-17 June comparison.pptx
kind: brt-reliability-briefing.pptx
author: Daniel Jennings
derived_from:
---

## Slide 1 — Cover

Title: Fare Payments: SVC-17 June review

Management field:
BRT-RB-20260602-001
2 June 2026 | Daniel Jennings

Speaker notes: Anjali, Matthew and I meet at 10:00 UTC. April's decision deferred the four changes; today we have a fresh June cut and a proposal for one paper check. This is a request for a decision, not a release schedule.

## Slide 2 — Figure

Title: June allowance at 08:00 UTC

One stacked horizontal bar on a failure-count axis from 0 to 40: used 6, remaining 34. Label the segments “6 / 40 used (15%)” and “34 / 40 remaining (85%)”. Total allowance: 40 failures; eligible attempts: 40,000. Caption: 1 June 00:00 to 2 June 08:00 UTC, end exclusive; 99.9% objective.

Speaker notes: The first 24 hours contributed 24,000 attempts, 24 allowed and 4 used; the next eight hours contributed 16,000, 16 and 2. This is a small early-month observation, not a projection or an automatic permission to release. June starts afresh.

## Slide 3 — Table

Title: What can we observe independently?

| Proposal | Observable outcome | Evidence still needed |
|---|---|---|
| Receipt resend link | Paper request reference matches selected receipt reference, even with identical delivery wording | Actual destination and delivery, plus live fallback, remain unverified. |
| Checkout saved-card prompt | A returning rider distinguishes the intended saved card from another. | Compare labels in the context of two saved cards; no independent result yet. |
| Pending-payment banner | Wording remains accurate as payment moves between pending and terminal states. | Compare wording with the actual state and outcome; no independent result yet. |
| Wallet button placement | Payment choices appear in the intended order. | Compare eligible and ineligible checkout sessions; no independent result yet. |

Speaker notes: Matthew's paper pair makes the reference match separately observable for the receipt proposal. A matching reference does not show that a live message reaches the intended destination. The other three need their respective context to make the outcome meaningful.

## Slide 4 — Two columns

Title: Decision requested

Left — Permit one paper check:
- Receipt resend only: intended and decoy cards, same delivery wording.
- Matthew selects; Daniel observes and records the reference comparison.
- No actual link or customer delivery.

Right — Keep production dates held:
- All four proposals remain unscheduled.
- Any later production decision needs a fresh budget.
- Plan timed fallback confirmation, first watched checkout outcome and named, timed second-engineer readback; record rollout end separately.

Speaker notes: I recommend permitting the bounded paper check while retaining all four holds. Operations must make a further recorded decision before production scheduling; the available allowance by itself does not answer whether a change is safe.
