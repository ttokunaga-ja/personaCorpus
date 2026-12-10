\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{rosedale-practice-meeting-notes}[Rosedale practice meeting notes]
\LoadClass{rosedale-meeting-agenda}
\raggedbottom

\newcommand{\RoseMemo}[4]{%
  \hypersetup{pdftitle={#1},pdfauthor={#4}}%
  \fancyfoot[L]{\small\color{RoseBrick}\bfseries Practice meeting notes}%
  \fancyfoot[R]{\small\color{RoseSlate}#2\quad / \quad\thepage}%
  {\small\bfseries\color{RoseBrick} PRACTICE MEETING NOTES\par}%
  {\huge\bfseries #1\par}%
  \begingroup
  \setlength{\fboxsep}{8pt}%
  \noindent\colorbox{RoseLinen}{%
    \parbox{\dimexpr\linewidth-2\fboxsep\relax}{\small\raggedright
      \textbf{Ref.}\enspace #2\quad\textbf{Issued}\enspace #3%
      \quad\textbf{Prepared by}\enspace #4}}\par
  \endgroup
  \medskip
}

\newcommand{\RoseDecision}[4]{%
  \par\noindent\begin{minipage}{\linewidth}
    \setlength{\parskip}{8pt}%
    \RoseItem{#1}{#2\par\textbf{Owner}\enspace #3\quad\textbf{Due}\enspace #4}%
  \end{minipage}\par
}

\newcommand{\RoseCarryForward}[4]{%
  \par\noindent\begin{minipage}{\linewidth}
    \setlength{\parskip}{8pt}%
    \RoseItem{#1}{#2\par\textbf{Reason held}\enspace #3\par\textbf{Return to chair}\enspace #4}%
  \end{minipage}\par
}
