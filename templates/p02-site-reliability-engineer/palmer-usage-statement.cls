\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{palmer-usage-statement}[Palmer capacity usage statement]
\LoadClass{palmer-capacity-forecast}
\fancyfoot[L]{\color{PalmerPlum}\sffamily\footnotesize Capacity usage}

\newcommand{\PalmerUsageStatement}[6]{%
  \PalmerReport{#1}{#2}{#4}{#5}{#6}%
  \noindent{\sffamily\small\textbf{Version}\enspace #3}\par}
\newcommand{\PalmerUsageHead}[1]{\color{white}\sffamily\bfseries #1}
\newcommand{\PalmerUsageHeader}{%
  \rowcolor{PalmerPlum}%
  \PalmerUsageHead{Start (UTC)} &
  \PalmerUsageHead{End (UTC)} &
  \PalmerUsageHead{Minutes} &
  \PalmerUsageHead{GBP/min} &
  \PalmerUsageHead{Charge (GBP)}\\}
\newenvironment{PalmerUsageLines}{%
  \small\setlength{\tabcolsep}{3mm}\renewcommand{\arraystretch}{1.55}%
  \begin{longtable}{%
    >{\raggedright\arraybackslash}p{38mm}
    >{\raggedright\arraybackslash}p{38mm}
    >{\raggedleft\arraybackslash}p{16mm}
    >{\raggedleft\arraybackslash}p{18mm}
    >{\raggedleft\arraybackslash}p{26mm}}
    \PalmerUsageHeader\endfirsthead
    \PalmerUsageHeader\endhead
    \arrayrulecolor{PalmerPlum}\bottomrule\endfoot
}{%
  \end{longtable}}
\newcommand{\PalmerUsageTotal}[1]{%
  \rowcolor{PalmerLilac}%
  \multicolumn{4}{r}{\sffamily\bfseries Total usage (GBP)} &
  \textbf{#1}\\*}
\newcommand{\PalmerUsageNote}[1]{%
  \multicolumn{5}{>{\raggedright\arraybackslash}p{160mm}}{\itshape #1}\\}
