---
path: Google Drive/Shared drives/Elmwood/Planning/Brookdale attendance flash.xlsx
kind: elmwood-item-alignment.xlsx
author: Heather Callahan
derived_from:
---

# Brookdale attendance flash
Sheet: Attendance flash
A2: Brookdale attendance flash
C3:D3: ELM-BSC-2024-REC-001 v0.1
G3: Heather Callahan
C4:D4: 17 Dec 2024
G4: Reading Conditions at Work

For David and Arjun's morning check. One row per participant; 1 = present, 0 = absent. This is a provisional attendance-based count, not a check of the final exercise.

A6:G6: Learner ref. | 12 Nov | 19 Nov | 26 Nov | 10 Dec | Sessions attended | Provisional status

| Row | Learner ref. | 12 Nov | 19 Nov | 26 Nov | 10 Dec | Sessions attended | Provisional status |
|---|---|---|---|---|---|---|---|
| 7 | B01 | 1 | 1 | 1 | 1 | =SUM(B7:E7) | =IF(F7>=3,"Complete","") |
| 8 | B02 | 1 | 1 | 1 | 1 | =SUM(B8:E8) | =IF(F8>=3,"Complete","") |
| 9 | B03 | 1 | 1 | 1 | 1 | =SUM(B9:E9) | =IF(F9>=3,"Complete","") |
| 10 | B04 | 1 | 1 | 1 | 1 | =SUM(B10:E10) | =IF(F10>=3,"Complete","") |
| 11 | B05 | 1 | 1 | 1 | 1 | =SUM(B11:E11) | =IF(F11>=3,"Complete","") |
| 12 | B06 | 1 | 0 | 0 | 1 | =SUM(B12:E12) | =IF(F12>=3,"Complete","") |
| 13 | B07 | 1 | 1 | 1 | 1 | =SUM(B13:E13) | =IF(F13>=3,"Complete","") |
| 14 | B08 | 1 | 1 | 1 | 1 | =SUM(B14:E14) | =IF(F14>=3,"Complete","") |
| 15 | B09 | 1 | 0 | 1 | 1 | =SUM(B15:E15) | =IF(F15>=3,"Complete","") |
| 16 | B10 | 1 | 1 | 1 | 1 | =SUM(B16:E16) | =IF(F16>=3,"Complete","") |
| 17 | B11 | 1 | 0 | 1 | 1 | =SUM(B17:E17) | =IF(F17>=3,"Complete","") |
| 18 | B12 | 1 | 1 | 1 | 1 | =SUM(B18:E18) | =IF(F18>=3,"Complete","") |
| 19 | B13 | 1 | 0 | 1 | 1 | =SUM(B19:E19) | =IF(F19>=3,"Complete","") |
| 20 | B14 | 1 | 1 | 0 | 0 | =SUM(B20:E20) | =IF(F20>=3,"Complete","") |
| 21 | B15 | 1 | 1 | 1 | 1 | =SUM(B21:E21) | =IF(F21>=3,"Complete","") |
| 22 | B16 | 1 | 0 | 1 | 1 | =SUM(B22:E22) | =IF(F22>=3,"Complete","") |
| 23 | B17 | 0 | 1 | 1 | 1 | =SUM(B23:E23) | =IF(F23>=3,"Complete","") |
| 24 | B18 | 0 | 1 | 1 | 1 | =SUM(B24:E24) | =IF(F24>=3,"Complete","") |
| 25 | B19 | 1 | 1 | 1 | 1 | =SUM(B25:E25) | =IF(F25>=3,"Complete","") |
| 26 | B20 | 0 | 1 | 1 | 1 | =SUM(B26:E26) | =IF(F26>=3,"Complete","") |
| 27 | B21 | 1 | 1 | 1 | 1 | =SUM(B27:E27) | =IF(F27>=3,"Complete","") |
| 28 | B22 | 1 | 1 | 1 | 1 | =SUM(B28:E28) | =IF(F28>=3,"Complete","") |
| 29 | B23 | 1 | 1 | 1 | 1 | =SUM(B29:E29) | =IF(F29>=3,"Complete","") |
| 30 | B24 | 0 | 1 | 1 | 1 | =SUM(B30:E30) | =IF(F30>=3,"Complete","") |
| 31 | B25 | 1 | 1 | 1 | 0 | =SUM(B31:E31) | =IF(F31>=3,"Complete","") |
| 32 | B26 | 0 | 1 | 0 | 1 | =SUM(B32:E32) | =IF(F32>=3,"Complete","") |
| 33 | B27 | 1 | 1 | 1 | 0 | =SUM(B33:E33) | =IF(F33>=3,"Complete","") |
| 34 | B28 | 1 | 1 | 1 | 1 | =SUM(B34:E34) | =IF(F34>=3,"Complete","") |
| 35 | B29 | 1 | 1 | 1 | 0 | =SUM(B35:E35) | =IF(F35>=3,"Complete","") |
| 36 | B30 | 1 | 1 | 1 | 1 | =SUM(B36:E36) | =IF(F36>=3,"Complete","") |
| 37 | B31 | 1 | 1 | 1 | 1 | =SUM(B37:E37) | =IF(F37>=3,"Complete","") |
| 38 | B32 | 1 | 0 | 1 | 0 | =SUM(B38:E38) | =IF(F38>=3,"Complete","") |

A39: Participants; B39: =COUNTA(A7:A38) (32)
A40: Three or more sessions; B40: =COUNTIF(F7:F38,">=3") (28)
A41: Two sessions; B41: =COUNTIF(F7:F38,2) (4)
A42: Provisional Complete; B42: =COUNTIF(G7:G38,"Complete") (28)

The Complete column transfers the three-or-more attendance count as a provisional figure. The final exercise has not been reconciled in this sheet.
