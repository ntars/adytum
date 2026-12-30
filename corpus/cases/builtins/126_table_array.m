T = table([1; 2], [3; 4], 'VariableNames', {'A', 'B'});
M = table2array(T);
T2 = array2table([1 2; 3 4]);
result = [M(1, :), M(2, :), T2.Var1', T2.Var2'];
