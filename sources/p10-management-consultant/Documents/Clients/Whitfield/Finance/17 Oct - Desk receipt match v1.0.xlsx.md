---
path: Documents/Clients/Whitfield/Finance/17 Oct - Desk receipt match v1.0.xlsx
kind: Working sheet
author: Connor Atkinson
modified_by: Connor Atkinson
created: 2025-10-13 11:26
derived_from: Documents/Clients/Whitfield/Finance/13 Oct - Desk declarations v0.1.xlsx
---

# Whitfield desk receipt match

Replace the workbook title and circulation line with “Whitfield desk receipt match” and “v1.0 · 17 Oct 2025 · Connor Atkinson for Kenneth Townsend and Siobhan Barrett”. Open on the new Department match sheet.

## Sheet: 07 declarations — changes

Keep A6:D12 and the declaration count at D13 from v0.1. Remove the provisional Readiness column and the empty authority and receipt source columns E:G. Replace E:G with the following cells. Keep the 13 October department returns as the source for A:D. Replace the old working-copy and pre-circulation notes with the note below the table.

| Row | E | F | G |
|---|---|---|---|
| 6 | 07 register permission | Authority evidence | Rechecked by |
| 7 | Approval processing | 15 Oct register · T07-P | Siobhan Barrett · 17 Oct |
| 8 | Approval processing | 15 Oct register · T07-D | Siobhan Barrett · 17 Oct |
| 9 | Approval processing | 15 Oct register · M07-P | Siobhan Barrett · 17 Oct |
| 10 | View only | 15 Oct register · M07-D | Siobhan Barrett · 17 Oct |
| 11 | Approval processing | 15 Oct register · F07-P | Siobhan Barrett · 17 Oct |
| 12 | Approval processing | 15 Oct register · F07-D | Siobhan Barrett · 17 Oct |

Authority source: Japan Finance 07 authority register shown on 15 Oct, recorded in HRA-WHI-DIAG-NTE-2025-006 v1.0 and rechecked with Japan Finance on 17 Oct. “Approval processing” permits the seat to process and record a decision at step 07. Filter A6:G12 to trace the two seats for a department.

## New sheet: 08 receipt evidence

Headers occupy A6:K6, with rows 7–9 in the order shown. Filter A6:K9. Blank cells in the 08 columns are unconfirmed. Enter the date-time fields as local JST date-time values at minute precision.

| Department | Sent bundle ref | Sending seat | Dispatch time (JST) | 08 department | 08 bundle ref | Receiving confirmer | Received at 08 (JST) | 07 decision opened (JST) | Exception record opened (JST) | Evidence and limits |
|---|---|---|---|---|---|---|---|---|---|---|
| Tooling | T-R26 | T07-D | | Tooling | T-R26 | Japan Finance 08 duty officer, 16 Oct rehearsal | 2025-10-16 17:42 | 2025-10-16 17:46 | 2025-10-16 17:46 | Cleared receiving extract HRA-WHI-DIAG-NTE-2025-007 v1.0. The officer opened the 07 decision and exception-resolution record under T-R26. |
| Maintenance | M-R08 | M07-P | | Maintenance | M-R08 | Japan Finance 08 duty officer, 15 Oct receipt | 2025-10-15 16:52 | 2025-10-15 16:56 | 2025-10-15 16:56 | Japan Finance 08 receiving record reviewed on 17 Oct. Both records opened under M-R08. The hand-off was from the primary. |
| Facilities | F-R41 | | 2025-10-14 16:10 | | | | | | | Facilities dispatch copy. The separate 08 bundle F-R14 at 16:18 JST was excluded in 14 Oct - Evidence date match.xlsx. No confirmed receiving entry for F-R41. |

Check against the original Japan Finance records in the VDI. The dispatch column contains only the time available in the sending record. The receiving confirmer is recorded by duty role where the evidence identifies the officer that way.

## New sheet: Department match

Headers are in A6:E6 and the three review rows are A7:E9, in the same order as 08 receipt evidence. Filter only A6:E9.

| Department | Both declared seats can process 07 | Same bundle taken and opened at 08 | 17 Oct check | Application decision |
|---|---|---|---|---|
| Tooling | `=IF(AND(COUNTIFS('07 declarations'!A$7:A$12,A7,'07 declarations'!B$7:B$12,"Primary",'07 declarations'!C$7:C$12,"<>",'07 declarations'!D$7:D$12,"Cover named",'07 declarations'!E$7:E$12,"Approval processing")=1,COUNTIFS('07 declarations'!A$7:A$12,A7,'07 declarations'!B$7:B$12,"Deputy",'07 declarations'!C$7:C$12,"<>",'07 declarations'!D$7:D$12,"Cover named",'07 declarations'!E$7:E$12,"Approval processing")=1),"Confirmed","Outstanding")` | `=IF(AND('08 receipt evidence'!A7=A7,'08 receipt evidence'!E7=A7,'08 receipt evidence'!B7<>"",'08 receipt evidence'!B7='08 receipt evidence'!F7,'08 receipt evidence'!G7<>"",COUNT('08 receipt evidence'!H7:J7)=3,'08 receipt evidence'!I7>='08 receipt evidence'!H7,'08 receipt evidence'!J7>='08 receipt evidence'!H7),"Confirmed","Outstanding")` | `=IF(AND(B7="Confirmed",C7="Confirmed"),"Both met","Open")` | Apply from 20 Oct JST to first eligible 06 under WCL-JP-FIN-PAY-2025-002 v1.0. |
| Maintenance | `=IF(AND(COUNTIFS('07 declarations'!A$7:A$12,A8,'07 declarations'!B$7:B$12,"Primary",'07 declarations'!C$7:C$12,"<>",'07 declarations'!D$7:D$12,"Cover named",'07 declarations'!E$7:E$12,"Approval processing")=1,COUNTIFS('07 declarations'!A$7:A$12,A8,'07 declarations'!B$7:B$12,"Deputy",'07 declarations'!C$7:C$12,"<>",'07 declarations'!D$7:D$12,"Cover named",'07 declarations'!E$7:E$12,"Approval processing")=1),"Confirmed","Outstanding")` | `=IF(AND('08 receipt evidence'!A8=A8,'08 receipt evidence'!E8=A8,'08 receipt evidence'!B8<>"",'08 receipt evidence'!B8='08 receipt evidence'!F8,'08 receipt evidence'!G8<>"",COUNT('08 receipt evidence'!H8:J8)=3,'08 receipt evidence'!I8>='08 receipt evidence'!H8,'08 receipt evidence'!J8>='08 receipt evidence'!H8),"Confirmed","Outstanding")` | `=IF(AND(B8="Confirmed",C8="Confirmed"),"Both met","Open")` | Existing route. Kenneth to obtain effective processing authority for M07-D or a nominated replacement, with the register confirmer and effective date. |
| Facilities | `=IF(AND(COUNTIFS('07 declarations'!A$7:A$12,A9,'07 declarations'!B$7:B$12,"Primary",'07 declarations'!C$7:C$12,"<>",'07 declarations'!D$7:D$12,"Cover named",'07 declarations'!E$7:E$12,"Approval processing")=1,COUNTIFS('07 declarations'!A$7:A$12,A9,'07 declarations'!B$7:B$12,"Deputy",'07 declarations'!C$7:C$12,"<>",'07 declarations'!D$7:D$12,"Cover named",'07 declarations'!E$7:E$12,"Approval processing")=1),"Confirmed","Outstanding")` | `=IF(AND('08 receipt evidence'!A9=A9,'08 receipt evidence'!E9=A9,'08 receipt evidence'!B9<>"",'08 receipt evidence'!B9='08 receipt evidence'!F9,'08 receipt evidence'!G9<>"",COUNT('08 receipt evidence'!H9:J9)=3,'08 receipt evidence'!I9>='08 receipt evidence'!H9,'08 receipt evidence'!J9>='08 receipt evidence'!H9),"Confirmed","Outstanding")` | `=IF(AND(B9="Confirmed",C9="Confirmed"),"Both met","Open")` | Existing route. Neha to obtain the F-R41 receiving and opening entries from Japan Finance 08 duty. |

| Cell | Entry |
|---|---|
| A11 | Departments with both conditions met |
| D11 | `=COUNTIFS(B7:B9,"Confirmed",C7:C9,"Confirmed")` |

Siobhan's 17 October review confirms one department, Tooling. M-R08 establishes receipt from the primary and leaves the Maintenance deputy's authority outstanding. Facilities has both processing permissions and still needs positive confirmation from 08 under F-R41. Keep the two desks on their existing routes pending a separate decision.
