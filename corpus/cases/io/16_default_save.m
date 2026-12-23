A = [1 2 3];
B = 'ok';
save('/tmp/adytum_io_16.mat', 'A', 'B');
clear A B
load('/tmp/adytum_io_16.mat');
result = [A double(B)];
