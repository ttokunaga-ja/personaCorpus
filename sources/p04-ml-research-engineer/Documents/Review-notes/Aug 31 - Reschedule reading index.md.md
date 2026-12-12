---
path: Documents/Review-notes/Aug 31 - Reschedule reading index.md
kind: text
author: Vanessa Nguyen
derived_from:
---

# Reschedule reading — where to start again

August 31, 2026

I want the route from the July scores to the reading, not another copy of the results.

1. **July fixed comparison:** `Documents/短文受付意図分類/Measurements/Jul 16 - R184 fixed results.pdf` and `R184 results by intent.csv` in the same folder. The evaluation has 1,200 received bodies; 100 have reference Reschedule. R173 missed 9 and R184 missed 20. The July totals alone do not say which bodies changed.
2. **Join on the same references:** `Documents/短文受付意図分類/Measurements/July Reschedule prediction join.csv`. Fatima matched the two fixed predictions to the 100 references by scoring ID, then assigned reading IDs. For the four counts together see `Reschedule prediction overlap.csv` in that folder: R173 only missed 5, R184 only missed 16, both missed 4, both correct 75. So 21 changed correctness (16 new misses, 5 resolved); the net increase is 11, not 11 changed bodies.
3. **Read the bodies:** `Documents/短文受付意図分類/Error-readings/Reschedule joint readings.csv` contains all 25 with at least one miss and 12 selected from the 75 both got right. The other 63 correct bodies were not read in this exercise. `Reschedule comparison picks.xlsx` records how Fatima selected the controls. They were chosen for comparable wording and booking references, not as a random sample.
4. **Return to the examples:** `Documents/短文受付意図分類/Error-readings/R184 Reschedule paired readings.pdf` (MDR-STI-20260818-RM-01-R01) has the 12 pairs. RD-27 and RD-46 both ask for Thursday instead of Tuesday, yet R184 gets only the latter right. RD-58 and RD-64 ask to replace the current booking with the next open slot without naming a weekday. With Emily and Fatima, look for the booking being referred to and the request to replace its slot; a weekday alone does not establish that request. The examples in these pairs all have reference Reschedule.
5. **Decision and next design:** `Documents/Lab-meetings/2026/Aug 20 - Reschedule decisions.docx` records the discussion with Michael, Fatima and Emily. Keep `Documents/短文受付意図分類/Research-questions/R184 weekday hypothesis - Draft.md` as the trail of my first explanation, not as the conclusion: I withdrew the weekday-word-only account in `Aug 19 - R184 hypothesis review.docx`. The selected readings do not establish a feature's causal effect or its frequency in the population.

For the next comparison, start with `Documents/短文受付意図分類/Research-questions/R184 next paired comparison.pdf` (August 26). Emily and I will pair a request to move an existing booking with an availability inquiry, holding weekday and booking target fixed. Fatima checks both intended readings independently before opening R184 predictions; exclude a pair if the inquiry also requests a move. The August examples are for diagnosis, not for rescoring. The July scores and the permitted scope of the external talk stay as they were; the August readings are internal.
