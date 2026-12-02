\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{german-subscription-notice}[2024/12/01 Printed subscription circular]
\LoadClass[11pt,a5paper]{article}
\RequirePackage[margin=19mm]{geometry}
\RequirePackage{fontspec,luatexja-fontspec,xcolor}
\ltjdefcharrange{10}{"2018-"201A,"201C-"201E}
\ltjsetparameter{jacharrange={-10}}
\setmainfont{Liberation Serif}
\setmainjfont{Noto Serif CJK JP}
\definecolor{NoticeInk}{HTML}{332D24}
\definecolor{NoticeRule}{HTML}{715635}
\pagestyle{empty}
\setlength{\parindent}{1em}
\setlength{\parskip}{5pt plus 1pt}
\AtBeginDocument{\color{NoticeInk}}
\newcommand{\NoticeHeading}[4]{%
  \begin{center}
    {\small\scshape #1\par}
    \smallskip{\color{NoticeRule}\rule{0.82\linewidth}{0.45pt}\par}
    \medskip{\small\bfseries Aufruf zur Subskription\par}
    \smallskip{\LARGE\bfseries #2\par}
    \smallskip{\normalsize #3\par}
  \end{center}
  \begin{flushright}\small #4\end{flushright}}
\newcommand{\NoticeImprint}[1]{%
  \par\medskip\noindent{\color{NoticeRule}\rule{24mm}{0.45pt}}\par
  \noindent{\small #1\par}}
\endinput
