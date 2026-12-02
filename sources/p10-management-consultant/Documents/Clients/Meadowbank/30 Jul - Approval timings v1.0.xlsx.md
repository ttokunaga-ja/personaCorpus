---
path: Documents/Clients/Meadowbank/30 Jul - Approval timings v1.0.xlsx
kind: holt-whitfield-pilot.xlsx
author: Connor Atkinson
derived_from:
---
# Sheet: Request timings

A2: Meadowbank — request timings  
A4: HRA-MEA-BUY-TIM-2025-001 v1.0  
D4: 30 Jul 2025  
F4: Connor Atkinson  
For Nicholas Hargreaves and Deepa Desai.

Row 6 contains the column headings. E and F hold Excel date-time values on the same BST (+01:00) basis, with the original offsets retained in the source extracts. Keep B-091's date-only receipt as the text `2025-06-11`. The empty source fields for P-116 and P-118 are empty cells.

| Excel row | A Ref. | B Purchasing line ref | C Cohort | D Site code | E Received at (BST) | F Purchase approved at (BST) | G Treatment / evidence | H Elapsed days |
|---|---:|---|---|---|---|---|---|---|
| 7 | 1 | B-081 | Baseline | Site 01 | 20 May 2025 09:00 | 23 May 2025 09:00 | Included | `=IF(AND(G7="Included",ISNUMBER(E7),ISNUMBER(F7),F7>=E7),F7-E7,"")` |
| 8 | 2 | B-082 | Baseline | Site 01 | 27 May 2025 10:00 | 31 May 2025 10:00 | Included | `=IF(AND(G8="Included",ISNUMBER(E8),ISNUMBER(F8),F8>=E8),F8-E8,"")` |
| 9 | 3 | B-083 | Baseline | Site 01 | 02 Jun 2025 11:00 | 07 Jun 2025 11:00 | Included | `=IF(AND(G9="Included",ISNUMBER(E9),ISNUMBER(F9),F9>=E9),F9-E9,"")` |
| 10 | 4 | B-088 | Baseline | Site 02 | 22 May 2025 09:00 | 26 May 2025 21:00 | Included | `=IF(AND(G10="Included",ISNUMBER(E10),ISNUMBER(F10),F10>=E10),F10-E10,"")` |
| 11 | 5 | B-089 | Baseline | Site 02 | 03 Jun 2025 10:00 | 08 Jun 2025 10:00 | Included | `=IF(AND(G11="Included",ISNUMBER(E11),ISNUMBER(F11),F11>=E11),F11-E11,"")` |
| 12 | 6 | B-090 | Baseline | Site 02 | 09 Jun 2025 09:00 | 14 Jun 2025 21:00 | Included | `=IF(AND(G12="Included",ISNUMBER(E12),ISNUMBER(F12),F12>=E12),F12-E12,"")` |
| 13 | 7 | B-091 | Baseline | Site 02 | 2025-06-11 | 16 Jun 2025 15:00 | Excluded — receipt copy gives date only | `=IF(AND(G13="Included",ISNUMBER(E13),ISNUMBER(F13),F13>=E13),F13-E13,"")` |
| 14 | 8 | B-092 | Baseline | Site 03 | 23 May 2025 09:00 | 28 May 2025 09:00 | Included | `=IF(AND(G14="Included",ISNUMBER(E14),ISNUMBER(F14),F14>=E14),F14-E14,"")` |
| 15 | 9 | B-093 | Baseline | Site 03 | 28 May 2025 10:00 | 04 Jun 2025 10:00 | Included | `=IF(AND(G15="Included",ISNUMBER(E15),ISNUMBER(F15),F15>=E15),F15-E15,"")` |
| 16 | 10 | B-094 | Baseline | Site 03 | 02 Jun 2025 09:00 | 10 Jun 2025 09:00 | Included | `=IF(AND(G16="Included",ISNUMBER(E16),ISNUMBER(F16),F16>=E16),F16-E16,"")` |
| 17 | 11 | B-095 | Baseline | Site 03 | 06 Jun 2025 11:00 | 15 Jun 2025 11:00 | Included | `=IF(AND(G17="Included",ISNUMBER(E17),ISNUMBER(F17),F17>=E17),F17-E17,"")` |
| 18 | 12 | B-096 | Baseline | Site 03 | 09 Jun 2025 09:00 | 19 Jun 2025 09:00 | Included | `=IF(AND(G18="Included",ISNUMBER(E18),ISNUMBER(F18),F18>=E18),F18-E18,"")` |
| 19 | 13 | B-097 | Baseline | Site 03 | 13 Jun 2025 10:00 | 12 Jun 2025 16:00 | Excluded — approval precedes receipt in extract; original order unconfirmed | `=IF(AND(G19="Included",ISNUMBER(E19),ISNUMBER(F19),F19>=E19),F19-E19,"")` |
| 20 | 14 | P-101 | Trial | Site 01 | 01 Jul 2025 09:00 | 02 Jul 2025 21:00 | Included | `=IF(AND(G20="Included",ISNUMBER(E20),ISNUMBER(F20),F20>=E20),F20-E20,"")` |
| 21 | 15 | P-102 | Trial | Site 01 | 03 Jul 2025 09:00 | 05 Jul 2025 21:00 | Included | `=IF(AND(G21="Included",ISNUMBER(E21),ISNUMBER(F21),F21>=E21),F21-E21,"")` |
| 22 | 16 | P-103 | Trial | Site 01 | 07 Jul 2025 09:00 | 10 Jul 2025 13:48 | Included | `=IF(AND(G22="Included",ISNUMBER(E22),ISNUMBER(F22),F22>=E22),F22-E22,"")` |
| 23 | 17 | P-116 | Trial | Site 01 | 18 Jul 2025 10:00 | | Excluded — awaiting approval at 25 Jul cut-off | `=IF(AND(G23="Included",ISNUMBER(E23),ISNUMBER(F23),F23>=E23),F23-E23,"")` |
| 24 | 18 | P-107 | Trial | Site 02 | 02 Jul 2025 09:00 | 05 Jul 2025 09:00 | Included | `=IF(AND(G24="Included",ISNUMBER(E24),ISNUMBER(F24),F24>=E24),F24-E24,"")` |
| 25 | 19 | P-109 | Trial | Site 02 | 07 Jul 2025 09:00 | 10 Jul 2025 13:48 | Included | `=IF(AND(G25="Included",ISNUMBER(E25),ISNUMBER(F25),F25>=E25),F25-E25,"")` |
| 26 | 20 | P-110 | Trial | Site 02 | 08 Jul 2025 09:00 | 11 Jul 2025 21:00 | Included | `=IF(AND(G26="Included",ISNUMBER(E26),ISNUMBER(F26),F26>=E26),F26-E26,"")` |
| 27 | 21 | P-111 | Trial | Site 03 | 01 Jul 2025 09:00 | 04 Jul 2025 11:24 | Included | `=IF(AND(G27="Included",ISNUMBER(E27),ISNUMBER(F27),F27>=E27),F27-E27,"")` |
| 28 | 22 | P-112 | Trial | Site 03 | 03 Jul 2025 09:00 | 07 Jul 2025 09:00 | Included | `=IF(AND(G28="Included",ISNUMBER(E28),ISNUMBER(F28),F28>=E28),F28-E28,"")` |
| 29 | 23 | P-113 | Trial | Site 03 | 04 Jul 2025 09:00 | 08 Jul 2025 21:00 | Included | `=IF(AND(G29="Included",ISNUMBER(E29),ISNUMBER(F29),F29>=E29),F29-E29,"")` |
| 30 | 24 | P-114 | Trial | Site 03 | 07 Jul 2025 09:00 | 12 Jul 2025 09:00 | Included | `=IF(AND(G30="Included",ISNUMBER(E30),ISNUMBER(F30),F30>=E30),F30-E30,"")` |
| 31 | 25 | P-115 | Trial | Site 03 | 08 Jul 2025 09:00 | 14 Jul 2025 09:00 | Included | `=IF(AND(G31="Included",ISNUMBER(E31),ISNUMBER(F31),F31>=E31),F31-E31,"")` |
| 32 | 26 | P-118 | Trial | Site 03 | | 18 Jul 2025 14:00 | Excluded — receipt copy could not be found | `=IF(AND(G32="Included",ISNUMBER(E32),ISNUMBER(F32),F32>=E32),F32-E32,"")` |

A33:H33: Source — 20 Jun baseline and 25 Jul trial timing extracts. The receipt windows were selected by Meadowbank. Both original times must be available and in order for a line to enter the comparison. Excluded lines have blank elapsed days.

A34:H34: Colin Houghton's 29 Jul reply at 14:46 confirms the four exclusion reasons. For Site 02 P-109, receipt was 07 Jul at 09:00 and the decision was 10 Jul at 13:48. The ledger entry at 18:03 was later. The recorded decision gives 76 hours 48 minutes. All extract values stand as received.

A35:H35: All clock times shown are BST. One calendar day is 24 elapsed hours. Weekends and waits across shifts count. The elapsed interval ends at the purchasing decision, before any later ledger entry or handover to ordering.

# Sheet: Median comparison

A2: Meadowbank — median receipt-to-approval days  
A4: HRA-MEA-BUY-TIM-2025-001 v1.0  
D4: 30 Jul 2025  
F4: Connor Atkinson

| Excel row | A Cohort | B Sites | C Observation window | D Start event | E End event | F Included cases | G Median days | H Basis |
|---|---|---|---|---|---|---|---|---|
| 7 | Baseline | Site 01–03 | 20 May–13 Jun 2025 receipts. Position at 20 Jun 14:05 BST. | Original facility receipt | Purchasing decision | `=COUNT('Request timings'!H7:H19)` | `=IF(F7=0,"",MEDIAN('Request timings'!H7:H19))` | Rows 7–19. 13 extracted, 2 excluded. Confirmed time pairs from all three sites. |
| 8 | Trial | Site 01–03 | 01–18 Jul 2025 receipts. Position at 25 Jul 16:50 BST. | Original facility receipt | Purchasing decision | `=COUNT('Request timings'!H20:H32)` | `=IF(F8=0,"",MEDIAN('Request timings'!H20:H32))` | Rows 20–32. 13 extracted, 2 excluded. Confirmed time pairs from all three sites. |

Row 6 contains the column headings. Show G7:G8 to one decimal place. The calculation uses the full elapsed value in column H of Request timings.

A9:H9: The comparison uses 11 lines in each window: three each from Sites 01 and 02 and five from Site 03. The sixth elapsed interval in each group is 120 hours for baseline and 76 hours 48 minutes for trial, displayed as 5.0 and 3.2 calendar days.

A10:H10: Withdrawn — Site median summary v0.2, 28 Jul. The old table showed 5.7 and 3.4 days by giving each site median equal weight, although Site 03 contributed five eligible lines and each of the other sites contributed three. Use the median of the pooled lines in each receipt window. The 1.8-day gap describes the two groups observed.
