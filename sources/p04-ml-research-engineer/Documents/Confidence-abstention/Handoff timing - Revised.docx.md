---
path: Documents/Confidence-abstention/Handoff timing - Revised.docx
kind: mercer-research-note.docx
author: Vanessa Nguyen
modified_by: Vanessa Nguyen
created: 2026-06-25 10:26
derived_from: Documents/Confidence-abstention/Handoff timing - Draft.docx
---

Revise the June 25 draft as follows. Retain the author in its management field.

Replace the title with “Handoff timing — revised internal record”. Change Document ID to MDR-CA-20260625-RM-01-R02 and Issued to June 30, 2026.

Replace the entire “Working summary” section with:

## Receipt intervals and unobserved cases

The June 24 room exercise used 24 separately prepared short requests in three windows. Arrival, detection and forwarding were recorded for all 24. A same-key receipt mark was found for 18; detection to receipt for those 18 ranged from 4 to 12 minutes, with a median of 8 minutes. The other six receipt times were not observed. These results do not establish a recovery time for all 24 cases or for a live desk.

| Window | Started | Forwarded | Receipt observed | Receipt not observed | Median detection to receipt, observed cases only (min) |
|---|---:|---:|---:|---:|---:|
| Schedule | 8 | 8 | 6 | 2 | 5.5 |
| Status | 8 | 8 | 6 | 2 | 8 |
| Estimate | 8 | 8 | 6 | 2 | 9 |
| All windows | 24 | 24 | 18 | 6 | 8 |

The last median combines the 18 observed receipts, not 24 completed intervals. At the June 29 meeting Michael agreed to use detection as the start and the correct role's receipt mark as the end; arrival remains context and forwarding an intermediate point. Requester correction and final processing are outside the interval. See minutes MDR-CA-20260629-LR-01-R01.

Replace the entire “Where the times came from” section with:

## Reading the evidence

| Point | Record to consult | Meaning |
|---|---|---|
| Arrival | Vanessa's progress record, matched by case key to Brandon's worksheet MDR-CA-20260624-AW-01-R01 | Context before detection, not the interval start |
| Detection | Brandon's worksheet | Time the misroute was noticed; interval start |
| Forwarding | Sender's copy and Brandon's worksheet | Intermediate transfer; evidence of sending, not receipt |
| Receipt | Emily's same-key receiver-mark reconciliation | Endpoint only where a receiver mark and time are present |
| Observation end | Window close in Emily's reconciliation | A recorded observation boundary, not a receipt time or a lower bound on receipt time |

Match the case key across the progress record, worksheet and receipt reconciliation before calculating an interval. For RH-01, arrival was 09:10, detection 09:12, forwarding 09:15 and the same-key receipt mark 09:17: detection to receipt is 5 minutes. RH-02 arrived at 09:18, was detected at 09:21 and forwarded at 09:25; no same-key receipt mark was found by the 10:20 observation end. Four minutes is its detection-to-forwarding interval, not its receipt interval. All times are June 24, PDT.

Replace the entire “Case-level working column” section and its following paragraph with:

## Correction to the first pass

The June 25 working column substituted the sender's forwarding time for the missing receipt time in RH-02, RH-07, RH-10, RH-15, RH-18 and RH-23. Combining those six forwarding intervals with 18 receipt intervals produced the 6-minute working median. Emily's read-through showed that the column mixed endpoints; I am withdrawing that 24-case value and the proposal to report it as recovery time.

For example, RH-15 was detected at 11:32 and forwarded at 11:37; the receiver reconciliation has no same-key receipt time by the 11:50 observation end. The five minutes describes forwarding only. The six blank receipt times, and both arrival-to-receipt and detection-to-receipt intervals derived from them, remain blank. A missing mark does not tell us whether or when the correct role received the request. The observation ends were 10:20, 11:50 and 14:20 for the schedule, status and estimate windows respectively.

Use Handoff observations.csv for the case-level times and Handoff intervals by window.tsv for the observed-only summaries. Brandon will examine how receipt evidence could be collected at a live desk and the associated work; Emily will check the presentation of unobserved cases. The exercise does not settle either the live-desk recording method or the adoption decision.
