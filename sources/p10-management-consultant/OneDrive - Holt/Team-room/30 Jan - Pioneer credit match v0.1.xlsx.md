---
path: OneDrive - Holt/Team-room/30 Jan - Pioneer credit match v0.1.xlsx
kind: Working sheet
author: Deepa Desai
derived_from:
---

# Pioneer credit match v0.1

30 Jan 2026 · Deepa Desai · Reviewed with Connor Atkinson

## Sheet: Amount key

Table at A1:H2. B2 and C2 come from J5 and C5 in the October assumptions sheet. E2 is for an amount from a Finance record. The sheet was stopped before Finance originals arrived.

| Supplier | Model USD/case | Model cases | Model key USD | Finance entry USD | Entry less key USD | Candidate hits | Confirmed credit USD |
|---|---:|---:|---:|---:|---:|---:|---:|
| S011 | 1.10 | 5000 | =B2*C2 | | =IF(ISNUMBER(E2),E2-D2,"") | | |

The model key is USD 5,500. The difference cell displays blank until an entry amount is present. Equal amounts would only show that the numbers agree. Candidate hits and confirmed credit are blank because we did not run the match.

## Sheet: Review with Connor

| Check | Problem in this version | What to ask for on the evidence check |
|---|---|---|
| Supplier and amount | An amount under S011 does not connect the entry to the separate allowance. There is no approval reference in the key and nothing ties it to the same period or transactions. | Buying's approval reference and eligible period or transaction list. |
| Entry type | An advance, a return and a commercial allowance could have the same face amount. The key has no transaction type. The 26 Nov Credit and receipt matching sheet already keeps the allowance separate from returns. | Finance's entry type and the notice and related posting references. |
| Carry-forward | No original Finance entry was available for review and no candidate amounts were entered. | Start a fresh comparison with the returned records. Leave the amount-only key and its unused result fields in this file. |
