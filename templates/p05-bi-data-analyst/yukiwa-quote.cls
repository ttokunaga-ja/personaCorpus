\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{yukiwa-quote}[2025/05/01 Yukiwa packaging commercial sheet]
\LoadClass[a4paper,10pt]{ltjsarticle}
\RequirePackage[left=22mm,right=22mm,top=30mm,bottom=25mm,headheight=22pt,headsep=10pt]{geometry}
\RequirePackage{luatexja-fontspec,xcolor,tikz,array,booktabs,longtable,fancyhdr}
\RequirePackage[hidelinks,unicode]{hyperref}
\setmainfont{Liberation Sans}
\setmainjfont{Noto Sans CJK JP}
\definecolor{YukiwaInk}{HTML}{342D28}
\definecolor{YukiwaCopper}{HTML}{874C36}
\definecolor{YukiwaPaper}{HTML}{F3EAE3}
\setlength{\parindent}{0pt}
\setlength{\parskip}{5pt}
\AtBeginDocument{\color{YukiwaInk}\raggedbottom}

\newcommand{\YukiwaMark}{%
  \begin{tikzpicture}[x=1mm,y=1mm,baseline=-.5mm]
    \fill[YukiwaCopper] (0,0)--(5.2,0)--(8,2.5)--(2.8,2.5)--cycle;
    \filldraw[fill=YukiwaPaper,draw=YukiwaCopper,line width=.55pt,line join=round]
      (5.2,0)--(8,2.5)--(6.5,5.5)--cycle;
  \end{tikzpicture}%
}
\newcommand{\YukiwaNumber}{}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\color{YukiwaCopper}\YukiwaMark\enspace\bfseries 雪輪包装株式会社}
\fancyhead[R]{\small 営業課}
\fancyfoot[L]{\small\color{YukiwaCopper}\YukiwaNumber}
\fancyfoot[R]{\small\thepage}
\renewcommand{\headrulewidth}{.4pt}

% Arguments: document type, title, number, revision, issue date, recipient, issuer.
\newcommand{\YukiwaHeading}[7]{%
  \gdef\YukiwaNumber{#3}%
  \hypersetup{pdftitle={#2},pdfauthor={#7}}%
  {\small\color{YukiwaCopper}\bfseries #1\par}
  {\LARGE\bfseries #2\par}\nobreak\smallskip
  {\bfseries #6\par}\nobreak\smallskip
  \begingroup
  \setlength{\fboxsep}{6pt}%
  \noindent\colorbox{YukiwaPaper}{%
    \parbox{\dimexpr\linewidth-2\fboxsep\relax}{%
      \small 文書番号\enspace #3\quad 版\enspace #4\par
      発行日\enspace #5\quad 発行担当\enspace #7%
    }%
  }\par
  \endgroup\medskip
}
\newcommand{\YukiwaSection}[1]{\par\medskip{\color{YukiwaCopper}\bfseries #1}\par\nobreak}
