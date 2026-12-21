z = [1 + 2i, 3 - 1i];
save('-v6', '/tmp/adytum_io_04.mat', 'z');
load('/tmp/adytum_io_04.mat');
result = [real(z), imag(z)];
