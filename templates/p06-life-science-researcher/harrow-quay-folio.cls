\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{harrow-quay-folio}[2026/05/08 Harrow Quay Hotel guest records]
\LoadClass[10pt,letterpaper]{article}
\RequirePackage[margin=1in]{geometry}
\RequirePackage{fontspec,booktabs,xcolor}
\setmainfont{Liberation Sans}
\definecolor{HarrowInk}{HTML}{304944}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\pagestyle{empty}
\newcommand{\HarrowFolio}[4]{%
  {\Large\scshape\color{HarrowInk} Harrow Quay Hotel\par}
  {\color{HarrowInk}\rule{\linewidth}{1pt}\par}
  {\LARGE\bfseries Guest folio\par}
  \textbf{Folio} #1\hfill\textbf{Issued} #2\par
  \textbf{Guest} #3\par
  \textbf{Stay} #4\par\medskip}
\newenvironment{HarrowCharges}{%
  \begin{tabular}{@{}lp{1.95in}rrr@{}}\toprule
  Service date & Description & Room (USD) & Tax (USD) & Amount (USD) \\\midrule
}{\bottomrule\end{tabular}}
\newcommand{\HarrowCardSlip}[1]{%
  \centering
  \begin{minipage}{2.75in}
  \ttfamily\raggedright
  \textbf{HARROW QUAY HOTEL}\par
  FRONT DESK / CARDHOLDER COPY\par
  \rule{\linewidth}{.4pt}\par
  #1\par
  \rule{\linewidth}{.4pt}
  \end{minipage}\par}
