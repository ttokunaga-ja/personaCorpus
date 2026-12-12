---
path: Documents/Recovery-evidence/Archive isolation checks.md
kind: text
author: Sanjay Mehta
derived_from:
---

# Archive isolation checks

30 September 2024  
Daniel,

Patrick and I should read these items together at 08:50 UTC on each day. Leave an item unresolved if we cannot establish it; wait to start until the initial state is confirmed.

| Check | 1 October | 3 October |
|---|---|---|
| Environment isolated | Confirm at 08:50 UTC | Confirm at 08:50 UTC |
| Archive queue empty of work waiting from the previous run | Confirm at 08:50 UTC | Confirm at 08:50 UTC |
| Request profile | 90 read enquiries and 30 write requests per minute planned | Same: 90 read enquiries and 30 write requests per minute planned |
| Archive interval | Confirm 15 minutes | Confirm 10 minutes |
| Load window and common reference | 09:00–11:00 UTC; reference 11:00 UTC | 09:00–11:00 UTC; reference 11:00 UTC |

For the recovery-point readback, retain the selected set reference with its write start and completion and the coverage limit read from that same set. A completion stamp establishes eligibility at the reference; it does not by itself establish what records are covered. Daniel will keep the actual issued request counts separately from the plan.

Sanjay
