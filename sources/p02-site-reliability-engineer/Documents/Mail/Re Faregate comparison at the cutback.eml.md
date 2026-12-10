---
path: Documents/Mail/Re Faregate comparison at the cutback.eml
kind: text
author: Daniel Jennings
derived_from:
---

From: Daniel Jennings <daniel@brt-booking.example>
To: Matthew Pickering <matthew@brt-booking.example>
Cc:
Date: Fri, 17 Jul 2026 14:16:00 +0100
Subject: Re: Faregate comparison at the cutback
Message-ID: <8d56e2b1-7a47-4ef6-9237-d5d7b127b9e3@brt-booking.example>
In-Reply-To: <5c938a1b-68c7-4b4b-b3b2-6840f145f1aa@brt-booking.example>
References: <5c938a1b-68c7-4b4b-b3b2-6840f145f1aa@brt-booking.example>

Hi Matthew,

Thanks for the counts and for marking up the comparison. I am withdrawing my 16 July v0.1, BRT-IR-20260716-001: assigning the whole 08:25–08:30 bucket to the old route does not give us an old-route result. Please keep that allocation only as a sensitivity check, labelled as an assumption, alongside the other boundary cases.

For the follow-up I will use the observed clock windows: 283 failures in 3,130 eligible attempts (9.04%) over [08:07, 08:29), and 29 in 1,670 (1.74%) over [08:29, 08:41), all UTC on 13 July. Together those are 312 in 4,800 (6.50%). The lower later rate does not establish the effect of the cutback.

Your distinction below is the important one: the minute extract puts the 750 attempts on either side of the clock marker, but we still cannot allocate them to routes. I will make that clear in the follow-up.

Thanks,
Daniel

On 17 July 2026 at 13:00 BST, Matthew Pickering wrote:
> The five-minute export has 750 attempts and 60 failures in [08:25, 08:30). The minute extract divides that bucket at 08:29 into 590 attempts and 53 failures before the marker and 160 attempts and 7 failures after it. That is a split by time, across routes. The retained routing summary shows both routes in the bucket but has no counts or join keys, and the extracts have no route field. We cannot recover either route's denominator from this split, so please keep the two rates labelled as clock-window rates.

Attachments: none
