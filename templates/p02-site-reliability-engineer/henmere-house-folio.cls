\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{henmere-house-folio}[Henmere House checkout documents]
\newif\ifHenmereReceipt
\DeclareOption{receipt}{\HenmereReceipttrue}
\ProcessOptions\relax
\LoadClass[10pt,a4paper]{article}
\RequirePackage[margin=24mm]{geometry}
\RequirePackage{fontspec}
\RequirePackage[table]{xcolor}
\RequirePackage{array,tabularx,longtable}
\RequirePackage[hidelinks]{hyperref}
\setmainfont{Liberation Sans}
\definecolor{HenmereForest}{HTML}{294D3F}
\definecolor{HenmereTint}{HTML}{EAF1ED}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\ifHenmereReceipt
  \geometry{paperwidth=88mm,paperheight=124mm,margin=8mm}
  \setmainfont{Liberation Mono}
  \pagestyle{empty}
\else
  \pagestyle{plain}
\fi
\newcommand{\HenmereFolioIssuer}{Henmere House Accounts}
\newcommand{\HenmereReference}{}
\newcommand{\HenmereFolio}[5]{%
  \renewcommand{\HenmereReference}{#1}%
  \hypersetup{pdftitle={Guest folio #1},pdfauthor={\HenmereFolioIssuer}}%
  {\color{HenmereForest}\fontspec{Liberation Serif}\fontsize{32}{37}\selectfont Henmere House\par}%
  {\color{HenmereForest}\rule{\linewidth}{1pt}}\par
  {\Large Guest folio\par}%
  \textbf{Folio} #1\hfill\textbf{Issued} #2\par
  \textbf{Issued by} \HenmereFolioIssuer\par
  \textbf{Guest} #3\par
  \textbf{Check-in} #4\hfill\textbf{Check-out} #5\par\medskip}
\newcommand{\HenmereEntryHead}{%
  \rowcolor{HenmereTint}\textbf{Date} & \textbf{Description / reference}
  & \textbf{Charge (GBP)} & \textbf{Payment (GBP)}\\}
\newenvironment{HenmereEntries}{%
  \renewcommand{\arraystretch}{1.4}%
  \setlength{\LTleft}{0pt}%
  \setlength{\LTpre}{0pt}%
  \begin{longtable}{@{}l>{\raggedright\arraybackslash}p{61mm}rr@{}}%
    \HenmereEntryHead\endfirsthead
    \multicolumn{4}{@{}l@{}}{\color{HenmereForest}\bfseries Henmere House\enspace|\enspace Guest folio \HenmereReference}\\[5pt]
    \HenmereEntryHead\endhead
}{\end{longtable}}
\newcommand{\HenmereBalance}[1]{%
  \rowcolor{HenmereTint}\multicolumn{3}{@{}l}{\textbf{Balance due (GBP)}} & \textbf{#1}\\}
\newcommand{\HenmereCardReceipt}[5]{%
  \hypersetup{pdftitle={Merchant card receipt #1},pdfauthor={Henmere House}}%
  \begin{center}\bfseries Henmere House\\Merchant card receipt\end{center}%
  \rule{\linewidth}{.5pt}\par
  Receipt: #1\par
  Date: #2\par
  Folio: #3\par
  \noindent\begin{tabularx}{\linewidth}{@{}Xr@{}}
    Purchase & GBP #4\\
  \end{tabularx}\par
  #5\par
  \rule{\linewidth}{.5pt}\par}
