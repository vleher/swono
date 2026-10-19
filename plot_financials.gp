# Gnuplot script for outputfile.csv - Interactive Window

# Use Qt terminal with 'persist' so the popup window stays open after execution
set terminal qt persist size 1000, 600 title "Financial Trajectory"

# File format settings
set datafile separator ","
set key top left autotitle columnhead box spacing 1.2

# Graph styling
set title "Financial Trajectory by Age" font "Arial,14,Bold"
set xlabel "Age"
set ylabel "Amount ($)"
#set grid gridscale 0.5 lt 0 lw 1 lc rgb "#D3D3D3"

# Axis formatting
set format y "$%'g"
set xrange [50:90]

# Line styles
set style line 1 lc rgb '#E41A1C' lw 2   # Expenses (Red)
set style line 2 lc rgb '#4DAF4A' lw 2   # Income (Green)
set style line 3 lc rgb '#377EB8' lw 2   # Asset Withdrawal (Blue)
set style line 4 lc rgb '#984EA3' lw 2   # Total Assets (Purple)

# Plotting metrics
plot "outputfile.csv" using 2:3 with lines ls 1 title "Expenses", \
     ""               using 2:4 with lines ls 2 title "Income", \
     ""               using 2:5 with lines ls 3 title "Asset Withdrawal", \
     ""               using 2:7 with lines ls 4 title "Total Assets"