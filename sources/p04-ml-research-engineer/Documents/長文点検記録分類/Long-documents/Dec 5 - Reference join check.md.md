---
path: Documents/長文点検記録分類/Long-documents/Dec 5 - Reference join check.md
kind: text
author: Joshua Ramirez
derived_from:
---

# Reference join check

December 5, 2025 — Joshua Ramirez  
To Emily and Vanessa

I joined the saved predictions to the fixed evaluation reference by record key after the predictions were produced. The join covers 480 records, with no missing reference and no duplicate reference match. Of these, 180 have an action-required reference and 300 have a non-action-required reference. The reference label and the record-series key stayed outside the model input.

For the miss count, restrict the denominator to those 180 and count a prediction of non-action-required. An incorrect prediction of one action-required class as another action-required class is an eight-class error, but it is not a miss under that definition. Keep those two checks separate when reconciling the paired windows.
