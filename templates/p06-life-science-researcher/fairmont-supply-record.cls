\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{fairmont-supply-record}[2025/03/05 Fairmont supply record]
\LoadClass{fairmont-medium-certificate}

\newcommand{\FairmontSupplyRecord}[4]{%
  {\Large\bfseries\FairmontMark\hspace{.5em}Fairmont Culture Materials Inc\par}%
  {\small\bfseries\color{FCMRust}SUPPLY RECORDS\par}%
  \vspace{13pt}{\color{FCMRust}\rule{\linewidth}{1.2pt}}\par
  {\LARGE\bfseries #1\par}%
  \medskip
  \begingroup\setlength{\fboxsep}{9pt}%
  \colorbox{FCMSand}{\parbox{\dimexpr\linewidth-2\fboxsep\relax}{%
    \textbf{Reference}\enspace #2\hfill\textbf{Record date}\enspace #3\par
    \textbf{Issued by}\enspace #4}}\par\endgroup\medskip}
