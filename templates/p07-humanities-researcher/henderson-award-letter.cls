\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{henderson-award-letter}[2025/05/01 Henderson Humanities Fund grant decisions]
\LoadClass[11pt,a4paper]{article}
\RequirePackage[left=27mm,right=27mm,top=35mm,bottom=26mm,headheight=23pt,headsep=8mm,footskip=13mm]{geometry}
\RequirePackage{fontspec,luatexja-fontspec,xcolor,fancyhdr,tabularx,titlesec}
\setmainfont{Liberation Sans}
\setsansfont{Liberation Sans}
\setmainjfont{Noto Sans CJK JP}
\setsansjfont{Noto Sans CJK JP}
\ltjdefcharrange{10}{"2018-"2019,"201C-"201D}
\ltjsetparameter{jacharrange={-10}}
\definecolor{FundTeal}{HTML}{215C60}
\definecolor{FundInk}{HTML}{273236}
\definecolor{FundTint}{HTML}{E7F0EE}
\setlength{\parindent}{0pt}
\setlength{\parskip}{8pt plus 1pt}
\pagestyle{fancy}
\fancyhf{}
\renewcommand{\headrulewidth}{0pt}
\fancyhead[R]{\color{FundTeal}\bfseries
  \raisebox{0.5pt}{\shortstack[l]{\rule{4.5mm}{1.2pt}\\[-1pt]\rule{3mm}{1.2pt}}}\hspace{3mm}Henderson Humanities Fund}
\fancyfoot[L]{\small\color{FundTeal}Grants Office}
\fancyfoot[R]{\small\color{FundTeal}Page \thepage}
\titleformat{\section}{\large\bfseries\color{FundTeal}}{}{0pt}{}
\titlespacing*{\section}{0pt}{14pt}{5pt}
\AtBeginDocument{\color{FundInk}\raggedright}
\newcommand{\DecisionHeading}[5]{%
  {\setlength{\fboxsep}{9pt}%
   \noindent\colorbox{FundTint}{\parbox{\dimexpr\linewidth-2\fboxsep\relax}{%
      {\LARGE\bfseries\color{FundTeal}Funding decision\par}%
      \smallskip{\large #1\par}%
      \medskip
      {\small\setlength{\tabcolsep}{0pt}%
       \begin{tabularx}{\linewidth}{@{}>{\raggedright\arraybackslash}p{0.50\linewidth}%
            @{\hspace{5mm}}>{\raggedright\arraybackslash}X@{}}
       \textbf{Case reference}\enspace#2 & \textbf{Issued}\enspace#3\\[2pt]
       \textbf{To}\enspace#4 & \textbf{From}\enspace#5
       \end{tabularx}}}}}\par}
\newcommand{\DecisionSignature}[2]{\par\medskip\noindent\textbf{#1}\\#2\par}
\endinput
