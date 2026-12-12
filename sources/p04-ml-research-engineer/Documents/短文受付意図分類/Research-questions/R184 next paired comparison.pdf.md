---
path: Documents/短文受付意図分類/Research-questions/R184 next paired comparison.pdf
kind: tex:mercer-research-brief.cls
author: Vanessa Nguyen
derived_from: Documents/短文受付意図分類/Research-questions/Aug 24 - Pair design - Draft.md
---

# 元の草案からの変更

- 題を「R184: next paired comparison」に変更する。
- 題の直下に次の管理欄を追加する。

  Document ID: MDR-STI-20260826-RP-01-R01  
  Issued: August 26, 2026  
  Author: Vanessa Nguyen  
  To: Emily Chen, Fatima Rahman, Michael Serrano

- 冒頭の「August 24, 2026 · for discussion with Emily」を削除し、草案の導入段落の後に次を追加する。

  “The August 20 lab decision calls for this separate comparison. The July controls remain reference Reschedule; no July message is relabeled and the fixed July evaluation and predictions remain unchanged. August is for design only: no count of new examples or measured result is reported here.”

- 「Candidate contrast」の見出しを「Writing the pair」に変更する。草案の2文とその説明は引き継ぐ。続けて次を追加する。

  “Within each newly written pair, keep the weekday and the visit target the same. One text must ask to replace the existing booking; the other must ask only whether availability exists. Change the wording carrying the request, while retaining enough context to identify the same booking. Do not treat an existing July control as the inquiry side.”

- 「Margin for Emily」で始まる段落は欄外メモから本文へ移し、冒頭の「Margin for Emily:」を削除する。省略された “How about Thursday?” の曖昧さはそのまま残す。
- 「Before looking at predictions」の段落を次に差し替える。

  “Fatima independently reads both texts before seeing the fixed R184 predictions. For each, record the booking reference, the current request and the words supporting that reading. Retain the pair only if one text clearly requests replacement and the other only asks about availability, with weekday and visit target held constant. Exclude the whole pair if the inquiry also reasonably implies a move, the replacement is unclear, or the fixed elements differ. Record the reason against the pair ID; do not retain just one member.”

- その後に次の節を追加する。

  ## Pair-level prediction record

  “For every retained pair, record the pair ID, both texts, Fatima's independent intent and evidence for each, then the fixed R184 top-1 prediction for each. Use Reschedule for the replacement reference and Schedule check for the availability-only reference. Record the two correctness flags and assign exactly one outcome using the following order:

  1. **Both correct:** replacement predicted Reschedule and inquiry predicted Schedule check.
  2. **Same label:** both predictions identical, regardless of which label they share.
  3. **Reversed:** replacement predicted Schedule check and inquiry predicted Reschedule.
  4. **Other one-sided error:** predictions differ, exactly one is correct and neither earlier category applies.
  5. **Other:** any remaining distinct-label combination, including two wrong labels that are not a reversal.

  Preserve both predicted labels in every row so the outcome can be checked. The categories are mutually exclusive; the final category prevents other two-error combinations from being silently counted as one-sided. Summaries, when results exist, use retained pairs as the denominator and report exclusions separately.”

- 最後の「Circulate the design by August 26.」を削除する。残りの文は引き継ぐ。
