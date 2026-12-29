# Daniel Jennings — shared facts

## Faregate payment interruption (INC-260713), 13 July 2026

- BRT Fare Payments, Faregate checkout path. File times are BST (UTC+01:00); incident evidence is UTC. The dashboard observation at 09:07 BST converts to 08:07 UTC, the first confirmed affected attempt. The on-call page arrived at 08:12 UTC and supplied the provisional onset.
- Matthew paused the staged rollout and returned traffic to the last stable route at 08:29 UTC. Recovery was observed at 08:41 UTC (34 minutes after onset); the follow-up watch passed at 08:56 UTC. Cause and causal attribution to the intervention remain open.
- The 08:41–08:56 UTC watch counted 740, 820 and 900 eligible attempts in successive five-minute windows, with zero repeat incident failures (2,460 attempts total).
- Initial internal update at 08:18 UTC gave about 380 failure indications, rounded from 384. Reconciled at 10:20 UTC: 312 eligible failed attempts + 48 duplicate indications from retries within those same attempts + 24 ineligible diagnostic indications = 384. The 312 were among 4,800 eligible Faregate checkout attempts in [08:07, 08:41) UTC.
- The 312 is the service-wide incident checkout-attempt count, not a people count or a Westbury-only count. Four hourly Faregate buckets starting 07:00 through 10:00 UTC have eligible totals 7,960 / 8,640 / 9,100 / 8,800 and confirmed incident failures 0 / 312 / 0 / 0.
- Evidence readback on July 13 at 10:20 UTC: Daniel Jennings, Matthew Pickering and Claire Hutchinson. Matthew owns the impact reconciliation, Daniel the budget calculation, Claire the customer wording. Matthew's cause-evidence comparison is due July 17 at 12:00 UTC.

## July Fare Payments budget and change freeze

- BRT-EB-20260713-001 (Daniel, July 13) applies the 99.9% target to eligible Fare Payments attempts, July 1 00:00 through July 13 11:00 UTC, end exclusive. July 1–12: 1,200,000 eligible and 908 failed. July 13 through cutoff: 50,000 eligible and 312 failed.
- At the cutoff 1,250,000 attempts allow 1,250 failures. Of those, 1,220 were used and 30 remained, so the remaining allowance was 2.4%.
- BRT-CD-20260713-001, issued July 13 at 12:10 UTC by Anjali Shah, continues the existing normal production change freeze for BRT Fare Payments on the strength of BRT-EB-20260713-001. Hold the next Faregate rollout tranche and the routine payment reconciliation release.
- Non-production investigation may continue. Urgent production mitigation requires a separately recorded Operations approval. July 14 10:00 UTC queue checkpoint (Anjali, Daniel and Matthew): both items remain held, with no newly reconciled budget balance or automatic release.

## Faregate internal update and incident review

- “Faregate checkout: initial estimate” thread, July 13: (1) Daniel → Matthew, Claire and Anjali at 08:18 UTC (09:18 BST), with another internal update promised by 09:15 UTC; (2) Matthew → Daniel, Claire and Anjali at 09:10 UTC (10:10 BST), “Re: Faregate checkout: initial estimate”.
- BRT-IR-20260714-001 is Daniel's July 14 incident review reference, distinct from INC-260713. Working v0.1 saved July 13 15:42 UTC, Matthew's marked v0.1 returned July 14 08:35 UTC, and issued v1.0 released July 14 13:30 UTC. The first two copies are unissued.

## Westbury desk guidance after Faregate recovery

- “Westbury desk wording for pending receipts” thread, July 13: (1) Stephen Cartledge → Claire Hutchinson, Cc Daniel, at 13:02 UTC (14:02 BST); (2) Claire → Stephen, Cc Daniel, at 14:15 UTC (15:15 BST), “Re: Westbury desk wording for pending receipts”.
- Claire's BRT-CU-20260713-001, issued July 13 at 14:05 UTC, is sent as Faregate recovery and change freeze.pdf with her reply. Desk guidance is to check the booking and payment outcome or contact Support before asking for a second payment.

## Fare Payments peak capacity review, 28 April 2025

- Common reference is 1,000 eligible Fare Payments attempts/min, excluding duplicate retry indications and diagnostics. Palmer forecasts the hourly p95 of one-minute rates; half-open hourly bands starting at 15:00, 16:00, 17:00 and 18:00 UTC are 1.70×, 2.05×, 2.30× and 1.90×.
- Old cap 2.00× leaves −0.05× at 16:00–17:00 UTC and −0.30× at 17:00–18:00 UTC. Proposed 2.80× covers the peak with +0.50× of the reference rate: 0.25× for short bursts and 0.25× for retaining capacity during worker replacement. These are sizing allowances, not observations.
- PCS-DF-20250425-001 is Louise Turner's issued forecast; BRT-CP-20250428-001 is Daniel Jennings's options workbook; BRT-RB-20250428-001 is his approval briefing.
- Review on 28 April at 11:00 UTC (12:00 BST): Anjali Shah, Daniel and Matthew Pickering. In BRT-MT-20250428-001 Daniel records Anjali's approval of the 2.80× planning ceiling, Matthew's separate burst/replacement verification and Daniel's August reserve-cost readback.
- “Fare Payments peak forecast for 28 April” thread, BST: (1) 25 April 14:18 Louise → Daniel, Cc Matthew, attaches Palmer Fare Payments peak forecast.pdf; (2) 25 April 15:06 Daniel → Louise, Cc Matthew, “Re: Fare Payments peak forecast for 28 April”, quotes (1); (3) 28 April 09:12 Louise → Daniel, Cc Matthew, same Re: subject, answers directly without quoting.
- April thread Message-IDs, in order: `<7b28c5e4-0b63-4b59-93ce-d0f641a8de72@palmer-capacity.example>`, `<9c61c43b-5913-4d75-8f9e-2df3cb77ea06@brt-booking.example>`, `<f4385ae7-ec96-4475-b5b0-c37ac5d9e142@palmer-capacity.example>`. Palmer dispatches use `louise@palmer-capacity.example`.

## Fare Payments reserve cost readback, 18 August 2025

- Like-for-like recurring monthly allocation: GBP 14,600 standard payment worker pool + GBP 2,600 baseline supporting capacity = GBP 17,200 approved budget; GBP 700 warm reserve workers + GBP 500 reserved overflow capacity = GBP 1,200 above budget; total GBP 18,400.
- Daniel Jennings and Richard Fenner meet at 10:00 UTC (11:00 BST). The GBP 500 reservation-only cut would leave GBP 17,900 and remove the overflow reservation. The cut is deferred and neither reserve line is removed.
- “August Fare Payments reserve treatment”: 18 August 12:14 BST, Richard → Daniel, Cc Anjali Shah; standalone follow-up confirms the reserve classification and retained allocation.

## Fare Payments observed headroom, 18 August 2026

- Matthew Pickering's representative normal-pool rehearsal on 17 August verified 2,800 eligible attempts/min as the highest sustained rate during 13:00–13:30 UTC. Failover and production change safety were outside the capacity check.
- For 17 August live traffic, the four half-open hourly bands starting at 15:00, 16:00, 17:00 and 18:00 UTC have 60 valid one-minute observations each and p95 rates of 1,680, 1,848, 2,016 and 1,792 eligible attempts/min. Relative to 2,800/min, unused capacity is 40%, 34%, 28% and 36%.
- Louise Turner's PCS-DF-20260818-001 (18 August) reports 784/min remaining at the busiest observed band, so headroom is (2,800 − 2,016) / 2,800 = 28%. This percentage uses a verified ceiling, whereas the 2025 approved 2.80× multiplier uses the normal reference rate.
- “August Fare Payments capacity check”: 18 August 10:15 BST, Louise (louise@palmer-capacity.example) → Daniel Jennings, Cc Matthew, standalone dispatch with Palmer August capacity check.pdf attached.

## Fare Payments limited reconciliation restart, 18 August 2026

- Anjali Shah, Daniel Jennings and Matthew Pickering review at 11:00 UTC (12:00 BST). The 25% job-share proposal stays unapproved. Anjali issues BRT-CD-20260818-001 citing PCS-DF-20260818-001; the shared PDF is her issued Word decision exported unchanged.
- One 19 August window, 09:00–09:30 UTC (10:00–10:30 BST): shadow reads for up to 10% of eligible reconciliation jobs with the existing production path kept in place. Preflight requires a no-write/no-post check, a verified normal pool and matching workload mix.
- Daniel monitors headroom against 2,800/min using p95 one-minute rates over a trailing 15-minute window. Preflight requires at least 25%; Matthew owns start/stop and stops below that floor or on any output discrepancy or customer-facing regression.
- The normal reconciliation release and next Faregate rollout tranche stay held under BRT-CD-20260713-001; the shadow approval does not extend to them. Operations reviews observations or the stand-down reason at 11:00 UTC (12:00 BST) on 19 August; expansion requires a further decision by Anjali.
- “Approval for 19 August reconciliation shadow window”: 18 August 13:32 BST, Anjali → Matthew and Daniel, Cc Claire Hutchinson, standalone dispatch with August reconciliation shadow approval.pdf attached.

## March night pages and April handover review

- March 2024 observation period, UTC: eight rota engineers received 46 night-call deliveries, comprising 28 first calls, 10 reminder repeats and 8 parallel-route repeats. A repeat points to the same still-open item; a first call counts a delivery, rather than establishing a unique incident.
- Borderline examples: 17 March 23:58 → 18 March 00:03 UTC is one item still open, so the second delivery is a repeat. The same label at 01:12 and 02:06 UTC on 22 March refers to two openings separated by a recorded clearance.
- Andrew's BRT-NH-20240408-001 covers Daniel's 8–9 April watch, 22:00–07:00 BST. The old sheet groups the Fare Payments repeat (last seen 15:40 UTC) and pending Support receipt query (15:52 UTC) under a shared instruction and a single untimed tick; Anjali comments on the same issue on 9 April without reissuing it.
- Daniel and Anjali meet on 9 April at 13:00 UTC (14:00 BST). BRT-MT-20240409-001 keeps reminders in place while Daniel and Andrew trial a named owner, next check and item-level acknowledgement, with unacknowledged items left visible.
- “April night review: handover first” is standalone, 9 April 15:48 BST, Daniel → Andrew, Cc Anjali, with April night handover review decisions.pdf attached. Message-ID: `<209eb2c7-a466-4336-bf25-598e98e0c067@brt-booking.example>`.

## May rota review and June Friday exchanges

- Daniel's 7 April–4 May 2025 readback counts 25 distinct answered night calls for eight rota engineers: Daniel 9, Matthew 8, other six 8 combined. Attribute by actual responder; Matthew answered the 25 April 01:42 BST call on Daniel's planned watch.
- Daniel and Andrew meet 9 May at 11:00 BST. BRT-MT-20250509-001 records the change and readback requirement. The board order is incoming primary → named cover if no answer → Anjali if still unclaimed, with owner and next check read back.
- BRT-OX-20250509-001, issued 9 May by Daniel: 6 and 20 June Daniel → Andrew; 13 and 27 June Matthew → Sanjay. All four watches start at 22:00 Friday and end at 07:00 Saturday, Europe/London (BST); all other June assignments stay in place.
- “Please check the four June Friday exchanges” thread, 9 May BST: (1) 13:26 Daniel → Andrew, Sanjay and Matthew, attaches June Friday night exchanges.xlsx and asks for readback by 16:00; (2) 14:02 Andrew → Daniel, Cc Sanjay and Matthew; (3) 14:37 Sanjay → Daniel, Cc Andrew and Matthew. Both replies use “Re: Please check the four June Friday exchanges”, quote (1) and carry no new attachments.
- Thread Message-IDs in order: `<bdeb11e6-e978-4a21-853f-0057160997d1@brt-booking.example>`, `<73f9aa7b-fd84-4525-895a-186eb5ab4a2e@brt-booking.example>`, `<b63ddd66-2b10-4e05-81de-fe5994d301c1@brt-booking.example>`.
- Matthew gives Daniel a spoken readback at 15:48 BST on 9 May. Daniel records the four changes as entered and checked at 16:19 BST after the other two confirmations.

## November mock handover and supervised duty entry

- Daniel teaches and Andrew observes on 4 November 2025 at 10:00 GMT. Carys Morgan, Owen Price and Megan Davies make two routing decisions each. BRT-RB-20251103-001 is Daniel's training deck, issued on 3 November before the exercise.
- First exercise: 4 of 6 correct. Carys sends a single missing receipt after a completed payment to Matthew instead of Claire Hutchinson. Megan sends a cluster of failed Fare Payments to Claire instead of Matthew Pickering. Owen routes both items correctly.
- All three repeat the exercise on 6 November at 10:00 GMT; the entry gate is two correct destinations and a complete owner/next-check readback for both prompts per trainee, without coaching. Andrew records six correct destinations and six complete readbacks; Daniel records supervised entry in BRT-TR-20251106-001.
- Carys, Owen and Megan start their first supervised watches on 10, 12 and 14 November respectively, each 22:00–07:00 GMT with Andrew as named cover. Carys records her first morning readback on 11 November for a single receipt-status query owned by Claire, next check 09:00 GMT.
- “November trainees cleared for supervised duty” is standalone, 6 November 13:24 GMT, Daniel → Anjali and Andrew, with November handover refresher record.pdf attached. Message-ID: `<7d6a3fe0-4065-4ea5-9409-3958954856d3@brt-booking.example>`.
- Internal addresses for the rota and training correspondence use `@brt-booking.example` with local parts `daniel`, `anjali`, `andrew`, `matthew` and `sanjay`.

## Passenger Identity recovery exercise, 16 October 2024

- Exercise only. Daniel Jennings operates, Emma Wilkinson owns the decision, and Carys Morgan observes and keeps time. Both runs use a 20-minute target and the same clock: Carys issues the simulated sign-in failure cue and stops at the second of two consecutive successful exercise sign-ins one minute apart.
- 16 October UTC boundaries for scope/request, approval wait, restoration and verification: 09:00 cue → 09:04 logged request → 09:16 Emma records approval → 09:26 ready to verify → 09:34 second good sign-in (first at 09:33). The intervals are 4, 12, 10 and 8 minutes, 34 total and 14 over target.
- Daniel, Emma and Carys read the timings back at 13:00 UTC on 16 October. Acknowledging receipt did not release restoration; BRT-MT-20241016-001 names Andrew Cartwright to cover future Identity exercises, subject to checking the handover and authority.
- BRT-EX-20241018-001 is Daniel's 18 October baseline report, with the four original intervals intact and the 17–18 October actions dated separately. Retain the report and October CSV as issued; keep both exercises outside actual incident and availability totals.
- Standalone mail, BST: 15 October 15:06 “16 October exercise - who has the clock”, Emma → Daniel and Carys; 18 October 15:03 “October Identity exercise baseline for the review file”, Daniel → Emma and Anjali, with Identity recovery exercise baseline.pdf attached.

## Passenger Identity exercise decision cover and access, 17–18 October 2024

- Daniel's 17 October first pass proposed five minutes and parallel decision routes. Emma's revision replaces these with transfer after two minutes without a decision on a logged request, or immediately on her explicit handover.
- Andrew is the named, prechecked delegate. During transfer Daniel holds restoration; Andrew confirms the scope and acknowledges sole decision ownership in the exercise record before recording the decision, with no parallel approval by Emma. If no checked delegate accepts, hold and contact Anjali.
- 17 October check: Andrew can read the request and see both verification results but cannot write the decision, so 2 of 3. Emma adjusts the exercise-only access and witnesses the 18 October 09:15 UTC repeat with Daniel and Andrew: all three pass. Emma publishes the rehearsal role page on 18 October after the check.
- “Can Andrew record the Identity exercise decision” thread, BST: (1) 17 October 12:14 Daniel → Emma with Andrew's exercise access checks.csv attached; (2) 18 October 11:04 “Re: Can Andrew record the Identity exercise decision”, Emma → Daniel, Cc Andrew, quoting (1), with no new attachment.
- For internal mail, Emma and Carys use `emma@brt-booking.example` and `carys@brt-booking.example`.

## Passenger Identity recovery repeat, 20 January 2026

- At the 19 January 10:30 UTC preflight, Daniel, Emma and Andrew observe 3 of 3 checks on Andrew's own exercise access: read a request, record and read back a practice decision, and see both verification results. Emma leaves the timed request undecided by design so the repeat exercises the two-minute trigger.
- 20 January UTC boundaries: 09:00 cue → 09:03 logged request → 09:05 Andrew first accepts ownership then records approval → 09:12 ready to verify → 09:18 second good sign-in (first at 09:17). The same four intervals are 3, 2, 7 and 6 minutes, 18 total and two under target.
- Compared with October, the four intervals shrink by 1, 10, 3 and 2 minutes. The decision wait accounts for 10 of the 16 minutes saved; the cause of the other six minutes is unresolved.
- Daniel's comparison deck is BRT-RB-20260120-001. Daniel, Emma and Anjali meet at 14:00 UTC. Daniel's BRT-MT-20260120-001 and its PDF export retain one decision owner for the next rehearsal, assign Daniel to file the two runs separately that day and assign Andrew to recheck his access before the next run.
- Standalone mail, GMT: 19 January 14:12 “Tuesday Identity repeat - preflight clear”, Daniel → Emma, Andrew and Carys; 20 January 15:46 “January Identity exercise readout and interval extract”, Daniel → Anjali and Emma, Cc Andrew and Carys, attaches January exercise readout decisions.pdf and 2026-01-20_Identity timing repeat.csv.

## Ticket archive recovery check with RJS, 19–20 August 2024

- The 19 August check used an isolated exercise archive. Daniel Jennings and Sanjay Mehta read back the clocks with Patrick Sutcliffe of RJS Data Storage Ltd at 10:18 UTC. The fixed reference was 10:00 UTC.
- The latest complete eligible set covered through 09:38 UTC and finished writing at 09:44 UTC. Eligibility requires the set to be complete by the reference; age is reference minus coverage: 22 minutes, seven over the inclusive 15-minute limit. The abandoned completion-clock calculation was 16 minutes. Neither calculation represents time spent restoring.
- Patrick issued RJS-WS-20240819-001 on 19 August for Daniel and Sanjay. The witness observations support the clock readings and the missed target. The record leaves the cause of the miss open.
- “19 August ticket archive witness notes” thread, BST: (1) 19 August 13:23 Patrick → Daniel and Sanjay, attaches RJS archive witness notes.pdf; (2) 19 August 14:04 Daniel → Patrick, Cc Sanjay, quotes (1) and attaches 2024-08-19_Archive timestamps.csv.
- (3) 20 August 09:17 Patrick → Daniel and Sanjay, quotes (2), no new attachment. Both replies use “Re: 19 August ticket archive witness notes”. Patrick's address is `patrick@rjs-storage.example`.
- Daniel's BRT-MT-20240820-001 is the 20 August 12:00 UTC review with Sanjay and Anjali and has a same-number PDF. Anjali keeps the miss open, Sanjay and Patrick take the interval review, and Daniel retains both clock readings and the original evidence for a comparable repeat.

## Ticket archive recovery repeat, 11 May 2026

- Daniel and Sanjay kept the 10:00 UTC reference and inclusive 15-minute limit. At 08:10 UTC Sanjay confirmed a 10-minute capture schedule in the isolated exercise environment, a separate coverage marker and an isolated restored copy.
- The eligible set covered through 09:51 UTC and finished writing at 09:55 UTC. Daniel and Sanjay confirmed it at 10:16 UTC. Its age was nine minutes, six inside the limit and 13 minutes younger than the August observation.
- Daniel issued BRT-RP-20260511-001 on 11 May for the two comparable checks. The maximum observed age was 22 minutes. The repeat demonstrates one pass under the exercise conditions. The evidence establishes neither a universal bound nor the cause of the difference between the runs.
- Standalone mail “May archive check for the wording review”, 11 May 13:10 BST, Daniel → Claire Hutchinson, Cc Sanjay, attaches 2026-05-11_Archive guidance evidence.csv. The attached extract is internal.
- Daniel, Sanjay, Claire and Anjali met at 13:15 UTC on 11 May (BRT-MT-20260511-001, same number on the PDF). Anjali accepted the exercise result. Daniel files both runs, Sanjay retains the comparison conditions and Claire issues the updated evidence-bound wording.

## Westbury ticket archive recovery guidance, 11 May 2026

- Claire's BRT-CU-20260511-001 is dated 11 May in v0.1 (draft and Daniel's commented copy) and v1.0 (issued DOCX and same-version PDF). Daniel's comment at 14:00 BST flags the draft phrase “within nine minutes of recovery”.
- The approved wording describes records covered through 09:51 UTC at the 10:00 UTC exercise reference. The 09:52 UTC example requires a separate check with Support. Nine minutes describes the age of the point, and 15 minutes is the target for the exercise.
- Standalone mail “Ticket archive recovery guidance for Westbury”, 11 May 15:37 BST, Claire → Stephen Cartledge, Cc Daniel, attaches Ticket archive recovery guidance.pdf. Claire uses `claire@brt-booking.example` and Stephen uses `stephen@westbury-coach.example`.

## Fairfield staffed desk switch exercise, 24 February 2025

- 10:00 UTC exercise cue → 10:03 planned release, with Claire's wording ready → Hannah sends at 10:10. Claire expected Hannah to go ahead and Hannah was waiting for an explicit release; the seven minutes measure the slip between the scheduled and actual send.
- Coach Yard's 10:13 UTC entry is a phone ring. Fairfield has exact readback times for 11 desks and confirms coverage at all 12 by the 10:22 UTC roll call; the exact final-readback time and elapsed time remain unverified.
- Original 12-desk order (February, still on 12 September and on the printed v0.1): North Hall, South Hall, Station Road, Market Street, Bus Station, High Street, Park Lane, East Gate, West Gate, Harbour Road, Riverside, Coach Yard.
- At 14:00 UTC Daniel, Claire and Hannah agree that Hannah alone calls the desks and follows up, Claire agrees the wording before the cue, and Daniel measures the repeat. Daniel's meeting record and shared-drive PDF are BRT-MT-20250224-001.
- “Fairfield February exercise receipts”, 24 February 11:32 GMT, Hannah → Claire and Daniel, standalone with Fairfield desk receipt record.pdf (FTS-DR-20250224-001) attached. Hannah uses `hannah@fairfield-ticket.example`.
- “Fairfield - who had the release at 10:03?” thread, 24 February GMT: (1) 12:08 Claire → Daniel, (2) 12:48 Daniel → Claire, “Re: Fairfield - who had the release at 10:03?”, quoting (1) and attaching February release clock checks.csv.

## Fairfield staffed desk switch repeat and issue, 12–16 September 2025

- “Fairfield Monday cue and readback”, 12 September 11:42 BST, Claire → Hannah and Daniel, standalone. Hannah releases one message to the existing desk group channel on Daniel's cue and calls for individual readbacks in order; each desk listens on the same channel.
- On 15 September at 09:30 BST Hannah marks up Claire's v0.1: Coach Yard's relief is listening earlier, so Coach Yard moves to 11 and Riverside to 12. The first ten stay in order. Hannah changes the Support reminder to “Hannah rings back at 3 min”.
- From the 09:20:00 UTC cue until the last distinct desk gives its name and says “exercise switch received”, allow at most 180 seconds (09:23:00 UTC). North Hall is first at 09:20:18, Coach Yard eleventh at 09:21:50 and Riverside twelfth at 09:22:00. Riverside's 09:21:56 “Riverside here” does not count.
- Daniel records 12 of 12 in 120 seconds, 60 seconds inside the limit, with no fallback call. The call concerns one exercise booking; the live queue continues as usual.
- At 13:00 UTC Daniel, Anjali, Claire and Hannah accept the result and agree the corrected card; Claire issues it, Hannah replaces desk copies, Daniel files the evidence. The decision record and its PDF are BRT-MT-20250915-001.
- BRT-TC-20250915-001 is dated 15 September: v0.1 on the printout and the hand-marked scan, v1.0 on the issued DOCX and its PDF. Claire's notice points to v1.0. Hannah holds the one receipt list and phones only the missing desks after three minutes.
- The card distinguishes “Exercise only: switch to the continuity procedure for the exercise booking. Keep serving live customers as usual.” from the live cue “Switch to the ticket office continuity procedure now. Keep issuing staffed tickets under the local procedure until Fairfield Operations gives the all-clear.” Hannah only gives the live cue after Fairfield Operations authorises the switch. The matching receipt phrases are “exercise switch received” and “switch received”.
- “Fairfield desk card for the folders”, 15 September 15:53 BST, Claire → Hannah, Cc Daniel, standalone with Fairfield staffed desk switch card.pdf and September desk readbacks.csv as separate attachments. The PDF goes at the desks; the CSV stays with the exercise records.

## Fare Payments Q4 availability readout, 14 January 2025

- BRT Fare Payments elapsed-time availability covers 1 October 2024 00:00 to 1 January 2025 00:00 UTC, start inclusive and end exclusive. Oct/Nov/Dec eligible seconds are 2,678,400 / 2,592,000 / 2,678,400; unavailable seconds are 552 / 2,520 / 1,728.
- Two distinct Faregate interruptions contributed 2,520 seconds (42:00) in November and 1,368 (22:48) in December. They were counted once each and total 3,888 seconds, 81% of the 4,800 unavailable seconds; the other interruptions account for 912 seconds (15:12).
- Q4 availability is 99.94% rounded, from 1 − 4,800 / 7,948,800. Take the ratio across the whole window; the 81% uses unavailable seconds as its denominator. The service's 99.9% target is monthly.
- On 14 January at 11:00 UTC Daniel Jennings reports to Anjali Shah with Matthew Pickering present. Anjali prioritises Matthew's previous-route rehearsal by 24 January, then Daniel's checkout watch check by 31 January, deferring broader work. BRT-MT-20250114-001 is the issued readout/report and its unchanged PDF.
- “Q4 Faregate windows for the Tuesday report” thread, GMT: (1) 13 January 14:06 Daniel → Matthew, requests confirmation by 14 January 09:30 UTC; (2) 14 January 08:47 Matthew → Daniel, “Re: Q4 Faregate windows for the Tuesday report”, quotes (1). Neither message has attachments.
- “Q4 Fare Payments report and monthly figures”, 14 January 12:32 GMT, Daniel → Anjali, Cc Matthew, standalone with Fare Payments Q4 availability.pdf and Fare Payments Q4 2024 availability.csv attached.

## Fare Payments change closeout evidence review, 9 July 2025

- Daniel Jennings and Matthew Pickering review 14 checks at 10:00 UTC on 9 July. The retained change material supports 11; the three unlocated completion records concern fallback route confirmation, the first watched checkout outcome and the second engineer's closeout readback. Execution of those three is undetermined.
- BRT-MT-20250709-001 records the review. The historical rollout end stamp is present and remains separate from verification; the two engineers leave the three gaps open. The Bristol board photo is Daniel's at 11:36 BST.
- Daniel's 8 July wording accepts the spoken all-clear. The guidance issued 9 July requires a time and observed result for the fallback/checkout checks and a named, timed second-engineer readback; while anything is outstanding, duty carries a named owner and next check with closeout open.
- “Three gaps for Wednesday”, 8 July 16:02 BST, Matthew → Daniel, standalone with no attachment. “Fare Payments closeout from the next change”, 9 July 15:37 BST, Daniel → Matthew and Carys Morgan, standalone with Fare Payments closeout checklist.md attached.

## SVC-17 feature deferral, 7 April 2026

- BRT-EB-20260407-001 covers 1 April 00:00 to 7 April 08:00 UTC, end exclusive. Cumulative Fare Payments allowance at 99.9% is 600 failures on 600,000 eligible attempts; 570 used, 30 remaining (5.0%). This month-to-date attempt-based balance excludes the rest of April.
- Daniel Jennings presents BRT-RB-20260407-001 to Anjali Shah and Matthew Pickering at the 7 April 10:00 UTC review. SVC-17 is the review reference. The four proposals are Checkout saved-card prompt, Receipt resend link, Pending-payment banner and Wallet button placement.
- Anjali's issued BRT-CD-20260407-001 and its unchanged PDF defer all four from April–May production scheduling until a June review on the budget evidence. Preparation outside production can continue.
- At the scheduled 2 June 10:00 UTC checkpoint Daniel is to bring a fresh budget balance and Matthew the queue and evidence plan. A further recorded Operations decision is required for production scheduling; the checkpoint sets no release date.
- “SVC-17 - approved deferral to June review”, 7 April 12:44 BST, Anjali → Daniel and Matthew, Cc Claire Hutchinson, standalone with SVC-17 - April deferral decision.pdf and April budget before SVC-17.xlsx attached. Claire's 8 April notice keeps launch wording and customer training dates open.

## Westbury booking confirmations, 22 July 2024

- Westbury bookings accepted on 17, 18 and 19 July use four half-open 30-minute UTC slots starting at 14:30, 15:00, 15:30 and 16:00. Count each accepted booking once and mark it delayed if still unconfirmed at 120 seconds. The desk reported in BST (UTC+1).
- Delayed counts in slot order are 1/9/8/2, 1/11/9/3 and 2/10/11/2 by day. The two 15:00–16:00 UTC slots together contain 17, 20 and 21 delays respectively. The Desktop Friday preview groups by confirmation time and cannot be read along the acceptance clock.
- At 11:30 UTC on 22 July Daniel Jennings and Matthew Pickering set preparation at 14:30 UTC (15:30 BST), 30 minutes before the 15:00 UTC busy start. Daniel briefs duty and Matthew handles engineering follow-up. BRT-MT-20240722-001 is the issued readback and its unchanged PDF.
- “Westbury bookings slow before the last departures” thread, 22 July BST: (1) 09:04 Stephen Cartledge → Daniel, Cc Claire Hutchinson; (2) 14:02 Daniel → Stephen, Cc Claire, same subject with “Re:”, quoting (1). Neither message has attachments.

## Westbury overdue refunds and booking match, 21 October 2025

- The late cohort covers Westbury refunds still outstanding at their due times on 20–21 October UTC, all due by the 21 October 10:00 UTC cutoff. Of 62 refunds, 62 match their original bookings and zero have no match. At cutoff, 54 have been submitted and eight await submission; actual bank arrival is unverified.
- At the 21 October 12:00 UTC readback Daniel Jennings, Stephen Cartledge and Claire Hutchinson agreed to keep existing bookings. Matthew Pickering checks submissions on 22 October at 12:00 UTC; Claire gives the next update by 14:00 UTC (15:00 BST), including if some are still waiting.
- BRT-CU-20251021-001 and Claire's Support reference (published 21 October 15:05 BST) give an indicative 3–5 UK working days from submission. The desk keeps the original booking and asks Support for a status check.
- “Westbury refunds still showing as due” thread, 21 October BST: (1) 09:08 Stephen → Claire and Daniel; (2) 14:48 Claire → Stephen, Cc Daniel, same subject with “Re:”, quoting (1) and attaching Westbury refund guidance.pdf.

## Westbury desk enquiry review and Riderpass training allocation, 15 September 2026

- Claire Hutchinson's Westbury desk tally covers full Monday–Sunday UTC weeks of 10–16 August and 7–13 September 2026. The confirmation-delay and refund-progress counts are 11 + 6 = 17 and 4 + 2 = 6. Count newly opened questions once per case and question under the first category; follow-ups on the same question add nothing. Two weeks do not establish cause.
- At 10:30 UTC Daniel Jennings, Claire and Anjali Shah review the figures. Anjali approves moving four team-training hours in October–December to Riderpass. Daniel owns planning, dates stay open, and Westbury preparation and Support guidance stay in use. BRT-MT-20260915-001 is the issued record and unchanged PDF.
- At 13:00 UTC Claire explains the counting rule and refund contact route to Stephen Cartledge. “Westbury September desk figures and guidance”, 15 September 14:34 BST, Claire → Stephen, Cc Daniel, standalone with Westbury September desk update.pdf (BRT-CU-20260915-001) attached.

## Daniel's February appraisal and post-incident report deadlines

- Daniel Jennings and Anjali Shah meet at 10:30 GMT on 23 February 2026. Use Daniel's required first post-incident reports with closures from 1 September 2025 through 19 February 2026 inclusive, from the review register saved 20 February.
- Due means 17:00 Europe/London on the next UK working day, inclusive. Compare the first formal issue timestamp to the due timestamp after converting both to UTC. Count each required report once, by closure date; a draft save never counts as issue.
- Review-register keys RR-201–RR-222 run in closure order. On time/required by cohort: Sep–Oct 4/5, Nov 3/4, Dec 4/4, Jan 4/5, Feb through the 19th 3/4. Overall 18/22 = 81.8%, displayed as 82% at the appraisal.
- RR-218: closure 29 January 15:10 UTC; due 30 January 17:00 UTC; draft 30 January 16:42 UTC; first formal issue 2 February 09:07 UTC. It is January's late entry and the sole mistaken extra success in the scratch count of 19/22.
- RR-221: closure Friday 6 February 16:20 UTC; due Monday 9 February 17:00 UTC; first formal issue Monday 9 February 09:16 UTC. It is on time in the February cohort.
- BRT-MT-20260223-001 is Daniel's agreed objectives record (DOCX and unchanged PDF). The new March–August 2026 goal is at least 95% of his required first reports by the same deadline; first checkpoint with Anjali is 1 June at 10:00 BST, to see March–May results.
- Daniel owns the pre-submit check of closure and due time, evidence/impact wording and actual issue time. When away before the due time, he leaves the deadline and outstanding evidence with a named duty handover recipient and checks that the issue timestamp is captured.
- Standalone emails, GMT: “Monday appraisal - review timings”, Anjali → Daniel, 20 February 09:26; “Objectives and timing extract”, Daniel → Anjali, 23 February 12:11, attaching the agreed objectives PDF and the separate deadline CSV.

## September Westbury travel claim and month-end close

- Daniel's Westbury visit is 21–22 September 2026, with a single night at Henmere House on 21 September. Henmere House accounts issues folio HH-48217 at checkout on 22 September; Daniel saves it on the 23rd.
- HH-48217 lists one room charge of GBP 168 for 21 September and one GBP 168 card settlement on 22 September with reference HHR-8516, leaving no balance. HHR-8516 is the separate merchant card receipt, linked back to HH-48217. Daniel scans only his marked merchant receipt.
- BRT-EC-20260923-001 refers to the original GBP 760 claim and its correction; preserve the six line IDs. L02 (21 September room, GBP 168, HH-48217) stays. L05 (22 September “Room balance”, GBP 168, HHR-8516) is the same stay's payment and is withdrawn in full.
- Unchanged lines: L01 rail return, GBP 218, 21 September, RT-60724; L03 workshop registration, GBP 164, 21 September, WB-REG-134; L04 outbound taxi, GBP 18, 21 September, TX-3953; L06 return taxi, GBP 24, 22 September, TX-4021.
- Daniel and Richard Fenner reconcile the two room lines at 11:00 BST on 23 September. Daniel's BRT-ER-20260923-001 shows GBP 760 originally claimed, GBP 168 withdrawn and GBP 592 retained across five lines, with L05 visible at zero admitted.
- Claim correction thread, 23 September BST: (1) “Two room lines on Westbury”, Richard → Daniel at 09:18, no attachment; (2) “Re: Two room lines on Westbury”, Daniel → Richard at 13:48, quotes (1) and attaches the reconciliation XLSX and the marked merchant receipt PDF.
- “September travel - correction recorded”, Richard → Daniel, 24 September 09:21 BST, standalone; Finance kept the claim reference and marked L05 withdrawn. On 30 September the close extract is as of 10:00 BST.
- Richard issues BRT-ES-20260930-001 at 15:05 BST on 30 September, approving GBP 592 for reimbursement with bank confirmation pending. “September travel close copy”, Richard → Daniel at 15:24 BST, is standalone and attaches that PDF.

## Passenger Identity April availability close, 1–10 May 2024

- Monthly Passenger Identity sign-in SLI counts one scheduled end-to-end outcome per UTC minute. April runs from 1 April 00:00 through 1 May 00:00 UTC (inclusive start, exclusive end), 43,200 eligible minutes, with a 99.9% target. All intervals below use the same endpoint rule.
- Confirmed failed slots total 41 minutes: 11 April 10:12–10:24 UTC (12) and 24 April 17:21–17:50 UTC (29). The primary collector has 43,141 successes, 41 observed failures and 18 absent outcomes at 30 April 23:42–1 May 00:00 UTC.
- Emma's separate verifier aggregate matches completed sign-ins to the same scheduled UTC minute, one outcome per slot after deduplication. It confirms nine successful minutes at 23:42–23:51 and five at 23:55–00:00. Four at 23:51–23:55 remain unobserved.
- Daniel's 1 May flash BRT-AV-20240501-001 treats all 18 absences as provisional downtime (59 minutes, 99.86343%). The retained flash is superseded by BRT-AV-20240510-001, issued on 10 May.
- Final April totals are 43,155 successful, 41 known failed and four unobserved minutes. Lower bound = 1 − 45/43,200 (99.89583%); upper bound = 1 − 41/43,200 (99.90509%). Both use the full UTC window; the interval straddles the exact target, so April target status is undetermined.
- The reconciled hourly extract has 720 rows. The three exceptional hours start 11 April 10:00, 24 April 17:00 and 30 April 23:00 UTC; primary-success/failed/recovered-success/unobserved splits are 48/12/0/0, 31/29/0/0 and 42/0/14/4.
- At 10:00 UTC on 9 May, Daniel Jennings, Emma Wilkinson and Anjali Shah agree the result (BRT-MT-20240509-001). Anjali asks for unobserved minutes alongside availability from the May report. Daniel issues April on 10 May; Emma and Daniel check the May reporting field on 3 June at 10:00 UTC.
- “April Identity availability flash” thread, BST: (1) 1 May 10:31 Daniel → Emma and Anjali, attaches April Identity availability - Flash.pdf; (2) 2 May 10:47 “Re: April Identity availability flash”, Emma → Daniel and Anjali, quotes (1) and attaches identity_verifier_apr30.csv.
- “April Identity report and hourly figures”, standalone 10 May 10:34 BST, Daniel → Anjali, Cc Emma, attaches April Identity availability.pdf and the separate April Identity hourly figures.csv.

## July–August 2024 weekend leave and cover

- Eight windows begin on Fridays at 17:00 BST. End at 09:00 BST on the Monday shown, except the August bank-holiday window, which ends Tuesday 27 August at 09:00 BST. Planned primary alternates Daniel Jennings, Andrew Cartwright. The other is the mutual relief candidate in each original row.
- 5–8 Jul Daniel / Andrew relief; 12–15 Jul Andrew / Daniel relief; 19–22 Jul Daniel planned, Matthew Pickering confirmed primary, no agreed relief; 26–29 Jul Andrew / Daniel relief.
- 2–5 Aug Daniel / Andrew relief; 9–12 Aug Andrew planned, Sanjay Mehta confirmed primary, no agreed relief; 16–19 Aug Daniel / Andrew relief; 23–27 Aug Andrew / Daniel relief.
- Daniel and Andrew check leave at 10:30 BST on 7 June. Both are away during 19–22 July and 9–12 August; swapping their names between those windows leaves both gaps. At 11:00 BST on 10 June they separately read back the six unchanged primary assignments and six reciprocal relief commitments, including the extended 23–27 August window.
- Daniel's 6 June working comparison BRT-OL-20240606-001 leaves actual duty blank pending readback or acceptance. BRT-OL-20240614-001 records all eight accepted primaries and the original two overlaps. Sanjay's routine 10:00 BST storage review on 10 August can be deferred and does not interrupt duty.
- Standalone “July and August weekend cover”, 3 June 09:18 BST, Andrew → Daniel. Both individual cover requests ask for an answer by 13 June 12:00 BST.
- July thread, BST: (1) “Can you take the 19 July weekend”, 11 June 09:22 Daniel → Matthew; (2) “Re: Can you take the 19 July weekend”, 11 June 16:08 Matthew → Daniel, quotes (1) and accepts the full window and June readback.
- August thread, BST: (1) “9 August storage check and weekend cover”, 11 June 10:07 Daniel → Sanjay; (2) “Re: 9 August storage check and weekend cover”, 13 June 09:41 Sanjay → Daniel, quotes (1) and accepts the full window with the review movable. Neither thread has attachments.
- Contact order: current primary, then the named relief if primary does not answer, then Anjali Shah if still unanswered. For the two windows with no agreed relief, go from the unanswered primary straight to Anjali.
- Daniel issues BRT-OW-20240621-001 and refreshes the shared-drive contact notice on 21 June after the readback. “Summer weekend duty sheet for the desk”, standalone at 16:31 BST, Daniel → Andrew, Matthew, Sanjay and Claire Hutchinson, Cc Anjali, attaches Summer weekend duty.pdf only.
- On 21 June the desk PDF is issued at 16:08 BST and the contact notice is refreshed at 16:19 BST. The notice links to the issued PDF for the full rota, while the overlap workbook stays in On-call as the record of acceptance and leave.

## Friday readback of the July duty change

- The 21 June 15:00–15:15 BST session (14:00–14:15 UTC) is in the small Bristol meeting room. Daniel plays the outgoing engineer, Matthew the incoming primary, Andrew observes and Claire supplies the Support cue.
- The separate simulated clock is 19 July BST: 16:58 (15:58 UTC) Claire gives one open receipt delivery follow-up for a completed Fare Payments payment; 17:00 (16:00 UTC) Matthew takes the watch, and the still-unaccepted item remains visible against Daniel with its next check.
- At simulated 17:03 BST (16:03 UTC) Matthew reads back his name and the 17:20 BST (16:20 UTC) Support check and accepts the item. Receipt delivery is still unverified when the rehearsal ends. The 17:20 check is scheduled in the exercise, with no observed outcome.
- BRT-MT-20240621-001 records the session in Daniel's DOCX and its unchanged PDF. Keep the rota boundary at 17:00 BST and require explicit named, timed acknowledgement per open item. Keep both the outgoing owner and the next check visible until acceptance.

## Ticket archive interval observations, 2–16 September 2024

- Sanjay Mehta and Patrick Sutcliffe observed the 15-minute schedule on 9 September and the 10-minute schedule on 11 September, each 09:00–15:00 UTC, in the isolated ticket archive. Both used the same synthetic request profile with a busier hour from 12:00 to 13:00 UTC.
- Both opened with no outstanding write. Count actual starts from 09:00 inclusive to 15:00 exclusive; the starts followed the respective schedules, ending at 14:45 and 14:50 UTC. Compare each start with the immediate predecessor's completion by write reference and UTC second. Completion at the start second is clear; follow any unresolved predecessor past the window without adding later starts.
- Sanjay's observer notes and Patrick's hourly tally agree on 24 starts and 0 overlaps for 15 minutes, 36 starts and 2 overlaps for 10 minutes. Each hour contributed 4 or 6 starts respectively; both flags belong to the 11 September 12:00–13:00 UTC block, 2 of 6 starts.
- On 11 September W-3184 started at 12:10:00 UTC, overlapped the 12:20:00 start and finished at 12:22:10 (130 seconds). W-3186 started at 12:30:00 UTC, overlapped the 12:40:00 start and finished at 12:41:35 (95 seconds). Daniel followed both to the matching finish with Sanjay and Patrick.
- Slot thread, BST: (1) “September archive observation slots”, 2 September 10:16 Sanjay → Patrick, Cc Daniel; (2) “Re: September archive observation slots”, 3 September 11:04 Patrick → Sanjay and Daniel, quotes (1). Neither message carries attachments.
- Patrick issues RJS-WS-20240912-001 on 12 September. “RJS September archive observations”, standalone 12 September 10:26 BST, Patrick → Daniel and Sanjay, attaches RJS archive interval findings.pdf and RJS archive hourly observations.csv. Daniel issues comparison BRT-IC-20240916-001 on 16 September.

## Ticket archive load trial selection, 17–20 September 2024

- Daniel's BRT-RB-20240918-001 is the meeting deck. At 10:00 UTC on 19 September, Daniel Jennings, Sanjay Mehta, Claire Hutchinson and Anjali Shah review the observations (minutes BRT-MT-20240919-001).
- The meeting keeps 15 minutes as comparator and 10 minutes as a trial candidate under matched sustained foreground load in isolation. The live schedule and the existing operator recovery terms stay in force. September counts starts and open predecessors; it contains no fixed-reference readback of restorable coverage, and the August exception remains open.
- Sanjay arranges comparable windows and a shared load profile with Patrick; Daniel requires paired start and finish evidence and a fixed-reference readback of the latest eligible set against the existing inclusive 15-minute test target. Claire retains the operator wording. Patrick is asked for proposed windows by 24 September, with neither window booked by 20 September.
- BRT-CD-20240919-001 v0.1 is Anjali's 17 September working draft and Daniel's commented copy on 18 September (comment 09:41 BST); 19 September is the planned issue date on the draft. Anjali issues v1.0 on 19 September and exports the same version as a PDF for internal circulation.
- “Ticket archive trial decision for Support”, standalone 19 September 15:19 BST, Anjali → Claire, Cc Daniel and Sanjay, attaches Ticket archive trial scope.pdf. Claire posts the internal notice that afternoon.
- “Follow-up for the archive load trial”, standalone 20 September 10:15 BST, Sanjay → Patrick, Cc Daniel, attaches only Ticket archive overlap pairs.csv and asks for windows by 24 September.

## Westbury evening booking preparation and crew cutoff, 4–22 November 2024

- Stephen Cartledge reports a generally shorter evening queue and some continuing confirmation waits shortly before the last departures. Queue length is a qualitative desk observation. His 4 November notice WCC-CN-20241104-001 uses the applicable crew cutoff on Westbury's approved duty sheet, in GMT, and refers acceptance and boarding decisions to Westbury Operations Desk.
- Daniel Jennings and Matthew Pickering check 4–8 and 11–15 November (ten weekdays). Preparation starts at the existing 14:30 UTC; all ten days are ready before the 15:00 UTC busy start, with the latest ready at 14:49 UTC on 8 November. Readiness means the aggregates are open, the duty owner is named and the first status check is ready.
- For each last scheduled departure, group once by acceptance time and minutes remaining to its applicable crew cutoff: (10,20], (5,10], (0,5]. Delay means still unconfirmed at 120 seconds from acceptance, even if the measurement crosses cutoff. All 30 date/band cells have coverage.
- Compare each day's delay counts across bands. The last band exceeds 50% of that day's delays on 8 November (8 of 14) and 14 November (7 of 12) only. The distribution image expresses the same counts as daily shares and shows all ten readiness checks separately.
- At 10:30 UTC on 18 November Daniel, Matthew and Claire Hutchinson agree to keep the preparation start. Daniel issues BRT-MT-20241118-001 and its unchanged PDF; Matthew watches confirmation counts and Claire settles desk reporting with Stephen.
- Claire's 19 November working brief BRT-CU-20241119-001 is v0.1; Daniel's review copy is v0.2 of that brief. The separately issued answer is BRT-CU-20241121-001, referenced on Claire's Support article published 21 November at 11:05 GMT.
- At 11:00 GMT on 20 November Claire and Stephen agree to use the existing Support route on 25–29 November for bookings accepted in the last five minutes before the applicable crew cutoff and still unconfirmed at 120 seconds. The desk sends date, acceptance time in GMT, crew cutoff in GMT and confirmation status, free of passenger details.
- Claire replies to Stephen via Support by 12:00 GMT on 2 December, with a progress reply for any open checks or a short close if no qualifying reports arrive. The observation close on 22 November precedes that follow-up. Preparation and scheduled departures remain as before.
- “Westbury waits before crew cutoff”, 4 November GMT: (1) 09:12 Stephen → Daniel, Cc Claire, with Westbury crew cutoff notice.pdf; (2) 10:05 Daniel → Stephen, Cc Claire, “Re: Westbury waits before crew cutoff”, quoting (1), without attachments.
- “Westbury evening desk follow-up”, 21 November 09:46 GMT: standalone from Claire → Stephen, Cc Daniel, with Westbury evening booking response.pdf and Westbury cutoff bands - November.csv attached.

## Faregate previous-route rehearsals, 23–24 January 2025

- Both runs use the Faregate exercise environment only. Matthew Pickering operates the route, Daniel Jennings handles the exercise checkout and Carys Morgan keeps the UTC clock. The rehearsal action is due 24 January under BRT-MT-20250114-001.
- 23 January UTC: Carys cues at 10:10 and records Matthew's previous-route readback at 10:12; Daniel sees a successful exercise checkout at 10:15. The route took 2 minutes from cue. There is no checkout watch record for the 3 minutes after route return, with success observed at the end of that interval.
- At 13:15 UTC on 23 January Matthew, Daniel and Carys agree Daniel will be at the checkout watch before the next cue. Carys keeps separate route and checkout entries and holds the cue if Daniel has not called ready.
- 24 January UTC: Carys records Daniel ready at 10:08, gives the cue at 10:10, hears Matthew confirm the previous route at 10:12 and Daniel confirm exercise checkout success at 10:13. Daniel is on watch throughout; Matthew's CSV transcribes the four events from Carys's Repeat clock sheet.txt.
- “Faregate rehearsal slot this Thursday” thread, 20 January GMT: (1) 09:21 Matthew → Daniel and Carys; (2) 10:07 Daniel → Matthew, Cc Carys, with “Re: Faregate rehearsal slot this Thursday” quoting (1). Neither message has attachments.
- “Faregate rehearsal evidence for Friday”, standalone 24 January 11:17 GMT, Matthew → Anjali Shah, Cc Daniel and Carys, attaching Faregate repeat timings.csv. Matthew passes the watch check to Daniel, due 31 January.
- Daniel's operator briefing BRT-RB-20250128-001 compares the dated route/success pairs and shows the ready call before the second cue. It prepares the 31 January readback.

## Faregate post-change watch handover and January closure, 29–31 January 2025

- 31 January exercise, UTC: Daniel takes the watch at 09:58; Matthew gives the simulated change-end marker at 10:00. Carys supplies the intentionally failed checkout at 10:01; Daniel sees the failed completion at 10:02 and confirms a separate successful exercise checkout at 10:04.
- At 10:06 UTC Carys reads back both results and confirms the failed completion was visible to the watch before the successful checkout. Daniel accepts coordination of the watch; Matthew continues to own the route evidence.
- At 14:00 UTC Anjali, Daniel, Matthew and Carys review the exercise records. Anjali closes both actions from BRT-MT-20250114-001 and requires separate UTC timestamps for previous-route return and observed checkout success for future rehearsal closeout. No production change is authorised.
- BRT-CD-20250131-001 is Anjali's unissued 29 January v0.1 and issued 31 January v1.0. The Word decision and exported PDF carry the same issued version, sections and evidence table.
- “Two clocks for the Faregate signoff”, standalone 30 January 10:36 GMT, Matthew → Anjali and Daniel, with no attachment. Matthew asks to separate the 24 January clocks and log the 31 January failed-completion check separately.
- “Faregate January actions closed”, standalone 31 January 15:08 GMT, Anjali → Daniel and Matthew, Cc Carys, attaching Faregate exercise closeout.pdf and the separate Faregate watch handover evidence.csv.

## Fairfield day-to-late desk handover tabletop, March 2025

- Hannah's shift extract FTS-SE-20250305-001 covers 12 March 15:45–16:15 GMT. At 16:00 GMT Riverside changes from Sam Ellis to Leah Morris, and Coach Yard from Ruth Bennett to Tom Walker. Jo Foster covers North Hall throughout.
- On 12 March at 15:48–16:11 GMT, Hannah is the sole sender and handles readbacks, Claire briefs the desk roles and Daniel observes. The staff named on the extract play their own positions. The tabletop uses one exercise notice per case, with live service continuing.
- Claire's BRT-RC-20250310-001 runs from her v0.1 draft at 09:12 GMT, through Hannah's red-comment v0.2 at 10:38, to Claire's issued v1.0 at 13:24. The issue separates desk arrival from the owner and who heard the readback, while retaining the spoken, paper and continuing-cover cases.
- “Fairfield cover for 12 March”, GMT thread: (1) 5 March 10:26 Hannah → Claire and Daniel, with Fairfield March shift extract.pdf. (2) 10 March 13:48 Claire → Hannah, Cc Daniel, “Re: Fairfield cover for 12 March”, quoting (1) and attaching Fairfield handover role cards.docx.
- Riverside on 12 March, UTC: Sam receives at 15:53, Leah identifies herself to Hannah at 15:59 after the spoken pass, and Sam leaves at 16:00.
- Coach Yard on 12 March, UTC: Ruth receives at 15:55, initials the pad “RB” at 15:58 and leaves at 16:00. Hannah's 16:03 query finds no named relief readback. FTS-DR-20250312-001 is Hannah's marked paper from this case, with the readback name and time left blank.
- North Hall on 12 March, UTC: Jo receives at 16:06 and acknowledges at 16:07, continuing in the same seat. Coach Yard is the only case without the correct ownership outcome.
- “Coach Yard receipt from Wednesday”, standalone, 13 March 09:06 GMT, Hannah → Claire and Daniel, with Coach Yard receipt sheet.pdf.
- Daniel calls Tom at 10:05 GMT and Ruth at 10:20 GMT on 14 March. Tom understood the initials as acknowledgement on his behalf, while Ruth used them to log her own receipt. The 16:03 query remains a check, with no readback time established.

## Fairfield relief readback decision and Coach Yard replay, March 2025

- At 11:00 UTC on 18 March Daniel, Hannah and Claire agree that the incoming clerk names themself and confirms holding the notice to Hannah. Hannah records the name and time and confirms to the outgoing clerk before that clerk leaves. For continuing cover, use the ordinary desk acknowledgement.
- BRT-MT-20250318-001 is Daniel's issued decision and identical PDF. Claire owns the Support wording, Hannah runs a Coach Yard-only replay on 20 March, and Daniel observes and closes the replay action.
- “Fairfield relief readback decision”, standalone, 18 March 13:12 GMT, Daniel → Claire and Hannah with Fairfield March relief review.pdf. Claire holds the Support note until the replay evidence is compared.
- Coach Yard replay on 20 March, UTC, FTS-DR-20250320-001: Ruth receives at 15:56 and stays past the 16:00 roster boundary. Tom names himself and confirms he holds the notice at 16:01, Hannah confirms that minute and Ruth leaves at 16:02.
- Daniel closes the single replay action on 20 March. Claire posts the Fairfield relief wording for Support on 21 March, keeping continuing cover on the ordinary acknowledgement. Hannah retains the original 12 March record with blank named-readback fields.

## Palmer and Fare Payments weekend demand comparison, June 2025

- PCS-DF-20250612-001 is Louise Turner's 12 June issue for Daniel Jennings and Matthew Pickering; BRT-CP-20250616-001 is Daniel's 16 June first-weekend comparison. The forecast covers 13–15 and 20–22 June. Each weekend has 40 half-open UTC quarters: Friday 16:00–18:00 (8), Saturday 09:00–15:00 (24), Sunday 10:00–12:00 (8). Outside those blocks there are no comparison points.
- Rates are mean eligible Fare Payments attempts/min for the entire quarter. Exclude duplicate retry indications and diagnostics. Both observed weekends have 15 valid minutes in every covered row; observed count equals rate × 15. Use UTC bucket starts as join keys and trace coordinates, with BST one hour ahead.
- Shared trace points below are UTC quarter starts and rates in attempts/min, forecast/observed. For unspecified quarter starts, interpolate each series linearly between adjacent points in the same block, rounding to the nearest integer (halves up); stop at each block's exclusive end.
- 13–15 June Friday: 16:00 1,220/1,150, 16:45 1,720/1,600, 17:45 1,430/1,380. Sunday: 10:00 1,090/1,020, 10:45 1,560/1,460, 11:45 1,290/1,200.
- 14 June Saturday: 09:00 940/900, 10:30 1,260/1,520, 10:45 1,350/1,640, 11:45 2,020/2,200, 12:30 2,500/1,960, 14:45 1,330/1,260.
- 20–22 June Friday: 16:00 1,260/1,210, 17:00 1,760/1,690, 17:45 1,460/1,400. Sunday: 10:00 1,140/1,080, 11:00 1,620/1,530, 11:45 1,400/1,340.
- 21 June Saturday: 09:00 990/940, 10:30 1,360/1,560, 10:45 1,470/1,650, 12:00 2,330/2,240, 12:15 2,400/2,180, 14:45 1,390/1,320.
- The 13–15 June maxima are 2,500 forecast and 2,200 observed; observed/forecast − 1 is −12%. On 14 June the observed peak starts at 11:45 UTC, 45 minutes ahead of the forecast peak starting at 12:30 UTC. Daniel's discarded overlay treated BST observations as UTC, placing the observed maximum at 12:45.
- “June weekend Fare Payments forecast” thread, BST: (1) 9 June 14:12 Daniel → Louise, Cc Matthew, asks for a forecast by 12:00 BST on 12 June; (2) 12 June 10:44 Louise → Daniel, Cc Matthew, “Re: June weekend Fare Payments forecast”, quotes (1) and attaches Palmer June weekend forecast.pdf.
- “Saturday peak readback” thread, BST: (1) 16 June 14:06 Daniel → Louise, Cc Matthew, attaches June weekend demand comparison.xlsx and asks for readback by 12:00 BST on 17 June; (2) 17 June 10:07 Louise → Daniel, Cc Matthew, “Re: Saturday peak readback”, quotes (1) with no new attachment.
- Message-IDs in order for the forecast thread: `<8969b3a7-6a12-4c71-a3fc-a8a82b99a881@brt-booking.example>`, `<6a3e4b98-5f1d-488e-b1e6-d54a904f42a7@palmer-capacity.example>`. Use Louise's existing Palmer dispatch address.
- Message-IDs in order for the readback thread: `<e01b0a22-d149-4b06-8f21-b8d1555e7516@brt-booking.example>`, `<9193e14a-faa6-4933-a211-0c0837e100db@palmer-capacity.example>`.

## Saturday Fare Payments preparation agreement and verification

- The ramp is the first run of four consecutive observed Saturday quarters at or above 1,600 eligible attempts/min. On both 14 and 21 June these start at 10:45, 11:00, 11:15 and 11:30 UTC. Count a quarter as passing only when its start is strictly after recorded readiness.
- Ready means the queue view is open, the watch owner has acknowledged ownership and the first status check is complete. Matthew Pickering starts at 10:45 and acknowledges ready at 11:08 UTC on 14 June; only two ramp quarters pass. On 21 June he starts at 10:00 and acknowledges ready at 10:24 UTC, with Carys recording both events; all four pass with the first 21 minutes after ready.
- Daniel, Matthew and Carys Morgan review at 10:00 UTC on 18 June. Daniel's BRT-MT-20250618-001 v0.1 and Matthew's commented copy use the draft end-of-quarter rule (three of four on 14 June); Matthew's comment corrects it to the start-of-quarter rule (two of four). Daniel's v1.0 and its unchanged PDF carry the agreed rule and the same document reference.
- Matthew retains the worker count and advances Saturday prep by 45 minutes, from 10:45 to 10:00 UTC (11:45 to 11:00 BST) effective 21 June. Friday and Sunday arrangements continue. Carys records the two times, Matthew owns readiness and Daniel verifies the four starts on 23 June.
- Carys publishes the duty notice on 18 June at 14:04 BST, before the ready time is known. Daniel's standalone “Saturday Fare Payments prep for 21 June” follows at 14:24 BST to Carys and Matthew, with Saturday readiness agreement.pdf attached.
- Daniel, Matthew and Carys review both Saturdays at 10:30 UTC on 23 June. BRT-MT-20250623-001 records four of four and Matthew keeping the new Saturday start and worker count; Daniel closes the June action on 27 June.
- Daniel's standalone “21 June readiness evidence” follows on 23 June at 13:18 BST to Matthew and Carys, with Saturday ramp review.csv attached. Carys retains the separate watch timestamp extract for the 27 June close.
- The 20–22 June comparison matches all 40 quarters by UTC bounds. The 21 June observed maximum is 2,240/min at 12:00 UTC and the forecast maximum is 2,400/min at 12:15 UTC.
- Matthew saves the commented v0.1 at 11:16 BST (10:16 UTC), during the 18 June review. Daniel's v1.0 is issued at 12:04 BST and exported to PDF at 12:23 BST.
- The saved evidence email is `Documents/Mail/2025-06-23_21 June readiness evidence.eml`. Its Subject field is “21 June readiness evidence”.

## Fare Payments first closeout spot check

- Anjali commissions the review on 26 August 2025. Matthew's register extract covers Fare Payments changes marked complete 10 July through 22 August inclusive under the issued 9 July guidance. Of eight register rows, six qualify. CHG-4395 (21 August, Receipt display labels) was deferred and CHG-4421 (22 August, Checkout tax label) was withdrawn.
- Each of the five complete-evidence cases has three original entries in Retained closeout entries.md, with stable keys formed by the change reference followed by -F (fallback), -C (first watched checkout) and -R (second-engineer readback). The listed checkout result is Accepted in all five. Each readback explicitly confirms the recorded fallback and observed result for its own change.
- CHG-4172, Receipt display order, 15 July UTC: Matthew confirms previous receipt layout at 19:34 and observes the first checkout at 19:42; Daniel reads back at 19:46. Register Complete at 19:48 UTC references CHG-4172-R.
- CHG-4211, Card retry notice, 23 July UTC: Daniel confirms previous retry notice at 19:14 and observes the first checkout at 19:24; Matthew reads back at 19:27. Register Complete at 19:29 UTC references CHG-4211-R.
- CHG-4263, Fare summary rounding, 31 July UTC: Matthew confirms previous fare summary at 20:02 and observes the first checkout at 20:11; Carys reads back at 20:15. Register Complete at 20:17 UTC references CHG-4263-R.
- CHG-4304, Receipt delivery preference, 7 August UTC: Matthew confirms default receipt preference handling at 19:48 and observes the first checkout at 19:57; Andrew reads back at 20:02. Register Complete at 20:04 UTC references CHG-4304-R.
- CHG-4412, Checkout confirmation copy, 22 August UTC: Daniel confirms previous confirmation copy at 17:46 and observes the first checkout at 17:53; Matthew reads back at 17:56. Register Complete at 17:58 UTC references CHG-4412-R.
- CHG-4368, Checkout receipt link, 20 August UTC: Matthew records rollout end at 20:42 (RR-1) and sets Complete at 20:49 (RR-2, status note “Rollout done; handing to duty”). That night has no retained record of a timed fallback confirmation, first watched checkout or named second-engineer readback.
- The sample has 5 of 6 changes with all three contemporaneous checks and 15 of 18 supported checks: 5 fallback, 5 checkout and 5 readback. The 26 August register export keeps all six historical Complete markers, including CHG-4368. The evidence assessment for its night stays pending, with no inferred result, verifier or timestamp.
- BRT-CD-20250828-001 is Daniel's 28 August workbook. Night covers the eighteen original checklist rows; Follow-up carries the morning and later observations separately. BRT-MT-20250905-001 is Daniel's issued v1.0 findings and unchanged PDF; the marked September 2 working copy is a review of v0.1, BRT-MT-20250902-001.
- Standalone “August closeout sample”, 26 August 09:18 BST, Anjali → Daniel and Matthew, no attachments. Standalone “August closeout findings for duty”, 5 September 14:06 BST, Daniel → Anjali and Matthew, Cc Andrew and Carys, attaching August closeout findings.pdf and August closeout evidence.xlsx separately.

## CHG-4368 follow-up and duty handover

- Andrew's AM-1 is an accepted checkout he observed and recorded on 21 August at 07:12 UTC. Daniel observes an accepted checkout during the controlled service check on 28 August at 09:18 UTC and adds V-1 at 09:32 UTC that day. Both checks speak for their own observation times; neither settles the night of 20 August.
- “Andrew's checkout entry for CHG-4368” thread, BST: (1) 27 August 15:46 Matthew → Andrew, Cc Daniel, asks if Andrew saw the 07:12 result; (2) 28 August 09:07 Andrew → Matthew, Cc Daniel, replies under “Re: Andrew's checkout entry for CHG-4368” quoting (1). Neither has attachments.
- Daniel owns the search for the three missing records. His 5 September 09:45 UTC search of the retained change material and duty handover finds none of them; the evidence task carries to the 19 September 09:00 UTC spot check and the night outcome stays pending.
- Daniel, Andrew and Carys run the 29 August desk trial at 14:00 UTC. Carys initially cannot identify an owner or time from “Duty / before review”; on the second pass she reads back Daniel's name, the three missing night entries and 5 September 09:45 UTC. The board's “Received: Carys” is the trial acknowledgement.
- On 3 September at 10:00 UTC Anjali, Daniel, Matthew and Carys agree the next spot check will inspect one line per open item: change reference, missing evidence, named owner, next check in UTC and timed acknowledgement by the receiving engineer. Receipt acknowledges the handover while the evidence question stays open.
- Daniel leads the 4 September 11:00 UTC department read-through with Anjali, Matthew, Andrew and Carys, using the worked handover and the three dated observation periods. Anjali asks for the acknowledgement and any late evidence at the next spot check on 19 September at 09:00 UTC.

## Fare Payments year-end overflow reservation and November close

- November 2025 close covers all 30 UTC dates. The prior booking covers 16–30 November inclusive (15 booked days). Watch evidence records two activations on three UTC dates, 24 November and 28–29 November (one crossing midnight), leaving 12 booked dates idle.
- Louise Turner issues PCS-DF-20251205-001 on 5 December. It quotes one Fare Payments overflow renewal for 22 Dec 2025 00:00 UTC to 6 Jan 2026 00:00 UTC exclusive; 5 January is the last included date. Existing Palmer duty contact arrangements apply throughout; separate activation charges are outside the quote.
- The quote has one December 2025 expected payment of GBP 1,050 and 15 reserved days at GBP 70/day. By UTC date of cover, 22–31 Dec 2025 are 10 days/GBP 700 and 1–5 Jan 2026 are 5 days/GBP 350. Forecast applies to this quote only; January expected payment for it is zero and there is no settlement evidence.
- Use the UTC date at the inclusive start of each daily interval for usage month. November's closed day count checks the booked-versus-activated distinction; the forward dates and price are from the Palmer quote.
- On 11 December at 14:00 UTC Matthew, Daniel and Andrew read back the duty route and the expiry, with no activation request. The existing route and reservation reference apply through the reporting boundary at 1 January 00:00 UTC.

## Fare Payments December reserve forecast decision and holiday handover

- Richard Fenner, Daniel Jennings, Matthew Pickering and Anjali Shah review the reservation at 10:00 UTC on 19 December. Richard confirms GBP 1,050 once in December's payment forecast, GBP 700 in December's reserved cover and GBP 350 in January 2026's reserved cover. Duty access continues for the whole block.
- Daniel issues BRT-PR-20251219-001 for the review and BRT-MT-20251219-001 v1.0 as the decision record, then exports the latter unchanged to PDF. Richard owns the forecast entries, Matthew owns the holiday duty arrangements and Daniel files the decision and evidence.
- “December overflow reserve forecast”: standalone, 1 December 09:12 GMT, Richard → Daniel, asking for the two month views before the 19 December review.
- “Year-end Fare Payments cover dates” thread, GMT: (1) 3 December 14:18 Daniel → Louise, Cc Matthew, asking for a reply by noon on 5 December; (2) 5 December 10:37 Louise → Daniel, Cc Matthew, “Re: Year-end Fare Payments cover dates”, quoting (1) and attaching Palmer year-end reserve quotation.pdf.
- Message-IDs for the cover-dates thread, in order: `<1b84daf3-f3a8-4466-a8c6-f2a73f1bd62a@brt-booking.example>`, `<35a67168-a5a7-466c-88c4-a1652520970e@palmer-capacity.example>`.
- “December reserve forecast confirmed”: standalone, 19 December 10:42 GMT, Richard → Daniel, Cc Anjali and Matthew, confirming the forecast treatment and the continuing holiday cover.
- “Year-end reserve review papers”: standalone, 19 December 13:06 GMT, Daniel → Richard, Anjali and Matthew, with Year-end reserve decision.pdf and December reserve reconciliation.xlsx attached.

## March 2026 clock change rota and desk readback

- On 29 March at 01:00 UTC, Bristol jumps from 00:59 GMT to 02:00 BST. The local times 01:00–01:59 do not occur. Use dated GMT/BST on the rota and dated UTC for operational records and reports.
- Daniel Jennings covers 28 March 18:00–22:00 GMT, Andrew Cartwright covers 28 March 22:00 GMT to 29 March 07:00 BST, and Daniel returns for 29 March 07:00–11:00 BST. Andrew's dated UTC endpoints are 28 March 22:00 and 29 March 06:00, 8 hours apart. Matthew Pickering is Andrew's agreed relief only; escalation is current primary, named relief if agreed, then Anjali Shah if unanswered.
- The unissued rota draft pencils in one 29 March 01:15 local Fare Payments watch receipt check. At the 27 March 12:30 GMT readback Daniel, Andrew and Carys Morgan confirm 02:15 BST (01:15 UTC) for that check, Andrew retaining the watch and Carys to name herself and acknowledge in UTC. Daniel issues BRT-OW-20260327-001 after the readback.
- “Clock change weekend cover” thread, GMT: (1) 16 March 10:18 Andrew → Daniel, Cc Carys; (2) 19 March 11:06 Daniel → Andrew, Cc Carys, subject “Re: Clock change weekend cover”, quoting (1). Neither has attachments.
- “March clock change sheet for the desk”, standalone 27 March 14:38 GMT, Daniel → Andrew, Carys and Matthew, Cc Anjali; attaches March clock change duty.pdf only.

## March clock change watch and Monday evidence check

- Andrew opens the overnight watch on 28 March at 22:00 UTC. Carys reads back the Fare Payments check cutoff and gives named receipt on 29 March at 01:15 UTC (02:15 BST); her receipt does not transfer watch ownership. Daniel accepts the watch at 06:00 UTC (07:00 BST) on 29 March.
- The retained Fare Payments monitoring CSV has three completed five-minute windows on 29 March UTC: 00:40–00:45, 01:10–01:15 and 05:40–05:45, each 5 successful of 5 scheduled probes. Andrew records those dated cutoff times in the duty notes; Carys's receipt is separately recorded only for the middle check.
- On Monday 30 March Daniel matches all three by service and dated UTC cutoff (the export's window end and the duty line's cutoff), zero minutes apart with no time conversion. The 06:00 UTC change of watch is a rota boundary and has no corresponding cutoff in this extract.
- At 13:00 BST on 30 March Daniel, Andrew and Carys close the moved check. Daniel issues BRT-MT-20260330-001 v1.0 and its unchanged PDF and keeps the unedited UTC export with the duty records and paired labels in desk guidance.
- “March duty review and cutoff evidence”, standalone 30 March 14:36 BST, Daniel → Anjali, Cc Andrew and Carys; attaches March duty review.pdf and the separate March watch reconciliation.csv.

## March–May post-incident report checkpoint

- Daniel Jennings and Anjali Shah meet privately on 1 June 2026 at 10:00 BST (09:00 UTC) under the objective agreed in BRT-MT-20260223-001. Count Daniel's required first reports once by Europe/London closure date, 1 March–31 May inclusive; use first formal issue UTC and the inclusive next-working-day cutoff at 17:00 UK local.
- Bristol uses England and Wales bank holidays. The workbook calendar covers 1 March–1 June and includes 3 April Good Friday, 6 April Easter Monday, 4 May Early May bank holiday and 25 May Spring bank holiday. Source: GOV.UK, UK bank holidays (England and Wales).
- Shared anonymous register values below are closure date → due date (17:00 UK local) → first formal issue UTC, all in 2026. The due-time offset is GMT through 28 March and BST from 29 March; all rows are on time except PR-K74.
  - PR-F18: 6 March → 9 March → 9 March 11:42 UTC. PR-M53: 13 March → 16 March → 16 March 16:56 UTC. PR-Q26: 27 March → 30 March → 30 March 15:54 UTC.
  - PR-L81: 2 April → 7 April → 7 April 15:10 UTC. PR-D42: 14 April → 15 April → 15 April 14:32 UTC. PR-V67: 24 April → 27 April → 27 April 15:58 UTC.
  - PR-A35: 1 May → 5 May → 5 May 12:23 UTC. PR-T60: 12 May → 13 May → 13 May 16:00 UTC (exactly on time). PR-K74: 22 May → 26 May → 26 May 16:25 UTC. PR-N29: 28 May → 29 May → 29 May 12:52 UTC.
- The 1 June morning cut has no qualifying closures on 29–31 May and no pending issues. March is 3/3, April 3/3 and May 3/4 on time; total 9/10 (90%), 5 percentage points below the March–August objective of at least 95%. The objective is assessed after August closes and the last applicable next-working-day deadline has passed.
- BRT-PD-20260601-001 is Daniel's deadline workbook. BRT-MT-20260601-001 is Anjali's issued meeting record and its unchanged PDF. Daniel owns checking the named publisher's timed, explicit acceptance before leave, including when the remaining evidence is owned separately; if still unclaimed he raises it with Anjali before signing off.
- Standalone “June checkpoint preparation”, 18 May 09:14 BST, Anjali → Daniel, no attachments. Standalone “June checkpoint figures”, 1 June 09:25 BST, Daniel → Anjali, attaches March to May report timings.csv only. Standalone “June checkpoint note for your file”, 1 June 11:24 BST, Anjali → Daniel, attaches June checkpoint record.pdf only.

## Spring bank holiday report handover

- The report represented privately as PR-K74 closed Friday 22 May at 13:55 UTC. Daniel saved a draft at 14:40 UTC and left BRT-NH-20260522-001 at 16:42 BST for Andrew as Tuesday 26 May duty recipient while Daniel was on leave. It gave the due time, the outstanding impact-evidence wording check and a suggested 26 May 15:00 BST check, with no named publisher or timed acceptance.
- Andrew had received the duty note without committing to publish before Daniel went away. On 26 May he found publication unclaimed, took it on and made the first formal issue at 17:25 BST (16:25 UTC), 25 minutes after the 17:00 BST (16:00 UTC) deadline. Daniel returned 27 May and checked the distinction with Andrew.
- “Tuesday report issue time” thread on 27 May BST: (1) Daniel → Andrew, 09:19, asks about first formal issue and ownership; (2) Andrew → Daniel, 10:06, “Re: Tuesday report issue time”, quotes (1) and confirms both points. Neither has attachments.

## Duty read-through for report publication cover

- Daniel leads a 1 June 14:30 BST practice with Andrew Cartwright and Carys Morgan using BRT-RB-20260601-001. The practice starts with one outstanding impact-evidence check on Friday and a Tuesday deadline of 17:00 BST (16:00 UTC); in the first pass Andrew offers the evidence check only and Carys spots the missing publisher, then Andrew explicitly accepts publication with the deadline and Daniel checks the reply.
- Standalone “Report handover slides for duty”, 1 June 15:18 BST, Daniel → Andrew and Carys, attaches Report publication handover.pptx only. The exercise material omits the appraisal figures and report identifiers.

## SVC-17 June reassessment and production holds

- Daniel Jennings, Matthew Pickering and Anjali Shah meet on 2 June 2026 at 10:00 UTC (11:00 BST). The April decision BRT-CD-20260407-001 is historical; the June attempt-based allowance starts afresh on 1 June.
- June cut is [1 June 00:00, 2 June 08:00) UTC at 99.9%. The first 24 hours have 24,000 eligible attempts, 24 allowed and 4 used; the next 8 hours have 16,000, 16 and 2. Total 40,000 attempts, 40 allowed, 6 used (15% of allowance) and 34 remaining (85%); observed failure share is 0.015%.
- Anjali permits a paper tabletop for Receipt resend link only. Production dates stay held for Checkout saved-card prompt, Receipt resend link, Pending-payment banner and Wallet button placement.
- Matthew issues BRT-CQ-20260602-001 for the 2 June queue. Anjali's decision BRT-CD-20260602-001 is v0.1 with comments and v1.0 as issued Word and unchanged PDF. The issued Word file is saved at 14:22 BST and its PDF at 14:38 BST.
- Any subsequent production scheduling requires a further recorded Operations decision, a fresh June budget cut and a plan for a timed fallback confirmation, timed first watched checkout outcome and named, timed second-engineer closeout readback. A rollout-end stamp is a separate record.
- Standalone “June figures for SVC-17”, 2 June 10:18 BST, Daniel → Anjali and Matthew, attaches fare_payments_june_mtd.csv. Standalone “SVC-17 June decision and budget”, 2 June 14:53 BST, Anjali → Daniel and Matthew, Cc Claire Hutchinson, attaches SVC-17 June decision.pdf and fare_payments_june_mtd.csv.

## Receipt resend link tabletop and evidence readback

- On 5 June at 10:30 UTC (11:30 BST), Matthew acts as the desk user and Daniel observes. A paper request for booking 2814 is paired with two receipt cards, 2814 and decoy 2841, both labelled “Sent”; no actual link or email is used.
- The wording alone cannot distinguish the two cards on the first pass. With reference readback on the second pass Matthew matches 2814 and rejects 2841. The tabletop establishes a paper reference check; actual destination, delivery and live fallback remain unverified.
- Standalone “Receipt resend tabletop readout”, 5 June 14:04 BST, Daniel → Anjali and Matthew, attaches Receipt resend observations.md.
- At 10:30 UTC on 10 June, Daniel, Matthew and Anjali read back the gaps under BRT-MT-20260610-001. Matthew owns fallback planning and finding a named second reviewer; Daniel owns the watched outcome plan and fresh budget cut. All four production dates remain held.

## Westbury July desk pack enquiry

- “Receipt note for the July desk pack” thread, BST: (1) 9 June 10:06, Stephen Cartledge → Claire Hutchinson, Cc Daniel, asks about adding the resend-link instruction before the 12 June noon print cutoff; (2) 12 June 09:41, Claire → Stephen, Cc Daniel, “Re: Receipt note for the July desk pack”, quotes (1). Neither email has attachments.
- Claire's 11 June internal Support answer and 12 June reply retain the current desk instructions and existing Support route for missing receipts. The proposed link is under review and Support gives no availability or training date.

## Fare Payments shadow reads and display review, 19–20 August 2026

- Matthew Pickering verified the normal pool, comparable workload mix and no write/post route before the 19 August 09:00–09:30 UTC (10:00–10:30 BST) window. The usual production path stayed in place. No live stop signal was observed and Matthew stopped on schedule.
- Eligible/compared by half-open ten-minute UTC band from 09:00: 640/58, 810/73, 950/85. Total 2,400/216 (9.0%); the 2,184 unselected jobs have no comparison disposition.
- Daniel's trailing 15-minute p95 of one-minute eligible attempt rates at 09:00/09:15/09:30 UTC was 1,960/2,016/2,044 per minute. Against the comparable 2,800/min ceiling these are 30%/28%/27% headroom. The 25% floor corresponds to 2,100/min and was not breached. PCS-DF-20260820-001 is Louise's finding on this window; PCS-DF-20260818-001 covered the earlier hourly bands.
- Daniel, Matthew and Anjali reviewed retained displays at 11:00 UTC on the 19th and first found three display flags after the window had closed. The disposition is 213 initial matches, two matches after alignment and one unexplained display; the evidence concerns display agreement only.
- Review-only labels R-41/R-76/R-93 have signed initial offsets (shadow minus primary) +48/−36/+22 seconds and shared observation times 09:08:00/09:17:36/09:24:00 UTC on 19 August. The aligned offsets are all zero; R-93 still differs, with its displayed value's lineage unconfirmed.
- “Observation times on three shadow pairs”: 19 August 12:18 BST, Daniel → Louise Turner, Cc Matthew, with Display offsets - first view.png; “Re: Observation times on three shadow pairs”: 14:07 BST, Louise → Daniel, Cc Matthew, quotes the request and reports the two matches and R-93 outstanding.
- “Palmer observations for the shadow window”: 20 August 11:24 BST, Louise → Daniel and Matthew, standalone dispatch with Palmer shadow window observations.pdf (PCS-DF-20260820-001).

## Fare Payments operations readout and handover, 21–28 August 2026

- BRT-MT-20260821-001 is reserved in v0.1 for the 21 August issue of Daniel's record of the 19 August review. Matthew comments on 20 August; Daniel issues v1.0 on 21 August after the 10:30 UTC (11:30 BST) Operations meeting with Anjali Shah, Matthew Pickering and Andrew Cartwright. The PDF is an unchanged export of v1.0.
- Anjali confirms on the 21st that the trial ends without an extension. The normal reconciliation release (including write/post) and next Faregate rollout tranche remain held under BRT-CD-20260713-001. Daniel retains R-93 as unexplained; follow-up in this period is limited to retained evidence.
- “Friday room and screen”: 20 August 14:32 BST, Andrew → Daniel, standalone room change for the 21 August 11:30 BST meeting; remote invite unchanged.
- “August shadow review for Operations”: 21 August 13:10 BST, Daniel → Anjali, Matthew and Andrew, standalone dispatch with August shadow readout.pptx (BRT-RB-20260821-001) and the separate Shadow read dispositions.xlsx (BRT-SR-20260820-001).
- On 28 August at 15:00 BST Andrew reads back the unchanged duty posture to Daniel, who keeps R-93. “Fare Payments handover readback”: 15:06 BST, Andrew → Daniel, standalone confirmation.

## Passenger Identity quarterly exercise access and approval-copy routing, 1–4 September 2026

- The October 2024 role rule still applies. The September review rechecks the three January preflight actions in the exercise record: read the request, record and read back the practice decision, see both verification results. It measures no restoration time and changes no live access.
- On 3 September Emma Wilkinson witnesses Andrew Cartwright's check with Daniel Jennings. In UTC: Emma sees the primary's control copy at 09:58; the exercise role switches to Andrew at 10:00; Andrew reads at 10:01, records and reads back at 10:03, and sees both results at 10:05. All 3 pass.
- The 3 September post-switch copy goes only to Emma at 10:04 UTC. Andrew sees no copy through his 10:08 UTC check despite being able to reopen his decision. Daniel issues the comparison workbook BRT-AR-20260904-001 on 4 September.
- Standalone mail, BST: 1 September 09:22 “September Identity access review”, Emma → Andrew and Daniel, Cc Carys Morgan, no attachment; 4 September 11:02 “Identity recipient check for review”, Daniel → Emma and Andrew, Cc Carys, attaches Identity access and recipients.xlsx.
- Standalone office mail, BST: 2 September 15:14 “Locker key for the spare headset”, Matthew → Daniel and Carys, no attachment. The key is in Operations reception from 3 September 09:30 BST and due back before 12:30 BST.

## Passenger Identity holiday cover readback and close, 8–11 September 2026

- Two standalone exercise-request emails, BST, both from Carys to Daniel and Emma with no attachments: (1) 8 September 11:00 “Exercise request - held sign-in check” (PI-COVER-17); (2) 9 September 11:10 “Exercise request - verification review” (PI-COVER-18).
- PI-COVER-17, 8 September UTC: logged 10:00, Andrew accepts sole decision ownership at the two-minute trigger at 10:02, records the decision at 10:03; the automatic copy reaches Emma only at 10:04. Andrew sees no copy at 10:07 and this handover stays open in the exercise record.
- PI-COVER-18, 9 September UTC: logged 10:10, Emma explicitly transfers at 10:11 and Andrew accepts in the record in the same minute before deciding at 10:12. Emma alone gets the automatic copy at 10:13 and uses a witnessed manual relay at 10:14. Andrew receives the copy and reads back the reference and decision at 10:15.
- On 10 September at 10:00 UTC Emma, Andrew, Carys and Daniel agree to close the exercise handover at the named holiday holder's timed receipt. PI-COVER-18 meets that condition at 10:15 UTC on 9 September. The automatic route remains open for follow-up, separate from sole ownership of the decision.
- Daniel reserves BRT-MT-20260910-001 for his draft v0.1 and issues v1.0 on 10 September; the unchanged PDF keeps the reference, version and evidence table. Standalone “Quarterly Identity access review pack”, 10 September 13:18 BST, Daniel → Anjali and Emma, Cc Andrew and Carys, attaches Quarterly access review.pdf and Identity access and recipients.xlsx.
- Emma publishes the holiday duty desk guidance on 11 September. At her 14:00 UTC follow-up the automatic route is still open, pending witnessed automatic receipt by named cover after an exercise role change.

## Passenger Identity November availability close, 2–10 December 2024

- One scheduled end-to-end sign-in outcome per UTC minute. November is [1 Nov 00:00, 1 Dec 00:00) UTC, with 43,200 eligible minutes and a 99.9% target. Interval starts are inclusive and ends exclusive.
- The recovery-in-November export has two outages: 31 Oct 23:54–1 Nov 00:08 UTC (14 minutes) and 18 Nov 07:42–08:13 UTC (31 minutes). October's issued table already carries the first six minutes of the overnight event, up to 1 Nov 00:00 UTC.
- BRT-AV-20241202-001 is Daniel's 2 Dec flash: 45 provisionally charged minutes (14 + 31), giving 99.895833…% (99.90% at two decimals). Emma's marked copy on 3 Dec preserves that issue and its values, with her review comments dated separately.
- Daniel's BRT-AB-20241204-001 bridges the flash to November's 39 failed minutes (45 − 6 = 8 + 31). Matched sign-in outcomes cover all 30 days at 1,440 minutes each; failures fall on 1 Nov (8) and 18 Nov (31). November has 43,161 successful and zero unobserved minutes.
- November's exact calculation is 1 − 39/43,200, or 99.909722…% (99.91% at two decimals). Compare before rounding: 99.9% allows exactly 43.2 failed minutes; 39 passes with 4.2 minutes of arithmetic headroom.
- Anjali Shah, Emma Wilkinson and Daniel Jennings meet 9 Dec at 10:00 UTC. In BRT-MT-20241209-001 Anjali confirms the pass, authorises publication of 99.91% and retains the issued October table. Daniel issues BRT-AV-20241210-001 on 10 Dec, superseding the November flash.
- Standalone “November Identity close review”: 2 Dec 09:08 GMT, Anjali → Daniel and Emma, no attachment. The review is booked for 9 Dec at 10:00 UTC.
- Flash thread, GMT: (1) 2 Dec 11:24 “Identity November flash for review”, Daniel → Emma and Anjali, attaches November Identity - Flash.pdf; (2) 3 Dec 13:41 “Re: Identity November flash for review”, Emma → Daniel and Anjali, quotes (1) and attaches November Identity - Emma marks.pdf.
- Standalone “November Identity figures for Monday”: 5 Dec 14:17 GMT, Daniel → Emma and Anjali, attaches November Identity reconciliation.xlsx for the review.
- Standalone “November Identity report and daily figures”: 10 Dec 10:31 GMT, Daniel → Anjali and Emma, Cc Claire Hutchinson, attaches November Identity availability.pdf and the separate November Identity daily figures.csv.
- Support thread, GMT: (1) 11 Dec 09:06 “Identity figure for the Support brief”, Claire → Daniel and Emma; (2) 11 Dec 10:14 “Re: Identity figure for the Support brief”, Daniel → Claire, Cc Emma, quotes (1). No attachments.

## Passenger Identity checks before month-end publication, from December 2024

- Anjali agrees the check at the 9 Dec review; Emma publishes the procedure on 12 Dec after an 11 Dec read-through. Begin with the December reporting window, whose next cutoff is 1 Jan 2025 00:00 UTC. The actual check remains ahead as of 13 Dec.
- The duty team saves the previous month's still-open sign-in outages at the UTC cutoff; incoming duty saves early recoveries. Emma matches the entries and verifies the cut with Daniel, who checks both postings, keeps unobserved minutes visible and refers any unresolved crossing to Anjali before circulation.
- Standalone “January Identity close cover”: 13 Dec 09:44 GMT, Andrew Cartwright → Daniel and Emma, no attachment. Andrew confirms both capture responsibilities are in the duty handover.

## Fairfield normal ticketing tabletop, 17–25 November 2025

- Hannah Cartwright, Daniel Jennings and Claire Hutchinson run the paper exercise on 24 November, 10:00–10:35 GMT. Hannah receives the exercise all-clear from Fairfield Operations at 10:05 UTC. It clears the operating mode and supplies no evidence of individual issue.
- Hannah's 20 November registers are FTS-DR-20251120-001 (intake) and FTS-DR-20251120-002 (issue evidence). T41 and T42 are North Hall (I41 and I42 appear in reverse order in the issue extract), T43 is Station Road, T44 is Coach Yard, T45 is South Hall and T46 is Riverside.
- T41–T44 match I41–I44 by printed intake reference. T45's intake slip is untouched in the unstarted tray. T46 has an intake receipt and a torn “prepared” slip without an issue reference or completion line. A matching original issue copy or register entry confirming completion would establish issue.
- In the old all-six paper walk, T41 reaches the normal issue step at 10:18 UTC, demonstrating one would-be duplicate. The same route exposes all four confirmed issued items to reissue. T46 is an additional unresolved risk. No additional tickets are printed.
- At 10:23 UTC Hannah sends only T45 to the ordinary queue, keeps the four matched items with closed continuity records and retains T46 in the reconciliation sleeve. The marked handover sheet is FTS-DR-20251124-001. Daniel's workbook is BRT-TI-20251124-001.
- Standalone mails (GMT): 17 Nov 09:24 “Fairfield return tabletop”, Hannah → Daniel and Claire; 20 Nov 09:08 “Small room speaker on Monday”, Andrew → Daniel.
- Standalone “Fairfield exercise paper pack”, 20 Nov 11:26 GMT, Hannah → Daniel and Claire, with Fairfield exercise intake receipts.pdf and Fairfield exercise issue copies.pdf attached separately.

## Fairfield wording for a held receipt, 27–28 November 2025

- Wording thread (GMT): (1) 27 Nov 10:06 “Fairfield wording for a held receipt”, Claire → Hannah, Cc Daniel, with Riverside desk wording - draft.txt attached; (2) 27 Nov 14:12 “Re: Fairfield wording for a held receipt”, Hannah → Claire, Cc Daniel, quoting (1) with no new attachment.
- At 10:30 GMT on 28 November Daniel, Hannah and Claire review the 4/1/1 outcome (BRT-MT-20251128-001). Hannah keeps the original request and owns the update by 14:30 GMT, Claire issues the words to desk staff and Daniel files the evidence. The wording gives a time for news, asks the person not to apply again and leaves the issue outcome open.
- Standalone “Fairfield return exercise records”, 28 Nov 12:05 GMT, Daniel → Hannah and Claire, with Fairfield return decision record.pdf and Fairfield issue reconciliation.xlsx attached separately.
- At the 14:30 GMT wording replay, T46 remains unverified and Hannah uses the still-checking reply, giving 16:00 GMT for the next exercise update. The exercise file closes with the ticket state unresolved.

## Faregate cutback evidence review, 15–24 July 2026

- All attempt windows are July 13 UTC, start-inclusive/end-exclusive, by attempt start. The retained time-bound export covers [08:07, 08:41); the separate post-recovery watch is outside it. Both archived exports apply the issued review's eligibility and matched incident failure rules.
- Five-minute export subtotals (eligible/failed): [08:07, 08:25) 2,540/230, [08:25, 08:30) 750/60, [08:30, 08:41) 1,510/22. The two edge rows are clipped to the incident window.
- In the crossing bucket, the time-only minute export gives [08:25, 08:29) 590/53 and [08:29, 08:30) 160/7. The retained routing summary flags both routes in this bucket without counts or join keys. Neither export ties eligibility and outcome to a route for each attempt; splitting on the clock cannot recover route denominators.
- At 12:00 UTC (13:00 BST) on July 17 Matthew brings Daniel [08:07, 08:29) 22 min, 3,130 eligible/283 failed (9.04%), and [08:29, 08:41) 12 min, 1,670/29 (1.74%). Together they give 4,800/312 (6.50%). These are clock-window rates.
- Daniel's July 16 unissued BRT-IR-20260716-001 v0.1 treated the whole crossing bucket as old route. Matthew marked that same version on July 17 before Daniel withdrew it. The later-all scenario gives 2,540/230 versus 2,260/82, the earlier-all scenario gives 3,290/290 versus 1,510/22; keeping the bucket separate accounts for all three subtotals. These are allocation cases using clock proxies, with no measured route rate.
- On July 24 at 10:30 UTC (11:30 BST), Anjali Shah, Daniel Jennings and Matthew Pickering close the evidence review and leave the effect of the cutback undetermined. Matthew must supply old/new eligible attempt and incident failure counts before the next staged rollout review, aligned to the same half-open one-minute UTC windows and common eligibility, with unassigned counts and coverage explicit. Anjali owns the decision to put the review back on the agenda.
- Daniel's issued investigation addendum is BRT-IR-20260724-001 v1.0, citing the separate July 14 report BRT-IR-20260714-001. The DOCX and PDF are the same issue. BRT-SC-20260720-001 is the separately attached sensitivity workbook.
- “Faregate counts for Friday”: July 15 at 10:06 BST, Daniel → Matthew, standalone request. “Thursday duty board in the small room”: July 20 at 09:12 BST, Andrew → Daniel, standalone room note.
- “Faregate comparison at the cutback” thread, July 17 BST: (1) 13:00 Matthew → Daniel with faregate_incident_windows.csv and faregate_cutback_minutes.csv; (2) 14:16 Daniel → Matthew, “Re: Faregate comparison at the cutback”, quotes (1) and withdraws the draft.
- “Faregate follow-up papers”: July 24 at 14:24 BST, Daniel → Anjali and Matthew, standalone closeout with Faregate investigation addendum.pdf and Faregate cutback sensitivity.xlsx attached.

## RJS archive trial booking and matched-load plan, 24 September 2024

- Daniel joins the 10:00 BST call. Patrick Sutcliffe and Sanjay Mehta confirm the isolated windows for 1 October at 15 minutes and 3 October at 10 minutes, both 09:00–11:00 UTC; at 08:50 UTC both check isolation and an empty archive queue.
- Both windows are planned at 120 issued requests/min, 90 read enquiries and 30 write requests. Count actual requests issued by the load source in half-open UTC intervals; do the coverage comparison at the common end reference, 11:00 UTC.
- “RJS archive witness booking”, standalone, 24 September 11:11 BST, Patrick → Sanjay, Cc Daniel, attaches RJS archive witness booking.pdf (RJS-WS-20240924-001, issued 24 September).

## October ticket archive trial coverage and intake readback, 1–4 October 2024

- 1 October: A-4621 starts 10:45, finishes 10:52 and is restorable through 10:43 UTC. 3 October: A-4657 starts 10:50, finishes 10:56 and is restorable through 10:48 UTC.
- Both sets are eligible at 11:00 UTC; the separate coverage ages are 17 and 12 minutes. The trial target is 15 minutes inclusive, so 17 is over and 12 is within. Age uses the coverage marker; write completion determines eligibility.
- Actual intake: 1 October 120/min throughout; 3 October 120/min up to 10:40 UTC, then 80/min to 11:00. In each ten-minute interval the plan is 1,200; normal actuals are 900 reads + 300 writes, each of the two reduced intervals 600 + 200. Day totals are 14,400 and 13,600, with the second 800 below plan.
- First-read thread, BST, 3 October: (1) “October archive point first read”, 12:24, Sanjay → Anjali, Cc Daniel, no attachment; (2) “Re: October archive point first read”, 13:51, Daniel → Sanjay and Anjali, quotes (1) and attaches Archive intake variance.csv.
- BRT-RP-20241003-001 identifies Daniel’s 3 October workbook; Patrick issues the witness observations as RJS-WS-20241004-001 on 4 October.
- 4 October 10:00 UTC review: Anjali Shah, Daniel Jennings, Sanjay Mehta, Patrick Sutcliffe and Claire Hutchinson. Anjali retains both observations and defers the interval decision because delivered loads differed; the cause of the five-minute coverage difference is undetermined.
- For the next trial, Patrick and Sanjay read actual intake back by ten-minute UTC interval before comparing recovery points. A mismatch or missing interval holds the comparison; the next date is open. Claire keeps the existing operator wording and no live interval or recovery term changes are authorised.
- “October archive review for Operations”, standalone, 4 October 12:43 BST, Daniel → Anjali, Claire and Sanjay, attaches October archive review record.pdf (BRT-MT-20241004-001, issued 4 October) and Archive set and coverage checks.xlsx.

## Westbury outstanding refund submissions, 22–23 October 2025

- Follow only the eight awaiting submission at the 21 October 10:00 UTC cutoff. At Matthew's 22 October 12:00 UTC check, six have confirmed submission on 22 October UTC and two have scheduled times only. Matthew's internal BRT-RF-20251022-001 v0.1 counts any time (8 submitted, 0 pending); Daniel's v0.2 corrects that same snapshot to 6 confirmed and 2 pending.
- Matthew and Daniel check again at 12:00 UTC on 23 October: both remaining confirmations record 23 October UTC as the actual submission date, for eight confirmed and zero pending. Matthew's submission-day export has two aggregate rows: 22 October = 6 and 23 October = 2.
- Use the existing indicative 3–5 UK working days, with submission day as day zero. For 22 October the working days are 23, 24, 27, 28 and 29, so the window is 27–29 October. For 23 October they are 24, 27, 28, 29 and 30, so the window is 28–30 October. Westbury local dates apply; 25–26 October are the weekend, with the clock change on the 26th.
- BRT-CU-20251022-001 is Claire's 22 October checkpoint notice. It gives a window for the six confirmed submissions only and promises recheck at 12:00 UTC on the 23rd, with an update by 14:00 UTC.
- “Westbury Wednesday refund checkpoint” thread, BST: (1) 22 October 14:47, Claire → Stephen, Cc Daniel, attaches Westbury refund checkpoint notice.pdf; (2) 23 October 14:31, “Re: Westbury Wednesday refund checkpoint”, Claire → Stephen, Cc Daniel, quotes (1) and confirms the two newly verified submissions, with no new attachment.

## Westbury post-window refund enquiry and handoff, 30–31 October 2025

- The Westbury desk's day-five check closes at 17:00 GMT on 30 October. At 17:05 GMT the desk hears that arrival is still not visible for one of the two 23 October submissions; the check is a desk follow-up point, not a bank deadline. Stephen documents the enquiry in WCC-RQ-20251030-001.
- “Westbury refund arrival query” thread, GMT: (1) 30 October 17:17, Stephen → Claire, Cc Daniel, attaches Westbury refund enquiry summary.pdf; (2) 31 October 09:08, “Re: Westbury refund arrival query”, Claire → Stephen, Cc Daniel, quotes (1) and accepts the enquiry in Support, with no new attachment. Claire promises an update by 31 October 15:00 GMT.
- At the 31 October 10:00 GMT readback, Daniel and Stephen close the submission check for all eight. BRT-MT-20251031-001 and the unchanged departmental PDF record the decision. Claire retains the separate arrival enquiry in the existing Support route, with arrival unverified.
- Standalone “Westbury refund arrival update Friday”, 31 October 14:42 GMT, Claire → Stephen, Cc Daniel, no attachment. The next Support update is due 3 November at 12:00 GMT; the enquiry remains open.

## Fare Payments January overflow use and settlement check

- For PCS-DF-20251205-001, both Matthew's watch extract and Palmer's extract show 5 January 2026 23:10 accepted, 23:18 active and 23:48 released (UTC). Daniel and Matthew recovered the duty evidence on 6 January. The booking expired at 00:00 UTC on 6 January, 12 minutes after release; there was no later use.
- Palmer's saved “Overflow charging terms” revision dated 22 December 2025 applies to this booking. For the usage line the rate is GBP 2.40 per whole elapsed minute from active confirmation to release. The 8 minutes between acceptance and active confirmation are outside metered use.
- Louise's PCS-US-20260108-001 v1.0, issued 8 January, uses acceptance to release (38 minutes, GBP 91.20). Her replacement v2.0, issued 15 January, keeps the statement reference but changes the start to active confirmation (30 minutes, GBP 72.00). BRT-CP-20260115-001 checks the two lines; the correction is −8 minutes and −GBP 19.20.
- Operations met on 15 January at 14:00 UTC (Anjali Shah, Matthew Pickering, Andrew Cartwright and Daniel Jennings). Andrew will check the acceptance, active confirmation and release evidence on the next applicable call in the existing duty record. Capture the request separately if its time differs; ask for confirmation if a timestamp is missing. Matthew helps resolve missing confirmations.
- On 16 January Richard Fenner checks the separate Finance payment record BRT-PAY-20251223-001 for GBP 1,050 paid to Palmer on 23 December 2025. January's GBP 350 is reserved-cover allocation under the same payment. Richard routes only the corrected GBP 72.00 usage charge for settlement; usage payment is still pending at close.
- Standalone, 8 January 09:28 GMT, “Palmer January usage statement”, Louise Turner → Daniel, Cc Matthew, attaches Palmer Fare Payments usage statement.pdf. Use Louise's existing Palmer dispatch address.
- Correction thread, GMT. (1) 9 January 11:16, “Billable start on 5 January”, Daniel → Louise, Cc Matthew, attaches Fare Payments clock match.csv and asks for the replacement by 15 January noon GMT. (2) 15 January 09:24, “Re: Billable start on 5 January”, Louise → Daniel, Cc Matthew, quotes (1) and attaches only Palmer Fare Payments usage revised.pdf.
- Settlement thread, GMT. (1) 16 January 09:32, “January overflow settlement papers”, Daniel → Richard, attaches Palmer Fare Payments usage revised.pdf and January overflow usage check.xlsx. (2) 16 January 11:06, “Re: January overflow settlement papers”, Richard → Daniel, replies without quoting and attaches December reserve payment extract.txt.
- Correction thread Message-IDs in order: `<72bc1936-7689-4fdb-85ee-e45b527f4849@brt-booking.example>`, `<06502d20-dd54-425e-93b8-c3f0e5436ac9@palmer-capacity.example>`.
- Settlement thread Message-IDs in order: `<529e619a-b4e1-43f2-8ad3-d78148953c64@brt-booking.example>`, `<172c7997-e0ef-421a-bc9f-480a6a2ba620@brt-booking.example>`.

## Fare Payments duty handover receipt check, 16–19 September 2025

- Sample one row per exchange. Times here are 2025 UTC, in order of scheduled slot, dispatch, timed reply and next check. The rota export shows scheduled times in BST (UTC+1).
- 16 September 09:00: Matthew → Andrew, settlement-summary arrival. Sent 08:53; Andrew replied 09:02 and owned the 11:00 check.
- 16 September 15:00: Andrew → Carys, receipt delivery tally. Sent 14:54; Carys replied 15:00 and owned the 16:00 check.
- 17 September 09:00: Carys → Daniel, second reconciliation summary arrival. Sent 08:55; Daniel replied 09:01 and owned the 10:30 check.
- 18 September 15:00: Daniel → Carys, attempt to hand over the three CHG-4368 night evidence searches. Sent 14:54; no reply. Daniel retained and performed the 15:30 check. Count the three unresolved evidence lines as one sampled exchange.
- On 18 September Daniel's provisional 4 of 4 wrongly used 15:30 as the fourth reply. Carys marked it as a next check on 19 September. BRT-HR-20250919-001 counts the three recorded replies across four rows and keeps the fourth reply cell blank.
- On 19 September at 09:00 UTC Anjali reviewed the sample with Daniel, Carys and Andrew, revised the count to 3 of 4 and authorised the 22–25 September trial. BRT-CD-20250919-001 v1.0 is her issued DOCX and its unchanged PDF export.
- Andrew interviewed Daniel and Carys separately from the count at 09:15 UTC on 19 September. Daniel said he made the 18 September 15:30 check; Carys read the outgoing entry as information and supplied no dated reply. Date both accounts as interview information.
- Daniel found none of the three 20 August night records on 18 September at 15:30 UTC or on 26 September at 08:30 UTC. The night outcome stays pending and Daniel retains the searches, next due 3 October 09:00 UTC unless evidence arrives sooner. AM-1 and V-1 retain their original dates and scope.
- Standalone, 16 September 09:18 BST, “Friday handover receipt check”, Anjali → Daniel and Carys, Cc Andrew and Matthew. Standalone, 19 September 11:38 BST, “Friday receipt check papers”, Daniel → Anjali, Andrew, Carys and Matthew, attaching September receipt correction.pdf and Fare Payments receipt check.xlsx as separate files.

## Fare Payments next-check ownership trial and adoption, 22–26 September 2025

- 22–25 September each had a 14:30 UTC trial slot. Keep the next check with the outgoing engineer until the incoming engineer records a timed reply with name, item and next check; any check due while waiting stays with the outgoing engineer.
- 22 September Andrew → Daniel, receipt delivery tally. Sent 14:26 UTC; replied 14:30; Daniel took the 15:00 check. 23 September Daniel → Matthew, second reconciliation summary arrival. Sent 14:25 UTC; replied 14:30; Matthew took the 15:10 check.
- 24 September Matthew → Carys, settlement-summary watch. Sent 14:27 UTC; Matthew initialled his 14:33 check during the wait; Carys replied at 14:36 and took the 15:00 follow-up. Matthew held the check from the 14:30 slot up to the reply six minutes later.
- 25 September Carys → Andrew, receipt delivery tally. Sent 14:28 UTC; replied 14:30; Andrew took the 15:15 check. The four delays past the scheduled minute were 0, 0, 6 and 0 minutes, all with timed replies.
- Standalone, 24 September 16:28 BST, “Duty entry for 24 September”, Carys → Daniel and Matthew, refers to Matthew's initialled 14:33 UTC entry and Carys's 14:36 reply. No attachments.
- At the 25 September 15:00 UTC duty read-through Daniel presented to Andrew, Matthew and Carys; Andrew drew the order on the board and Daniel photographed it. The practice was still under trial at the meeting.
- Anjali adopted the practice at the 26 September 09:30 UTC review with Daniel, Andrew and Carys, after checking the continuity of responsibility in the 24 September duty record. Daniel published the guidance at 10:05 UTC that day; Daniel's CHG-4368 evidence search remained a separate assignment.

## Westbury last-departure desk reports and booking count, 25 November–2 December 2024

- Use the applicable crew cutoff on the approved duty sheet for each last scheduled departure. The final-five interval includes five minutes remaining and excludes cutoff itself; the 120-second check starts at acceptance and can cross cutoff. The desk uses GMT, matching UTC numerically.
- Support receives seven desk reports over 25–29 November. Daniel separates two pre-acceptance reports and holds five candidate confirmation waits, including one rough time. After clarification the same seven are two before acceptance, four eligible final-five waits still unconfirmed at 120 seconds and one earlier acceptance still unconfirmed at 120 seconds.
- The disputed report is from Thursday 28 November. The desk's estimate is c. 16:41 GMT; Stephen's 29 November marked tally corrects it to 16:39 GMT against a 16:45 GMT crew cutoff. The revised six minutes remaining puts it outside the final five.
- Matthew's separate grouped extract covers 25–29 November by UTC acceptance date, both bands complete. The bands are (2,5] and (0,2] minutes remaining; each booking is counted once. The delayed counts in these two bands are 6 and 5 respectively, with a covered zero in Tuesday's (0,2] band, and total 11 still unconfirmed at 120 seconds.
- At 09:30 GMT on 2 December Daniel, Claire and Matthew agree that the booking aggregate supplies volume and the desk reports explain what staff had difficulty telling people. There is no report-to-booking linkage. Claire sends the answer at 10:00 GMT, before the noon commitment.
- Claire's 29 November draft BRT-CU-20241129-001 is v0.1 at 16:44 GMT and Daniel's tracked review copy is v0.2 at 17:33 GMT. The customer answer issued on 2 December has the separate reference BRT-CU-20241202-001.
- “Westbury last-departure desk tally”, GMT: (1) 29 November 16:20 Stephen → Claire, Cc Daniel, no attachment; (2) 2 December 10:00 Claire → Stephen, Cc Daniel, subject prefixed “Re:”, quoting (1) and attaching Westbury late November response.pdf.
- “Thursday acceptance time at Westbury”, 29 November GMT: (1) 16:51 Claire → Stephen, Cc Daniel, no attachment; (2) 17:24 Stephen → Claire, Cc Daniel, subject prefixed “Re:”, quoting (1) and attaching Westbury desk tally 25-29 Nov.pdf.
- “Westbury last five minutes booking counts”, 2 December 08:47 GMT: standalone Matthew → Daniel and Claire, attaching westbury_last_five_by_day.csv.
