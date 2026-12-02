\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{saint-aubin-copy-quote}[2025/05/01 Archives de Saint-Aubin-sur-Rive copy estimates]
\LoadClass{saint-aubin-inventory}
\newcommand{\QuoteHeading}[5]{%
  \fancyfoot[C]{\small\color{ArchiveGreen}#2}%
  {\setlength{\fboxsep}{9pt}%
   \noindent\colorbox{ArchiveGreen!8}{%
     \parbox{\dimexpr\linewidth-2\fboxsep\relax}{%
        {\small\bfseries\color{ArchiveGreen}DEVIS DE REPRODUCTION\par}%
        \smallskip{\LARGE\bfseries\color{ArchiveGreen}#1\par}%
        \medskip
        {\small\textbf{Devis n\textsuperscript{o}}\enspace#2\hspace{1em}\textbf{Émis le}\enspace#3\par
        \textbf{Établi par}\enspace#4\hspace{1em}\textbf{Destinataire}\enspace#5\par}}}\par}}
\newcommand{\QuoteColumns}{%
  \textbf{N\textsuperscript{o}} & \textbf{Prestation et cote} & \textbf{Qté} &
  \textbf{Unité} & \textbf{Montant (EUR)}\\\midrule}
\newenvironment{QuoteEntries}{%
  \begingroup
  \setlength{\tabcolsep}{4pt}%
  \setlength{\extrarowheight}{3pt}%
  \begin{longtable}{@{}>{\raggedleft\arraybackslash}p{9mm}@{\hspace{5mm}}%
    >{\raggedright\arraybackslash}p{63mm}%
    >{\raggedleft\arraybackslash}p{13mm}@{\hspace{5mm}}%
    >{\raggedright\arraybackslash}p{22mm}%
    >{\raggedleft\arraybackslash}p{35mm}@{}}%
    \arrayrulecolor{ArchiveGreen}%
    \toprule\QuoteColumns\endfirsthead
    \toprule\QuoteColumns\endhead
    \midrule\endfoot
    \bottomrule\endlastfoot
}{\end{longtable}\endgroup}
\newcommand{\QuoteTotal}[2]{%
  \multicolumn{4}{@{}l}{\bfseries\color{ArchiveGreen}#1} & \textbf{#2}\\}
\endinput
