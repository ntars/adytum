T = table([1;2;3], [10;20;30], 'VariableNames', {'A', 'B'});
r = rowfun(@(a, b) a + b, T);
result = r.Fun_A_B';
