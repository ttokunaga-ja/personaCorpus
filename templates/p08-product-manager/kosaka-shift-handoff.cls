\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{kosaka-shift-handoff}[2025/01/01 Maintenance shift handoff]
\LoadClass[a4paper,11pt]{article}
\RequirePackage[left=21mm,right=21mm,top=29mm,bottom=22mm,headheight=25pt]{geometry}
\RequirePackage{luatexja-fontspec}
\setmainfont{Noto Sans CJK JP}
\setmainjfont{Noto Sans CJK JP}
% Keep the issuer's ASCII values intact in the PDF text layer.
\newfontfamily\KSRecordFont{Liberation Sans}
\RequirePackage{xcolor}
\RequirePackage{tikz,fancyhdr,lastpage,tabularx}
\definecolor{KSblue}{HTML}{244E79}
\definecolor{KSpale}{HTML}{DFEAF5}
\definecolor{KSink}{HTML}{24313D}
\newcommand{\KSLogo}{%
  \begin{tikzpicture}[x=1mm,y=1mm,baseline=-1mm]
    \fill[KSblue] (0,0) rectangle (8,5.6);
    \foreach \slit in {1.4,2.8,4.2}{
      \draw[white,line width=.45mm] (1.6,\slit)--(6.4,\slit);
    }
  \end{tikzpicture}}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\KSLogo\quad\small\bfseries\color{KSblue}小坂冷熱サービス株式会社}
\fancyhead[R]{\small\color{KSblue}保守課}
\fancyfoot[L]{\footnotesize\color{KSblue}小坂冷熱サービス株式会社\quad 保守課}
\fancyfoot[R]{\footnotesize\color{KSblue}\thepage\ / \pageref{LastPage}}
\renewcommand{\headrule}{{\color{KSblue}\hrule width\headwidth height .5pt}\vskip-.5pt}
\setlength{\parindent}{0pt}
\setlength{\parskip}{5pt}
\AtBeginDocument{\color{KSink}}

\newcommand{\KSLabel}[1]{%
  \colorbox{KSpale}{\makebox[18mm][l]{\strut\color{KSblue}\bfseries #1}}}
\newcommand{\KSRecord}[4]{%
  {\LARGE\bfseries\color{KSblue}巡回交代引継ぎ票\par}\medskip
  {\small
   \begin{tabularx}{\linewidth}{@{}lp{54mm}lX@{}}
     \KSLabel{管理番号} & {\KSRecordFont #1} & \KSLabel{版} & {\KSRecordFont #2} \\[2pt]
     \KSLabel{発行日} & {\KSRecordFont #3} & \KSLabel{作成者} & #4 \\
   \end{tabularx}\par}\medskip}
\newcommand{\KSField}[2]{%
  \par\medskip\noindent
  \begin{minipage}{\linewidth}
    \setlength{\fboxsep}{7pt}%
    \colorbox{KSpale}{%
      \parbox{\dimexpr\linewidth-2\fboxsep\relax}{\color{KSblue}\bfseries #1}}\par
    \smallskip #2\par
  \end{minipage}\par}
