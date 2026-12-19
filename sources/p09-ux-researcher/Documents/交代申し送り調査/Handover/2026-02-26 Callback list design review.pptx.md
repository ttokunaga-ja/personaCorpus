---
path: Documents/交代申し送り調査/Handover/2026-02-26 Callback list design review.pptx
kind: carver-field-brief.pptx
author: Jeremy Sutton
derived_from:
---

## Slide 1 — Cover

Title: Callback list design review  
Subtitle: CWR-HO-20260226-BRF-01 · v0.1 · 26 February 2026 · Jeremy Sutton  
For Patrick Delgado and Jennifer Salazar

Speaker notes: I brought the phone-badge sketch and a paper walkthrough of the same empty-cart row. I’d like to check where a reader expects the row to go when a call comes in and when the answer is checked.

## Slide 2 — Two columns

Title: Give receipt and confirmation separate cues

Left — February 23 sketch, set aside  
Row: 空台車の返却 ｜ ☎ 電話あり ｜ ✓ 完了  
Callout at the right-hand check: “Looks ready to close as soon as the call comes in.”  
The requester may still be waiting to hear how many carts to return.

Right — February 25 paper proposal  
Row: 空台車の返却 ｜ 受電済み・要旨未確認 ｜ 詳細を開く  
Callout at the status: “The call is in. The answer still needs checking.”  
The row stays in 未確認一覧. The receiver checks the requester’s read-back before the row moves to 確認済み.

Speaker notes: On the first sketch, point to the check immediately beside the phone badge. In the empty-cart observation, the receiver had the quantity and timing on paper, and only news of the call reached the requester. Ask Jennifer to read the two status cues aloud in order and point to the row after each.

## Slide 3 — Diagram

Title: Opening and closing the list keeps the row in place

Diagram (left): Start with a box labelled “一覧を開く” showing “未確認 1件” and “空台車の返却 ｜ 受電済み・要旨未確認”. An arrow labelled “一覧を閉じる” leads to “一覧を閉じた状態 ｜ 未確認 1件”. A return arrow labelled “もう一度開く” leads back to the same row and count. Draw a separate arrow from the open-list row to a box labelled “確認済み ｜ 空台車の返却” with “未確認 0件” beneath it. Label this separate arrow “事項と要旨を読み返し、受電側が一致を確認”.

Explanation (right):

- Open, close, reopen: the same row is still open, with one item to check.
- On a matched read-back, move the row to 確認済み and decrement the count once.
- Follow the one empty-cart row through the paper proposal: 1 → 1 → 0.

Speaker notes: Start at 返答待ち with one open item, then tell the reviewer the call has come in. Use the diagram from that point. After reopening, have them locate the same row. Read-back and receiver confirmation are the only steps here that move it.

## Slide 4 — Heading and text

Title: What to try on paper

- Reopen the list and point to the waiting row and its count.
- Read the cart quantity and return timing back to the person who took the call.
- Try an incomplete read-back and ask where the row belongs.

Speaker notes: On the narrow paper layout, start with the read-back “空台車を4台戻す”. Four is right and the inspection timing is still missing. The receiver should ask for the timing, leave the row at 受電済み・要旨未確認 and keep the count at one. Then read back the item and the full answer, “空台車を検品前に4台戻す”, and have the receiver check it against the reply. Ask Patrick and Jennifer whether both steps are legible on the paper layout. Keep the review to the wording, row location and count. Implementation and rollout remain open.
