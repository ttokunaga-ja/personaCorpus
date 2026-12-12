---
path: Documents/Confidence-abstention/Handoff rehearsal findings.pdf
kind: tex:mercer-research-brief.cls
author: Vanessa Nguyen
derived_from:
---

# Handoff rehearsal findings

Document ID: MDR-CA-20260630-RM-01-R01  
Issued: June 30, 2026  
Author: Vanessa Nguyen  
For: Michael Serrano and Brandon Romero

## Summary

In the June 24 rehearsal, arrival, detection of a wrong route and forwarding were recorded for all 24 separately prepared cases. A matching receiver-side receipt time was observed for 18. For those 18, the time from detection to receipt ranged from four to 12 minutes, with a median of eight minutes. The other six receipt times were not observed; they are not zero and are not represented by forwarding times. This exercise does not establish a recovery time for all 24 cases or for a live intake desk.

## What was measured

Brandon and I prepared the cases separately after the June 19 discussion. The three windows covered scheduling changes, status inquiries and estimates, eight cases per window. Each case was deliberately sent to the wrong role. Brandon recorded the handoff events, and Emily checked receiver-side evidence against the same case keys. This was a laboratory rehearsal, separate from the June 8 set of 800 documents and from a future independent classification evaluation.

The agreed interval begins when the wrong route is detected and ends when the correct owner role records receipt. Arrival is retained in a separate field; forwarding is an intermediate point. Requester correction and final processing are outside the interval. The June 29 meeting recorded this agreement in MDR-CA-20260629-LR-01-R01.

## Results by window

| Window | Cases started | Forwarded | Receipt observed | Receipt unobserved | Median detection to receipt, observed cases (minutes) |
|---|---:|---:|---:|---:|---:|
| Scheduling changes | 8 | 8 | 6 | 2 | 5.5 |
| Status inquiries | 8 | 8 | 6 | 2 | 8 |
| Estimates | 8 | 8 | 6 | 2 | 9 |
| All windows | 24 | 24 | 18 | 6 | 8 |

The overall median is calculated from the 18 individual observed intervals, not from the three window medians. Their minimum is four minutes and maximum 12 minutes. The window-level values and counts are also retained in Handoff intervals by window.tsv.

A missing receipt mark means that a matching timestamp was not found by the end of the observation window. It does not tell us why the mark is missing, when receipt occurred, or whether the request had actually remained unreceived at the window's end. The observation end is not a substitute receipt timestamp or a lower bound on receipt time.

## Correction to the first summary

The June 25 draft put detection-to-receipt times for 18 cases and detection-to-forwarding times for six cases in one column, yielding a working median of six minutes. Emily's case-key reconciliation exposed the mixed endpoints. I have withdrawn the proposal to report that number as the recovery time for the 24 cases. The original draft and Emily's comments remain the record of the correction.

## Next question

Brandon will explore whether a live desk can obtain a receiver-side record with the same case key, recording role and timestamp source, and what work that would add. We need to establish what can be recorded and discuss the burden before deciding what is acceptable. The six missing marks do not measure that burden. Emily will check that the missing observations remain visible in the circulated account. No adoption or routing-setting decision follows from this rehearsal; use remains on hold.
