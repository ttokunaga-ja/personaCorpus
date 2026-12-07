---
path: Documents/Training-comprehension/2025-09-11 First destination check.xlsx
kind: carver-field-coding.xlsx
author: Brian Chen
derived_from:
---
# First destination check

シート：Return cues  
B3：CWR-TC-20250911-DEC-01　F3：v1.0  
B4：2025-09-11　E4：Brian Chen

判定は対象設問と最初に開いた設問の一致。帰着後の成功や促し後の選び直しは初回に算入しない。

| 行 | A Scene | B Jennifer · first pass | C Brian · first pass | D Agreed destination | E First pass match | F Observation behind the call |
|---|---|---|---|---|---|---|
| 7 | TCE-01 | Match | Match | Match | =IF(B7=C7,"Agree","Review") | 受付時刻が対象。初動2を初めに開いた。 |
| 8 | TCE-02 | Match | Other question | Other question | =IF(B8=C8,"Agree","Review") | 取次ぎ1が対象、初回は対応記録3。Jenniferの仮判定は訂正後の帰着先に基づく。章名を見て自力で戻ったのはその後。 |
| 9 | TCE-03 | Match | Match | Match | =IF(B9=C9,"Agree","Review") | 対応記録3が対象で最初に同設問を開いた。 |
| 10 | TCE-04 | Match | Match | Match | =IF(B10=C10,"Agree","Review") | 旧値内線241を手掛かりに取次ぎ1を最初に開いた。 |
| 11 | TCE-05 | Other question | Other question | Other question | =IF(B11=C11,"Agree","Review") | 対応記録3が対象、初回は取次ぎ1。停止後の章名確認の促しと選び直しは初回の後。 |
| 12 | TCE-06 | Match | Match | Match | =IF(B12=C12,"Agree","Review") | 受付時刻が対象。初動2を初めに開いた。 |
| 13 | =COUNTIF(E7:E12,"Agree") | First-pass coder agreement | | | | 5 of 6; 02 requires review. |
| 14 | =COUNTIF(D7:D12,"Match") | Agreed: target question | | | | First destination only. |
| 15 | =COUNTIF(D7:D12,"Other question") | Agreed: other question | | | | Recovery is recorded separately. |

根拠：9月9・10日直後メモ、9月11日訂正経路。確定コードの件数は4と2。
