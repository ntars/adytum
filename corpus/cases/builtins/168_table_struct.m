T = table('A', [1; 2], 'B', [3; 4]);
S = table2struct(T);
T2 = struct2table(S);
result = [numel(S), S(1).A, S(2).B, height(T2), width(T2)];
