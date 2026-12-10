---
path: Documents/Service-reviews/BRT Fare Payments/2026-06-02/SVC-17 review notes.md
kind: text
author: Daniel Jennings
derived_from:
---

# SVC-17 June review — notes

2 June 2026, 10:00 UTC (11:00 BST)
Present: Anjali Shah, Matthew Pickering, Daniel Jennings

## Questions and discussion

I showed the June cut from 1 June 00:00 to 2 June 08:00 UTC, end exclusive: 40,000 eligible attempts, 40 failures allowed at 99.9%, 6 used and 34 remaining. Anjali asked whether 34 available failures meant there was room for a release. I said the early-month balance describes the observed cut; it does not measure the risk of a proposed release or settle what the rest of the month will require.

Matthew described the receipt paper check. Anjali asked what a match would actually establish. Matthew said that comparing the request's reference with the chosen card's reference can show whether the chosen paper receipt is the intended one, even when both cards say the same thing. It cannot establish a live destination, actual delivery or the fallback. The other three proposals need their own contextual evidence.

## Decision and follow-up

Anjali agreed to one paper tabletop for Receipt resend link. Matthew will prepare an intended receipt and a decoy for me to observe; the check uses no actual link or email. Production dates for Checkout saved-card prompt, Receipt resend link, Pending-payment banner and Wallet button placement all remain held.

For any future Operations decision, I will bring a fresh budget cut. Matthew and I must bring a plan with named owners for fallback confirmation and its time, the first watched checkout outcome and its time, and a named second engineer's timed closeout readback. Rollout end is recorded separately. This agreement is not a production release approval.

Daniel
