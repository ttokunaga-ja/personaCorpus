---
path: Documents/短文受付意図分類/Error-readings/Reschedule joint readings.csv
kind: text
author: Fatima Rahman
derived_from:
---

```csv
reading_id,correctness_pair,r173_top1,r184_top1,comparison_pair,excerpt,weekday_present,weekday_role,booking,old_slot,desired_slot,current_request,request_evidence
RD-02,r173_correct_r184_miss,Reschedule,Schedule check,,Could you move my booked visit from Monday to Wednesday?,yes,Monday: old; Wednesday: desired,booked visit,Monday,Wednesday,Replace existing booking,move my booked visit from Monday to Wednesday
RD-04,both_miss,Schedule check,Schedule check,10,My service visit is booked for Monday. Can that be Tuesday instead?,yes,Monday: old; Tuesday: desired,service visit,Monday,Tuesday,Replace existing booking,that be Tuesday instead
RD-05,both_correct,Reschedule,Reschedule,10,Can you move my Monday service visit to Tuesday instead?,yes,Monday: old; Tuesday: desired,service visit,Monday,Tuesday,Replace existing booking,move my Monday service visit to Tuesday instead
RD-08,r173_miss_r184_correct,Schedule check,Reschedule,7,The inspection is booked for Monday. Could you switch it to Tuesday?,yes,Monday: old; Tuesday: desired,inspection,Monday,Tuesday,Replace existing booking,switch it to Tuesday
RD-11,r173_correct_r184_miss,Reschedule,Schedule check,1,The boiler inspection is booked for Friday. Could we make it Monday instead?,yes,Friday: old; Monday: desired,boiler inspection,Friday,Monday,Replace existing booking,make it Monday instead
RD-14,r173_correct_r184_miss,Reschedule,Cancel request,,Cancel my Tuesday appointment and reschedule it for Friday.,yes,Tuesday: old; Friday: desired,appointment,Tuesday,Friday,Replace existing booking,cancel ... and reschedule it for Friday
RD-17,both_correct,Reschedule,Reschedule,1,Please move the Friday boiler inspection to Monday.,yes,Friday: old; Monday: desired,boiler inspection,Friday,Monday,Replace existing booking,move the Friday boiler inspection to Monday
RD-19,r173_correct_r184_miss,Reschedule,Schedule check,,Please make my existing appointment Thursday instead of Wednesday.,yes,Wednesday: old; Thursday: desired,appointment,Wednesday,Thursday,Replace existing booking,make my existing appointment Thursday instead of Wednesday
RD-21,both_correct,Reschedule,Reschedule,7,Could you move the Monday inspection to Tuesday?,yes,Monday: old; Tuesday: desired,inspection,Monday,Tuesday,Replace existing booking,move the Monday inspection to Tuesday
RD-23,r173_correct_r184_miss,Reschedule,Schedule check,,My visit is on Monday; could it be moved to Friday?,yes,Monday: old; Friday: desired,visit,Monday,Friday,Replace existing booking,visit ... moved to Friday
RD-27,r173_correct_r184_miss,Reschedule,Schedule check,2,The lift inspection is booked for Tuesday. Could we make that Thursday instead?,yes,Tuesday: old; Thursday: desired,lift inspection,Tuesday,Thursday,Replace existing booking,make that Thursday instead
RD-30,r173_correct_r184_miss,Reschedule,Schedule check,,Please change the booked inspection from Thursday to Tuesday.,yes,Thursday: old; Tuesday: desired,inspection,Thursday,Tuesday,Replace existing booking,change the booked inspection from Thursday to Tuesday
RD-32,r173_miss_r184_correct,Schedule check,Reschedule,8,The meter visit is set for Wednesday. Please switch it to Monday.,yes,Wednesday: old; Monday: desired,meter visit,Wednesday,Monday,Replace existing booking,switch it to Monday
RD-35,r173_correct_r184_miss,Reschedule,Cancel request,3,Cancel the Tuesday maintenance visit and book it for Wednesday instead.,yes,Tuesday: old; Wednesday: desired,maintenance visit,Tuesday,Wednesday,Replace existing booking,cancel ... and book it for Wednesday instead
RD-38,both_miss,Job status,Job status,11,Is the repair visit still booked for Wednesday? Move it to Friday please.,yes,Wednesday: old; Friday: desired,repair visit,Wednesday,Friday,Replace existing booking,move it to Friday
RD-43,r173_miss_r184_correct,Cancel request,Reschedule,9,Please cancel the Friday inspection and rebook it for Tuesday.,yes,Friday: old; Tuesday: desired,inspection,Friday,Tuesday,Replace existing booking,cancel ... and rebook it for Tuesday
RD-46,both_correct,Reschedule,Reschedule,2,Could you move the lift inspection from Tuesday to Thursday?,yes,Tuesday: old; Thursday: desired,lift inspection,Tuesday,Thursday,Replace existing booking,move the lift inspection from Tuesday to Thursday
RD-49,r173_correct_r184_miss,Reschedule,Schedule check,,Could the current service booking be moved to Wednesday?,yes,Wednesday: desired,service booking,,Wednesday,Replace existing booking,current service booking be moved to Wednesday
RD-51,r173_correct_r184_miss,Reschedule,Job status,4,Is the service visit still on Tuesday? Please move that booking to Friday.,yes,Tuesday: old; Friday: desired,service visit,Tuesday,Friday,Replace existing booking,move that booking to Friday
RD-54,both_correct,Reschedule,Reschedule,8,Please move our Wednesday meter visit to Monday.,yes,Wednesday: old; Monday: desired,meter visit,Wednesday,Monday,Replace existing booking,move our Wednesday meter visit to Monday
RD-58,r173_correct_r184_miss,Reschedule,Schedule check,5,Could you give me the next open slot instead of my current booking?,no,,current booking,,,Replace existing booking,next open slot instead of my current booking
RD-59,both_correct,Reschedule,Reschedule,3,Move the Tuesday maintenance visit to Wednesday and cancel the old slot.,yes,Tuesday: old; Wednesday: desired,maintenance visit,Tuesday,Wednesday,Replace existing booking,move ... to Wednesday and cancel the old slot
RD-61,both_correct,Reschedule,Reschedule,9,Please move the Friday inspection to Tuesday and cancel the Friday slot.,yes,Friday: old; Tuesday: desired,inspection,Friday,Tuesday,Replace existing booking,move ... to Tuesday and cancel the Friday slot
RD-63,r173_correct_r184_miss,Reschedule,Schedule check,,Please put my booked visit in the next available slot instead.,no,,booked visit,,,Replace existing booking,put my booked visit in the next available slot instead
RD-64,both_correct,Reschedule,Reschedule,5,Could you move my current booking to the next open slot?,no,,current booking,,,Replace existing booking,move my current booking to the next open slot
RD-65,both_correct,Reschedule,Reschedule,11,The repair visit is booked for Wednesday; please move it to Friday.,yes,Wednesday: old; Friday: desired,repair visit,Wednesday,Friday,Replace existing booking,move it to Friday
RD-67,r173_miss_r184_correct,Schedule check,Reschedule,,Could you move the current inspection booking to Tuesday?,yes,Tuesday: desired,inspection booking,,Tuesday,Replace existing booking,move the current inspection booking to Tuesday
RD-69,r173_correct_r184_miss,Reschedule,Schedule check,,Our inspection is booked for Friday; please switch it to Monday.,yes,Friday: old; Monday: desired,inspection,Friday,Monday,Replace existing booking,switch it to Monday
RD-71,both_correct,Reschedule,Reschedule,12,Please move the booked visit to Friday and release the old slot.,yes,Friday: desired,booked visit,,Friday,Replace existing booking,move the booked visit to Friday and release the old slot
RD-73,both_correct,Reschedule,Reschedule,4,The service visit is on Tuesday. Please move the booking to Friday.,yes,Tuesday: old; Friday: desired,service visit,Tuesday,Friday,Replace existing booking,move the booking to Friday
RD-76,r173_correct_r184_miss,Reschedule,Cancel request,6,Please cancel the Thursday repair appointment and put it on Monday instead.,yes,Thursday: old; Monday: desired,repair appointment,Thursday,Monday,Replace existing booking,cancel ... and put it on Monday instead
RD-81,both_miss,Cancel request,Schedule check,12,Please cancel the old slot and put the same visit down for Friday.,yes,Friday: desired,same visit,,Friday,Replace existing booking,cancel the old slot and put the same visit down for Friday
RD-86,r173_correct_r184_miss,Reschedule,Job status,,Is my visit still booked? Please move it to Thursday.,yes,Thursday: desired,visit,,Thursday,Replace existing booking,move it to Thursday
RD-89,both_correct,Reschedule,Reschedule,6,Please move the Thursday repair appointment to Monday and release Thursday.,yes,Thursday: old; Monday: desired,repair appointment,Thursday,Monday,Replace existing booking,move ... to Monday and release Thursday
RD-93,both_miss,Schedule check,Cancel request,,Cancel my Monday booking and put the same visit on Wednesday.,yes,Monday: old; Wednesday: desired,booking / same visit,Monday,Wednesday,Replace existing booking,cancel my Monday booking and put the same visit on Wednesday
RD-95,r173_miss_r184_correct,Job status,Reschedule,,Is the repair visit confirmed? Please change it from Monday to Thursday.,yes,Monday: old; Thursday: desired,repair visit,Monday,Thursday,Replace existing booking,change it from Monday to Thursday
RD-98,r173_correct_r184_miss,Reschedule,Cancel request,,Cancel the Wednesday visit and move the same visit to Friday.,yes,Wednesday: old; Friday: desired,visit,Wednesday,Friday,Replace existing booking,cancel ... and move the same visit to Friday
```
