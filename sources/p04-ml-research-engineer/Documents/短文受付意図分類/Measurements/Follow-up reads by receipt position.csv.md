---
path: Documents/短文受付意図分類/Measurements/Follow-up reads by receipt position.csv
kind: text
author: Vanessa Nguyen
derived_from:
---

```csv
receipt_position,cases_reaching_position,added_condition_messages,resend_messages,unresolved_messages
2,22,10,9,3
3,9,4,2,3
4,3,2,1,0
```

## Reconciliation notes

June 13, 2025. For Fatima Rahman and the short-text intake research team.

Group the 34 rows in *June follow-up readings.csv* by receipt position and reading. At each position, count distinct case keys for `cases_reaching_position`. Each case contributes one received message at a position it reaches. The denominator falls from 22 cases at position 2 to 9 at position 3 and 3 at position 4. Use that row's case count when describing its readings. The zero at position 4 reflects three reviewed messages, all classified as additions or resends.

The three reading counts sum to 22, 9 and 3 within their respective rows. Across positions there are 16 added-condition messages, 12 resends and 6 unresolved messages. The counts across positions sum to 34 follow-up messages in 22 distinct cases because the cases that reach a later position also appear at earlier positions.
