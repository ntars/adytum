fid = fopen('/tmp/adytum_people_rt.csv', 'w');
fprintf(fid, '"Wang, San",30\n"Li ""Lei""",25\n,40\n');
fclose(fid);
T = readtable('/tmp/adytum_people_rt.csv', 'ReadVariableNames', false);
writetable(T, '/tmp/rt_people_rt.csv');
T2 = readtable('/tmp/rt_people_rt.csv');
result = [double(strcmp(T.Var1{1}, T2.Var1{1})), double(strcmp(T.Var1{2}, T2.Var1{2})), double(strcmp(T.Var1{3}, T2.Var1{3})), T.Var2(1) == T2.Var2(1), T.Var2(2) == T2.Var2(2), T.Var2(3) == T2.Var2(3)];
