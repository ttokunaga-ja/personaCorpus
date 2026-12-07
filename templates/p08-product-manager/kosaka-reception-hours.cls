\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{kosaka-reception-hours}[2025/12/01 Reception hours notice]
\LoadClass{kosaka-shift-handoff}
\RequirePackage{longtable,colortbl}

\fancyhead[R]{\small\color{KSblue}保守課\quad 受付時間のお知らせ}

\newcommand{\KSHoursRecord}[5]{%
  {\LARGE\bfseries\color{KSblue}#1\par}\medskip
  {\small
   \begin{tabularx}{\linewidth}{@{}lp{54mm}lX@{}}
     \KSLabel{管理番号} & {\KSRecordFont #2} & \KSLabel{版} & {\KSRecordFont #3} \\[2pt]
     \KSLabel{発行日} & {\KSRecordFont #4} & \KSLabel{作成者} & #5 \\
   \end{tabularx}\par}\medskip}
\newcommand{\KSHoursSection}[1]{%
  \par\medskip{\large\bfseries\color{KSblue}#1\par}\nobreak}
\newcommand{\KSHoursHeader}[1]{\textcolor{white}{\bfseries #1}}
\newcommand{\KSHoursRow}[5]{%
  #1 & {\KSRecordFont #2} & {\KSRecordFont #3} & {\KSRecordFont #4} & #5 \\[3pt]
  \arrayrulecolor{KSpale}\hline}
\newenvironment{KSHoursTable}{%
  \setlength{\LTleft}{0pt}%
  \setlength{\LTright}{0pt}%
  \renewcommand{\arraystretch}{1.32}%
  \small
  \begin{longtable}{p{32mm}p{26mm}>{\raggedleft\arraybackslash}p{16mm}%
    >{\raggedleft\arraybackslash}p{18mm}>{\raggedright\arraybackslash}p{46mm}}
    \rowcolor{KSblue}
    \KSHoursHeader{区間} & \KSHoursHeader{適用日} & \KSHoursHeader{開始} &
    \KSHoursHeader{締切} & \KSHoursHeader{窓口・確認事項} \\
    \endfirsthead
    \rowcolor{KSblue}
    \KSHoursHeader{区間} & \KSHoursHeader{適用日} & \KSHoursHeader{開始} &
    \KSHoursHeader{締切} & \KSHoursHeader{窓口・確認事項} \\
    \endhead
}{\end{longtable}}
