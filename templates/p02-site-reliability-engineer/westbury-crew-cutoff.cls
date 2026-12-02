\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{westbury-crew-cutoff}[Crew cutoff notice]
\LoadClass[11pt,a4paper]{article}
\RequirePackage[left=25mm,right=25mm,top=20mm,bottom=20mm,
  headheight=44pt,headsep=15pt,footskip=22pt,includeheadfoot]{geometry}
\RequirePackage{luatexja-fontspec}
% Use the Latin font and spacing for English curly single quotes.
\ltjdefcharrange{1}{"2018-"2019}
\RequirePackage[table]{xcolor}
\RequirePackage{array,longtable,fancyhdr,tikz}
\RequirePackage[hidelinks]{hyperref}
\setmainfont{Liberation Serif}
\setmainjfont{Noto Serif CJK JP}
\definecolor{WCCGreen}{HTML}{3B5239}
\definecolor{WCCGold}{HTML}{987440}
\definecolor{WCCInk}{HTML}{34382F}
\AtBeginDocument{\color{WCCInk}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\raggedbottom

\newcommand{\WCCBridge}{%
  \begin{tikzpicture}[x=.8mm,y=.8mm,line width=.65pt]
    \draw[WCCGreen] (0,0) circle[radius=5];
    \draw[WCCGreen] (-3,-1.5) .. controls (-1.6,2.2) and (1.6,2.2) .. (3,-1.5);
    \draw[WCCGold] (-3.6,-1.5) -- (3.6,-1.5);
  \end{tikzpicture}}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[C]{\WCCBridge\\[-1pt]\color{WCCGreen}\large\bfseries Westbury Coach Cooperative}
\fancyfoot[L]{\color{WCCGreen}\small Operations Desk}
\fancyfoot[R]{\color{WCCGreen}\small Page \thepage}
\renewcommand{\headrule}{\color{WCCGold}\hrule width\headwidth height.55pt}
\renewcommand{\footrulewidth}{0pt}

\newcommand{\WCCCrewNotice}[4]{%
  \hypersetup{pdftitle={#1},pdfauthor={#4}}%
  {\centering\color{WCCGreen}\bfseries\fontsize{23}{28}\selectfont
   #1\par}%
  \vspace{5pt}%
  {\small\centering
    \textbf{Reference}\enspace\mbox{#2}\quad
    \textbf{Issued}\enspace\mbox{#3}\par
    \textbf{Issued by}\enspace #4\par}%
  \vspace{8pt}}
\newcommand{\WCCSection}[1]{%
  \@startsection{section}{1}{0pt}{-12pt plus -2pt minus -1pt}{5pt plus 1pt}%
    {\normalfont\large\bfseries\color{WCCGreen}}*{#1}}

\newcommand{\WCCCrewHead}{%
  \rowcolor{WCCGreen}%
  \color{white}\bfseries No. &
  \color{white}\bfseries Service window &
  \color{white}\bfseries Desk instruction \\}
\newenvironment{WCCCrewWindows}{%
  \small\setlength{\tabcolsep}{5pt}\renewcommand{\arraystretch}{1.35}%
  \begin{longtable}{@{}>{\raggedleft\arraybackslash}p{10mm}@{\hspace{6mm}}%
    >{\raggedright\arraybackslash}p{47mm}>{\raggedright\arraybackslash}p{93mm}@{}}
  \WCCCrewHead\endfirsthead
  \WCCCrewHead\endhead
  \arrayrulecolor{WCCGold}\hline\endfoot
}{%
  \noalign{\nobreak\vskip0pt\penalty0}%
  \end{longtable}}
\newcommand{\WCCCrewNote}[1]{%
  \multicolumn{3}{@{}>{\raggedright\arraybackslash}p{159mm}@{}}{\itshape #1}\\}
