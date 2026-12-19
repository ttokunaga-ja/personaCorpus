\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{wallace-intake}[2026/01/01 Service intake terms]
\LoadClass{wallace-calibration}

\fancyhead[R]{\sffamily\small\color{WallaceNavy}Service Scheduling}
\newcommand{\WallaceIntakeHeading}[4]{%
  \gdef\WallaceNumber{#1}%
  {\raggedleft\LARGE\bfseries\color{WallaceNavy}Calibration Intake Terms\par}%
  {\color{WallaceOchre}\rule{\linewidth}{1.25pt}\par}%
  \begin{tabular}{@{}p{.56\linewidth}p{.38\linewidth}@{}}
    \WallaceLabel{Customer} & \WallaceLabel{Service reference}\\
    #3 & #1 \\[6pt]
    \WallaceLabel{Prepared by} & \WallaceLabel{Date of issue}\\
    #4 & #2
  \end{tabular}\par\medskip
}
