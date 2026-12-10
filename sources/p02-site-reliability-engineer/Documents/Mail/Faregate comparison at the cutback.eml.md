---
path: Documents/Mail/Faregate comparison at the cutback.eml
kind: text
author: Matthew Pickering
derived_from:
---

From: Matthew Pickering <matthew@brt-booking.example>
To: Daniel Jennings <daniel@brt-booking.example>
Cc:
Date: Fri, 17 Jul 2026 13:00:00 +0100
Subject: Faregate comparison at the cutback
Message-ID: <5c938a1b-68c7-4b4b-b3b2-6840f145f1aa@brt-booking.example>

Hi Daniel,

As read back at 12:00 UTC, the 13 July attempt-start windows give us:

- 08:07–08:29 UTC, 22 minutes before cutback: 283 failures in 3,130 eligible attempts, or 9.04%.
- 08:29–08:41 UTC, 12 minutes from cutback to observed recovery: 29 failures in 1,670 eligible attempts, or 1.74%.
- Together: 312 failures in 4,800 eligible attempts, or 6.50%.

Each interval includes its start and excludes its end. The 08:41–08:56 watch is outside this comparison. The two counts use the same eligibility rule, with failures matched to the eligible attempts and assigned by attempt start.

The five-minute export has 750 attempts and 60 failures in [08:25, 08:30). The minute extract divides that bucket at 08:29 into 590 attempts and 53 failures before the marker and 160 attempts and 7 failures after it. That is a split by time, across routes. The retained routing summary shows both routes in the bucket but has no counts or join keys, and the extracts have no route field. We cannot recover either route's denominator from this split, so please keep the two rates labelled as clock-window rates.

I've attached both extracts so you can follow the boundary and the reconciliation to the incident total. The lower later rate alone does not tell us what the cutback caused.

Thanks,
Matthew

Attachments:
- faregate_incident_windows.csv — Downloads/faregate_incident_windows.csv
- faregate_cutback_minutes.csv — Downloads/faregate_cutback_minutes.csv
