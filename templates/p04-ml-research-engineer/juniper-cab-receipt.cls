\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{juniper-cab-receipt}[2026/02/10 Juniper City Cab paper receipt]
\LoadClass[10pt,letterpaper]{article}
\RequirePackage[letterpaper,margin=1in]{geometry}
\RequirePackage{fontspec}
\setmonofont{Liberation Mono}
\pagestyle{empty}
\setlength{\parindent}{0pt}
\newcommand{\JuniperReceipt}[3]{%
  \begin{center}
    \begingroup
    \setlength{\fboxsep}{12pt}%
    \fbox{%
      \begin{minipage}{2.55in}
        \ttfamily\small
        \centering\textbf{JUNIPER CITY CAB}\par
        SAN DIEGO\par\smallskip
        \raggedright
        Receipt #1\hfill #2\par
        \smallskip\hrule\smallskip
        #3\par
      \end{minipage}%
    }%
    \endgroup
  \end{center}
}
