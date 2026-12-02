\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{nitta-polishing-conditions}[Nitta polishing conditions record]
\LoadClass[a4paper,10pt]{article}
\RequirePackage{luatexja-fontspec}
\setmainfont{Liberation Sans}
\setmainjfont{Noto Sans CJK JP}
\RequirePackage[left=21mm,right=21mm,top=31mm,bottom=24mm,headheight=25pt]{geometry}
\RequirePackage[table]{xcolor}
\RequirePackage{array,longtable,tabularx,tikz,fancyhdr,needspace}

\definecolor{NittaOrange}{HTML}{973909}
\definecolor{NittaInk}{HTML}{282623}
\definecolor{NittaSand}{HTML}{F6EDE3}
\AtBeginDocument{\color{NittaInk}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{5pt}

\newcommand{\NittaMark}{%
  \begin{tikzpicture}[baseline=-1mm,x=1mm,y=1mm]
    \fill[NittaOrange] (3.2,3.2) circle[radius=3.2];
    \fill[white] (3.2,3.2) circle[radius=.75];
    \draw[white,line width=.45pt] (4.8,1.7)
      arc[start angle=-43,end angle=43,radius=2.2];
    \draw[white,line width=.45pt] (1.6,4.7)
      arc[start angle=137,end angle=223,radius=2.2];
  \end{tikzpicture}%
}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\NittaMark\enspace\bfseries 新田精密研磨株式会社}
\fancyhead[R]{\small\color{NittaOrange}工程記録}
\fancyfoot[L]{\small\NittaDocumentNumber}
\fancyfoot[R]{\small\thepage}
\renewcommand{\headrulewidth}{0pt}
\renewcommand{\footrulewidth}{.35pt}
\newcommand{\NittaDocumentNumber}{}
\newcommand{\NittaLabel}[1]{\textcolor{NittaOrange}{\bfseries #1}}

\newcommand{\NittaHeading}[5]{%
  \gdef\NittaDocumentNumber{#1}%
  {\color{NittaOrange}\rule{\linewidth}{1.15pt}\par}%
  \vspace{1mm}%
  {\LARGE\bfseries 研磨条件記録\par}%
  \medskip
  \begingroup
  \renewcommand{\arraystretch}{1.5}%
  \begin{tabularx}{\linewidth}{@{}p{18mm}p{48mm}p{18mm}X@{}}%
    \NittaLabel{記録番号} & #1 & \NittaLabel{発行日} & #2 \\
    \NittaLabel{発行者} & #3 & \NittaLabel{宛先} & #4 \\
    \NittaLabel{対象} &
    \multicolumn{3}{p{\dimexpr\linewidth-18mm-2\tabcolsep\relax}@{}}{#5} \\
  \end{tabularx}\par
  \endgroup
}

\newcommand{\NittaSection}[1]{%
  \par\addvspace{9pt}\Needspace{4\baselineskip}%
  {\colorbox{NittaSand}{%
    \parbox{\dimexpr\linewidth-2\fboxsep\relax}{%
      \strut\hspace{2mm}\bfseries\color{NittaOrange}#1}}}\par\nopagebreak
}

\newcommand{\NittaConditionColumns}{%
  \rowcolor{NittaSand}%
  \NittaLabel{治具・識別} &
  \NittaLabel{測点・状態} &
  \NittaLabel{差 (mm)} &
  \NittaLabel{条件・観察記録}\\\hline
}
\newenvironment{NittaConditionTable}{%
  \renewcommand{\arraystretch}{1.45}%
  \setlength{\tabcolsep}{2.5mm}%
  \arrayrulecolor{NittaOrange}%
  \begin{longtable}{@{}>{\raggedright\arraybackslash}p{26mm}%
      >{\raggedright\arraybackslash}p{34mm}%
      >{\raggedleft\arraybackslash}p{20mm}%
      >{\raggedright\arraybackslash}p{70mm}@{}}%
    \hline\NittaConditionColumns\endfirsthead
    \hline\NittaConditionColumns\endhead
}{\end{longtable}}
