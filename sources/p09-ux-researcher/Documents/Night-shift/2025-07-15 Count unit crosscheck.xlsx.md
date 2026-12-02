---
path: Documents/Night-shift/2025-07-15 Count unit crosscheck.xlsx
kind: carver-count-unit-crosscheck.xlsx
author: Jennifer Salazar
derived_from:
---
# Count unit crosscheck

CWR-NS-20250715-DEC-01 v1.0 | July 15, 2025 | Jennifer Salazar | With Brian Chen

## Sheet: Count unit crosscheck

6行目の列見出しと7〜11行の全値。空欄は空セル。

| 行 | A Case | B Sealed boxes | C Each per box | D Loose each | E Subtotal each | F Evidence / distinction |
|---|---|---:|---:|---:|---|---|
| 7 | H1 | 0 |  | 17 | =IF(OR(B7="",D7=""),"",IF(B7=0,D7,IF(OR(C7="",C7<=0),"",B7*C7+D7))) | Field: 17 each handed on paper and read back in the same unit. |
| 8 | H2 | 3 | 12 | 0 | =IF(OR(B8="",D8=""),"",IF(B8=0,D8,IF(OR(C8="",C8<=0),"",B8*C8+D8))) | Field: card checked; initial 3 each readback corrected before Save. |
| 9 | H3 | 2 | 8 | 0 | =IF(OR(B9="",D9=""),"",IF(B9=0,D9,IF(OR(C9="",C9<=0),"",B9*C9+D9))) | Field: giver pointed to card; receiver read back 16 each. Boxes sealed. |
| 10 | Mixed | 2 | 8 | 5 | =IF(OR(B10="",D10=""),"",IF(B10=0,D10,IF(OR(C10="",C10<=0),"",B10*C10+D10))) | Desk walkthrough: 5 counted loose from an opened box; Brian corrected 16 to 21. |
| 11 | Unreadable card | 2 |  | 0 | =IF(OR(B11="",D11=""),"",IF(B11=0,D11,IF(OR(C11="",C11<=0),"",B11*C11+D11))) | Desk walkthrough: card unreadable; hold subtotal until pack size is confirmed. |

式の結果は順に17、36、16、21、空欄。各行は引渡し時点のみ。棚をまたぐ合計や棚全体のSave値は置かない。
