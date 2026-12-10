---
path: Documents/Clients/Whitfield/Finance/14 Oct - Evidence date match.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---

# Facilities receipt match

14 Oct 2025 · Connor Atkinson · Working copy for Neha Patel

## Sheet: Match attempt

Headers are in row 6 and the comparison occupies row 7.

| Sending department | Sent bundle | Sent at (JST) | Log department | Log bundle | Log entry at (JST) | Same date? | Same department and bundle? | Treatment |
|---|---|---|---|---|---|---|---|---|
| Facilities | F-R41 | 14 Oct 2025 16:10 | Facilities | F-R14 | 14 Oct 2025 16:18 | `=IF(INT(C7)=INT(F7),"Yes","No")` | `=IF(AND(A7=D7,B7=E7),"Yes","No")` | Date-only match withdrawn. F-R14 belongs to a different bundle. |

Sources are the Facilities sending copy for F-R41 and the shared 08 incoming log for F-R14. The digits are in the opposite order. Keep the comparison here so the entry at 16:18 does not get carried into the F-R41 record.

## Sheet: Receipt to confirm

Headers are in row 6 and the open item occupies row 7.

| Department | Bundle reference | Sending record | 08 recipient | Opened at (JST) | Action |
|---|---|---|---|---|---|
| Facilities | F-R41 | 14 Oct 2025 16:10 JST | | | Ask 08 to look up Facilities / F-R41 and show who took it and when they opened the decision and applicable exception evidence. |

Enter event dates and times as local JST date-time values, with the time taken from the relevant sending or receiving record. Match on department and exact bundle reference together. Leave the 08 recipient and opening time blank until the 08 record can supply them.
