\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{koyo-year-end-notice}[2025/12/01 Year-end notice for review]
\LoadClass{koyo-promotion-request}
\AtBeginDocument{\color{KYInk}}

\newcommand{\KoyoNotice}[6]{%
  {\small\raggedleft
    案内番号：#2\par
    版：#3\par
    発行日：#4\par
    発行担当：#5\par}%
  \medskip
  #6 御中\par
  \medskip
  {\LARGE\bfseries\color{KYTeal}#1\par}%
  {\color{KYOchre}\rule{\linewidth}{1.2pt}}\par
}

\newcommand{\KoyoStopContact}[1]{%
  \par\medskip
  \noindent\begin{minipage}{\linewidth}
    {\color{KYOchre}\hrule height .6pt}
    \KoyoSection{配信停止の窓口}
    #1\par
  \end{minipage}\par
}
