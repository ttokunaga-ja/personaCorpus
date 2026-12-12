---
path: Documents/Correspondence/Re Endpoint check on noon timings.eml
kind: text
author: Emily Chen
derived_from:
---
From: Emily Chen <emily@mercer-document.example>
To: Vanessa Nguyen <vanessa@mercer-document.example>
Cc: Brandon Romero <brandon@mercer-document.example>
Date: Fri, 11 Sep 2026 09:58:00 -0700
Subject: Re: Endpoint check on noon timings
Message-ID: <5f43e1d2-e7c4-4218-8b90-c81d17a5f46b@mercer-document.example>
In-Reply-To: <4a61a42c-7385-43df-9a32-f9595cbb570e@mercer-document.example>
References: <4a61a42c-7385-43df-9a32-f9595cbb570e@mercer-document.example>

Hi Vanessa,

I've attached the draft with comments. The 450 seconds in the second-read column is the p95 of the initial output, not the final output. LD-0720 illustrates the boundary issue: its first output is at 12:11:09, but its final output is at 12:17:05, so it is still unfinished just before 12:15.

Please keep the first mark as an internal intermediate point for tracing, but calculate p95 for both alternatives from acceptance to final output. Could you also take the unfinished count from the final marks and keep later finishes with their original arrival cohort?

Thanks,
Emily

On Thu, Sep 10, 2026 at 2:06 PM Vanessa Nguyen <vanessa@mercer-document.example> wrote:
> Hi Emily,
>
> Could you look over the attached working draft tomorrow morning? It follows the 360 records accepted in the 12:00–12:15 interval. Please check which output column I used for the elapsed time and whether the unfinished count handles the 12:15 boundary correctly.
>
> Brandon's timing file retains the rows beyond 15:00, so the end of the arrival schedule should not truncate a final output. I have noted the column I used in the draft; I'd rather settle the endpoint before we take the comparison to the lab.
>
> Thanks,
> Vanessa

Attachment: Noon timings - Emily comments.docx
Attachment source: Downloads/Noon timings - Emily comments.docx
