---
path: Documents/短文受付意図分類/Error-readings/June follow-up readings.csv
kind: text
author: Fatima Rahman
derived_from:
---

```csv
case_key,document_id,receipt_position,comparison_document_ids,reading,evidence_phrase,condition_or_qualification
INT-202,SI-011,2,WF-003,Added condition,Send it as a single PDF,Send the revised schedule as one PDF once ready.
INT-203,WF-036,2,SD-005,Added condition,It can be collected after 3 p.m.,Collect the signed packet from the front desk after 3 p.m.
INT-203,SD-003,3,SD-005; WF-036,Added condition,Ask the courier to bring a pickup receipt for the desk.,The courier must bring a pickup receipt. The after-3 p.m. limit stays in force.
INT-203,SI-010,4,SD-005; WF-036; SD-003,Resend,Confirming the signed packet pickup from the front desk after 3 p.m. with a pickup receipt for the desk.,Repeats the same packet and desk with both the time restriction and the pickup receipt.
INT-204,SD-019,2,SI-013,Added condition,Copy our reconciliation desk on both statements.,Copy the reconciliation desk on the April and May statements that are to be sent together.
INT-204,SI-003,3,SI-013; SD-019,Unresolved,Hold back the one I mentioned until I check it again.,The hold is explicit. Which of the April and May statements is to be held remains open.
INT-205,WF-005,2,SD-007,Resend,Please confirm the appointment for Wednesday at 10 a.m. by email.,Repeats the confirmation request for the same Wednesday appointment at 10 a.m. and the same email requirement.
INT-207,SI-005,2,WF-031,Resend,Following up to withdraw the request for a second access card.,Repeats withdrawal of the second-card request.
INT-210,WF-001,2,SI-020,Resend,Resending my request for a replacement copy of the delivery receipt.,Repeats the request to send the replacement copy of the delivery receipt.
INT-210,SD-006,3,SI-020; WF-001,Added condition,Please include the signature page in the replacement copy.,Include the signature page in the already requested replacement copy of the delivery receipt.
INT-213,WF-004,2,SD-021,Added condition,Please make it Monday afternoon.,Narrows next week's collection to Monday afternoon.
INT-214,SI-021,2,WF-014,Added condition,Please call only after 14:00.,The visit request stands. Calls are permitted only after 14:00.
INT-214,SD-009,3,WF-014; SI-021,Resend,Please arrange a visit and call only after 14:00.,Repeats the visit and the after-14:00 call restriction already in force.
INT-214,SI-029,4,WF-014; SI-021; SD-009,Added condition,Please call before you arrive.,Call before arriving for the visit. The after-14:00 restriction also applies.
INT-216,SD-016,2,SI-008,Resend,Resending the request to add thirty minutes to the room booking.,Repeats the same thirty-minute extension to the room booking.
INT-219,SD-010,2,WF-019,Unresolved,"Make that one valid through Friday, please.",Friday validity is explicit. The text leaves the driver and passenger passes as possible targets.
INT-219,SI-024,3,WF-019; SD-010,Unresolved,Can you send the other one to the main desk?,The main desk is explicit. The earlier body did not establish which pass “the other one” excludes.
INT-223,WF-027,2,SD-022,Added condition,Include the reviewer initials next to each signed item on the checklist.,Add reviewer initials by each signed item on the final inspection checklist before emailing it.
INT-228,WF-033,2,SI-026,Added condition,Use the directory dated May 12 for the replacement.,Use the May 12 directory edition to replace the printed room directory.
INT-228,SD-015,3,SI-026; WF-033,Added condition,Leave the replacement in the lobby binder,Put the replacement directory in the lobby binder. Use the May 12 edition already specified.
INT-231,SI-004,2,WF-023,Resend,Please correct the room number to 204 on the visit notice.,Repeats the correction to room 204 on the same visit notice.
INT-235,WF-038,2,SI-015,Unresolved,Please have the lead sign that one before it goes out.,The lead's signature is requested before dispatch. The text leaves both the packing slip and the receiving note in play.
INT-237,SI-006,2,SD-017,Added condition,Please copy the billing contact when you send the inspection report.,Send the same report to the original recipient and copy the billing contact.
INT-237,SI-025,3,SD-017; SI-006,Resend,please send me the inspection report and copy the billing contact.,Repeats both the report delivery to the sender and the billing copy already in force.
INT-241,SD-014,2,WF-011,Resend,The duplicate pickup request for Wednesday afternoon still needs to be canceled.,Repeats cancellation of the same duplicate pickup request for Wednesday afternoon.
INT-244,SI-012,2,SD-020,Resend,Resending my request for the corrected floor plan.,Repeats the request to send the corrected floor plan.
INT-244,WF-029,3,SD-020; SI-012,Added condition,Please indicate which entrance is open after 5 p.m. on the plan.,Mark the entrance open after 5 p.m. on the corrected plan.
INT-244,SD-023,4,SD-020; WF-029,Added condition,Please also mark the accessible route from that entrance to the meeting room.,Show the accessible route from the entrance open after 5 p.m. to the meeting room on the same plan.
INT-247,WF-037,2,SI-007,Added condition,Put the side counter on the slip as the pickup location.,Name the side counter as the pickup location on the replacement slip.
INT-251,SD-012,2,WF-034,Unresolved,Please move that one to Friday,Friday is explicit. Either the Tuesday morning or the Thursday afternoon appointment could be “that one”.
INT-254,SI-030,2,WF-025,Added condition,Use last names only on the attendance list.,Use only last names on the morning-session attendance list.
INT-256,SI-027,2,SD-013,Resend,the equipment return date should be June 3.,Repeats the same June 3 correction to the equipment return date.
INT-257,SD-011,2,WF-039,Resend,"Resending the request to reopen both sign requests, lobby and side entrance.",Repeats reopening the requests for both signs.
INT-257,SI-028,3,WF-039; SD-011,Unresolved,Could you close the older one again?,The sender asks to close one request. The received bodies do not establish which of the two sign requests is older.
```

## Reconciliation notes

CSV contents are the header and the 34 follow-up records above. `case_key`, `document_id` and `receipt_position` identify the row in *June receipt order check* (MDR-STI-20250606-AW-01-R01). `comparison_document_ids` lists the received bodies that establish the request in force or the alternatives needed for the reading. `evidence_phrase` is from the current body. `condition_or_qualification` records the addition, what was carried forward or what stays unresolved.

| Receipt position | Added condition | Resend | Unresolved | Follow-up messages |
|---:|---:|---:|---:|---:|
| 2 | 10 | 9 | 3 | 22 |
| 3 | 4 | 2 | 3 | 9 |
| 4 | 2 | 1 | 0 | 3 |
| Total | 16 | 12 | 6 | 34 |

Count distinct case keys among the 16 Added condition rows to get 12 affected cases. INT-203, INT-214, INT-228 and INT-244 each contribute two of those messages.
