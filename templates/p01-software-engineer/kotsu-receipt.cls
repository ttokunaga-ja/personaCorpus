\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{kotsu-receipt}[2026/02/12 Printed transport receipts]
\LoadClass[10pt,a4paper]{article}
\RequirePackage{luatexja-fontspec}
\RequirePackage[margin=24mm]{geometry}
\setmainjfont{Noto Sans CJK JP}
\setsansfont{Liberation Sans}
\renewcommand{\familydefault}{\sfdefault}
\pagestyle{empty}

\newenvironment{TransportReceipt}[1]{%
  \par\noindent\begin{minipage}{#1}%
    \setlength{\parindent}{0pt}%
    \setlength{\parskip}{3pt}%
    \small
}{%
  \end{minipage}\par\medskip
}
\newcommand{\ReceiptHeading}[1]{%
  {\centering\large\bfseries #1\par}%
  \hrule\smallskip
}
\newcommand{\ReceiptLine}[2]{%
  \noindent #1\hfill #2\par
}
\newcommand{\ReceiptAmount}[1]{%
  \smallskip\hrule\smallskip
  \ReceiptLine{領収金額}{{\large\bfseries #1}}%
}
