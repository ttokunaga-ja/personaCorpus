\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{meadowbank-purchasing}[2025/04/14 Meadowbank purchasing and engagement papers]
\LoadClass[a4paper,11pt]{article}
\RequirePackage{luatexja-fontspec}
\RequirePackage[top=34mm,bottom=25mm,left=23mm,right=23mm,headheight=34pt]{geometry}
\RequirePackage[table]{xcolor}
\RequirePackage{array,longtable,fancyhdr,graphicx,pict2e,hyperref}
\setmainfont{Liberation Sans}
\setsansfont{Liberation Sans}
\setmainjfont{Noto Sans CJK JP}
\setsansjfont{Noto Sans CJK JP}

\definecolor{mbcink}{HTML}{263844}
\definecolor{mbcmoss}{HTML}{4C6244}
\definecolor{mbcoats}{HTML}{EFEDE1}
\AtBeginDocument{\color{mbcink}}
\hypersetup{hidelinks}
\setlength{\parindent}{0pt}
\setlength{\parskip}{5pt}

% A footbridge across two banks.
\newcommand{\mbcmark}{\raisebox{-2mm}{\begingroup
  \setlength{\unitlength}{1mm}\color{mbcmoss}\linethickness{0.65mm}%
  \begin{picture}(15,9)
    \qbezier(1,4)(7.5,12)(14,4)%
    \put(1,4){\line(1,0){13}}%
    \put(4,4){\line(0,-1){3}}\put(11,4){\line(0,-1){3}}%
  \end{picture}\endgroup}}

\newcommand{\mbcnumber}{}
\newcommand{\mbcrevision}{}
\newcommand{\mbcdate}{}
\newcommand{\mbcowner}{}
\newcommand{\mbccontrol}[4]{%
  \renewcommand{\mbcnumber}{#1}\renewcommand{\mbcrevision}{#2}%
  \renewcommand{\mbcdate}{#3}\renewcommand{\mbcowner}{#4}%
  \hypersetup{pdfauthor={#4}}}

\pagestyle{fancy}
\fancyhf{}
\renewcommand{\headrulewidth}{0.7pt}
\renewcommand{\footrulewidth}{0pt}
\renewcommand{\headrule}{\hbox to\headwidth{\color{mbcmoss}\leaders\hrule height\headrulewidth\hfill}}
\fancyhead[L]{\mbcmark\hspace{2.8mm}{\large\bfseries\color{mbcink} Meadowbank Care Cooperative}}
\fancyhead[R]{\small\bfseries\textcolor{mbcmoss}{CENTRAL OFFICE}}
\fancyfoot[L]{\small\color{mbcink}\mbcnumber\enspace\textbar\enspace
  Issue \mbcrevision\enspace\textbar\enspace\mbcdate}
\fancyfoot[R]{\small\textcolor{mbcmoss}{Page \thepage}}

\newcommand{\mbctitle}[2]{%
  \hypersetup{pdftitle={#2}}%
  {\small\bfseries\textcolor{mbcmoss}{#1}\par}\vspace{1mm}%
  {\fontsize{25}{28}\selectfont\bfseries\raggedright #2\par}\vspace{3mm}%
  \begingroup
  \renewcommand{\arraystretch}{1.28}\setlength{\tabcolsep}{6pt}%
  \begin{tabular}{>{\raggedright\arraybackslash}p{22mm}%
    >{\raggedright\arraybackslash}p{60mm}%
    >{\raggedright\arraybackslash}p{19mm}%
    >{\raggedright\arraybackslash}p{44mm}}
  \rowcolor{mbcoats}\textbf{Reference} & \mbcnumber &
    \textbf{Issue} & \mbcrevision\tabularnewline
  \rowcolor{mbcoats}\textbf{Date} & \mbcdate &
    \textbf{Issued by} & \mbcowner\tabularnewline
  \end{tabular}\par
  \endgroup\vspace{3mm}}

\newcommand{\mbcsection}[1]{%
  \par\addvspace{3mm}{\large\bfseries\textcolor{mbcmoss}{#1}\par}\nopagebreak[4]}

\newcommand{\mbcentry}[3]{#1 & #2 & #3\tabularnewline\hline}
\newenvironment{mbcregister}[3]{%
  \begingroup
  \setlength{\tabcolsep}{7pt}\setlength{\LTleft}{0pt}\setlength{\LTright}{\fill}%
  \renewcommand{\arraystretch}{1.35}\arrayrulecolor{mbcoats}%
  \def\mbccolumns{\rowcolor{mbcmoss}\color{white}\bfseries #1 &
    \color{white}\bfseries #2 & \color{white}\bfseries #3\tabularnewline}%
  \begin{longtable}{>{\raggedleft\arraybackslash}p{13mm}%
    >{\raggedright\arraybackslash}p{53mm}%
    >{\raggedright\arraybackslash}p{81mm}}
    \mbccolumns\endfirsthead
    \mbccolumns\endhead
}{\end{longtable}\endgroup}

\newcommand{\mbcsignature}[4]{%
  \begin{minipage}[t]{0.47\linewidth}
    {\bfseries #1\par}%
    \vspace{2mm}%
    \parbox[c][12mm][c]{\linewidth}{%
      \edef\mbcsignaturefile{#4}%
      \ifx\mbcsignaturefile\@empty\else
        \includegraphics[width=.95\linewidth,height=11mm,keepaspectratio]{\mbcsignaturefile}%
      \fi}%
    \par\nointerlineskip{\color{mbcmoss}\hrule height 0.5pt}%
    \vspace{1.5mm}#2\par Signed on #3
  \end{minipage}}
\newcommand{\mbcsignatures}[6]{%
  \par\addvspace{5mm}\noindent\begin{minipage}{\linewidth}
    {\large\bfseries\textcolor{mbcmoss}{Signatures}\par}\vspace{2mm}%
    \mbcsignature{Meadowbank Care Cooperative}{#1}{#2}{#3}\hfill
    \mbcsignature{Holt \& Reeves Advisory Ltd}{#4}{#5}{#6}%
  \end{minipage}\par}
