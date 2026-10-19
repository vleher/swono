set terminal pngcairo size 800,600 enhanced font "Helvetica,12"
set output "financial_data.png"
set xlabel "Age"
set ylabel "Total Revenue / Total Assets"
set title "Financial Data Over Time"

# Read the CSV file and set the data
set datafile separator ","
set table "temp_data.dat"
plot "outputfile.csv" using 2:4
unset table

# Plot the Total Revenue
set xlabel "Age"
set ylabel "Total Revenue"
set title "Total Revenue Over Time"
plot "temp_data.dat" using 1:2

# Plot the Total Assets
set xlabel "Age"
set ylabel "Total Assets"
set title "Total Assets Over Time"
plot "temp_data.dat" using 1:4

# Clean up the temporary file
rm temp_data.dat
