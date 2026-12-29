---
path: Documents/Reading-notes/Westbury cutoff count checks.md
kind: text
author: Daniel Jennings
derived_from:
---

# Westbury — checks before the readback

2 December 2024, 09:02 GMT

Matthew’s file has ten covered rows. I summed acceptance and pending counts separately, by UTC acceptance date. The window is the last five minutes before each eligible last scheduled departure’s own crew cutoff.

| UTC date | Accepted, (2,5] + (0,2] | Accepted together | Still unconfirmed at 120 s, (2,5] + (0,2] |
|---|---|---:|---|
| Mon 25 Nov | 15 + 10 | 25 | 1 + 1 |
| Tue 26 Nov | 14 + 8 | 22 | 1 + 0 |
| Wed 27 Nov | 20 + 11 | 31 | 1 + 2 |
| Thu 28 Nov | 16 + 11 | 27 | 1 + 1 |
| Fri 29 Nov | 18 + 11 | 29 | 2 + 1 |

All five daily acceptance totals fall inside the earlier observed range of 19–34 for the same departure scope. That range is a reason to query a conspicuously low or high total, not a quota or proof of coverage. Ask Matthew to confirm the duty-sheet scope at 09:30, including the two Thursday cutoffs listed in the extract.

Delay check, wider band first: 1 + 1 + 1 + 1 + 2 = **6**; nearer band: 1 + 0 + 2 + 1 + 1 = **5**. Total **11**. Tuesday’s nearer band had eight acceptances and full observation. Keep its zero when filtering; removing the row would make a measured zero look like a coverage gap.

Clock arithmetic against a 16:45:00 GMT cutoff (GMT and UTC agree on these dates):

- Exactly five minutes: 16:40:00 acceptance → (2,5]; check at 16:42:00.
- Exactly two minutes: 16:43:00 acceptance → (0,2] only; the check is at 16:45:00.
- Across cutoff: 16:44:20 acceptance → 40 seconds remaining, so (0,2]; read status at 16:46:20. If still unconfirmed then, count it in the original band.
- An acceptance at 16:45:00 itself has zero remaining and enters neither band.

These are clock checks. Keep the desk workbook next to the extract for the readback, with reports and bookings labelled separately.
