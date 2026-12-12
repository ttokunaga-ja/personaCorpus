---
path: Documents/短文受付意図分類/Error-readings/R184 Reschedule paired readings.pdf
kind: tex:mercer-research-brief.cls
author: Vanessa Nguyen
derived_from:
---

# R184 Reschedule: paired readings

Document ID: MDR-STI-20260818-RM-01-R01  
Issued: August 18, 2026  
Author: Vanessa Nguyen  
To: Fatima Rahman, Emily Chen, Michael Serrano

## Purpose and selection

We read all 25 July reference Reschedule messages missed by at least one of the two fixed runs, and selected 12 of the 75 correct under both as close comparisons. The pairs below match 12 of those 25 misses with those 12 selected messages. Six focal messages were missed only by R184, three only by R173, and three by both. Every message in every pair has reference Reschedule. These are selected diagnostic readings, not a sample for estimating prevalence or the causal effect of features. R173 missed 9 of the 100 references and R184 missed 20; the 16 new and 5 resolved misses are 21 changes in correctness, with a net increase of 11.

Each line gives the short text, the R173 / R184 top-1 predictions, the reference to the existing booking, and the requested destination. The excerpts retain the words needed to read the request.

## R184 miss only, paired with correct under both

### 1. Boiler inspection
- RD-11 — “The boiler inspection is booked for Friday. Could we make it Monday instead?” R173: Reschedule; R184: Schedule check. Booking: “the boiler inspection is booked for Friday”; destination: “Monday instead”.
- RD-17 — “Please move the Friday boiler inspection to Monday.” R173: Reschedule; R184: Reschedule. Booking: “the Friday boiler inspection”; destination: “to Monday”.

### 2. Lift inspection
- RD-27 — “The lift inspection is booked for Tuesday. Could we make that Thursday instead?” R173: Reschedule; R184: Schedule check. Booking: “the lift inspection is booked for Tuesday”, picked up by “that”; destination: “Thursday instead”.
- RD-46 — “Could you move the lift inspection from Tuesday to Thursday?” R173: Reschedule; R184: Reschedule. Booking: “the lift inspection from Tuesday”; destination: “to Thursday”.

Both request Thursday for the lift inspection. RD-27 could look like a question about Thursday if “that” and “instead” are detached from the booked Tuesday visit. Read together, they request replacement; RD-46 states the move directly. Thursday has the same destination role in both, but R184 differs.

### 3. Maintenance visit
- RD-35 — “Cancel the Tuesday maintenance visit and book it for Wednesday instead.” R173: Reschedule; R184: Cancel request. Booking: “the Tuesday maintenance visit”; destination: “for Wednesday instead”.
- RD-59 — “Move the Tuesday maintenance visit to Wednesday and cancel the old slot.” R173: Reschedule; R184: Reschedule. Booking: “the Tuesday maintenance visit”; destination: “to Wednesday”.

### 4. Service visit
- RD-51 — “Is the service visit still on Tuesday? Please move that booking to Friday.” R173: Reschedule; R184: Job status. Booking: “the service visit still on Tuesday” and “that booking”; destination: “to Friday”.
- RD-73 — “The service visit is on Tuesday. Please move the booking to Friday.” R173: Reschedule; R184: Reschedule. Booking: “the service visit is on Tuesday”; destination: “to Friday”.

### 5. Next open slot
- RD-58 — “Could you give me the next open slot instead of my current booking?” R173: Reschedule; R184: Schedule check. Booking: “my current booking”; destination: “the next open slot”.
- RD-64 — “Could you move my current booking to the next open slot?” R173: Reschedule; R184: Reschedule. Booking: “my current booking”; destination: “to the next open slot”.

Neither names a weekday or a specific old or new time. RD-58 might initially resemble an availability inquiry, but “instead of my current booking” makes the next opening a replacement. RD-64 makes the move explicit. Neither is an availability-only example.

### 6. Repair appointment
- RD-76 — “Please cancel the Thursday repair appointment and put it on Monday instead.” R173: Reschedule; R184: Cancel request. Booking: “the Thursday repair appointment”; destination: “on Monday instead”.
- RD-89 — “Please move the Thursday repair appointment to Monday and release Thursday.” R173: Reschedule; R184: Reschedule. Booking: “the Thursday repair appointment”; destination: “to Monday”.

## R173 miss only, paired with correct under both

### 7. Inspection
- RD-08 — “The inspection is booked for Monday. Could you switch it to Tuesday?” R173: Schedule check; R184: Reschedule. Booking: “the inspection is booked for Monday”; destination: “to Tuesday”.
- RD-21 — “Could you move the Monday inspection to Tuesday?” R173: Reschedule; R184: Reschedule. Booking: “the Monday inspection”; destination: “to Tuesday”.

### 8. Meter visit
- RD-32 — “The meter visit is set for Wednesday. Please switch it to Monday.” R173: Schedule check; R184: Reschedule. Booking: “the meter visit is set for Wednesday”; destination: “to Monday”.
- RD-54 — “Please move our Wednesday meter visit to Monday.” R173: Reschedule; R184: Reschedule. Booking: “our Wednesday meter visit”; destination: “to Monday”.

### 9. Inspection and old slot
- RD-43 — “Please cancel the Friday inspection and rebook it for Tuesday.” R173: Cancel request; R184: Reschedule. Booking: “the Friday inspection”; destination: “for Tuesday”.
- RD-61 — “Please move the Friday inspection to Tuesday and cancel the Friday slot.” R173: Reschedule; R184: Reschedule. Booking: “the Friday inspection”; destination: “to Tuesday”.

## Both miss, paired with correct under both

### 10. Service visit
- RD-04 — “My service visit is booked for Monday. Can that be Tuesday instead?” R173: Schedule check; R184: Schedule check. Booking: “my service visit is booked for Monday”; destination: “Tuesday instead”.
- RD-05 — “Can you move my Monday service visit to Tuesday instead?” R173: Reschedule; R184: Reschedule. Booking: “my Monday service visit”; destination: “to Tuesday instead”.

### 11. Repair visit
- RD-38 — “Is the repair visit still booked for Wednesday? Move it to Friday please.” R173: Job status; R184: Job status. Booking: “the repair visit still booked for Wednesday”; destination: “to Friday”.
- RD-65 — “The repair visit is booked for Wednesday; please move it to Friday.” R173: Reschedule; R184: Reschedule. Booking: “the repair visit is booked for Wednesday”; destination: “to Friday”.

### 12. Same visit and release of old slot
- RD-81 — “Please cancel the old slot and put the same visit down for Friday.” R173: Cancel request; R184: Schedule check. Booking: “the old slot” and “the same visit”; destination: “for Friday”.
- RD-71 — “Please move the booked visit to Friday and release the old slot.” R173: Reschedule; R184: Reschedule. Booking: “the booked visit” and “the old slot”; destination: “to Friday”.

The first clause of RD-81 alone looks like cancellation. Its second clause puts the same visit on Friday, making cancellation part of the move. RD-71 gives the same relationship in the opposite order. Neither states the old day.

## Reading boundary

An observation that a selected Reschedule message looks like an inquiry is not an example whose intended request is solely an inquiry. A later test of that boundary needs separately written availability-only messages, with the intended request checked independently. These selected pairs cannot establish how often such wording occurs in the population or which feature caused a prediction.
