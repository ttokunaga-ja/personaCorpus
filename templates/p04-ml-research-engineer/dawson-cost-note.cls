\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{dawson-cost-note}[2025/11/05 Dawson cost note]
\LoadClass[11pt,letterpaper]{article}
\RequirePackage[letterpaper,margin=.85in,top=.95in,headheight=16pt]{geometry}
\RequirePackage{fontspec}
\RequirePackage{xcolor,fancyhdr,titlesec,booktabs,longtable}
\setmainfont{Liberation Sans}
\definecolor{DawsonInk}{HTML}{263640}
\definecolor{DawsonBlue}{HTML}{244B61}
\definecolor{DawsonRule}{HTML}{7C929F}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\small\bfseries\color{DawsonBlue}Dawson Industrial Documents Inc}
\fancyhead[R]{\small\color{DawsonInk}Research}
\renewcommand{\headrule}{\hbox to\headwidth{\color{DawsonRule}\leaders\hrule height .6pt\hfill}}
\fancyfoot[R]{\small\color{DawsonInk}\thepage}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\AtBeginDocument{\color{DawsonInk}}
\titleformat{\section}{\large\bfseries\color{DawsonBlue}}{}{0pt}{}
\titlespacing*{\section}{0pt}{12pt}{4pt}
\newcommand{\DawsonCostNote}[4]{%
  {\color{DawsonBlue}\bfseries\LARGE #1\par}%
  \smallskip
  {\small #2 \quad #3\par Prepared for: #4\par}%
  \medskip
}
