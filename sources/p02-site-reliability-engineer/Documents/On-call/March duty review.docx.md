---
path: Documents/On-call/March duty review.docx
kind: brt-reliability-meeting.docx
author: Daniel Jennings
derived_from:
---

# March duty review

Reference: BRT-MT-20260330-001  |  Issued: 30 Mar 2026  |  Version: 1.0

Prepared by: Daniel Jennings

## Agenda

Review held on 30 March 2026 at 13:00 BST with Daniel Jennings, Andrew Cartwright and Carys Morgan. We checked the clock-change cover, the moved Fare Payments receipt check and the match between Andrew's duty record and the saved monitoring windows.

## Evidence reviewed

Andrew's rota began at 22:00 GMT on 28 March, corresponding to 28 March 22:00 UTC, and ended at 07:00 BST on 29 March, corresponding to 29 March 06:00 UTC. The elapsed cover was eight hours. Daniel accepted the watch at the latter boundary. The Bristol clock jumped from 00:59 GMT to 02:00 BST; the original pencilled 01:15 local check could not occur and was moved to 02:15 BST.

The duty entries and the retained Fare Payments monitoring export both use dated UTC cutoffs. The match key was service plus dated UTC endpoint; no conversion of the export was needed. Each five-minute window recorded five successful probes out of five scheduled.

| Service | Duty cutoff | Monitoring window end | Named receipt |
|---|---|---|---|
| Fare Payments | 29 Mar 2026 00:45 UTC | 29 Mar 2026 00:45 UTC | — |
| Fare Payments | 29 Mar 2026 01:15 UTC | 29 Mar 2026 01:15 UTC | Carys Morgan, 29 Mar 2026 01:15 UTC |
| Fare Payments | 29 Mar 2026 05:45 UTC | 29 Mar 2026 05:45 UTC | — |

Each pair differs by zero minutes. Carys's receipt of the middle check is distinct from its monitoring cutoff; Andrew retained the watch until the morning pass. The 06:00 UTC handover is a rota boundary, not a fourth cutoff in the export.

## Decisions and owners

The group closed the moved check: Carys's named receipt is recorded at 01:15 UTC on 29 March, corresponding to 02:15 BST. Daniel will file the original monitoring export with its UTC window ends unedited alongside the duty evidence. Daniel will keep paired local and UTC clock labels in the desk guidance so the rota and operational records can be read against one another.
