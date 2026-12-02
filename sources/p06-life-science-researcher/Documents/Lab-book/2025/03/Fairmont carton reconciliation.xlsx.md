---
path: Documents/Lab-book/2025/03/Fairmont carton reconciliation.xlsx
kind: bennett-laboratory-records.xlsx
author: Melissa Watkins
derived_from:
---

# Fairmont carton reconciliation

## Sheet: Dispatch reference

- A2: Fairmont dispatch reference
- B4: BCE-CE-2025-TBL-011-R00
- E4: Melissa Watkins
- B5: 2025-03-07 (date)
- E5: Fairmont Culture Materials Inc

| Row | A | B | C | D | E | F | G |
|---|---|---|---|---|---|---|---|
| 7 | No. | Dispatch reference | Ship date | Consignee | Material ID | Carton number as listed | Cartons |
| 8 | 1 | SL-250203-08 | 2025-02-03 | Bennett Cell Evaluation Inc | FCM-147C | 147C-C04 | 1 |
| 9 | 2 | SL-250203-08 | 2025-02-03 | Bennett Cell Evaluation Inc | FCM-147C | 147C-C05 | 1 |

C8:C9 contain dates. A10:F10: Cartons listed. G10: `=SUM(G8:G9)`.

A11:G11: Source: Fairmont shipment detail - 147C.pdf. Numbers on this sheet are copied from the dispatch extract.

## Sheet: Carton check

- A2: Fairmont carton check
- B4: BCE-CE-2025-TBL-011-R00
- E4: Melissa Watkins
- B5: 2025-03-07 (date)
- E5: Fairmont Culture Materials Inc

| Row | A | B | C | D | E | F | G |
|---|---|---|---|---|---|---|---|
| 7 | Position | Material mark | Carton text visible | Verified carton number | Match status | Basis | Hold status |
| 8 | H-2 | FCM-147C | 147C-C04 | 147C-C04 | Verified | Full exterior number and material mark agree with SL-250203-08. | Held |
| 9 | H-3 | FCM-147C | 147C-C0 | | Unresolved | Abrasion over last character. The visible prefix appears on both dispatch lines. | Held |

D9 is an empty cell.

| Row | A:B | C | D | E | F | G |
|---|---|---|---|---|---|---|
| 10 | Inspected | `=COUNTA(A8:A9)` | Verified | `=COUNTIF(E8:E9,"Verified")` | Unresolved | `=COUNTIF(E8:E9,"Unresolved")` |
| 11 | Held | `=COUNTIF(G8:G9,"Held")` | | | | |

A12:G12: For Anthony Mendoza. Inspection at 10:05 EST, Mar 7, by Patricia Jensen. Source: BCE-CE-2025-LAB-014-R00 and the Mar 7 Fairmont carton transcription.

A13:G13: Hold BCE-CE-2025-HLD-001-R00 remains in effect for both cartons as of Mar 7. The date review, BCE-CE-2025-QCF-003-R00, resolved the preparation date.
