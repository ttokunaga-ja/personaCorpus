---
path: Documents/Clients/Meadowbank/25 Apr - Timing extract fields.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---
# Sheet: Field dictionary

Timing extract fields — for Colin Houghton and Neha Patel, 25 Apr 2025. Meadowbank selects routine purchasing lines and supplies only the four fields below. The pair of site code and purchasing line reference identifies the line. No full request, free text or clinical information is requested.

| Column | Field | Definition and format | Source / confirmation within Meadowbank |
|---|---|---|---|
| A | Site code | Existing facility code, e.g. Site 02. Part of the matching key. | Facility administration confirms which facility holds the records. |
| B | Purchasing line ref | Facility's reference for the individual purchasing line, e.g. MB-214-1. Part of the matching key. | Facility administration traces the selected line to receipt and approval records; Colin coordinates enquiries. |
| C | Received at | Actual receipt date and time, to minute, with local time zone; e.g. 10 Apr 2025 09:12 BST. | Receipt copy. Do not replace with the later transcription time. Colin returns queries to the facility. |
| D | Purchase approved at | Actual purchasing decision date and time, to minute, with local time zone; e.g. 10 Apr 2025 11:46 BST. | Approval ledger for the same purchasing line. Do not replace with a later update. Colin returns queries to the facility. |

# Sheet: Checks

These are working checks, separate from the four-column hand-off. Colin retains the route back to the original records inside Meadowbank. Do not fill a missing time with a default or calculate an interval until both original endpoints are confirmed.

| Check | Condition | Status | Follow-up |
|---|---|---|---|
| Key present | Site code or purchasing line ref absent | Query | Colin asks facility administration to identify the line; do not match on request reference alone. |
| Duplicate key | Same site code and purchasing line ref repeated | Query | Colin checks whether duplicate transcription or a mistaken reference. Do not count twice pending resolution. |
| Receipt missing | Received at blank or original receipt time unavailable | Query | Colin asks for the receipt copy; leave unmeasured. |
| Approval blank | Purchase approved at blank | Pending | Do not calculate; Colin checks whether approval is still awaited. If already approved but the original decision time is unavailable, change to Query. |
| Date only | Either endpoint has a date but no time | Query | Colin asks the record holder for the original time; do not assume start of day. |
| Time reversed | Approval precedes receipt | Query | Colin checks both original records, dates and time zone; do not calculate. |
| Both confirmed | Both original endpoints have date and time and approval is not before receipt | Ready | Calculate receipt-to-approval elapsed time for the purchasing line. |

MB-214: Site 02 / MB-214-1, 10 Apr 09:12 to 11:46 BST = 2 hours 34 minutes, subject to confirmation against the receipt copy and approval ledger. This worked example is a procedure check, not a review result.
