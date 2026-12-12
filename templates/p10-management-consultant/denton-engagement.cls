\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{denton-engagement}[2025/11/14 Denton Finance engagement agreement]
\LoadClass{denton-close-calendar}
\RequirePackage{pict2e,graphicx}
\setsansfont{Liberation Sans}

\newcommand{\dentontray}{%
  \begingroup\setlength{\unitlength}{0.15mm}%
  \begin{picture}(55,32)
    {\color{dentonaccent}\polygon*(0,21)(55,21)(44,0)(11,0)}%
    {\color{dentonink}\polygon*(7,25)(48,25)(48,31)(7,31)}%
  \end{picture}\endgroup}
\fancyhead[L]{\dentontray\enspace\large\bfseries Denton Prepared Foods Ltd}
\fancyhead[R]{\small\color{dentonaccent}\bfseries FINANCE / ENGAGEMENT}

\newcommand{\dentonclause}[2]{\par\item[\textbf{#1.}]\dentonsection{#2}}
\newenvironment{dentonterms}{%
  \begin{list}{}{\setlength{\leftmargin}{7mm}\setlength{\labelwidth}{5mm}%
    \setlength{\labelsep}{2mm}\setlength{\itemsep}{2mm}\setlength{\parsep}{3pt}}%
}{\end{list}}

\newcommand{\dentonsigner}[4]{%
  \begin{minipage}[t]{.47\linewidth}
    \textbf{#1}\par
    \leavevmode\rlap{#4}\rule{0pt}{10mm}\par
    \rule{\linewidth}{.4pt}\par
    #2\par
    Signed on: #3
  \end{minipage}}
\newcommand{\dentonsignatures}[6]{%
  \par\noindent\begin{minipage}{\linewidth}
    \dentonsection{Signed for and on behalf of}
    \dentonsigner{Denton Prepared Foods Ltd}{#1}{#2}{#3}\hfill
    \dentonsigner{Holt \& Reeves Advisory Ltd}{#4}{#5}{#6}
  \end{minipage}\par}
