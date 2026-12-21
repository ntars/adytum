A = [1 2 3];
s = 'hi';
save('-v6', '/tmp/adytum_io_08.mat', 'A', 's');
clear A s
load('/tmp/adytum_io_08.mat');
result = [A, double(s)];
