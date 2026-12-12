---
path: Documents/短文受付意図分類/Research-questions/Weekday pairs - Draft.docx
kind: mercer-research-note.docx
author: Vanessa Nguyen
derived_from:
---

# Weekday pairs: working draft

Document ID: MDR-STI-20260924-RM-01-R01  
Issued: September 24, 2026  
Author: Vanessa Nguyen  
To: Emily Chen

## Question

The August reading left us with a possible weekday-word explanation, not an isolated comparison. Can a fixed classifier distinguish a request to change a booking from a question about availability when both texts mention the same target and desired weekday? Write new material outside the fixed evaluation; do not relabel its existing messages.

## Working allocation

| Change-side wording | Pairs | Working description |
|---|---:|---|
| Move verb | 12 | An explicit move or switch of the existing booking |
| Replacement phrase | 12 | A replacement expressed with “instead” or an equivalent phrase |
| Slot instruction | 12 | An instruction assigning the existing visit to the desired slot |
| Total | 36 | One change and one availability question in each pair |

Keep the same booking reference and desired weekday on both sides. Vary the target, context and expression across pairs. Compare the two whole texts side by side before sending them for an independent reading.

## A question for Emily

Working pair: “Our inspection is booked. Please move it to Thursday.” / “Our inspection is booked. Would Thursday work?”

I shortened the second request to match the first. In the context of an already booked inspection, can that question be read as asking only about availability, or might it propose replacing the current slot? Please mark where the context or request makes the reading uncertain. I would rather set aside an ambiguous pair than use an assumed reference.

## Before prediction

Have Fatima record her reading and the supporting phrase for each text before we open R184 output. Keep the pair together when deciding whether it is usable. The August 26 design, MDR-STI-20260826-RP-01-R01, is the starting point for the method.
