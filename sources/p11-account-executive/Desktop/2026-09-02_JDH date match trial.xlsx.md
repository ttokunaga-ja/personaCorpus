---
path: Desktop/2026-09-02_JDH date match trial.xlsx
kind: halstead-adoption.xlsx
author: Michelle Whitaker
derived_from:
---

# Sheet: Date match trial

A3: JDH August — date match trial  
C4: HBC-JDH-20260902-ADP-01 v0.1  
C5: September 2, 2026  
C6: Michelle Whitaker

| Row | A: Booking | B: Original date | C: Delivered date | D: Result | E: Matched hours | F: Note |
|---:|---|---|---|---|---|---|
| 8 | Booking | Original date | Delivered date | Result | Matched hours | Note |
| 9 | JDH-3811 | 2026-08-05 | =Delivered!B9 | =IF(B9=C9,"Match","Unmatched") | =IF(D9="Match",Delivered!D9,"") | Dispatch orientation |
| 10 | JDH-3812 | 2026-08-07 | =Delivered!B10 | =IF(B10=C10,"Match","Unmatched") | =IF(D10="Match",Delivered!D10,"") | Callback orientation |
| 11 | JDH-3813 | 2026-08-19 | =Delivered!B11 | =IF(B11=C11,"Match","Unmatched") | =IF(D11="Match",Delivered!D11,"") | Moved to August 20; date-only test leaves 1.50 h unallocated. |
| 12 | JDH-3814 | 2026-08-25 | | Cancelled | | Cancelled August 21; no delivery row. |
| 13 | JDH-3815 | 2026-08-24 | =Delivered!B12 | =IF(B13=C13,"Match","Unmatched") | =IF(D13="Match",Delivered!D12,"") | Callback handoff |
| 14 | JDH-3816 | 2026-08-26 | =Delivered!B13 | =IF(B14=C14,"Match","Unmatched") | =IF(D14="Match",Delivered!D13,"") | Handoff inquiry |
| 15 | JDH-3817 | 2026-08-28 | =Delivered!B14 | =IF(B15=C15,"Match","Unmatched") | =IF(D15="Match",Delivered!D14,"") | Callback pending items |
| 16 | | | | Matched total | =SUM(E9:E15) | 5 matches; 6.50 h |
| 17 | | | | Delivered total | =SUM(Delivered!D9:D14) | Six CSV detail rows; 8.00 h |
| 18 | | | | Unallocated | =E17-E16 | 1.50 h; do not use this trial to calculate purchasing balance. |

# Sheet: Delivered

Copied from Darren's August delivered hours CSV; dates and hours are source values. The match trial refers to these six individual rows.

| Row | A: Booking number | B: Delivered date (Denver) | C: Use | D: Delivered hours | E: Support provided |
|---:|---|---|---|---:|---|
| 8 | Booking number | Delivered date (Denver) | Use | Delivered hours | Support provided |
| 9 | JDH-3811 | 2026-08-05 | Contact orientation | 1.25 | Morgan — existing dispatch desk handoff |
| 10 | JDH-3812 | 2026-08-07 | Contact orientation | 1.25 | Renee — existing callback desk orientation |
| 11 | JDH-3813 | 2026-08-20 | Remote rehearsal support | 1.50 | Morgan — existing dispatch coverage practice |
| 12 | JDH-3815 | 2026-08-24 | Remote rehearsal support | 1.75 | Renee — existing callback handoff practice |
| 13 | JDH-3816 | 2026-08-26 | Post-launch review | 1.00 | Morgan — handoff inquiry review |
| 14 | JDH-3817 | 2026-08-28 | Post-launch review | 1.25 | Renee — callback pending items review |
