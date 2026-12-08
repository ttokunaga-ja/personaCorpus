\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{toto-agreement-record}[2026/01/05 Legal agreement record]
\LoadClass{toto-review-sheet}
\fancyhead[L]{\TDLogo\quad\textcolor{TDMain}{Toto Document Data Services}}
\fancyfoot[L]{\small Legal Department\TDReviewMatter}
\fancyfoot[R]{\small\thepage\ of \pageref{LastPage}}
\newcommand{\AgreementHeading}[6]{%
  {\LARGE\bfseries\color{TDMain}#1\par}
  {\small Record no.: #2\quad Revision: #3\par
    Date: #4\quad Prepared by: #5\par
    Counterparty: #6\par}}
