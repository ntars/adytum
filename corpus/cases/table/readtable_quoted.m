fid = fopen('/tmp/adytum_quoted.csv', 'w');
fprintf(fid, '"Wang, San",30\n"Li ""Lei""",25\n,40\n');
fclose(fid);
T = readtable('/tmp/adytum_quoted.csv', 'ReadVariableNames', false);
result = [double(strcmp(T.Var1{1}, 'Wang, San')), double(strcmp(T.Var1{2}, 'Li "Lei"')), double(strcmp(T.Var1{3}, ''))];
