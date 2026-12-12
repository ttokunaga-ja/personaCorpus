---
path: Documents/短文受付意図分類/Research-questions/Aug 19 - R184 hypothesis review.docx
kind: mercer-research-note.docx
author: Vanessa Nguyen
derived_from:
---

# R184: hypothesis review

Document ID: MDR-STI-20260819-RM-01-R01  
Issued: August 19, 2026  
Author: Vanessa Nguyen  
To: Michael Serrano

## Decision requested

I am withdrawing the working explanation that weekday words alone account for the increase in Reschedule misses. Please use the narrower question below for the internal lab discussion, not the wording in my August 6 draft.

## What the readings show

The fixed July reference contains 100 Reschedule messages. R173 missed 9 and R184 missed 20. The August join separates 16 new misses from 5 resolved misses: 21 messages changed correctness and the net increase is 11. Four were missed by both. These are the same saved predictions, not a new evaluation.

RD-27 and RD-46 both name Thursday as the requested destination for the same kind of lift inspection. R184 misses the first and gets the second: “make that Thursday instead” refers to the booked Tuesday visit, while “move ... from Tuesday to Thursday” states the move directly. RD-58 contains no weekday, yet is a new R184 miss; “instead of my current booking” still asks to replace the existing booking. Emily's reading makes the weekday-only explanation untenable as a complete account.

These are selected diagnostic comparisons. Both members of each existing pair have reference Reschedule; none is an availability-only control. We cannot infer population frequency or identify the effect of individual model weights from these choices. R184 adds character 3–5 grams to word frequencies, but we have not established that a particular feature or weight caused an error.

## Question to retain

With the weekday and visit target held constant, can the model distinguish words requesting replacement of an existing slot from words asking only about availability? A future comparison needs newly written, clearly distinct requests; an availability inquiry is not one of the selected July controls. Confirm the intended reading before opening predictions, and exclude a pair if its inquiry can reasonably be read as a move.

The July evaluation values, reference labels and saved predictions remain fixed. The August examples and overlap are internal; the authorization for the July oral presentation is unchanged.
