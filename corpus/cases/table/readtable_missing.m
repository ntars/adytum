fid = fopen('/tmp/adytum_missing.csv', 'w');
fprintf(fid, 'a,b\n1,\n,2\n');
fclose(fid);
T = readtable('/tmp/adytum_missing.csv');
result = [T.a(1), double(isnan(T.a(2))), T.b(1), T.b(2), double(isnan(T.a(2))), double(isnan(T.b(1)))];
