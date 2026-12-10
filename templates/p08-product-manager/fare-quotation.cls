\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{fare-quotation}[Transport fare quotation]
\LoadClass[a4paper,11pt]{article}
\RequirePackage[margin=22mm,top=32mm,bottom=24mm,headheight=24pt]{geometry}
\RequirePackage{luatexja-fontspec}
\setmainfont{Liberation Sans}
\setmainjfont{Noto Serif CJK JP}
\RequirePackage[table]{xcolor}
\RequirePackage{array,fancyhdr,lastpage,longtable,tikz}
\definecolor{FQplum}{HTML}{663D58}
\definecolor{FQpale}{HTML}{F1E9EF}
\definecolor{FQink}{HTML}{302932}
\newcommand{\FQSymbol}{\begin{tikzpicture}[x=1mm,y=1mm,baseline=-1mm]
  \draw[FQplum,thick,rounded corners=1pt] (0,0) rectangle (7.5,4.5);
  \draw[FQplum,densely dotted,thick] (5.3,0.6)--(5.3,3.9);
  \draw[FQplum,thick] (1.2,2.3)--(4,2.3);
\end{tikzpicture}}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[R]{\small\color{FQplum}運賃見積書}
\fancyfoot[R]{\small\color{FQplum}\thepage\ / \pageref{LastPage}}
\renewcommand{\headrule}{\color{FQplum}\hrule height 1pt\vskip-1pt}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\AtBeginDocument{\color{FQink}}
\newcommand{\FQLabel}[1]{\cellcolor{FQpale}\textcolor{FQplum}{\bfseries #1}}
\newcommand{\FQQuote}[7]{%
  \fancyhead[L]{\FQSymbol\quad\small\bfseries\color{FQplum}#1}%
  \fancyfoot[L]{\small\color{FQink}#1\quad 見積番号 #3}%
  {\LARGE\bfseries\color{FQplum}運賃見積書\par}
  {\large #2\ 御中\par}\smallskip
  {\small\renewcommand{\arraystretch}{1.45}
    \begin{tabular}{@{}p{21mm}p{57mm}p{20mm}p{49mm}@{}}
      \FQLabel{見積番号} & #3 & \FQLabel{版} & #4 \\
      \FQLabel{発行日} & #5 & \FQLabel{見積担当} & #6 \\
      \FQLabel{有効期限} & #7 & & \\
    \end{tabular}\par}%
}
\newcommand{\FQSection}[1]{\par\medskip{\large\bfseries\color{FQplum}#1\par}\nobreak}
\newcommand{\FQHead}[1]{\textcolor{white}{\bfseries\strut #1}}
\newcommand{\FQFareHeader}{\rowcolor{FQplum}
  \FQHead{順} & \FQHead{利用区間・運賃条件} & \FQHead{運賃（円）} & \FQHead{適用・備考} \\}
\newenvironment{FQFares}{%
  \begin{longtable}{@{}>{\raggedleft\arraybackslash}p{10mm}@{\hspace{5mm}}%
    >{\raggedright\arraybackslash}p{63mm}>{\raggedleft\arraybackslash}p{24mm}@{\hspace{5mm}}%
    >{\raggedright\arraybackslash}p{47mm}@{}}
  \FQFareHeader\endfirsthead
  \FQFareHeader\endhead
  \arrayrulecolor{FQplum}\hline\endlastfoot
}{\end{longtable}}
