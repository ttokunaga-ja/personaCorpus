---
path: Documents/Data-descriptions/September replay records.pdf
kind: tex:mercer-research-brief.cls
author: Joshua Ramirez
derived_from:
---
# September replay records

Document ID: MDR-LDI-20260903-DD-01-R01  
Issued: September 3, 2026  
Author: Joshua Ramirez  
To: Vanessa Nguyen and Brandon Romero

I’ve checked the 2,400 originals for the daytime replay against both August lists. Each September original resolves to a record in the inspection register and to its reviewed inspection series. Use the September order below for both runs so we can trace any timing row back to the same original.

## Membership used for the check

I took the August membership from the frozen input lists and resolved all three lists against the September 3, revision 1, view of the inspection series register. A signed original, its correction and its reinspection can have different record keys. Where the register links them to the same inspection, they carry the same series key. I resolved those links before comparing the lists, including links from follow-up forms back to the signed original.

| List and frozen extract | Records | Scope check |
|---|---:|---|
| August scoring. Scoring input list, August 4 freeze, rev. 1 | 4,000 | Fixed scoring membership described in August inspection collection scope (MDR-LDI-20260804-DD-01-R01) |
| August cost timing. Original input list, August 7 freeze, rev. 1 | 10,000 | Same originals across both conditions and all three repetitions. Aug 11 - Matched-volume costs (MDR-LDI-20260807-AW-01-R02) describes this input basis |
| September replay. Input handoff list, September 3 freeze, rev. 1 | 2,400 | One row per September original, before replay times are assigned |

The table below is the full membership and series extract used for the comparison, compressed into inclusive ranges. All three lists use the same inspection register keys. Read the numbers in the two record columns as six-digit keys with the prefix **INS-**, and the series column as five-digit keys with the prefix **IS-**. Within each row, the first key in either record range links to the first series, the second to the second series, and so on through the end of the range. Both record columns count toward the input total. For example, INS-127001 and its correction INS-127601 are separate originals on the replay list and both resolve to IS-44501.

| Membership | Signed record numbers | Linked record numbers | Linked form | Series numbers |
|---|---|---|---|---|
| August scoring | 120001–121000 | 121001–122000 | Correction | 41001–42000 |
| August cost timing | 122001–124500 | 124501–127000 | Reinspection | 42001–44500 |
| September replay | 127001–127600 | 127601–128200 | Correction | 44501–45100 |
| August scoring | 128201–129200 | 129201–130200 | Reinspection | 45101–46100 |
| August cost timing | 130201–132700 | 132701–135200 | Correction | 46101–48600 |
| September replay | 135201–135800 | 135801–136400 | Reinspection | 48601–49200 |

## Reconciliation

I first counted input rows and distinct original-record keys, then checked for one register entry and one resolved series per input key. The cost repetitions and the second-pass invocations add no entries to the original input list. A missing record key, absent register entry or unresolved or conflicting series link goes on the exception list and leaves the separation check open.

| Input list | Records resolved | Distinct record keys | Distinct series | Missing or unresolved |
|---|---:|---:|---:|---:|
| August scoring | 4,000 of 4,000 | 4,000 | 2,000 | 0 |
| August cost timing | 10,000 of 10,000 | 10,000 | 5,000 | 0 |
| September replay | 2,400 of 2,400 | 2,400 | 1,200 | 0 |

The two September blocks expand to 1,200 records each and account for the entire handoff. I compared the full original keys directly and then compared the distinct series keys after the register join. Against scoring, the September series ranges 44501–45100 and 48601–49200 intersect neither 41001–42000 nor 45101–46100. Against cost timing, they intersect neither 42001–44500 nor 46101–48600. The corresponding original-record ranges in the membership table are also disjoint in each comparison.

| Comparison | Shared original-record keys | Shared series keys |
|---|---:|---:|
| September replay against August scoring | 0 | 0 |
| September replay against August cost timing | 0 | 0 |

## Replay handoff

Assign LD-0001 through LD-2400 in the order below. Within each row, match the first LD key to the first original-record key and advance both by one for each record. The membership table above then gives the series key for every original.

| Replay keys | Original-record keys in replay order |
|---|---|
| LD-0001–LD-1200 | INS-127001–INS-128200 |
| LD-1201–LD-2400 | INS-135201–INS-136400 |

| Field passed to the timing table | Value |
|---|---|
| `record_key` | LD key in arrival order, one per original |
| `body_tokens` | Full body length before the input cap, in tokens |

I checked the handoff columns. The inspection register retains the original and series keys. The timing table receives the LD key and body length, with no routing destination or reference answer field.

Load 16 successive 15-minute windows from 11:00 to 15:00 on the virtual PDT clock. The four windows before noon take LD-0001–LD-0544, 136 per window. The 12:00 window takes LD-0545–LD-0904, all 360. The remaining eleven windows take LD-0905–LD-2400, 136 per window. Within each window the lengths repeat 1,800, 2,600, 3,200 and 3,600 tokens, starting at 1,800. These are the length slots used to order the handoff.

| Replay key | Original key | Series key | Window start (PDT) | Body tokens |
|---|---|---|---|---:|
| LD-0545 | INS-127545 | IS-45045 | 12:00 | 1,800 |
| LD-0720 | INS-127720 | IS-44620 | 12:00 | 3,600 |
| LD-0904 | INS-127904 | IS-44804 | 12:00 | 3,600 |
| LD-2400 | INS-136400 | IS-49200 | 14:45 | 3,600 |

The 3,200-token slot is exactly at the cutoff. Only the fourth slot exceeds it, giving 34 of 136 in each regular window and 90 of 360 at noon, or 600 of 2,400 overall. We set this one-in-four share for the desk comparison. Use it to reproduce the replay load. The share of long bodies in actual use would require observed arrivals.
