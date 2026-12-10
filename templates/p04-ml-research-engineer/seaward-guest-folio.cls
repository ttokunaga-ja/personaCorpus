\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{seaward-guest-folio}[2026/02/12 Seaward Court Hotel guest folio]
\LoadClass[11pt,letterpaper]{article}
\RequirePackage[letterpaper,margin=.92in]{geometry}
\RequirePackage{fontspec,xcolor,booktabs,tabularx}
\setmainfont{Liberation Serif}
\definecolor{SeawardGreen}{HTML}{34544C}
\pagestyle{empty}
\setlength{\parindent}{0pt}
\setlength{\parskip}{5pt}
\newcommand{\SeawardFolio}[4]{%
  \begin{center}
    {\Large\color{SeawardGreen}Seaward Court Hotel\par}
    {\color{SeawardGreen}\rule{.42\linewidth}{.6pt}\par}
    {\large Guest Folio\par}
  \end{center}
  \textbf{Guest:} #1\hfill\textbf{Folio:} #2\par
  \textbf{Reservation:} #3\hfill\textbf{Departure:} #4\par\medskip
}
