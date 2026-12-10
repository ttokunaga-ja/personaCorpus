\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{misasa-test-schedule}[2025/05/14 Test schedule]
\LoadClass[a4paper,10pt]{ltjsarticle}
\RequirePackage[left=20mm,right=20mm,top=29mm,bottom=21mm,headheight=18pt,headsep=6mm]{geometry}
\RequirePackage{luatexja-fontspec}
\setmainjfont{Noto Sans CJK JP}
\setmainfont{Liberation Sans}
\RequirePackage[table]{xcolor}
\RequirePackage{array,longtable,fancyhdr}
\definecolor{MSSBlue}{HTML}{244460}
\definecolor{MSSPale}{HTML}{E6EEF4}
\definecolor{MSSInk}{HTML}{263139}
\AtBeginDocument{\color{MSSInk}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{5pt}
\pagestyle{fancy}
\fancyhf{}
\renewcommand{\headrulewidth}{0.6pt}
\renewcommand{\headrule}{\hbox to\headwidth{\color{MSSBlue}\leaders\hrule height\headrulewidth\hfill}}
\fancyhead[L]{\color{MSSBlue}\bfseries 三篠電設株式会社}
\fancyhead[R]{\small\color{MSSBlue}工事部}
\fancyfoot[L]{\small\color{MSSBlue}設備工程}
\fancyfoot[R]{\small\thepage}

\newcommand{\TestScheduleHeading}[6]{%
  {\LARGE\bfseries\color{MSSBlue}#1\par}%
  \begingroup\small\renewcommand{\arraystretch}{1.5}%
  \begin{tabular}{@{}>{\columncolor{MSSPale}}p{18mm}p{63mm}>{\columncolor{MSSPale}}p{17mm}p{49mm}@{}}
    工事名 & #2 & 発行日 & #5 \\
    文書番号 & #3 & 作成者 & #6 \\
    版 & #4 & 提出先 & 湊梁建設株式会社
  \end{tabular}\par\endgroup\medskip
}
\newcommand{\TestScheduleSection}[1]{\par\medskip{\large\bfseries\color{MSSBlue}#1\par}}
\newenvironment{TestScheduleTable}{%
  \setlength{\LTleft}{0pt}\setlength{\tabcolsep}{4pt}%
  \renewcommand{\arraystretch}{1.5}%
  \begin{longtable}{@{}p{22mm}p{29mm}p{57mm}p{49mm}@{}}
    \rowcolor{MSSPale}\bfseries 日付 & \bfseries 時刻 &
    \bfseries 工程区分 & \bfseries 調整事項 \\ \endhead
}{\end{longtable}}
