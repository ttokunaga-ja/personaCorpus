\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{matsubara-report-guide}[2026/03/02 Activity report guide]
\LoadClass[a4paper,11pt]{article}
\RequirePackage[margin=24mm,top=30mm,headheight=18pt]{geometry}
\RequirePackage{luatexja-fontspec}
\RequirePackage{xcolor,fancyhdr,hyperref}
\setmainfont{Liberation Sans}
\setmainjfont{Noto Sans CJK JP}
\definecolor{MatsubaraNavy}{HTML}{263752}
\definecolor{MatsubaraGold}{HTML}{967041}
\definecolor{MatsubaraInk}{HTML}{263039}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\small\bfseries\color{MatsubaraNavy}松原学術助成財団}
\fancyhead[R]{\small\color{MatsubaraNavy}助成担当}
\fancyfoot[R]{\small\color{MatsubaraNavy}\thepage}
\renewcommand{\headrule}{\hbox to\headwidth{\color{MatsubaraGold}\leaders\hrule height .7pt\hfill}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{7pt}
\AtBeginDocument{\color{MatsubaraInk}}
\newcommand{\MatsubaraGuideHeading}[4]{%
  \hypersetup{pdftitle={#1},pdfauthor={#3}}%
  {\LARGE\bfseries\color{MatsubaraNavy}#1\par}
  {\small 案内番号\quad #2\par
   発行\quad #3\qquad #4\par}\medskip}
\newcommand{\MatsubaraGuideSection}[1]{%
  \par\medskip{\large\bfseries\color{MatsubaraNavy}#1\par}\nobreak}
