---
path: Documents/Review-notes/Jun 26 - Receipt bounds.md
kind: text
author: Vanessa Nguyen
derived_from:
---

# Receipt bounds — discussion with Emily, June 26

Could we draw a cumulative completion curve for all 24? No: six rows lack a same-key receipt timestamp in the records we checked. The end of a window tells us only that an individual receipt time had not been recorded by that point in our observation. It does not establish that the person had not received the case at window close, and it does not tell us why the stamp is absent. In particular, the close is not a lower bound on the actual receipt time.

The sender's forward time is available on every row, but it is a different event. Using it as receipt for the six rows gave the earlier mixed six-minute work value; it cannot repair the gap. Do not draw the proposed 24-case cumulative completion curve from these records.

For the lab meeting, show the individual tracks instead: forwarding and recorded receipt are distinct marks; on each of the six remaining rows end the dashed segment at observation close, with an open mark and a label saying no receipt time was recorded through that point. The 18 recorded receipt intervals can be described separately, with six unobserved alongside them.
