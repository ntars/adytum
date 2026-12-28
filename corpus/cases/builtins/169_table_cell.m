T = table('A', [1; 2], 'B', [3; 4]);
C = table2cell(T);
T2 = cell2table(C);
result = [size(C, 1), size(C, 2), C{1, 2}, C{2, 1}, height(T2), width(T2)];
