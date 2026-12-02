\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{ashinosaka-site-sheet}[2025/02/05 Ashinosaka site sheet]
\LoadClass[a4paper,10pt]{ltjsarticle}
\RequirePackage[left=18mm,right=18mm,top=28mm,bottom=23mm,headheight=20pt,headsep=9pt]{geometry}
\RequirePackage{luatexja-fontspec,xcolor,tikz,booktabs,longtable,fancyhdr}
\RequirePackage[hidelinks]{hyperref}
\setmainfont{Liberation Sans}
\setmainjfont{Noto Sans CJK JP}
\definecolor{AshInk}{HTML}{25332F}
\definecolor{AshGreen}{HTML}{3B6252}
\definecolor{AshPaper}{HTML}{E9F0EC}
\AtBeginDocument{\color{AshInk}\raggedbottom}
\setlength{\parindent}{0pt}
\setlength{\parskip}{5pt}

\newcommand{\AshMark}{%
  \begin{tikzpicture}[x=1mm,y=1mm,baseline=-.6mm]
    \draw[AshGreen,line width=.8pt] (0,0)--(0,4)--(6,4) (2,0)--(2,2)--(6,2);
  \end{tikzpicture}%
}
\newcommand{\AshNumber}{}
\newcommand{\AshKind}{}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\color{AshGreen}\AshMark\enspace\bfseries 芦野坂店舗設計株式会社}
\fancyhead[R]{\small\AshKind}
\fancyfoot[L]{\small\color{AshGreen}\AshNumber}
\fancyfoot[R]{\small\thepage}
\renewcommand{\headrulewidth}{.5pt}

\newcommand{\AshSheetHeading}[5]{%
  \gdef\AshKind{#1}%
  \gdef\AshNumber{#3}%
  \hypersetup{pdftitle={#2},pdfauthor={#5}}%
  {\LARGE\bfseries #2\par}\nobreak\smallskip
  \begingroup
    \setlength{\fboxsep}{3mm}%
    \noindent\colorbox{AshPaper}{%
      \parbox{\dimexpr\linewidth-2\fboxsep\relax}{%
        \small 図書番号\enspace #3\hfill 発行日\enspace #4\hfill 担当\enspace #5%
      }%
    }\par
  \endgroup\medskip
}
