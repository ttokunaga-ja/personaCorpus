---
path: OneDrive - Holt/Team-room/09 Jul - Meadowbank handoff checks.xlsx
kind: Working sheet
author: Neha Patel
derived_from:
---

# Sheet: Handoff checks

Meadowbank purchasing | 09 Jul 2025 | Neha Patel for Oliver Hewitt

Colin asked the three sites to read through unforwarded purchasing lines once at each change of shift from 1 July. The receipt copy and approval ledger stay in use. For these checks, count a handoff as confirmed only when I saw the line reference passed to the incoming colleague and saw that colleague check the matching receipt copy.

| Excel row | A Date | B Site / shift | C What I saw | D Read-through observed | E Incoming colleague checked receipt copy | F Handoff confirmed | G Follow-up for Oliver |
|---|---|---|---|---|---|---|---|
| 2 | 01 Jul 2025 | Site 01 / changeover | Outgoing colleague read out the outstanding line reference. Incoming colleague acknowledged it and moved on without looking at the receipt copy. | Yes | No | `=IF(D2="Yes",IF(E2="Yes","Confirmed","Reference only"),"Not observed")` | Ask the usual recipient how they find the original receipt time from the reference. |
| 3 | 03 Jul 2025 | Site 02 / changeover | Incoming colleague located and looked at the receipt copy for the reference just read out. | Yes | Yes | `=IF(D3="Yes",IF(E3="Yes","Confirmed","Reference only"),"Not observed")` | Keep the evening approval question open. This check was on the receipt side. |
| 4 | 07 Jul 2025 | Site 03 / changeover | Both colleagues identified the outstanding reference. I saw the incoming colleague look at the corresponding receipt copy. | Yes | Yes | `=IF(D4="Yes",IF(E4="Yes","Confirmed","Reference only"),"Not observed")` | Ask what the Friday team passes on when a line is still unforwarded. |
| 5 | 08 Jul 2025 | Site 01 / late shift | I did not see the late-shift handoff in the booked slot. | No | | `=IF(D5="Yes",IF(E5="Yes","Confirmed","Reference only"),"Not observed")` | Check a return slot with the usual late-shift staff. |

| Cell | Label | Formula |
|---|---|---|
| B7 | Read-throughs observed | `=COUNTIF(D2:D5,"Yes")` |
| B8 | Confirmed handoffs | `=COUNTIF(F2:F5,"Confirmed")` |
| B9 | Reference only | `=COUNTIF(F2:F5,"Reference only")` |
| B10 | Booked slot not observed | `=COUNTIF(F2:F5,"Not observed")` |

Three read-throughs seen, two confirmed. The 8 July slot tells us only that I missed the handoff. Use your interview grid for completed interviews.
