---
path: Documents/短文受付意図分類/Research-questions/Intake resampling protocol.pdf
kind: tex:mercer-research-brief.cls
author: Vanessa Nguyen
derived_from:
---

# Intake resampling protocol

Document ID: MDR-STI-20251106-RP-01-R01  
Issued: November 6, 2025  
Author: Vanessa Nguyen  
For: Fatima Rahman and Nicole Foster

## Estimand and fixed inputs

How much does body-level twelve-class macro-F1 vary when the composition of cases in the April evaluation is redrawn? Use the 935 evaluation bodies, their fixed references and saved predictions, and Joshua's mapping to 772 cases. The allocation, references and predictions remain fixed. This does not retrain or repartition the model, and does not include the separate June candidates.

## Repetitions

| Step | Document draw | Case draw |
|---|---|---|
| Frame | 935 bodies | 772 cases |
| Draw per repetition | 935 bodies uniformly with replacement | 772 cases uniformly with replacement |
| Score | Count each selected body on each appearance | For every selected case appearance count every constituent evaluation body once |
| Repeat | 2,000 independent repetitions | 2,000 independent repetitions |

Retain multiplicities: a three-body case drawn twice contributes six body appearances. The number of scored bodies in a case repetition can change. Build a body-level confusion matrix from the fixed reference and prediction for every counted appearance. Do not deduplicate case keys or replace a case with one vote.

## Score and interval

For each class calculate F1 = 2TP / (2TP + FP + FN), using zero if the denominator is zero. Average all twelve unrounded class F1 values equally. Sort the 2,000 unrounded repetition scores separately by method; take the 50th and 1,950th values in ascending order as the central 95% endpoints. Round only the reported endpoints to three decimals. Record the original 935-body score separately. These ranges describe variation under the stated resampling procedure, not operational performance or a prediction interval for one case.
