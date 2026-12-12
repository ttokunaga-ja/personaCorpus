\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{eastbrook-water-records}[2025/02/01 Eastbrook Water District records]
\LoadClass[11pt,letterpaper]{article}
\RequirePackage[letterpaper,margin=.85in,top=1.21in,bottom=.8in,headheight=30pt,headsep=16pt,footskip=26pt]{geometry}
\RequirePackage{fontspec,fancyhdr,tikz,array,longtable}
\RequirePackage[table]{xcolor}
\setmainfont{Liberation Sans}
\definecolor{EastbrookInk}{HTML}{202D31}
\definecolor{EastbrookTeal}{HTML}{164F52}
\definecolor{EastbrookPale}{HTML}{E7F3F2}
\AtBeginDocument{\color{EastbrookInk}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}

\newcommand{\EastbrookMark}{%
  \begin{tikzpicture}[baseline=-2pt,x=1pt,y=1pt,line width=1pt]
    \draw[rounded corners=4pt] (1,14)--(13,14)--(13,2);
    \draw[rounded corners=2pt] (1,8)--(7,8)--(7,2);
    \draw (1,6)--(1,16) (5,2)--(15,2);
  \end{tikzpicture}}
\newcommand{\EastbrookUnit}{Records desk}
\newcommand{\EastbrookReference}{}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\color{EastbrookTeal}\EastbrookMark\enspace\large\bfseries Eastbrook Water District}
\fancyhead[R]{\color{EastbrookTeal}\small\bfseries\EastbrookUnit}
\renewcommand{\headrule}{\hbox to\headwidth{\color{EastbrookTeal}\leaders\hrule height 1.2pt\hfill}}
\renewcommand{\footrule}{\hbox to\headwidth{\color{EastbrookTeal}\leaders\hrule height .4pt\hfill}}
\fancyfoot[L]{\small\color{EastbrookTeal}\EastbrookReference}
\fancyfoot[R]{\small\color{EastbrookTeal}Page \thepage}

\newcommand{\EastbrookSection}[1]{\par\medskip{\large\bfseries\color{EastbrookTeal}#1\par}\nobreak}
\newcommand{\EastbrookField}[2]{%
  {\small\bfseries\color{EastbrookTeal}#1\par}\nobreak
  {#2\par}}
\newcommand{\EastbrookHeading}[9]{%
  \renewcommand{\EastbrookReference}{#2}%
  {\LARGE\bfseries\color{EastbrookTeal}#1\par}\medskip
  \begingroup
  \setlength{\fboxsep}{9pt}%
  \noindent\colorbox{EastbrookPale}{%
    \parbox{\dimexpr\linewidth-2\fboxsep\relax}{%
      \setlength{\parskip}{2pt}%
      \begin{tabular}{@{}>{\raggedright\arraybackslash}p{.55\linewidth}%
        @{\hspace{.04\linewidth}}>{\raggedright\arraybackslash}p{.41\linewidth}@{}}
        \EastbrookField{#3}{#2} & \EastbrookField{#4}{#5} \\[5pt]
        \EastbrookField{#6}{#7} & \EastbrookField{#8}{#9}
      \end{tabular}}}\par
  \endgroup\smallskip}
\newcommand{\EastbrookRelease}[5]{%
  \renewcommand{\EastbrookUnit}{Records desk}%
  \EastbrookHeading{Records release inventory}{#1}{Release no.}{Issued}{#2}{Request reference}{#3}{Prepared by}{#4}%
  \EastbrookField{Released to}{#5}}
\newcommand{\EastbrookWorkSummary}[4]{%
  \renewcommand{\EastbrookUnit}{Engineering and operations}%
  \EastbrookHeading{Water main work summary}{#1}{Work summary no.}{Record date}{#2}{Work segment}{#3}{Prepared by}{#4}}
\newcommand{\EastbrookIntakeGuide}[4]{%
  \renewcommand{\EastbrookUnit}{Records desk}%
  \EastbrookHeading{Leak intake procedures}{#1}{Guide no.}{Issued}{#2}{Applies to}{#3}{Prepared by}{#4}}
\newcommand{\EastbrookDutyHandover}[4]{%
  \renewcommand{\EastbrookUnit}{Engineering and operations}%
  \EastbrookHeading{Repair duty handover}{#1}{Handover no.}{Record date}{#2}{Duty period}{#3}{Prepared by}{#4}}
\newcommand{\EastbrookCostGuide}[4]{%
  \renewcommand{\EastbrookUnit}{Records desk}%
  \EastbrookHeading{Renewal cost entry guide}{#1}{Guide no.}{Issued}{#2}{Records covered}{#3}{Prepared by}{#4}}
\newcommand{\EastbrookContractSchedule}[5]{%
  \renewcommand{\EastbrookUnit}{Engineering and operations}%
  \EastbrookHeading{Contract price schedule}{#5}{Extract no.}{Schedule date}{#2}{Renewal ref.}{#1}{Material basis}{#4}%
  \EastbrookField{Work segment}{#3}}
\newcommand{\EastbrookStoresSlip}[6]{%
  \renewcommand{\EastbrookUnit}{Stores}%
  \EastbrookHeading{#1}{#2}{Slip no.}{Record date}{#3}{Renewal ref.}{#4}{Work segment}{#5}%
  \EastbrookField{Recorded by}{#6}}

\newcommand{\EastbrookTableStyle}{%
  \renewcommand{\arraystretch}{1.26}%
  \setlength{\LTleft}{0pt}%
  \setlength{\LTright}{\fill}%
  \arrayrulecolor{EastbrookTeal}}
\newcommand{\EastbrookColumn}[1]{\textcolor{EastbrookTeal}{\bfseries #1}}
\newenvironment{EastbrookReleaseItems}{%
  \EastbrookTableStyle
  \begin{longtable}{@{}>{\raggedleft\arraybackslash}p{.36in}@{\hspace{.18in}}%
    >{\raggedright\arraybackslash}p{2.04in}%
    >{\raggedright\arraybackslash}p{3.18in}%
    >{\raggedleft\arraybackslash}p{.7in}@{}}
  \hline\rowcolor{EastbrookPale}\EastbrookColumn{No.}&\EastbrookColumn{Record / format}&
  \EastbrookColumn{Coverage and delivery notes}&\EastbrookColumn{Pages}\\\hline\endhead
}{\hline\end{longtable}}
\newenvironment{EastbrookWorkItems}{%
  \EastbrookTableStyle
  \begin{longtable}{@{}>{\raggedleft\arraybackslash}p{.36in}@{\hspace{.18in}}%
    >{\raggedright\arraybackslash}p{1.45in}%
    >{\raggedright\arraybackslash}p{2.49in}%
    >{\raggedleft\arraybackslash}p{.83in}@{\hspace{.18in}}%
    >{\raggedright\arraybackslash}p{.93in}@{}}
  \hline\rowcolor{EastbrookPale}\EastbrookColumn{No.}&\EastbrookColumn{Work item}&
  \EastbrookColumn{Limits / record note}&\EastbrookColumn{Quantity}&\EastbrookColumn{Unit}\\\hline\endhead
}{\hline\end{longtable}}
\newenvironment{EastbrookHandoverItems}{%
  \EastbrookTableStyle
  \begin{longtable}{@{}>{\raggedleft\arraybackslash}p{.36in}@{\hspace{.18in}}%
    >{\raggedright\arraybackslash}p{1.31in}%
    >{\raggedright\arraybackslash}p{1.44in}%
    >{\raggedright\arraybackslash}p{3.14in}@{}}
  \hline\rowcolor{EastbrookPale}\EastbrookColumn{No.}&\EastbrookColumn{Repair ticket}&
  \EastbrookColumn{Intake reference}&\EastbrookColumn{Status / next action}\\\hline\endhead
}{\hline\end{longtable}}
\newenvironment{EastbrookPriceItems}{%
  \EastbrookTableStyle
  \begin{longtable}{@{}>{\raggedright\arraybackslash}p{2.04in}%
    >{\raggedleft\arraybackslash}p{.68in}@{\hspace{.14in}}%
    >{\raggedright\arraybackslash}p{.51in}%
    >{\raggedleft\arraybackslash}p{1.02in}@{\hspace{.18in}}%
    >{\raggedright\arraybackslash}p{1.66in}@{}}
  \hline\rowcolor{EastbrookPale}\EastbrookColumn{Pay item}&\EastbrookColumn{Qty.}&
  \EastbrookColumn{Unit}&\EastbrookColumn{Amount (USD)}&\EastbrookColumn{Basis / note}\\\hline\endhead
}{\hline\end{longtable}}
\newenvironment{EastbrookStoresItems}{%
  \EastbrookTableStyle
  \begin{longtable}{@{}>{\raggedright\arraybackslash}p{2.42in}%
    >{\raggedleft\arraybackslash}p{.71in}@{\hspace{.18in}}%
    >{\raggedright\arraybackslash}p{.75in}%
    >{\raggedright\arraybackslash}p{2.16in}@{}}
  \hline\rowcolor{EastbrookPale}\EastbrookColumn{Stock item}&\EastbrookColumn{Qty.}&
  \EastbrookColumn{Unit}&\EastbrookColumn{Transaction note}\\\hline\endhead
}{\hline\end{longtable}}
