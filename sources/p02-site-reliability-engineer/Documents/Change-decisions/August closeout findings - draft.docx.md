---
path: Documents/Change-decisions/August closeout findings - draft.docx
kind: brt-reliability-meeting.docx
author: Daniel Jennings
derived_from:
---
# August closeout findings

Document: BRT-MT-20250902-001  
Version: 0.1 — draft for Matthew's markup  
Issued: 2 Sep 2025  
Recorded by: Daniel Jennings  
To: Matthew Pickering, before Anjali Shah's review

## Agenda

Review the first Fare Payments closeout spot check under the 9 July guidance. The register slice covers changes marked Complete from 10 July through 22 August 2025. Six changes were selected; the deferred and withdrawn entries were excluded. For each selected change we looked for a timed fallback confirmation, a timed first watched checkout result, and a named, timed second-engineer readback.

## Evidence reviewed

Five of six changes have all three checks supported at the time of change: 15 of 18 individual checks. The workbook separates the original night checks from later observations. A Complete status alone does not establish the checks.

| Finding | Evidence and assessment | Follow-up |
|---|---|---|
| Five changes | CHG-4172, CHG-4211, CHG-4263, CHG-4304 and CHG-4412 each have timed fallback and accepted checkout entries and a named, timed readback confirming both. | Retain the entry references with the workbook. |
| CHG-4368 | Rollout ended 20 August at 20:42 UTC and the register was marked Complete at 20:49 UTC. The three night records have not been located; the night outcome remains pending. | Verified at 07:12. Daniel also made a later controlled service check. Continue searching for the original night evidence. |
| Duty handover trial | On 29 August Carys could not identify an owner or exact time from the first line; on the second pass she read back Daniel, the three missing records and 5 September 09:45 UTC. | Decide how duty ownership and receipt should be worded. |

## Decisions and owners

For Matthew's review: is the distinction between later confirmation and the outstanding night evidence clear enough? The wording for duty ownership and acknowledgement is open for decision. Daniel will check the original evidence again at 09:45 UTC on 5 September; this draft does not close the night outcome.
