---
path: Documents/On-call/Overflow records review.docx
kind: brt-reliability-meeting.docx
author: Daniel Jennings
derived_from:
---
# Overflow records review

Reference  BRT-MT-20260115-001     |     Version  v1.0     |     Issued  15 Jan 2026  
Prepared by  Daniel Jennings

## Agenda

Operations, 15 January 2026, 14:00 UTC · upstairs meeting room, Bristol

Present: Anjali Shah, Matthew Pickering, Andrew Cartwright and Daniel Jennings.

Review the Fare Payments call under PCS-DF-20251205-001 and agree which times and supporting messages the next officer should keep in the duty record.

## Evidence reviewed

Matthew and I recovered the holiday watch entry on 6 January. We compared it with Palmer's duty extract by event and UTC date. Fare Payments clock match.csv records a difference of zero minutes for each pair. All three events below occurred on 5 January 2026.

| Event and UTC time | January overflow watch extract | Palmer duty timing extract | Decision for the duty record |
|---|---|---|---|
| Accepted, 23:10 | Palmer acknowledged the overflow request | REQUEST_ACCEPTED | Keep Palmer's acknowledgement and its time in the acceptance entry. If the outbound request has a different time, retain that separately. |
| Active, 23:18 | Palmer confirmed overflow capacity active | CAPACITY_ACTIVE | Keep the timed active confirmation as evidence of the start of active capacity. Leave Active open for readback whenever that confirmation is missing. |
| Released, 23:48 | Palmer confirmed release | CAPACITY_RELEASED | Keep the timed release confirmation as evidence of the end of active capacity. The 6 January 00:00 UTC expiry belongs with the booking. |

There were eight minutes between acceptance and active confirmation, then 30 minutes from active confirmation to release. Palmer's revised statement, PCS-US-20260108-001 v2.0, uses the 30-minute interval. We agreed to ask for a readback of any missing time and keep the field open until there is evidence for it.

## Decisions and owners

| Owner | Action | When |
|---|---|---|
| Andrew Cartwright | Check that the existing duty record holds the acceptance, active confirmation and release times with evidence. Check the request time separately when it differs from the acknowledgement. | Next applicable overflow call |
| Matthew Pickering | Help the officer trace missing confirmations and check the event time against Palmer's record before the open field is filled. | If a confirmation is missing on that call |
| Daniel Jennings | Give Finance the revised Palmer usage statement and the calculation for the 30-minute line. | 16 January 2026 |
