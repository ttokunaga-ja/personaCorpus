---
path: Documents/Confidence-abstention/March confidence band findings.pdf
kind: tex:mercer-research-brief.cls
author: Vanessa Nguyen
derived_from:
---

# March confidence band findings

Document ID: MDR-CA-20250314-RM-02-R02  
Issued: March 24, 2025  
Author: Vanessa Nguyen  
For: Michael Serrano and the research team

## Question and result

Before choosing an abstention threshold, Emily and I compared two ways to summarize accuracy within confidence bands. The same channel-specific results can give different summaries depending on whether each channel or each text receives equal weight. In the top band, the equal-channel mean is 84.79%; pooling the texts gives 160/180, or 88.89%. Both describe this laboratory draw. Neither is an estimate of operational accuracy.

## Draw and scoring

Joshua drew 200 reference-labeled intake texts at random without replacement within each of Web form, Shared inbox and Service desk relay, from new material prepared in the laboratory. There was one text per case. The existing short-text collection and the documents being reassigned for the April fixed evaluation were not used. The reference labels follow the existing twelve-category definition. The sampling design is MDR-CA-20250305-RP-01-R01, issued March 5.

Emily obtained one top prediction and its original-precision score for each text from the same research classifier. The classifier received the body alone; channel, reconciliation ID and reference label were kept out of its input. After the predictions were saved, the channel and reference records were joined by ID. A prediction is correct here when it matches the reference label. The bands were specified before scoring and describe the results; they do not route texts or select a threshold.

## Band results

Assignment uses the saved score at original precision. Each lower endpoint is included; the upper endpoint is excluded except that 1.00 is included in the top band. Each channel cell below is correct texts / support. The equal-channel mean averages the three unrounded channel rates with one third weight each. The pooled rate is total correct divided by total support within the band. Percentages are rounded only for display.

| Score band | Web form correct/support | Shared inbox correct/support | Service desk relay correct/support | Equal-channel mean | Within-band pooled |
|---|---:|---:|---:|---:|---:|
| [0, 0.60) | 8/18 | 12/28 | 16/42 | 41.80% | 36/88 = 40.91% |
| [0.60, 0.75) | 23/36 | 29/48 | 35/62 | 60.25% | 87/146 = 59.59% |
| [0.75, 0.90) | 45/58 | 44/60 | 46/68 | 72.86% | 135/186 = 72.58% |
| [0.90, 1.00] | 84/88 | 56/64 | 20/28 | 84.79% | 160/180 = 88.89% |

Across the four bands the supports sum to 600 and the correct counts to 418. The channel supports each sum to 200. Fatima asked that the support and correct count accompany every channel rate: a rate based on 28 texts does not carry the same amount of evidence as one based on 88, even when the equal-channel calculation gives each one the same weight.

## What the weights mean

In the top band, equal-channel averaging gives 84/88, 56/64 and 20/28 one third each. The pooled calculation instead weights those rates by the observed shares 88/180, 64/180 and 28/180. Its larger weight on the Web form rate contributes to the higher pooled value. The difference is 4.09 percentage points when calculated from the unrounded rates. Equal numbers drawn from the three channels do not imply equal representation within each band.

## Correction and interpretation

The March 11 working table assigned bands after rounding scores to two decimal places. Correction MDR-CA-20250314-RM-01-R01, issued March 14, records the return to original-precision assignment: 16 texts had moved upward across the three boundaries in the old table. Its top-band result was 165/187; the corrected result is 160/180. The underlying 600 texts, 418 correct predictions, predictions and reference labels did not change. Retain the old table for reconciliation with the correction; use the March 14 “March confidence band results.csv” for the band figures in this report.

At the March 20 discussion, the team agreed to retain both summaries with the channel counts as descriptions of this draw. The balanced sampling frame does not establish the channel composition within a band in operation, nor the corresponding operational channel accuracies. We therefore do not transfer either aggregate to operational accuracy. Michael held both operational estimation and threshold selection; Brandon will identify the records needed for a separate discussion of operational band composition. No operational data collection or routing change was approved.
