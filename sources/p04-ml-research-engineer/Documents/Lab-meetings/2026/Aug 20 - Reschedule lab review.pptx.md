---
path: Documents/Lab-meetings/2026/Aug 20 - Reschedule lab review.pptx
kind: mercer-lab-meeting.pptx
author: Vanessa Nguyen
derived_from:
---

## Slide 1 — Reschedule: reading the R184 misses

Layout: Cover

Reschedule: reading the R184 misses

Document ID MDR-STI-20260820-LM-01-R01 | Issued August 20, 2026 | Author Vanessa Nguyen

Speaker notes: Internal lab review with Michael, Fatima and Emily. We are looking at the July fixed predictions, followed by an August reading of selected messages. The reading does not revise the July scores.

## Slide 2 — Start with the fixed references

Layout: Heading and Body

- July evaluation: 1,200 messages; one top-1 prediction per message in each fixed run.
- Select the 100 messages whose reference is Reschedule, then join both saved predictions to each message by scoring ID.
- R173 uses word frequencies; R184 adds character 3–5 grams. Both use the same July evaluation messages.
- Selecting predictions labelled Reschedule instead would also pull other references and miss the false negatives we want to read.

Speaker notes: Fatima and I joined from the reference side, one message at a time. The reference, saved predictions and July scoring remain fixed; the reading IDs were assigned after the join.

## Slide 3 — One reference set, four outcomes

Layout: Figure

Image: Pictures/Charts/Reschedule overlap on July references.png

Caption: Fixed July reference Reschedule messages, n = 100. Both correct 75; R173 only missed 5; R184 only missed 16; both missed 4. R173 misses 9; R184 misses 20.

Speaker notes: Sixteen messages became misses and five were resolved. Correctness therefore changed for 21 messages; the net increase in false negatives is 11, not 11 changed messages. Four remained misses in both runs, even where their predicted labels differ. This August overlap is for internal use; do not add it to or distribute it with the July oral presentation materials.

## Slide 4 — What we chose to read

Layout: Heading and Body

- Read all 25 messages missed by at least one run: 16 R184 only, 5 R173 only and 4 both.
- Select 12 distinct comparisons from the 75 correct in both runs, close in booking target, date-expression role and wording.
- Pair those 12 controls with 6 R184-only misses, 3 R173-only misses and 3 missed by both. Read the remaining 13 misses too.
- Total read: 37 messages. The other 63 correct in both were not read in this exercise.

Speaker notes: Emily joined Fatima and me in reading the booking reference, requested destination and replacement language separately. These controls were deliberately selected for diagnosis; the 37 are not a prevalence sample.

## Slide 5 — Same Thursday, different prediction

Layout: Two Columns

Left — RD-27 · R184 miss

“The lift inspection is booked for Tuesday. Could we make that Thursday instead?”

R173: Reschedule · R184: Schedule check

“That” refers to the booked inspection; “instead” requests a replacement.

Right — RD-46 · Correct in both

“Could you move the lift inspection from Tuesday to Thursday?”

R173: Reschedule · R184: Reschedule

“Move” explicitly replaces the Tuesday slot with Thursday.

Speaker notes: Both references are Reschedule. Thursday is the requested destination in both; RD-46 is the selected control, and RD-27 is the R184-only miss. A question-shaped sentence can still request a move when read with its booking reference. This comparison does not identify a causal feature.

## Slide 6 — A replacement without a weekday

Layout: Two Columns

Left — RD-58 · R184 miss

“Could you give me the next open slot instead of my current booking?”

R173: Reschedule · R184: Schedule check

“Instead of my current booking” identifies the existing reservation and asks to replace it.

Right — RD-64 · Correct in both

“Could you move my current booking to the next open slot?”

R173: Reschedule · R184: Reschedule

“Move” expresses the same replacement directly.

Speaker notes: Both references are Reschedule, and neither names a weekday or a specific old or new time. RD-58 is the R184-only miss; RD-64 is its selected control, correct under both runs. Neither message is an availability-only inquiry. Together with the Thursday pair, this makes my weekday-only explanation inadequate.

## Slide 7 — Withdraw the weekday-only explanation

Layout: Heading and Body

- Withdraw the August 6 claim that weekday words alone explain the increase in misses.
- A weekday can mark a destination in both a miss and a correct prediction; a new miss can also contain no weekday.
- The examples are selected diagnostic readings, not estimates of population frequency.
- The added character n-grams are a candidate difference between runs; these readings do not establish an effect of a feature or weight.

Speaker notes: Emily's review helped separate the role of a date expression from the current request. We have not changed any labels or predictions, and cannot infer why a particular model weight produced an error from these pairs.

## Slide 8 — Next comparison: change the request

Layout: Two Columns

Left — Hold constant

- Same weekday and visit target within each newly written pair.
- One message clearly requests replacing the existing booking.
- Its partner asks only about availability.

Right — Check before prediction

- Vanessa and Emily prepare the pairs outside the July evaluation set.
- Fatima checks the intended request in both messages before predictions are opened.
- Exclude a pair if the inquiry can also reasonably be read as a move; compare outcomes by pair.

Speaker notes: This is the proposed next question for discussion, not a result. Existing July pairs both have Reschedule references; a newly written availability inquiry is a different kind of comparison. The July fixed results and the permission for the oral presentation stay as they were.
