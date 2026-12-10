---
path: Documents/Service-reviews/BRT Fare Payments/Shadow read review - draft.docx
kind: brt-reliability-meeting.docx
author: Daniel Jennings
derived_from:
---
# Fare Payments shadow read review

Reference: BRT-MT-20260821-001 (reserved for issue 21 Aug 2026)  
Version: 0.1 — draft, 19 Aug 2026  
Prepared by: Daniel Jennings

## Agenda

19 August 2026, 11:00 UTC. Attending: Anjali Shah, Matthew Pickering and Daniel Jennings. Review the retained displays from Matthew's 09:00–09:30 UTC read-only window and identify what can be concluded before the Operations meeting.

## Evidence reviewed

Matthew confirmed the normal pool and comparable workload, and that the comparison could neither write nor post. The existing production path remained in place. He stopped at 09:30 UTC as scheduled; no live stop signal was observed. The saved displays were compared after the window, at the 11:00 UTC review on 19 August. At that review three of 216 compared displays were flagged as different. The remaining 213 matched initially. The 216 were drawn from 2,400 eligible jobs; the other 2,184 were not compared.

### Afternoon evidence check — 19 August

Louise checked the individual observation times against the retained evidence after the review. The table records the position after that check, not a finding available at 11:00.

| Disposition | Count | Evidence |
|---|---:|---|
| Initial match | 213 | No display flag at the 11:00 review |
| Match after alignment | 2 | R-41 and R-76 match at their respective common observation times |
| Unexplained display | 1 | R-93 still differs at 09:24:00 UTC, despite aligned times |
| Total compared | 216 | Three initial flags include the two aligned matches and R-93 |

These are display comparisons, not transaction outcomes. The origin of the captured values for R-93 remains unconfirmed.

## Decisions and owners

Matthew retains the observation evidence; Daniel will carry the unexplained display and the comparison to the planned Operations meeting. The authorised window has ended. Wording of the release decision is pending Anjali's confirmation; the read-only exception does not itself lift the existing holds.
