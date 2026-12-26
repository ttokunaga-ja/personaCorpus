---
path: Documents/Data-descriptions/April evaluation case linkage.pdf
kind: tex:mercer-research-brief.cls
author: Joshua Ramirez
derived_from:
---

# April evaluation case linkage

Document ID: MDR-STI-20251104-DD-01-R01  
Issued: November 4, 2025  
Author: Joshua Ramirez  
For: Vanessa Nguyen and Fatima Rahman

## Scope and result

The April 3 frozen evaluation partition contains 935 scoring IDs. Each appears once, with no duplicate IDs and no missing case keys. The IDs map to 772 cross-channel cases. The equally sized development partition is not included.

## Trace

Starting with a scoring ID, locate its row in the frozen allocation and verify evaluation membership. Follow the allocation's linkage to the receipt record or the verified alias table, then check the cross-channel case key against the supporting record. Preserve the scoring ID and key relationship in the controlled correspondence table; do not substitute a channel-specific identifier for the common key.

Within each case, use receipt timestamps to the second to check order. Report positions as positions within the fixed evaluation, not as the complete history of the case. This distinction matters when a case has other receipts outside the evaluation.

The correspondence table and received bodies are held under my access control. This description contains only the aggregate and the procedure and may be circulated to the research team. Contact me to inspect the underlying links; do not circulate the table or bodies with this brief.
