---
path: Documents/Lab-meetings/2026/Sep 30 - Weekday pair results.pptx
kind: mercer-lab-meeting.pptx
author: Vanessa Nguyen
derived_from:
---

# Slide 1 — Title

Layout: Title

**Weekday pairs: independent readings and R184 results**  
MDR-STI-20260930-LM-01-R01  
September 30, 2026  
Vanessa Nguyen · Michael Serrano · Fatima Rahman · Emily Chen

Speaker notes: For the 2:00–2:45 p.m. discussion. The pairs were written outside the fixed evaluation; today we are reading their outcomes, not revising the fixed score.

# Slide 2 — From candidate pairs to comparison

Layout: Title and content

| Stage | Pairs | What happened |
|---|---:|---|
| Written | 36 | Same booking context, target and desired weekday within each pair |
| Held before prediction | 6 | Inquiry side also admits a change reading: WP-02, 11, 14, 23, 26, 35 |
| Accepted | 30 | One Reschedule and one Schedule check reading per pair |

Each change-wording group began with 12 pairs; two were held and ten accepted. Held wording was not edited back into this comparison.

Speaker notes: Fatima explains the independent reading and why each pair, rather than just one sentence, was held. Her record was closed before predictions were displayed.

# Slide 3 — Outcomes by change-side wording

Layout: Title and content

Horizontal stacked bar chart: x-axis Number of pairs, 0–10; y-axis Change-side wording. Show segment values and legend in this order: Both correct, Same label, Reversed, Other one-sided error.

| Group | Both correct | Same label | Reversed | Other one-sided error |
|---|---:|---:|---:|---:|
| Move verb (n=10 accepted pairs) | 8 | 1 | 1 | 0 |
| Replacement phrase (n=10 accepted pairs) | 6 | 3 | 1 | 0 |
| Slot instruction (n=10 accepted pairs) | 5 | 3 | 1 | 1 |

Six of 36 were excluded before prediction. Both texts were correct in 19 of 30 accepted pairs.

Speaker notes: Emily explains the comparison with the fixed July 16 R184 Top-1 output, joined on WP and A/B after correcting the initial display order. The denominators are ten accepted pairs per group. The result describes these constructed pairs, not incoming-request accuracy or fixed-evaluation F1.

# Slide 4 — Same label: which side should change?

Layout: Title and content

| Pair and side | Original text | Reference | R184 |
|---|---|---|---|
| WP-17 A | The gauge check is already booked. Could we have Monday instead? | Reschedule | Schedule check |
| WP-17 B | The gauge check is already booked. Is there an opening for it on Monday? | Schedule check | Schedule check |
| WP-21 A | We have a valve inspection on the calendar. Tuesday in place of our current slot, please. | Reschedule | Reschedule |
| WP-21 B | We have a valve inspection on the calendar. Are any Tuesday slots open for it? | Schedule check | Reschedule |

WP-17: the replacement request is missed. WP-21: the opening question is returned as a change.

Speaker notes: Seven accepted pairs received the same label on both sentences: four Schedule check and three Reschedule. Read the two examples separately: the side that must change differs.

# Slide 5 — Reversal: both sides switch

Layout: Title and content

| Pair and side | Original text | Reference | R184 |
|---|---|---|---|
| WP-28 A | We have a pump inspection booked. Could you tell me whether there is an opening for it on Friday? | Schedule check | Reschedule |
| WP-28 B | We have a pump inspection booked. Please put that visit down for Friday. | Reschedule | Schedule check |

The opening question is returned as a change; the instruction is returned as a check. Three accepted pairs were reversed. Both predictions are wrong in each reversal.

Speaker notes: Emily confirms WP-28 was rechecked against the corrected WP/A/B join. The reversal remains after the display error was fixed. The predictions do not establish the model's internal mechanism.

# Slide 6 — Separate the next changes

Layout: Two content

Left box — **Requested weekday**

- Compare including the requested weekday with omitting it.
- Keep the change-request verb, existing booking and target in place.
- Ask whether the changed booking remains identifiable.

Right box — **Change-request verb**

- Compare including the verb that requests a change with omitting it.
- Keep the requested weekday, existing booking and target in place.
- Ask whether a change is still readable or only availability remains.

Speaker notes: Discuss one factor at a time. Vanessa will develop the day-presence comparison and Emily the verb-presence comparison; Fatima will check readings before predictions. Do not force an unclear change intent into scoring. The next exercise date and number of prompts are undecided.
