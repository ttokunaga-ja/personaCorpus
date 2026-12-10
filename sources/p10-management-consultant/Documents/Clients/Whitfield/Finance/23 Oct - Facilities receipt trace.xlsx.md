---
path: Documents/Clients/Whitfield/Finance/23 Oct - Facilities receipt trace.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---
# Facilities receipt trace — F-R41

Connor Atkinson for Neha Patel · 23 Oct 2025

## Sheet: Event trace

| Record date | Original event time (JST) | Record | Department | Bundle | Finding |
|---|---|---|---|---|---|
| 14 Oct 2025 | 16:10 | Sending desk dispatch stub | Facilities | F-R41 | Sent. This is the reference to look up at 08. |
| 14 Oct 2025 | 16:18 | Shared 08 receiving log | Facilities | F-R14 | Candidate from the same-date comparison in the 14 October worksheet. The reference belongs to a separate bundle. |
| 14 Oct 2025 | | Date comparison review | Facilities | F-R41 | Withdrew the match and changed the lookup to department plus full bundle reference. |
| 23 Oct 2025 | | Review of 08 log search | Facilities | F-R41 | The lookup returned no matching 08 record. Receiving confirmer, receipt time and opening times remain unverified. |

The dispatch stub and shared 08 log supply the first two event times. The comparison and search review have dates only. The F-R14 time stays on the candidate row.

## Sheet: Receipt check

| Sent department | Sent bundle | 08 candidate department | 08 candidate bundle | Key result | 08 confirmer | Received (JST) | 07 decision opened (JST) | Exception evidence opened (JST) | Receipt status |
|---|---|---|---|---|---|---|---|---|---|
| Facilities | F-R41 | Facilities | F-R14 | =IF(OR(C2="",D2=""),"No entry",IF(AND(A2=C2,B2=D2),"Match","Exclude")) | | | | | =IF(AND(E2="Match",F2<>"",COUNT(G2:I2)=3,H2>=G2,I2>=G2),"Confirmed","Unverified") |
| Facilities | F-R41 | | | =IF(OR(C3="",D3=""),"No entry",IF(AND(A3=C3,B3=D3),"Match","Exclude")) | | | | | =IF(AND(E3="Match",F3<>"",COUNT(G3:I3)=3,H3>=G3,I3>=G3),"Confirmed","Unverified") |

Headings start on row 1 of each sheet. Use full JST date-time values in G:I on *Receipt check* when the receiving record is available. Row 2 rejects the same-day candidate and row 3 records the result for the target key. The receiving fields in both rows refer to F-R41, so leave them blank while 08 cannot corroborate it. The status displays “Unverified” for those blanks.

Neha, please ask the 08 duty holder to retrieve the entry under Facilities / F-R41 and confirm who received it and when the 07 approval and applicable exception evidence were opened.
