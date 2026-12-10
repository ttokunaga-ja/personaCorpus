\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{sunline-waybill}[2024/01/01 Sunline freight waybill]
\LoadClass{sunline-invoice}
\fancyhead[R]{\small 配車担当}
\fancyfoot[L]{\small サンライン物流｜荷主控え}

\newcommand{\WaybillHeading}[3]{%
  \begin{flushright}運送票番号：#1\\運行日：#2\end{flushright}%
  {\LARGE\bfseries\color{sunline} 運送票}\par
  荷主：#3\par\medskip
}
\newenvironment{WaybillTable}{%
  \renewcommand{\arraystretch}{1.55}%
  \begin{longtable}{@{}p{36mm}p{122mm}@{}}%
  \toprule 項目 & 記録\\\midrule\endhead
}{\\\bottomrule\end{longtable}}
\newcommand{\WaybillNote}[1]{\medskip\noindent{\small #1}\par}
