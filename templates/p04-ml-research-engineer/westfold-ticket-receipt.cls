\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{westfold-ticket-receipt}[2026/02/05 Westfold Air ticket receipt]
\LoadClass[10pt,letterpaper]{article}
\RequirePackage[letterpaper,margin=.83in]{geometry}
\RequirePackage{fontspec,xcolor,booktabs,tabularx}
\setmainfont{Liberation Sans}
\definecolor{WestfoldBlue}{HTML}{173850}
\definecolor{WestfoldRule}{HTML}{477E92}
\pagestyle{empty}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\newcommand{\WestfoldReceipt}[3]{%
  {\large\bfseries\color{WestfoldBlue} Westfold Air\hfill Passenger Services\par}%
  {\color{WestfoldRule}\rule{\linewidth}{1.1pt}\par}%
  {\LARGE\bfseries\color{WestfoldBlue} Electronic Ticket Receipt\par}%
  \textbf{Passenger:} #1\hfill\textbf{Receipt:} #2\par
  \textbf{Issued:} #3\par\medskip
}
