A = [1 2; 3 4];
save('-v6', '/tmp/adytum_io_01.mat', 'A');
load('/tmp/adytum_io_01.mat');
result = A;
