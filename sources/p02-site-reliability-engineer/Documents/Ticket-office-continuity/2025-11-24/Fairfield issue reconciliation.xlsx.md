---
path: Documents/Ticket-office-continuity/2025-11-24/Fairfield issue reconciliation.xlsx
kind: brt-ticket-issue-reconciliation.xlsx
author: Daniel Jennings
derived_from:
---

# Reconciliation

B3: BRT-TI-20251124-001  
E3: Daniel Jennings  
B4: 24 November 2025  
E4: Fairfield return tabletop — comparison at 10:19 UTC  
For: Hannah Cartwright and Claire Hutchinson

| Row | A: Intake ref | B: Desk | C: Intake evidence | D: Issue evidence | E: Status | F: Disposition |
|---|---|---|---|---|---|---|
| 7 | T41 | North Hall | Intake register FTS-DR-20251120-001 | I41 names T41; completion recorded | Issued | Retain with closed continuity records |
| 8 | T42 | North Hall | Intake register FTS-DR-20251120-001 | I42 names T42; completion recorded | Issued | Retain with closed continuity records |
| 9 | T43 | Station Road | Intake register FTS-DR-20251120-001 | I43 names T43; completion recorded | Issued | Retain with closed continuity records |
| 10 | T44 | Coach Yard | Intake register FTS-DR-20251120-001 | I44 names T44; completion recorded | Issued | Retain with closed continuity records |
| 11 | T45 | South Hall | Intake register; Hannah shows untouched slip in unstarted tray | No issue copy in pack; untouched slip positively establishes unstarted | Unstarted | Eligible for normal desk handover |
| 12 | T46 | Riverside | Intake register records entry to continuity pile | Torn “prepared” slip; issue reference and completion line missing; no attributable issue copy | Unverified | Hold in reconciliation sleeve for Riverside source check |

| Row | A:B label | C: formula | Expected result |
|---|---|---|---|
| 13 | Issued | `=COUNTIF(E7:E12,"Issued")` | 4 |
| 14 | Unstarted | `=COUNTIF(E7:E12,"Unstarted")` | 1 |
| 15 | Unverified | `=COUNTIF(E7:E12,"Unverified")` | 1 |
| 16 | Total receipts | `=COUNTA(A7:A12)` | 6 |

Row 17, A:F: The old all-six route exposes four confirmed issued receipts to a further issue. T41 reached the proposed issue step at 10:18 UTC; no second ticket was printed. T46 is a separate unresolved risk, not a fifth confirmed duplicate. The dispositions record the comparison at 10:19 UTC; the handover itself is still to be made.
