---
path: Desktop/June date sort.xlsx
kind: halstead-adoption.xlsx
author: Michelle Whitaker
derived_from:
---

# Sheet: June date sort

A3: June date sort — working check  
C4: HBC-SALES-20250620-FCT-01 v0.1  
C5: June 20, 2025  
C6: Michelle Whitaker

| Row | A: Account | B: Event | C: Event date | D: Record | E: Latest date for account | F: What the record establishes |
|---:|---|---|---|---|---|---|
| 9 | JDH | Contract start | 2025-05-01 | June 16 contract register | | First day of the renewal term |
| 10 | JDH | Purchasing processed | 2025-06-17 | Janet's June 19 reply on JDH-PO-20250418-01 | =MAXIFS($C$9:$C$12,$A$9:$A$12,A10) | Purchasing processed and routed the confirmation |
| 11 | Waverley | Implementation handoff | 2025-06-13 | June 13 support handoff minutes | | Support handoff after the early opening |
| 12 | Waverley | Contract start | 2025-07-01 | June 16 contract register | =MAXIFS($C$9:$C$12,$A$9:$A$12,A12) | First day of the annual order |

Row 13 note: Latest by account comes out to June 17 for JDH and July 1 for Waverley. Leave both out of the payment column. The date sort picks a Purchasing action for JDH and the start of the contract for Waverley. I still need a payment week from each customer.
