---
path: Documents/On-call/Overflow timings for Operations.pptx
kind: brt-reliability-briefing.pptx
author: Daniel Jennings
derived_from:
---
# Slide 1

Layout: Cover  
Title: Fare Payments overflow timings  
Management field, line 1: BRT-RB-20260115-001  
Management field, line 2: 15 January 2026 · Daniel Jennings  
Reference: BRT-RB-20260115-001

Notes: Operations, 14:00 UTC, with Anjali Shah, Matthew Pickering and Andrew Cartwright. Use the last call under the holiday booking to agree what the next duty officer should keep in the duty record.

# Slide 2

Layout: Figure  
Title: The eight minutes before capacity went active  
Reference: BRT-RB-20260115-001

Figure: Fare Payments activation timeline.png. Show a single horizontal elapsed-time axis in minutes, labelled in UTC, with these event ticks and intervals.

| Axis tick | Label |
|---|---|
| 5 Jan 2026 23:10 | Accepted |
| 5 Jan 2026 23:18 | Active |
| 5 Jan 2026 23:48 | Released |
| 6 Jan 2026 00:00 | Booking expiry |

Legend and intervals: “Waiting after acceptance — 8 min” spans 23:10–23:18. “Capacity active — 30 min” spans 23:18–23:48. Leave the final 12 minutes to expiry unfilled.

Caption: PCS-DF-20251205-001 · Fare Payments clock match

Notes: Walk through the three messages on the 5 January watch. The first confirmed that Palmer had accepted the request. Eight minutes later came the first confirmation that capacity was active. The 30-minute active interval ends with the release, twelve minutes before the booking expired.

# Slide 3

Layout: Table  
Title: Evidence for each duty record field  
Reference: BRT-RB-20260115-001

| Field | 5 January UTC | Watch extract | Palmer duty extract |
|---|---|---|---|
| Accepted | 23:10 | Request acknowledgement | REQUEST_ACCEPTED |
| Active | 23:18 | Active confirmation | CAPACITY_ACTIVE |
| Released | 23:48 | Release confirmation | CAPACITY_RELEASED |

Notes: Matthew's January overflow watch extract and Louise's Palmer duty timing extract match to the minute on all three events in Fare Payments clock match.csv. Retain the message or event reference beside its time so the next person can tell what was confirmed.

# Slide 4

Layout: Heading and body  
Title: What to keep on the next call  
Reference: BRT-RB-20260115-001

Body:

- Use the existing duty record. Keep the request and acknowledgement as separate times when they differ.
- Enter the active confirmation and release times with the message or event that establishes each one.
- Leave a missing time open and ask for a timed readback.

Notes: Ask Andrew to put this to the next duty officer. The watch sheet shows an acceptance at 23:10 and that's all you've got. What goes in Active? Leave it blank pending confirmation and keep 23:10 in Accepted. Once the 23:18 confirmation is verified, enter it in Active. The two entries then show the eight-minute wait. Ask Matthew to help trace a confirmation if it cannot be read back from the duty record.
