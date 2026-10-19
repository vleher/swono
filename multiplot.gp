# Interactive Multiplot Window
set terminal qt persist size 1000, 800 title "Financial Overview"

set datafile separator ","
set multiplot layout 2, 1 title "Financial Analysis Overview" font "Arial,14,Bold"

# Panel 1: Cash Flow Streams
set title "Income, Expenses, and Asset Withdrawals"
set xlabel "Age"
set ylabel "Amount ($)"
set grid lt 0 lw 1 lc rgb "#D3D3D3"
set format y "$%'g"
plot "outputfile.csv" using 2:3 with lines lw 2 linecolor rgb "#E41A1C" title "Expenses", \
     ""               using 2:4 with lines lw 2 linecolor rgb "#4DAF4A" title "Income", \
     ""               using 2:5 with lines lw 2 linecolor rgb "#377EB8" title "Asset Withdrawal"

# Panel 2: Total Asset Balance
set title "Total Assets Portfolio Balance"
set xlabel "Age"
set ylabel "Balance ($)"
set grid lt 0 lw 1 lc rgb "#D3D3D3"
set format y "$%'g"
plot "outputfile.csv" using 2:7 with lines lw 2 linecolor rgb "#984EA3" title "Total Assets"

unset multiplot