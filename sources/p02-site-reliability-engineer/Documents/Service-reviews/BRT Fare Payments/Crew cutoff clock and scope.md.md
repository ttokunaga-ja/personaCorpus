---
path: Documents/Service-reviews/BRT Fare Payments/Crew cutoff clock and scope.md
kind: text
author: Matthew Pickering
derived_from:
---

# Westbury: cutoff clock and extract scope

Daniel — for the November comparison, use each last scheduled departure's applicable crew cutoff from the approved Westbury duty sheet. Do not substitute the scheduled departure time or one fixed clock time for all departures.

Include bookings accepted with more than zero and at most 20 minutes remaining to that departure's cutoff. Assign each acceptance once, using remaining time at acceptance:

- (10,20] minutes: more than 10 and up to 20;
- (5,10] minutes: more than 5 and up to 10;
- (0,5] minutes: more than zero and up to 5.

Freeze the band at acceptance. An acceptance exactly at cutoff is outside this comparison. Count as delayed when still unconfirmed at 120 seconds after acceptance. Follow the observation through that boundary even if it falls after cutoff; confirmation after cutoff but within 120 seconds is not a delay by this definition.

Aggregate across eligible last departures by UTC acceptance date and band: accepted count and count still unconfirmed at 120 seconds. Do not include booking identifiers in the issued table. Flag a departure with a missing or disputed applicable cutoff for reconciliation; do not allocate its bookings to a guessed band. Flag an observation that has not yet reached 120 seconds as immature, not as confirmed or delayed. Reconcile the cutoff with Westbury and allow the observation to mature before issuing the affected counts.

Matthew
