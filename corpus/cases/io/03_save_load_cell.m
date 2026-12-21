c = {1, 'two', [3 4]};
save('-v6', '/tmp/adytum_io_03.mat', 'c');
load('/tmp/adytum_io_03.mat');
result = [c{1}, double(c{2}(1)), c{3}];
