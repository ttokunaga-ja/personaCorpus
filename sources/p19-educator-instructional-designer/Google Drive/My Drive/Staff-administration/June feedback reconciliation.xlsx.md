---
path: Google Drive/My Drive/Staff-administration/June feedback reconciliation.xlsx
kind: elmwood-outcome-reconciliation.xlsx
author: Heather Callahan
derived_from:
---

# June feedback reconciliation

Sheet: Feedback reconciliation

| Cell | Value |
|---|---|
| A2 | June feedback reconciliation |
| C3:D3 | ELM-BPE-2026-REC-003 v1.0 |
| G3 | Heather Callahan |
| C4:D4 | 2026-06-29 |
| G4 | Building Proposals from Evidence |
| A5:G5 | For David Ashcroft. All times Toronto local (EDT, UTC−04:00). |

## Return detail

The heading is in row 6 and the data are in A7:F26. Row numbers below identify worksheet rows. C7:D26 and A29:A32 contain date-time values with both date and clock time, taken in EDT. C4 is a date value. In column E, 1 means first published by the deadline and 0 means first published after it. The reason is blank for on-time returns.

| Row | No. | Anonymous ref. | Deadline (EDT) | First published (EDT) | On time | Reason for late return |
|---:|---:|---|---|---|---:|---|
| 7 | 1 | P01 | 2026-06-05 16:00 | 2026-06-05 14:15 | =--(D7<=C7) | |
| 8 | 2 | P02 | 2026-06-05 16:00 | 2026-06-05 14:32 | =--(D8<=C8) | |
| 9 | 3 | P03 | 2026-06-05 16:00 | 2026-06-05 15:02 | =--(D9<=C9) | |
| 10 | 4 | P04 | 2026-06-05 16:00 | 2026-06-05 15:19 | =--(D10<=C10) | |
| 11 | 5 | P05 | 2026-06-05 16:00 | 2026-06-05 15:42 | =--(D11<=C11) | |
| 12 | 6 | P06 | 2026-06-12 16:00 | 2026-06-12 13:48 | =--(D12<=C12) | |
| 13 | 7 | P07 | 2026-06-12 16:00 | 2026-06-12 14:23 | =--(D13<=C13) | |
| 14 | 8 | P08 | 2026-06-12 16:00 | 2026-06-15 09:24 | =--(D14<=C14) | Rewrote before release. The 14 arrivals establish demand. Relief cover needed a separate rota check (IR-005 v1.0). |
| 15 | 9 | P09 | 2026-06-12 16:00 | 2026-06-12 15:10 | =--(D15<=C15) | |
| 16 | 10 | P10 | 2026-06-12 16:00 | 2026-06-12 15:37 | =--(D16<=C16) | |
| 17 | 11 | P11 | 2026-06-19 16:00 | 2026-06-19 14:02 | =--(D17<=C17) | |
| 18 | 12 | P12 | 2026-06-19 16:00 | 2026-06-19 14:36 | =--(D18<=C18) | |
| 19 | 13 | P13 | 2026-06-19 16:00 | 2026-06-19 15:11 | =--(D19<=C19) | |
| 20 | 14 | P14 | 2026-06-19 16:00 | 2026-06-22 10:08 | =--(D20<=C20) | Rewrote before release to compare the proposed 16:25 arrival with the quoted 16:00 cutoff (IR-006 v1.0). |
| 21 | 15 | P15 | 2026-06-19 16:00 | 2026-06-19 15:44 | =--(D21<=C21) | |
| 22 | 16 | P16 | 2026-06-26 16:00 | 2026-06-26 13:55 | =--(D22<=C22) | |
| 23 | 17 | P17 | 2026-06-26 16:00 | 2026-06-26 14:28 | =--(D23<=C23) | |
| 24 | 18 | P18 | 2026-06-26 16:00 | 2026-06-26 14:59 | =--(D24<=C24) | |
| 25 | 19 | P19 | 2026-06-26 16:00 | 2026-06-26 15:22 | =--(D25<=C25) | |
| 26 | 20 | P20 | 2026-06-26 16:00 | 2026-06-26 15:46 | =--(D26<=C26) | |

## Weekly count

Leave row 27 blank. Put the headings in A28:D28 and the rates in D29:D33 as percentages.

| Row | Deadline (EDT) | On-time returns | Feedback returns | On-time rate |
|---:|---|---:|---:|---:|
| 29 | 2026-06-05 16:00 | =SUMIF($C$7:$C$26,A29,$E$7:$E$26) | =COUNTIF($C$7:$C$26,A29) | =B29/C29 |
| 30 | 2026-06-12 16:00 | =SUMIF($C$7:$C$26,A30,$E$7:$E$26) | =COUNTIF($C$7:$C$26,A30) | =B30/C30 |
| 31 | 2026-06-19 16:00 | =SUMIF($C$7:$C$26,A31,$E$7:$E$26) | =COUNTIF($C$7:$C$26,A31) | =B31/C31 |
| 32 | 2026-06-26 16:00 | =SUMIF($C$7:$C$26,A32,$E$7:$E$26) | =COUNTIF($C$7:$C$26,A32) | =B32/C32 |
| 33 | June trial | =SUM(E7:E26) | =COUNTA(B7:B26) | =B33/C33 |

| Cell | Note |
|---|---|
| A35:G35 | Source: Arjun Deshmukh, feedback_returns_2026-06.csv, received 29 Jun 2026. The extract gives the first publication the learner could read. |
| A36:G36 | Each anonymous reference stands for one piece of feedback. The denominator is all feedback returns due in the June trial. A rewrite released after its deadline counts as late. |
