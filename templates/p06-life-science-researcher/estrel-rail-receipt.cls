\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{estrel-rail-receipt}[2026/05/01 Estrel Rail passenger receipts]
\LoadClass[10pt,letterpaper]{article}
\RequirePackage[margin=.9in]{geometry}
\RequirePackage{fontspec,booktabs,xcolor}
\setmainfont{Liberation Sans}
\definecolor{EstrelBlue}{HTML}{263753}
\definecolor{EstrelCopper}{HTML}{98512D}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\pagestyle{empty}
\newcommand{\EstrelReceipt}[3]{%
  {\Large\bfseries\color{EstrelBlue} ESTREL RAIL\par}
  {\color{EstrelCopper}\rule{\linewidth}{1.5pt}\par}
  {\LARGE\bfseries Passenger receipt\par}
  \textbf{Booking} #1\hfill\textbf{Issued} #2\par
  \textbf{Passenger} #3\par\medskip}
\newenvironment{EstrelJourney}{%
  \begin{tabular}{@{}lp{2.15in}p{2.5in}@{}}\toprule
  Leg & Route & Travel date or validity \\\midrule
}{\bottomrule\end{tabular}}
