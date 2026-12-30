T = table([1; 2], [3; 4], 'VariableNames', {'A', 'B'});
S = table2struct(T);
T2 = struct2table(S);
result = [numel(S), S(1).A, S(2).B, height(T2), width(T2)];
