---
path: Documents/配車の見通し調査/Planning/2026-03-09 Prep time crosscheck.xlsx
kind: carver-local-date-key.xlsx
author: Jennifer Salazar
derived_from:
---

# Prep time crosscheck
CWR-DR-20260309-DEC-01 | v1.0 | March 9, 2026 | Jennifer Salazar
For: Carolyn Davis and Mihoko Kaneko

## Sheet: Local date key

Chicago starts are CDT; Japanese participant times are JST. The candidate column preserves the March 4 draft. The converted column adds 14 hours for Japanese rows; English participants are local to Chicago. Date difference is converted date minus candidate date; clock difference is converted clock minus candidate clock, in minutes.

| Row | A: Slot | B: Chicago start | C: Candidate local | D: Converted local | E: Differences | F: Basis |
|---|---|---|---|---|---|---|
| 7 | J1 | 2026-04-01 08:00 | 2026-04-01 22:00 | =B7+14/24 | ="Date days: "&(INT(D7)-INT(C7))&"; clock minutes: "&ROUND((MOD(D7,1)-MOD(C7,1))*1440,0) | Japanese, +14 hours |
| 8 | J2 | 2026-04-01 08:40 | 2026-04-01 22:40 | =B8+14/24 | ="Date days: "&(INT(D8)-INT(C8))&"; clock minutes: "&ROUND((MOD(D8,1)-MOD(C8,1))*1440,0) | Japanese, +14 hours |
| 9 | E1 | 2026-04-01 09:00 | 2026-04-01 09:00 | =B9 | ="Date days: "&(INT(D9)-INT(C9))&"; clock minutes: "&ROUND((MOD(D9,1)-MOD(C9,1))*1440,0) | English, Chicago local |
| 10 | E2 | 2026-04-01 09:40 | 2026-04-01 09:40 | =B10 | ="Date days: "&(INT(D10)-INT(C10))&"; clock minutes: "&ROUND((MOD(D10,1)-MOD(C10,1))*1440,0) | English, Chicago local |
| 11 | E3 | 2026-04-01 10:20 | 2026-04-01 10:20 | =B11 | ="Date days: "&(INT(D11)-INT(C11))&"; clock minutes: "&ROUND((MOD(D11,1)-MOD(C11,1))*1440,0) | English, Chicago local |
| 12 | E4 | 2026-04-01 11:00 | 2026-04-01 11:00 | =B12 | ="Date days: "&(INT(D12)-INT(C12))&"; clock minutes: "&ROUND((MOD(D12,1)-MOD(C12,1))*1440,0) | English, Chicago local |
| 13 | E5 | 2026-04-01 11:40 | 2026-04-01 11:40 | =B13 | ="Date days: "&(INT(D13)-INT(C13))&"; clock minutes: "&ROUND((MOD(D13,1)-MOD(C13,1))*1440,0) | English, Chicago local |
| 14 | J3 | 2026-04-01 17:30 | 2026-04-01 07:30 | =B14+14/24 | ="Date days: "&(INT(D14)-INT(C14))&"; clock minutes: "&ROUND((MOD(D14,1)-MOD(C14,1))*1440,0) | Japanese, +14 hours |
| 15 | J4 | 2026-04-01 18:10 | 2026-04-01 08:10 | =B15+14/24 | ="Date days: "&(INT(D15)-INT(C15))&"; clock minutes: "&ROUND((MOD(D15,1)-MOD(C15,1))*1440,0) | Japanese, +14 hours |
| 16 | Date differences | =SUMPRODUCT(--(INT(D7:D15)<>INT(C7:C15))) | | | | Expected 2 |
| 17 | Clock differences | =SUMPRODUCT(--(ROUND(MOD(D7:D15,1)*1440,0)<>ROUND(MOD(C7:C15,1)*1440,0))) | | | | Expected 0 |
| 18 | Both agree | =SUMPRODUCT(--(INT(D7:D15)=INT(C7:C15)),--(ROUND(MOD(D7:D15,1)*1440,0)=ROUND(MOD(C7:C15,1)*1440,0))) | | | | Expected 7 |

J3 and J4 each differ by one calendar day and zero minutes. The original candidates are retained for comparison; the converted values are April 2 at 07:30 and 08:10 JST respectively.
