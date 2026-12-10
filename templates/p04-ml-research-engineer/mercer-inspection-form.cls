\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{mercer-inspection-form}[Mercer inspection record]
\LoadClass[11pt,letterpaper]{article}
\RequirePackage[margin=.8in]{geometry}
\RequirePackage{fontspec}
\RequirePackage{luatexja-fontspec}
\RequirePackage{xcolor}
\RequirePackage{fancyhdr}
\RequirePackage{tabularx}
\setmainfont{Liberation Sans}
\setsansfont{Liberation Sans}
\setmainjfont{Noto Sans CJK JP}
\setsansjfont{Noto Sans CJK JP}
\ltjdefcharrange{10}{"2018-"2019,"201C-"201D}
\ltjsetparameter{jacharrange={-10}}
\definecolor{MercerInk}{HTML}{242331}
\definecolor{MercerPlum}{HTML}{593875}
\definecolor{MercerOchre}{HTML}{A56720}
\AtBeginDocument{\color{MercerInk}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\setlength{\headheight}{16pt}
\newcommand{\MercerMark}{\makebox[16pt][l]{%
  \textcolor{MercerPlum}{\rule{4pt}{4pt}}\hspace{1pt}%
  \raisebox{3pt}{\textcolor{MercerPlum}{\rule{4pt}{4pt}}}\hspace{1pt}%
  \raisebox{6pt}{\textcolor{MercerOchre}{\rule{4pt}{4pt}}}}}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\color{MercerPlum}\small\bfseries\MercerMark\hspace{.5em}Mercer Document Research Inc}
\fancyhead[R]{\color{MercerPlum}\small Inspection record}
\fancyfoot[R]{\color{MercerInk}\small Page \thepage}
\renewcommand{\headrule}{%
  \hbox{\textcolor{MercerPlum}{\rule{\headwidth}{\headrulewidth}}}%
  \vskip-\headrulewidth}

% Record number, inspection date, equipment, and location.
\newcommand{\InspectionRecord}[4]{%
  {\Large\bfseries\color{MercerPlum} Inspection record}\par
  \begin{tabularx}{\textwidth}{@{}X X@{}}
    \textbf{Record:} #1 & \textbf{Inspection date:} #2 \\
    \textbf{Equipment:} #3 & \textbf{Location:} #4
  \end{tabularx}\par
}

\newcommand{\InspectionSection}[1]{%
  \par\medskip\noindent
  {\color{MercerPlum}\bfseries #1}\par\nobreak
  {\color{MercerPlum!30}\hrule}\nobreak\smallskip
}

\newcommand{\InspectionSignature}[2]{%
  \par\medskip\noindent
  \begin{tabularx}{\textwidth}{@{}X X@{}}
    \textbf{Signed by:} #1 & \textbf{Time:} #2
  \end{tabularx}\par
}
