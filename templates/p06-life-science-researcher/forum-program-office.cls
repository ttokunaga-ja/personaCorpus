\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{forum-program-office}[2025/04/21 Cell Measurement Research Forum program notice]
\LoadClass[11pt,letterpaper]{article}
\RequirePackage[margin=.95in,includefoot]{geometry}
\RequirePackage{fontspec,xcolor,fancyhdr,needspace}
\setmainfont{Liberation Sans}
\definecolor{ForumBlue}{HTML}{214665}
\definecolor{ForumOrange}{HTML}{A44527}
\definecolor{ForumInk}{HTML}{24323B}
\AtBeginDocument{\color{ForumInk}}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\pagestyle{fancy}
\fancyhf{}
\renewcommand{\headrulewidth}{0pt}
\fancyfoot[L]{\small\color{ForumBlue}Cell Measurement Research Forum}
\fancyfoot[R]{\small\thepage}
\newcommand{\ForumNotice}[3]{%
  {\large\bfseries\color{ForumBlue}Cell Measurement Research Forum\par}%
  {\small\color{ForumBlue}Program Office\par}%
  {\color{ForumOrange}\rule{\linewidth}{1.2pt}\par}%
  \vspace{9pt}%
  {\raggedright\fontsize{26}{30}\selectfont\bfseries\color{ForumBlue}#1\par}%
  {\small\textbf{Issued}~#2\qquad\textbf{Program contact}~#3\par}%
  \medskip}
\newcommand{\ForumSection}[1]{%
  \par\Needspace{3\baselineskip}\medskip
  {\large\bfseries\color{ForumBlue}#1\par}\nobreak}
