\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{reading-room-hours}[2025/12/08 Printed reading-room hours]
\newif\ifHoursCorrection
\DeclareOption{correction}{\HoursCorrectiontrue}
\ProcessOptions\relax
\LoadClass[12pt,a5paper]{article}
\RequirePackage{geometry}
\RequirePackage{fontspec,luatexja-fontspec,xcolor}
\ltjdefcharrange{10}{"2018-"201A,"201C-"201E}
\ltjsetparameter{jacharrange={-10}}
\setmainfont{Liberation Serif}
\setmainjfont{Noto Serif CJK JP}
\definecolor{HoursInk}{HTML}{2D2823}
\definecolor{HoursSlipPaper}{HTML}{F0E5D3}
\definecolor{HoursScanBed}{HTML}{E7E3DD}
\ifHoursCorrection
  % Keep the entire A5 notice at its original scale on the right of the scan bed.
  \geometry{a4paper,landscape,left=166mm,right=17mm,top=17mm,bottom=17mm}
  \AddToHook{shipout/background}{%
    \put(0,-\paperheight){\color{HoursScanBed}\rule{149mm}{\paperheight}}}
\else
  \geometry{margin=17mm}
\fi
\pagestyle{empty}
\setlength{\parindent}{0pt}
\setlength{\parskip}{5pt}
\AtBeginDocument{\color{HoursInk}}

\newcommand{\HoursHeading}[2]{%
  \begin{center}
    {\small\scshape #1\par}
    \smallskip\rule{24mm}{0.45pt}\par
    \medskip{\Large\bfseries #2\par}
  \end{center}}

\newcommand{\HoursEntry}[2]{%
  \par\noindent\rule{\linewidth}{0.35pt}\par
  \noindent\hspace{1mm}\textbf{#1}\hfill #2\hspace{1mm}\par
  \noindent\rule{\linewidth}{0.35pt}\par}

\newcommand{\HoursImprint}[2]{%
  \par\medskip{\raggedleft\small #1\par #2\par}}

\newsavebox{\HoursSlipBox}
\newsavebox{\HoursOldEntryBox}
\newlength{\HoursSlipHeight}
\NewDocumentCommand{\HoursCorrectedEntry}{s m m m +m}{%
  \par\noindent
  \begingroup
  \setlength{\fboxsep}{6pt}%
  \sbox{\HoursSlipBox}{%
    \fcolorbox{HoursInk}{HoursSlipPaper}{%
      \parbox[t]{\dimexpr\linewidth-2\fboxsep-2\fboxrule\relax}{%
        \raggedright\small\textbf{#4}\par #5}}}%
  \setlength{\HoursSlipHeight}{\dimexpr\ht\HoursSlipBox+\dp\HoursSlipBox\relax}%
  \sbox{\HoursOldEntryBox}{%
    \vbox to \HoursSlipHeight{\vfil
      \hsize=\linewidth
      \HoursEntry{#2}{#3}%
      \vfil}}%
  \rlap{\raisebox{-\dp\HoursSlipBox}{\usebox{\HoursOldEntryBox}}}%
  \IfBooleanTF{#1}{%
    \llap{\fcolorbox{HoursInk}{HoursSlipPaper}{%
      \rule[-\dimexpr\dp\HoursSlipBox-\fboxsep-\fboxrule\relax]%
        {0pt}{\dimexpr\HoursSlipHeight-2\fboxsep-2\fboxrule\relax}%
      \hspace{\dimexpr\wd\HoursSlipBox-2\fboxsep-2\fboxrule\relax}}}%
    \llap{\raisebox{-\dp\HoursSlipBox}{\rule{1.1mm}{\HoursSlipHeight}}}%
    \phantom{\usebox{\HoursSlipBox}}%
  }{\usebox{\HoursSlipBox}}%
  \endgroup\par}

\endinput
