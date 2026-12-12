---
path: Documents/Accounts/Aldridge/Restart/2026-09-23_Roster exercise log.xlsx
kind: halstead-adoption.xlsx
author: Divya Rao
derived_from:
---

## Sheet — Exercise log

| Cell | Entry |
|---|---|
| A3 | Aldridge roster exercise log |
| C4 | HBC-ALD-20260923-IMP-01 v1.0 |
| C5 | 2026-09-23 |
| C6 | Divya Rao |
| A7 | For Michelle Whitaker • September 23 desk review • One site, 200 seats under consideration |

### A8:F11 — Desk cases

| Row code | Finding | Desk decision | Return to | Information needed for recheck | Note |
|---|---|---|---|---|---|
| R-01 | SITE-A on both records. Central check marked complete. Submitted version 01. | Match | No return | Carry R-01, SITE-A and version 01 into the next check. | Desk match only. |
| R-02 | Submitted SITE-A. Central record SITE-B. Version 01. Central check unmarked. | Hold | Aldridge correction owner unassigned | Source-confirmed site, reason and confirming person. Link R-02 and version 01 to the revised version. | Stop before live intake. The desk exercise did not establish the correct site. |
| R-03 | Submitted site blank. Central record SITE-A. Version 01. Central check unmarked. | Format return | Ahmed Farouk | Completed submitted-site field and R-03 with original and revised version identifiers. | Return for the missing field. Leave the submitted value blank until Aldridge supplies it. |

### A12:B16 — Counts

| Measure | Count |
|---|---|
| Match | =COUNTIF(C9:C11,"Match") |
| Format return | =COUNTIF(C9:C11,"Format return") |
| Hold | =COUNTIF(C9:C11,"Hold") |
| Desk rows reviewed | =COUNTA(A9:A11) |
| Live rosters received | 0 |

Source: Aldridge desk review cases.csv, submitted version 01 for all three coded rows. The return column records where each case would go. No live roster was received at the session.
