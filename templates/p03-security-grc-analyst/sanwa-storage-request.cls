\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{sanwa-storage-request}[2025/06/01 Sanwa purchasing request]
\LoadClass[a4paper,10pt]{ltjsarticle}
\RequirePackage[top=31mm,bottom=23mm,left=20mm,right=20mm,headheight=24pt,headsep=8mm]{geometry}
\RequirePackage{luatexja-fontspec}
\setmainjfont{Noto Sans CJK JP}
\setmainfont{Noto Sans CJK JP}
\RequirePackage[table]{xcolor}
\RequirePackage{array,fancyhdr,lastpage,longtable,needspace,tikz}
\definecolor{SanwaNavy}{HTML}{283F65}
\definecolor{SanwaInk}{HTML}{253248}
\definecolor{SanwaTint}{HTML}{F1F5FA}
\AtBeginDocument{\color{SanwaInk}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{5pt}

\newcommand{\SanwaMark}{%
  \begin{tikzpicture}[x=1mm,y=1mm,baseline=1.3mm]
    \fill[SanwaNavy] (0,3.2)--(1.3,5.5)--(6.7,5.5)--(5.4,3.2)--cycle;
    \fill[SanwaNavy] (0,0)--(1.3,2.3)--(6.7,2.3)--(5.4,0)--cycle;
  \end{tikzpicture}}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\color{SanwaNavy}\SanwaMark\quad\bfseries 三和オフィス機器株式会社}
\fancyhead[R]{\color{SanwaInk}\small 購買課}
\fancyfoot[L]{\color{SanwaInk}\small 三和オフィス機器株式会社\enspace 購買課}
\fancyfoot[R]{\color{SanwaInk}\small\thepage\ /\ \pageref{LastPage}}
\renewcommand{\headrulewidth}{1pt}
\renewcommand{\headrule}{\hbox to\headwidth{\color{SanwaNavy}\leaders\hrule height\headrulewidth\hfill}}

\newcommand{\SanwaField}[3]{%
  \parbox[t]{#1}{\small\textcolor{SanwaNavy}{\bfseries #2}\par\strut #3\strut}}
\newcommand{\SanwaRequestHeading}[5]{%
  {\LARGE\bfseries\color{SanwaNavy} 保管期限延長のお願い\par}
  \medskip
  \noindent\SanwaField{80mm}{依頼番号}{#1}\hfill
  \SanwaField{80mm}{発行日}{#2}\par
  \SanwaField{80mm}{作成者}{#3}\hfill
  \SanwaField{80mm}{対象契約}{#4}\par
  \SanwaField{\linewidth}{宛先}{#5}\par\medskip}
\newcommand{\SanwaRequestSection}[1]{%
  \par\Needspace{4\baselineskip}\medskip
  {\large\bfseries\color{SanwaNavy}#1\par}\nobreak}

% Total width: 140 mm of content plus ten 3 mm column margins.
\newcolumntype{S}[1]{>{\raggedright\arraybackslash}p{#1}}
\newcolumntype{R}[1]{>{\raggedleft\arraybackslash}p{#1}}
\newcommand{\SanwaRequestColumns}{%
  \rowcolor{SanwaTint}
  \textcolor{SanwaNavy}{\bfseries No.}&
  \textcolor{SanwaNavy}{\bfseries 受渡管理番号}&
  \textcolor{SanwaNavy}{\bfseries 現行返却期限}&
  \textcolor{SanwaNavy}{\bfseries 延長日数}&
  \textcolor{SanwaNavy}{\bfseries 希望返却期限}\\\hline}
\newenvironment{SanwaRequestItems}{%
  \begingroup
  \setlength{\tabcolsep}{3mm}%
  \renewcommand{\arraystretch}{1.55}%
  \arrayrulecolor{SanwaNavy}%
  \begin{longtable}{R{9mm}S{35mm}S{35mm}R{26mm}S{35mm}}
  \multicolumn{5}{@{}l@{}}{\large\bfseries\color{SanwaNavy} 延長希望の明細}\\*[3pt]
  \SanwaRequestColumns
  \endfirsthead
  \SanwaRequestColumns
  \endhead
}{\end{longtable}\endgroup}
\newcommand{\SanwaRequestItem}[5]{#1&#2&#3&#4&#5\\\hline}
\endinput
