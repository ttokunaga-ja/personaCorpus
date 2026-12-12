\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{palmer-usage-statement}[Palmer capacity usage statement]
\LoadClass{palmer-capacity-forecast}
\fancyfoot[L]{\color{PalmerPlum}\sffamily\footnotesize Capacity usage}

\newcommand{\PalmerUsageStatement}[6]{%
  \PalmerReport{#1}{#2}{#4}{#5}{#6}%
  \noindent{\sffamily\small\textbf{Version}\enspace #3}\par}
\newcommand{\PalmerUsageHead}[1]{\color{white}\sffamily\bfseries #1}
\newenvironment{PalmerUsageLines}{%
  \small\renewcommand{\arraystretch}{1.55}%
  \begin{tabular*}{\linewidth}{@{\extracolsep{\fill}}l l r r r}
    \rowcolor{PalmerPlum}%
    \PalmerUsageHead{Start (UTC)} &
    \PalmerUsageHead{End (UTC)} &
    \PalmerUsageHead{Minutes} &
    \PalmerUsageHead{GBP/min} &
    \PalmerUsageHead{Charge (GBP)}\\
}{%
  \end{tabular*}
  \par}
\newcommand{\PalmerUsageTotal}[1]{%
  \rowcolor{PalmerLilac}%
  \multicolumn{4}{r}{\sffamily\bfseries Total usage (GBP)} &
  \textbf{#1}\\}
