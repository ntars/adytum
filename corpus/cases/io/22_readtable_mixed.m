fid = fopen('/tmp/adytum_io_22.csv', 'w');
fprintf(fid, 'city,temp\n');
fprintf(fid, 'Paris,21.5\n');
fprintf(fid, 'Oslo,-3\n');
fclose(fid);
T = readtable('/tmp/adytum_io_22.csv');
result = [double(strcmp(T.city{1}, 'Paris')), T.temp'];
