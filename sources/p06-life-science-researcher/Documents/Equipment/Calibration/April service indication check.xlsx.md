---
path: Documents/Equipment/Calibration/April service indication check.xlsx
kind: bennett-laboratory-records.xlsx
author: Anthony Mendoza
derived_from:
---

# Sheet: Equipment review
A2: April service indication check  
B4: BCE-CE-2026-TBL-015-R00  
E4: Anthony Mendoza  
B5: Apr 23, 2026  
E5: CE-Reader-2  
For Melissa Watkins. Source: CE-Reader-2_2026-04-22_Service.csv, checked against Mason certificate MLM-2026-0422-SV-018.

| Row | A Local time (EDT) | B Phase | C Reference ng/mL | D Indication ng/mL | E Deviation ng/mL | F Band result | G Certificate check |
|---:|---|---|---:|---:|---|---|---|
| 8 | 2026-04-22 09:49 | As-found | 5.00 | 5.02 | =ROUND(D8-C8,2) | =IF(ABS(E8)<=0.05,"In band","Outside band") | Agrees |
| 9 | 2026-04-22 09:50 | As-found | 5.00 | 5.03 | =ROUND(D9-C9,2) | =IF(ABS(E9)<=0.05,"In band","Outside band") | Agrees |
| 10 | 2026-04-22 09:51 | As-found | 5.00 | 5.04 | =ROUND(D10-C10,2) | =IF(ABS(E10)<=0.05,"In band","Outside band") | Agrees |
| 11 | 2026-04-22 11:07 | As-left | 5.00 | 4.99 | =ROUND(D11-C11,2) | =IF(ABS(E11)<=0.05,"In band","Outside band") | Agrees |
| 12 | 2026-04-22 11:08 | As-left | 5.00 | 5.00 | =ROUND(D12-C12,2) | =IF(ABS(E12)<=0.05,"In band","Outside band") | Agrees |
| 13 | 2026-04-22 11:09 | As-left | 5.00 | 5.01 | =ROUND(D13-C13,2) | =IF(ABS(E13)<=0.05,"In band","Outside band") | Agrees |

| Summary | Formula | Result |
|---|---|---|
| As-found mean deviation | =AVERAGE(E8:E10) | +0.03 ng/mL |
| As-left mean deviation | =AVERAGE(E11:E13) | 0.00 ng/mL |
| Maximum absolute deviation, both phases | =MAX(ABS(MIN(E8:E13)),ABS(MAX(E8:E13))) | 0.04 ng/mL |

Deviation is indication minus reference. Inclusive band: −0.05 to +0.05 ng/mL. All six indications and both phase means are in band; the values are equipment reference checks.
