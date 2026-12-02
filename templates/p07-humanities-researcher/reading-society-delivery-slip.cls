\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{reading-society-delivery-slip}[2024/12/01 Printed delivery acknowledgement]
\LoadClass[11pt]{article}
\RequirePackage[paperwidth=148mm,paperheight=105mm,margin=13mm]{geometry}
\RequirePackage{fontspec,luatexja-fontspec,xcolor,array,tabularx}
\ltjdefcharrange{10}{"2018-"201A,"201C-"201E}
\ltjsetparameter{jacharrange={-10}}
\setmainfont{Liberation Serif}
\setmainjfont{Noto Serif CJK JP}
\definecolor{DeliveryInk}{HTML}{2D2823}
\definecolor{DeliveryRule}{HTML}{705E4A}
\pagestyle{empty}
\setlength{\parindent}{0pt}
\setlength{\parskip}{4pt plus 1pt}
\AtBeginDocument{\color{DeliveryInk}}
\newcommand{\DeliveryHeading}[3]{%
  {\small\scshape #1\par}
  {\Large\bfseries Reçu de livraison\par}
  \noindent{\color{DeliveryRule}\rule{\linewidth}{0.45pt}}\par
  \noindent\textbf{Date}\enspace #2\hfill\textbf{Destinataire}\enspace #3\par
  \smallskip}
\newenvironment{DeliveryEntries}{%
  \par\noindent\begingroup\setlength{\extrarowheight}{3pt}%
  \tabularx{\linewidth}{@{}>{\raggedright\arraybackslash}X%
    >{\raggedleft\arraybackslash}p{15mm}@{\hspace{4mm}}%
    >{\raggedright\arraybackslash}p{36mm}@{}}%
  \textbf{Ouvrage et édition} & \textbf{Ex.} & \textbf{Observation}\\\hline
}{\endtabularx\endgroup\par}
\newcommand{\DeliveryClosing}[1]{%
  \par\medskip\begin{flushright}\small #1\end{flushright}}
\endinput
