\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{kuon-schedule}[Kuon Interior schedule replies]
\LoadClass[10pt,a4paper]{ltjsarticle}
\RequirePackage[margin=20mm,headheight=26pt,headsep=8mm]{geometry}
\RequirePackage{luatexja-fontspec,xcolor,tikz,fancyhdr,array,longtable,booktabs}

\setmainfont{Liberation Sans}
\setmainjfont{Noto Sans CJK JP}
\definecolor{kuonbrick}{HTML}{A04332}
\definecolor{kuonink}{HTML}{30343A}
\AtBeginDocument{\color{kuonink}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\setlength{\LTleft}{0pt}
\setlength{\LTright}{0pt}

\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\color{kuonbrick}%
  \begin{tikzpicture}[x=1mm,y=1mm,baseline=-.3mm]
    \fill (0,0) rectangle (1.4,6);
    \fill (2.1,5) -- (5.9,5) -- (3.4,3) -- (5.9,1) -- (4,1) -- (2.1,2.6) -- cycle;
  \end{tikzpicture}\enspace{\large\bfseries 久遠インテリア}}
\fancyhead[R]{\small\color{kuonink}工程連絡}
\fancyfoot[L]{\small\color{kuonink}久遠インテリア\quad 工程連絡}
\fancyfoot[R]{\small\color{kuonink}\thepage}
\renewcommand{\headrulewidth}{0pt}

\newcommand{\KuonHeading}[5]{%
  {\color{kuonbrick}\rule{28mm}{1.2pt}\par}
  {\LARGE\bfseries #1\par}\medskip
  \begin{tabular}{@{}p{95mm}p{68mm}@{}}
    宛先\enspace #4 & 発行日\enspace #3\\
    回答番号\enspace #2 & 発行担当\enspace #5
  \end{tabular}\par\medskip
}
\newcommand{\KuonSection}[1]{\par\medskip{\large\bfseries\color{kuonbrick}#1\par}\nobreak}
\newcommand{\KuonColumn}[1]{\textcolor{kuonbrick}{\bfseries #1}}
\newenvironment{KuonScheduleTable}[4]
  {\small\setlength{\tabcolsep}{6pt}\renewcommand{\arraystretch}{1.55}%
   \begin{longtable}{>{\raggedleft\arraybackslash}p{11mm}%
                     >{\raggedright\arraybackslash}p{47mm}%
                     >{\raggedright\arraybackslash}p{30mm}%
                     >{\raggedright\arraybackslash}p{64mm}}%
   \toprule
   \KuonColumn{#1}&\KuonColumn{#2}&\KuonColumn{#3}&\KuonColumn{#4}\\
   \midrule\endhead}
  {\\\bottomrule\end{longtable}}
