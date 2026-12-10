---
path: Documents/Lab-book/2025/12/Handoff timing - reconciled.xlsx
kind: bennett-laboratory-records.xlsx
author: Lauren Brooks
modified_by: Lauren Brooks
created: 2025-12-15 09:35 EST
derived_from: Documents/Lab-book/2025/12/Handoff timing - intake view.xlsx
---
# Handoff timing — reconciled

For Melissa Watkins and Anthony Mendoza. Revise BCE-CE-2025-TBL-027-R00 as follows; all unmentioned intake entries and formulas remain unchanged.

## Sheet: Sample disposition

- A2: `Handoff timing — reconciled`
- B4: `BCE-CE-2025-TBL-027-R01`
- B5: December 18, 2025
- Keep rows 8–27, including all 20 handoff IDs, dates, times, blank cells and intake statuses, unchanged. Keep the intake counts in rows 28–29.
- Replace the row 30 note with: `Intake state before source review. See Referral resolution for the three outcomes; original desk-slip entries remain unchanged.`

## New sheet: Referral resolution

A2: `Handoff timing — referral resolution`  
B4: `BCE-CE-2025-TBL-027-R01`  
E4: `Lauren Brooks`  
B5: December 18, 2025  
E5: `Routine handoffs, December 1–12`

Row 7 contains the headings below. Dates in D and E are actual dates; the interval in G is the difference in local calendar dates, from referral to clearance or disposition.

| A: Handoff ID | B: Signed-source end | C: Evidence reference | D: Referral date | E: Closure date | F: Outcome | G: Calendar days |
|---|---|---|---|---|---|---:|
| RH-11 | Dec 8, 2025 14:50 | Dec 8 signed receipt; BCE-CE-2025-LAB-033-R00 | Dec 8, 2025 | Dec 9, 2025 | Confirmed within | `=E8-D8` |
| RH-16 | Dec 10, 2025 16:00 | Dec 10 signed receipt; BCE-CE-2025-LAB-035-R00 | Dec 10, 2025 | Dec 12, 2025 | Confirmed within | `=E9-D9` |
| RH-20 | Dec 12, 2025 14:35 | Signed receiving sheet; BCE-CE-2025-TBL-028-R00; BCE-CE-2025-DEV-003-R00 | Dec 12, 2025 | Dec 17, 2025 | Excluded | `=E10-D10` |

A12:G12: `RH-11 and RH-16: signed ends establish 6 h 15 min and 7 h 10 min respectively; Anthony cleared timing on the closure dates. RH-20: signed receipt establishes the end only. Start and elapsed time remain unknown; Anthony excluded it from routine use on December 17. Five days is time to disposition, not confirmation.`

## New sheet: Status comparison

A2: `Handoff timing — intake and review`  
B4: `BCE-CE-2025-TBL-027-R01`  
E4: `Lauren Brooks`  
B5: December 18, 2025  
E5: `20 routine handoffs, December 1–12`

| Row | A: Status | B: At intake | C: After review |
|---:|---|---|---|
| 8 | Within on paper | `=COUNTIF('Sample disposition'!E8:E27,"Within")` | `=COUNTIF('Sample disposition'!E8:E27,"Within")` |
| 9 | Pending | `=COUNTIF('Sample disposition'!E8:E27,"Pending")` | `=B9-COUNTIF('Referral resolution'!F8:F10,"Confirmed within")-COUNTIF('Referral resolution'!F8:F10,"Excluded")` |
| 10 | Confirmed within | `=COUNTIF('Sample disposition'!E8:E27,"Confirmed within")` | `=COUNTIF('Referral resolution'!F8:F10,"Confirmed within")` |
| 11 | Excluded | `=COUNTIF('Sample disposition'!E8:E27,"Excluded")` | `=COUNTIF('Referral resolution'!F8:F10,"Excluded")` |
| 12 | Total assessed | `=SUM(B8:B11)` | `=SUM(C8:C11)` |

A14:C14: `The rule was applied to 20 handoffs. Seventeen were within on paper and two more were confirmed within from signed receipts; one was excluded because its start could not be established. No missing time was estimated.`
