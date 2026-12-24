fid = fopen('/tmp/adytum_io_19.csv', 'w');
fprintf(fid, 'name,age\n');
fprintf(fid, 'alice,30\n');
fprintf(fid, 'bob,25\n');
fclose(fid);
T = readtable('/tmp/adytum_io_19.csv');
n = fieldnames(T);
result = [height(T), width(T), T.age', numel(T.name), double(strcmp(n{1}, 'name'))];
