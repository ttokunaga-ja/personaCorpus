---
path: Documents/Accounts/JDH/Adoption/2026-09-11_Routing exceptions.xlsx
kind: halstead-adoption.xlsx
author: Divya Rao
derived_from:
---

# Sheet: Routing exceptions

A3: JDH night rehearsal — routing exceptions  
A5: As of  
C4: HBC-JDH-20260911-ADP-01 v1.0  
C5: September 11, 2026  
C6: Divya Rao | For Janet Morales and Michelle Whitaker

| Row | A: Rehearsal case | B: Candidate destination | C: Related seats | D: Excluded seats | E: Field owner | F: Observation and evidence required |
|---|---|---|---:|---:|---|---|
| 9 | Normal night handoff | Night handoff | 6 | 0 | Caleb Dunn | Sent at 4:07 PM MDT. Caleb's 4:09 PM receipt callback identified who accepted and when. Current duty held until 4:09. No destination issue. Keep these seats in the approval queue. |
| 10 | Relief-side handoff | Night Relief | 6 | 6 | Caleb Dunn | Stopped before sending. The person who would take over could not be identified. To restore, identify the next duty person and obtain that person's own acceptance. |
| 11 | Billing return at shift change | Billing Exceptions | 4 | 4 | Nora Webb | Sent at 4:18 PM MDT. The callback name and time were unconfirmed. To restore, obtain a receipt callback from the named billing recipient and record the time. |
| 12 | Night seats | | =SUM(C9:C11) | =SUM(D9:D11) | | Both unresolved destinations remain outside the switch candidates. |
| 13 | Day seats | Dispatch Handoff / Callback Desk | 24 | 0 | Janet Morales | September 8 rehearsal raised no destination issue for Dispatch (14) or Customer Care (10). |
| 14 | All additional seats | | =SUM(C12:C13) | =SUM(D12:D13) | | Reconciles to the August 26 roster. |
| 15 | Candidates awaiting approval | Day plus clear night routes | =C14-D14 | | | 24 day seats plus 6 normal night handoff seats. |

**Sources.** Seat counts come from the August 26 roster reconciliation (HBC-JDH-20260826-WRK-01 v1.0). Night observations come from Michelle's marked September 10 paper, `2026-09-10_Night observation sheet.pdf` (HBC-JDH-20260909-WRK-01 v1.0). The day result comes from HBC-JDH-20260908-WRK-01 v1.0.

**Disposition.** Current duty retained both exception cases. Route the field evidence through Janet for review before returning either destination to the candidate list. All 30 remaining candidates await JDH approval.
