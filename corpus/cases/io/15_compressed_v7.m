A = [1 2; 3 4];
B = 'hi';
save('-v7', '/tmp/adytum_io_15.mat', 'A', 'B');
clear A B
load('/tmp/adytum_io_15.mat');
result = [A(:)' double(B)];
