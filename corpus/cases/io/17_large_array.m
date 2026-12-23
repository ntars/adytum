A = reshape(1:200000, 200, 1000);
save('-v7', '/tmp/adytum_io_17.mat', 'A');
clear A
load('/tmp/adytum_io_17.mat');
result = [sum(A(:)), A(1, 1), A(200, 1000)];
