\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{acn-staff-travel}[2024/10/21 Staff travel records]
\LoadClass{acn-records-letter}
\fancyfoot[L]{\footnotesize\color{DeskWine}Staff and grants}

\newcommand{\StaffTravel}[6]{%
  {\small\bfseries\color{DeskWine}#1\par}
  {\LARGE\bfseries #2\par}
  \smallskip
  {\small\textcolor{DeskWine}{Document no.}\quad #3\quad
    \textcolor{DeskWine}{Date}\quad #4\par
    \textcolor{DeskWine}{Prepared by}\quad #5\par
    \textcolor{DeskWine}{For}\quad #6\par}
  \medskip}

\newenvironment{StaffTravelItems}[3]{%
  \renewcommand{\arraystretch}{1.15}%
  \arrayrulecolor{DeskWine}%
  \begin{longtable}{@{}>{\raggedright\arraybackslash}p{3.4in}
    >{\raggedleft\arraybackslash}p{1.2in}
    >{\raggedleft\arraybackslash}p{1.35in}@{}}%
  \hline\rowcolor{DeskPaper}
    \textcolor{DeskWine}{\bfseries #1} &
    \textcolor{DeskWine}{\bfseries #2} &
    \textcolor{DeskWine}{\bfseries #3} \\\hline\endhead
}{\hline\end{longtable}}
