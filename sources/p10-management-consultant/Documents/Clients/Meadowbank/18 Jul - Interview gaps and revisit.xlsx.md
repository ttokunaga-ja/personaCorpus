---
path: Documents/Clients/Meadowbank/18 Jul - Interview gaps and revisit.xlsx
kind: Working sheet
author: Oliver Hewitt
derived_from:
---
# Sheet: Interviews

A1: Meadowbank interview coverage | Oliver Hewitt | 18 Jul 2025  
A2: For Nicholas Hargreaves and Colin Houghton. Original bookings from the 23 May grid. All times BST.

| Excel row | A Site | B Original date | C Original time | D Team / role | E Contact | F Interview status |
|---|---|---|---|---|---|---|
| 5 | Site 01 | 03 Jun 2025 | 10:00 | Day reception | Colin Houghton | Completed |
| 6 | Site 01 | 05 Jun 2025 | 11:00 | Facility administration | Colin Houghton | Completed |
| 7 | Site 01 | 12 Jun 2025 | 14:00 | Purchasing approver | Colin Houghton | Completed |
| 8 | Site 01 | 08 Jul 2025 | 15:30 | Late-shift reception | Colin Houghton | Not completed |
| 9 | Site 02 | 29 May 2025 | 10:30 | Facility administration — on-site check | Colin Houghton | Completed |
| 10 | Site 02 | 04 Jun 2025 | 09:30 | Day reception | Colin Houghton | Completed |
| 11 | Site 02 | 19 Jun 2025 | 14:00 | Shift handover | Colin Houghton | Completed |
| 12 | Site 02 | 10 Jul 2025 | 16:00 | Evening purchasing approval duty | Colin Houghton | Not completed |
| 13 | Site 03 | 10 Jun 2025 | 10:00 | Reception | Colin Houghton | Completed |
| 14 | Site 03 | 17 Jun 2025 | 11:00 | Facility administration | Colin Houghton | Completed |
| 15 | Site 03 | 26 Jun 2025 | 14:00 | Purchasing approver | Colin Houghton | Completed |
| 16 | Site 03 | 17 Jul 2025 | 15:00 | Friday handover role | Colin Houghton | Not completed |

Column headings are on row 4. B and C hold date and time values.

| Excel row | E Coverage as at 18 Jul | F Slots |
|---|---|---|
| 18 | Booked in original grid | `=COUNTA(A5:A16)` |
| 19 | Completed | `=COUNTIF(F5:F16,"Completed")` |
| 20 | Not completed | `=COUNTIF(F5:F16,"Not completed")` |

A22: Add a return to the completed count once Oliver has spoken to the usual staff member for the missed role. The proposal sheet records candidate slots only. Handoff observations on their own do not count as interviews.

# Sheet: Return proposals

A1: Return visits for Colin to check | 18 Jul 2025

| Excel row | A Site | B Usual role | C Candidate date | D Candidate time (BST) | E Check with | F Booking status | G Question for the visit |
|---|---|---|---|---|---|---|---|
| 4 | Site 01 | Late-shift reception | 23 Jul 2025 | 15:30 | Colin, with site reception | Proposed | When a request reaches the late shift, who writes the time on the receipt copy? If it is still waiting at changeover, which time stays with it? |
| 5 | Site 02 | Evening purchasing approval duty | 24 Jul 2025 | 16:00 | Colin, with the evening approver | Proposed | Which part of the ledger records when approval was given? How can we tell if the entry was made later? |
| 6 | Site 03 | Friday handover role | 25 Jul 2025 | 15:00 | Colin, with the Friday handover contact | Proposed | Where does a line that has yet to go forward go at Friday handover? What receipt time does the next shift use if it carries over the weekend? |

Column headings are on row 3. C and D hold date and time values.

A8: Colin, please check the times with the usual role holders. I'll use the visits to establish what each shift does. Any check of a particular receipt or approval time goes back to the relevant record holder through you.
