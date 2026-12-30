T = table([1; 2], [3; 4], 'VariableNames', {'A', 'B'});
C = table2cell(T);
T2 = cell2table(C);
result = [size(C, 1), size(C, 2), C{1, 2}, C{2, 1}, height(T2), width(T2)];
