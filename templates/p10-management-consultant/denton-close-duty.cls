\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{denton-close-duty}[2026/03/23 Denton Finance close duty guidance]
\LoadClass{denton-close-calendar}
\RequirePackage{pict2e}

\newcommand{\dentondutytray}{%
  \begingroup\setlength{\unitlength}{0.15mm}%
  \begin{picture}(55,32)
    {\color{dentonaccent}\polygon*(0,21)(55,21)(44,0)(11,0)}%
    {\color{dentonink}\polygon*(7,25)(48,25)(48,31)(7,31)}%
  \end{picture}\endgroup}
\fancyhead[L]{\dentondutytray\enspace\large\bfseries Denton Prepared Foods Ltd}
\fancyhead[R]{\small\color{dentonaccent}\bfseries FINANCE / CLOSE DUTY}

\newcommand{\dentondutyhead}[3]{%
  \rowcolor{dentonink}\color{white}\bfseries #1 &
  \color{white}\bfseries #2 & \color{white}\bfseries #3\\}
\newenvironment{dentonduties}[3]{%
  \begingroup\setlength{\tabcolsep}{5pt}\setlength{\LTleft}{0pt}%
  \renewcommand{\arraystretch}{1.32}\arrayrulecolor{dentonaccent}%
  \begin{longtable}{>{\raggedright\arraybackslash}p{33mm}%
                    >{\raggedright\arraybackslash}p{58mm}%
                    >{\raggedright\arraybackslash}p{66mm}}
    \dentondutyhead{#1}{#2}{#3}\endfirsthead
    \dentondutyhead{#1}{#2}{#3}\endhead
}{\end{longtable}\endgroup}
\newcommand{\dentondutyentry}[3]{#1 & #2 & #3\\\hline}
