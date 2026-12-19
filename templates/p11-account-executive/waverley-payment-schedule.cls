\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{waverley-payment-schedule}[2026/12/12 Waverley payment schedule]
\LoadClass[11pt,letterpaper]{article}
\RequirePackage[margin=.85in,headheight=28pt,headsep=18pt]{geometry}
\RequirePackage{fontspec}
\RequirePackage[table]{xcolor}
\RequirePackage{fancyhdr,array,longtable}
\RequirePackage[hidelinks]{hyperref}

\setmainfont{Liberation Serif}
\setsansfont{Liberation Sans}
\definecolor{WavGreen}{HTML}{34483A}
\definecolor{WavSand}{HTML}{EAE6DA}
\definecolor{WavInk}{HTML}{303630}
\AtBeginDocument{\color{WavInk}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{7pt}

\pagestyle{fancy}
\fancyhf{}
\newcommand{\WavMark}{%
  \rule{15pt}{1.4pt}\kern-15pt
  \raisebox{2.6pt}{\rule{6pt}{5pt}\kern 3pt\rule{6pt}{5pt}}}
\fancyhead[L]{\sffamily\color{WavGreen}\bfseries
  \WavMark\enspace Waverley Commercial Storage Inc}
\fancyhead[R]{\sffamily\small Operations}
\renewcommand{\headrule}{\hbox to\headwidth{\color{WavGreen}\leaders\hrule height 1.4pt\hfill}}
\fancyfoot[L]{\sffamily\small Supplier correspondence}
\fancyfoot[R]{\sffamily\small\thepage}

\newcommand{\WavSchedule}[5]{%
  \hypersetup{pdftitle={#1},pdfauthor={#4}}%
  {\sffamily\LARGE\bfseries\color{WavGreen}#1\par}%
  \textbf{Reference:} #2\quad\textbf{Issued:} #3\par
  \textbf{From:} #4\par
  \textbf{To:} #5\par\medskip}

\newcommand{\WavScheduleHeader}{%
  \rowcolor{WavSand}\sffamily\textbf{Item} &
  \sffamily\textbf{Schedule information}\\}
\newenvironment{WavScheduleItems}{%
  \renewcommand{\arraystretch}{1.45}%
  \setlength{\tabcolsep}{6pt}%
  \setlength{\LTleft}{0pt}%
  \setlength{\LTright}{\fill}%
  \begin{longtable}{>{\raggedright\arraybackslash}p{1.55in}%
    >{\raggedright\arraybackslash}p{\dimexpr\linewidth-1.55in-4\tabcolsep\relax}}
  \WavScheduleHeader\endfirsthead
  \WavScheduleHeader\endhead
}{\end{longtable}}
\newcommand{\WavScheduleItem}[2]{#1 & #2\\}
\endinput
