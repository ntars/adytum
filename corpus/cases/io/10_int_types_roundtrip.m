a = int8(-5); b = uint16(600);
save('-v6', '/tmp/adytum_io_10.mat', 'a', 'b');
load('/tmp/adytum_io_10.mat');
result = [double(a), double(b)];
