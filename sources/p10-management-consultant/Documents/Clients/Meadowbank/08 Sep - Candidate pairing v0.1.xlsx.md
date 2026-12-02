---
path: Documents/Clients/Meadowbank/08 Sep - Candidate pairing v0.1.xlsx
kind: Working sheet
author: Connor Atkinson
derived_from:
---
# August receipt pairs for facility enquiry — v0.1

Connor Atkinson, 08 Sep 2025. For Colin Houghton and Neha Patel. Source: purchasing_lines_2025-08.csv, position at 12:00 BST on 04 September.

## Sheet: Candidate pairs

Row 1 contains the column headings. C, E, F and G hold Excel date-time values in BST. Rows 2–7 record the two nearby receipt pairs picked for enquiry at each site. H shows the later reference when the two distinct references have receipts in order and the date span covers at most three weekdays, counting both ends. J is blank pending the ledger and receipt-copy checks.

| Row | A Site code | B Earlier ref | C Earlier receipt | D Later ref | E Later receipt | F Approval on earlier row | G Approval on later row | H Later ref to check | I Reason for enquiry | J Same decision? |
|---:|---|---|---|---|---|---|---|---|---|---|
| 2 | Site 01 | A-201 | 2025-08-06 09:00 | A-202 | 2025-08-07 11:00 | 2025-08-08 10:00 | 2025-08-08 10:00 | `=IF(AND(B2<>"",D2<>"",B2<>D2,ISNUMBER(C2),ISNUMBER(E2),E2>C2,NETWORKDAYS(INT(C2),INT(E2))<=3),D2,"")` | Next working date, same displayed decision time. Pair raised by Colin. | |
| 3 | Site 01 | A-203 | 2025-08-12 10:00 | A-204 | 2025-08-13 09:30 | 2025-08-14 14:00 | 2025-08-14 14:00 | `=IF(AND(B3<>"",D3<>"",B3<>D3,ISNUMBER(C3),ISNUMBER(E3),E3>C3,NETWORKDAYS(INT(C3),INT(E3))<=3),D3,"")` | Next working date, same displayed decision time. Check for the later ref on the first copy. | |
| 4 | Site 02 | A-221 | 2025-08-18 09:15 | A-222 | 2025-08-19 13:00 | 2025-08-20 15:15 | 2025-08-20 15:15 | `=IF(AND(B4<>"",D4<>"",B4<>D4,ISNUMBER(C4),ISNUMBER(E4),E4>C4,NETWORKDAYS(INT(C4),INT(E4))<=3),D4,"")` | Next working date, same displayed decision time. Verify the scope on the ledger. | |
| 5 | Site 02 | A-223 | 2025-08-20 09:00 | A-224 | 2025-08-21 13:00 | 2025-08-21 10:00 | 2025-08-22 12:00 | `=IF(AND(B5<>"",D5<>"",B5<>D5,ISNUMBER(C5),ISNUMBER(E5),E5>C5,NETWORKDAYS(INT(C5),INT(E5))<=3),D5,"")` | Later receipt follows the earlier approval. Different displayed decision times. Ask what each decision covers. | |
| 6 | Site 03 | A-243 | 2025-08-26 10:00 | A-244 | 2025-08-27 10:30 | 2025-08-28 09:00 | 2025-08-28 09:00 | `=IF(AND(B6<>"",D6<>"",B6<>D6,ISNUMBER(C6),ISNUMBER(E6),E6>C6,NETWORKDAYS(INT(C6),INT(E6))<=3),D6,"")` | Next working date, same displayed decision time. Follow the receipt link. | |
| 7 | Site 03 | A-245 | 2025-08-27 09:30 | A-246 | 2025-08-28 11:00 | 2025-08-28 09:00 | 2025-08-29 11:30 | `=IF(AND(B7<>"",D7<>"",B7<>D7,ISNUMBER(C7),ISNUMBER(E7),E7>C7,NETWORKDAYS(INT(C7),INT(E7))<=3),D7,"")` | Later receipt follows the earlier approval. Different displayed decision times. Trace the two references to the ledger. | |

### Counts for the enquiry

Place the labels below in A9:A11 and the formulas in B9:B11.

| Row | A Measure | B Count |
|---:|---|---|
| 9 | Later references flagged | `=COUNTIF(H2:H7,"A-*")` |
| 10 | Same displayed decision time | `=SUMPRODUCT(--(F2:F7=G2:G7))` |
| 11 | Different displayed decision times | `=SUMPRODUCT(--(F2:F7<>G2:G7))` |

H identifies references to ask about. For J, Colin should check the return annotation and both receipt copies, then identify the actual decision reference and the scope of goods it covers. Near dates and repeated times are clues for the enquiry. The provisional timing workbook stays on hold while Colin obtains the answers.
