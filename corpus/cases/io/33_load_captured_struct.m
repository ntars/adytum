x = 1;
save('/tmp/adytum_io_33.mat', 'x');
x = 99;
s = load('/tmp/adytum_io_33.mat');
result = [s.x, x];
