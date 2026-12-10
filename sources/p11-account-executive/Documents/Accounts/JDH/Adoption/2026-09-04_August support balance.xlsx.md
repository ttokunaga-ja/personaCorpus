---
path: Documents/Accounts/JDH/Adoption/2026-09-04_August support balance.xlsx
kind: halstead-adoption.xlsx
author: Darren Vasquez
derived_from:
---

# Sheet: August balance

A3: JDH August support balance  
C4: HBC-JDH-20260904-ADP-02 v1.0  
C5: September 4, 2026  
C6: Darren Vasquez | For Janet Morales, JDH Purchasing

| Row | A: Booking | B: Delivered date | C: Use | D: Delivered hours | E: Quarter-hour units | F: Support |
|---:|---|---|---|---:|---:|---|
| 9 | JDH-3811 | 2026-08-05 | Contact orientation | 1.25 | =D9/0.25 | Morgan: dispatch desk |
| 10 | JDH-3812 | 2026-08-07 | Contact orientation | 1.25 | =D10/0.25 | Renee: callback desk |
| 11 | JDH-3813 | 2026-08-20 | Remote rehearsal support | 1.50 | =D11/0.25 | Morgan: dispatch coverage |
| 12 | JDH-3815 | 2026-08-24 | Remote rehearsal support | 1.75 | =D12/0.25 | Renee: intake handoff |
| 13 | JDH-3816 | 2026-08-26 | Post-launch review | 1.00 | =D13/0.25 | Morgan: handoff inquiries |
| 14 | JDH-3817 | 2026-08-28 | Post-launch review | 1.25 | =D14/0.25 | Renee: callback backlog |
| 15 | | Total delivered | | =SUM(D9:D14) | =SUM(E9:E14) | Six completed sessions |

| Row | A | B: Use | C | D: Delivered hours | E: Units | F |
|---:|---|---|---|---:|---:|---|
| 17 | | Contact orientation | | =SUMIF(C9:C14,B17,D9:D14) | =SUMIF(C9:C14,B17,E9:E14) | |
| 18 | | Remote rehearsal support | | =SUMIF(C9:C14,B18,D9:D14) | =SUMIF(C9:C14,B18,E9:E14) | |
| 19 | | Post-launch review | | =SUMIF(C9:C14,B19,D9:D14) | =SUMIF(C9:C14,B19,E9:E14) | |
| 20 | | Opening shared balance | | 60.00 | =D20/0.25 | Annual balance |
| 21 | | Delivered deduction | | =D15 | =E15 | Actual support only |
| 22 | | Shared balance carried to September | | =E22*0.25 | =E20-E21 | Available across all three uses |

Expected results: rows 17–19 are 2.50 / 10, 3.25 / 13 and 2.25 / 9 hours / units. Row 15 is 8.00 hours / 32 units; row 20 is 60.00 hours / 240 units; row 22 is 52.00 hours / 208 units.

Row 24, note: JDH-3814 was cancelled without a replacement; its 1.50 booked hours are retained in Janet's booking record for reconciliation and are not delivered or deducted. JDH-3813 was originally booked for August 19 and delivered August 20 under the same number. Booking total 11.00 hours less 1.50 cancelled and 1.50 unused in completed slots equals 8.00 delivered hours. Reference: September 3 August hours review and Darren's August delivered-hours detail.
