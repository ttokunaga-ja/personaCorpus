---
path: Desktop/Reserve clock import notes.txt
kind: text
author: Daniel Jennings
derived_from:
---

Reserve clock import — 7 Jan

First pass came back with no matches. I grouped the Palmer extract under the day I downloaded it, so all three vendor rows landed on 6 Jan. Matthew’s watch entries were still dated 5 Jan.

Join on the booking, the dated event timestamp in UTC and what the event actually confirms. Map accepted to the watch acknowledgement, active to the active confirmation and released to the release readback. All three pairs now match in Fare Payments clock match.csv.

Check the midnight edge if I do this again. Release is 5 Jan 23:48 UTC. Booking expiry is 6 Jan 00:00 UTC, twelve minutes later. If the release appears on the 6th in the join, go back to the event timestamp before filing the table.
