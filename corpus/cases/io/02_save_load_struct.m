s.name = 'abc'; s.count = 3; s.vals = [1 2 3];
save('-v6', '/tmp/adytum_io_02.mat', 's');
load('/tmp/adytum_io_02.mat');
result = [double(s.name), s.count, s.vals];
