fid = fopen('/tmp/adytum_io_21.txt', 'w');
fprintf(fid, '1;2;3\n4;5;6\n');
fclose(fid);
M = readmatrix('/tmp/adytum_io_21.txt', 'Delimiter', ';');
result = M;
