---
path: Documents/Personal-admin/March to May report deadlines.xlsx
kind: brt-report-deadlines.xlsx
author: Daniel Jennings
derived_from:
---
# Post-incident report deadlines

## Sheet: UK holidays

B3: BRT-PD-20260601-001; E3: Daniel Jennings; B4: 2026-06-01; E4: England and Wales, 1 March–1 June 2026.

| Row | A: Date | B: Holiday |
|---:|---|---|
| 7 | 2026-04-03 | Good Friday |
| 8 | 2026-04-06 | Easter Monday |
| 9 | 2026-05-04 | Early May bank holiday |
| 10 | 2026-05-25 | Spring bank holiday |

Source: GOV.UK, UK bank holidays, England and Wales. Weekends are excluded by the working-day calculation.

## Sheet: Deadlines

B3: BRT-PD-20260601-001; E3: Daniel Jennings; B4: 2026-06-01; E4: Closures 1 March–31 May 2026, Europe/London.

| Row | A: Review key | B: Closure date local | C: Due UK local | D: Due offset hours | E: Due UTC | F: First formal issue UTC | G: Result | H: Minutes late |
|---:|---|---|---|---:|---|---|---|---|
| 7 | PR-F18 | 2026-03-06 | =WORKDAY(B7,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 0 | =INT(C7)+TIME(HOUR(C7)-D7,0,0) | 2026-03-09 11:42 | =IF(F7="","Pending",IF(F7<=E7,"On time","Late")) | =IF(F7="","",MAX(0,ROUND((F7-E7)*1440,0))) |
| 8 | PR-M53 | 2026-03-13 | =WORKDAY(B8,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 0 | =INT(C8)+TIME(HOUR(C8)-D8,0,0) | 2026-03-16 16:56 | =IF(F8="","Pending",IF(F8<=E8,"On time","Late")) | =IF(F8="","",MAX(0,ROUND((F8-E8)*1440,0))) |
| 9 | PR-Q26 | 2026-03-27 | =WORKDAY(B9,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 1 | =INT(C9)+TIME(HOUR(C9)-D9,0,0) | 2026-03-30 15:54 | =IF(F9="","Pending",IF(F9<=E9,"On time","Late")) | =IF(F9="","",MAX(0,ROUND((F9-E9)*1440,0))) |
| 10 | PR-L81 | 2026-04-02 | =WORKDAY(B10,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 1 | =INT(C10)+TIME(HOUR(C10)-D10,0,0) | 2026-04-07 15:10 | =IF(F10="","Pending",IF(F10<=E10,"On time","Late")) | =IF(F10="","",MAX(0,ROUND((F10-E10)*1440,0))) |
| 11 | PR-D42 | 2026-04-14 | =WORKDAY(B11,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 1 | =INT(C11)+TIME(HOUR(C11)-D11,0,0) | 2026-04-15 14:32 | =IF(F11="","Pending",IF(F11<=E11,"On time","Late")) | =IF(F11="","",MAX(0,ROUND((F11-E11)*1440,0))) |
| 12 | PR-V67 | 2026-04-24 | =WORKDAY(B12,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 1 | =INT(C12)+TIME(HOUR(C12)-D12,0,0) | 2026-04-27 15:58 | =IF(F12="","Pending",IF(F12<=E12,"On time","Late")) | =IF(F12="","",MAX(0,ROUND((F12-E12)*1440,0))) |
| 13 | PR-A35 | 2026-05-01 | =WORKDAY(B13,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 1 | =INT(C13)+TIME(HOUR(C13)-D13,0,0) | 2026-05-05 12:23 | =IF(F13="","Pending",IF(F13<=E13,"On time","Late")) | =IF(F13="","",MAX(0,ROUND((F13-E13)*1440,0))) |
| 14 | PR-T60 | 2026-05-12 | =WORKDAY(B14,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 1 | =INT(C14)+TIME(HOUR(C14)-D14,0,0) | 2026-05-13 16:00 | =IF(F14="","Pending",IF(F14<=E14,"On time","Late")) | =IF(F14="","",MAX(0,ROUND((F14-E14)*1440,0))) |
| 15 | PR-K74 | 2026-05-22 | =WORKDAY(B15,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 1 | =INT(C15)+TIME(HOUR(C15)-D15,0,0) | 2026-05-26 16:25 | =IF(F15="","Pending",IF(F15<=E15,"On time","Late")) | =IF(F15="","",MAX(0,ROUND((F15-E15)*1440,0))) |
| 16 | PR-N29 | 2026-05-28 | =WORKDAY(B16,1,'UK holidays'!$A$7:$A$10)+TIME(17,0,0) | 1 | =INT(C16)+TIME(HOUR(C16)-D16,0,0) | 2026-05-29 12:52 | =IF(F16="","Pending",IF(F16<=E16,"On time","Late")) | =IF(F16="","",MAX(0,ROUND((F16-E16)*1440,0))) |

Row 17: A:E merged, “March–May required first reports: total / on time / on-time rate”; F17 `=COUNTA(A7:A16)`; G17 `=COUNTIF(G7:G16,"On time")`; H17 `=G17/F17`. Results: 10, 9, 90%.

Row 18 note: Closure date determines the cohort. Deadline is 17:00 UK local on the next working day; offset is that of the due date. First formal issue at the deadline is on time. This is the June checkpoint, not the March–August objective decision.
