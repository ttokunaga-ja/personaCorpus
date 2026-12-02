---
path: Documents/Internal-review/11 Sep - August denominator check.xlsx
kind: Working sheet
author: Deepa Desai
derived_from:
---
# August denominator — independent check

Deepa Desai to Nicholas Hargreaves | 11 Sep 2025

I counted the 04 September return by site before opening Connor's revised totals. Each site has ten lines and nine rows with both full timestamps. I then checked Colin's disposition of each of the six pairs against the 30-line return. The four later lines below all had full times in the provisional count.

## Sheet: Site reconciliation

| A Site | B Export rows | C Superseded | D Cases | E Approval pending | F Receipt time unconfirmed | G Timed cases | H Initially timed | I Timed rows removed |
|---|---|---|---|---|---|---|---|---|
| Site 01 | 10 | 2 | `=B2-C2` | 1 | 0 | `=D2-E2-F2` | `=B2-E2-F2` | `=H2-G2` |
| Site 02 | 10 | 1 | `=B3-C3` | 0 | 1 | `=D3-E3-F3` | `=B3-E3-F3` | `=H3-G3` |
| Site 03 | 10 | 1 | `=B4-C4` | 0 | 1 | `=D4-E4-F4` | `=B4-E4-F4` | `=H4-G4` |
| All sites | `=SUM(B2:B4)` | `=SUM(C2:C4)` | `=SUM(D2:D4)` | `=SUM(E2:E4)` | `=SUM(F2:F4)` | `=SUM(G2:G4)` | `=SUM(H2:H4)` | `=SUM(I2:I4)` |

Headers are in row 1. Site case counts are 8, 9 and 9, with 7, 8 and 8 timed respectively. The combined check is 30 export rows to 26 cases and 27 provisionally timed rows to 23 timed cases.

## Sheet: References

| Site | Later line(s) superseded | Why the time stays with the earlier line | Untimed case retained |
|---|---|---|---|
| Site 01 | A-202, A-204 | Returned copies point back to A-201 and A-203 respectively. Scope holds under D-301 and D-304. | A-209, approval blank at the cut-off |
| Site 02 | A-222 | Packing unit clarified on return. The original A-221 and later copy lead to D-311. | A-229, 27 Aug receipt date only |
| Site 03 | A-244 | Delivery weekday added. The order copy leads back to A-243 and D-321. | A-249, receipt field blank |

## Sheet: All-six comparison

| A Treatment | B Cases | C Timed | D Basis |
|---|---|---|---|
| Checked by facility evidence | `='Site reconciliation'!D5` | `='Site reconciliation'!G5` | Four returned lines superseded. |
| Additional approvals lost under a blanket merge | 2 | 2 | A-224 (wipers, D-313) and A-246 (nozzles, D-323). Both have their own scope, decision and full times. |
| If all six pairs were merged | `=B2-B3` | `=C2-C3` | 24 cases and 21 timed. The missing-time enquiries would still be open. |

Headers are in row 1. Connor's 11 September workbook agrees with the checked totals in row 2 of this sheet.
