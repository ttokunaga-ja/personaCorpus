\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{koyo-promotion-request}[Promotion request stationery]
\LoadClass[a4paper,11pt]{ltjsarticle}
\RequirePackage[top=33mm,bottom=24mm,left=25mm,right=25mm,headheight=27pt]{geometry}
\RequirePackage{luatexja-fontspec}
\setmainjfont{Noto Sans CJK JP}
\setsansjfont{Noto Sans CJK JP}
\setmainfont{Liberation Sans}
\setsansfont{Liberation Sans}
\RequirePackage{xcolor,tikz,fancyhdr,lastpage}
\definecolor{KYTeal}{HTML}{14645F}
\definecolor{KYOchre}{HTML}{CA9B42}
\definecolor{KYInk}{HTML}{273936}
\color{KYInk}
\setlength{\parindent}{0pt}
\setlength{\parskip}{7pt}
\newcommand{\KoyoLogo}{\begin{tikzpicture}[x=1mm,y=1mm,baseline=.2mm]
  \fill[KYTeal] (0,0) -- (2,0) -- (5,5.5) -- (3,5.5) -- cycle;
  \fill[KYTeal] (3,0) -- (5,0) -- (7,3.7) -- (5,3.7) -- cycle;
  \fill[KYOchre] (7.6,5.2) circle (1mm);
\end{tikzpicture}}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[R]{\textcolor{KYTeal}{\KoyoLogo\enspace\bfseries 向陽販売促進株式会社}}
\fancyfoot[L]{\small\textcolor{KYTeal}{向陽販売促進株式会社｜営業課}}
\fancyfoot[R]{\small\textcolor{KYTeal}{\thepage\ / \pageref{LastPage}}}
\renewcommand{\headrulewidth}{0pt}
\renewcommand{\footrulewidth}{.4pt}
\newcommand{\KoyoRequest}[5]{%
  {\small\raggedleft 依頼番号：#2\par 発行日：#3\par 発行担当：#4\par}%
  \medskip
  #5 御中\par
  \medskip
  {\LARGE\bfseries\color{KYTeal}#1\par}%
  {\color{KYOchre}\rule{\linewidth}{1.2pt}}\par
}
\newcommand{\KoyoSection}[1]{%
  \par\medskip\noindent
  \textcolor{KYTeal}{\rule[-.4ex]{2.5pt}{1.6ex}\enspace\bfseries #1}\par
}
