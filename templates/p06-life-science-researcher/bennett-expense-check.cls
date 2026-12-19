\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{bennett-expense-check}[2026/05/11 Bennett research administration expense working papers]
\LoadClass{bennett-bench-record}
\fancyhead[L]{\BennettMark\enspace\textbf{Bennett Cell Evaluation Inc} / Research Administration}
\fancyfoot[L]{\small RESEARCH ADMINISTRATION}
\newcommand{\BennettExpenseSheet}[3]{%
  {\fontsize{24}{29}\selectfont\bfseries #1\par}\vspace{4pt}
  \setlength{\fboxsep}{8pt}%
  \colorbox{BCETint}{\parbox{\dimexpr\linewidth-2\fboxsep\relax}{%
    \textbf{Traveler}\enspace #2\hfill\textbf{Trip reference}\enspace #3}}\par\medskip}
\newcommand{\BennettExpenseBlank}[1]{%
  \noindent\textbf{#1}\enspace\hrulefill\par\vspace{10pt}}
