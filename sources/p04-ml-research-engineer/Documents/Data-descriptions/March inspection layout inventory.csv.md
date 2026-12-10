---
path: Documents/Data-descriptions/March inspection layout inventory.csv
kind: text
author: Joshua Ramirez
derived_from:
---
# March inspection layout inventory

For Emily: one row per form. The CSV contains only the following five columns; no title, totals, extracts or decisions are rows in the file.

| Column | Value |
|---|---|
| Form ID | PR-001 through PR-300, inclusive, one per row in numeric order |
| Layout | PR-001–PR-120: Single column; PR-121–PR-220: Continuation panel; PR-221–PR-300: With exhibits |
| Pages | 2 for PR-001–PR-080 and PR-121–PR-180; 3 for all other forms. Page count includes any signature page after the boundary. |
| Boundary | 1–2 for PR-001–PR-120 and PR-121–PR-220; 2–3 for PR-221–PR-300 |
| Source bundle | PR-001–PR-060: A; PR-061–PR-120: B; PR-121–PR-170: C; PR-171–PR-220: D; PR-221–PR-260: E; PR-261–PR-300: F |

Ten rows of the file:

| Form ID | Layout | Pages | Boundary | Source bundle |
|---|---|---:|---|---|
| PR-001 | Single column | 2 | 1–2 | A |
| PR-060 | Single column | 2 | 1–2 | A |
| PR-068 | Single column | 2 | 1–2 | B |
| PR-074 | Single column | 2 | 1–2 | B |
| PR-120 | Single column | 3 | 1–2 | B |
| PR-121 | Continuation panel | 2 | 1–2 | C |
| PR-186 | Continuation panel | 3 | 1–2 | D |
| PR-220 | Continuation panel | 3 | 1–2 | D |
| PR-221 | With exhibits | 3 | 2–3 | E |
| PR-264 | With exhibits | 3 | 2–3 | F |

Check outside the CSV: 120 + 100 + 80 = 300 distinct form IDs. A boundary identifies consecutive pages of the same form; pages after it remain part of the page count.
