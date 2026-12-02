---
path: Documents/Team-notes/First-call exercise results.xlsx
kind: halstead-adoption.xlsx
author: Bradley Nguyen
derived_from:
---

# Sheet: Results

A3: First-call exercise results  
C4: HBC-SALES-20260403-COA-01 v1.0  
C5: April 3, 2026  
C6: Bradley Nguyen

| Row | A: Scene | B: Expected route | C: Mar 12 | D: Apr 2 | E: Difference | F: Reason |
|---|---|---|---|---|---|---|
| 9 | Branch communications | Standard | 1 | 1 | =D9-C9 | Ordinary branch communication question. |
| 10 | Central administration | Standard | 1 | 1 | =D10-C10 | Ordinary central management question. |
| 11 | Dedicated private segment | Divya | 0 | 1 | =D11-C11 | March: treated as standard. April: said the mandatory dedicated segment was outside scope and would pass the condition to Divya. |
| 12 | Source-site restriction | Divya | 1 | 1 | =D12-C12 | Mandatory restriction on the originating site. |
| 13 | Designated gateway | Divya | 1 | 1 | =D13-C13 | Mandatory customer-designated transit point. |
| 14 | Undefined private | Sales follow-up | 0 | 1 | =D14-C14 | March: sent straight to implementation. April: sales would ask customer IT what was restricted. |
| 15 | Total | | =SUM(C9:C14) | =SUM(D9:D14) | =SUM(E9:E14) | Internal exercise scenes; route and supporting reason required for each pass. |

# Sheet: April routes

A3: April 2 — route count  
C4: HBC-SALES-20260403-COA-01 v1.0  
C5: April 3, 2026  
C6: Bradley Nguyen

| Row | A: Route | B: Scenes | C: Count | D: Basis | E | F |
|---|---|---|---|---|---|---|
| 9 | Standard explanation | Branch communications; central administration | =COUNTIF(Results!B9:B14,"Standard") | Routine questions | | |
| 10 | Divya | Dedicated segment; source-site restriction; designated gateway | =COUNTIF(Results!B9:B14,"Divya") | Specific mandatory conditions | | |
| 11 | Sales follow-up | Undefined private | =COUNTIF(Results!B9:B14,"Sales follow-up") | Meaning needs customer IT confirmation | | |
| 12 | Total | | =SUM(C9:C11) | Six internal exercise scenes, not customer outcomes. | | |

Prepared for Michelle and Divya. The comparison is 4/6 to 6/6, a gain of 2; the route counts are 2, 3 and 1.
