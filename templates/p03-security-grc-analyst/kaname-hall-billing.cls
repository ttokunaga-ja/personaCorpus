\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{kaname-hall-billing}[2026/05/01 Kaname meeting room stationery]
\LoadClass[10pt]{article}
\RequirePackage[a5paper,margin=16mm]{geometry}
\RequirePackage{luatexja-fontspec}
\RequirePackage[table]{xcolor}
\RequirePackage{tabularx}
\RequirePackage{longtable}
\setmainfont{Liberation Sans}
\setmainjfont{Noto Sans CJK JP}
\definecolor{KanameInk}{HTML}{293848}
\definecolor{KanameTint}{HTML}{E8EDF1}
\setlength{\parindent}{0pt}
\renewcommand{\arraystretch}{1.45}
\pagestyle{empty}

\newcommand{\KanameHeading}[5]{%
  {\color{KanameInk}\bfseries かなめ会議室}\par
  \smallskip
  {\color{KanameInk}\hrule}
  \medskip
  {\Large\bfseries #1}\par
  \smallskip
  #4\par
  {\color{KanameInk}%
  \begin{tabularx}{\linewidth}{@{}Xr@{}}
    文書番号：#3 & 発行日：#2 \\
    発行担当：#5 &
  \end{tabularx}\par}
  \medskip
}

\newenvironment{KanameItems}{%
  \par
  \begin{longtable}{@{}p{\dimexpr\linewidth-36mm\relax}@{\hspace{6mm}}>{\raggedleft\arraybackslash}p{30mm}@{}}
  \rowcolor{KanameTint}[0pt][0pt]\bfseries 用途・明細 & \bfseries 金額 \\
  \endhead
}{\end{longtable}}

\newcommand{\KanameItem}[2]{#1 & #2 \\}
\newcommand{\KanameTotal}[1]{%
  \noalign{\nobreak\hrule height\arrayrulewidth}%
  \bfseries 合計（税込） & \bfseries #1 \\
}
