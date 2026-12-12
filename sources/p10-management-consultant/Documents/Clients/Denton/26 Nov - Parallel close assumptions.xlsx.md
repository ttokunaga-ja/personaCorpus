---
path: Documents/Clients/Denton/26 Nov - Parallel close assumptions.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---
# Sheet: Parallel assumptions

Denton close | Connor Atkinson to Neha Patel | 26 November 2025

| Row | A: Assumption / output | B: Day after month end | C: Note |
|---|---|---|---|
| 1 | Parallel close assumptions | | Illustrative days, not observed results |
| 2 | AP account list prepared | 3 | Preparation can start ahead of the statement. |
| 3 | AP reconciliation complete | 5 | Assumed completion for this calculation. |
| 4 | Stock receipt list prepared | 4 | References gathered; not a signed GRNI extract. |
| 5 | Pack assembly ready | 5 | Cover, contents and references can be prepared ahead. |
| 6 | Old assumed circulation day | =MAX(B3:B5) | This returns D5 by treating the prepared receipt list as stock completion. Do not adopt: there is no signed GRNI input and no stock reconciliation completion evidence. |
| 7 | Signed GRNI extract received | | Enter the day only when the extract for the close date and receipt references is signed and received. |
| 8 | Stock reconciliation completion copy received | | Enter the day the completed reconciliation copy is received by the pack owner; receipt of the extract alone is not completion. |
| 9 | Evidence-aware circulation day | =IF(AND(ISNUMBER(B3),ISNUMBER(B5),ISNUMBER(B7),ISNUMBER(B8),B8>=B7),MAX(B3,B5,B8),"") | Remains blank unless the signed extract and stock completion copy are both entered in sequence. AP completion and pack readiness are also required. |

Day numbers are illustrative working assumptions. B3 stands for the AP completion copy received by the pack owner, not merely preparation of the account list. Both completion copies must be received before circulation; approval is a separate step. Source: Finance's close record references, 25 November. Filter A1:C9.
