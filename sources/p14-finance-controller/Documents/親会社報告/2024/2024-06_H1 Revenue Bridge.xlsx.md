---
path: Documents/親会社報告/2024/2024-06_H1 Revenue Bridge.xlsx
kind: cedar-reconciliation.xlsx
author: Mariko Senda
derived_from:
---
# H1 Revenue Bridge

Document CW-FIN-202406-H1BR-01; version 1.0; as of 2024-06-30; prepared by Mariko Senda; reviewer blank. Revenue is JPY million, rates are JPY/USD and translated amounts are USD million.

## Sheet “H1 bridge”

| Row | A: Month | B: Revenue, net of tax | C: Monthly average | D: Monthly translation | E: Rate notice | F: JPY source |
|---:|---|---:|---:|---:|---|---|
| 5 | Month | JPY million | JPY/USD | USD million | Rate notice | JPY source |
| 6 | Jan | 760 | 147 | `=B6/C6` | Jan 2024 | Closed monthly revenue |
| 7 | Feb | 768 | 150 | `=B7/C7` | Feb 2024 | Closed monthly revenue |
| 8 | Mar | 785 | 151 | `=B8/C8` | Mar 2024 | Closed monthly revenue |
| 9 | Apr | 780 | 154 | `=B9/C9` | Apr 2024 | Closed monthly revenue |
| 10 | May | 795 | 156 | `=B10/C10` | May 2024 | Closed monthly revenue |
| 11 | Jun | 780 | 156 | `=B11/C11` | Jun 2024 | June close, account 4101 |
| 12 | Jan–Jun | `=SUM(B6:B11)` | | `=SUM(D6:D11)` | | |
| 14 | Same JPY total at June average | `=B12` | `=C11` | `=B14/C14` | Jun 2024 | Same Jan–Jun total |
| 15 | Monthly sum less June-rate method | | | `=D12-D14` | | |

D12 displays 30.65, D14 29.92 and D15 +0.73; formulas use unrounded values. B12 and B14 both show 4,668. June D11 is 5.00. The JPY inputs are from the closed monthly revenue records (Jan–May actuals through the May close and the June account 4101 close); monthly averages are Group Finance notices for the respective months. The JPY total is tied to the Jan–Jun Ledgerline account 4101 extract, CW-LL-202406-REVYTD-01.
