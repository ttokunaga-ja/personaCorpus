\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{langley-meeting-note}[2026/05/12 Langley Historical Trust meeting notes]
\LoadClass{langley-research-paper}

\fancyfoot[L]{\small\color{LangleyPlum}York\hspace{0.6em}/\hspace{0.6em}Internal meeting note}

\newcommand{\MeetingHeading}[5]{%
  {\small\color{LangleyPlum}\itshape Internal meeting note\par}%
  \vspace{4pt}%
  {\LARGE\color{LangleyPlum}#1\par}%
  \vspace{4pt}%
  {\small
   \begin{tabularx}{\linewidth}{@{}lX@{}}
     Ref. & #2\\
     Dated & #3\\
     From & #4\\
     For & #5
   \end{tabularx}\par}%
  \medskip}
