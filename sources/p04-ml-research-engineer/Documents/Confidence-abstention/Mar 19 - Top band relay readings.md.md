---
path: Documents/Confidence-abstention/Mar 19 - Top band relay readings.md
kind: text
author: Vanessa Nguyen
derived_from:
---

# Top-band relay: two readings

March 19 — Emily and Vanessa

We looked at two of the eight errors among the 28 Service desk relay texts in [0.90, 1.00]. Scores and labels below are from the saved March 10 scoring results; we read the texts to check the reference, not to change the prediction.

## MC-S146 — availability versus a change

Score 0.943. Reference: Schedule check. Prediction: Reschedule.

Text: “Could you tell me whether there is an opening on Thursday afternoon? I haven't booked a time yet.”

The request is for an available opening, and “I haven't booked a time yet” leaves no existing appointment to move. Schedule check fits the request. The prediction names a change to a scheduled time that the text does not request.

## MC-S187 — progress versus a new request

Score 0.966. Reference: Job status. Prediction: New work request.

Text: “Could I get an update on the repair that was taken in last week? I’m checking whether the work is finished.”

“the repair that was taken in last week” points to work already underway; the question asks whether it is finished. Job status fits. It is not a request to start another job.

Neither score is near a band boundary affected by the display-rounding correction. The relay count alone does not explain why these predictions were wrong. Two readings cannot establish an error pattern for the channel; keep them as examples of the distinction we checked, not as a channel-wide estimate.
