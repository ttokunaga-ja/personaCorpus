\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{mapleton-parking-slip}[2024/10/22 Borough parking kiosk slips]
\LoadClass[11pt,letterpaper]{article}
\RequirePackage[letterpaper,margin=.85in]{geometry}
\RequirePackage{fontspec,xcolor}
\setmainfont{Liberation Mono}
\definecolor{TicketInk}{HTML}{393734}
\definecolor{TicketPaper}{HTML}{F1EFE8}
\pagestyle{empty}
\setlength{\parindent}{0pt}

\newcommand{\ParkingSlip}[5]{%
  \begingroup
  \setlength{\fboxsep}{9pt}%
  \setlength{\fboxrule}{.3pt}%
  \fcolorbox{TicketInk!28}{TicketPaper}{%
    \begin{minipage}[t]{2.35in}
      \color{TicketInk}\small
      {\centering\bfseries MAPLETON FALLS BOROUGH\\PARKING\par}
      \smallskip
      \hrule
      \smallskip
      #1\par
      #2\hfill #3\par
      Ticket\hfill #4\par
      \medskip
      \hrule
      \smallskip
      {\bfseries PAID\hfill USD #5\par}
    \end{minipage}}%
  \endgroup}
