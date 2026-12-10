---
path: Documents/Service-reviews/BRT Passenger Identity/2024-12-02/November Identity - Flash.pdf
kind: tex:brt-monthly-availability.cls
author: Daniel Jennings
derived_from:
---

# November Passenger Identity availability — Flash

Reference: BRT-AV-20241202-001  
Issued: 2 December 2024  
Prepared by: Daniel Jennings, Reliability Engineering  
To: Emma Wilkinson and Anjali Shah

## Scope and provisional result

The sign-in measure has one scheduled end-to-end outcome per UTC minute. The November window runs from 1 November 00:00 UTC inclusive to 1 December 00:00 UTC exclusive. This first cut uses the full elapsed duration of outages recovered in November; the treatment of the event starting in October needs checking against the previous close.

| Measure | Value | Basis / treatment |
|---|---:|---|
| Eligible minutes | 43,200 | Full November UTC window |
| Provisionally charged failed minutes | 45 | Recovery-month extract: 14 + 31 minutes |
| Unobserved minutes | 0 | November sign-in outcomes |
| Flash availability | 99.89583% | (43,200 − 45) / 43,200, recovery-month basis |
| Target | 99.9% | Monthly Passenger Identity target |
| Target status | Provisional | Previous close check outstanding |

## Source intervals

| Start UTC | Recovery UTC (excluded) | Elapsed minutes |
|---|---|---:|
| 31 October 2024 23:54 | 1 November 2024 00:08 | 14 |
| 18 November 2024 07:42 | 18 November 2024 08:13 | 31 |

The first interval starts in October. Emma is checking the start-side posting against the issued October table. Until that check is complete, the 45-minute charge and target status are provisional; please hold wider circulation.
