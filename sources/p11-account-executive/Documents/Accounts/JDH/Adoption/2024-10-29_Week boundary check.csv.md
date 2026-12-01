---
path: Documents/Accounts/JDH/Adoption/2024-10-29_Week boundary check.csv
kind: text
author: Divya Rao
derived_from:
---
```csv
Record source,Event UTC,Denver event time,Duty date,Week starting,In review window,Disposition
JDH field activity Aug 13 to Sep 11.csv / EV-72491 / FS-083,2024-08-13T06:00:00Z,2024-08-13 00:00 MDT,2024-08-12,2024-08-12,Yes,Include at the opening boundary. The night duty began August 12 and the local event date is August 13.
JDH field activity Aug 13 to Sep 11.csv / EV-74602 / FS-064,2024-09-09T05:58:00Z,2024-09-08 23:58 MDT,2024-09-08,2024-09-02,Yes,Include in the September 2 week. The event is still on Sunday in Denver.
JDH field activity Aug 13 to Sep 11.csv / EV-74603 / FS-064,2024-09-09T06:03:00Z,2024-09-09 00:03 MDT,2024-09-08,2024-09-09,Yes,Include in the September 9 week. Monday has begun in Denver during the same September 8 night duty.
JDH field activity Aug 13 to Sep 11.csv / EV-74918 / FS-093,2024-09-12T05:59:00Z,2024-09-11 23:59 MDT,2024-09-11,2024-09-09,Yes,Include the last event in the extract. Its Denver time is one minute before the cutoff.
Review window rule / exclusive end,2024-09-12T06:00:00Z,2024-09-12 00:00 MDT,2024-09-11,2024-09-09,No,Exclude at the cutoff. An event at this time would be outside the window even during the September 11 night duty.
field_activity_week_38.csv / Day,,,,2024-09-16,No,Exclude the 74 Day events. They are shift totals for September 16–22 without seat keys or event times.
field_activity_week_38.csv / Swing,,,,2024-09-16,No,Exclude the 39 Swing events. They are shift totals for September 16–22 without seat keys or event times.
field_activity_week_38.csv / Night,,,,2024-09-16,No,Exclude the 52 Night events. They are shift totals for September 16–22 without seat keys or event times.
```

## Reconciliation notes outside the CSV

Divya Rao prepared this exception list for Caleb Dunn and Michelle Whitaker. The review covers August 13 through September 11 by Denver event date. The UTC bounds are August 13 at 06:00Z inclusive and September 12 at 06:00Z exclusive. Week starting follows the Monday at 00:00 in Denver. Duty date follows Caleb's October 10 call rule for the 22:00–06:00 night shift and uses the local date on which the shift begins.

The exclusive-end row illustrates the cutoff with the duty and week dates that apply at that instant. The extract ends at EV-74918. The two FS-064 events fall in different weeks. For any later 30-day active-seat count, count each qualifying contracted seat once across the full window after reconciling the seat and its business use.
