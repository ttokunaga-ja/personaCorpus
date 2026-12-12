---
path: Documents/Proposals/06 Nov - Denton fee comparison.xlsx
kind: holt-cost-diagnosis.xlsx
author: Connor Atkinson
derived_from:
---
# Sheet: Fee comparison

A2: Denton close — fee comparison
A4: HRA-DEN-CLOSE-EST-2025-001 v0.2
D4: 06 Nov 2025
F4: Connor Atkinson
For Nicholas Hargreaves and Elizabeth Hargreaves. All amounts GBP, excluding VAT.

| Row | Ref. | Fee line | Diagnosis (GBP) | With support (GBP) | Increment (GBP) | Treatment | Owner | Basis / condition |
|---:|---:|---|---:|---:|---|---|---|---|
| 7 | 1 | Evidence review | 14000 | 14000 | =IF(COUNT(C7:D7)=2,D7-C7,"") | Included in both | Connor | Review records and evidence available for the close |
| 8 | 2 | Read-through and process diagnosis | 23000 | 23000 | =IF(COUNT(C8:D8)=2,D8-C8,"") | Included in both | Neha | Read through supplier accounts, stock and pack handoffs |
| 9 | 3 | Exercise and handover | 12000 | 12000 | =IF(COUNT(C9:D9)=2,D9-C9,"") | Included in both | Nicholas | Exercise, handoff and conditions for a customer-led trial |
| 10 | 4 | Trial attendance | 0 | 14000 | =IF(COUNT(C10:D10)=2,D10-C10,"") | Optional support | Nicholas | Two attendance occasions; resource not booked |
| 11 | 5 | Embedding check | 0 | 9000 | =IF(COUNT(C11:D11)=2,D11-C11,"") | Optional support | Nicholas | Follow-up support; subject to separate approval |
| 12 | | Total | =SUM(C7:C11) | =SUM(D7:D11) | =D12-C12 | | | |

Row 13 note: Diagnosis totals GBP 49,000; support-inclusive option totals GBP 72,000; incremental support GBP 23,000. Additional support is not approved. Zero in the diagnosis column means excluded from that option, not an unknown price. Neha's diagnosis blocks are reserved; trial attendance staffing remains unbooked.
