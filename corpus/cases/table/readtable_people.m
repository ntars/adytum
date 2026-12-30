fid = fopen('/tmp/adytum_people.csv', 'w');
fprintf(fid, '"Wang, San",30\n"Li ""Lei""",25\n,40\n');
fclose(fid);
T = readtable('/tmp/adytum_people.csv', 'ReadVariableNames', false);
result = [double(strcmp(T.Var1{1}, 'Wang, San')), double(strcmp(T.Var1{2}, 'Li "Lei"')), double(strcmp(T.Var1{3}, '')), T.Var2(1), T.Var2(2), T.Var2(3)];
