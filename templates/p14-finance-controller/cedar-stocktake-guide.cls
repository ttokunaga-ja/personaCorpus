\NeedsTeXFormat{LaTeX2e}
\ProvidesClass{cedar-stocktake-guide}[Cedar Works stocktake instructions]
\LoadClass{cedar-budget}

\fancyhead[R]{\small\color{cedarink}静岡工場 管理課｜半期棚卸}
\fancyfoot[L]{\small\color{cedarink}Cedar Works｜静岡工場}
\tikzset{
  stocktake zone/.style={draw=cedargreen, fill=cedargreen!7,
    rounded corners=1pt, align=left, text=cedarink, inner sep=3mm},
  stocktake checkpoint/.style={draw=cedarochre, fill=cedarochre!10,
    align=center, text=cedarink, inner sep=2mm},
  stocktake route/.style={->, thick, draw=cedargreen}
}
