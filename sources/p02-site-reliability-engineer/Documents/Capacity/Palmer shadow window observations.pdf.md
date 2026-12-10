---
path: Documents/Capacity/Palmer shadow window observations.pdf
kind: tex:palmer-capacity-forecast.cls
author: Louise Turner
derived_from:
---
# Fare Payments shadow window capacity observations

Reference: PCS-DF-20260820-001  
Issued: 20 Aug 2026  
Prepared by: Louise Turner, Palmer Capacity Services  
Submitted to: Daniel Jennings and Matthew Pickering, BRT Booking Systems Ltd

## Coverage and rate basis

The 19 August read-only window ran from 09:00 to 09:30 UTC. The comparable ceiling remains 2,800 eligible attempts per minute, verified with the normal worker pool and a representative Fare Payments mix. Matthew confirmed those conditions for the window. Each checkpoint below uses the p95 of one-minute eligible attempt rates over the preceding 15 minutes. Headroom is the difference from the ceiling divided by the ceiling.

## Checkpoint observations

| No. | Check | Treatment |
|---:|---|---|
| 1 | 09:00 UTC, trailing 08:45–09:00 | 1,960/min; 840/min spare, 30% headroom |
| 2 | 09:15 UTC, trailing 09:00–09:15 | 2,016/min; 784/min spare, 28% headroom |
| 3 | 09:30 UTC, trailing 09:15–09:30 | 2,044/min; 756/min spare, 27% headroom |

The lowest documented checkpoint was 27%. A 25% floor corresponds to 2,100/min; no floor crossing was observed. The window stopped at its scheduled end.

## Comparison and limitations

The 27% result is a trailing 15-minute checkpoint in this 30-minute window. PCS-DF-20260818-001 reported 28% for the 17 August 17:00–18:00 UTC hourly band, using the hourly p95 of one-minute rates. Both use the same comparable 2,800/min normal-pool ceiling, but their measurement intervals differ; the figures are not interchangeable.

This capacity finding does not explain the R-93 display, which still differed at the common 09:24:00 UTC observation. It does not establish the transaction outcome or authorise a production change.

Louise Turner  
Palmer Capacity Services
