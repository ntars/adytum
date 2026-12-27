x = 1;
save('/tmp/adytum_io_32.mat', 'x');
x = 99;
load('/tmp/adytum_io_32.mat');
result = x;
