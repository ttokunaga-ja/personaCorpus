---
path: Google Drive/My Drive/Assessment/Moderation/November staffing choices.xlsx
kind: elmwood-item-alignment.xlsx
author: Heather Callahan
derived_from:
---

## Sheet: November choices

| Cell | Value |
|---|---|
| A2 | November staffing choices |
| C3 | ELM-BPE-2025-MAP-003 v1.0 |
| G3 | Heather Callahan |
| C4 | 21 Nov 2025 (date value) |
| G4 | Building Proposals from Evidence |

Row 6 contains the column headings, A through G. Rows 7–12 contain the six first responses from the 20 November Room 2 trial. Columns B–F preserve the five fields from `duty_choices_2025-11.csv`. Column G records Heather's reading for the check with Erin.

| Row | A No. | B Group ID | C Choice | D Unit used | E Converted to daily total | F Brief reason | G Reading for review |
|---|---|---|---|---|---|---|---|
| 7 | 1 | N01 | Concentrated | staff-minutes/day | Yes | Concentrated 90 and rotating 100 per day; lower total is concentrated | Used both daily totals and gave weight to the lower total. |
| 8 | 2 | N02 | Rotating | staff-minutes/day | No | Compared 5 as the rotating daily figure with 90 for concentrated | Read the incoming staff member's handoff allowance as the whole rotating day. |
| 9 | 3 | N03 | Rotating | staff-minutes/day | Yes | Concentrated 90 and rotating 100 per day; rotating spreads the duty | Used both daily totals and gave weight to spreading the duty. |
| 10 | 4 | N04 | Concentrated | staff-minutes/day | Yes | Concentrated 90 and rotating 100 per day; concentrated uses less total time | Used both daily totals and gave weight to the lower total. |
| 11 | 5 | N05 | Rotating | staff-minutes/handoff and staff-minutes/day | No | Compared 5 per handoff directly with 90 per day without multiplying by the number of handoffs | Read the handoff unit as printed and compared it before converting. |
| 12 | 6 | N06 | Rotating | staff-minutes/day | Yes | Concentrated 90 and rotating 100 per day; rotating shares the duty | Used both daily totals and gave weight to sharing the duty. |

Rows 13–20 contain the reconciliation. Column A holds the label across A:D, E is the count, F is the share of all returned groups (percentage, one decimal place), and G lists the group IDs. F14 is blank.

| Row | A:D label | E count | F share of returned groups | G group IDs |
|---|---|---|---|---|
| 13 | First responses | Groups | Share of returns | IDs |
| 14 | Returned groups | `=COUNTA(B7:B12)` | | N01–N06 |
| 15 | Chose concentrated | `=COUNTIF($C$7:$C$12,"Concentrated")` | `=E15/$E$14` | N01, N04 |
| 16 | Chose rotating | `=COUNTIF($C$7:$C$12,"Rotating")` | `=E16/$E$14` | N02, N03, N05, N06 |
| 17 | No daily conversion | `=COUNTIF($E$7:$E$12,"No")` | `=E17/$E$14` | N02, N05 |
| 18 | Rotating, no daily conversion | `=COUNTIFS($C$7:$C$12,"Rotating",$E$7:$E$12,"No")` | `=E18/$E$14` | N02, N05 |
| 19 | Rotating, converted | `=COUNTIFS($C$7:$C$12,"Rotating",$E$7:$E$12,"Yes")` | `=E19/$E$14` | N03, N06 |
| 20 | Concentrated, converted | `=COUNTIFS($C$7:$C$12,"Concentrated",$E$7:$E$12,"Yes")` | `=E20/$E$14` | N01, N04 |

| Cell | Note |
|---|---|
| A21:G21 | Source: duty_choices_2025-11.csv, first written choices collected on 20 November. Every share uses the six returned group sheets. Choice and conversion are separate observations. No scores or later oral corrections are recorded here. |
| A22:G22 | For Erin: N02 took the 5 as a daily total. N05 recognised the per-handoff unit but still compared 5 directly with 90. Of the groups that reached 90 and 100 staff-minutes/day, N01 and N04 chose the lower total, while N03 and N06 gave weight to sharing the duty. |
