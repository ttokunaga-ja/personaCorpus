\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{katayama-material}[Katayama material certificate]
\LoadClass[a4paper,11pt]{article}
\RequirePackage{luatexja-fontspec}
\setmainfont{Liberation Serif}
\setmainjfont{Noto Serif CJK JP}
\RequirePackage[margin=23mm,top=27mm,bottom=25mm,headheight=16pt]{geometry}
\RequirePackage[table]{xcolor}
\RequirePackage{array,fancyhdr}

\definecolor{KatayamaGreen}{HTML}{334C35}
\definecolor{KatayamaTint}{HTML}{E8EEE5}
\pagestyle{fancy}
\fancyhf{}
\fancyhead[L]{\small\sffamily\color{KatayamaGreen}片山鍛造素材株式会社}
\fancyhead[R]{\small 品質管理}
\fancyfoot[L]{\small 片山鍛造素材株式会社}
\fancyfoot[R]{\small\thepage}
\renewcommand{\headrulewidth}{.5pt}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\renewcommand{\arraystretch}{1.35}

\newcommand{\KatayamaMaterialHeading}[5]{%
  \begin{flushright}
    \small 証明書番号\enspace #2\par
    発行日\enspace #3
  \end{flushright}
  #4\par
  \begin{center}
    \LARGE\bfseries\color{KatayamaGreen}#1
  \end{center}
  \hfill 発行確認\enspace #5\par
}
\newcommand{\KatayamaMaterialSection}[1]{%
  \medskip\par{\large\bfseries\color{KatayamaGreen}#1}\par
}
\newenvironment{KatayamaMaterialDetails}{%
  \begin{tabular}{@{}>{\raggedright\arraybackslash}p{.26\linewidth}%
                    >{\raggedright\arraybackslash}p{.68\linewidth}@{}}%
}{%
  \end{tabular}\par
}
\newenvironment{KatayamaChemistry}{%
  \begin{tabular}{*{5}{>{\raggedleft\arraybackslash}p{.16\linewidth}}}%
    \rowcolor{KatayamaTint}
    C & Si & Mn & P & S \\ \hline
}{%
  \hline\end{tabular}\par
}
