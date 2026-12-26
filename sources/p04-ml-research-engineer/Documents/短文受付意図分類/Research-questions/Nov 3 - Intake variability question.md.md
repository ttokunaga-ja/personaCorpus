---
path: Documents/短文受付意図分類/Research-questions/Nov 3 - Intake variability question.md
kind: text
author: Vanessa Nguyen
derived_from:
---

# Intake variability question

November 3, 2025

Fatima — I would like to separate the variation due to which intake cases are represented from changes to the classifier. Keep the April evaluation partition, reference labels and saved predictions fixed: for the 935 evaluation messages, how much does twelve-class macro-F1 move when we redraw the mix of intake cases?

Before choosing the draw, I will ask Joshua how follow-ups are linked to the same case and how their receipt order is established. Then we can compare drawing individual messages with drawing cases and carrying their messages together. Neither exercise requires a new split or retraining.

Margin: the April report's 0.832 describes the original fixed evaluation set. It is a reference point for that set, not a result of the proposed redraw.
