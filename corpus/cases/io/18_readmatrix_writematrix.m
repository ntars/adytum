A = [1 2.5 3; -4 5 6.25];
writematrix(A, '/tmp/adytum_io_18.csv');
B = readmatrix('/tmp/adytum_io_18.csv');
result = B;
