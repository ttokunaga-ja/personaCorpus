---
path: Documents/長文点検記録分類/Cost-discussions/Follow-up measurement questions.pdf
kind: tex:mercer-research-brief.cls
author: Vanessa Nguyen
derived_from:
---
# Follow-up measurement questions

Document ID: MDR-LDI-20260923-RM-01-R01  
Issued: September 23, 2026  
Author: Vanessa Nguyen  
To: Michael Serrano, Brandon Romero, Emily Chen and Fatima Rahman

## Purpose

For Thursday's discussion: the response-time limit and acceptable confirmation workload remain unset. The September replay identifies where delay concentrates under a specified arrival sequence and a single virtual worker; it does not decide whether the proposed route is suitable. The August 25 routing check left both response and recovery work open.

## Questions for the next comparison

| Proposed owner | Question to settle with the group | Evidence or decision needed |
|---|---|---|
| Brandon Romero | How should we revisit the concentration of arrivals and the number of workers? | Identify a defensible arrival profile and parallelism assumptions before comparing alternatives. Fixed three- and five-second occupancies are not observed service-time distributions. |
| Emily Chen and Fatima Rahman | How will the accuracy work on a separate record series remain distinct from the timing replay? | Fix the selection rule and independent series, then compare action-required misses, new misses and false alarms. The 2,400-record timing sequence is not an accuracy result. |
| Vanessa Nguyen | Where could we observe the existing human confirmation and any correction work? | Identify candidate start and end points and who can confirm that those points describe the current work; agree coverage and acceptable burden separately. |

These are proposed assignments for discussion. No response threshold or reconsideration date is assumed. This measurement question does not specify a screen for sending results to a handler or an automated handoff implementation. Continue the existing human confirmation while the use decision remains on hold.
