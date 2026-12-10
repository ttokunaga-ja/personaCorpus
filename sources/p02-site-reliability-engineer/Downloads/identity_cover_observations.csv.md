---
path: Downloads/identity_cover_observations.csv
kind: text
author: Carys Morgan
derived_from:
---
```csv
request_reference,event_timestamp_utc,event,actor,copy_recipient,observation
PI-COVER-17,2026-09-08 10:00,Request logged,Daniel Jennings,,Sign-in verification check waiting for a decision
PI-COVER-17,2026-09-08 10:02,Two-minute trigger,,,Two minutes elapsed without a decision from Emma
PI-COVER-17,2026-09-08 10:02,Ownership accepted,Andrew Cartwright,,Accepted sole decision ownership after the timeout
PI-COVER-17,2026-09-08 10:03,Decision recorded,Andrew Cartwright,,Continue the sign-in verification check
PI-COVER-17,2026-09-08 10:04,Automatic copy seen,Emma Wilkinson,Emma Wilkinson,Emma alone saw the automatic approval copy
PI-COVER-17,2026-09-08 10:07,Missing-copy check,Andrew Cartwright,,Could retrieve and read his decision entry; reported no copy received; receipt and handover closure left open
PI-COVER-18,2026-09-09 10:10,Request logged,Daniel Jennings,,Review the prepared pair of verification results
PI-COVER-18,2026-09-09 10:11,Explicit handover,Emma Wilkinson,,Emma handed the request over to Andrew
PI-COVER-18,2026-09-09 10:11,Ownership accepted,Andrew Cartwright,,Accepted sole decision ownership after Emma's handover
PI-COVER-18,2026-09-09 10:12,Decision recorded,Andrew Cartwright,,Record both verification results as reviewed
PI-COVER-18,2026-09-09 10:13,Automatic copy seen,Emma Wilkinson,Emma Wilkinson,Emma saw the automatic copy; Andrew did not receive it on that route
PI-COVER-18,2026-09-09 10:14,Manual relay,Emma Wilkinson,Andrew Cartwright,Emma relayed the same exercise copy with a witness; receipt recorded separately
PI-COVER-18,2026-09-09 10:15,Copy received and read back,Andrew Cartwright,Andrew Cartwright,Received Emma's relay and read back PI-COVER-18 and the decision to record both results as reviewed
```
